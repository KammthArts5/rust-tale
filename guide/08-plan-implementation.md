[← Sommaire](../GUIDE.md)

# 8. Plan d'implémentation

Le projet se construit en six phases, chacune livrant quelque chose de compilable et de testable. Pour chaque phase, tu trouveras l'objectif, les fichiers à créer, les concepts mis en œuvre, les tests attendus et un critère d'acceptation.

**Tableau de bord par phase.** Pour ne pas naviguer à vue entre les chapitres, chaque phase est reliée ci-dessous à ses modules ([§7](07-specifications/README.md)), à ses fiches de concepts ([§3](03-concepts-rust.md)), à ses exemples exécutables ([§4](04-exemples-pedagogiques.md)) et aux thèmes d'auto-évaluation concernés ([§16](16-auto-evaluation.md)) :

| Phase | Modules §7 | Fiches §3 | Exemples §4 | Thèmes §16 |
|-------|------------|-----------|-------------|------------|
| **0** | [§7.16](07-specifications/07.16-lib-main-prelude.md) (arborescence, [§1.4](01-mise-en-place.md#sec-1.4)) | — | — | — |
| **1** | [§7.1](07-specifications/07.01-errors.md) à [§7.5](07-specifications/07.05-traits-dynamic.md), [§7.13](07-specifications/07.13-systems-dice.md), [§7.16](07-specifications/07.16-lib-main-prelude.md) | [§3.7](03-concepts-rust.md#sec-3.7), [§3.8](03-concepts-rust.md#sec-3.8), [§3.11](03-concepts-rust.md#sec-3.11), [§3.12](03-concepts-rust.md#sec-3.12) | `01_ownership`, `03_traits` | [Traits et génériques · Erreurs](16-auto-evaluation.md) |
| **2** | [§7.6](07-specifications/07.06-items.md), [§7.7](07-specifications/07.07-game-entity.md), [§7.8](07-specifications/07.08-game-inventory.md) | [§3.1](03-concepts-rust.md#sec-3.1), [§3.2](03-concepts-rust.md#sec-3.2), [§3.4](03-concepts-rust.md#sec-3.4), [§3.5](03-concepts-rust.md#sec-3.5), [§3.9](03-concepts-rust.md#sec-3.9) | `02_structs_enums` | [Ownership et borrowing · Enums et matching](16-auto-evaluation.md) |
| **3** | [§7.9](07-specifications/07.09-game-combat.md), [§7.10](07-specifications/07.10-game-quest.md), [§7.11](07-specifications/07.11-game-world.md) | [§3.2](03-concepts-rust.md#sec-3.2), [§3.3](03-concepts-rust.md#sec-3.3), [§3.6](03-concepts-rust.md#sec-3.6), [§3.9](03-concepts-rust.md#sec-3.9) | `04_generics_vs_dyn`, `05_lifetimes` | [Ownership et borrowing · Enums et matching](16-auto-evaluation.md) |
| **4** | [§7.12](07-specifications/07.12-game-mod.md), [§7.14](07-specifications/07.14-systems-input.md), [§7.16](07-specifications/07.16-lib-main-prelude.md) | [§3.6](03-concepts-rust.md#sec-3.6), [§3.8](03-concepts-rust.md#sec-3.8), [§3.10](03-concepts-rust.md#sec-3.10) | `06_errors` | [Tous les thèmes](16-auto-evaluation.md) |
| **5** | [§7.12](07-specifications/07.12-game-mod.md), [§7.15](07-specifications/07.15-systems-save.md) | [§3.12](03-concepts-rust.md#sec-3.12) (serde, DTO) | — | [Architecture](16-auto-evaluation.md) |

Le journal ([§17](17-journal-de-progression.md)) reprend les mêmes éléments, phase par phase, avec les critères d'acceptation à cocher.

Enfin, chaque phase se clôt par des **exercices facultatifs « À toi de jouer »** : chacun correspond à un `// EXERCICE:` déjà annoté dans le code, au fichier indiqué. Le récapitulatif complet, toutes phases confondues, est en [§4.4](04-exemples-pedagogiques.md#sec-4.4).

> **Rituel de fin de phase** : une phase n'est terminée que si ces quatre commandes passent sans erreur — `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`. Si une commande échoue, lis l'erreur avec la méthode du [§11](11-erreurs-compilateur.md) et vérifie la checklist du [§12.7](12-pieges-et-anti-patterns.md#sec-12.7) avant de committer ; coche ensuite le journal ([§17](17-journal-de-progression.md)) et passe l'auto-évaluation ([§16](16-auto-evaluation.md)) sur les thèmes de la phase.

## Phase 0 — Mise en place (15 min)

**Objectif** : squelette compilable.

- [ ] Mettre à jour `Cargo.toml` (dépendances [§1.3](01-mise-en-place.md#sec-1.3)).
- [ ] Créer l'arborescence `src/` ([§1.4](01-mise-en-place.md#sec-1.4)) avec des modules vides, dont `src/lib.rs` et `src/prelude.rs` (fichier vide pour l'instant).
- [ ] Déclarer les modules dans `src/lib.rs` (`pub mod …`), pas dans `main.rs`.
- [ ] Laisser `main.rs` minimal (stub) ; il sera branché sur la lib en Phase 4.
- [ ] Vérifier : `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`.

**Critère d'acceptation** : le projet compile avec tous les modules vides et les quatre commandes sont vertes.

## Phase 1 — Fondations (2–3 h)

**Objectif** : erreurs, traits, dés, prelude minimal.

**Fichiers** : `errors.rs`, `traits/{mod,entity,combatant,item,dynamic}.rs`, `systems/{mod,dice}.rs`, `prelude.rs` (squelette).

**Concepts** : [§3.7](03-concepts-rust.md#sec-3.7) (traits), [§3.8](03-concepts-rust.md#sec-3.8) (generics), [§3.11](03-concepts-rust.md#sec-3.11) (erreurs), [§3.12](03-concepts-rust.md#sec-3.12) (derive).

- [ ] `errors.rs` complet (enums + `Result`).
- [ ] `Entity` + `Combatant` + `Item`/`Consumable`/`Equippable` + `StatBonus`/`EquipmentSlot`/`ItemBlueprint`.
- [ ] `Dice<R: Rng>` avec RNG générique injecté et tests déterministes.
- [ ] `prelude.rs` minimal : ne ré-exporter que ce qui existe déjà (les types `game`/`items` seront ajoutés en Phase 2/4).
- [ ] Exemples `01_ownership.rs` et `03_traits.rs`.

**Tests** :
- `Dice::new(StdRng::seed_from_u64(42))` : `roll(20)` ∈ [1, 20] sur 1000 lancers et séquence identique pour deux dés de même seed ;
- `Entity::take_damage` borné par `saturating_sub` (structure de test dans `traits/entity.rs`) ;
- conversion `?` d'une erreur interne vers `GameError` (`InventoryError`, `SaveError`) et de `UseError` vers `InventoryError`.

**Critère d'acceptation** : `cargo test` vert ; les deux exemples s'exécutent ; les quatre commandes de fin de phase sont vertes.

**À toi de jouer** (facultatif) — chaque exercice est annoté `// EXERCICE:` dans le code, au fichier indiqué :

1. ⭐ `roll_advantage(sides)` dans [`systems/dice.rs`](../src/systems/dice.rs) — deux dés, on garde le maximum ; la borne supérieure se vérifie avec un test seedé ([§3.8](03-concepts-rust.md#sec-3.8)).
2. ⭐ `is_full_hp()` dans [`traits/entity.rs`](../src/traits/entity.rs) — une méthode par défaut de plus, bâtie sur les primitives du contrat ([§3.7](03-concepts-rust.md#sec-3.7)).
3. ⭐⭐ `ItemBlueprint::OffHand` dans [`traits/item.rs`](../src/traits/item.rs) — le `match` de `items/mod.rs` ne compile plus tant que le variant n'est pas géré : l'exhaustivité en action ([§3.6](03-concepts-rust.md#sec-3.6)).
4. ⭐⭐ `CombatError::Timeout` dans [`errors.rs`](../src/errors.rs) — observe quels `match` le compilateur t'oblige à compléter ([§3.11](03-concepts-rust.md#sec-3.11)).

## Phase 2 — Entités, objets et inventaire (3–4 h)

**Objectif** : personnages concrets, objets et inventaire.

**Fichiers** : `game/inventory.rs`, `game/entity.rs`, `items/*`.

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
- `Potion::consume` soigne et l'objet est consommé (`Player::use_item`).

**Critère d'acceptation** : on peut créer un joueur, lui donner une arme, simuler un level-up et un soin.

**À toi de jouer** (facultatif) — chaque exercice est annoté `// EXERCICE:` dans le code, au fichier indiqué :

1. ⭐ Un casque (`Head`, +2 DEF) dans [`items/armor.rs`](../src/items/armor.rs) — copie le fichier : le slot existe déjà dans `EquipmentSlot`, seul l'objet est à créer.
2. ⭐ `Weapon::two_handed` dans [`items/weapon.rs`](../src/items/weapon.rs) — fixe le slot `OffHand` et vérifie qu'`Inventory::equip` remplace l'ancien objet.
3. ⭐⭐ `Inventory::capacity()` dans [`game/inventory.rs`](../src/game/inventory.rs) — test de bord : `Inventory::new(0)` puis `add` → `InventoryError::Full`.
4. ⭐⭐⭐ Une classe `Paladin` dans [`game/entity.rs`](../src/game/entity.rs) — stats de base et gains par niveau, puis les tests de création et de level-up.

## Phase 3 — Systèmes de jeu (4–6 h)

**Objectif** : combat, quêtes et monde.

**Fichiers** : `game/combat.rs`, `game/quest.rs`, `game/world.rs`.

**Concepts** : [§3.2](03-concepts-rust.md#sec-3.2) (borrowing), [§3.3](03-concepts-rust.md#sec-3.3) (lifetimes), [§3.6](03-concepts-rust.md#sec-3.6) (matching), [§3.9](03-concepts-rust.md#sec-3.9) (dyn), [§3.12](03-concepts-rust.md#sec-3.12) (`Add`).

- [ ] `Combat` : initiative, `play_round`, tours ennemis, spéciales, fuite, états.
- [ ] `Quest`, `QuestLog`, `Objective`, `GameEvent`, `notify`, `progress_ratio`.
- [ ] `World::starter()` : 6 zones, sorties cohérentes (aller-retour), PNJ (Ancien).
- [ ] Exemples `04_generics_vs_dyn.rs` et `05_lifetimes.rs`.

**Tests** :
- combat seedé : ordre déterministe, victoire/défaite/fuite correctes ;
- spéciale : cooldown, dégâts par classe, ciblage mort/ hors bornes ;
- quête : 3 gobelins tués sur 5 → 60 % de progression ;
- monde : chaque sortie a un retour cohérent ; IDs/table [§5.6](05-conception-du-jeu.md#sec-5.6) respectés.

**Critère d'acceptation** : un combat complet, une quête et un parcours du monde se déroulent en test, sans I/O.

**À toi de jouer** (facultatif) — chaque exercice est annoté `// EXERCICE:` dans le code, au fichier indiqué :

1. ⭐ `Combat::status_line()` dans [`game/combat.rs`](../src/game/combat.rs) — les PV de chaque ennemi, sans consommer de hasard.
2. ⭐⭐ Une action `Defend` dans [`game/combat.rs`](../src/game/combat.rs) — dégâts du round divisés par deux, cooldown de spéciale intact.
3. ⭐⭐ Une quête « Explorateur » dans [`game/quest.rs`](../src/game/quest.rs) — trois objectifs `Visit` ; `progress_ratio` n'atteint 1.0 qu'à la fin.
4. ⭐⭐⭐ Une zone « Marais » (id 7) dans [`game/world.rs`](../src/game/world.rs) — reliée aux Routes par l'ouest, symétrie aller-retour vérifiée en test.

## Phase 4 — Boucle de jeu et I/O (2–3 h)

**Objectif** : le jeu est jouable au clavier.

**Fichiers** : `systems/input.rs`, `game/mod.rs`, `prelude.rs` (complété), `main.rs`, `tests/game_flow.rs`.

**Concepts** : [§3.6](03-concepts-rust.md#sec-3.6) (parsing), [§3.8](03-concepts-rust.md#sec-3.8) (`impl BufRead/Write`), [§3.10](03-concepts-rust.md#sec-3.10) (modules).

- [ ] `Command` + `parse()` + `FromStr` pour `Direction`/`EquipmentSlot`.
- [ ] `Game` : `new`, `new_seeded`, `run_with`, `handle`, `render`, `enter_location`, `maybe_start_combat`, `after_combat`, `notify_quests`.
- [ ] `prelude.rs` complété avec les types disponibles.
- [ ] `main.rs` mince branché sur stdin/stdout via `rust_tale::…`.
- [ ] Aide (`help`) listant les commandes.
- [ ] Test d'intégration `tests/game_flow.rs` (scénario complet scripté).
- [ ] Exemple `06_errors.rs`.

**Tests** :
- `parse("go nord")` → `Ok(Command::Go(Direction::North))` ;
- `parse("")` → `Err(ParseError::Empty)` ;
- scénario scripté `look` puis `inventory` puis `quit`, avec `Game::new_seeded(42)` : la sortie contient « Village », « Inventaire », « Épée rouillée » et « Potion de soin » (voir [§9.4](09-strategie-de-tests.md#sec-9.4)).

**Critère d'acceptation** : partie jouable de bout en bout, gagnable.

**À toi de jouer** (facultatif) — chaque exercice est annoté `// EXERCICE:` dans le code, au fichier indiqué :

1. ⭐ L'alias « examiner » pour `Look` dans [`systems/input.rs`](../src/systems/input.rs) — plus un test de casse.
2. ⭐⭐ Une commande `rest` au Village dans [`game/mod.rs`](../src/game/mod.rs) — +20 PV une seule fois par visite, indisponible en combat.
3. ⭐⭐⭐ « nord-est » dans [`systems/input.rs`](../src/systems/input.rs) — combiner deux déplacements et réfléchir à l'évolution de `Direction`.

## Phase 5 — Sauvegarde et finitions (2–3 h)

**Objectif** : persistance et qualité.

**Fichiers** : `systems/save.rs`, `game/mod.rs` (`to_save`/`from_save`), `main.rs` (chargement), `README.md`.

**Concepts** : sérialisation complète et DTO de sauvegarde, `From`/`Into`, doc tests. Les dérivations `serde` existent depuis la Phase 1 ; ici, on les assemble en un format de fichier versionné et validé.

- [ ] `SaveData`, `PlayerSave`, `QuestSave`, `ObjectiveSave` + `Game::to_save`/`from_save` (les blueprints existent déjà en Phase 1/2), incluant `boss_defeated` et la validation via `Inventory::restore`.
- [ ] `save`/`load` + commandes `save` ; chargement au démarrage si `save.json` existe (`save::SAVE_PATH`).
- [ ] Test aller-retour : sauvegarde → chargement → état identique (`SaveData: PartialEq`), y compris `boss_defeated` ; tests de rejet `SaveError::InvalidData` (lieu/quête inconnus, index hors bornes, slot incohérent, inventaire trop grand).
- [ ] `README.md` : lancement, commandes, architecture.
- [ ] `cargo clippy --all-targets -- -D warnings` propre ; `cargo doc` sans warning.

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
