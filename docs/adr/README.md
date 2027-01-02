# Architecture decisions

One file per decision, numbered, never edited after acceptance (supersede it with a new record instead).

| # | Title | Status |
| --- | --- | --- |
| [0001](0001-foundations.md) | Foundations | accepted; the versions in decision 2 moved by 0015 |
| [0002](0002-gates-proven-by-fixtures.md) | Gates, proven by fixtures | accepted; decisions 1 and 4 superseded by 0014 |
| [0003](0003-git-hooks.md) | Git hooks | accepted; decisions 2 and 4 superseded by 0014 |
| [0004](0004-lint-policy.md) | Lint policy: deny everything, suppress one item with a reason | accepted |
| [0005](0005-agent-guard.md) | Agent guard | accepted; decision 4 superseded by 0012 |
| [0006](0006-the-domain-is-no-std.md) | The domain is no_std | accepted |
| [0007](0007-ports-use-cases-and-aggregates.md) | Ports, use cases, and aggregates | accepted |
| [0008](0008-supply-chain.md) | Supply chain | accepted; `verify --full` is `verify` since 0014 |
| [0009](0009-supervised-tasks-clock-and-http.md) | Supervised tasks, the clock port, and the HTTP server | accepted |
| [0010](0010-the-service-generator-copies-the-witness.md) | The service generator copies the witness | accepted |
| [0011](0011-errors-are-values-owned-by-the-layer-that-raises-them.md) | Errors are values owned by the layer that raises them | accepted |
| [0012](0012-protected-changes-are-approved-in-the-permission-prompt.md) | Protected changes are approved in the permission prompt | accepted |
| [0013](0013-rules-from-published-rust-guides.md) | Rules from published Rust guides | accepted; the advice in decision 7 is now in `docs/reviewing.md` |
| [0014](0014-one-full-check-per-change.md) | One full check per change | accepted |
| [0015](0015-rust-1-101-and-current-dependencies.md) | Rust 1.101 and current dependencies | accepted |
| [0016](0016-the-gates-are-a-crate-with-a-version.md) | The gates are a crate with a version | accepted |
| [0017](0017-services-meet-in-contracts-and-programs.md) | Services meet in contracts and programs | accepted |

Needs an ADR first: a new external dependency, a hosted service, the toolchain pin or a pinned tool moving, a change to a published contract, or a gate added, loosened, or removed.

When the choice is the user's, give them the options and a recommendation before you write. A record follows the shape of the ones above, holds one decision, puts each rule in a form a tool or a reviewer can check, and names its real cost. It stays `proposed` until the user agrees. To replace a decision, set the old record's status here and in its file.
