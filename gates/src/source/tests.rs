use super::check;
use crate::workspace::Crate;

#[test]
fn passing_restore_as_a_function_value_is_caught_too_on_its_line() {
    let call = "fn f(ids: Vec<NoteId>) -> Vec<Note> {\n    ids.into_iter().map(Note::restore).collect()\n}\n";
    let application = at("services/billing/application", false);

    let findings = check(
        &application,
        &[("services/billing/application/src/a.rs".to_owned(), call.to_owned())],
    );

    assert_eq!(
        findings.iter().map(|f| (f.rule, f.path.as_str())).collect::<Vec<_>>(),
        vec![("source-restore", "services/billing/application/src/a.rs:2")]
    );
}

#[test]
fn a_program_sees_the_domain_but_may_not_rebuild_an_aggregate() {
    let call = "fn f() -> Note { Note::restore(id(), name()) }\n";

    assert_eq!(
        rules(&at("apps/shop", false), &[("apps/shop/src/main.rs", call)]),
        vec!["source-restore"]
    );
}

#[test]
fn a_test_only_helper_may_rebuild_an_aggregate() {
    let helper = "#[cfg(test)]\nfn sample() -> Note { Note::restore(id(), name()) }\n";
    let application = at("services/billing/application", false);

    assert_eq!(
        rules(&application, &[("services/billing/application/src/a.rs", helper)]),
        Vec::<&str>::new()
    );
}

fn at(rel: &str, no_std: bool) -> Crate {
    Crate {
        name: "x".to_owned(),
        rel: rel.to_owned(),
        deps: vec![],
        lib: None,
        no_std,
    }
}

fn rules(c: &Crate, files: &[(&str, &str)]) -> Vec<&'static str> {
    let files: Vec<(String, String)> = files.iter().map(|(p, s)| ((*p).to_owned(), (*s).to_owned())).collect();
    check(c, &files).into_iter().map(|f| f.rule).collect()
}

const NOTE: &str = r"
#![no_std]
extern crate alloc;
use alloc::string::String;

pub struct NoteId(String);

/// A note someone wrote. agent:aggregate
pub struct Note { id: NoteId, name: String }

impl Note {
    pub fn new(id: NoteId, name: String) -> Result<Self, ()> { Ok(Self { id, name }) }
    pub fn restore(id: NoteId, name: String) -> Self { Self { id, name } }
}

#[cfg(test)]
mod tests;
";

fn domain() -> Crate {
    at("services/billing/domain", true)
}

#[test]
fn an_aggregate_needs_both_constructors() {
    let src = NOTE.replace("pub fn restore(", "pub fn rebuild(");

    let findings = check(&domain(), &[("services/billing/domain/src/lib.rs".to_owned(), src)]);

    assert_eq!(
        findings.iter().map(|f| f.rule).collect::<Vec<_>>(),
        vec!["source-aggregate"]
    );
    assert!(findings[0].message.contains("restore"), "{}", findings[0].message);
}

#[test]
fn a_test_file_may_rebuild_an_aggregate() {
    let call = "fn f() { let _n = Note::restore(id(), name()); }\n";
    let application = at("services/billing/application", false);

    assert_eq!(
        rules(&application, &[("services/billing/application/src/a/tests.rs", call)]),
        Vec::<&str>::new()
    );
    assert_eq!(
        rules(&application, &[("services/billing/application/tests/it.rs", call)]),
        Vec::<&str>::new()
    );
}

#[test]
fn a_no_std_crate_may_not_bring_std_back_outside_tests() {
    let with_std = NOTE.replace("extern crate alloc;", "extern crate alloc;\nextern crate std;");
    let test_std = NOTE.replace(
        "extern crate alloc;",
        "extern crate alloc;\n#[cfg(test)]\nextern crate std;",
    );

    assert_eq!(
        rules(&domain(), &[("services/billing/domain/src/lib.rs", &with_std)]),
        vec!["source-extern-std"]
    );
    assert_eq!(
        rules(&domain(), &[("services/billing/domain/src/lib.rs", &test_std)]),
        Vec::<&str>::new()
    );
}

#[test]
fn a_file_that_does_not_parse_is_a_finding_not_a_pass() {
    let platform = at("platform/clock", false);

    assert_eq!(
        rules(&platform, &[("platform/clock/src/lib.rs", "pub fn f( {")]),
        vec!["source-parse"]
    );
}
