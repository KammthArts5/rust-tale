[← Sommaire](../GUIDE.md)

# 6. Architecture du projet

Cette section montre où vit chaque chose : l'arborescence des fichiers, les dépendances entre modules, le rôle de chaque fichier, et les dix décisions d'architecture qui tiennent le projet debout.

## <a id="sec-6.1"></a>6.1 Arborescence

À la fin du projet, tes fichiers sont organisés ainsi :

```text
rust-tale/
├── .gitignore                   ← ignore /target et /save.json
├── Cargo.lock                   ← versions verrouillées (généré par Cargo)
├── Cargo.toml
├── GUIDE.md                     ← accueil du guide (sommaire, mode d'emploi)
├── guide/                       ← le guide, un fichier par chapitre (§1 à §17)
│   ├── 01-mise-en-place.md … 03-concepts-rust.md
│   ├── 04-exemples-pedagogiques.md
│   ├── 05-conception-du-jeu.md
│   ├── 06-architecture.md
│   ├── 07-specifications/       ← un fichier par module (§7.1 à §7.16)
│   └── 08-plan-implementation.md … 17-journal-de-progression.md
├── README.md                    ← guide de lancement (Phase 5)
├── save.json                    ← sauvegarde créée à l'exécution (ignorée par Git)
├── examples/                    ← démos pédagogiques isolées
│   ├── 01_ownership.rs
│   ├── 02_structs_enums.rs
│   ├── 03_traits.rs
│   ├── 04_generics_vs_dyn.rs
│   ├── 05_lifetimes.rs
│   └── 06_errors.rs
├── tests/
│   ├── game_flow.rs             ← tests d'intégration bout en bout (I/O injectée)
│   └── guide_links.rs           ← cohérence des liens et renvois du guide
├── target/                      ← artefacts de compilation (généré, ignoré par Git)
└── src/
    ├── lib.rs                   ← racine de la bibliothèque (modules publics)
    ├── main.rs                  ← point d'entrée mince (utilise `rust_tale::…`)
    ├── prelude.rs
    ├── errors.rs
    ├── traits/
    │   ├── mod.rs
    │   ├── entity.rs
    │   ├── combatant.rs
    │   ├── item.rs
    │   └── dynamic.rs
    ├── items/
    │   ├── mod.rs
    │   ├── weapon.rs
    │   ├── armor.rs
    │   ├── amulet.rs
    │   ├── consumable.rs
    │   └── quest_item.rs
    ├── game/
    │   ├── mod.rs
    │   ├── entity.rs
    │   ├── inventory.rs
    │   ├── combat.rs
    │   ├── quest.rs
    │   └── world.rs
    └── systems/
        ├── mod.rs
        ├── dice.rs
        ├── input.rs
        └── save.rs
```

## <a id="sec-6.2"></a>6.2 Graphe de dépendances (conceptuel)

Voici qui dépend de qui, vu de haut :

```text
                        ┌────────────┐
                        │  main.rs   │  (binaire mince)
                        └─────┬──────┘
                              ▼
                        ┌────────────┐
                        │  lib.rs    │  déclare les modules publics
                        └─────┬──────┘
                              ▼
                   ┌────────────────────┐
                   │ prelude + game::Game│
                   └──┬──────┬──────┬───┘
         ┌────────────┘      │      └────────────┐
         ▼                   ▼                   ▼
   ┌──────────┐        ┌──────────┐        ┌──────────┐
   │  items   │◄──────►│  traits  │        │ systems  │
   └────┬─────┘        └────┬─────┘        └────┬─────┘
        │                   │                   │
        └───────────┬───────┴───────────────────┘
                    ▼
              ┌──────────┐
              │  errors  │
              └──────────┘
```

**Règle de dépendance.** `errors` ne dépend d'aucun autre module du crate — il ne référence que des entiers (pour `QuestError::Unknown(u32)`) et les erreurs elles-mêmes. Ensuite, chaque étage s'appuie sur le précédent : `traits` dépend d'`errors`, `items` dépend de `traits`, `game` et `systems` orchestrent le tout, et `main` ne fait que lancer.

> **Nuance importante — cycles de modules.** À l'intérieur d'un même crate, Rust autorise les références circulaires entre **modules**. C'est bien ce qui se passe ici : `systems/input.rs` importe `Direction` depuis `game::world`, `systems/save.rs` utilise `Game`, `game/mod.rs` appelle `systems`, et `traits/item.rs` définit `ItemBlueprint` que `items/mod.rs` instancie. Seuls les cycles entre **crates** sont interdits par Cargo. Le graphe ci-dessus montre donc les flux conceptuels : les allers-retours `game ↔ systems` et `traits ↔ items` sont normaux et n'empêchent pas la compilation. Les décisions ci-dessous (ADR) visent à éviter les cycles de **responsabilités**, pas les imports entre modules d'un même crate.

**Flux d'une commande, de la saisie à la quête.** Pour comprendre où intervenir quand on modifie une règle, voici le trajet complet d'une ligne tapée par le joueur :

1. **Lecture** : `Game::run_with` ([§7.12](07-specifications/07.12-game-mod.md)) affiche le lieu, le joueur et l'éventuel combat (`render`), puis lit une ligne avec `read_line`. La fin de fichier (`EOF`) termine proprement la boucle.
2. **Parsing** : `systems::input::parse` ([§7.14](07-specifications/07.14-systems-input.md)) normalise la ligne et retourne un `Command` typé ou une `ParseError`. Une `ParseError` est affichée par `run_with` avec `⚠️` et la boucle continue sans toucher à l'état du jeu.
3. **Aiguillage** : `Game::handle` ([§7.12](07-specifications/07.12-game-mod.md)) traite d'abord `Quit`, toujours accepté. Si `self.combat` est `Some`, seules les commandes `Attack`, `Special`, `Use` et `Flee` sont converties en `CombatAction` ; les autres affichent « Action indisponible en combat. » sans consommer de tour.
4. **Combat** : `Combat::play_round` ([§7.9](07-specifications/07.09-game-combat.md)) valide l'action avant toute mutation, joue l'initiative du round 1, l'action du joueur, la riposte des ennemis puis la fin de round. Si le combat se termine, `Game::after_combat` attribue XP et butin, émet `EnemyKilled` et met à jour `boss_defeated`.
5. **Exploration** : hors combat, `handle` exécute la commande (déplacement, dialogue, inventaire, équipement, aide, sauvegarde). À chaque déplacement, `enter_location` émet d'abord `LocationVisited` (et s'arrête là si la partie vient de se terminer), puis déclenche le boss du Donjon ou tire une rencontre. Les erreurs d'action (`InventoryError`, etc.) sont affichées avec `⚠️` ; seules les erreurs d'E/S ou de sauvegarde remontent en `GameError`.
6. **Quêtes** : les événements de jeu (`LocationVisited`, `NpcTalked`, `EnemyKilled`, `ItemGained`) passent par `Game::notify_quests` → `QuestLog::notify` ([§7.10](07-specifications/07.10-game-quest.md)). Celui-ci retourne les messages de progression et les récompenses des quêtes terminées ; `Game` applique les récompenses (XP, objets via `give_item`, qui peut émettre un nouvel `ItemGained`), puis arrête la partie si la quête principale vient d'être terminée.
7. **Rendu suivant** : la boucle revient à `render` ; si `running` est devenu `false` (Quit, défaite ou quête principale terminée), `run_with` rend la main avec `Ok(())`.

---

## <a id="sec-6.3"></a>6.3 Rôle de chaque fichier

Ce tableau est ta carte de navigation dans le code : pour chaque fichier, son rôle et les concepts qu'il illustre.

| Fiche §7 | Fichier | Rôle | Concepts majeurs |
|----------|---------|------|------------------|
| [7.16](07-specifications/07.16-lib-main-prelude.md) | `lib.rs` | Racine de la bibliothèque : déclare `pub mod` | visibilité, modules, tests d'intégration |
| [7.16](07-specifications/07.16-lib-main-prelude.md) | `main.rs` | Point d'entrée mince : charge la sauvegarde ou crée `Game`, I/O réelle | `Result` en `main`, `BufRead`/`Write` |
| [7.16](07-specifications/07.16-lib-main-prelude.md) | `prelude.rs` | Ré-exports des types courants | modules, `pub use` |
| [7.1](07-specifications/07.01-errors.md) | `errors.rs` | Toutes les erreurs (`GameError`, sous-erreurs, `ParseError`, `UseError`, `SaveError`) + `Result` | enums, `thiserror`, `From`, `?` |
| [7.2](07-specifications/07.02-traits-entity.md) | `traits/mod.rs` | Déclarations privées + ré-exports publics des traits | modules, `pub use` |
| [7.2](07-specifications/07.02-traits-entity.md) | `traits/entity.rs` | Contrat « entité vivante » | traits, méthodes par défaut |
| [7.3](07-specifications/07.03-traits-combatant.md) | `traits/combatant.rs` | Contrat « combattant » | supertraits, object safety |
| [7.4](07-specifications/07.04-traits-item.md) | `traits/item.rs` | Contrats objets/équipement + `ItemBlueprint` | traits, `self: Box<Self>`, `Add`, serde |
| [7.5](07-specifications/07.05-traits-dynamic.md) | `traits/dynamic.rs` | Alias de trait objects | `Box<dyn Trait>`, DST |
| [7.6](07-specifications/07.06-items.md) | `items/mod.rs` | Enum `InventoryItem`, noms canoniques, `ItemBlueprint::instantiate` | enums de trait objects, delegation |
| [7.6](07-specifications/07.06-items.md) | `items/weapon.rs` | Arme concrète | structs, `impl Trait for Type`, derive |
| [7.6](07-specifications/07.06-items.md) | `items/armor.rs` | Armure concrète (Chest) | idem |
| [7.6](07-specifications/07.06-items.md) | `items/amulet.rs` | Amulette concrète (Amulet) | idem |
| [7.6](07-specifications/07.06-items.md) | `items/consumable.rs` | Potion et consommables | consommation par move, `Box<Self>` |
| [7.6](07-specifications/07.06-items.md) | `items/quest_item.rs` | Objet de quête | struct simple, `impl Item` |
| [7.7](07-specifications/07.07-game-entity.md) | `game/entity.rs` | `Character`, `Player`, `Enemy`, `Npc` | composition, délégation, enums |
| [7.8](07-specifications/07.08-game-inventory.md) | `game/inventory.rs` | Sac + slots équipés | `Vec`, `BTreeMap`, ownership |
| [7.9](07-specifications/07.09-game-combat.md) | `game/combat.rs` | Résolution des combats | `&mut` ciblés, état, RNG |
| [7.10](07-specifications/07.10-game-quest.md) | `game/quest.rs` | Journal et progression | enums, événements, itérateurs |
| [7.11](07-specifications/07.11-game-world.md) | `game/world.rs` | Zones, sorties, rencontres | `HashMap`, références retournées |
| [7.12](07-specifications/07.12-game-mod.md) | `game/mod.rs` | `Game`, boucle, commandes | orchestration, `impl BufRead/Write` |
| [7.13](07-specifications/07.13-systems-dice.md) | `systems/mod.rs` | Déclarations des sous-modules | modules |
| [7.13](07-specifications/07.13-systems-dice.md) | `systems/dice.rs` | Dés et hasard | generics `R: Rng` |
| [7.14](07-specifications/07.14-systems-input.md) | `systems/input.rs` | Parsing des commandes | `match`, `FromStr`, erreurs |
| [7.15](07-specifications/07.15-systems-save.md) | `systems/save.rs` | Sauvegarde JSON | serde, DTO, conversions |
| [§4.2](04-exemples-pedagogiques.md#sec-4.2) | `examples/*.rs` | Démos isolées | chaque concept, sans le bruit du jeu |
| [§9.4](09-strategie-de-tests.md#sec-9.4) | `tests/game_flow.rs` | Tests bout en bout (5 scénarios) | I/O injectée, assertions |
| [§9.4](09-strategie-de-tests.md#sec-9.4) | `tests/guide_links.rs` | Cohérence du guide : liens, ancres et renvois (outil du dépôt de guide, pas du jeu) | lecture de fichiers, test sans dépendance |

**Où ajouter quoi ?** Ce tableau répond à la question la plus fréquente quand on étend le jeu : « je veux ajouter X, quels fichiers dois-je toucher ? ». Il complète les fiches [§7](07-specifications/README.md) et la méthode de [§5.10](05-conception-du-jeu.md#sec-5.10).

| Besoin | Fichiers à toucher | Points d'attention |
|--------|--------------------|--------------------|
| Un nouvel objet consommable | [`items/consumable.rs`](../src/items/consumable.rs) ou un nouveau type dans `items/`, [`items/mod.rs`](../src/items/mod.rs), puis un endroit qui le crée (`Game::drop_loot`, récompense de quête) | Si l'objet doit survivre à la sauvegarde : ajouter une variante `ItemBlueprint` ([`traits/item.rs`](../src/traits/item.rs)) et son `instantiate` ([§7.6](07-specifications/07.06-items.md)). |
| Une nouvelle arme, armure ou amulette | [`items/weapon.rs`](../src/items/weapon.rs), [`items/armor.rs`](../src/items/armor.rs) ou [`items/amulet.rs`](../src/items/amulet.rs), [`items/mod.rs`](../src/items/mod.rs), [`game/mod.rs`](../src/game/mod.rs) pour le butin | Les six slots existent déjà dans `EquipmentSlot` ; un nouveau type de slot demande de compléter `FromStr`, `Display` et `EQUIPMENT_SLOTS`. |
| Un nouvel ennemi | [`game/entity.rs`](../src/game/entity.rs) (`EnemyKind`, `Enemy::new`), [`game/mod.rs`](../src/game/mod.rs) (`drop_loot`), [`game/world.rs`](../src/game/world.rs) (`World::starter`) | Mettre à jour la table [§5.8](05-conception-du-jeu.md#sec-5.8), le `match` exhaustif de `drop_loot` et le combat éventuel du boss. |
| Une nouvelle zone | [`game/world.rs`](../src/game/world.rs) (`LocationId`, `World::starter`), [`game/mod.rs`](../src/game/mod.rs) si un verrou ou un événement spécial s'applique | Conserver des sorties symétriques et tester le cycle complet ; la sauvegarde stocke l'identifiant numérique. |
| Une nouvelle quête ou un objectif | [`game/quest.rs`](../src/game/quest.rs) (`Quest`, `GameEvent`, `Quest::from_id`), [`game/mod.rs`](../src/game/mod.rs) (`talk`, `notify_quests`) | `QuestId` et `Quest::from_id` doivent connaître la nouvelle quête ; sauvegarder objectifs et état via les DTO existants. |
| Une nouvelle commande | [`systems/input.rs`](../src/systems/input.rs) (`Command`, `parse`), [`game/mod.rs`](../src/game/mod.rs) (`handle`, `HELP_TEXT`) | L'ajouter au `match` de `handle`, décider si elle est utilisable en combat, mettre à jour `README.md` et les tests de parsing. |
| Une nouvelle classe jouable | [`game/entity.rs`](../src/game/entity.rs) (`CharacterClass`, `base_stats`, `level_gains`, `Display`), [`game/combat.rs`](../src/game/combat.rs) (`special_name`, `special_damage`) | Compléter les `match` exhaustifs, les tests de création/level-up et la table [§5.2](05-conception-du-jeu.md#sec-5.2). |
| Une nouvelle erreur métier | [`errors.rs`](../src/errors.rs) | Ajouter la variante, son message `Display`, l'éventuel `#[from]` dans `GameError`, puis traiter les `match` signalés par le compilateur. |

## <a id="sec-6.4"></a>6.4 Décisions d'architecture (ADR condensés)

Un ADR (Architecture Decision Record) consigne une décision technique, sa justification et l'alternative rejetée — pour se souvenir du pourquoi, pas seulement du quoi. Voici les dix qui structurent le projet :

| # | Décision | Justification | Alternative rejetée | Où c'est appliqué |
|---|----------|---------------|---------------------|-------------------|
| AD-1 | **Composition** (`Player { character, … }`) | pas d'héritage en Rust ; délégation explicite | trait `Character` + downcast | [`game/entity.rs`](../src/game/entity.rs), [§7.7](07-specifications/07.07-game-entity.md) |
| AD-2 | Quêtes par **IDs**, pas de `&Location` | pas de lifetimes envahissantes ; sérialisation simple | `Quest<'world>` (montré dans [`examples/05_lifetimes.rs`](../examples/05_lifetimes.rs)) | [`game/quest.rs`](../src/game/quest.rs), [§7.10](07-specifications/07.10-game-quest.md) |
| AD-3 | `InventoryItem` = **enum de trait objects** | dispatch clair, pas de downcast unsafe | `Box<dyn Item>` + `Any` | [`items/mod.rs`](../src/items/mod.rs), [§7.6](07-specifications/07.06-items.md) |
| AD-4 | Combat : `&mut Player` passé par action | emprunts disjoints, zéro `RefCell` | `Rc<RefCell<Player>>` | [`game/combat.rs`](../src/game/combat.rs), [§7.9](07-specifications/07.09-game-combat.md) |
| AD-5 | I/O **générique** (`impl BufRead/Write`) | tests sans stdin/stdout | traits `IoDevice` maison | [`game/mod.rs`](../src/game/mod.rs) (`run_with`), [§7.12](07-specifications/07.12-game-mod.md) |
| AD-6 | `thiserror` dans le cœur, `Result` maison | messages clairs, propagation `?` | `anyhow` partout | [`errors.rs`](../src/errors.rs), [§7.1](07-specifications/07.01-errors.md) |
| AD-7 | Pas d'ECS | complexité inutile pour 1 joueur / N ennemis | Bevy ECS | `Combat` possède `Vec<Enemy>`, `Game` possède un seul `Player` ([`game/combat.rs`](../src/game/combat.rs)) |
| AD-8 | `serde` via **blueprints** | trait objects non sérialisables | serializers custom | [`systems/save.rs`](../src/systems/save.rs), [`traits/item.rs`](../src/traits/item.rs), [§7.15](07-specifications/07.15-systems-save.md) |
| AD-9 | **RNG injecté** (`Dice<R: Rng>`, `Game::new_seeded`) | tests déterministes sans variable globale | `rand::rng()` global | [`systems/dice.rs`](../src/systems/dice.rs), [`game/mod.rs`](../src/game/mod.rs), [§7.13](07-specifications/07.13-systems-dice.md) |
| AD-10 | `lib.rs` + `main.rs` mince | tests d'intégration et doc tests importent `rust_tale::…` | tests dans `main.rs` uniquement | [`lib.rs`](../src/lib.rs), [`main.rs`](../src/main.rs), [§7.16](07-specifications/07.16-lib-main-prelude.md) |

> **À consulter** : plusieurs décisions répondent directement aux pièges du [§12](12-pieges-et-anti-patterns.md) (clone réflexe, `Rc<RefCell>`, abstractions prématurées) et à la FAQ ([§15](15-faq.md)) : quêtes par IDs (AD-2), `thiserror` plutôt qu'`anyhow` (AD-6), `lib.rs` + `main.rs` (AD-10).

---

[← §5. Conception du jeu](05-conception-du-jeu.md) · [§7. Spécifications des modules →](07-specifications/README.md)
