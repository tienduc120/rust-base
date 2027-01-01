use super::check;
use crate::workspace::Crate;

fn named(name: &str) -> Crate {
    Crate {
        name: name.to_owned(),
        rel: "anywhere".to_owned(),
        deps: Vec::new(),
        lib: None,
        no_std: false,
    }
}

/// How many findings `src` gets in `platform-clock`, when `platform-windows` is the one crate with unsafe code.
fn findings(src: &str) -> usize {
    let files = [("src/lib.rs".to_owned(), src.to_owned())];
    check(&named("platform-clock"), &files, Some("platform-windows")).len()
}

#[test]
fn only_the_named_crate_may_lower_unsafe_code_and_none_may_when_none_is_named() {
    let files = [(
        "platform/windows/src/lib.rs".to_owned(),
        "//! Win32.\n#![expect(unsafe_code, reason = \"Win32\")]\n".to_owned(),
    )];
    let windows = named("platform-windows");

    assert_eq!(check(&windows, &files, Some("platform-windows")), Vec::new());
    let found = check(&windows, &files, None);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, "platform/windows/src/lib.rs:2");
}

#[test]
fn every_way_of_lowering_unsafe_code_is_caught() {
    let lowered = [
        "#[expect(unsafe_code, reason = \"x\")]\nfn f() {}\n",
        "#[allow(unsafe_code, reason = \"x\")]\nfn f() {}\n",
        "#[warn(unsafe_code)]\nfn f() {}\n",
        // Behind a condition, at any depth.
        "#[cfg_attr(windows, expect(unsafe_code, reason = \"x\"))]\nfn f() {}\n",
        "#[cfg_attr(windows, cfg_attr(test, allow(dead_code, unsafe_code)))]\nfn f() {}\n",
        // In test code, which the other source rules skip.
        "#[cfg(test)]\n#[expect(unsafe_code, reason = \"x\")]\nmod tests;\n",
        "struct S;\nimpl S {\n    #[cfg(test)]\n    #[expect(unsafe_code, reason = \"x\")]\n    fn helper() {}\n}\n",
        // Behind a raw identifier.
        "#[expect(r#unsafe_code, reason = \"x\")]\nfn f() {}\n",
        "#[r#expect(unsafe_code, reason = \"x\")]\nfn f() {}\n",
        // In a macro's body or its arguments.
        "macro_rules! m { () => { #[expect(unsafe_code, reason = \"x\")] fn f() {} }; }\n",
        "macro_rules! m { ($lint:ident) => { #[expect($lint, reason = \"x\")] fn f() {} }; }\nm!(unsafe_code);\n",
        "macro_rules! m { ($level:ident) => { #[$level(unsafe_code)] fn f() {} }; }\nm!(expect);\n",
    ];

    for src in lowered {
        assert_eq!(findings(src), 1, "{src}");
    }
}

#[test]
fn raising_unsafe_code_or_lowering_another_lint_is_fine() {
    let fine = [
        "#[deny(unsafe_code)]\nfn f() {}\n",
        "#[forbid(unsafe_code)]\nfn f() {}\n",
        "#[r#deny(unsafe_code)]\nfn f() {}\n",
        "#[cfg_attr(test, forbid(unsafe_code))]\nfn f() {}\n",
        "#[expect(clippy::indexing_slicing, reason = \"x\")]\nfn f() {}\n",
        "#[cfg_attr(windows, expect(dead_code, reason = \"unsafe_code is not lowered here\"))]\nfn f() {}\n",
        "macro_rules! m { () => { #[deny(unsafe_code)] fn f() {} }; }\n",
        "fn f() { tracing::info!(reason = \"unsafe_code\", \"logged\"); }\n",
    ];

    for src in fine {
        assert_eq!(findings(src), 0, "{src}");
    }
}
