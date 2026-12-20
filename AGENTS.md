# AGENTS.md

## What this repo is
Learning project: a text-based RPG in Rust built to teach Rust "OOP" (traits, composition, ownership, `dyn`). The game is **not implemented yet** — `src/main.rs` is still the hello-world stub. The full spec lives in `GUIDE.md` (French, ~4400 lines); read the relevant section before writing game code.

## Authoritative sources
- `GUIDE.md` — architecture, module APIs, game design, implementation phases, conventions. If code and guide diverge during implementation, reconcile deliberately; don't silently contradict it.
- `Cargo.toml` — package is `rust-tale` (crate `rust_tale`), edition 2024, **no dependencies declared yet**; Phase 0 adds the dependencies listed in `GUIDE.md` §1.3.

## Workflow
- Implement **phase by phase** per `GUIDE.md` §8 (Phase 0 → 5). The user reviews each phase before the next; do not build the whole game in one pass.
- Wait for the user's explicit green light before starting Phase 0.
- Each phase must end green: `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`.

## Conventions
- Language: code identifiers in English; doc comments, code comments, user-facing game text and docs in **French**.
- Required comment markers in game code: `// CONCEPT:`, `// WHY:`, `// ALTERNATIVE:`, `// WARNING:`, `// EXERCICE:`, `// RUST BOOK:` plus `///` rustdoc and `//!` module docs (see `GUIDE.md` §0.3, §10.2). Comments explain *why*, not *what*.
- Every public item gets rustdoc; modules get a `//!` header.

## Architecture decisions (GUIDE.md §5.4) — do not contradict
- No inheritance: `Player`/`Enemy` **embed** `Character`; shared behavior via `Entity`/`Combatant` traits + explicit delegation.
- Quests/events use IDs (`LocationId`, `NpcId`), not `&World` references; keep lifetimes out of game state.
- Inventory items are an enum of trait objects: `InventoryItem::{Equippable(Box<dyn Equippable>), Consumable(Box<dyn Consumable>), Quest(..)}` — no `Any`/downcasting.
- No `Rc<RefCell<..>>` in the core; resolve borrow conflicts by field splitting (`let Player { character, inventory, .. } = self`) or passing `&mut Player` per action.
- I/O is injected: `Game::run_with(input: impl BufRead, output: impl Write)` so the game is testable without stdin/stdout.
- RNG is injected: `Dice<R: Rng>` and `Game::new_seeded(seed)` for deterministic tests; no global `rand::rng()` in the core.
- Errors: `thiserror` enums + local `Result<T>` alias in `errors.rs`; no `anyhow` in the core, no `unwrap()` outside tests. `errors` must not depend on other crate modules.
- Traits that go behind `Box<dyn ..>` must stay object-safe: take `&dyn Trait` params, not generic methods.
- Save/load uses serde DTOs (`SaveData` with `boss_defeated`, `ItemBlueprint` instead of trait objects); `Game::from_save` validates data (`SaveError::InvalidData`, `Inventory::restore`) and returns `Result`.

## Commands
- `cargo run` — play the game (once implemented)
- `cargo test` / `cargo test -- --nocapture`
- `cargo clippy --all-targets -- -D warnings` / `cargo fmt`
- `cargo fmt --check` — required at phase end
- `cargo run --example 03_traits` — pedagogical examples are numbered (`examples/NN_name.rs`, `GUIDE.md` §7)

## Gotchas
- When adding deps, use the versions/APIs from `GUIDE.md` §1.3: `rand = "0.9"` (API 0.9: `StdRng::from_os_rng()` / `StdRng::seed_from_u64(..)` with `SeedableRng`, and `Rng::random_range(1..=sides)` — **not** 0.8's `thread_rng`/`gen_range`), `thiserror = "2"`, `serde = "1"` + derive, `serde_json = "1"`.
- Phase 0 creates `src/lib.rs` (declaring `pub mod …`) and the module tree from `GUIDE.md` §1.4; `main.rs` stays a thin entry point using `rust_tale::…`. Until then, `tests/` integration tests and doc tests cannot import the crate.
- The module tree in `GUIDE.md` §1.4 does not exist yet; creating it is Phase 0, don't assume modules are present.
