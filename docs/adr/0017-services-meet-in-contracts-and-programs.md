# 0017 - Services meet in contracts and programs

- **Status**: accepted
- **Date**: 2027-01-02

## Context

The layer rules let no service see another one. That holds while every service is a program of its own and talks over HTTP. A larger desktop app runs several bounded contexts in one process. There the rule left two ways out, and both hide the borders: one large service, or shared types in `platform`, which must know nothing of any service.

## Decision

1. **A service may have a `contract` crate.** It holds the plain values the service shows to others, such as reports and commands. It depends on no other layer, and it is `no_std`.
2. **Only the `infrastructure` of another service may use it**, and translates it into that service's own words. `domain`, `application`, and `interfaces` never see another service.
3. **A program of several services lives in `apps/<name>`.** It is a composition root like `api`, it may use every layer, and nothing depends on it.
4. **Both are settings.** A kind in `architecture.toml` lists the layers of other services it may use under `foreign`. Without the setting, or without the kinds `contract` and `app`, the gates judge as before.
5. **Crates outside the own service come from the workspace**, as platform crates already do, so the root `Cargo.toml` lists every crate that crosses a border.

## Consequences

- Positive: several contexts in one process keep their borders, and a wrong edge fails by name.
- Negative: a value that crosses a border is written twice, in the contract and in the receiver's own words, with a translation between them.
- Neutral: the witness service has no contract, because nothing reads it. Services that run as separate programs still talk over the network.

## Alternatives considered

- **Let `application` use contracts too**: less to write, but then a change in one service reaches the use cases of another.
- **Shared types in `platform`**: it would hold business words, and every service would depend on them.
- **One service with modules**: nothing checks the borders between modules.
