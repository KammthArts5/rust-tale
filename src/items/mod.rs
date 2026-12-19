//! Objets concrets et conteneur polymorphe de l'inventaire.
//!
//! // CONCEPT: `InventoryItem` est un enum de trait objects : les variantes
//! ferment la liste des catégories, chaque catégorie dispatchant via `dyn`.
//! // WHY: pas d'`Any` ni de downcast ; `Item` délègue nom, description et
//! blueprint aux objets concrets.
//! // ALTERNATIVE: `Box<dyn Item>` directement dans le sac ; impossible de
//! distinguer un équipable d'un consommable sans downcast.
//! // WARNING: les trait objects ne sont ni `Clone` ni sérialisables ; la
//! sauvegarde passe par `ItemBlueprint` puis `instantiate()`.
//! // EXERCICE: ajouter un consommable « Antidote » sans toucher à `Item`,
//! seulement via un nouveau variant de `InventoryItem` et son blueprint.
//! // RUST BOOK: ch. 6.1 (Enums), ch. 10.2 (Traits) et ch. 18.2 (Trait Objects).

mod amulet;
mod armor;
mod consumable;
mod quest_item;
mod weapon;

pub use self::amulet::Amulet;
pub use self::armor::Armor;
pub use self::consumable::Potion;
pub use self::quest_item::QuestItem;
pub use self::weapon::Weapon;

use crate::traits::{BoxedConsumable, BoxedEquippable, Item, ItemBlueprint};

/// Noms canoniques des objets comparés par le jeu (objectifs, verrou, butin).
pub const POTION_NAME: &str = "Potion de soin";
/// Nom canonique de l'herbe ramassable dans la Forêt.
pub const MOON_HERB_NAME: &str = "Herbe de lune";
/// Nom canonique de la clé ouvrant l'accès aux Ruines depuis la Forêt.
pub const CRYPT_KEY_NAME: &str = "Clé de la crypte";

/// Tout ce qui peut se trouver dans l'inventaire.
///
/// CONCEPT: enum de trait objects — variantes fermées, dispatch dynamique
/// à l'intérieur de chaque variante.
/// (Pas de `Clone`/`Debug` : les trait objects ne les implémentent pas ;
/// c'est la sauvegarde par `ItemBlueprint` qui fournit le DTO.)
pub enum InventoryItem {
    /// Objet équipable (arme, armure, amulette).
    Equippable(BoxedEquippable),
    /// Objet consommable (potions).
    Consumable(BoxedConsumable),
    /// Objet de quête non consommable.
    Quest(QuestItem),
}

impl Item for InventoryItem {
    fn name(&self) -> &str {
        match self {
            InventoryItem::Equippable(e) => e.name(),
            InventoryItem::Consumable(c) => c.name(),
            InventoryItem::Quest(q) => q.name(),
        }
    }

    fn description(&self) -> String {
        match self {
            InventoryItem::Equippable(e) => e.description(),
            InventoryItem::Consumable(c) => c.description(),
            InventoryItem::Quest(q) => q.description(),
        }
    }

    fn blueprint(&self) -> ItemBlueprint {
        match self {
            InventoryItem::Equippable(e) => e.blueprint(),
            InventoryItem::Consumable(c) => c.blueprint(),
            InventoryItem::Quest(q) => q.blueprint(),
        }
    }
}

impl ItemBlueprint {
    /// Reconstruit l'objet runtime depuis les données sauvegardées.
    ///
    /// WHY: les blueprints sont les seules données persistées ; cette méthode
    /// recrée le bon trait object sans jamais désérialiser de `dyn`.
    pub fn instantiate(&self) -> InventoryItem {
        match self {
            ItemBlueprint::Weapon {
                name,
                attack,
                speed,
            } => InventoryItem::Equippable(Box::new(Weapon::with_bonus(
                name.clone(),
                *attack,
                *speed,
            ))),
            ItemBlueprint::Armor { name, defense } => {
                InventoryItem::Equippable(Box::new(Armor::new(name.clone(), *defense)))
            }
            ItemBlueprint::Amulet {
                name,
                attack,
                defense,
                max_hp,
            } => InventoryItem::Equippable(Box::new(Amulet::new(
                name.clone(),
                *attack,
                *defense,
                *max_hp,
            ))),
            ItemBlueprint::Consumable { name, heal } => {
                InventoryItem::Consumable(Box::new(Potion::new(name.clone(), *heal)))
            }
            ItemBlueprint::Quest { name, description } => {
                InventoryItem::Quest(QuestItem::new(name.clone(), description.clone()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_names_match_game_tables() {
        assert_eq!(POTION_NAME, "Potion de soin");
        assert_eq!(MOON_HERB_NAME, "Herbe de lune");
        assert_eq!(CRYPT_KEY_NAME, "Clé de la crypte");
    }

    #[test]
    fn inventory_item_delegates_item_methods() {
        let item =
            InventoryItem::Quest(QuestItem::new(CRYPT_KEY_NAME, "Ouvre la porte des Ruines."));
        assert_eq!(item.name(), CRYPT_KEY_NAME);
        assert_eq!(item.description(), "Ouvre la porte des Ruines.");
        assert_eq!(
            item.blueprint(),
            ItemBlueprint::Quest {
                name: CRYPT_KEY_NAME.into(),
                description: "Ouvre la porte des Ruines.".into(),
            }
        );
    }

    #[test]
    fn every_blueprint_instantiates_to_equivalent_item() {
        let blueprints = [
            ItemBlueprint::Weapon {
                name: "Arc court".into(),
                attack: 8,
                speed: 2,
            },
            ItemBlueprint::Armor {
                name: "Armure de cuir".into(),
                defense: 4,
            },
            ItemBlueprint::Amulet {
                name: "Amulette du dragon".into(),
                attack: 2,
                defense: 2,
                max_hp: 2,
            },
            ItemBlueprint::Consumable {
                name: POTION_NAME.into(),
                heal: 30,
            },
            ItemBlueprint::Quest {
                name: CRYPT_KEY_NAME.into(),
                description: "Ouvre la porte des Ruines.".into(),
            },
        ];

        for blueprint in blueprints {
            let item = blueprint.instantiate();
            assert_eq!(item.blueprint(), blueprint);
        }
    }
}
