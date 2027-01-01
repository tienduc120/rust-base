use super::{Config, check};
use crate::gates::workspace::{Crate, Dep};

// The real rules: a test here breaks when architecture.toml changes, which is the point of protecting it.
fn config() -> Config {
    toml::from_str(include_str!("../../../../architecture.toml")).unwrap()
}

fn krate(rel: &str, name: &str, deps: &[&str]) -> Crate {
    let deps = deps
        .iter()
        .map(|d| Dep {
            name: (*d).to_owned(),
            dev: false,
        })
        .collect();
    let no_std = rel.ends_with("/domain");
    Crate {
        name: name.to_owned(),
        rel: rel.to_owned(),
        deps,
        lib: None,
        no_std,
    }
}

fn service(svc: &str) -> Vec<Crate> {
    let p = format!("services/{svc}");
    vec![
        krate(&format!("{p}/domain"), &format!("{svc}-domain"), &["thiserror", "jiff"]),
        krate(
            &format!("{p}/application"),
            &format!("{svc}-application"),
            &[&format!("{svc}-domain"), "platform-clock"],
        ),
        krate(
            &format!("{p}/infrastructure"),
            &format!("{svc}-infrastructure"),
            &[&format!("{svc}-domain"), &format!("{svc}-application"), "tokio"],
        ),
        krate(
            &format!("{p}/interfaces"),
            &format!("{svc}-interfaces"),
            &[&format!("{svc}-application"), "axum"],
        ),
        krate(
            &format!("{p}/api"),
            &format!("{svc}-api"),
            &[
                &format!("{svc}-infrastructure"),
                &format!("{svc}-interfaces"),
                "platform-http",
            ],
        ),
        krate("platform/clock", "platform-clock", &["jiff"]),
        krate("platform/http", "platform-http", &["axum"]),
        krate("xtask", "xtask", &["anyhow"]),
    ]
}

fn rules(crates: &[Crate]) -> Vec<&'static str> {
    check(&config(), crates).into_iter().map(|f| f.rule).collect()
}

fn with_dep(mut crates: Vec<Crate>, name: &str, dep: &str, dev: bool) -> Vec<Crate> {
    let c = crates.iter_mut().find(|c| c.name == name).unwrap();
    c.deps.push(Dep {
        name: dep.to_owned(),
        dev,
    });
    crates
}

#[test]
fn interfaces_may_not_reach_past_the_application_into_the_domain() {
    let crates = with_dep(service("billing"), "billing-interfaces", "billing-domain", false);

    assert_eq!(rules(&crates), vec!["arch-layer"]);
}

#[test]
fn a_test_only_edge_still_obeys_the_layers() {
    let crates = with_dep(service("billing"), "billing-interfaces", "billing-domain", true);

    assert_eq!(rules(&crates), vec!["arch-layer"]);
}

#[test]
fn platform_code_knows_nothing_of_any_service() {
    let crates = with_dep(service("billing"), "platform-http", "billing-application", false);

    assert_eq!(rules(&crates), vec!["arch-layer"]);
}

#[test]
fn an_external_test_crate_is_free_for_dev_dependencies() {
    let crates = with_dep(service("billing"), "billing-domain", "proptest", true);

    assert_eq!(rules(&crates), Vec::<&str>::new());
}

#[test]
fn interfaces_may_not_touch_the_database_driver() {
    let crates = with_dep(service("billing"), "billing-interfaces", "sqlx", false);

    assert_eq!(rules(&crates), vec!["arch-external-deny"]);
}

#[test]
fn a_crate_outside_the_known_places_or_with_an_unknown_layer_is_reported() {
    let mut crates = service("billing");
    crates.push(krate("libs/helper", "helper", &[]));
    crates.push(krate("services/billing/widgets", "billing-widgets", &[]));

    assert_eq!(rules(&crates), vec!["arch-location", "arch-location"]);
}
