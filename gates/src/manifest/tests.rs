use super::check;
use crate::workspace::Crate;

fn at(rel: &str, name: &str) -> Crate {
    Crate {
        name: name.to_owned(),
        rel: rel.to_owned(),
        deps: vec![],
        lib: None,
        no_std: false,
    }
}

const GOOD_PACKAGE: &str = r#"
[package]
name = "billing-application"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
publish.workspace = true

[lints]
workspace = true
"#;

fn rules(c: &Crate, manifest: &str) -> Vec<&'static str> {
    check(c, &toml::from_str(manifest).unwrap())
        .into_iter()
        .map(|f| f.rule)
        .collect()
}

fn application() -> Crate {
    at("services/billing/application", "billing-application")
}

#[test]
fn a_package_is_named_after_where_it_lives() {
    let c = at("services/billing/application", "billing-app");

    assert_eq!(
        rules(&c, &GOOD_PACKAGE.replace("billing-application", "billing-app")),
        vec!["manifest-name"]
    );
    let platform = at("platform/clock", "clock");
    assert_eq!(
        rules(&platform, &GOOD_PACKAGE.replace("billing-application", "clock")),
        vec!["manifest-name"]
    );
    let program = at("apps/shop", "shop-app");
    assert_eq!(
        rules(&program, &GOOD_PACKAGE.replace("billing-application", "shop-app")),
        vec!["manifest-name"]
    );
}

#[test]
fn an_external_version_belongs_in_the_workspace_not_the_member() {
    let manifest =
        format!("{GOOD_PACKAGE}\n[dependencies]\nserde = \"1\"\n[dev-dependencies]\nrand = {{ version = \"0.10\" }}\n");

    assert_eq!(
        rules(&application(), &manifest),
        vec!["manifest-dependency", "manifest-dependency"]
    );
}

#[test]
fn a_path_dependency_may_only_reach_a_sibling_layer_of_the_same_service() {
    let manifest = format!(
        "{GOOD_PACKAGE}\n[dependencies]\nplatform-clock = {{ path = \"../../../platform/clock\" }}\n\
         orders-domain = {{ path = \"../../orders/domain\" }}\n"
    );

    assert_eq!(
        rules(&application(), &manifest),
        vec!["manifest-dependency", "manifest-dependency"]
    );
}

#[test]
fn target_specific_dependencies_are_held_to_the_same_rule() {
    let manifest = format!("{GOOD_PACKAGE}\n[target.'cfg(unix)'.dependencies]\nlibc = \"0.2\"\n");

    assert_eq!(rules(&application(), &manifest), vec!["manifest-dependency"]);
}
