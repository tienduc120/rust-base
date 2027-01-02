# Using this base for a desktop app

This base targets backend services. Each rule that exists only for that carries a `server-only` comment where it lives. For a desktop app, replace exactly these, with an ADR, and keep every other rule.

| Rule | Where | For a desktop app |
| --- | --- | --- |
| `platform-http` and the `axum::serve` ban | `platform/http`, `clippy.toml` | delete both, and add `axum-serve = "no server"` under `[skip_fixtures]` in `architecture.toml` |
| The `api` kind, an HTTP composition root | `architecture.toml`, `services/example/api` | a program in `apps/<name>` instead: it opens the window and runs the message loop, with `#![windows_subsystem = "windows"]` in `main.rs` |
| Web crates denied in infrastructure | `architecture.toml` (`axum`, `tower-http`, `hyper`) | drop the line |
| `interfaces` maps outcomes to HTTP status | `services/example/interfaces` | map them to UI state and messages; keep the exhaustive `match` |
| `unsafe_code = "forbid"` everywhere | `Cargo.toml` | Win32 and COM calls are `unsafe`: make it `"deny"`, set `unsafe_crate = "platform-windows"` in `architecture.toml`, and lower it once at that crate's root with `#![expect(unsafe_code, reason = "...")]`; every block stays documented (`undocumented_unsafe_blocks`) |
| `platform-task` on tokio, and the spawn bans | `platform/task`, `clippy.toml` | keep them for background work; the UI toolkit's own event loop runs on the main thread, started from the desktop root |
