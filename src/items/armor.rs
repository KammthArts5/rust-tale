//! Armure équipable (slot Chest).
//!
//! // CONCEPT: `Armor` suit le même contrat `Item` + `Equippable` que `Weapon`
//! sans partager de code par héritage.
//! // WHY: le dispatch passe par `Box<dyn Equippable>` dans l'inventaire ; le
//! type concret n'a pas besoin d'être connu de `Inventory`.
//! // ALTERNATIVE: une méthode `defense_bonus` sur une classe `Item` commune ;
//! moins flexible et contraire à la composition choisie.
//! // WARNING: les hooks `on_equip`/`on_unequip` par défaut renvoient une
//! chaîne vide : ne pas imprimer directement ici, l'I/O est injectée.
//! // EXERCICE: ajouter un casque (`Head`, +2 DEF) en copiant ce fichier.
//! // RUST BOOK: ch. 5.1 (Structs) et ch. 10.2 (Traits).

use crate::traits::{EquipmentSlot, Equippable, Item, ItemBlueprint, StatBonus};

/// Armure équipable dans l'emplacement `Chest`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Armor {
    name: String,
    defense: u32,
    description: String,
}

impl Armor {
    /// Crée une armure avec son bonus de défense.
    pub fn new(name: impl Into<String>, defense: u32) -> Self {
        let name = name.into();
        let description = format!("{name} (+{defense} DEF)");
        Self {
            name,
            defense,
            description,
        }
    }
}

impl Item for Armor {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> String {
        self.description.clone()
    }

    fn blueprint(&self) -> ItemBlueprint {
        ItemBlueprint::Armor {
            name: self.name.clone(),
            defense: self.defense,
        }
    }
}

impl Equippable for Armor {
    fn slot(&self) -> EquipmentSlot {
        EquipmentSlot::Chest
    }

    fn equip_bonus(&self) -> StatBonus {
        StatBonus {
            defense: self.defense as i32,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn armor_provides_chest_defense_bonus() {
        let armor = Armor::new("Armure de cuir", 4);
        assert_eq!(armor.name(), "Armure de cuir");
        assert_eq!(armor.description(), "Armure de cuir (+4 DEF)");
        assert_eq!(armor.slot(), EquipmentSlot::Chest);
        assert_eq!(
            armor.equip_bonus(),
            StatBonus {
                defense: 4,
                ..Default::default()
            }
        );
        assert_eq!(
            armor.blueprint(),
            ItemBlueprint::Armor {
                name: "Armure de cuir".into(),
                defense: 4,
            }
        );
    }
}
