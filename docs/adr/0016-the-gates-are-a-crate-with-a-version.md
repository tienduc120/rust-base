# 0016 - The gates are a crate with a version

- **Status**: accepted
- **Date**: 2027-01-02

## Context

A repository that started from this base owned a copy of the gates: 3,500 to 4,800 lines of Rust and up to 190 fixture files, with their tests. Every copy ran the same tests again, and a fix here reached none of them. The copies differed in three places only: which crate may hold unsafe code, which fixtures do not apply, and the commands the repository adds for itself.

## Decision

1. **The gates, the guard, the generator, and the shared fixtures are one library crate, `gates/`.** `xtask` is a `main.rs` that runs `gates::Command`. A repository with commands of its own flattens that enum into its own.
2. **Another repository depends on a tag**: `gates = { git = "https://github.com/tienduc120/rust-base", tag = "v0.1.0" }`. `Cargo.lock` pins the commit, and `deny.toml` allows this one git source.
3. **The shared fixtures run against the repository that uses them**, with its lint table, `clippy.toml`, and `architecture.toml`, so a loosened rule still fails there by name. A library the fixtures need comes with them when the repository has none. Its own fixtures stay in its `fixtures/violations/`.
4. **What differs is a setting in `architecture.toml`**: `unsafe_crate` names the one crate that may hold unsafe code, and `[skip_fixtures]` lists a shared fixture that does not apply, with the reason. `rules` prints every skip. A skip that names nothing, a fixture that exists twice, and a missing fixture directory are errors.
5. **A new rule or a stricter one raises the minor version**, because it can fail a repository that passed before. A fix raises the patch version.

## Consequences

- Positive: a desktop app moved to the crate kept 449 of its 4,772 lines of xtask and 8 of its 192 fixture files. The tests of the gates run here only.
- Negative: a rule changes here first, and the other repository moves its tag to get it. The first build fetches this repository.
- Neutral: this repository uses the crate by path, so a change to a gate is judged by that same change. The paths in older records (`xtask/src/gates`, `fixtures/`) are now under `gates/`.

## Alternatives considered

- **A program to install**: one more tool and version on every machine, while cargo already fetches, builds, and pins a dependency.
- **A repository of its own**: the gates and the base that proves them would change in two pull requests.
- **Publishing on crates.io**: a promise to strangers about an interface only these repositories use.
