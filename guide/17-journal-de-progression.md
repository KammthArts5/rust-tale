[← Sommaire](../GUIDE.md)

# 17. Journal de progression

Coche au fur et à mesure : c'est ta trace personnelle de progression, phase par phase. Chaque phase reprend les mêmes éléments que le plan ([§8](08-plan-implementation.md)) : fichiers à créer, puis le rituel de fin de phase — les quatre commandes vertes.

## Phase 0 — Mise en place
- [ ] [`Cargo.toml`](../Cargo.toml) à jour
- [ ] Arborescence créée, [`src/lib.rs`](../src/lib.rs) + modules déclarés dans la lib
- [ ] [`main.rs`](../src/main.rs) minimal (stub)
- [ ] `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` ✅

## Phase 1 — Fondations
- [ ] [`errors.rs`](../src/errors.rs)
- [ ] [`traits/entity.rs`](../src/traits/entity.rs)
- [ ] [`traits/combatant.rs`](../src/traits/combatant.rs)
- [ ] [`traits/item.rs`](../src/traits/item.rs) (dont `ItemBlueprint`)
- [ ] [`traits/dynamic.rs`](../src/traits/dynamic.rs)
- [ ] [`systems/dice.rs`](../src/systems/dice.rs) + tests déterministes
- [ ] [`prelude.rs`](../src/prelude.rs) (squelette)
- [ ] [`examples/01_ownership.rs`](../examples/01_ownership.rs)
- [ ] [`examples/03_traits.rs`](../examples/03_traits.rs)
- [ ] `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` ✅

## Phase 2 — Entités, objets et inventaire
- [ ] [`game/inventory.rs`](../src/game/inventory.rs) + tests
- [ ] [`game/entity.rs`](../src/game/entity.rs) (Character, Player, Enemy, Npc)
- [ ] [`items/weapon.rs`](../src/items/weapon.rs)
- [ ] [`items/armor.rs`](../src/items/armor.rs)
- [ ] [`items/amulet.rs`](../src/items/amulet.rs)
- [ ] [`items/consumable.rs`](../src/items/consumable.rs)
- [ ] [`items/quest_item.rs`](../src/items/quest_item.rs)
- [ ] [`items/mod.rs`](../src/items/mod.rs) (InventoryItem, noms canoniques, blueprints)
- [ ] Level-up, équipement, soin + tests
- [ ] [`examples/02_structs_enums.rs`](../examples/02_structs_enums.rs)
- [ ] `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` ✅

## Phase 3 — Systèmes
- [ ] [`game/combat.rs`](../src/game/combat.rs) + tests seedés
- [ ] [`game/quest.rs`](../src/game/quest.rs) + tests
- [ ] [`game/world.rs`](../src/game/world.rs) + tests
- [ ] [`examples/04_generics_vs_dyn.rs`](../examples/04_generics_vs_dyn.rs)
- [ ] [`examples/05_lifetimes.rs`](../examples/05_lifetimes.rs)
- [ ] `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` ✅

## Phase 4 — Boucle de jeu
- [ ] [`systems/input.rs`](../src/systems/input.rs) + tests
- [ ] [`game/mod.rs`](../src/game/mod.rs) (Game, boucle)
- [ ] [`prelude.rs`](../src/prelude.rs) complété
- [ ] [`main.rs`](../src/main.rs) branché sur la lib et l'I/O réelle
- [ ] [`examples/06_errors.rs`](../examples/06_errors.rs)
- [ ] [`tests/game_flow.rs`](../tests/game_flow.rs)
- [ ] `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` ✅
- [ ] Partie jouable ✅

## Phase 5 — Sauvegarde et polish
- [ ] [`systems/save.rs`](../src/systems/save.rs) (DTO, blueprints) + `Game::to_save`/`from_save`
- [ ] Commande `save` + chargement au démarrage
- [ ] Test aller-retour sauvegarde
- [ ] [`README.md`](../README.md)
- [ ] `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` ✅
- [ ] `cargo doc` sans warning ✅

---

> **Fin du document.** Le programme décrit ici est entièrement implémenté dans ce dépôt : lance-le avec `cargo run`, relis ce guide au fil du code, et coche le journal au fil de tes propres relectures.

---

[← §16. Auto-évaluation](16-auto-evaluation.md) · [↑ Sommaire](../GUIDE.md)
