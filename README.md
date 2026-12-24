# Rust-Tale — RPG pédagogique en Rust

Rust-Tale est un petit RPG en mode texte, écrit en Rust pour apprendre la **programmation orientée objet au sens de Rust** : traits, composition, ownership et polymorphisme dynamique — sans héritage ni classes.

Le jeu se déroule dans un monde de 6 zones (Village, Forêt, Routes, Ruines, Cavernes, Donjon), avec combats au tour par tour, équipement, butin, deux quêtes et un boss final. Les commentaires du code, la documentation rustdoc et les textes affichés sont en français ; les identifiants du code restent en anglais.

## Prérequis et lancement

Prérequis : une toolchain Rust récente (édition 2024).

```bash
cargo run          # lance le jeu dans le terminal
cargo test         # tests unitaires, d'intégration et doctests
```

Au démarrage, si un fichier `save.json` existe dans le répertoire courant, la partie est chargée automatiquement ; sinon une nouvelle partie commence au Village. Supprime `save.json` pour repartir de zéro.

## Commandes du jeu

Les commandes sont insensibles à la casse et aux accents courants ; les index commencent à **0**.

| Commande | Alias / variantes | Effet |
|----------|-------------------|-------|
| `look` | `regarder` | Décrit le lieu courant (sorties, PNJ). |
| `status` | `statut` | Affiche la fiche du personnage et ses statistiques effectives. |
| `inventory` | `inventaire` | Liste le sac (index 0-based) et les objets équipés. |
| `quest` | `quetes`, `quêtes` | Affiche le journal de quêtes et leur progression. |
| `go <direction>` | `aller <direction>`, ou directement `n`/`nord`, `s`/`sud`, `e`/`est`, `o`/`ouest` | Se déplace dans une direction. |
| `talk <nom>` | `parler <nom>` | Parle au PNJ présent dans le lieu courant (ex. `talk ancien`). |
| `use <index>` | `utiliser <index>` | Utilise un consommable du sac (soin). |
| `equip <index>` | `equiper <index>` | Équipe un objet du sac. |
| `unequip <slot>` | `desequiper <slot>` | Déséquipe un emplacement (`main`, `torse`, `tete`, `pieds`, `amulette`, `off`…). |
| `attack <index>` | `attaque <index>` | En combat : attaque l'ennemi d'index donné. |
| `special` | `speciale` | En combat : attaque spéciale de classe (cooldown de 3 tours). |
| `flee` | `fuir` | En combat : tente de fuir. |
| `help` | `aide`, `?` | Affiche l'aide. |
| `save` | `sauver`, `sauvegarder` | Écrit la partie dans `save.json`. |
| `quit` | `quitter` | Quitte le jeu. |

Quelques règles utiles :

- Parler à l'Ancien au Village lance la quête principale et la quête secondaire. La Forêt mène aux Ruines à l'est, mais la **Clé de la crypte** est requise (butin de gobelin) ; elle n'est pas consommée.
- Entrer dans le Village soigne entièrement le personnage.
- Le Donjon déclenche le combat contre le Dragon de cendre tant qu'il n'a pas été vaincu ; sa victoire est mémorisée dans la sauvegarde.
- Pendant un combat, seules les actions de combat (`attack`, `special`, `use`, `flee`) sont disponibles, ainsi que `quit`.
- La défaite ou la fin de la quête principale termine la partie ; pense à sauvegarder avant.

## Sauvegarde

- Format **JSON lisible** dans `save.json` (`systems/save.rs`).
- Les trait objects (`Box<dyn …>`) ne sont jamais sérialisés : la sauvegarde stocke des **données** (`ItemBlueprint`), et les objets sont reconstruits au chargement par `ItemBlueprint::instantiate()`.
- Les statistiques stockées sont les **stats de base** du personnage ; les bonus d'équipement sont recalculés à partir des objets équipés, sans double comptage. Les PV sont re-bornés au maximum effectif.
- Le fichier contient la version du format, l'état du joueur, le lieu courant, le drapeau `boss_defeated` et les quêtes avec leurs objectifs.
- Au chargement, `Game::from_save` valide la version, le lieu, les quêtes, les index d'objectifs, les emplacements d'équipement et la capacité du sac. Une sauvegarde incohérente est refusée proprement avec une erreur (`SaveError::InvalidData` ou `SaveError::UnsupportedVersion`).
- Le générateur aléatoire n'est pas sauvegardé : un nouveau tirage système est créé au chargement.

## Architecture

Le projet est une bibliothèque (`src/lib.rs`) avec un binaire mince (`src/main.rs`) qui ne fait qu'injecter l'entrée/sortie standard.

- **Composition plutôt qu'héritage** : `Player` et `Enemy` possèdent un `Character` et implémentent les traits `Entity`/`Combatant` par délégation explicite.
- **Traits** : `Entity`, `Combatant`, `Item`, `Consumable`, `Equippable` définissent les contrats. Ils sont object-safe et utilisés via `Box<dyn …>` quand le comportement doit être polymorphe.
- **Objets** : `InventoryItem` est un enum de trait objects (`Equippable`, `Consumable`, `Quest`) ; pas d'`Any` ni de downcast.
- **Quêtes et monde** : les objectifs référencent des identifiants (`LocationId`, `NpcId`, `QuestId`) plutôt que des références vers `World`, ce qui évite les lifetimes dans l'état du jeu et simplifie la sauvegarde.
- **I/O et hasard injectés** : `Game::run_with(input: impl BufRead, output: impl Write)` et `Game::new_seeded(seed)` rendent le jeu testable sans terminal ni hasard système. Aucun `Rc<RefCell<_>>` dans le cœur.
- **Erreurs** : enums `thiserror` dans `errors.rs` (`GameError`, `CombatError`, `InventoryError`, `QuestError`, `SaveError`, `ParseError`…) et alias local `errors::Result<T>`. Pas d'`unwrap()` hors tests ; les erreurs de saisie sont affichées sans quitter le jeu.
- **Sauvegarde** : DTO `serde` (`SaveData`, `PlayerSave`, `QuestSave`, `ObjectiveSave`) et `ItemBlueprint`.

### Arborescence

```text
src/
├── lib.rs              # racine de la bibliothèque
├── main.rs             # point d'entrée mince (chargement auto de save.json)
├── prelude.rs          # ré-exports des types courants
├── errors.rs           # erreurs et alias Result<T>
├── traits/             # Entity, Combatant, Item, Consumable, Equippable, ItemBlueprint…
├── items/              # Weapon, Armor, Amulet, Potion, QuestItem, InventoryItem
├── game/               # Game (boucle), entity, inventory, combat, quest, world
└── systems/            # dice (RNG injecté), input (parsing), save (JSON)
tests/
├── game_flow.rs        # scénarios d'intégration avec I/O injectée (Cursor)
└── guide_links.rs      # cohérence des liens, ancres et renvois du guide
examples/
└── 01_ownership.rs … 06_errors.rs  # démonstrations pédagogiques autonomes
```

## Qualité et documentation

```bash
cargo fmt --check                              # formatage
cargo check                                    # compilation rapide
cargo clippy --all-targets -- -D warnings      # lints stricts (lib, binaire, tests, exemples)
cargo test                                     # tests unitaires + intégration + doctests
cargo doc --no-deps --open                     # documentation rustdoc
```

Les exemples pédagogiques se lancent individuellement :

```bash
cargo run --example 01_ownership
cargo run --example 02_structs_enums
cargo run --example 03_traits
cargo run --example 04_generics_vs_dyn
cargo run --example 05_lifetimes
cargo run --example 06_errors
```

Chaque module de jeu porte en tête `//!` et les marqueurs `// CONCEPT:`, `// WHY:`, `// ALTERNATIVE:`, `// WARNING:`, `// EXERCICE:` et `// RUST BOOK:` pour relier le code aux concepts du *Rust Book*.
