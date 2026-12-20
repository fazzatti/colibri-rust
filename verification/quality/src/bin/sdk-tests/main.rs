//! Run Cargo's native test binaries. Only named integration targets may run ignored tests.
use std::{
    env,
    error::Error,
    io::{self, Read, Write},
    process::{Command, Stdio},
    time::Instant,
};

mod coverage;
mod select;
mod table;
use coverage::Coverage;
use select::Selection;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const SDK: &str = "stellar-colibri";
const KIT: &str = "stellar-colibri-testkit";
const VERIFY: &str = "stellar-colibri-verify";
const LEDGER: &str =
    "stellar/quickstart@sha256:ba6e77efbf5fff3496a3498d27ac0008a0bba62b8d6de49c7d9a2b0cc7a669e5";
const BUILDER: &str = "docker.io/stellar/stellar-cli@sha256:ccdebe3bd4af47e01f275c3da6caeb2752d02b06bc8bc1b3db534432498810c0";
// Use an isolated tag so a developer's latest or versioned image is never replaced.
const TAG: &str = "colibri-tests-ba6e77efbf5f";

fn command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut cmd = Command::new(program);
    cmd.env_remove("COLIBRI_PUBLIC_TESTNET")
        .env_remove("COLIBRI_QUICKSTART_NETWORK")
        .env_remove("COLIBRI_LIVE_ARCHIVE")
        .env("COLIBRI_QUICKSTART_IMAGE", TAG)
        .env("COLIBRI_VERIFIER_CACHED", "1");
    cmd
}

fn cargo() -> Command {
    command("cargo")
}

fn check(cmd: &mut Command) -> Result<()> {
    let status = cmd.status()?;
    if !status.success() {
        return Err(format!(
            "{} exited with {status}",
            cmd.get_program().to_string_lossy()
        )
        .into());
    }
    Ok(())
}

fn image(reference: &str) -> Result<()> {
    let inspect = Command::new("docker")
        .args(["image", "inspect", reference])
        .output()?;
    if inspect.status.success() {
        println!("Using cached {reference}");
        return Ok(());
    }
    println!("Pulling {reference}");
    check(Command::new("docker").args(["pull", reference]))
}

fn prepare(ledger: bool, builds: bool, coverage: Option<&Coverage>) -> Result<()> {
    println!("Checking Docker");
    check(Command::new("docker").args(["version", "--format", "Docker {{.Server.Version}}"]))
        .map_err(|e| format!("Start Docker and retry. {e}"))?;
    if ledger {
        image(LEDGER)?;
        check(Command::new("docker").args(["tag", LEDGER, &format!("stellar/quickstart:{TAG}")]))?;
    }
    if builds {
        image(BUILDER)?;
        if let Some(coverage) = coverage {
            let mut setup = command(coverage.artifacts.program(
                VERIFY,
                "example",
                "prepare-builds",
            )?);
            coverage.isolate_setup(&mut setup);
            check(&mut setup)?;
        } else {
            check(cargo().args([
                "run",
                "--locked",
                "-p",
                VERIFY,
                "--example",
                "prepare-builds",
            ]))?;
        }
    }
    Ok(())
}

#[derive(Default, Debug, PartialEq)]
struct Totals {
    passed: usize,
    failed: usize,
    ignored: usize,
}
impl Totals {
    fn collect(&mut self, line: &str) {
        let Some(stats) = line
            .strip_prefix("test result: ")
            .and_then(|s| s.split_once(". ").map(|(_, s)| s))
        else {
            return;
        };
        for field in stats.split("; ") {
            let Some((n, label)) = field.split_once(' ') else {
                continue;
            };
            let Ok(n) = n.parse::<usize>() else { continue };
            match label {
                "passed" => self.passed += n,
                "failed" => self.failed += n,
                "ignored" => self.ignored += n,
                _ => {}
            }
        }
    }

    // A serial libtest run prints the case name before a potentially long
    // Docker build. Show that prefix immediately, even without a newline.
    fn stream(&mut self, mut input: impl Read, mut output: impl Write) -> io::Result<()> {
        let mut buf = [0; 8192];
        let mut line = Vec::new();
        loop {
            let n = input.read(&mut buf)?;
            if n == 0 {
                self.collect(String::from_utf8_lossy(&line).trim_end());
                return Ok(());
            }
            output.write_all(&buf[..n])?;
            output.flush()?;
            for part in buf[..n].split_inclusive(|&byte| byte == b'\n') {
                line.extend_from_slice(part);
                if part.ends_with(b"\n") {
                    self.collect(String::from_utf8_lossy(&line).trim_end());
                    line.clear();
                }
            }
        }
    }
}

struct Runner {
    totals: Totals,
    coverage: Option<Coverage>,
}

impl Runner {
    fn run(&mut self, label: &str, command: &mut Command) -> Result<()> {
        println!("\n== {label} ==");
        let start = Instant::now();
        let before = self.totals.passed;
        if let Some(coverage) = &self.coverage {
            coverage.instrument(command);
        }
        let mut child = command.stdout(Stdio::piped()).spawn()?;
        let streamed = self.totals.stream(
            child.stdout.take().expect("piped stdout"),
            io::stdout().lock(),
        );
        let status = child.wait()?;
        streamed?;
        if !status.success() || self.totals.failed != 0 {
            return Err(format!("{label} failed ({status})").into());
        }
        if self.totals.passed == before {
            return Err(format!("No tests ran for {label}. Check the file and filter.").into());
        }
        println!(
            "{label}: {} passed in {:.1}s",
            self.totals.passed - before,
            start.elapsed().as_secs_f64()
        );
        Ok(())
    }

    fn unit(&mut self) -> Result<()> {
        self.run(
            "Workspace and doctests",
            cargo().args(["test", "--locked", "--workspace", "--all-features"]),
        )
    }

    fn suite(&mut self, package: &str, target: &str, filter: &str) -> Result<()> {
        let network = target == "quickstart" && matches!(package, SDK | VERIFY);
        // Rebuilding a single package can replace the CLI binaries that
        // LLVM must read at the end of a combined workspace run.
        let mut cmd = if let Some(coverage) = &self.coverage {
            let artifacts = &coverage.artifacts;
            let test = artifacts.program(package, "test", target)?;
            if network {
                let mut cmd = command(artifacts.program(KIT, "example", "test-network")?);
                cmd.arg("--test-binary").arg(test);
                cmd
            } else {
                let mut cmd = command(test);
                cmd.current_dir(package);
                cmd
            }
        } else if network {
            let mut cmd = cargo();
            cmd.args([
                "run",
                "--locked",
                "-p",
                KIT,
                "--example",
                "test-network",
                "--",
            ]);
            cmd
        } else {
            let mut cmd = cargo();
            cmd.args(["test", "--locked", "--all-features", "-p", package]);
            if target == "lib" {
                cmd.arg("--lib");
            } else {
                cmd.args(["--test", target]);
            }
            cmd.arg("--");
            cmd
        };
        if network {
            cmd.arg("--cached");
            if package == VERIFY {
                cmd.arg("--verify-builds");
            }
        } else {
            cmd.arg("--nocapture");
            if matches!(
                (package, target),
                (KIT, "quickstart")
                    | (VERIFY, "docker" | "public_sources")
                    | (SDK, "public_network")
            ) {
                cmd.args(["--ignored", "--test-threads=1"]);
            }
        }
        if !filter.is_empty() {
            cmd.arg(filter);
        }
        let mut label = format!("{package} / {target}");
        if !filter.is_empty() {
            label.push_str(&format!(" [{}]", filter.trim_end_matches("::")));
        }
        self.run(&label, &mut cmd)
    }

    fn integration(&mut self) -> Result<()> {
        prepare(true, true, self.coverage.as_ref())?;
        self.suite(SDK, "quickstart", "")?;
        self.suite(KIT, "quickstart", "")?;
        self.suite(VERIFY, "docker", "")?;
        self.suite(VERIFY, "quickstart", "")
    }

    fn execute(&mut self, mode: &str) -> Result<()> {
        match mode {
            "test" => {
                self.unit()?;
                self.integration()
            }
            "test-unit" => self.unit(),
            "test-integration" => self.integration(),
            "prepare-quickstart" => prepare(true, false, None),
            "prepare-integration" => prepare(true, true, None),
            "test-quickstart" => {
                prepare(true, false, None)?;
                self.suite(SDK, "quickstart", "")
            }
            "test-public" => {
                self.run(
                    "Live archive",
                    cargo().env("COLIBRI_LIVE_ARCHIVE", "1").args([
                        "test",
                        "--locked",
                        "-p",
                        SDK,
                        "--test",
                        "streaming",
                        "archive::",
                        "--",
                        "--test-threads=3",
                    ]),
                )?;
                self.suite(SDK, "public_network", "")?;
                self.suite(VERIFY, "public_sources", "")
            }
            "test-file" => {
                let selection = Selection::from_path(
                    &env::var("FILE").unwrap_or_default(),
                    &env::var("FILTER").unwrap_or_default(),
                )?;
                let net = selection.target == "quickstart";
                let build = selection.package == VERIFY && (net || selection.target == "docker");
                if net || build {
                    prepare(net, build, None)?;
                }
                self.suite(&selection.package, &selection.target, &selection.filter)
            }
            _ => Err(format!("Unknown test mode {mode}").into()),
        }
    }
}

fn main() -> Result<()> {
    if coverage::compiler_invocation()? {
        return Ok(());
    }
    let mode = env::args()
        .nth(1)
        .ok_or("Choose a test target with make help")?;
    if mode == "report" {
        let path = env::args_os().nth(2).ok_or("Choose an LLVM summary file")?;
        let bytes = std::fs::read(&path)
            .map_err(|err| format!("{}: {err}", std::path::Path::new(&path).display()))?;
        return coverage::print_report(&bytes);
    }
    let start = Instant::now();
    let mut runner = Runner {
        totals: Totals::default(),
        coverage: Coverage::start(&mode)?,
    };
    let result = runner.execute(&mode);
    let totals = runner.totals;
    let verdict = if result.is_ok() { "PASS" } else { "FAIL" };
    println!(
        "\n{mode} {verdict} | {} passed | {} failed | {:.1}s",
        totals.passed,
        totals.failed,
        start.elapsed().as_secs_f64()
    );
    if mode == "test-unit" && totals.ignored > 0 {
        println!(
            "{} tests require separate profiles. Use make test-integration for local services.",
            totals.ignored
        );
    }
    if let Some(coverage) = runner.coverage
        && totals.passed + totals.failed > 0
        && let Err(err) = coverage.report(&mode, result.is_err())
    {
        eprintln!("Coverage failed: {err}");
        return result.and(Err(err));
    }
    result
}

#[cfg(test)]
#[path = "../../../tests/unit/sdk_tests.rs"]
mod tests;
