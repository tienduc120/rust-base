# rust-base

A Rust base for strict DDD and clean-architecture backend services that AI agents extend. Tools check its rules, and a fixture proves each rule fires. `services/example` is the pattern to copy: one aggregate through every layer, with its tests.

The reasons are in [docs/adr/](docs/adr/README.md). What is deliberately not built yet is in [docs/deferred.md](docs/deferred.md).

## Commands

| Need | Command |
| --- | --- |
| Tests, the loop while working | `cargo nextest run -p <crate>` (never `cargo test`, which has no timeout) |
| The lints of one crate, before the pull request is ready | `cargo clippy -p <crate> --all-targets` |
| The quick gates (the pre-commit hook runs them) | `cargo xtask verify --quick` |
| Every gate (CI runs it; logs in `.xtask/logs`) | `cargo xtask verify` |
| Prove every rule fires on its fixture | `cargo xtask rules` |
| Check the toolchain and tools, with install commands | `cargo xtask doctor` |
| Start a service | `cargo xtask new-service <name> --aggregate <Name>` |
| Install the git hooks, once per clone | `lefthook install` |

## How to work

- **Test first.** Write one test, watch it fail for the right reason, then write the code.
- **One behaviour, one test**, at the outermost layer that can show it: a request to the router proves the mapping, the use case, and the domain rule at once. Go further in only for many inputs to one rule, a cause the outer layer hides, or a timeout, cancellation, or race. Delete a test as a double only after you broke the code it guards and another check failed.
- **The full check runs once per change, in CI** (ADR-0014). Work in a draft pull request and mark it ready when it is done. Run `verify` yourself only to reproduce a failure.
- **Before you call work finished, or when asked to review**, go through [docs/reviewing.md](docs/reviewing.md).
- **A new service starts as the untouched copy**: generate it, run its tests (which also updates `Cargo.lock`), commit it, then change the domain test first. Change `services/example` only when every future service should change.

## Rules

- **Never weaken a gate to make a change pass.** The root configs, `gates/`, and `.github/` judge you: fix the cause, and change them only when the user asked for it. A suppression is one `#[expect(lint, reason = "...")]` on one item, and you tell the user about it.
- **A new or changed rule has a fixture** in `gates/fixtures/violations/<id>/`, whose `rule.toml` names the enforcer and the exact rule id. `gates/fixtures/clean/` stays free of findings.
- **A new dependency is the user's decision**: an ADR, its version in the root `Cargo.toml`, and a credit in the README.
- **Credit what you reference** in the README, in the same change. Copied or adapted material needs an MIT, BSD, or Apache-2.0 license and a `NOTICE.md` entry.
- **A `refactor:` commit never changes an existing test line.** A changed expectation is a `fix:` or a `feat:`.
- Conventional Commits, at most 72 characters. Markdown has one paragraph or list item per line.
- Ask before installing anything system-wide.

## Architecture

One bounded context per service in `services/<name>/`, one crate per layer: `api` wires `interfaces` and `infrastructure` to `application`, which uses `domain`. `architecture.toml` holds every allowed edge. Shared technical code is in `platform/`.

Services that need each other meet in contracts (ADR-0017): `services/<name>/contract` holds plain values, and only the `infrastructure` of another service may use it. A program of several services is `apps/<name>`. Add `"apps/*"` to `members` with the first one.

What the gates cannot see:

- Business rules live in the domain, a use case only orchestrates, an adapter only translates, and only `interfaces` picks a status.
- A use case takes and returns plain values. Each layer owns its error enum and keeps the cause (ADR-0011).
- A lookup returns `Option`, and the use case decides what absence means.
- The caller chooses a new id, so a retry meets `AlreadyExists` instead of making a second copy.
- An effect that cannot be rolled back (an email, a call to another service) happens before the write that depends on it or after it commits, never between two writes that must agree. When it fails after the commit, log it and retry it; the use case still succeeded.
- Concurrent work goes through `platform-task`, time through `platform-clock`, serving through `platform-http`.

## Server-only rules

A few rules exist only for backend services. For a desktop app, replace exactly the ones in [docs/desktop-app.md](docs/desktop-app.md), with an ADR, and keep the rest.

## Agent guard

In Claude Code, `cargo xtask hook` runs before every edit and shell command. It asks the user before a committed rule file changes, and refuses skipped git hooks and commands that never return (ADR-0005, ADR-0012). When it refuses, fix the cause instead of finding another way to the same change.

## Things that will surprise you

Add a line when a tool gets something wrong.

- The guard judges paths from the session's directory: `cd elsewhere && rm Cargo.toml` counts as this repository's file.
- clippy reports the resolved path of a banned call (`tokio::task::spawn`, not `tokio::spawn`), so a fixture must expect that one.
- A test cannot name a type from a layer its crate may not depend on. Use the fakes in that layer's `testing` module (`features = ["test-support"]`).
- Cargo reads a `members` glob that matches nothing as a literal path and fails to load the workspace.
- On Windows, a tool installed during the session is not on the shell's PATH until the PATH is reloaded.
