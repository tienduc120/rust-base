//! Proves every rule fires on a deliberately bad fixture and stays silent on a good one (ADR-0002). A rule that
//! nothing proves is advice, not a rule.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context as _, Result, bail, ensure};
use serde::Deserialize;
use serde_json::Value;
use toml_edit::{DocumentMut, Item};

/// `violations/<id>/rule.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Spec {
    /// `clippy` (rustc and clippy diagnostics) or `gates` (this tool's own: arch, manifest, source).
    pub(crate) enforcer: String,
    /// The rule that must fire: for `gates` its exact id, for `clippy` text its diagnostic contains.
    pub(crate) contains: String,
    /// What the rule protects, for a person reading the fixture.
    pub(crate) doc: String,
}

/// One finding from an enforcer, with its path relative to the staged workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Diag {
    pub(crate) enforcer: String,
    pub(crate) path: String,
    pub(crate) text: String,
}

#[derive(Debug)]
pub(crate) struct Outcome {
    pub(crate) id: String,
    pub(crate) pass: bool,
    pub(crate) detail: String,
}

/// A rule and the directory that breaks it on purpose.
pub(crate) struct Fixture {
    pub(crate) id: String,
    pub(crate) dir: PathBuf,
    pub(crate) spec: Spec,
}

/// The fixtures every repository shares. They come with this crate, so a repository proves its own configuration
/// without a copy of them.
const SHARED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");
const CLEAN: &str = "clean";
/// What the shared fixtures depend on, for a repository that does not have it.
const DEPENDENCIES: &str = include_str!("../fixtures/dependencies.toml");
/// Configuration the enforcers read. Without it they would run on their defaults and prove nothing about ours.
const CONFIGS: [&str; 5] = [
    "clippy.toml",
    "rustfmt.toml",
    "architecture.toml",
    "rust-toolchain.toml",
    "Cargo.lock",
];

/// Stages every fixture, shared and the repository's own, and the clean twin as one throwaway workspace with the
/// repository's configuration, runs each enforcer once, and reports per fixture whether its rule fired.
pub(crate) fn run(root: &Path, out: &mut impl Write) -> Result<bool> {
    let skip = super::arch::load(root)?.skip_fixtures;
    for (id, reason) in &skip {
        writeln!(out, "skip  {id}: {reason}")?;
    }
    let shared = Path::new(SHARED);
    let own = root.join("fixtures/violations");
    let own = if own.is_dir() { load(&own)? } else { Vec::new() };
    let fixtures = combine(load(&shared.join("violations"))?, own, &skip)?;
    let stage = stage(root, &shared.join(CLEAN), &fixtures)?;
    let specs: Vec<(String, Spec)> = fixtures.into_iter().map(|f| (f.id, f.spec)).collect();
    let mut diags: Vec<Diag> = super::findings(&stage)?
        .into_iter()
        .map(|f| Diag {
            enforcer: "gates".to_owned(),
            path: f.path,
            text: format!("{}: {}", f.rule, f.message),
        })
        .collect();
    diags.extend(clippy(root, &stage)?);
    let outcomes = judge(&specs, &diags);
    for o in &outcomes {
        let mark = if o.pass { "ok  " } else { "FAIL" };
        writeln!(
            out,
            "{mark}  {}{}",
            o.id,
            if o.pass {
                String::new()
            } else {
                format!("\n      {}", o.detail)
            }
        )?;
    }
    Ok(outcomes.iter().all(|o| o.pass))
}

/// Every fixture in `dir`. A missing directory is an error, so a proof never passes for having nothing to prove.
pub(crate) fn load(dir: &Path) -> Result<Vec<Fixture>> {
    let mut fixtures = Vec::new();
    for entry in fs::read_dir(dir).with_context(|| format!("read {}", dir.display()))? {
        let dir = entry?.path();
        let id = dir.file_name().map_or_default(|n| n.to_string_lossy().into_owned());
        let text = fs::read_to_string(dir.join("rule.toml")).with_context(|| format!("{id}: read rule.toml"))?;
        let spec = toml::from_str(&text).with_context(|| format!("{id}: parse rule.toml"))?;
        fixtures.push(Fixture { id, dir, spec });
    }
    Ok(fixtures)
}

/// The shared fixtures without the skipped ones, and the repository's own. A skip that names nothing, or a fixture
/// that exists twice, is an error: either would hide that a rule is not proven.
pub(crate) fn combine(
    shared: Vec<Fixture>,
    own: Vec<Fixture>,
    skip: &BTreeMap<String, String>,
) -> Result<Vec<Fixture>> {
    for id in skip.keys() {
        ensure!(
            shared.iter().any(|f| f.id == *id),
            "architecture.toml skips `{id}`, which is not a shared fixture"
        );
    }
    let mut fixtures: Vec<Fixture> = shared.into_iter().filter(|f| !skip.contains_key(&f.id)).collect();
    for f in own {
        ensure!(
            !fixtures.iter().any(|s| s.id == f.id),
            "fixtures/violations/{} repeats a shared fixture; delete it, or skip the shared one in architecture.toml",
            f.id
        );
        fixtures.push(f);
    }
    fixtures.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(fixtures)
}

fn stage(root: &Path, clean: &Path, fixtures: &[Fixture]) -> Result<PathBuf> {
    let stage = root.join(".xtask/stage");
    if stage.exists() {
        fs::remove_dir_all(&stage).context("clear .xtask/stage")?;
    }
    let mut members = Vec::new();
    for f in fixtures {
        copy_tree(&f.dir, &stage.join(&f.id), &stage, &mut members)?;
    }
    copy_tree(clean, &stage.join(CLEAN), &stage, &mut members)?;
    for config in CONFIGS {
        if root.join(config).exists() {
            fs::copy(root.join(config), stage.join(config)).with_context(|| format!("stage {config}"))?;
        }
    }
    let manifest = fs::read_to_string(root.join("Cargo.toml"))?;
    fs::write(stage.join("Cargo.toml"), staged_manifest(root, &manifest, &members)?)?;
    Ok(stage)
}

fn copy_tree(from: &Path, to: &Path, stage: &Path, members: &mut Vec<String>) -> Result<()> {
    for entry in walkdir::WalkDir::new(from)
        .into_iter()
        .filter_entry(|e| e.file_name() != "target")
    {
        let entry = entry?;
        let dest = to.join(entry.path().strip_prefix(from)?);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&dest)?;
        } else {
            fs::copy(entry.path(), &dest)?;
            if entry.file_name() == "Cargo.toml"
                && let Some(dir) = dest.parent()
            {
                members.push(dir.strip_prefix(stage)?.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    Ok(())
}

/// The repository's workspace table with the fixtures as members, platform paths made absolute, and the libraries of
/// the shared fixtures that the repository lacks.
pub(crate) fn staged_manifest(root: &Path, manifest: &str, members: &[String]) -> Result<String> {
    let mut doc: DocumentMut = manifest.parse().context("parse the root Cargo.toml")?;
    let workspace = doc
        .get_mut("workspace")
        .and_then(Item::as_table_mut)
        .context("the root Cargo.toml has no [workspace]")?;
    workspace.insert(
        "members",
        toml_edit::value(members.iter().collect::<toml_edit::Array>()),
    );
    let deps = workspace
        .entry("dependencies")
        .or_insert_with(toml_edit::table)
        .as_table_like_mut()
        .context("[workspace.dependencies] is not a table")?;
    for (_, spec) in deps.iter_mut() {
        let Some(spec) = spec.as_table_like_mut() else { continue };
        if let Some(path) = spec.get("path").and_then(Item::as_str).map(str::to_owned) {
            let absolute = root.join(path).to_string_lossy().replace('\\', "/");
            spec.insert("path", toml_edit::value(absolute));
        }
    }
    let needed: DocumentMut = DEPENDENCIES.parse().context("parse fixtures/dependencies.toml")?;
    for (name, spec) in needed.iter() {
        if !deps.contains_key(name) {
            deps.insert(name, spec.clone());
        }
    }
    Ok(doc.to_string())
}

fn clippy(root: &Path, stage: &Path) -> Result<Vec<Diag>> {
    let output = Command::new("cargo")
        .args([
            "clippy",
            "--workspace",
            "--all-targets",
            "--keep-going",
            "--message-format=json",
            "--quiet",
        ])
        .current_dir(stage)
        .env("CARGO_TARGET_DIR", root.join("target/rules"))
        .output()
        .context("run cargo clippy on the staged fixtures")?;
    let diags = parse_clippy(&String::from_utf8_lossy(&output.stdout));
    if diags.is_empty() && !output.status.success() {
        bail!(
            "cargo clippy failed before reporting anything:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(diags)
}

pub(crate) fn parse_clippy(out: &str) -> Vec<Diag> {
    out.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|v| v.get("reason").and_then(Value::as_str) == Some("compiler-message"))
        .filter_map(|v| {
            let message = v.get("message")?;
            let spans = message.get("spans")?.as_array()?;
            let primary = spans
                .iter()
                .find(|s| s.get("is_primary").and_then(Value::as_bool) == Some(true))?;
            let path = primary.get("file_name")?.as_str()?.replace('\\', "/");
            let text = message.get("message").and_then(Value::as_str).unwrap_or_default();
            let text = match message.get("code").and_then(|c| c.get("code")).and_then(Value::as_str) {
                Some(code) => format!("{code}: {text}"),
                None => text.to_owned(),
            };
            Some(Diag {
                enforcer: "clippy".to_owned(),
                path,
                text,
            })
        })
        .collect()
}

pub(crate) fn judge(specs: &[(String, Spec)], diags: &[Diag]) -> Vec<Outcome> {
    let under = |id: &str| {
        let prefix = format!("{id}/");
        diags
            .iter()
            .filter(move |d| d.path.starts_with(&prefix))
            .collect::<Vec<_>>()
    };
    let mut outcomes: Vec<Outcome> = specs
        .iter()
        .map(|(id, spec)| {
            let here = under(id);
            let pass = here
                .iter()
                .any(|d| d.enforcer == spec.enforcer && names_rule(d, &spec.contains));
            let detail = format!(
                "{} -- expected {} to report `{}` here; it reported: {}",
                spec.doc,
                spec.enforcer,
                spec.contains,
                seen(&here)
            );
            Outcome {
                id: id.clone(),
                pass,
                detail,
            }
        })
        .collect();
    let clean = under(CLEAN);
    let detail = format!("the clean twin must have no findings; it has: {}", seen(&clean));
    outcomes.push(Outcome {
        id: CLEAN.to_owned(),
        pass: clean.is_empty(),
        detail,
    });
    outcomes
}

/// A `gates` finding starts with its rule id. Searching the whole text would also match a crate named after the rule.
fn names_rule(d: &Diag, rule: &str) -> bool {
    if d.enforcer == "gates" {
        d.text.split_once(": ").is_some_and(|(id, _)| id == rule)
    } else {
        d.text.contains(rule)
    }
}

fn seen(diags: &[&Diag]) -> String {
    if diags.is_empty() {
        return "nothing".to_owned();
    }
    diags
        .iter()
        .take(3)
        .map(|d| format!("[{}] {} {}", d.enforcer, d.path, d.text))
        .collect::<Vec<_>>()
        .join("; ")
}

#[cfg(test)]
mod tests;
