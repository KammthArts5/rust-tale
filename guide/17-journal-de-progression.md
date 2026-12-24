[← Sommaire](../GUIDE.md)

# 17. Journal de progression

Coche au fur et à mesure : c'est ta trace personnelle de progression, phase par phase. Chaque phase reprend les mêmes éléments que le plan ([§8](08-plan-implementation.md)) — fichiers à créer, tests attendus, critère d'acceptation — et ajoute les renvois utiles vers les fiches, les exemples et l'auto-évaluation. Le plan détaillé reste la référence ; ce journal est la liste de contrôle à parcourir avant de déclarer une phase terminée.

**Comment l'utiliser.**

1. Lis la phase dans le plan ([§8](08-plan-implementation.md)) et les fiches [§7](07-specifications/README.md) des modules concernés.
2. Écris le code et les tests ; coche les cases au fur et à mesure, sans attendre la fin.
3. Passe le rituel de fin de phase : les quatre commandes ci-dessous doivent être vertes.
4. Vérifie le critère d'acceptation, puis passe les thèmes d'auto-évaluation ([§16](16-auto-evaluation.md)) associés.
5. Les exercices facultatifs « À toi de jouer » sont regroupés par phase dans le plan et tous indexés en [§4.4](04-exemples-pedagogiques.md#sec-4.4) ; coche-les si tu les fais.

**Vue d'ensemble**

| Phase | Durée | Livrable | Plan | Auto-évaluation |
|-------|-------|----------|------|-----------------|
| [Phase 0](#sec-17.0) | 15 min | squelette compilable | [§8](08-plan-implementation.md#sec-8.0) | — |
| [Phase 1](#sec-17.1) | 2–3 h | traits, erreurs, dés | [§8](08-plan-implementation.md#sec-8.1) | [16.2](16-auto-evaluation.md#sec-16.2), [16.4](16-auto-evaluation.md#sec-16.4) |
| [Phase 2](#sec-17.2) | 3–4 h | entités, objets, inventaire | [§8](08-plan-implementation.md#sec-8.2) | [16.1](16-auto-evaluation.md#sec-16.1), [16.3](16-auto-evaluation.md#sec-16.3), [16.6](16-auto-evaluation.md#sec-16.6) |
| [Phase 3](#sec-17.3) | 4–6 h | combat, quêtes, monde | [§8](08-plan-implementation.md#sec-8.3) | [16.1](16-auto-evaluation.md#sec-16.1), [16.3](16-auto-evaluation.md#sec-16.3), [16.5](16-auto-evaluation.md#sec-16.5), [16.9](16-auto-evaluation.md#sec-16.9) |
| [Phase 4](#sec-17.4) | 2–3 h | jeu jouable au clavier | [§8](08-plan-implementation.md#sec-8.4) | [16.3](16-auto-evaluation.md#sec-16.3), [16.6](16-auto-evaluation.md#sec-16.6), [16.7](16-auto-evaluation.md#sec-16.7), [16.9](16-auto-evaluation.md#sec-16.9), [16.10](16-auto-evaluation.md#sec-16.10) |
| [Phase 5](#sec-17.5) | 2–3 h | sauvegarde et finitions | [§8](08-plan-implementation.md#sec-8.5) | [16.5](16-auto-evaluation.md#sec-16.5), [16.7](16-auto-evaluation.md#sec-16.7), [16.8](16-auto-evaluation.md#sec-16.8), [16.10](16-auto-evaluation.md#sec-16.10) |

**Rituel de fin de phase.** Une phase n'est terminée que si ces quatre commandes passent sans erreur :

```bash
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Si tu as touché à la documentation, ajoute `cargo doc --no-deps` (aucun avertissement) et `cargo test --doc` ([§9.5](09-strategie-de-tests.md#sec-9.5), [§10.4](10-conventions-de-code.md#sec-10.4)). En cas d'échec, suis la méthode du [§11](11-erreurs-compilateur.md) et la checklist du [§12.7](12-pieges-et-anti-patterns.md#sec-12.7) avant de committer.

## <a id="sec-17.0"></a>Phase 0 — Mise en place (15 min)

**Objectif** : squelette compilable. **Plan détaillé** : [§8 — Phase 0](08-plan-implementation.md#sec-8.0). **Fiche** : [§7.16 `lib.rs`, `main.rs`, `prelude.rs`](07-specifications/07.16-lib-main-prelude.md).

**Fichiers et configuration**

- [ ] [`Cargo.toml`](../Cargo.toml) à jour : édition 2024 et dépendances `rand = "0.9"`, `serde = "1"` (derive), `serde_json = "1"`, `thiserror = "2"` ([§1.3](01-mise-en-place.md#sec-1.3)).
- [ ] Arborescence `src/` créée ([§1.4](01-mise-en-place.md#sec-1.4)), avec les modules vides.
- [ ] [`src/lib.rs`](../src/lib.rs) déclare tous les modules (`pub mod …`), pas `main.rs`.
- [ ] [`src/main.rs`](../src/main.rs) minimal (stub) ; il ne redéclare aucun module.
- [ ] `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` ✅

**Acceptation et auto-évaluation**

- [ ] Critère d'acceptation : le projet compile avec tous les modules vides et les quatre commandes sont vertes.
- [ ] Tu sais expliquer le rôle de `lib.rs` (bibliothèque importable par les tests et les exemples) et de `main.rs` (point d'entrée mince) ([§7.16](07-specifications/07.16-lib-main-prelude.md), [§3.10](03-concepts-rust.md#sec-3.10)).

## <a id="sec-17.1"></a>Phase 1 — Fondations (2–3 h)

**Objectif** : erreurs typées, traits de base, dés à RNG injecté et prelude minimal. **Plan détaillé** : [§8 — Phase 1](08-plan-implementation.md#sec-8.1).

**Fiches** : [§7.1 `errors.rs`](07-specifications/07.01-errors.md), [§7.2 `traits/entity.rs`](07-specifications/07.02-traits-entity.md), [§7.3 `traits/combatant.rs`](07-specifications/07.03-traits-combatant.md), [§7.4 `traits/item.rs`](07-specifications/07.04-traits-item.md), [§7.5 `traits/dynamic.rs`](07-specifications/07.05-traits-dynamic.md), [§7.13 `systems/dice.rs`](07-specifications/07.13-systems-dice.md), [§7.16 `lib.rs`, `main.rs`, `prelude.rs`](07-specifications/07.16-lib-main-prelude.md). **Concepts** : [§3.7](03-concepts-rust.md#sec-3.7) (traits), [§3.8](03-concepts-rust.md#sec-3.8) (génériques), [§3.11](03-concepts-rust.md#sec-3.11) (erreurs), [§3.12](03-concepts-rust.md#sec-3.12) (derive).

**Fichiers**

- [ ] [`errors.rs`](../src/errors.rs) (enums d'erreur + alias `Result<T>`), [`traits/mod.rs`](../src/traits/mod.rs) et [`systems/mod.rs`](../src/systems/mod.rs) (déclarations de modules).
- [ ] [`traits/entity.rs`](../src/traits/entity.rs)
- [ ] [`traits/combatant.rs`](../src/traits/combatant.rs)
- [ ] [`traits/item.rs`](../src/traits/item.rs) (dont `ItemBlueprint`)
- [ ] [`traits/dynamic.rs`](../src/traits/dynamic.rs)
- [ ] [`systems/dice.rs`](../src/systems/dice.rs) + tests déterministes
- [ ] [`prelude.rs`](../src/prelude.rs) (squelette : uniquement ce qui existe déjà)

**Tests et exemples**

- [ ] Dés : même séquence pour deux générateurs de même graine, bornes et cas extrêmes (`roll`, `roll_n`, `percent`).
- [ ] Entités et combat : `take_damage` saturant, `heal` plafonné, dégâts minimaux de 1, usage en `&dyn Combatant`.
- [ ] Objets et erreurs : `EquipmentSlot` (affichage, ordre, JSON), `StatBonus`, `ItemBlueprint`, conversions `?` et messages français.
- [ ] [`examples/01_ownership.rs`](../examples/01_ownership.rs) et [`examples/03_traits.rs`](../examples/03_traits.rs) s'exécutent (`cargo run --example …`).

**Pièges à garder en tête**

- Emprunts dans `Entity::heal` : lire `max_hp()` avant l'emprunt mutable ; ne pas mettre de méthode générique dans un trait destiné à `dyn` ; importer `rand::Rng` pour `random_range` ([§8 — Phase 1](08-plan-implementation.md#sec-8.1), [§11](11-erreurs-compilateur.md)).

**Fin de phase**

- [ ] `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` ✅
- [ ] Critère d'acceptation : `cargo test` vert ; les deux exemples s'exécutent ; les quatre commandes de fin de phase sont vertes.
- [ ] Auto-évaluation : [Traits et génériques](16-auto-evaluation.md#sec-16.2), [Erreurs](16-auto-evaluation.md#sec-16.4).
- [ ] Exercices facultatifs : les 8 « À toi de jouer » de la phase sont détaillés en [§8 — Phase 1](08-plan-implementation.md#sec-8.1) et indexés en [§4.4](04-exemples-pedagogiques.md#sec-4.4).

## <a id="sec-17.2"></a>Phase 2 — Entités, objets et inventaire (3–4 h)

**Objectif** : personnages concrets, objets et inventaire. **Plan détaillé** : [§8 — Phase 2](08-plan-implementation.md#sec-8.2).

**Fiches** : [§7.6 `items/`](07-specifications/07.06-items.md), [§7.7 `game/entity.rs`](07-specifications/07.07-game-entity.md), [§7.8 `game/inventory.rs`](07-specifications/07.08-game-inventory.md). **Concepts** : [§3.1](03-concepts-rust.md#sec-3.1) (ownership), [§3.2](03-concepts-rust.md#sec-3.2) (borrowing), [§3.4](03-concepts-rust.md#sec-3.4) (structs), [§3.5](03-concepts-rust.md#sec-3.5) (enums), [§3.9](03-concepts-rust.md#sec-3.9) (trait objects).

**Fichiers**

- [ ] [`game/inventory.rs`](../src/game/inventory.rs) + tests
- [ ] [`game/entity.rs`](../src/game/entity.rs) (Character, CharacterClass, Player, Enemy, EnemyKind, Npc, NpcId)
- [ ] [`items/weapon.rs`](../src/items/weapon.rs)
- [ ] [`items/armor.rs`](../src/items/armor.rs)
- [ ] [`items/amulet.rs`](../src/items/amulet.rs)
- [ ] [`items/consumable.rs`](../src/items/consumable.rs)
- [ ] [`items/quest_item.rs`](../src/items/quest_item.rs)
- [ ] [`items/mod.rs`](../src/items/mod.rs) (InventoryItem, noms canoniques, blueprints)

**Fonctionnalités, tests et exemple**

- [ ] Level-up par classe, équipement, déséquipement et soin.
- [ ] Création par classe (stats et équipement de départ), dégâts saturants et soins bornés à `max_hp()`.
- [ ] Inventaire : sac plein (`InventoryError::Full`), remplacement d'équipement, déséquipement avec sac plein sans perte, `total_bonus`, `count_named`.
- [ ] Consommation via `Player::use_item` et `Inventory::restore` (cohérent accepté ; capacité dépassée ou slot incohérent rejeté).
- [ ] [`examples/02_structs_enums.rs`](../examples/02_structs_enums.rs) s'exécute.

**Pièges à garder en tête**

- Ne pas stocker les stats effectives dans `Character` ; vérifier la capacité du sac **avant** de retirer un objet équipé ; garder un `BTreeMap` pour un ordre stable ; reborner `hp` après un changement d'équipement ; les hooks retournent un message, sans `println!` ([§8 — Phase 2](08-plan-implementation.md#sec-8.2), [§12.8](12-pieges-et-anti-patterns.md#sec-12.8)).

**Fin de phase**

- [ ] `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` ✅
- [ ] Critère d'acceptation : on peut créer un joueur, lui donner une arme, simuler un level-up et un soin.
- [ ] Auto-évaluation : [Ownership et borrowing](16-auto-evaluation.md#sec-16.1), [Enums et matching](16-auto-evaluation.md#sec-16.3), [Types, collections et modules](16-auto-evaluation.md#sec-16.6).
- [ ] Exercices facultatifs : les 9 « À toi de jouer » de la phase sont détaillés en [§8 — Phase 2](08-plan-implementation.md#sec-8.2) et indexés en [§4.4](04-exemples-pedagogiques.md#sec-4.4).

## <a id="sec-17.3"></a>Phase 3 — Systèmes de jeu (4–6 h)

**Objectif** : combat, quêtes et monde. **Plan détaillé** : [§8 — Phase 3](08-plan-implementation.md#sec-8.3).

**Fiches** : [§7.9 `game/combat.rs`](07-specifications/07.09-game-combat.md), [§7.10 `game/quest.rs`](07-specifications/07.10-game-quest.md), [§7.11 `game/world.rs`](07-specifications/07.11-game-world.md). **Concepts** : [§3.2](03-concepts-rust.md#sec-3.2) (borrowing), [§3.3](03-concepts-rust.md#sec-3.3) (lifetimes), [§3.6](03-concepts-rust.md#sec-3.6) (matching), [§3.9](03-concepts-rust.md#sec-3.9) (dyn), [§3.12](03-concepts-rust.md#sec-3.12) (`Add`).

**Fichiers**

- [ ] [`game/combat.rs`](../src/game/combat.rs) + tests seedés
- [ ] [`game/quest.rs`](../src/game/quest.rs) + tests
- [ ] [`game/world.rs`](../src/game/world.rs) + tests

**Tests et exemples**

- [ ] Combat seedé : initiative, ordre d'action, spéciales et cooldown, fuite, actions invalides rejetées avant toute mutation.
- [ ] Quêtes : progression (`3/5` → 60 %), événements, récompense unique, `QuestUpdate` sans dépendance vers `Player`.
- [ ] Monde : six zones, sorties symétriques (aller-retour), PNJ et identifiants `LocationId`/`NpcId`.
- [ ] [`examples/04_generics_vs_dyn.rs`](../examples/04_generics_vs_dyn.rs) et [`examples/05_lifetimes.rs`](../examples/05_lifetimes.rs) s'exécutent.

**Pièges à garder en tête**

- Valider l'action **avant** toute mutation dans `Combat::play_round` ; tirer le hasard uniquement via `Dice<R>` injecté ; l'initiative décide qui agit en premier au round 1 ; stocker des identifiants, pas des références dans les quêtes ; le verrou Forêt → Ruines est vérifié dans `Game`, pas dans `World` ([§8 — Phase 3](08-plan-implementation.md#sec-8.3), [§5.4](05-conception-du-jeu.md#sec-5.4), [§5.6](05-conception-du-jeu.md#sec-5.6)).

**Fin de phase**

- [ ] `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` ✅
- [ ] Critère d'acceptation : un combat complet, une quête et un parcours du monde se déroulent en test, sans I/O.
- [ ] Auto-évaluation : [Ownership et borrowing](16-auto-evaluation.md#sec-16.1), [Enums et matching](16-auto-evaluation.md#sec-16.3), [Architecture](16-auto-evaluation.md#sec-16.5), [Boucle de jeu et systèmes](16-auto-evaluation.md#sec-16.9).
- [ ] Exercices facultatifs : les 8 « À toi de jouer » de la phase sont détaillés en [§8 — Phase 3](08-plan-implementation.md#sec-8.3) et indexés en [§4.4](04-exemples-pedagogiques.md#sec-4.4).

## <a id="sec-17.4"></a>Phase 4 — Boucle de jeu et I/O (2–3 h)

**Objectif** : le jeu est jouable au clavier. **Plan détaillé** : [§8 — Phase 4](08-plan-implementation.md#sec-8.4).

**Fiches** : [§7.12 `game/mod.rs` — `Game`](07-specifications/07.12-game-mod.md), [§7.14 `systems/input.rs`](07-specifications/07.14-systems-input.md), [§7.16 `lib.rs`, `main.rs`, `prelude.rs`](07-specifications/07.16-lib-main-prelude.md). **Concepts** : [§3.6](03-concepts-rust.md#sec-3.6) (parsing), [§3.8](03-concepts-rust.md#sec-3.8) (`impl BufRead`/`Write`), [§3.10](03-concepts-rust.md#sec-3.10) (modules).

**Fichiers**

- [ ] [`systems/input.rs`](../src/systems/input.rs) + tests
- [ ] [`game/mod.rs`](../src/game/mod.rs) (Game, boucle)
- [ ] [`prelude.rs`](../src/prelude.rs) complété
- [ ] [`main.rs`](../src/main.rs) branché sur la lib et l'I/O réelle
- [ ] [`examples/06_errors.rs`](../examples/06_errors.rs)
- [ ] [`tests/game_flow.rs`](../tests/game_flow.rs)

**Fonctionnalités et tests**

- [ ] Aide (`help`) listant les commandes disponibles.
- [ ] Parsing : `Command`, `Direction`, `EquipmentSlot`, alias, casse, accents et erreurs d'argument.
- [ ] Scénarios scriptés dans `tests/game_flow.rs` avec `Cursor` et `Vec<u8>`, `Game::new_seeded` : `look`/`inventory`/`quit`, dialogue avec l'Ancien, `help` et commande inconnue, équipement puis statistiques, aller-retour de sauvegarde et reprise.
- [ ] Tests de la boucle : parsing, commande inconnue suivie d'une commande valide, commandes refusées en combat (« Action indisponible en combat. »), fin de l'entrée (EOF) sans panique.
- [ ] Partie manuelle : lancer `cargo run` et vérifier l'aide, un déplacement, un combat et `quit`.

**Pièges à garder en tête**

- Aucun `println!` ni lecture directe de `stdin` dans la bibliothèque : tout passe par `impl Write` et `impl BufRead` ; `errors::Result<T>` ne prend qu'un paramètre ; une erreur de parsing s'affiche et la boucle continue ; en combat seules `Attack`, `Special`, `Use` et `Flee` sont acceptées ; `main.rs` reste mince ([§8 — Phase 4](08-plan-implementation.md#sec-8.4), [§7.12](07-specifications/07.12-game-mod.md)).

**Fin de phase**

- [ ] `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` ✅
- [ ] Critère d'acceptation : partie jouable de bout en bout, gagnable.
- [ ] Auto-évaluation : [Enums et matching](16-auto-evaluation.md#sec-16.3), [Types, collections et modules](16-auto-evaluation.md#sec-16.6), [Tests, I/O et déterminisme](16-auto-evaluation.md#sec-16.7), [Boucle de jeu et systèmes](16-auto-evaluation.md#sec-16.9), [Conventions et qualité](16-auto-evaluation.md#sec-16.10).
- [ ] Exercices facultatifs : les 6 « À toi de jouer » de la phase sont détaillés en [§8 — Phase 4](08-plan-implementation.md#sec-8.4) et indexés en [§4.4](04-exemples-pedagogiques.md#sec-4.4).

## <a id="sec-17.5"></a>Phase 5 — Sauvegarde et finitions (2–3 h)

**Objectif** : persistance et qualité. **Plan détaillé** : [§8 — Phase 5](08-plan-implementation.md#sec-8.5).

**Fiches** : [§7.15 `systems/save.rs`](07-specifications/07.15-systems-save.md), [§7.12 `game/mod.rs`](07-specifications/07.12-game-mod.md), [§7.16 `lib.rs`, `main.rs`, `prelude.rs`](07-specifications/07.16-lib-main-prelude.md). **Concepts** : sérialisation et DTO ([§3.12](03-concepts-rust.md#sec-3.12)), erreurs récupérables ([§3.11](03-concepts-rust.md#sec-3.11)), doctests ([§9.5](09-strategie-de-tests.md#sec-9.5)).

**Fichiers**

- [ ] [`systems/save.rs`](../src/systems/save.rs) (DTO, blueprints) + `Game::to_save`/`from_save` dans [`game/mod.rs`](../src/game/mod.rs)
- [ ] Commande `save` + chargement au démarrage si `save.json` existe ([`main.rs`](../src/main.rs))
- [ ] [`README.md`](../README.md)

**Tests et validation**

- [ ] Aller-retour sauvegarde : `Game::to_save` → `Game::from_save` conserve lieu, quêtes, inventaire, équipement et `boss_defeated` ; `save`/`load` sur fichier temporaire restaure les mêmes `SaveData`.
- [ ] Version : `validate_version` accepte la version courante et `0`, refuse `SAVE_VERSION + 1` ; JSON mal formé signalé comme erreur `serde`.
- [ ] Rejets `SaveError::InvalidData` : lieu inconnu, quête inconnue, index d'objectif hors bornes, objet non équipable, slot incohérent, sac trop grand.
- [ ] `hp` borné au maximum effectif au chargement (bonus d'amulette recalculé) ; `cargo test --doc` vérifie `Entity::heal` et `Dice`.
- [ ] Essai manuel : `cargo run`, sauvegarder, quitter, relancer et vérifier la reprise.

**Pièges à garder en tête**

- Convertir les trait objects en `ItemBlueprint` plutôt que de tenter de les sérialiser ; ne sauvegarder que les stats de base (les bonus sont recalculés) ; valider le JSON dans `Game::from_save` ; borner `hp` après avoir reconstruit l'équipement ; `save` indisponible en combat ; aucun avertissement de documentation ([§8 — Phase 5](08-plan-implementation.md#sec-8.5), [§5.9](05-conception-du-jeu.md#sec-5.9), [§7.15](07-specifications/07.15-systems-save.md)).

**Fin de phase**

- [ ] `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` ✅
- [ ] `cargo doc --no-deps` sans avertissement ✅
- [ ] Critère d'acceptation : quitter puis relancer restaure la partie.
- [ ] Auto-évaluation : [Architecture](16-auto-evaluation.md#sec-16.5), [Tests, I/O et déterminisme](16-auto-evaluation.md#sec-16.7), [Données et sauvegarde](16-auto-evaluation.md#sec-16.8), [Conventions et qualité](16-auto-evaluation.md#sec-16.10).
- [ ] Exercices facultatifs : les 2 « À toi de jouer » de la phase sont détaillés en [§8 — Phase 5](08-plan-implementation.md#sec-8.5) et indexés en [§4.4](04-exemples-pedagogiques.md#sec-4.4).

---

> **Fin du document.** Le programme décrit ici est entièrement implémenté dans ce dépôt : lance-le avec `cargo run`, relis ce guide au fil du code, et coche le journal au fil de tes propres relectures.

---

[← §16. Auto-évaluation](16-auto-evaluation.md) · [↑ Sommaire](../GUIDE.md)
