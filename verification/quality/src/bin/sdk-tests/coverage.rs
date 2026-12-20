//! Measure only this invocation. The pinned nightly supports branch counters.
use super::{KIT, Result, SDK, VERIFY, cargo, check};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::{IsTerminal, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tempfile::{NamedTempFile, TempDir};

// Cargo invokes this executable as a compiler wrapper only for workspace
// members. Dependencies keep their normal build and emit no profile data.
pub(super) fn compiler_invocation() -> Result<bool> {
    if env::var_os("RUSTC_WORKSPACE_WRAPPER").as_deref() != Some(env::current_exe()?.as_os_str()) {
        return Ok(false);
    }
    let mut args = env::args_os().skip(1);
    let mut compiler = Command::new(args.next().ok_or("Missing rustc path")?);
    compiler.args(args).arg("-Cinstrument-coverage");
    if env::var_os("COLIBRI_BRANCH_COVERAGE").is_some() {
        compiler.arg("-Zcoverage-options=branch");
    }
    check(&mut compiler)?;
    Ok(true)
}

const PACKAGES: [&str; 4] = [SDK, KIT, "stellar-colibri-bindgen", VERIFY];
const NIGHTLY: &str = "nightly-2026-08-21";

enum Toolchain {
    Active,
    Nightly(Option<PathBuf>),
}

impl Toolchain {
    fn configure(&self, cmd: &mut Command) {
        cmd.env_remove("COLIBRI_BRANCH_COVERAGE");
        if let Self::Nightly(home) = self {
            cmd.env("RUSTUP_TOOLCHAIN", NIGHTLY)
                .env("COLIBRI_BRANCH_COVERAGE", "1");
            if let Some(home) = home {
                cmd.env("RUSTUP_HOME", home);
            }
        }
    }

    fn select() -> Result<Self> {
        if env::var("COLIBRI_TEST_TOOLCHAIN").as_deref() == Ok("active") {
            return Ok(Self::Active);
        }
        let local = env::current_dir()?.join(".local/quality/rustup");
        for home in [Some(local.clone()), None] {
            if home.as_ref().is_some_and(|h| !h.exists()) {
                continue;
            }
            let candidate = Self::Nightly(home);
            if llvm_tools(&candidate).is_ok() {
                return Ok(candidate);
            }
        }
        if env::var("CARGO_NET_OFFLINE").as_deref() == Ok("true") {
            return Err(format!("Missing {NIGHTLY} with LLVM tools. Run once online or use COLIBRI_TEST_TOOLCHAIN=active for region coverage.").into());
        }
        println!("Preparing {NIGHTLY} and LLVM tools in {}", local.display());
        check(Command::new("rustup").env("RUSTUP_HOME", &local).args([
            "toolchain",
            "install",
            NIGHTLY,
            "--profile",
            "minimal",
            "--component",
            "llvm-tools-preview",
            "--no-self-update",
        ]))?;
        Ok(Self::Nightly(Some(local)))
    }
}

pub(super) struct Coverage {
    toolchain: Toolchain,
    tools: PathBuf,
    wrapper: PathBuf,
    target: PathBuf,
    profiles: TempDir,
    pub(super) artifacts: Artifacts,
}

fn llvm_tools(toolchain: &Toolchain) -> Result<PathBuf> {
    let mut rustc = Command::new("rustup");
    toolchain.configure(&mut rustc);
    let output = rustc.args(["which", "rustc"]).output()?;
    if !output.status.success() {
        return Err("Could not locate the active Rust toolchain".into());
    }
    let path = String::from_utf8(output.stdout)?;
    let libdir = Command::new(path.trim())
        .args(["--print", "target-libdir"])
        .output()?;
    let lib = String::from_utf8(libdir.stdout)?;
    let tools = Path::new(lib.trim())
        .parent()
        .ok_or("Missing Rust libdir")?
        .join("bin");
    for name in ["llvm-profdata", "llvm-cov"] {
        if !tools
            .join(format!("{name}{}", env::consts::EXE_SUFFIX))
            .is_file()
        {
            return Err(format!("Missing {name}. Run rustup component add llvm-tools-preview for the active toolchain.").into());
        }
    }
    Ok(tools)
}

#[derive(Default)]
pub(super) struct Artifacts {
    pub(super) objects: BTreeSet<PathBuf>,
    programs: BTreeMap<(String, String, String), PathBuf>,
}

impl Artifacts {
    pub(super) fn program(&self, package: &str, kind: &str, name: &str) -> Result<&Path> {
        self.programs
            .get(&(package.into(), kind.into(), name.into()))
            .map(PathBuf::as_path)
            .ok_or_else(|| format!("Missing workspace {kind} {package}/{name}").into())
    }
}

pub(super) fn artifacts(messages: &[u8]) -> Result<Artifacts> {
    let mut result = Artifacts::default();
    for line in messages.split(|&b| b == b'\n').filter(|l| !l.is_empty()) {
        let event: Value = serde_json::from_slice(line)?;
        if event["reason"] != "compiler-artifact" {
            continue;
        }
        let Some(path) = event["executable"].as_str() else {
            continue;
        };
        let kind = event["target"]["kind"][0]
            .as_str()
            .ok_or("Missing target kind")?;
        if kind != "example" {
            result.objects.insert(path.into());
        }
        if matches!(kind, "test" | "example") {
            // All four workspace packages live in same-named directories.
            // Several crates have a test called quickstart.
            let package = event["manifest_path"]
                .as_str()
                .and_then(|p| Path::new(p).parent()?.file_name()?.to_str())
                .ok_or("Missing workspace package directory")?;
            let name = event["target"]["name"]
                .as_str()
                .ok_or("Missing target name")?;
            let key = (package.into(), kind.into(), name.into());
            if result.programs.insert(key, path.into()).is_some() {
                return Err(format!("Ambiguous workspace {kind} {package}/{name}").into());
            }
        }
    }
    if result.objects.is_empty() {
        return Err("Cargo emitted no SDK test binaries for coverage".into());
    }
    Ok(result)
}

pub(super) fn print_report(bytes: &[u8]) -> Result<()> {
    let data: Value = serde_json::from_slice(bytes)?;
    let color = std::io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none();
    let table = super::table::render(&data, &env::current_dir()?, color)?;
    print!("{table}");
    Ok(())
}

impl Coverage {
    pub(super) fn start(mode: &str) -> Result<Option<Self>> {
        if !matches!(mode, "test" | "test-unit" | "test-integration") {
            return Ok(None);
        }
        let root = env::current_dir()?.join("target");
        let reports = root.join("test-coverage");
        fs::create_dir_all(&reports)?;
        let toolchain = Toolchain::select()?;
        let mut session = Self {
            tools: llvm_tools(&toolchain)?,
            toolchain,
            wrapper: env::current_exe()?,
            target: root.join("sdk-coverage-build"),
            profiles: tempfile::Builder::new().prefix(mode).tempdir_in(reports)?,
            artifacts: Artifacts::default(),
        };
        // Ask Cargo for the current binaries, never glob cached builds. All
        // three profiles measure the same SDK source set, even if a package
        // has no integration cases. --no-run executes no tests.
        println!("\n== Building SDK tests with coverage ==");
        let mut build = cargo();
        session.instrument(&mut build);
        session.isolate_setup(&mut build);
        let output = build
            .args([
                "test",
                "--locked",
                "--workspace",
                "--all-features",
                "--no-run",
                "--message-format=json-render-diagnostics",
            ])
            .stderr(Stdio::inherit())
            .output()?;
        if !output.status.success() {
            return Err(format!("Failed to build SDK tests ({})", output.status).into());
        }
        session.artifacts = artifacts(&output.stdout)?;
        fs::create_dir(session.profiles.path().join("tests"))?;
        Ok(Some(session))
    }

    pub(super) fn isolate_setup(&self, cmd: &mut Command) {
        cmd.env(
            "LLVM_PROFILE_FILE",
            self.profiles.path().join("build/%p-%m.profraw"),
        );
    }

    pub(super) fn instrument(&self, cmd: &mut Command) {
        self.toolchain.configure(cmd);
        cmd.env("RUSTC_WORKSPACE_WRAPPER", &self.wrapper)
            .env("CARGO_TARGET_DIR", &self.target)
            .env(
                "LLVM_PROFILE_FILE",
                self.profiles.path().join("tests/%p-%m.profraw"),
            );
    }

    pub(super) fn report(&self, mode: &str, partial: bool) -> Result<()> {
        let start = std::time::Instant::now();
        let label = if partial { " (partial run)" } else { "" };
        println!("\n== SDK coverage · {mode}{label} ==");
        let dir = self.profiles.path();
        let profile = dir.join("tests.profdata");
        check(
            Command::new(self.tools.join("llvm-profdata"))
                .args(["merge", "-sparse"])
                .arg(dir.join("tests"))
                .arg("-o")
                .arg(&profile),
        )?;
        let mut export = Command::new(self.tools.join("llvm-cov"));
        export
            .args(["export", "--summary-only", "--instr-profile"])
            .arg(profile);
        for object in &self.artifacts.objects {
            export.arg("--object").arg(object);
        }
        export.arg("--sources");
        for package in PACKAGES {
            export.arg(env::current_dir()?.join(package).join("src"));
        }
        let out = export.stderr(Stdio::inherit()).output()?;
        if !out.status.success() {
            return Err(format!("LLVM coverage export failed ({})", out.status).into());
        }
        print_report(&out.stdout)?;
        let parent = dir.parent().expect("workspace coverage directory");
        let suffix = if partial { ".partial" } else { "" };
        let file = parent.join(format!("{mode}{suffix}.json"));
        let mut temp = NamedTempFile::new_in(parent)?;
        temp.write_all(&out.stdout)?;
        temp.persist(&file)?;
        println!(
            "Coverage ready in {:.2}s · {}",
            start.elapsed().as_secs_f64(),
            file.display()
        );
        Ok(())
    }
}
