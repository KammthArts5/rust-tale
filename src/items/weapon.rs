//! Arme équipable (slot MainHand).
//!
//! // CONCEPT: un type concret (`Weapon`) implémente les traits `Item` et
//! `Equippable` ; ses données restent privées, l'API passe par des méthodes.
//! // WHY: les armes partagent le même comportement d'équipement que les
//! armures ou amulettes sans héritage : chacune implémente les mêmes traits.
//! // ALTERNATIVE: un champ `kind: ItemKind` dans une structure unique ; plus
//! compact, mais mélange données et comportements de tous les objets.
//! // WARNING: le nom est cloné dans le blueprint : ne pas exposer de `&str`
//! vers l'intérieur d'un objet déplacé dans un trait object.
//! // EXERCICE: ajouter `Weapon::two_handed` qui fixe le slot `OffHand` et
//! vérifier qu'`Inventory::equip` remplace bien l'ancien objet du slot.
//! // RUST BOOK: ch. 5.1 (Defining and Instantiating Structs) et ch. 10.2
//! (Traits: Defining Shared Behavior).

use crate::traits::{EquipmentSlot, Equippable, Item, ItemBlueprint, StatBonus};

/// Arme équipable dans l'emplacement `MainHand`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Weapon {
    name: String,
    attack: u32,
    speed: u32,
    description: String,
}

impl Weapon {
    /// Crée une arme sans bonus de vitesse.
    pub fn new(name: impl Into<String>, attack: u32) -> Self {
        Self::with_bonus(name, attack, 0)
    }

    /// Construit une arme avec un bonus de vitesse (ex. Arc court : +2 VIT).
    pub fn with_bonus(name: impl Into<String>, attack: u32, speed: u32) -> Self {
        let name = name.into();
        // Le texte est calculé une fois : `description` reste une String possédée.
        let description = if speed > 0 {
            format!("{name} (+{attack} ATQ, +{speed} VIT)")
        } else {
            format!("{name} (+{attack} ATQ)")
        };
        Self {
            name,
            attack,
            speed,
            description,
        }
    }
}

impl Item for Weapon {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> String {
        self.description.clone()
    }

    fn blueprint(&self) -> ItemBlueprint {
        ItemBlueprint::Weapon {
            name: self.name.clone(),
            attack: self.attack,
            speed: self.speed,
        }
    }
}

impl Equippable for Weapon {
    fn slot(&self) -> EquipmentSlot {
        EquipmentSlot::MainHand
    }

    fn equip_bonus(&self) -> StatBonus {
        StatBonus {
            attack: self.attack as i32,
            speed: self.speed as i32,
            ..Default::default()
        }
    }

    fn on_equip(&self, owner_name: &str) -> String {
        format!("⚔️ {owner_name} équipe {}.", self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weapon_blueprint_and_bonus_reflect_fields() {
        let weapon = Weapon::with_bonus("Arc court", 8, 2);
        assert_eq!(weapon.name(), "Arc court");
        assert_eq!(weapon.description(), "Arc court (+8 ATQ, +2 VIT)");
        assert_eq!(weapon.slot(), EquipmentSlot::MainHand);
        assert_eq!(
            weapon.equip_bonus(),
            StatBonus {
                attack: 8,
                speed: 2,
                ..Default::default()
            }
        );
        assert_eq!(
            weapon.blueprint(),
            ItemBlueprint::Weapon {
                name: "Arc court".into(),
                attack: 8,
                speed: 2,
            }
        );
        assert_eq!(weapon.on_equip("Aria"), "⚔️ Aria équipe Arc court.");
    }

    #[test]
    fn weapon_without_speed_has_simple_description() {
        let weapon = Weapon::new("Épée rouillée", 5);
        assert_eq!(weapon.description(), "Épée rouillée (+5 ATQ)");
        assert_eq!(
            weapon.blueprint(),
            ItemBlueprint::Weapon {
                name: "Épée rouillée".into(),
                attack: 5,
                speed: 0,
            }
        );
    }
}
