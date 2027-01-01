//! Unsafe code lives in one crate, the one `unsafe_crate` in architecture.toml names. Everywhere else the
//! `unsafe_code` lint keeps an unsafe block a compile error, so this rule refuses whatever lowers that lint.

use proc_macro2::{Delimiter, Span, TokenStream, TokenTree};
use syn::ext::IdentExt as _;
use syn::visit::{self, Visit};
use syn::{Attribute, Meta};

use super::Finding;
use super::workspace::Crate;

/// Lint levels that keep `unsafe_code` an error; named under any other level, it is lowered.
const RAISING: [&str; 2] = ["deny", "forbid"];

/// `files` are (path relative to the repository, source) pairs of one crate.
pub(crate) fn check(c: &Crate, files: &[(String, String)], unsafe_crate: Option<&str>) -> Vec<Finding> {
    if unsafe_crate == Some(c.name.as_str()) {
        return Vec::new();
    }
    let mut v = Lowering {
        home: unsafe_crate.unwrap_or("the crate architecture.toml names in `unsafe_crate` (none so far)"),
        file: "",
        found: Vec::new(),
    };
    for (path, src) in files {
        // A file that does not parse is the source rules' finding, not this one's.
        let Ok(file) = syn::parse_file(src) else { continue };
        v.file = path;
        v.visit_file(&file);
    }
    v.found
}

/// Walks every item, test code included, since `#[cfg(test)]` code compiles under the same lint levels. A lint
/// attribute is judged by its tokens, and a macro by its body and its arguments, which syn leaves unparsed, so a level
/// or a lint name handed through a macro is caught too. Code a build script generates or a dependency's procedural
/// macro emits is not seen.
struct Lowering<'a> {
    home: &'a str,
    file: &'a str,
    found: Vec<Finding>,
}

impl Lowering<'_> {
    fn push(&mut self, at: Span) {
        let message = format!(
            "unsafe code lives only in {}: elsewhere `unsafe_code` is named only inside deny(..) or forbid(..), test \
             code and macros included; put the unsafe call behind a safe function there",
            self.home
        );
        self.found.push(Finding {
            path: format!("{}:{}", self.file, at.start().line),
            rule: "unsafe-scope",
            message,
        });
    }
}

impl<'ast> Visit<'ast> for Lowering<'_> {
    fn visit_attribute(&mut self, i: &'ast Attribute) {
        if let Meta::List(list) = &i.meta
            && let Some(at) = lowered_at(list.tokens.clone(), is_raising(&list.path))
        {
            self.push(at);
        }
        // Goes on into a macro written as an attribute's value.
        visit::visit_attribute(self, i);
    }

    fn visit_macro(&mut self, i: &'ast syn::Macro) {
        if let Some(at) = lowered_at(i.tokens.clone(), false) {
            self.push(at);
        }
        visit::visit_macro(self, i);
    }
}

fn is_raising(path: &syn::Path) -> bool {
    path.get_ident()
        .is_some_and(|level| RAISING.contains(&level.unraw().to_string().as_str()))
}

/// Where `unsafe_code` is named in `tokens` other than directly inside `deny(..)` or `forbid(..)`, at any depth;
/// `raising` says whether `tokens` are the inside of one. A raw `r#` does not hide a name, and a `reason` string that
/// mentions the lint is a literal, not a name.
fn lowered_at(tokens: TokenStream, raising: bool) -> Option<Span> {
    let mut previous: Option<String> = None;
    for token in tokens {
        let found = match token {
            TokenTree::Ident(ident) => {
                let word = ident.unraw().to_string();
                let found = (word == "unsafe_code" && !raising).then(|| ident.span());
                previous = Some(word);
                found
            }
            TokenTree::Group(group) => {
                let raises = group.delimiter() == Delimiter::Parenthesis
                    && previous.as_deref().is_some_and(|level| RAISING.contains(&level));
                previous = None;
                lowered_at(group.stream(), raises)
            }
            TokenTree::Punct(_) | TokenTree::Literal(_) => {
                previous = None;
                None
            }
        };
        if found.is_some() {
            return found;
        }
    }
    None
}

#[cfg(test)]
mod tests;
