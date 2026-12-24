# AGENTS.md

## What this repo is
Learning project: a complete text-based RPG in Rust (Rust-Tale) built to teach Rust "OOP" (traits, composition, ownership, `dyn`). The game is **implemented** (phases 0–5 complete): `src/` holds the game library and a thin binary, `examples/` has six standalone pedagogical examples, and `tests/game_flow.rs` covers end-to-end flows. The guide is the authoritative spec and course (French): `GUIDE.md` is the entry point (summary + §0 how-to-read), and `guide/` holds one file per chapter (`01-mise-en-place.md` … `17-journal-de-progression.md`), with the §7 module specs one file per module under `guide/07-specifications/`.

## Authoritative sources
- `GUIDE.md` + `guide/*.md` — architecture, module APIs, game design, implementation phases, conventions, glossary, FAQ. Keep code and guide consistent; update the relevant chapter file when behavior or APIs change, and check cross-references stay accurate. Section numbers (`§X.Y`) are stable identifiers used across files, in `AGENTS.md` and in code comments: do not renumber them except for a documented, exceptional restructuring (the current order is §3 concepts → §4 examples → §5 game design → §6 architecture → §7 module specs); §7 module specs live in `guide/07-specifications/07.XX-*.md`.
- `Cargo.toml` — package `rust-tale` (crate `rust_tale`), edition 2024, dependencies already declared: `rand = "0.9"`, `serde = "1"` (derive), `serde_json = "1"`, `thiserror = "2"`.

## Workflow
- Phases 0–5 are complete; do not wait for a Phase 0 green light.
- For guide edits: French with tutoiement, full sentences and consistent register. The guide is split one file per chapter under `guide/` (§7 specs: `guide/07-specifications/`); keep section references (`§x.y`) — which are relative links — and their `<a id="sec-x.y">` anchors accurate. Sections §11–§17 are consultation reference chapters, linked from other sections via `> **À consulter** : …` callouts; update §3.14, §14, §16 or §17 when concepts, pitfalls or tests change.
- After any change, keep green: `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`.
- Guide consistency (relative links, `sec-x.y` anchors, `§X.Y` prose references) is checked automatically by `tests/guide_links.rs` — any guide edit must keep that test green.

## Conventions
- Language: code identifiers in English; doc comments, code comments, user-facing game text and docs in **French**.
- Required comment markers in game code: `// CONCEPT:`, `// WHY:`, `// ALTERNATIVE:`, `// WARNING:`, `// EXERCICE:`, `// RUST BOOK:` plus `///` rustdoc and `//!` module docs (see `GUIDE.md` §0.3 and `guide/10-conventions-de-code.md` §10.2). Comments explain *why*, not *what*.
- Every public item gets rustdoc; modules get a `//!` header.
- Unit tests live inside their module (`#[cfg(test)] mod tests`); integration tests in `tests/game_flow.rs` use injected I/O (`Cursor`, `Vec<u8>`) and `Game::new_seeded`.

## Architecture decisions (`guide/06-architecture.md` §6.4) — do not contradict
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
- `cargo run` — play the game in the terminal
- `cargo test` / `cargo test -- --nocapture` — unit, integration and doc tests
- `cargo clippy --all-targets -- -D warnings` / `cargo fmt`
- `cargo fmt --check` — required before commit and at phase end
- `cargo run --example 03_traits` — pedagogical examples are numbered (`examples/NN_name.rs`, `guide/04-exemples-pedagogiques.md` §4)
- `cargo doc --open` — crate documentation

## Gotchas
- When touching dependencies or RNG code, use the versions/APIs from `guide/01-mise-en-place.md` §1.3: `rand = "0.9"` (API 0.9: `StdRng::from_os_rng()` / `StdRng::seed_from_u64(..)` with `SeedableRng`, and `Rng::random_range(1..=sides)` — **not** 0.8's `thread_rng`/`gen_range`), `thiserror = "2"`, `serde = "1"` + derive, `serde_json = "1"`.
- `src/lib.rs` declares the public modules; `main.rs` stays a thin entry point using `rust_tale::…`, since `tests/` and doc tests import the library.
- Save/load reads and writes `save.json` (`systems/save.rs`); `Game::from_save` validates location, quests, objectives and equipment slots (`SaveError::InvalidData`, `Inventory::restore`) and persists `boss_defeated`. Tests must not rely on global RNG or real stdin/stdout.
- Rust edition 2024 requires rustc ≥ 1.85; `get_disjoint_mut` and `dyn` upcasting require 1.86 (fallbacks documented in `guide/11-erreurs-compilateur.md` and `guide/14-correspondance-rust-book.md`).
- The code in `guide/07-specifications/` (§7) documents the design; the actual source files are the final, commented and tested version. If they diverge while editing, reconcile both deliberately.
