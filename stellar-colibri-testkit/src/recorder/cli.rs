//! Run a native test command with opt-in evidence and preserved console output.
use super::artifacts::{io_error, write, write_manifest};
use super::*;
use std::{
    fs,
    io::{self, BufRead, Write},
    path::{Path, PathBuf},
    process::{Command, ExitStatus, Stdio},
};

/// Syntax for recording a native test command or aggregating retained journals.
pub const USAGE: &str = "colibri-recorder run [--summary] [--out DIR] [--html] [--config FILE.json] -- cargo test [ARGS...]\ncolibri-recorder aggregate DIR [--html]";

fn invalid_config() -> ColibriError {
    TTO_REC_001.error(USAGE)
}
fn parse_config(text: &str) -> Result<RecorderOptions> {
    let options: RecorderOptions =
        serde_json::from_str(text).map_err(|e| TTO_REC_001.caused_by(e))?;
    options.validate()?;
    Ok(options)
}
impl ExecutionRecorder {
    /// Load an optional JSON configuration from the parent runner. Outside the
    /// runner this uses the safe defaults and only records in memory.
    pub fn from_runner() -> Result<Self> {
        Self::from_runner_config(std::env::var("COLIBRI_RECORDER_OPTIONS").ok().as_deref())
    }
    /// Validate optional JSON settings and honor the runner’s run ID and journal
    /// directory.
    pub fn from_runner_config(text: Option<&str>) -> Result<Self> {
        text.map(parse_config)
            .transpose()
            .and_then(|opts| Self::from_env(opts.unwrap_or_default()))
    }
}

#[derive(Default)]
struct Options {
    output: Option<PathBuf>,
    config: Option<PathBuf>,
    html: bool,
    summary: bool,
}
fn parse(args: &[String]) -> Result<(Options, &[String])> {
    let mut options = Options::default();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--" => break,
            "--out" if options.output.is_none() => {
                options.output = Some(iter.next().ok_or_else(invalid_config)?.into())
            }
            "--config" if options.config.is_none() => {
                options.config = Some(iter.next().ok_or_else(invalid_config)?.into())
            }
            "--html" => options.html = true,
            "--summary" => options.summary = true,
            _ => return Err(invalid_config()),
        }
    }
    if iter.as_slice().is_empty() || options.html && options.output.is_none() {
        return Err(invalid_config());
    }
    Ok((options, iter.as_slice()))
}
/// Entry point used by the command-line binary. The child is invoked directly,
/// never through a shell. Its exit code remains authoritative.
pub fn main(args: &[String]) -> Result<i32> {
    match args {
        [command, tail @ ..] if command == "run" => {
            let (opts, argv) = parse(tail)?;
            run(opts, argv)
        }
        [command, directory, rest @ ..] if command == "aggregate" => {
            let html = match rest {
                [] => None,
                [flag] if flag == "--html" => Some(true),
                _ => return Err(invalid_config()),
            };
            aggregate(Path::new(directory), html).map(|_| 0)
        }
        [flag] if flag == "--help" => {
            println!("{USAGE}");
            Ok(0)
        }
        _ => Err(invalid_config()),
    }
}
fn prepare(argv: &[String], config: Option<&Path>) -> Result<Command> {
    let mut command = Command::new(&argv[0]);
    command.args(&argv[1..]);
    for key in [
        "COLIBRI_RECORDER_OPTIONS",
        "COLIBRI_RECORDER_RUN_ID",
        "COLIBRI_RECORDER_DIR",
    ] {
        command.env_remove(key);
    }
    if let Some(file) = config {
        let text = fs::read_to_string(file).map_err(|e| TTO_REC_001.caused_by(e))?;
        let options = parse_config(&text)?;
        command.env(
            "COLIBRI_RECORDER_OPTIONS",
            serde_json::to_string(&options).expect("configuration"),
        );
    }
    Ok(command)
}
fn run(options: Options, args: &[String]) -> Result<i32> {
    let mut command = prepare(args, options.config.as_deref())?;
    let temporary = (options.summary && options.output.is_none())
        .then(tempfile::tempdir)
        .transpose()
        .map_err(io_error)?;
    let Some(dir) = options
        .output
        .or_else(|| temporary.as_ref().map(|tmp| tmp.path().join("evidence")))
    else {
        return command
            .status()
            .map(|s| s.code().unwrap_or(1))
            .map_err(io_error);
    };
    let (dir, mut manifest) = std::env::current_dir().map_err(io_error).and_then(|cwd| {
        let dir = cwd.join(dir);
        let manifest = RunManifest::new(&cwd, options.html);
        // Reserve a fresh run directory. Never reuse or remove someone else's run.
        fs::create_dir_all(dir.parent().unwrap_or(&cwd))
            .and_then(|()| fs::create_dir(&dir))
            .map_err(io_error)
            .and_then(|()| write_manifest(&dir, &manifest))
            .map(|()| (dir, manifest))
    })?;
    command
        .env("COLIBRI_RECORDER_RUN_ID", &manifest.run_id)
        .env("COLIBRI_RECORDER_DIR", &dir);
    let mut output = Vec::new();
    let result = launch(&mut command, &mut output);
    if let Ok(status) = &result
        && let Some(code) = status.code()
    {
        manifest.ended_at = Some(now());
        manifest.exit_code = Some(code);
        output.push(json!({"complete":true}).to_string());
    }
    write(&dir, "runner.rust.jsonl", &output.join("\n"))?;
    write_manifest(&dir, &manifest)?;
    let report = aggregate(&dir, None)?;
    if options.summary {
        eprintln!("{}", summarize(&report));
    }
    if temporary.is_none() {
        eprintln!("Evidence saved in {}", dir.display());
    }
    for message in report.diagnostics {
        eprintln!("{message}");
    }
    result.map(|s| s.code().unwrap_or(1)).map_err(io_error)
}
fn launch(command: &mut Command, output: &mut Vec<String>) -> io::Result<ExitStatus> {
    let mut child = command.stdout(Stdio::piped()).spawn()?;
    let reader = child.stdout.take().expect("captured stdout");
    let copied = forward_results(
        &mut io::BufReader::new(reader),
        &mut io::stdout().lock(),
        output,
    );
    let status = child.wait();
    copied.and(status)
}
/// Forward native runner output and append only decoded libtest verdicts
/// to the supplied JSONL lines. Useful when embedding a separate runner.
pub fn forward_results(
    reader: &mut dyn BufRead,
    out: &mut dyn Write,
    output: &mut Vec<String>,
) -> io::Result<()> {
    let mut line = Vec::new();
    while reader.read_until(b'\n', &mut line)? > 0 {
        out.write_all(&line)?;
        if let Some(result) = runner::rust_result(&String::from_utf8_lossy(&line)) {
            output.push(result);
        }
        line.clear();
    }
    out.flush()
}
