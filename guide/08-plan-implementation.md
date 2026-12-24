[← Sommaire](../GUIDE.md)

# 8. Plan d'implémentation

Le projet se construit en six phases, chacune livrant quelque chose de compilable et de testable. Pour chaque phase, tu trouveras l'objectif, les fichiers à créer, les concepts mis en œuvre, les tests attendus et un critère d'acceptation. Une phase n'est jamais à moitié finie : on ne passe à la suivante que lorsque le rituel de fin de phase est vert.

**Tableau de bord par phase.** Pour ne pas naviguer à vue entre les chapitres, chaque phase est reliée ci-dessous à ses modules ([§7](07-specifications/README.md)), à ses fiches de concepts ([§3](03-concepts-rust.md)), à ses exemples exécutables ([§4](04-exemples-pedagogiques.md)) et aux thèmes d'auto-évaluation concernés ([§16](16-auto-evaluation.md)) :

| Phase | Modules §7 | Fiches §3 | Exemples §4 | Thèmes §16 |
|-------|------------|-----------|-------------|------------|
| **0** | [§7.16](07-specifications/07.16-lib-main-prelude.md) (arborescence, [§1.4](01-mise-en-place.md#sec-1.4)) | — | — | — |
| **1** | [§7.1](07-specifications/07.01-errors.md) à [§7.5](07-specifications/07.05-traits-dynamic.md), [§7.13](07-specifications/07.13-systems-dice.md), [§7.16](07-specifications/07.16-lib-main-prelude.md) | [§3.7](03-concepts-rust.md#sec-3.7), [§3.8](03-concepts-rust.md#sec-3.8), [§3.11](03-concepts-rust.md#sec-3.11), [§3.12](03-concepts-rust.md#sec-3.12) | `01_ownership`, `03_traits` | [Traits et génériques](16-auto-evaluation.md#sec-16.2) · [Erreurs](16-auto-evaluation.md#sec-16.4) |
| **2** | [§7.6](07-specifications/07.06-items.md), [§7.7](07-specifications/07.07-game-entity.md), [§7.8](07-specifications/07.08-game-inventory.md) | [§3.1](03-concepts-rust.md#sec-3.1), [§3.2](03-concepts-rust.md#sec-3.2), [§3.4](03-concepts-rust.md#sec-3.4), [§3.5](03-concepts-rust.md#sec-3.5), [§3.9](03-concepts-rust.md#sec-3.9) | `02_structs_enums` | [Ownership et borrowing](16-auto-evaluation.md#sec-16.1) · [Enums et matching](16-auto-evaluation.md#sec-16.3) · [Types, collections et modules](16-auto-evaluation.md#sec-16.6) |
| **3** | [§7.9](07-specifications/07.09-game-combat.md), [§7.10](07-specifications/07.10-game-quest.md), [§7.11](07-specifications/07.11-game-world.md) | [§3.2](03-concepts-rust.md#sec-3.2), [§3.3](03-concepts-rust.md#sec-3.3), [§3.6](03-concepts-rust.md#sec-3.6), [§3.9](03-concepts-rust.md#sec-3.9) | `04_generics_vs_dyn`, `05_lifetimes` | [Ownership et borrowing](16-auto-evaluation.md#sec-16.1) · [Enums et matching](16-auto-evaluation.md#sec-16.3) · [Architecture](16-auto-evaluation.md#sec-16.5) · [Boucle de jeu et systèmes](16-auto-evaluation.md#sec-16.9) |
| **4** | [§7.12](07-specifications/07.12-game-mod.md), [§7.14](07-specifications/07.14-systems-input.md), [§7.16](07-specifications/07.16-lib-main-prelude.md) | [§3.6](03-concepts-rust.md#sec-3.6), [§3.8](03-concepts-rust.md#sec-3.8), [§3.10](03-concepts-rust.md#sec-3.10) | `06_errors` | [Enums et matching](16-auto-evaluation.md#sec-16.3) · [Tests, I/O et déterminisme](16-auto-evaluation.md#sec-16.7) · [Boucle de jeu et systèmes](16-auto-evaluation.md#sec-16.9) · [Tous les thèmes](16-auto-evaluation.md) |
| **5** | [§7.12](07-specifications/07.12-game-mod.md), [§7.15](07-specifications/07.15-systems-save.md) | [§3.12](03-concepts-rust.md#sec-3.12) (serde, DTO) | — | [Architecture](16-auto-evaluation.md#sec-16.5) · [Tests, I/O et déterminisme](16-auto-evaluation.md#sec-16.7) · [Données et sauvegarde](16-auto-evaluation.md#sec-16.8) |

**Dépendances entre phases.** Chaque phase ajoute une couche sans revenir sur la précédente ; ce tableau t'indique ce qui doit déjà exister avant de commencer :

| Phase | Dépend de | Ce qu'elle apporte aux phases suivantes |
|-------|-----------|------------------------------------------|
| **0** | — | Le squelette `lib.rs`/`main.rs` et les dépendances `Cargo.toml` |
| **1** | Phase 0 | `errors`, les traits (`Entity`, `Combatant`, `Item`…), `Dice<R>`, le prelude minimal |
| **2** | Phases 0–1 | `items`, `Player`/`Enemy`/`Npc`, `Inventory` : tout ce que manipulent le combat, les quêtes et la boucle |
| **3** | Phases 0–2 | `Combat::play_round`, les quêtes par événements, `World::starter` |
| **4** | Phases 0–3 | Le parsing, `Game` et sa boucle I/O injectée, les tests d'intégration |
| **5** | Phases 0–4 | Les DTO de sauvegarde, `to_save`/`from_save`, le chargement au démarrage |

Le journal ([§17](17-journal-de-progression.md)) reprend les mêmes éléments, phase par phase, avec les critères d'acceptation à cocher.

Enfin, chaque phase se clôt par des **exercices facultatifs « À toi de jouer »** : chacun correspond à un `// EXERCICE:` déjà annoté dans le code, au fichier indiqué. Le récapitulatif complet, toutes phases confondues, est en [§4.4](04-exemples-pedagogiques.md#sec-4.4).

> **Rituel de fin de phase** : une phase n'est terminée que si ces quatre commandes passent sans erreur — `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`. Si une commande échoue, lis l'erreur avec la méthode du [§11](11-erreurs-compilateur.md) et vérifie la checklist du [§12.7](12-pieges-et-anti-patterns.md#sec-12.7) avant de committer ; coche ensuite le journal ([§17](17-journal-de-progression.md)) et passe l'auto-évaluation ([§16](16-auto-evaluation.md)) sur les thèmes de la phase.

> **Note sur `tests/guide_links.rs`** : ce test existe dans le dépôt du guide pour vérifier automatiquement les liens, les ancres et les renvois `§X.Y` des fichiers Markdown ([§9.4](09-strategie-de-tests.md#sec-9.4)). C'est un outil de maintenance du guide, pas une étape du projet que tu construis : ton propre dépôt de jeu n'a pas besoin de le recréer.

## <a id="sec-8.0"></a>Phase 0 — Mise en place (15 min)

**Objectif** : squelette compilable.

**Fichiers** : [`Cargo.toml`](../Cargo.toml), [`Cargo.lock`](../Cargo.lock) (généré), [`src/lib.rs`](../src/lib.rs), [`src/main.rs`](../src/main.rs), [`src/prelude.rs`](../src/prelude.rs), et l'arborescence de dossiers décrite en [§1.4](01-mise-en-place.md#sec-1.4) et [§6.1](06-architecture.md#sec-6.1).

**Fiche** : [§7.16 `lib.rs`, `main.rs`, `prelude.rs`](07-specifications/07.16-lib-main-prelude.md).

- [ ] Mettre à jour `Cargo.toml` (dépendances [§1.3](01-mise-en-place.md#sec-1.3)).
- [ ] Créer l'arborescence `src/` ([§1.4](01-mise-en-place.md#sec-1.4)) avec des modules vides, dont `src/lib.rs` et `src/prelude.rs` (fichier vide pour l'instant).
- [ ] Déclarer les modules dans `src/lib.rs` (`pub mod …`), pas dans `main.rs`.
- [ ] Laisser `main.rs` minimal (stub) ; il sera branché sur la lib en Phase 4.

**Extrait [`Cargo.toml`](../Cargo.toml)** :

```toml
[package]
name = "rust-tale"
version = "0.1.0"
edition = "2024"
description = "Rust-Tale — RPG textuel pédagogique en Rust"

[dependencies]
rand = "0.9"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
```

**Extrait [`src/lib.rs`](../src/lib.rs)** :

```rust
//! Bibliothèque de Rust-Tale : modules réutilisables et testables.

pub mod errors;
pub mod game;
pub mod items;
pub mod prelude;
pub mod systems;
pub mod traits;
```

**Pièges fréquents** :

- **Déclarer `mod errors;` dans `main.rs`** : les modules vivent dans `lib.rs` ; les redéclarer dans le binaire crée une seconde copie des types et casse les tests d'intégration. Voir AD-10 en [§6.4](06-architecture.md#sec-6.4).
- **Oublier un fichier de module** : `pub mod traits;` exige `src/traits/mod.rs` (ou `src/traits.rs`) ; l'erreur E0583 indique le fichier manquant.
- **Utiliser `edition = "2021"` ou une version de `rand` 0.8** : le guide et le code supposent l'édition 2024 (rustc ≥ 1.85) et l'API de `rand` 0.9 (`random_range`, `StdRng::from_os_rng()`, `seed_from_u64`) — voir [§1.3](01-mise-en-place.md#sec-1.3).
- **Oublier `cargo fmt`** : un squelette non formaté fait échouer `cargo fmt --check` dès la Phase 0.

**Comment vérifier** :

```bash
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

À ce stade, `cargo test` ne lance encore aucun test métier : il doit simplement compiler le squelette sans erreur.

**Critère d'acceptation** : le projet compile avec tous les modules vides et les quatre commandes sont vertes.

## <a id="sec-8.1"></a>Phase 1 — Fondations (2–3 h)

**Objectif** : erreurs, traits, dés, prelude minimal.

**Fichiers** : [`errors.rs`](../src/errors.rs), [`traits/mod.rs`](../src/traits/mod.rs), [`traits/entity.rs`](../src/traits/entity.rs), [`traits/combatant.rs`](../src/traits/combatant.rs), [`traits/item.rs`](../src/traits/item.rs), [`traits/dynamic.rs`](../src/traits/dynamic.rs), [`systems/mod.rs`](../src/systems/mod.rs), [`systems/dice.rs`](../src/systems/dice.rs), [`prelude.rs`](../src/prelude.rs) (squelette).

**Fiches §7** : [§7.1 `errors.rs`](07-specifications/07.01-errors.md), [§7.2 `traits/entity.rs`](07-specifications/07.02-traits-entity.md), [§7.3 `traits/combatant.rs`](07-specifications/07.03-traits-combatant.md), [§7.4 `traits/item.rs`](07-specifications/07.04-traits-item.md), [§7.5 `traits/dynamic.rs`](07-specifications/07.05-traits-dynamic.md), [§7.13 `systems/dice.rs`](07-specifications/07.13-systems-dice.md).

**Concepts** : [§3.7](03-concepts-rust.md#sec-3.7) (traits), [§3.8](03-concepts-rust.md#sec-3.8) (generics), [§3.11](03-concepts-rust.md#sec-3.11) (erreurs), [§3.12](03-concepts-rust.md#sec-3.12) (derive).

- [ ] `errors.rs` complet (enums + `Result`).
- [ ] `Entity` + `Combatant` + `Item`/`Consumable`/`Equippable` + `StatBonus`/`EquipmentSlot`/`ItemBlueprint`.
- [ ] `Dice<R: Rng>` avec RNG générique injecté et tests déterministes.
- [ ] `prelude.rs` minimal : ne ré-exporter que ce qui existe déjà (les types `game`/`items` seront ajoutés en Phase 2/4).
- [ ] Exemples `01_ownership.rs` et `03_traits.rs`.

**Tests** :

- `Dice::new(StdRng::seed_from_u64(42))` : `roll(20)` ∈ [1, 20] sur 1000 lancers et séquence identique pour deux dés de même seed ; cas limites `roll(0) == 1`, `roll_n(0, 6) == 0`, `percent(0)` faux et `percent(100)`/`percent(1_000)` vrais ;
- `Entity::take_damage` borné par `saturating_sub` et `heal` plafonné à `max_hp()` (structure `Dummy` de test dans `traits/entity.rs`) ;
- `Combatant::base_damage_against` retire la défense avec un minimum de 1, et le trait reste utilisable en `&dyn Combatant` ;
- `traits/item.rs` : `EquipmentSlot` (affichage, ordre, sérialisation), `StatBonus` (`Add`), `Equippable` object-safe avec hooks par défaut, aller-retour JSON d'`ItemBlueprint` ;
- conversion `?` d'une erreur interne vers `GameError` (`InventoryError`, `SaveError`) et de `UseError` vers `InventoryError`.

**Pièges fréquents** :

- **Emprunts dans `Entity::heal`** : lis `let max = self.max_hp();` avant d'appeler `self.current_hp_mut()` ; garder un emprunt partagé de `self` pendant l'emprunt mutable déclenche E0502 ([§7.2](07-specifications/07.02-traits-entity.md)).
- **Casser l'object safety** : un trait destiné à `Box<dyn …>` ou `&dyn …` ne doit pas contenir de méthode générique (`fn compare<T>(…)`). Les paramètres polymorphes du jeu s'écrivent `&dyn Entity`, `&dyn Combatant`.
- **Mélanger `UseError` et `InventoryError`** : `UseError` est une erreur basse (consommation), convertie en `InventoryError::Use` par `#[from]` ; `ParseError` reste hors de `GameError` ([§7.1](07-specifications/07.01-errors.md)).
- **Oublier `use rand::Rng;`** : `random_range` est une méthode du trait `Rng`, pas une méthode inhérente de `StdRng` ; l'API 0.9 remplace `gen_range` de la 0.8.
- **Trop exporter dans le prelude** : n'y mets que des types déjà définis ; importer un module vide ou inexistant fait échouer la compilation de tout le crate, et l'alias `Result<T>` à un paramètre peut entrer en conflit avec `std::result::Result<A, B>` ([§7.16](07-specifications/07.16-lib-main-prelude.md)).

**Comment vérifier** :

```bash
cargo test traits::
cargo test systems::dice
cargo run --example 01_ownership
cargo run --example 03_traits
# puis le rituel complet : check, test, clippy, fmt --check
```

**Critère d'acceptation** : `cargo test` vert ; les deux exemples s'exécutent ; les quatre commandes de fin de phase sont vertes.

**À toi de jouer** (facultatif) — chaque exercice est annoté `// EXERCICE:` dans le code, au fichier indiqué :

1. ⭐ `roll_advantage(sides)` dans [`systems/dice.rs`](../src/systems/dice.rs) — deux dés, on garde le maximum ; la borne supérieure se vérifie avec un test seedé ([§3.8](03-concepts-rust.md#sec-3.8)).
2. ⭐ `is_full_hp()` dans [`traits/entity.rs`](../src/traits/entity.rs) — une méthode par défaut de plus, bâtie sur les primitives du contrat ([§3.7](03-concepts-rust.md#sec-3.7)).
3. ⭐ `crit_chance` redéfini pour un type `Boss` dans [`traits/combatant.rs`](../src/traits/combatant.rs) — vérifie que la méthode par défaut n'est plus appelée pour ce type.
4. ⭐⭐ `ItemBlueprint::OffHand` dans [`traits/item.rs`](../src/traits/item.rs) — le `match` de `items/mod.rs` ne compile plus tant que le variant n'est pas géré : l'exhaustivité en action ([§3.6](03-concepts-rust.md#sec-3.6)).
5. ⭐⭐ `CombatError::Timeout` dans [`errors.rs`](../src/errors.rs) — observe quels `match` le compilateur t'oblige à compléter ([§3.11](03-concepts-rust.md#sec-3.11)).
6. ⭐ `BoxedEquippable` remplacé par `Box<dyn Equippable>` dans [`traits/dynamic.rs`](../src/traits/dynamic.rs) — le code compilé est identique : l'alias n'est que de la lisibilité.
7. ⭐ Un type `Goblin` à `crit_chance` 15 % dans [`examples/03_traits.rs`](../examples/03_traits.rs) — un simple `impl` suffit, sans modifier le trait.
8. ⭐ Les deux manipulations d'ownership de [`examples/01_ownership.rs`](../examples/01_ownership.rs) — `consume(potion); peek(&potion);` (E0382) puis `let name = &potion.name; boost(&mut potion, 5);` (E0502).

## <a id="sec-8.2"></a>Phase 2 — Entités, objets et inventaire (3–4 h)

**Objectif** : personnages concrets, objets et inventaire.

**Fichiers** : [`game/entity.rs`](../src/game/entity.rs), [`game/inventory.rs`](../src/game/inventory.rs), [`items/mod.rs`](../src/items/mod.rs), [`items/weapon.rs`](../src/items/weapon.rs), [`items/armor.rs`](../src/items/armor.rs), [`items/amulet.rs`](../src/items/amulet.rs), [`items/consumable.rs`](../src/items/consumable.rs), [`items/quest_item.rs`](../src/items/quest_item.rs).

**Fiches §7** : [§7.6 `items/`](07-specifications/07.06-items.md), [§7.7 `game/entity.rs`](07-specifications/07.07-game-entity.md), [§7.8 `game/inventory.rs`](07-specifications/07.08-game-inventory.md).

**Concepts** : [§3.4](03-concepts-rust.md#sec-3.4) (structs), [§3.5](03-concepts-rust.md#sec-3.5) (enums), [§3.1](03-concepts-rust.md#sec-3.1) (ownership), [§3.2](03-concepts-rust.md#sec-3.2) (borrowing), [§3.9](03-concepts-rust.md#sec-3.9) (trait objects).

> **WHY** : `Player::new` construit un `Inventory` (équipement de départ, potions) ; `game/inventory.rs` doit donc exister dès cette phase, pas en Phase 3.

- [ ] `Character`, `CharacterClass`, `Player`, `Enemy`, `EnemyKind`, `Npc`, `NpcId`.
- [ ] `Weapon`, `Armor`, `Amulet`, `Potion`, `QuestItem` + impls de traits.
- [ ] `InventoryItem` (enum) + `Item` en délégation.
- [ ] `Inventory` : `new`, `add`, `remove`, `equip`, `unequip`, `total_bonus`, `count_named` (`BTreeMap` pour l'équipement).
- [ ] `Player::gain_xp` + level-up par classe ; `Player::equip_item`/`unequip_slot`/`use_item`.
- [ ] Exemples `02_structs_enums.rs`.

**Tests** :

- création de joueur par classe (stats correctes, équipement de départ) ;
- dégâts/soin bornés (`hp` jamais > `max_hp`, `take_damage` saturant) ;
- level-up (XP en reste dans le niveau, stats augmentées, PV restaurés) ;
- inventaire plein → `InventoryError::Full` ;
- équiper remplace l'ancien (l'ancien revient au sac) ; déséquiper plein → `Full` sans perte ;
- `total_bonus` = somme des slots (attaque, défense, vitesse, PV max effectifs) ;
- `Potion::consume` soigne et l'objet est consommé (`Player::use_item`) ;
- `Inventory::restore` accepte un inventaire cohérent et rejette capacité dépassée ou slot incohérent.

**Pièges fréquents** :

- **Stocker les stats effectives dans `Character`** : `Character` ne contient que les stats de base ; `Player::attack_power()`, `defense()`, `speed()` et `max_hp()` ajoutent `inventory.total_bonus()` à la volée. Sinon, équiper ou retirer une amulette laisserait des bonus fantômes (voir [§7.7](07-specifications/07.07-game-entity.md)).
- **Emprunter tout le joueur pour consommer un objet** : `Player::use_item` retire d'abord l'objet du sac, puis appelle `consume` sur l'objet possédé ; cela évite d'emprunter `player` et `player.inventory` en même temps (`Rc<RefCell>` inutile, voir [§7.7](07-specifications/07.07-game-entity.md)).
- **Perdre un objet en déséquipant** : vérifie la capacité du sac **avant** de retirer l'objet de l'emplacement ; sinon le joueur perd son équipement quand le sac est plein. À l'inverse, `equip` libère d'abord la place de l'objet choisi pour pouvoir accueillir l'ancien ([§7.8](07-specifications/07.08-game-inventory.md)).
- **Utiliser `HashMap` pour l'équipement** : l'ordre d'itération serait non déterministe ; le projet utilise `BTreeMap<EquipmentSlot, BoxedEquippable>` ([§7.8](07-specifications/07.08-game-inventory.md), [§9.6](09-strategie-de-tests.md#sec-9.6)).
- **Faire imprimer les hooks d'équipement** : `on_equip`/`on_unequip` retournent un `String` ; ils ne doivent jamais appeler `println!`, sinon l'I/O injectée de la Phase 4 est court-circuitée ([§7.4](07-specifications/07.04-traits-item.md)).
- **Oublier de reborner `hp`** : après avoir retiré une amulette qui donnait des PV max, `hp` doit être ramené à `max_hp()` effectif.

**Comment vérifier** :

```bash
cargo test items::
cargo test game::inventory
cargo test game::entity
cargo run --example 02_structs_enums
# puis le rituel complet : check, test, clippy, fmt --check
```

**Critère d'acceptation** : on peut créer un joueur, lui donner une arme, simuler un level-up et un soin.

**À toi de jouer** (facultatif) — chaque exercice est annoté `// EXERCICE:` dans le code, au fichier indiqué :

1. ⭐ Un casque (`Head`, +2 DEF) dans [`items/armor.rs`](../src/items/armor.rs) — copie le fichier : le slot existe déjà dans `EquipmentSlot`, seul l'objet est à créer.
2. ⭐ `Weapon::two_handed` dans [`items/weapon.rs`](../src/items/weapon.rs) — fixe le slot `OffHand` et vérifie qu'`Inventory::equip` remplace l'ancien objet.
3. ⭐ Une amulette maudite à bonus négatif dans [`items/amulet.rs`](../src/items/amulet.rs) — vérifie que les PV courants sont bornés après déséquipement.
4. ⭐ `Potion::new("Élixir", 60)` dans [`items/consumable.rs`](../src/items/consumable.rs) — le soin reste plafonné aux PV maximum effectifs.
5. ⭐ Un objet de quête « Lettre scellée » dans [`items/quest_item.rs`](../src/items/quest_item.rs) — vérifie qu'il occupe un emplacement de l'inventaire.
6. ⭐⭐ Un consommable « Antidote » dans [`items/mod.rs`](../src/items/mod.rs) — sans toucher à `Item` : un variant de `InventoryItem` et son blueprint suffisent.
7. ⭐ `Inventory::capacity()` dans [`game/inventory.rs`](../src/game/inventory.rs) — test de bord : `Inventory::new(0)` puis `add` → `InventoryError::Full`.
8. ⭐⭐⭐ Une classe `Paladin` dans [`game/entity.rs`](../src/game/entity.rs) — stats de base et gains par niveau, puis les tests de création et de level-up.
9. ⭐ Un variant `Armor { defense: u32 }` dans `ItemKind` de [`examples/02_structs_enums.rs`](../examples/02_structs_enums.rs) — complète `describe` : le `match` non exhaustif guide la modification.

## <a id="sec-8.3"></a>Phase 3 — Systèmes de jeu (4–6 h)

**Objectif** : combat, quêtes et monde.

**Fichiers** : [`game/combat.rs`](../src/game/combat.rs), [`game/quest.rs`](../src/game/quest.rs), [`game/world.rs`](../src/game/world.rs).

**Fiches §7** : [§7.9 `game/combat.rs`](07-specifications/07.09-game-combat.md), [§7.10 `game/quest.rs`](07-specifications/07.10-game-quest.md), [§7.11 `game/world.rs`](07-specifications/07.11-game-world.md).

**Concepts** : [§3.2](03-concepts-rust.md#sec-3.2) (borrowing), [§3.3](03-concepts-rust.md#sec-3.3) (lifetimes), [§3.6](03-concepts-rust.md#sec-3.6) (matching), [§3.9](03-concepts-rust.md#sec-3.9) (dyn), [§3.12](03-concepts-rust.md#sec-3.12) (`Add`).

- [ ] `Combat` : initiative, `play_round`, tours ennemis, spéciales, fuite, états.
- [ ] `Quest`, `QuestLog`, `Objective`, `GameEvent`, `notify`, `progress_ratio`.
- [ ] `World::starter()` : 6 zones, sorties cohérentes (aller-retour), PNJ (Ancien).
- [ ] Exemples `04_generics_vs_dyn.rs` et `05_lifetimes.rs`.

**Tests** :

- combat seedé : ordre déterministe, victoire/défaite/fuite correctes ;
- spéciale : cooldown, dégâts par classe, ciblage mort/hors bornes ;
- actions invalides rejetées avant toute mutation (aucun tour ni cooldown consommé) ;
- quête : 3 gobelins tués sur 5 → 60 % de progression ;
- monde : chaque sortie a un retour cohérent ; IDs/table [§5.6](05-conception-du-jeu.md#sec-5.6) respectés.

**Pièges fréquents** :

- **Valider trop tard** : dans `play_round`, contrôle l'action (index, cible morte, cooldown, état terminal) **avant** de modifier les PV, le cooldown ou l'inventaire ; un test vérifie qu'une action invalide ne consomme rien ([§7.9](07-specifications/07.09-game-combat.md)).
- **Tirer le hasard hors de `Dice`** : aucun appel à `rand::rng()` dans le cœur. `Combat::new`, `play_round` et `enemies_act` reçoivent `&mut Dice<R>` (`R: Rng`) ; les tests passent un `StdRng::seed_from_u64(42)` ([§7.13](07-specifications/07.13-systems-dice.md), [§9.3](09-strategie-de-tests.md#sec-9.3)).
- **Croire que le joueur agit toujours en premier au round 1** : l'initiative décide de l'ordre du premier round ; si les ennemis agissent avant lui, ils peuvent même obtenir deux salves dans ce round (avant et après l'action du joueur) ([§5.4](05-conception-du-jeu.md#sec-5.4)).
- **Mettre des références dans les quêtes** : les objectifs stockent `LocationId`, `NpcId` et `EnemyKind`, pas `&Location` ; la sauvegarde reste simple et sans lifetimes ([§7.10](07-specifications/07.10-game-quest.md), [§5.7](05-conception-du-jeu.md#sec-5.7)).
- **Mélanger quête et joueur** : `QuestLog::notify` retourne un `QuestUpdate` (messages + récompenses) ; c'est `Game` qui applique XP et objets, car `QuestLog` ne connaît pas `Player` ([§7.10](07-specifications/07.10-game-quest.md)).
- **Oublier la symétrie des sorties** : chaque arête du monde doit pouvoir être parcourue dans les deux sens, sauf le verrou Forêt → Ruines qui est vérifié dans `Game`, pas dans `World` ([§7.11](07-specifications/07.11-game-world.md), [§5.6](05-conception-du-jeu.md#sec-5.6)).

**Comment vérifier** :

```bash
cargo test game::combat
cargo test game::quest
cargo test game::world
cargo run --example 04_generics_vs_dyn
cargo run --example 05_lifetimes
# puis le rituel complet : check, test, clippy, fmt --check
```

**Critère d'acceptation** : un combat complet, une quête et un parcours du monde se déroulent en test, sans I/O.

**À toi de jouer** (facultatif) — chaque exercice est annoté `// EXERCICE:` dans le code, au fichier indiqué :

1. ⭐ `Combat::status_line()` dans [`game/combat.rs`](../src/game/combat.rs) — les PV de chaque ennemi, sans consommer de hasard.
2. ⭐⭐ Une action `Defend` dans [`game/combat.rs`](../src/game/combat.rs) — dégâts du round divisés par deux, cooldown de spéciale intact.
3. ⭐⭐ Un objectif `Visit { location: LocationId(6) }` dans [`game/quest.rs`](../src/game/quest.rs) — vérifie `progress_ratio` après chaque événement.
4. ⭐⭐⭐ Une quête « Explorateur » dans [`game/quest.rs`](../src/game/quest.rs) — trois objectifs `Visit` ; `progress_ratio` n'atteint 1.0 qu'à la fin.
5. ⭐⭐ Une zone « Marais » (id 7) dans [`game/world.rs`](../src/game/world.rs) — reliée aux Routes par l'ouest, symétrie aller-retour vérifiée en test.
6. ⭐⭐ `World::neighbors(&self, id)` dans [`game/world.rs`](../src/game/world.rs) — itérateur de `(Direction, &Location)` ; teste la symétrie sur ce résultat.
7. ⭐⭐ `fn compare<T: Fighter>` dans [`examples/04_generics_vs_dyn.rs`](../examples/04_generics_vs_dyn.rs) — constate l'erreur E0038, puis corrige avec `&dyn Fighter`.
8. ⭐⭐ Garder `quest` après `drop(world)` dans [`examples/05_lifetimes.rs`](../examples/05_lifetimes.rs) — le borrow checker refuse (E0505) : la référence ne survit pas aux données.

## <a id="sec-8.4"></a>Phase 4 — Boucle de jeu et I/O (2–3 h)

**Objectif** : le jeu est jouable au clavier.

**Fichiers** : [`systems/input.rs`](../src/systems/input.rs), [`game/mod.rs`](../src/game/mod.rs), [`prelude.rs`](../src/prelude.rs) (complété), [`main.rs`](../src/main.rs), [`tests/game_flow.rs`](../tests/game_flow.rs).

**Fiches §7** : [§7.12 `game/mod.rs` — `Game`](07-specifications/07.12-game-mod.md), [§7.14 `systems/input.rs`](07-specifications/07.14-systems-input.md), [§7.16 `lib.rs`, `main.rs`, `prelude.rs`](07-specifications/07.16-lib-main-prelude.md).

**Concepts** : [§3.6](03-concepts-rust.md#sec-3.6) (parsing), [§3.8](03-concepts-rust.md#sec-3.8) (`impl BufRead/Write`), [§3.10](03-concepts-rust.md#sec-3.10) (modules).

- [ ] `Command` + `parse()` + `FromStr` pour `Direction`/`EquipmentSlot`.
- [ ] `Game` : `new`, `new_seeded`, `run_with`, `handle`, `render`, `enter_location`, `maybe_start_combat`, `after_combat`, `notify_quests`.
- [ ] `prelude.rs` complété avec les types disponibles.
- [ ] `main.rs` mince branché sur stdin/stdout via `rust_tale::…`.
- [ ] Aide (`help`) listant les commandes.
- [ ] Test d'intégration `tests/game_flow.rs` (scénarios scriptés).
- [ ] Exemple `06_errors.rs`.

**Tests** :

- `parse("go nord")` → `Ok(Command::Go(Direction::North))` ;
- `parse("")` → `Err(ParseError::Empty)` ;
- scénario scripté `look` puis `inventory` puis `quit`, avec `Game::new_seeded(42)` : la sortie contient « Village », « Inventaire », « Épée rouillée » et « Potion de soin » (voir [§9.4](09-strategie-de-tests.md#sec-9.4)) ;
- dialogue avec l'Ancien : les deux quêtes s'ouvrent et « Parler à l'Ancien du village » est validé ;
- commande inconnue : message d'erreur, la boucle continue ;
- équipement puis `inventory`/`status` : arme équipée et statistiques mises à jour ;
- aller-retour `SaveData` et reprise de la boucle après chargement (le test d'intégration de sauvegarde peut être ajouté dès la Phase 4 ou complété en Phase 5).

**Pièges fréquents** :

- **Imprimer avec `println!` dans la bibliothèque** : toute sortie doit passer par le `impl Write` reçu en paramètre (`render`, `handle`, etc.) ; sinon `Game::run_with` avec un `Vec<u8>` ne capture plus rien et les tests deviennent fragiles ([§7.12](07-specifications/07.12-game-mod.md)).
- **Lire directement `stdin`** : `run_with` prend `impl BufRead` ; `main.rs` est le seul endroit qui branche `io::stdin().lock()` et `io::stdout().lock()`.
- **Écrire `Result<Command, ParseError>` avec l'alias du jeu** : `errors::Result<T>` est fixé sur `GameError` ; `parse` écrit explicitement `std::result::Result<Command, ParseError>` ([§7.14](07-specifications/07.14-systems-input.md), [§7.16](07-specifications/07.16-lib-main-prelude.md)).
- **Traiter une erreur de parsing comme fatale** : `run_with` affiche `⚠️ {erreur}` et continue la boucle ; seules les erreurs d'E/S ou de sauvegarde remontent en `GameError`.
- **Accepter toutes les commandes en combat** : `Game::handle` traite `Quit` en premier, puis n'autorise que `Attack`, `Special`, `Use` et `Flee` pendant un combat ; les autres affichent « Action indisponible en combat. » sans consommer de tour ([§7.12](07-specifications/07.12-game-mod.md)).
- **Redéclarer les modules dans `main.rs`** : `main.rs` importe `rust_tale::…` et reste mince ([§7.16](07-specifications/07.16-lib-main-prelude.md)).
- **Croire que `tests/guide_links.rs` teste le jeu** : ce test vérifie seulement la cohérence du guide de ce dépôt ; ton projet de jeu n'a besoin que de `tests/game_flow.rs` ([§9.4](09-strategie-de-tests.md#sec-9.4)).

**Comment vérifier** :

```bash
cargo test systems::input
cargo test game::tests
cargo test --test game_flow
cargo run --example 06_errors
cargo run   # partie manuelle : aide, déplacement, combat, quit
# puis le rituel complet : check, test, clippy, fmt --check
```

**Critère d'acceptation** : partie jouable de bout en bout, gagnable.

**À toi de jouer** (facultatif) — chaque exercice est annoté `// EXERCICE:` dans le code, au fichier indiqué :

1. ⭐ L'alias « examiner » pour `Look` dans [`systems/input.rs`](../src/systems/input.rs) — plus un test de casse ; la normalisation gère déjà accents et majuscules.
2. ⭐⭐⭐ « nord-est » dans [`systems/input.rs`](../src/systems/input.rs) — combiner deux déplacements et réfléchir à l'évolution de `Direction`.
3. ⭐⭐ Une commande `rest` au Village dans [`game/mod.rs`](../src/game/mod.rs) — +20 PV une seule fois par visite, indisponible en combat.
4. ⭐⭐ Un compteur de tours de jeu dans [`game/mod.rs`](../src/game/mod.rs) — affiché dans `render`, il augmente aussi pendant les rounds de combat.
5. ⭐ Ajouter `Inventory` au prelude dans [`prelude.rs`](../src/prelude.rs) — vérifie qu'aucun nom n'entre en conflit avec les imports explicites des exemples.
6. ⭐⭐ Un variant `SaveError::Corrupt(String)` dans [`examples/06_errors.rs`](../examples/06_errors.rs) — propage-le depuis une validation, puis affiche-le en français.

## <a id="sec-8.5"></a>Phase 5 — Sauvegarde et finitions (2–3 h)

**Objectif** : persistance et qualité.

**Fichiers** : [`systems/save.rs`](../src/systems/save.rs), [`game/mod.rs`](../src/game/mod.rs) (`to_save`/`from_save`), [`main.rs`](../src/main.rs) (chargement), [`README.md`](../README.md).

**Fiches §7** : [§7.15 `systems/save.rs`](07-specifications/07.15-systems-save.md), [§7.12 `game/mod.rs`](07-specifications/07.12-game-mod.md), [§7.16 `main.rs`](07-specifications/07.16-lib-main-prelude.md).

**Concepts** : sérialisation complète et DTO de sauvegarde, `From`/`Into`, doc tests. Les dérivations `serde` existent depuis la Phase 1 ; ici, on les assemble en un format de fichier versionné et validé.

- [ ] `SaveData`, `PlayerSave`, `QuestSave`, `ObjectiveSave` + `Game::to_save`/`from_save` (les blueprints existent déjà en Phase 1/2), incluant `boss_defeated` et la validation via `Inventory::restore`.
- [ ] `save`/`load` + commandes `save` ; chargement au démarrage si `save.json` existe (`save::SAVE_PATH`).
- [ ] Test aller-retour : sauvegarde → chargement → état identique (`SaveData: PartialEq`), y compris `boss_defeated` ; tests de rejet `SaveError::InvalidData` (lieu/quête inconnus, index hors bornes, slot incohérent, inventaire trop grand) et `SaveError::UnsupportedVersion` (version future).
- [ ] `README.md` : lancement, commandes, architecture.
- [ ] `cargo clippy --all-targets -- -D warnings` propre ; `cargo doc --no-deps` sans warning.

**Tests** :

- `validate_version` accepte la version courante et `0`, refuse `SAVE_VERSION + 1` ;
- `save` puis `load` sur un fichier temporaire restaure exactement les mêmes `SaveData` ;
- `Game::to_save` → `Game::from_save` conserve lieu, quêtes, inventaire, équipement et `boss_defeated` ;
- `hp` supérieur au maximum effectif est borné au chargement, bonus d'amulette compris ;
- chaque incohérence (lieu inconnu, quête inconnue, index d'objectif hors bornes, objet non équipable dans un slot, slot incohérent, sac trop grand, version future) retourne l'erreur documentée dans [§5.9](05-conception-du-jeu.md#sec-5.9) ;
- `cargo test --doc` vérifie les exemples de `Entity::heal` et `Dice`.

**Pièges fréquents** :

- **Sérialiser un trait object** : `Box<dyn Consumable>` et `Box<dyn Equippable>` ne sont pas sérialisables ; convertis toujours via `Item::blueprint()` en `ItemBlueprint`, puis reconstruis avec `ItemBlueprint::instantiate()` au chargement ([§5.9](05-conception-du-jeu.md#sec-5.9)).
- **Sauvegarder les stats effectives** : `PlayerSave` ne stocke que les stats de base ; les bonus sont recalculés depuis les objets équipés, sinon un changement d'équipement ou un chargement les compterait deux fois ([§7.15](07-specifications/07.15-systems-save.md)).
- **Faire confiance au JSON** : `save::load` vérifie le JSON et la version, mais c'est `Game::from_save` qui valide lieu, quêtes, objectifs, équipement et capacité du sac. Chaque erreur de validation doit devenir `SaveError::InvalidData` (ou `UnsupportedVersion`) et remonter en `GameError::Save`.
- **Borner `hp` trop tôt** : reconstruis d'abord l'équipement, puis borne `hp` à `Player::max_hp()` effectif pour tenir compte de l'amulette ([§7.15](07-specifications/07.15-systems-save.md)).
- **Sauvegarder en combat** : la commande `save` n'est disponible qu'en exploration ; `combat` vaut `None` au chargement et le RNG n'est pas sauvegardé ([§5.9](05-conception-du-jeu.md#sec-5.9)).
- **Laisser un avertissement de documentation** : `cargo doc --no-deps` doit rester propre ; vérifie aussi que les doctests passent avec `cargo test --doc`.

**Comment vérifier** :

```bash
cargo test systems::save
cargo test game::tests::save_round_trip
cargo test --test game_flow
cargo test --doc
# puis le rituel complet : check, test, clippy, fmt --check
# essai manuel : cargo run, sauvegarder, quitter, relancer et vérifier la reprise
```

**Critère d'acceptation** : quitter puis relancer restaure la partie.

**À toi de jouer** (facultatif) — chaque exercice est annoté `// EXERCICE:` dans le code, au fichier indiqué :

1. ⭐⭐ Un champ `saved_at` dans [`systems/save.rs`](../src/systems/save.rs) — un ancien fichier sans ce champ doit rester refusé proprement.
2. ⭐⭐ L'option `--nouvelle-partie` dans [`main.rs`](../src/main.rs) — ignorer `save.json` et comparer le démarrage avec et sans fichier.

## Estimation globale

| Phase | Durée | Livrable |
|-------|-------|----------|
| 0 | 15 min | squelette compilable |
| 1 | 2–3 h | traits + erreurs + dés |
| 2 | 3–4 h | personnages + items + inventaire |
| 3 | 4–6 h | combat + quêtes + monde |
| 4 | 2–3 h | jeu jouable |
| 5 | 2–3 h | sauvegarde + polish |
| **Total** | **~14–20 h** | jeu complet + tests + doc |

---

[← §7. Spécifications des modules](07-specifications/README.md) · [§9. Stratégie de tests →](09-strategie-de-tests.md)
