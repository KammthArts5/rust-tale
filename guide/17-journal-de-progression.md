[← Sommaire](../GUIDE.md)

# 17. Journal de progression

Coche au fur et à mesure : c'est ta trace personnelle de progression, phase par phase.

## Phase 0 — Mise en place
- [ ] `Cargo.toml` à jour
- [ ] Arborescence créée, `src/lib.rs` + modules déclarés dans la lib
- [ ] `main.rs` minimal (stub)
- [ ] `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` ✅

## Phase 1 — Fondations
- [ ] `errors.rs`
- [ ] `traits/entity.rs`
- [ ] `traits/combatant.rs`
- [ ] `traits/item.rs` (dont `ItemBlueprint`)
- [ ] `traits/dynamic.rs`
- [ ] `systems/dice.rs` + tests déterministes
- [ ] `prelude.rs` (squelette)
- [ ] `examples/01_ownership.rs`
- [ ] `examples/03_traits.rs`
- [ ] `cargo test` ✅

## Phase 2 — Entités, objets et inventaire
- [ ] `game/inventory.rs` + tests
- [ ] `game/entity.rs` (Character, Player, Enemy, Npc)
- [ ] `items/weapon.rs`
- [ ] `items/armor.rs`
- [ ] `items/amulet.rs`
- [ ] `items/consumable.rs`
- [ ] `items/quest_item.rs`
- [ ] `items/mod.rs` (InventoryItem, noms canoniques, blueprints)
- [ ] Level-up, équipement, soin + tests
- [ ] `examples/02_structs_enums.rs`
- [ ] `cargo test` ✅

## Phase 3 — Systèmes
- [ ] `game/combat.rs` + tests seedés
- [ ] `game/quest.rs` + tests
- [ ] `game/world.rs` + tests
- [ ] `examples/04_generics_vs_dyn.rs`
- [ ] `examples/05_lifetimes.rs`
- [ ] `cargo test` ✅

## Phase 4 — Boucle de jeu
- [ ] `systems/input.rs` + tests
- [ ] `game/mod.rs` (Game, boucle)
- [ ] `prelude.rs` complété
- [ ] `main.rs` branché sur la lib et l'I/O réelle
- [ ] `examples/06_errors.rs`
- [ ] `tests/game_flow.rs`
- [ ] Partie jouable ✅

## Phase 5 — Sauvegarde et polish
- [ ] `systems/save.rs` (DTO, blueprints) + `Game::to_save`/`from_save`
- [ ] Commande `save` + chargement au démarrage
- [ ] Test aller-retour sauvegarde
- [ ] `README.md`
- [ ] `cargo clippy --all-targets -- -D warnings` ✅
- [ ] `cargo doc` sans warning ✅

---

> **Fin du document.** Le programme décrit ici est entièrement implémenté dans ce dépôt : lance-le avec `cargo run`, relis ce guide au fil du code, et coche le journal au fil de tes propres relectures.

---

[← §16. Auto-évaluation](16-auto-evaluation.md) · [↑ Sommaire](../GUIDE.md)
