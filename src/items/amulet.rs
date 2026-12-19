//! Amulette équipable (slot Amulet).
//!
//! // CONCEPT: une amulette combine plusieurs bonus dans un même `StatBonus`.
//! // WHY: les stats effectives sont recalculées à partir de `total_bonus()`
//! au lieu d'être copiées dans le personnage : pas de double comptage.
//! // ALTERNATIVE: modifier directement `Character` à l'équipement ; plus
//! rapide, mais il faudrait annuler les bonus au déséquipement et au chargement.
//! // WARNING: `max_hp` d'un objet est un bonus signé (`i32`) dans `StatBonus` ;
//! les bornes finales sont appliquées par `Player` (`max_hp()` au moins 1).
//! // EXERCICE: créer une amulette maudite avec un bonus négatif et vérifier
//! que les PV courants sont bornés après déséquipement.
//! // RUST BOOK: ch. 5.1 (Structs) et ch. 10.2 (Traits).

use crate::traits::{EquipmentSlot, Equippable, Item, ItemBlueprint, StatBonus};

/// Amulette équipable dans l'emplacement `Amulet`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Amulet {
    name: String,
    attack: u32,
    defense: u32,
    max_hp: u32,
    description: String,
}

impl Amulet {
    /// Crée une amulette avec ses bonus d'attaque, de défense et de PV max.
    pub fn new(name: impl Into<String>, attack: u32, defense: u32, max_hp: u32) -> Self {
        let name = name.into();
        let description = format!("{name} (+{attack} ATQ, +{defense} DEF, +{max_hp} PV)");
        Self {
            name,
            attack,
            defense,
            max_hp,
            description,
        }
    }
}

impl Item for Amulet {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> String {
        self.description.clone()
    }

    fn blueprint(&self) -> ItemBlueprint {
        ItemBlueprint::Amulet {
            name: self.name.clone(),
            attack: self.attack,
            defense: self.defense,
            max_hp: self.max_hp,
        }
    }
}

impl Equippable for Amulet {
    fn slot(&self) -> EquipmentSlot {
        EquipmentSlot::Amulet
    }

    fn equip_bonus(&self) -> StatBonus {
        StatBonus {
            attack: self.attack as i32,
            defense: self.defense as i32,
            max_hp: self.max_hp as i32,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amulet_combines_three_bonuses() {
        let amulet = Amulet::new("Amulette du dragon", 2, 2, 2);
        assert_eq!(amulet.name(), "Amulette du dragon");
        assert_eq!(
            amulet.description(),
            "Amulette du dragon (+2 ATQ, +2 DEF, +2 PV)"
        );
        assert_eq!(amulet.slot(), EquipmentSlot::Amulet);
        assert_eq!(
            amulet.equip_bonus(),
            StatBonus {
                attack: 2,
                defense: 2,
                max_hp: 2,
                speed: 0,
            }
        );
        assert_eq!(
            amulet.blueprint(),
            ItemBlueprint::Amulet {
                name: "Amulette du dragon".into(),
                attack: 2,
                defense: 2,
                max_hp: 2,
            }
        );
    }
}
