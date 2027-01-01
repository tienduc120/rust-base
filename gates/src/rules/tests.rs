use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{Diag, Fixture, Spec, combine, judge, parse_clippy, staged_manifest};

fn spec(id: &str, enforcer: &str, contains: &str) -> (String, Spec) {
    (
        id.to_owned(),
        Spec {
            enforcer: enforcer.to_owned(),
            contains: contains.to_owned(),
            doc: String::new(),
        },
    )
}

fn diag(enforcer: &str, path: &str, text: &str) -> Diag {
    Diag {
        enforcer: enforcer.to_owned(),
        path: path.to_owned(),
        text: text.to_owned(),
    }
}

#[test]
fn clippy_json_becomes_one_diag_per_compiler_message_with_its_primary_file() {
    let out = r#"{"reason":"compiler-artifact","target":{}}
{"reason":"compiler-message","message":{"code":{"code":"clippy::unwrap_used"},"message":"used `unwrap()` on a `Result` value","spans":[{"file_name":"no-unwrap\\platform\\no-unwrap\\src\\lib.rs","is_primary":true}]}}
{"reason":"compiler-message","message":{"code":null,"message":"3 warnings emitted","spans":[]}}
not json at all
"#;

    let diags = parse_clippy(out);

    assert_eq!(
        diags,
        vec![diag(
            "clippy",
            "no-unwrap/platform/no-unwrap/src/lib.rs",
            "clippy::unwrap_used: used `unwrap()` on a `Result` value"
        )]
    );
}

#[test]
fn a_fixture_passes_only_when_its_own_enforcer_reports_the_expected_text_under_its_directory() {
    let specs = vec![
        spec("no-unwrap", "clippy", "clippy::unwrap_used"),
        spec("arch-layer", "gates", "arch-layer"),
    ];
    let diags = vec![
        diag(
            "clippy",
            "no-unwrap/platform/no-unwrap/src/lib.rs",
            "clippy::unwrap_used: used unwrap",
        ),
        diag(
            "clippy",
            "arch-layer/services/b/domain/Cargo.toml",
            "arch-layer: wrong enforcer",
        ),
    ];

    let outcomes = judge(&specs, &diags);

    assert_eq!(
        outcomes.iter().map(|o| (o.id.as_str(), o.pass)).collect::<Vec<_>>(),
        vec![("no-unwrap", true), ("arch-layer", false), ("clean", true),]
    );
}

#[test]
fn the_clean_twin_fails_on_any_finding_from_any_enforcer() {
    let diags = vec![diag(
        "gates",
        "clean/services/b/domain/src/lib.rs:3",
        "source-restore: ...",
    )];

    let outcomes = judge(&[], &diags);

    assert!(!outcomes[0].pass, "{outcomes:?}");
    assert!(
        outcomes[0].detail.contains("source-restore"),
        "says what fired: {}",
        outcomes[0].detail
    );
}

#[test]
fn a_fixture_whose_directory_shares_a_prefix_with_another_is_not_credited_with_its_findings() {
    let specs = vec![spec("arch", "gates", "arch-layer")];
    let diags = vec![diag(
        "gates",
        "arch-layer/services/b/domain/Cargo.toml",
        "arch-layer: x",
    )];

    assert!(!judge(&specs, &diags)[0].pass);
}

fn fixtures(ids: &[&str]) -> Vec<Fixture> {
    ids.iter()
        .map(|id| Fixture {
            id: (*id).to_owned(),
            dir: PathBuf::new(),
            spec: spec(id, "gates", id).1,
        })
        .collect()
}

fn combined(shared: &[&str], own: &[&str], skip: &[&str]) -> Result<Vec<String>, String> {
    let skip: BTreeMap<String, String> = skip.iter().map(|id| ((*id).to_owned(), "why".to_owned())).collect();
    combine(fixtures(shared), fixtures(own), &skip)
        .map(|found| found.into_iter().map(|f| f.id).collect())
        .map_err(|e| e.to_string())
}

#[test]
fn a_repository_adds_its_own_fixtures_and_skips_or_replaces_shared_ones() {
    assert_eq!(
        combined(&["spawn", "axum-serve", "arch-layer"], &["my-rule"], &["axum-serve"]),
        Ok(vec!["arch-layer".to_owned(), "my-rule".to_owned(), "spawn".to_owned()])
    );
    assert_eq!(
        combined(&["spawn"], &["spawn"], &["spawn"]),
        Ok(vec!["spawn".to_owned()]),
        "a skipped fixture can be replaced"
    );
}

#[test]
fn a_skip_that_names_nothing_and_a_repeated_fixture_are_errors() {
    let unknown = combined(&["spawn"], &[], &["spawned"]).unwrap_err();
    assert!(unknown.contains("`spawned`"), "{unknown}");

    let repeated = combined(&["spawn"], &["spawn"], &[]).unwrap_err();
    assert!(repeated.contains("repeats a shared fixture"), "{repeated}");
}

#[test]
fn another_rule_that_mentions_the_expected_one_does_not_count() {
    let specs = vec![spec("arch-platform", "gates", "arch-platform")];
    let diags = vec![diag(
        "gates",
        "arch-platform/services/arch-platform/application/Cargo.toml",
        "manifest-dependency: path dependency `platform-arch-platform-net` may only reach a sibling layer",
    )];

    assert!(!judge(&specs, &diags)[0].pass);
}

#[test]
fn a_missing_fixture_directory_is_an_error_not_an_empty_proof() {
    assert!(super::load(Path::new("no/such/directory")).is_err());
}

#[test]
fn the_stage_adds_a_library_the_shared_fixtures_need_only_when_the_repository_has_none() {
    let repository = "[workspace]\nmembers = [\"xtask\"]\n[workspace.dependencies]\ntracing = \"=0.1.45\"\n";

    let staged = staged_manifest(Path::new("repo"), repository, &["a".to_owned()]).unwrap();

    let staged: toml::Table = staged.parse().unwrap();
    let libraries = staged["workspace"]["dependencies"].as_table().unwrap();
    assert!(libraries.contains_key("anyhow"), "{libraries:?}");
    assert_eq!(libraries["tracing"].as_str(), Some("=0.1.45"));
}
