[← Sommaire](../GUIDE.md)

# 9. Stratégie de tests

Cette section explique comment le projet est testé : où vivent les tests, comment le hasard reste maîtrisé, et quelles règles de discipline les gardent fiables sur la durée. Dans l'état actuel du dépôt, `cargo test` exécute 131 tests unitaires, 5 tests d'intégration du jeu, 1 test de cohérence du guide et 2 doctests.

## <a id="sec-9.1"></a>9.1 Pyramide

Les tests s'organisent en une pyramide à trois étages — peu de tests d'intégration, beaucoup de tests unitaires rapides, et des doc tests qui garantissent la documentation :

```text
             ┌──────────────────┐
             │  5 intégration   │  tests/game_flow.rs (scénarios scriptés)
           ┌─┴──────────────────┴─┐
           │  131 tests unitaires │  modules de src/ (#[cfg(test)] mod tests)
         ┌─┴──────────────────────┴─┐
         │  2 doc tests             │  Entity::heal et Dice
```

| Étage | Emplacement | Ce qu'il vérifie | Quantité |
|-------|-------------|------------------|----------|
| **Intégration** | [`tests/game_flow.rs`](../tests/game_flow.rs) | L'assemblage réel : parsing → `Game::handle` → sortie, avec `Cursor` et `Vec<u8>` | 5 scénarios |
| **Unitaires** | `#[cfg(test)] mod tests` dans chaque module de `src/` | Une règle isolée, souvent avec accès aux items privés et au RNG seedé | 131 tests |
| **Doc tests** | Blocs ` ``` ` des commentaires `///` | Les exemples publics de la documentation compilent et s'exécutent | 2 exemples |

> **Hors pyramide** : [`tests/guide_links.rs`](../tests/guide_links.rs) est un test d'intégration du **dépôt de guide**, pas du jeu. Il vérifie que les liens relatifs, les ancres `sec-x.y` et les renvois `§X.Y` des fichiers Markdown restent valides ([§9.4](#sec-9.4)). Il ne s'exécute pas comme une étape du projet lecteur et ne remplace pas une relecture du contenu.

**Pourquoi cette répartition ?** Un test unitaire localise immédiatement une règle cassée et s'exécute en quelques millisecondes ; un test d'intégration prouve que les modules se parlent correctement (I/O injectée, sauvegarde, quêtes) ; un doctest empêche un exemple de documentation de devenir faux. Les tests de bout en bout sont plus lents et plus fragiles, donc on en garde peu.

## <a id="sec-9.2"></a>9.2 Tests unitaires — emplacement

Les tests vivent dans le module testé, dans un sous-module `#[cfg(test)]` : il n'est compilé que par `cargo test`, jamais dans le binaire de jeu. Les imports explicites gardent chaque test lisible et compilable tel quel :

```rust
// dans game/entity.rs
#[cfg(test)]
mod tests {
    use super::*;
    use crate::traits::Entity;

    #[test]
    fn damage_is_saturating() {
        let mut player = Player::new("Test", CharacterClass::Warrior);
        player.take_damage(10_000);
        assert_eq!(player.current_hp(), 0);
        assert!(!player.is_alive());

        player.heal(1_000);
        assert_eq!(player.current_hp(), player.max_hp());
    }
}
```

```rust
// dans game/inventory.rs
#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::InventoryError;
    use crate::items::{InventoryItem, Potion};

    fn potion(name: &str) -> InventoryItem {
        InventoryItem::Consumable(Box::new(Potion::new(name, 10)))
    }

    #[test]
    fn inventory_rejects_when_full() {
        let mut inventory = Inventory::new(1);
        inventory.add(potion("Soin")).unwrap();
        let result = inventory.add(potion("Soin"));
        assert!(matches!(result, Err(InventoryError::Full)));
    }
}
```

> **Note** : `take_damage`, `heal`, `current_hp`, `is_alive` et `max_hp` viennent du trait `Entity` ; il faut donc l'importer (ou l'avoir via `use super::*` s'il est déjà importé dans le module parent). Les tests unitaires accèdent aux items privés du module (`use super::*`), ce qui permet de tester `Inventory::restore`, `Objective::apply` ou les helpers internes sans les rendre publics.

**Helpers de test.** Pour éviter la répétition, chaque module définit ses petites fabriques dans `mod tests` : `potion`, `weapon`, `armor` et `amulet` dans `game/inventory.rs`, `add_equippable` dans `game/entity.rs`, `seeded(seed)` et `play_seeded(seed)` dans `game/combat.rs`. Les tests peuvent utiliser `.unwrap()` et `.expect()` : c'est autorisé dans les tests, contrairement au code de jeu ([§12.5](12-pieges-et-anti-patterns.md#sec-12.5)).

**Que tester ?** Ce tableau récapitule ce que couvrent réellement les tests unitaires du dépôt et les cas limites à ne pas oublier :

| Module (fiche §7) | Tests | Familles couvertes |
|-------------------|-------|--------------------|
| [`errors.rs`](07-specifications/07.01-errors.md) | 8 | conversions `?` (`InventoryError`, `SaveError`, `UseError`), messages `Display` en français, `ParseError` hors de `GameError` |
| [`traits/entity.rs`](07-specifications/07.02-traits-entity.md) | 3 + 1 doctest | dégâts saturants, soin plafonné à `max_hp`, entité encore vivante après dégâts partiels |
| [`traits/combatant.rs`](07-specifications/07.03-traits-combatant.md) | 3 | dégâts de base avec minimum 1, critique par défaut à 5 %, usage en `&dyn Combatant` |
| [`traits/item.rs`](07-specifications/07.04-traits-item.md) | 6 | `EquipmentSlot` (affichage, tri, JSON), `Equippable` object-safe, hooks par défaut, `ItemBlueprint` en JSON, `StatBonus + StatBonus` |
| [`traits/dynamic.rs`](07-specifications/07.05-traits-dynamic.md) | 0 | alias de type vérifiés par compilation et par les tests de `items/` et `game/inventory.rs` |
| [`items/`](07-specifications/07.06-items.md) | 11 | constructeurs et traits des objets concrets, `Potion::consume`, blueprints, `InventoryItem` |
| [`game/entity.rs`](07-specifications/07.07-game-entity.md) | 13 | stats et équipement de départ par classe, level-up et reste d'XP, équiper/déséquiper, amulette qui borne les PV, `use_item`, table des ennemis, PNJ |
| [`game/inventory.rs`](07-specifications/07.08-game-inventory.md) | 13 | sac plein, ajout/retrait, équipement et remplacement, hooks, déséquipement avec sac plein, bonus totaux, `count_named`, `restore` |
| [`game/combat.rs`](07-specifications/07.09-game-combat.md) | 15 | reproductibilité seedée, initiative et égalités, mort avant d'agir, spéciales par classe et cooldown, actions invalides sans mutation, objets, fuite, journal |
| [`game/quest.rs`](07-specifications/07.10-game-quest.md) | 12 | progression (`3/5` → 60 %), événements, récompense unique, `from_id`/`from_quests`, quêtes vides ou `required = 0` |
| [`game/world.rs`](07-specifications/07.11-game-world.md) | 8 | table de référence, sorties symétriques, cycle des six zones, descriptions, recherche de PNJ, direction en français, `LocationId` en JSON |
| [`game/mod.rs`](07-specifications/07.12-game-mod.md) | 19 (+ 5 intégration) | partie neuve, verrou des Ruines, soin au Village, premier dialogue avec l'Ancien, boss et butin, défaite, sac plein, quêtes, victoire, sauvegarde et validations |
| [`systems/dice.rs`](07-specifications/07.13-systems-dice.md) | 6 + 1 doctest | séquence identique pour un même seed, bornes `d20`/`d100`, `roll_n`, extrêmes de `percent`, dé à 0 face |
| [`systems/input.rs`](07-specifications/07.14-systems-input.md) | 10 | alias localisés, casse et espaces, accents, directions et raccourcis, index 0-based, erreurs d'argument, `FromStr` |
| [`systems/save.rs`](07-specifications/07.15-systems-save.md) | 4 | validation de version, aller-retour `save`/`load` sur fichier temporaire, version future, JSON mal formé |
| [`lib.rs`](07-specifications/07.16-lib-main-prelude.md), `main.rs`, `prelude.rs` | 0 | couverts par les 5 tests d'intégration, les 2 doctests et un lancement manuel `cargo run` |

**Commandes ciblées.** `cargo test` exécute tout ; pour itérer sur un seul étage ou un seul module, filtre par sous-chaîne du nom complet du test (module + fonction) :

| But | Commande | Ce qui s'exécute |
|-----|----------|------------------|
| Tout vérifier | `cargo test` | unitaires, `game_flow`, `guide_links` et doctests |
| Un module | `cargo test game::combat` | tests dont le nom contient `game::combat` |
| Une fonction | `cargo test unequip_when_bag_full_preserves_item` | un seul test |
| Les scénarios de jeu | `cargo test --test game_flow` | les 5 tests d'intégration du jeu |
| La cohérence du guide | `cargo test --test guide_links` | le test documentaire du dépôt |
| Les doctests seulement | `cargo test --doc` | les 2 exemples rustdoc |
| Afficher les `println!` | `cargo test -- --nocapture` | le détail des sorties (rarement utile ici) |
| Lister les tests | `cargo test -- --list` | les noms de tous les tests compilés |

## <a id="sec-9.3"></a>9.3 RNG déterministe

Le hasard est injecté : deux `Dice::new(StdRng::seed_from_u64(42))` produisent la même séquence. On teste donc un combat entier de façon reproductible :

```rust
// dans game/combat.rs (module tests)
use rand::{rngs::StdRng, SeedableRng};

use crate::game::combat::{Combat, CombatAction, CombatState};
use crate::game::entity::{CharacterClass, Enemy, EnemyKind, Player};
use crate::systems::dice::Dice;

fn play_seeded(seed: u64) -> (CombatState, Vec<String>) {
    let mut dice = Dice::new(StdRng::seed_from_u64(seed));
    let mut player = Player::new("Aria", CharacterClass::Warrior);
    let mut combat = Combat::new(vec![Enemy::new(EnemyKind::Goblin)], &player, &mut dice);
    let mut log = Vec::new();
    while combat.state() == CombatState::Ongoing {
        let messages = combat
            .play_round(&mut player, CombatAction::Attack(0), &mut dice)
            .expect("Attack(0) valide tant que le combat continue");
        log.extend(messages);
    }
    (combat.state(), log)
}

#[test]
fn seeded_dice_sequence_is_reproducible() {
    let mut a = Dice::new(StdRng::seed_from_u64(42));
    let mut b = Dice::new(StdRng::seed_from_u64(42));
    for _ in 0..100 {
        assert_eq!(a.d20(), b.d20());
    }
}

#[test]
fn seeded_combat_is_reproducible() {
    assert_eq!(play_seeded(42), play_seeded(42));
    // Un autre seed peut changer le déroulé, mais pas les règles.
    let (state, _) = play_seeded(7);
    assert!(matches!(state, CombatState::Victory | CombatState::Defeat));
}
```

**Ce que garantit ce dispositif.** Le même seed rejoue exactement les mêmes jets, donc les mêmes décisions, les mêmes dégâts et le même journal : un échec est reproductible à volonté. Les tests de `systems/dice.rs` vérifient en plus les bornes (`1..=20`, `1..=100`), les cas extrêmes (`roll(0) == 1`, `percent(0)` faux, `percent(100)` vrai) et `roll_n` avec `n = 0`. En revanche, ils ne vérifient pas la **distribution statistique** du générateur (voir [§9.6](#sec-9.6)).

> **À consulter** : la FAQ ([§15](15-faq.md)) résume ce choix (« Comment rendre les combats reproductibles ? »), et [§7.13](07-specifications/07.13-systems-dice.md) détaille `Dice<R: Rng>`.

## <a id="sec-9.4"></a>9.4 Test d'intégration — `tests/game_flow.rs`

Le fichier contient cinq scénarios qui exercent la bibliothèque publique avec une entrée simulée par `Cursor` et une sortie capturée dans un `Vec<u8>` :

1. `full_scenario_look_inventory_quit` — rendu du Village, liste de l'inventaire, sortie propre ;
2. `talking_to_ancient_opens_both_quests` — premier dialogue avec l'Ancien et ouverture des deux quêtes ;
3. `help_and_unknown_command_do_not_stop_the_game` — aide, commande inconnue non fatale, commande suivante exécutée ;
4. `equip_then_inventory_shows_equipped_weapon_and_updated_stats` — équipement de l'Épée rouillée, ATQ mis à jour, slot affiché ;
5. `save_data_round_trip_restores_location_and_resumes_game` — `to_save`/`from_save`, conservation du lieu et de `boss_defeated`, reprise de la boucle.

Voici le premier, puis un extrait du deuxième :

```rust
// tests/game_flow.rs — utilise la bibliothèque `rust_tale` (src/lib.rs)
use std::io::Cursor;

use rust_tale::game::Game;

#[test]
fn full_scenario_look_inventory_quit() {
    let input = Cursor::new("look\ninventory\nquit\n");
    let mut output = Vec::new();

    let mut game = Game::new_seeded(42); // pas de combat dans ce scénario
    game.run_with(input, &mut output).unwrap();

    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("Village"));       // rendu du lieu de départ
    assert!(text.contains("Inventaire"));    // en-tête de la liste du sac
    assert!(text.contains("Épée rouillée")); // objet de départ
    assert!(text.contains("Potion de soin"));
}
```

```rust
#[test]
fn talking_to_ancient_opens_both_quests() {
    let input = Cursor::new("talk ancien\nquest\nquit\n");
    let mut output = Vec::new();

    let mut game = Game::new_seeded(42);
    game.run_with(input, &mut output).unwrap();

    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("Les ténèbres montent du Donjon…"));
    assert!(text.contains("La Lame de l'Aube"));
    assert!(text.contains("Nuisance gobeline"));
    assert!(text.contains("Parler à l'Ancien du village"));
}
```

**Assertions par sous-chaînes.** Les scénarios ne comparent jamais la sortie complète ligne à ligne : ils vérifient des marqueurs stables (`text.contains(...)`). C'est volontaire : la sortie contient des emojis, des retours à la ligne et un rendu susceptible d'évoluer ; une égalité stricte rendrait chaque test cassant au moindre changement de mise en forme, sans pour autant mieux prouver le comportement. Le test `save_data_round_trip...` compare en revanche les DTO avec `assert_eq!`, car `SaveData` dérive `PartialEq` et l'égalité y est la propriété testée.

**Sortie attendue (extraits)** : le rendu initial affiche le nom du lieu (« Village »), ses sorties (`est`, `sud`) et les PV/niveau ; la commande `inventory` affiche le titre « Inventaire », la liste numérotée 0-based du sac et l'équipement (« Épée rouillée » et les deux « Potion de soin »). `quit` termine la boucle sans erreur.

> **Prérequis d'architecture** : ce test importe `rust_tale::…`, donc il dépend de `src/lib.rs` créé en Phase 0 (AD-10). `tests/game_flow.rs` est livré en Phase 4 ([§8](08-plan-implementation.md)). Aucun accès OS n'est nécessaire : l'I/O est injectée via `Cursor` et le RNG est seedé. Le scénario de sauvegarde travaille sur un `SaveData` en mémoire ; ce sont les tests de `systems/save.rs` qui écrivent réellement un fichier temporaire.

Le dépôt contient un second fichier de test, [`tests/guide_links.rs`](../tests/guide_links.rs) : il ne teste pas le jeu, mais vérifie que les liens relatifs (y compris les dossiers), les ancres `sec-x.y` et les renvois `§X.Y` en prose du guide restent valides à chaque `cargo test`. Il vérifie le **socle mécanique** de la documentation, pas la justesse de son contenu ; il n'est pas nécessaire de le recréer dans ton projet de jeu.

## <a id="sec-9.5"></a>9.5 Doc tests

Tout exemple placé dans une doc comment `///` d'un item public est compilé et exécuté par `cargo test` (et par `cargo test --doc` seul) :

```rust
/// Soigne sans dépasser le maximum.
///
/// ```
/// # use rust_tale::traits::Entity;
/// # struct Dummy { hp: u32, max_hp: u32 }
/// # impl Entity for Dummy {
/// #     fn name(&self) -> &str { "Dummy" }
/// #     fn max_hp(&self) -> u32 { self.max_hp }
/// #     fn current_hp(&self) -> u32 { self.hp }
/// #     fn current_hp_mut(&mut self) -> &mut u32 { &mut self.hp }
/// # }
/// let mut d = Dummy { hp: 10, max_hp: 20 };
/// d.take_damage(5);       // méthode par défaut du trait Entity
/// assert_eq!(d.current_hp(), 5);
/// d.heal(1_000);
/// assert_eq!(d.current_hp(), 20);
/// ```
pub fn heal(&mut self, amount: u32) { /* ... */ }
```

**Les lignes qui commencent par `#`** sont compilées mais masquées dans la documentation HTML : c'est la convention rustdoc pour cacher le code de décor (`use`, structure `Dummy`, implémentation minimale du trait) et ne montrer que l'usage utile au lecteur. Le bloc n'est pas exécuté dans le contexte interne du module : rustdoc compile un petit binaire externe qui importe `rust_tale::…`, exactement comme un utilisateur de la crate.

Le dépôt compte deux doctests : celui de `Entity::heal` ci-dessus et celui du type `Dice` dans `src/systems/dice.rs`. L'intérêt est double : le lecteur de la documentation voit un exemple garanti juste, et un exemple devenu faux fait échouer `cargo test` — la documentation ne peut pas mentir.

## <a id="sec-9.6"></a>9.6 Discipline

Cinq règles gardent la suite de tests utile dans le temps :

1. **Écris le test avant ou en même temps que la fonction** — un TDD léger, sans formalisme.
2. **Un test ne vérifie qu'une seule chose** : une assertion principale, quitte à la décomposer en plusieurs tests.
3. **Teste systématiquement les cas limites** : zéro, maximum, débordement, collection vide, index invalide.
4. **N'écris jamais un test dont le résultat dépend de l'ordre d'itération d'une `HashMap`** — utilise un `BTreeMap` ou trie explicitement.
5. **Réserve `#[should_panic]` aux invariants documentés** ; partout ailleurs, préfère une valeur de retour vérifiée.

**Ce qui n'est pas testé — et pourquoi.** Un bon test a un périmètre clair ; voici les zones volontairement laissées hors de la suite :

| Sujet non testé | Raison | Ce qui couvre le besoin à la place |
|-----------------|--------|------------------------------------|
| Distribution statistique de `Dice` (uniformité des dés, taux réels des butins à 10 % ou 25 %) | Un test probabiliste est instable et lent ; il ne prouve jamais parfaitement l'absence de biais | Tests de bornes, des extrêmes, du déterminisme par seed et des chemins garantis ([§7.13](07-specifications/07.13-systems-dice.md)) |
| Terminal réel (`stdin`/`stdout`) et `main.rs` | Impossible à exécuter de façon portable et déterministe en test unitaire ; dépend de `save.json` et du système | I/O injectée (`Cursor`, `Vec<u8>`) pour toute la logique ; `main.rs` reste mince ; essai manuel `cargo run` ([§7.16](07-specifications/07.16-lib-main-prelude.md)) |
| Contenu rédactionnel du guide | La justesse didactique demande une relecture humaine | [`tests/guide_links.rs`](../tests/guide_links.rs) vérifie les liens, ancres et renvois ; la relecture reste manuelle |
| Erreurs d'E/S exotiques (disque plein, permissions) | Difficile à provoquer sans mock OS ou privilèges | La propagation `?` vers `GameError::Io` est simple et relue ; `save`/`load` testent le cas nominal et le JSON mal formé ([§7.15](07-specifications/07.15-systems-save.md)) |

> **À consulter** : la checklist anti-piège avant commit ([§12.7](12-pieges-et-anti-patterns.md#sec-12.7)) reprend cette discipline, et le journal ([§17](17-journal-de-progression.md)) te permet de cocher chaque phase dont les tests passent.

---

[← §8. Plan d'implémentation](08-plan-implementation.md) · [§10. Conventions de code →](10-conventions-de-code.md)
