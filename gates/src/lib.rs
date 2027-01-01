//! The gates: code that judges changes, and the commands that run it. Protected once committed (AGENTS.md, "Agent
//! guard"). A repository's `xtask` calls [`Command::run`]; its own settings are in `architecture.toml`.

mod arch;
mod commitmsg;
mod doctor;
mod guard;
mod hook;
mod hygiene;
mod manifest;
mod rules;
mod scaffold;
mod source;
mod unsafe_scope;
mod verify;
mod workspace;

use std::fmt;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context as _, Result};

/// The commands every repository has. Put them beside your own with `#[command(flatten)]`.
#[derive(Debug, clap::Subcommand)]
pub enum Command {
    /// Run every gate, once per change (CI does). --quick runs only format, the gates of this tool, and spelling (the
    /// pre-commit hook does).
    Verify {
        #[arg(long)]
        quick: bool,
    },
    /// Prove every rule fires on a fixture that breaks it, and none on clean code.
    Rules,
    /// Check a commit message file (the commit-msg hook calls this).
    Commitmsg {
        file: PathBuf,
        /// Judge a refactor by this commit's diff instead of the staged one (CI passes each pull request commit).
        #[arg(long)]
        commit: Option<String>,
    },
    /// Agent hook: reads Claude Code's tool call as JSON on stdin; exit 2 blocks it.
    Hook {
        #[arg(value_parser = ["pre-edit", "pre-bash"])]
        event: String,
    },
    /// Check the toolchain and the pinned tools; prints the install command for anything missing.
    Doctor,
    /// Start a service by copying the witness services/example under a new name.
    NewService {
        name: String,
        #[arg(long)]
        aggregate: String,
    },
}

impl Command {
    /// Runs the command on the repository that holds `xtask_dir`, the caller's `env!("CARGO_MANIFEST_DIR")`. That is
    /// one level below the root, which holds wherever the command is run from.
    pub fn run(self, xtask_dir: &str) -> ExitCode {
        let root = Path::new(xtask_dir).parent().unwrap_or_else(|| Path::new("."));
        let mut out = io::stdout().lock();
        let result = match self {
            Self::Verify { quick } => verify::run(root, quick, &mut out),
            Self::Rules => rules::run(root, &mut out),
            Self::Commitmsg { file, commit } => {
                commitmsg::run(root, &file, commit.as_deref(), &mut io::stderr().lock())
            }
            Self::Hook { event } => return hook::run(root, &event),
            Self::Doctor => doctor::run(root, &mut out),
            Self::NewService { name, aggregate } => {
                scaffold::new_service(root, &name, &aggregate, &mut out).map(|()| true)
            }
        };
        match result {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::FAILURE,
            Err(e) => {
                // If stderr is gone there is no one left to tell; the exit code still says it failed.
                writeln!(io::stderr(), "xtask: {e:#}").unwrap_or_default();
                ExitCode::FAILURE
            }
        }
    }
}

/// One thing a gate reports. `rule` is the id a fixture in `violations/<id>` proves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Finding {
    pub(crate) path: String,
    pub(crate) rule: &'static str,
    pub(crate) message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {} [{}]", self.path, self.message, self.rule)
    }
}

/// Runs the tool's own gates (layer rules, manifest policy, source rules, and the rules from published guides) over the
/// workspace at `root`.
pub(crate) fn findings(root: &Path) -> Result<Vec<Finding>> {
    let config = arch::load(root)?;
    let crates = workspace::load(root)?;
    let mut found = arch::check(&config, &crates);
    for c in &crates {
        let dir = root.join(&c.rel);
        let manifest = read_manifest(&dir.join("Cargo.toml"))?;
        found.extend(manifest::check(c, &manifest));
        found.extend(hygiene::check_manifest(c, &manifest));
        let files = rust_files(root, &dir)?;
        found.extend(source::check(c, &files));
        found.extend(hygiene::check_crate(c, &files));
        found.extend(unsafe_scope::check(c, &files, config.unsafe_crate.as_deref()));
    }
    found.extend(hygiene::check_root(&read_manifest(&root.join("Cargo.toml"))?));
    found.extend(hygiene::check_environment(hygiene::process_env));
    Ok(found)
}

fn read_manifest(path: &Path) -> Result<toml::Table> {
    toml::from_str(&fs::read_to_string(path)?).with_context(|| format!("parse {}", path.display()))
}

/// Every `.rs` file of a crate as (path relative to `root`, source). The fixtures of this tool break the rules on
/// purpose and are crates of their own.
fn rust_files(root: &Path, dir: &Path) -> Result<Vec<(String, String)>> {
    let mut files = Vec::new();
    let fixtures = root.join("gates").join("fixtures");
    for entry in walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_entry(|e| e.file_name() != "target" && e.path() != fixtures)
    {
        let entry = entry?;
        if entry.path().extension().is_some_and(|e| e == "rs") {
            let rel = entry.path().strip_prefix(root)?.to_string_lossy().replace('\\', "/");
            files.push((rel, fs::read_to_string(entry.path())?));
        }
    }
    Ok(files)
}
