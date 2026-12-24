[← Sommaire](../../GUIDE.md)

# 7. Spécifications des modules

> Cette section décrit l'API **publique** de chaque module et les choix d'implémentation, module par module. Les extraits de code ci-dessous sont la référence de conception ; le code final du dépôt en est la version commentée et testée. Pour chaque module, tu trouveras sa responsabilité, ses types publics, et les règles à respecter.
>
> **À consulter** : si un extrait produit une erreur de compilation ou paraît obscur, le [§11](../11-erreurs-compilateur.md) t'apprend à lire le message du compilateur, et le glossaire ([§13](../13-glossaire.md)) définit les termes employés.

**Comment lire une fiche.** Chaque fiche commence par un lien vers le fichier source correspondant — c'est lui qui fait foi ; la documentation HTML générée par `cargo doc --no-deps --open` en donne la version navigable. Elle suit ensuite la même grille de lecture :

- **Responsabilité** : à quoi sert le module et quelles responsabilités il ne prend pas ;
- **API publique** : types, traits, méthodes et leurs signatures, souvent illustrés par un extrait du code réel ;
- **Règles et invariants** : les décisions, bornes et pièges à respecter, avec le pourquoi ;
- **Tests** : les tests réellement présents dans le module (noms et comportements vérifiés) ;
- **Exercices liés** : les `// EXERCICE:` du fichier, à retrouver dans l'index [§4.4](../04-exemples-pedagogiques.md#sec-4.4) ;
- **À consulter** : les concepts ([§3](../03-concepts-rust.md)), les règles du jeu ([§5](../05-conception-du-jeu.md)) et les pièges associés.

Selon la taille du module, ces rubriques prennent la forme de paragraphes en gras (les fiches 7.2, 7.3, 7.5, 7.13 et 7.16 servent de modèles) ou s'appuient sur un commentaire de code plus long. La colonne **Phase** renvoie au plan d'implémentation ([§8](../08-plan-implementation.md)) ; la colonne **Tests** compte les tests unitaires déclarés dans le module (les 5 tests d'intégration et les 2 doctests sont signalés à part, voir [§9](../09-strategie-de-tests.md)).

| Fiche | Code réel | Phase | Tests unitaires | Fiches §3 | Exemple §4 |
|-------|-----------|-------|-----------------|-----------|------------|
| [7.1](07.01-errors.md) | [`src/errors.rs`](../../src/errors.rs) | 1 | 8 | [§3.11](../03-concepts-rust.md#sec-3.11) | `06_errors` |
| [7.2](07.02-traits-entity.md) | [`src/traits/entity.rs`](../../src/traits/entity.rs) | 1 | 3 + 1 doctest | [§3.7](../03-concepts-rust.md#sec-3.7) | `03_traits` |
| [7.3](07.03-traits-combatant.md) | [`src/traits/combatant.rs`](../../src/traits/combatant.rs) | 1 | 3 | [§3.7](../03-concepts-rust.md#sec-3.7) | `03_traits` |
| [7.4](07.04-traits-item.md) | [`src/traits/item.rs`](../../src/traits/item.rs) | 1 | 6 | [§3.7](../03-concepts-rust.md#sec-3.7), [§3.9](../03-concepts-rust.md#sec-3.9) | `03_traits` |
| [7.5](07.05-traits-dynamic.md) | [`src/traits/dynamic.rs`](../../src/traits/dynamic.rs) | 1 | 0 (vérifié par compilation) | [§3.9](../03-concepts-rust.md#sec-3.9) | `04_generics_vs_dyn` |
| [7.6](07.06-items.md) | [`src/items/`](../../src/items/) | 2 | 11 | [§3.4](../03-concepts-rust.md#sec-3.4), [§3.5](../03-concepts-rust.md#sec-3.5), [§3.9](../03-concepts-rust.md#sec-3.9), [§3.12](../03-concepts-rust.md#sec-3.12) | `02_structs_enums` |
| [7.7](07.07-game-entity.md) | [`src/game/entity.rs`](../../src/game/entity.rs) | 2 | 13 | [§2.2](../02-rust-et-la-poo.md#sec-2.2), [§3.4](../03-concepts-rust.md#sec-3.4) | `02_structs_enums` |
| [7.8](07.08-game-inventory.md) | [`src/game/inventory.rs`](../../src/game/inventory.rs) | 2 | 13 | [§3.1](../03-concepts-rust.md#sec-3.1), [§3.2](../03-concepts-rust.md#sec-3.2), [§3.9](../03-concepts-rust.md#sec-3.9) | `02_structs_enums` |
| [7.9](07.09-game-combat.md) | [`src/game/combat.rs`](../../src/game/combat.rs) | 3 | 15 | [§3.2](../03-concepts-rust.md#sec-3.2), [§3.6](../03-concepts-rust.md#sec-3.6) | — |
| [7.10](07.10-game-quest.md) | [`src/game/quest.rs`](../../src/game/quest.rs) | 3 | 12 | [§3.3](../03-concepts-rust.md#sec-3.3), [§3.5](../03-concepts-rust.md#sec-3.5), [§3.6](../03-concepts-rust.md#sec-3.6) | `05_lifetimes` |
| [7.11](07.11-game-world.md) | [`src/game/world.rs`](../../src/game/world.rs) | 3 | 8 | [§3.3](../03-concepts-rust.md#sec-3.3), [§3.12](../03-concepts-rust.md#sec-3.12) | `05_lifetimes` |
| [7.12](07.12-game-mod.md) | [`src/game/mod.rs`](../../src/game/mod.rs) | 4–5 | 19 (+ 5 tests d'intégration) | [§3.8](../03-concepts-rust.md#sec-3.8), [§3.10](../03-concepts-rust.md#sec-3.10) | — |
| [7.13](07.13-systems-dice.md) | [`src/systems/dice.rs`](../../src/systems/dice.rs) | 1 | 6 + 1 doctest | [§3.8](../03-concepts-rust.md#sec-3.8) | — |
| [7.14](07.14-systems-input.md) | [`src/systems/input.rs`](../../src/systems/input.rs) | 4 | 10 | [§3.5](../03-concepts-rust.md#sec-3.5), [§3.6](../03-concepts-rust.md#sec-3.6) | — |
| [7.15](07.15-systems-save.md) | [`src/systems/save.rs`](../../src/systems/save.rs) | 5 | 4 | [§3.11](../03-concepts-rust.md#sec-3.11), [§3.12](../03-concepts-rust.md#sec-3.12) | `06_errors` |
| [7.16](07.16-lib-main-prelude.md) | [`src/lib.rs`](../../src/lib.rs), [`main.rs`](../../src/main.rs), [`prelude.rs`](../../src/prelude.rs) | 0, 1 et 4 | 0 (couvert par l'intégration et les doctests) | [§3.10](../03-concepts-rust.md#sec-3.10) | — |

**Total vérifié dans ce dépôt** : 131 tests unitaires dans `src/`, 5 tests d'intégration dans [`tests/game_flow.rs`](../../tests/game_flow.rs), 1 test de cohérence du guide dans [`tests/guide_links.rs`](../../tests/guide_links.rs) et 2 doctests. Pour exécuter seulement un module ou un fichier, voir les commandes ciblées de [§9.2](../09-strategie-de-tests.md).

**Un fichier par module** :

- [7.1 `errors.rs`](07.01-errors.md) — Erreurs du jeu et alias `Result`
- [7.2 `traits/entity.rs`](07.02-traits-entity.md) — Contrat de base : toute entité vivante du jeu
- [7.3 `traits/combatant.rs`](07.03-traits-combatant.md) — Contrat des entités qui combattent
- [7.4 `traits/item.rs`](07.04-traits-item.md) — Contrats des objets : base, consommables, équipables, + DTO de sauvegarde
- [7.5 `traits/dynamic.rs`](07.05-traits-dynamic.md) — Alias lisibles pour les trait objects du jeu
- [7.6 `items/`](07.06-items.md) — Objets concrets et conteneur polymorphe de l'inventaire
- [7.7 `game/entity.rs`](07.07-game-entity.md) — Personnages : données partagées (`Character`) + compositions
- [7.8 `game/inventory.rs`](07.08-game-inventory.md) — Sac et emplacements d'équipement
- [7.9 `game/combat.rs`](07.09-game-combat.md) — Combat tour par tour
- [7.10 `game/quest.rs`](07.10-game-quest.md) — Quêtes, objectifs et progression par événements
- [7.11 `game/world.rs`](07.11-game-world.md) — Carte du monde : lieux, sorties, PNJ, rencontres
- [7.12 `game/mod.rs` — `Game`](07.12-game-mod.md) — Orchestration : état global et boucle de jeu
- [7.13 `systems/dice.rs`](07.13-systems-dice.md) — Dés et hasard, injectable pour les tests
- [7.14 `systems/input.rs`](07.14-systems-input.md) — Parsing des commandes utilisateur
- [7.15 `systems/save.rs`](07.15-systems-save.md) — Sauvegarde / chargement JSON
- [7.16 `lib.rs`, `main.rs` et `prelude.rs`](07.16-lib-main-prelude.md) — Bibliothèque de Rust-Tale : modules réutilisables et testables

---

[← §6. Architecture du projet](../06-architecture.md) · [§8. Plan d'implémentation →](../08-plan-implementation.md)
