[← Sommaire](../../GUIDE.md)

# 6. Spécifications des modules

> Cette section décrit l'API **publique** de chaque module et les choix d'implémentation, module par module. Les extraits de code ci-dessous sont la référence de conception ; le code final du dépôt en est la version commentée et testée. Pour chaque module, tu trouveras sa responsabilité, ses types publics, et les règles à respecter.
>
> **À consulter** : si un extrait produit une erreur de compilation ou paraît obscur, le [§11](../11-erreurs-compilateur.md) t'apprend à lire le message du compilateur, et le glossaire ([§13](../13-glossaire.md)) définit les termes employés.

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
