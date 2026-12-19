//! Potions et consommables.
//!
//! // CONCEPT: `Consumable::consume(self: Box<Self>, ...)` prend possession
//! de l'objet : après l'appel, le consommable n'existe plus.
//! // WHY: le soin passe par `&mut dyn Entity`, ce qui accepte n'importe
//! quelle entité sans connaître son type concret.
//! // ALTERNATIVE: retirer l'objet dans `Inventory` puis appeler une méthode
//! `heal` sur `Player` ; cela crée un double emprunt de `Player` (inventaire
//! et cible), résolu ici en retirant l'objet avant de passer `&mut self`.
//! // WARNING: ne pas oublier de borner le soin via `Entity::heal` ; un ajout
//! direct à `hp` dépasserait `max_hp`.
//! // EXERCICE: créer `Potion::new("Élixir", 60)` et vérifier que le soin est
//! plafonné aux PV maximum effectifs.
//! // RUST BOOK: ch. 4.1 (Ownership) et ch. 18.2 (Trait Objects).

use crate::errors::UseError;
use crate::traits::{Consumable, ConsumeReport, Entity, Item, ItemBlueprint};

/// Potion consommable rendant des PV à une entité.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Potion {
    name: String,
    heal: u32,
    description: String,
}

impl Potion {
    /// Crée une potion qui rend `heal` PV (plafonné par `Entity::heal`).
    pub fn new(name: impl Into<String>, heal: u32) -> Self {
        let name = name.into();
        let description = format!("{name} (rend {heal} PV)");
        Self {
            name,
            heal,
            description,
        }
    }
}

impl Item for Potion {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> String {
        self.description.clone()
    }

    fn blueprint(&self) -> ItemBlueprint {
        ItemBlueprint::Consumable {
            name: self.name.clone(),
            heal: self.heal,
        }
    }
}

impl Consumable for Potion {
    fn consume(
        self: Box<Self>,
        target: &mut dyn Entity,
    ) -> std::result::Result<ConsumeReport, UseError> {
        let message = format!("{} rend {} PV.", self.name, self.heal);
        // `self` est encore accessible avant d'être libéré à la fin de l'appel.
        target.heal(self.heal);
        Ok(ConsumeReport { message })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dummy {
        hp: u32,
        max_hp: u32,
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

    #[test]
    fn potion_blueprint_and_description() {
        let potion = Potion::new("Potion de soin", 30);
        assert_eq!(potion.name(), "Potion de soin");
        assert_eq!(potion.description(), "Potion de soin (rend 30 PV)");
        assert_eq!(
            potion.blueprint(),
            ItemBlueprint::Consumable {
                name: "Potion de soin".into(),
                heal: 30,
            }
        );
    }

    #[test]
    fn consume_heals_without_exceeding_max_hp() {
        let mut target = Dummy { hp: 10, max_hp: 20 };
        let report = Box::new(Potion::new("Potion de soin", 30))
            .consume(&mut target)
            .expect("un consommable valide ne peut pas échouer");
        assert_eq!(report.message, "Potion de soin rend 30 PV.");
        assert_eq!(target.hp, 20);
    }

    #[test]
    fn consume_partial_heal() {
        let mut target = Dummy { hp: 10, max_hp: 50 };
        Box::new(Potion::new("Herbe de lune", 10))
            .consume(&mut target)
            .expect("un consommable valide ne peut pas échouer");
        assert_eq!(target.hp, 20);
    }
}
