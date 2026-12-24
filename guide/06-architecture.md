[← Sommaire](../GUIDE.md)

# 6. Architecture du projet

Cette section montre où vit chaque chose : l'arborescence des fichiers, les dépendances entre modules, le rôle de chaque fichier, et les dix décisions d'architecture qui tiennent le projet debout.

## <a id="sec-6.1"></a>6.1 Arborescence

À la fin du projet, tes fichiers sont organisés ainsi :

```text
rust-tale/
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
├── examples/                    ← démos pédagogiques isolées
│   ├── 01_ownership.rs
│   ├── 02_structs_enums.rs
│   ├── 03_traits.rs
│   ├── 04_generics_vs_dyn.rs
│   ├── 05_lifetimes.rs
│   └── 06_errors.rs
├── tests/
│   ├── game_flow.rs             ← test d'intégration bout en bout
│   └── guide_links.rs           ← cohérence des liens et renvois du guide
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

---

## <a id="sec-6.3"></a>6.3 Rôle de chaque fichier

Ce tableau est ta carte de navigation dans le code : pour chaque fichier, son rôle et les concepts qu'il illustre.

| Fichier | Rôle | Concepts majeurs |
|---------|------|------------------|
| `lib.rs` | Racine de la bibliothèque : déclare `pub mod` | visibilité, modules, tests d'intégration |
| `main.rs` | Point d'entrée mince : charge la sauvegarde ou crée `Game`, I/O réelle | `Result` en `main`, `BufRead`/`Write` |
| `prelude.rs` | Ré-exports des types courants | modules, `pub use` |
| `errors.rs` | Toutes les erreurs (`GameError`, sous-erreurs, `ParseError`, `UseError`, `SaveError`) + `Result` | enums, `thiserror`, `From`, `?` |
| `traits/mod.rs` | Déclarations privées + ré-exports publics des traits | modules, `pub use` |
| `traits/entity.rs` | Contrat « entité vivante » | traits, méthodes par défaut |
| `traits/combatant.rs` | Contrat « combattant » | supertraits, object safety |
| `traits/item.rs` | Contrats objets/équipement + `ItemBlueprint` | traits, `self: Box<Self>`, `Add`, serde |
| `traits/dynamic.rs` | Alias de trait objects | `Box<dyn Trait>`, DST |
| `items/mod.rs` | Enum `InventoryItem`, noms canoniques, `ItemBlueprint::instantiate` | enums de trait objects, delegation |
| `items/weapon.rs` | Arme concrète | structs, `impl Trait for Type`, derive |
| `items/armor.rs` | Armure concrète (Chest) | idem |
| `items/amulet.rs` | Amulette concrète (Amulet) | idem |
| `items/consumable.rs` | Potion et consommables | consommation par move, `Box<Self>` |
| `items/quest_item.rs` | Objet de quête | struct simple, `impl Item` |
| `game/entity.rs` | `Character`, `Player`, `Enemy`, `Npc` | composition, délégation, enums |
| `game/inventory.rs` | Sac + slots équipés | `Vec`, `BTreeMap`, ownership |
| `game/combat.rs` | Résolution des combats | `&mut` ciblés, état, RNG |
| `game/quest.rs` | Journal et progression | enums, événements, itérateurs |
| `game/world.rs` | Zones, sorties, rencontres | `HashMap`, références retournées |
| `game/mod.rs` | `Game`, boucle, commandes | orchestration, `impl BufRead/Write` |
| `systems/mod.rs` | Déclarations des sous-modules | modules |
| `systems/dice.rs` | Dés et hasard | generics `R: Rng` |
| `systems/input.rs` | Parsing des commandes | `match`, `FromStr`, erreurs |
| `systems/save.rs` | Sauvegarde JSON | serde, DTO, conversions |
| `examples/*.rs` | Démos isolées | chaque concept, sans le bruit du jeu |
| `tests/game_flow.rs` | Test bout en bout | I/O injectée, assertions |
| `tests/guide_links.rs` | Cohérence du guide : liens, ancres et renvois | lecture de fichiers, test sans dépendance |

## <a id="sec-6.4"></a>6.4 Décisions d'architecture (ADR condensés)

Un ADR (Architecture Decision Record) consigne une décision technique, sa justification et l'alternative rejetée — pour se souvenir du pourquoi, pas seulement du quoi. Voici les dix qui structurent le projet :

| # | Décision | Justification | Alternative rejetée |
|---|----------|---------------|---------------------|
| AD-1 | **Composition** (`Player { character, … }`) | pas d'héritage en Rust ; délégation explicite | trait `Character` + downcast |
| AD-2 | Quêtes par **IDs**, pas de `&Location` | pas de lifetimes envahissantes ; sérialisation simple | `Quest<'world>` (montré dans [`examples/05_lifetimes.rs`](../examples/05_lifetimes.rs)) |
| AD-3 | `InventoryItem` = **enum de trait objects** | dispatch clair, pas de downcast unsafe | `Box<dyn Item>` + `Any` |
| AD-4 | Combat : `&mut Player` passé par action | emprunts disjoints, zéro `RefCell` | `Rc<RefCell<Player>>` |
| AD-5 | I/O **générique** (`impl BufRead/Write`) | tests sans stdin/stdout | traits `IoDevice` maison |
| AD-6 | `thiserror` dans le cœur, `Result` maison | messages clairs, propagation `?` | `anyhow` partout |
| AD-7 | Pas d'ECS | complexité inutile pour 1 joueur / N ennemis | Bevy ECS |
| AD-8 | `serde` via **blueprints** | trait objects non sérialisables | serializers custom |
| AD-9 | **RNG injecté** (`Dice<R: Rng>`, `Game::new_seeded`) | tests déterministes sans variable globale | `rand::rng()` global |
| AD-10 | `lib.rs` + `main.rs` mince | tests d'intégration et doc tests importent `rust_tale::…` | tests dans `main.rs` uniquement |

> **À consulter** : plusieurs décisions répondent directement aux pièges du [§12](12-pieges-et-anti-patterns.md) (clone réflexe, `Rc<RefCell>`, abstractions prématurées) et à la FAQ ([§15](15-faq.md)) : quêtes par IDs (AD-2), `thiserror` plutôt qu'`anyhow` (AD-6), `lib.rs` + `main.rs` (AD-10).

---

[← §5. Conception du jeu](05-conception-du-jeu.md) · [§7. Spécifications des modules →](07-specifications/README.md)
