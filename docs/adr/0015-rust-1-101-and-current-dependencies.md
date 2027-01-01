# 0015 - Rust 1.101 and current dependencies

- **Status**: accepted
- **Date**: 2027-01-01

## Context

The toolchain, the pinned tools, and the crates were one to two releases behind, and cargo-deny refused serde_json 1.0.154 for three advisories (RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659). jiff, syn, and walkdir each had a new major version.

## Decision

1. **Rust 1.101.0** in `rust-toolchain.toml`, and `rust-version = "1.101"`. This moves the pin ADR-0001 set.
2. **Tools**: cargo-nextest 0.9.155, cargo-deny 0.22.3, cargo-shear 1.14.1, typos 1.54.0, lefthook 2.3.3, and zizmor 1.34.0 in CI.
3. **Every crate at its newest version**, including jiff 1, syn 3, and walkdir 3. jiff 1 renamed `Zoned` to `ZonedDateTime`, so the clock ban in `clippy.toml` names the new type; under the old name it would have gone silent.
4. **cargo-shear stays.** Cargo 1.100 reports unused dependencies itself, but it misses an unused dev-dependency, which cargo-shear finds.

## Consequences

- Positive: no open advisory, and jiff's API is now promised stable.
- Negative: every machine installs the new tool versions once (`cargo xtask doctor` prints the commands).
- Neutral: matchit stays at 0.8.4, the version axum requires.

## Alternatives considered

- **Only the patched serde_json**: closes the advisories and leaves the major versions for a larger step later.
- **Cargo's own report instead of cargo-shear**: one tool fewer, and a gap for dev-dependencies.
