[← Sommaire](../../GUIDE.md)

# 6. Spécifications des modules

> Cette section décrit l'API **publique** de chaque module et les choix d'implémentation, module par module. Les extraits de code ci-dessous sont la référence de conception ; le code final du dépôt en est la version commentée et testée. Pour chaque module, tu trouveras sa responsabilité, ses types publics, et les règles à respecter.
>
> **À consulter** : si un extrait produit une erreur de compilation ou paraît obscur, le [§11](../11-erreurs-compilateur.md) t'apprend à lire le message du compilateur, et le glossaire ([§13](../13-glossaire.md)) définit les termes employés.

**Le code réel, en un coup d'œil.** Chaque fiche de cette section commence par un lien vers le fichier source correspondant — c'est lui qui fait foi. La documentation HTML générée par `cargo doc --open` en donne la version navigable. La table ci-dessous croise chaque module avec les fiches de concepts ([§3](../03-concepts-rust.md)) et les exemples exécutables ([§7](../07-exemples-pedagogiques.md)) qui l'illustrent :

| Fiche | Code réel | Fiches §3 | Exemple §7 |
|-------|-----------|-----------|------------|
| [6.1](06.01-errors.md) | [`src/errors.rs`](../../src/errors.rs) | [§3.11](../03-concepts-rust.md#sec-3.11) | `06_errors` |
| [6.2](06.02-traits-entity.md) | [`src/traits/entity.rs`](../../src/traits/entity.rs) | [§3.7](../03-concepts-rust.md#sec-3.7) | `03_traits` |
| [6.3](06.03-traits-combatant.md) | [`src/traits/combatant.rs`](../../src/traits/combatant.rs) | [§3.7](../03-concepts-rust.md#sec-3.7) | `03_traits` |
| [6.4](06.04-traits-item.md) | [`src/traits/item.rs`](../../src/traits/item.rs) | [§3.7](../03-concepts-rust.md#sec-3.7), [§3.9](../03-concepts-rust.md#sec-3.9) | `03_traits` |
| [6.5](06.05-traits-dynamic.md) | [`src/traits/dynamic.rs`](../../src/traits/dynamic.rs) | [§3.9](../03-concepts-rust.md#sec-3.9) | `04_generics_vs_dyn` |
| [6.6](06.06-items.md) | [`src/items/`](../../src/items/) | [§3.4](../03-concepts-rust.md#sec-3.4), [§3.5](../03-concepts-rust.md#sec-3.5), [§3.9](../03-concepts-rust.md#sec-3.9), [§3.12](../03-concepts-rust.md#sec-3.12) | `02_structs_enums` |
| [6.7](06.07-game-entity.md) | [`src/game/entity.rs`](../../src/game/entity.rs) | [§2.2](../02-rust-et-la-poo.md#sec-2.2), [§3.4](../03-concepts-rust.md#sec-3.4) | `02_structs_enums` |
| [6.8](06.08-game-inventory.md) | [`src/game/inventory.rs`](../../src/game/inventory.rs) | [§3.1](../03-concepts-rust.md#sec-3.1), [§3.2](../03-concepts-rust.md#sec-3.2), [§3.9](../03-concepts-rust.md#sec-3.9) | `02_structs_enums` |
| [6.9](06.09-game-combat.md) | [`src/game/combat.rs`](../../src/game/combat.rs) | [§3.2](../03-concepts-rust.md#sec-3.2), [§3.6](../03-concepts-rust.md#sec-3.6) | — |
| [6.10](06.10-game-quest.md) | [`src/game/quest.rs`](../../src/game/quest.rs) | [§3.3](../03-concepts-rust.md#sec-3.3), [§3.5](../03-concepts-rust.md#sec-3.5), [§3.6](../03-concepts-rust.md#sec-3.6) | `05_lifetimes` |
| [6.11](06.11-game-world.md) | [`src/game/world.rs`](../../src/game/world.rs) | [§3.3](../03-concepts-rust.md#sec-3.3), [§3.12](../03-concepts-rust.md#sec-3.12) | `05_lifetimes` |
| [6.12](06.12-game-mod.md) | [`src/game/mod.rs`](../../src/game/mod.rs) | [§3.8](../03-concepts-rust.md#sec-3.8), [§3.10](../03-concepts-rust.md#sec-3.10) | — |
| [6.13](06.13-systems-dice.md) | [`src/systems/dice.rs`](../../src/systems/dice.rs) | [§3.8](../03-concepts-rust.md#sec-3.8) | — |
| [6.14](06.14-systems-input.md) | [`src/systems/input.rs`](../../src/systems/input.rs) | [§3.5](../03-concepts-rust.md#sec-3.5), [§3.6](../03-concepts-rust.md#sec-3.6) | — |
| [6.15](06.15-systems-save.md) | [`src/systems/save.rs`](../../src/systems/save.rs) | [§3.11](../03-concepts-rust.md#sec-3.11), [§3.12](../03-concepts-rust.md#sec-3.12) | `06_errors` |
| [6.16](06.16-lib-main-prelude.md) | [`src/lib.rs`](../../src/lib.rs), [`main.rs`](../../src/main.rs), [`prelude.rs`](../../src/prelude.rs) | [§3.10](../03-concepts-rust.md#sec-3.10) | — |

**Un fichier par module** :

- [6.1 `errors.rs`](06.01-errors.md) — Erreurs du jeu et alias `Result`
- [6.2 `traits/entity.rs`](06.02-traits-entity.md) — Contrat de base : toute entité vivante du jeu
- [6.3 `traits/combatant.rs`](06.03-traits-combatant.md) — Contrat des entités qui combattent
- [6.4 `traits/item.rs`](06.04-traits-item.md) — Contrats des objets : base, consommables, équipables, + DTO de sauvegarde
- [6.5 `traits/dynamic.rs`](06.05-traits-dynamic.md) — Alias lisibles pour les trait objects du jeu
- [6.6 `items/`](06.06-items.md) — Objets concrets et conteneur polymorphe de l'inventaire
- [6.7 `game/entity.rs`](06.07-game-entity.md) — Personnages : données partagées (`Character`) + compositions
- [6.8 `game/inventory.rs`](06.08-game-inventory.md) — Sac et emplacements d'équipement
- [6.9 `game/combat.rs`](06.09-game-combat.md) — Combat tour par tour
- [6.10 `game/quest.rs`](06.10-game-quest.md) — Quêtes, objectifs et progression par événements
- [6.11 `game/world.rs`](06.11-game-world.md) — Carte du monde : lieux, sorties, PNJ, rencontres
- [6.12 `game/mod.rs` — `Game`](06.12-game-mod.md) — Orchestration : état global et boucle de jeu
- [6.13 `systems/dice.rs`](06.13-systems-dice.md) — Dés et hasard, injectable pour les tests
- [6.14 `systems/input.rs`](06.14-systems-input.md) — Parsing des commandes utilisateur
- [6.15 `systems/save.rs`](06.15-systems-save.md) — Sauvegarde / chargement JSON
- [6.16 `lib.rs`, `main.rs` et `prelude.rs`](06.16-lib-main-prelude.md) — Bibliothèque de Rust-Tale : modules réutilisables et testables

---

[← §5. Architecture du projet](../05-architecture.md) · [§7. Exemples pédagogiques →](../07-exemples-pedagogiques.md)
