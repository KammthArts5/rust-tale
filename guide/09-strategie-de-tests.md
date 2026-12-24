[← Sommaire](../GUIDE.md)

# 9. Stratégie de tests

Cette section explique comment le projet est testé : où vivent les tests, comment le hasard reste maîtrisé, et quelles règles de discipline les gardent fiables sur la durée.

## 9.1 Pyramide

Les tests s'organisent en une pyramide à trois étages — peu de tests d'intégration, beaucoup de tests unitaires rapides, et des doc tests qui garantissent la documentation :

```text
        ┌──────────────┐
        │ Intégration  │  1 fichier : scénario complet scripté
        ├──────────────┤
        │   Unitaires  │  ~130 tests dans les modules
        ├──────────────┤
        │  Doc tests   │  exemples rustdoc (cargo test les exécute)
        └──────────────┘
```

## 9.2 Tests unitaires — emplacement

Les tests vivent dans le module testé, avec des imports explicites pour rester compilables tels quels :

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

> **Note** : `take_damage`, `heal`, `current_hp`, `is_alive` et `max_hp` viennent du trait `Entity` ; il faut donc l'importer (ou l'avoir via `use super::*` s'il est déjà importé dans le module parent). Les tests unitaires accèdent aux items privés du module (`use super::*`).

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

> **À consulter** : la FAQ ([§15](15-faq.md)) résume ce choix (« Comment rendre les combats reproductibles ? »).

## <a id="sec-9.4"></a>9.4 Test d'intégration — `tests/game_flow.rs`

Le fichier contient cinq scénarios. Voici le premier, en extrait :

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

**Sortie attendue (extraits)** : le rendu initial affiche le nom du lieu (« Village »), ses sorties (`est`, `sud`) et les PV/niveau ; la commande `inventory` affiche le titre « Inventaire », la liste numérotée 0-based du sac et l'équipement (« Épée rouillée » et les deux « Potion de soin »). `quit` termine la boucle sans erreur.

> **Prérequis d'architecture** : ce test importe `rust_tale::…`, donc il dépend de `src/lib.rs` créé en Phase 0 (AD-10). `tests/game_flow.rs` est livré en Phase 4 ([§8](08-plan-implementation.md)). Aucun accès OS n'est nécessaire : l'I/O est injectée via `Cursor` et le RNG est seedé.

Le dépôt contient un second test d'intégration, [`tests/guide_links.rs`](../tests/guide_links.rs) : il ne teste pas le jeu, mais vérifie que les liens relatifs, les ancres `sec-x.y` et les renvois `§X.Y` du guide restent valides à chaque `cargo test`.

## 9.5 Doc tests

Tout exemple dans une doc comment `///` est compilé et exécuté par `cargo test` :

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

L'intérêt est double : le lecteur de la documentation voit un exemple garanti juste, et un exemple devenu faux fait échouer `cargo test` — la documentation ne peut pas mentir.

## <a id="sec-9.6"></a>9.6 Discipline

Cinq règles gardent la suite de tests utile dans le temps :

1. **Écris le test avant ou en même temps que la fonction** — un TDD léger, sans formalisme.
2. **Un test ne vérifie qu'une seule chose** : une assertion principale, quitte à la décomposer en plusieurs tests.
3. **Teste systématiquement les cas limites** : zéro, maximum, débordement, collection vide, index invalide.
4. **N'écris jamais un test dont le résultat dépend de l'ordre d'itération d'une `HashMap`** — utilise un `BTreeMap` ou trie explicitement.
5. **Réserve `#[should_panic]` aux invariants documentés** ; partout ailleurs, préfère une valeur de retour vérifiée.

> **À consulter** : la checklist anti-piège avant commit ([§12.7](12-pieges-et-anti-patterns.md#sec-12.7)) reprend cette discipline, et le journal ([§17](17-journal-de-progression.md)) te permet de cocher chaque phase dont les tests passent.

---

[← §8. Plan d'implémentation](08-plan-implementation.md) · [§10. Conventions de code →](10-conventions-de-code.md)
