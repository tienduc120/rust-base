# 0014 - One full check per change

- **Status**: accepted
- **Date**: 2027-01-01

## Context

One change met the same gates up to four times: clippy and the tests at every commit, the full check at every push, the full check again on the pull request, and once more on `main` after the merge. The last run repeated the one before it, because GitHub checks a pull request already merged with `main`. Agents ship many small changes, so the repeats were most of the waiting and, in a private repository, most of the bill.

The tests repeated themselves too. Seventeen unit tests of xtask's gates proved what a fixture already proves. And one fixture proved nothing: with the `arch-platform` rule turned off, its fixture still passed, because another rule's message mentions a crate whose name contains `arch-platform`.

## Decision

1. **Two levels.** `cargo xtask verify --quick` runs rustfmt, xtask's own gates, and typos. `cargo xtask verify` runs everything: those, strict clippy, nextest, cargo-deny, cargo-shear, rustdoc with warnings denied, and the rules proof.
2. **The pre-commit hook runs `--quick`**, and there is no pre-push hook. While working, run the tests of the crate you change.
3. **CI runs `verify` once per change**, on Linux and Windows, on a pull request to `main` that is ready for review. A draft waits, and nothing runs after the merge. A push to a pull request that is already ready is a new change, so it is checked again.
4. **CI also runs weekly on `main`**, to catch an advisory published against code that did not change and to keep the build cache pull requests start from.
5. **The commit-message check and the workflow audit are steps of the Linux job**, not jobs of their own: each job is billed by the started minute.
6. **One behaviour, one test**, at the outermost layer that can show it. An inner layer gets a test only for what the outer one cannot show. For a gate the fixture is the test; a unit test covers only a case no fixture stages.
7. **A test is deleted as a double only after the code it guards was broken on purpose and another check failed.**
8. **A `gates` fixture names the exact rule id**, and the proof compares it with the finding's id instead of searching the finding's text.

This replaces decisions 1 and 4 of ADR-0002 and decisions 2 and 4 of ADR-0003.

## Consequences

- Positive: a commit waits for about a second, a change is fully checked once per system, and a fixture can no longer pass on another rule's finding.
- Negative: a clippy finding or a test broken in another crate shows on the pull request, not at the commit. Two pull requests that each pass can still break `main` together; the next pull request or the weekly run shows it. A direct push to `main` is not checked until the weekly run, so a repository needs a ruleset that requires a pull request with the checks `verify (ubuntu-latest)` and `verify (windows-latest)`.
- Negative: changing the base branch of a ready pull request starts no run; close and reopen it.
- Neutral: `cargo xtask verify` still runs the full check by hand, for a repository without CI.

## Alternatives considered

- **Keep the run after the merge**: it repeats the pull request's run on the same code.
- **A merge queue**, which closes the gap between two pull requests: GitHub offers it only to organisations.
- **Path filters on the workflow**: a required check whose workflow is filtered out stays pending and blocks the merge.
- **Only the tests a change can affect, in CI**: worth it once the full run is slow; today it takes about a minute.
