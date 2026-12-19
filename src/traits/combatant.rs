//! Contrat des entités qui combattent.
//!
//! // CONCEPT: un supertrait (`Combatant: Entity`) impose qu'un combattant
//! possède aussi les méthodes d'`Entity`.
//! // WHY: les méthodes de combat ont besoin des PV et du nom, et les tests
//! peuvent vérifier les dégâts sans aucun aléa.
//! // WARNING: `&dyn Combatant` garde le trait object-safe ; une méthode
//! générique `<T: Combatant>` rendrait `dyn Combatant` impossible.
//! // RUST BOOK: ch. 10.2 (Traits) et ch. 18.2 (Using Trait Objects That
//! Allow for Values of Different Types).

use super::Entity;

/// Entité capable d'attaquer et de se défendre.
pub trait Combatant: Entity {
    /// Puissance d'attaque effective (bonus d'équipement inclus).
    fn attack_power(&self) -> u32;

    /// Défense effective (bonus d'équipement inclus).
    fn defense(&self) -> u32;

    /// Vitesse effective (initiative, ordre des tours, fuite).
    fn speed(&self) -> u32;

    /// Chance de coup critique en pourcentage (5 % par défaut).
    fn crit_chance(&self) -> u32 {
        5
    }

    /// Dégâts déterministes (sans aléa) — testable unitairement.
    ///
    /// CONCEPT: `&dyn Combatant` dans un paramètre préserve l'object safety :
    /// n'importe quel combattant peut être passé sans monomorphisation.
    fn base_damage_against(&self, target: &dyn Combatant) -> u32 {
        self.attack_power().saturating_sub(target.defense()).max(1)
    }
}

/// Résultat d'une attaque résolue (pour les logs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttackOutcome {
    /// Dégâts effectivement appliqués (après défense et critique).
    pub damage: u32,
    /// Vrai si le coup était un critique.
    pub crit: bool,
}

// ALTERNATIVE: un trait `Fighter`+`Killable` séparés ; ici `Entity` fournit
// déjà les PV et `Combatant` ajoute uniquement les règles offensives.
// EXERCICE: redéfinir `crit_chance` pour un type `Boss` et vérifier que la
// méthode par défaut n'est pas appelée pour ce type.

#[cfg(test)]
mod tests {
    use super::*;

    struct Dummy {
        hp: u32,
        max_hp: u32,
        attack: u32,
        defense: u32,
        speed: u32,
    }

    impl Entity for Dummy {
        fn name(&self) -> &str {
            "Dummy"
        }

        fn max_hp(&self) -> u32 {
            self.max_hp
        }

        fn current_hp(&self) -> u32 {
            self.hp
        }

        fn current_hp_mut(&mut self) -> &mut u32 {
            &mut self.hp
        }
    }

    impl Combatant for Dummy {
        fn attack_power(&self) -> u32 {
            self.attack
        }

        fn defense(&self) -> u32 {
            self.defense
        }

        fn speed(&self) -> u32 {
            self.speed
        }
    }

    fn dummy(attack: u32, defense: u32) -> Dummy {
        Dummy {
            hp: 20,
            max_hp: 20,
            attack,
            defense,
            speed: 10,
        }
    }

    #[test]
    fn base_damage_subtracts_defense_with_minimum_one() {
        let attacker = dummy(14, 8);
        let target = dummy(6, 8);
        assert_eq!(attacker.base_damage_against(&target), 6);
        assert_eq!(target.base_damage_against(&attacker), 1);
    }

    #[test]
    fn default_crit_chance_is_five_percent() {
        let combatant = dummy(10, 5);
        assert_eq!(combatant.crit_chance(), 5);
        assert_eq!(combatant.speed(), 10);
    }

    #[test]
    fn trait_is_usable_as_trait_object() {
        let target = dummy(6, 8);
        let as_dyn: &dyn Combatant = &target;
        let attacker = dummy(14, 8);
        assert_eq!(attacker.base_damage_against(as_dyn), 6);
        assert_eq!(as_dyn.attack_power(), 6);
        assert_eq!(as_dyn.defense(), 8);
    }
}
