//! Contrats des objets : base, consommables, équipables, + DTO de sauvegarde.
//!
//! // CONCEPT: plusieurs traits fins (`Item`, `Consumable`, `Equippable`)
//! composent les capacités d'un objet sans hiérarchie d'héritage.
//! // WHY: `ItemBlueprint` est le seul format sérialisable ; les trait objects
//! ne le sont pas (cf. §5.9).
//! // ALTERNATIVE: `enum` géant avec tous les champs d'objets ; plus simple
//! au début, mais mélange les responsabilités et les comportements.
//! // WARNING: `on_equip`/`on_unequip` ne doivent jamais imprimer sur stdout :
//! ils retournent un message pour que l'I/O reste injectée.
//! // RUST BOOK: ch. 10.2 (Traits) ; ch. 19.3 (Object-Oriented Design Patterns).

use std::fmt;
use std::ops::Add;

use super::Entity;
use crate::errors::UseError;

/// Contrat minimal d'un objet d'inventaire.
pub trait Item {
    /// Nom affiché de l'objet.
    fn name(&self) -> &str;

    /// Description textuelle de l'objet.
    fn description(&self) -> String;

    /// Convertit l'objet en données sérialisables (cf. §5.9).
    fn blueprint(&self) -> ItemBlueprint;
}

/// Objet consommable utilisable sur une cible.
pub trait Consumable: Item {
    /// Consomme l'objet (ownership transféré) et applique son effet.
    ///
    /// CONCEPT: `self: Box<Self>` permet d'appeler la méthode sur un
    /// `Box<dyn Consumable>` tout en libérant l'objet après usage.
    fn consume(
        self: Box<Self>,
        target: &mut dyn Entity,
    ) -> std::result::Result<ConsumeReport, UseError>;
}

/// Objet équipable dans un emplacement précis.
pub trait Equippable: Item {
    /// Emplacement où cet objet doit être équipé.
    fn slot(&self) -> EquipmentSlot;

    /// Bonus de statistiques apporté tant que l'objet est équipé.
    fn equip_bonus(&self) -> StatBonus;

    /// Message optionnel affiché par l'inventaire (vide = pas de message).
    fn on_equip(&self, _owner_name: &str) -> String {
        String::new()
    }

    /// Message optionnel affiché au déséquipement (vide = pas de message).
    fn on_unequip(&self, _owner_name: &str) -> String {
        String::new()
    }
}

/// Emplacement d'équipement disponible sur le joueur.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum EquipmentSlot {
    /// Arme principale.
    MainHand,
    /// Main secondaire (extension future).
    OffHand,
    /// Casque.
    Head,
    /// Armure de torse.
    Chest,
    /// Bottes.
    Feet,
    /// Amulette.
    Amulet,
}

impl fmt::Display for EquipmentSlot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // CONCEPT: `Display` sépare le texte affiché du nom de variante.
        // WHY: l'interface est en français, le code reste en anglais.
        f.write_str(match self {
            EquipmentSlot::MainHand => "Main dominante",
            EquipmentSlot::OffHand => "Main secondaire",
            EquipmentSlot::Head => "Tête",
            EquipmentSlot::Chest => "Torse",
            EquipmentSlot::Feet => "Pieds",
            EquipmentSlot::Amulet => "Amulette",
        })
    }
}

/// Bonus de statistiques apportés par un ou plusieurs objets équipés.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatBonus {
    /// Bonus d'attaque (peut être négatif).
    pub attack: i32,
    /// Bonus de défense (peut être négatif).
    pub defense: i32,
    /// Bonus de PV maximum (peut être négatif).
    pub max_hp: i32,
    /// Bonus de vitesse (peut être négatif).
    pub speed: i32,
}

// CONCEPT: implémenter le trait standard `Add` permet d'utiliser `+`.
// WHY: la somme des bonus d'équipement s'écrit naturellement avec `fold`.
// ALTERNATIVE: une méthode `StatBonus::sum(...)` ; moins idiomatique.
// WARNING: l'addition est directe, sans borne ; les bornes finales sont
// appliquées au moment de calculer les stats effectives du joueur.
impl Add for StatBonus {
    type Output = StatBonus;

    fn add(self, other: StatBonus) -> StatBonus {
        StatBonus {
            attack: self.attack + other.attack,
            defense: self.defense + other.defense,
            max_hp: self.max_hp + other.max_hp,
            speed: self.speed + other.speed,
        }
    }
}

/// Résultat textuel d'une consommation d'objet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumeReport {
    /// Message à afficher par la boucle de jeu.
    pub message: String,
}

/// DTO des objets pour la sauvegarde (jamais de trait object sérialisé).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ItemBlueprint {
    /// Arme (slot `MainHand`).
    Weapon {
        /// Nom de l'arme.
        name: String,
        /// Bonus d'attaque.
        attack: u32,
        /// Bonus de vitesse.
        speed: u32,
    },
    /// Armure (slot `Chest`).
    Armor {
        /// Nom de l'armure.
        name: String,
        /// Bonus de défense.
        defense: u32,
    },
    /// Amulette (slot `Amulet`).
    Amulet {
        /// Nom de l'amulette.
        name: String,
        /// Bonus d'attaque.
        attack: u32,
        /// Bonus de défense.
        defense: u32,
        /// Bonus de PV maximum.
        max_hp: u32,
    },
    /// Consommable (potions, herbes, etc.).
    Consumable {
        /// Nom du consommable.
        name: String,
        /// PV rendus à l'utilisation.
        heal: u32,
    },
    /// Objet de quête non consommable.
    Quest {
        /// Nom de l'objet de quête.
        name: String,
        /// Description affichée.
        description: String,
    },
}

// EXERCICE: ajouter `ItemBlueprint::OffHand` et vérifier que `match` dans
// `items/mod.rs` (Phase 2) ne compile plus tant que le variant n'est pas géré.
// RUST BOOK: ch. 5.1 (Defining and Instantiating Structs), ch. 6.1 (Defining
// an Enum).

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::traits::BoxedEquippable;

    struct DummyArmor;

    impl Item for DummyArmor {
        fn name(&self) -> &str {
            "Armure de test"
        }

        fn description(&self) -> String {
            "Une armure factice pour tester le trait.".into()
        }

        fn blueprint(&self) -> ItemBlueprint {
            ItemBlueprint::Armor {
                name: self.name().to_string(),
                defense: 2,
            }
        }
    }

    impl Equippable for DummyArmor {
        fn slot(&self) -> EquipmentSlot {
            EquipmentSlot::Chest
        }

        fn equip_bonus(&self) -> StatBonus {
            StatBonus {
                attack: 0,
                defense: 2,
                max_hp: 0,
                speed: 0,
            }
        }
    }

    #[test]
    fn stat_bonus_adds_componentwise() {
        let left = StatBonus {
            attack: 2,
            defense: 1,
            max_hp: 5,
            speed: 0,
        };
        let right = StatBonus {
            attack: 3,
            defense: 4,
            max_hp: 10,
            speed: 2,
        };
        assert_eq!(
            left + right,
            StatBonus {
                attack: 5,
                defense: 5,
                max_hp: 15,
                speed: 2,
            }
        );
    }

    #[test]
    fn equipment_slot_display_is_french() {
        assert_eq!(EquipmentSlot::MainHand.to_string(), "Main dominante");
        assert_eq!(EquipmentSlot::OffHand.to_string(), "Main secondaire");
        assert_eq!(EquipmentSlot::Head.to_string(), "Tête");
        assert_eq!(EquipmentSlot::Chest.to_string(), "Torse");
        assert_eq!(EquipmentSlot::Feet.to_string(), "Pieds");
        assert_eq!(EquipmentSlot::Amulet.to_string(), "Amulette");
    }

    #[test]
    fn equipment_slot_serializes_as_unit_variant_name() {
        let json = serde_json::to_string(&EquipmentSlot::Chest).unwrap();
        assert_eq!(json, "\"Chest\"");
        let restored: EquipmentSlot = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, EquipmentSlot::Chest);
    }

    #[test]
    fn equipment_slot_orders_deterministically_for_btreemap() {
        let mut map = BTreeMap::new();
        map.insert(EquipmentSlot::Chest, 1);
        map.insert(EquipmentSlot::MainHand, 2);
        let keys: Vec<EquipmentSlot> = map.keys().copied().collect();
        assert_eq!(keys, vec![EquipmentSlot::MainHand, EquipmentSlot::Chest]);
    }

    #[test]
    fn item_blueprint_round_trips_through_json() {
        let blueprint = ItemBlueprint::Amulet {
            name: "Amulette du dragon".into(),
            attack: 4,
            defense: 2,
            max_hp: 20,
        };
        let json = serde_json::to_string(&blueprint).unwrap();
        let restored: ItemBlueprint = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, blueprint);
    }

    #[test]
    fn equippable_is_object_safe_with_default_hooks() {
        let boxed: BoxedEquippable = Box::new(DummyArmor);
        assert_eq!(boxed.name(), "Armure de test");
        assert!(!boxed.description().is_empty());
        assert_eq!(boxed.slot(), EquipmentSlot::Chest);
        assert_eq!(
            boxed.equip_bonus(),
            StatBonus {
                attack: 0,
                defense: 2,
                max_hp: 0,
                speed: 0,
            }
        );
        assert_eq!(
            boxed.blueprint(),
            ItemBlueprint::Armor {
                name: "Armure de test".into(),
                defense: 2,
            }
        );
        assert!(boxed.on_equip("Aria").is_empty());
        assert!(boxed.on_unequip("Aria").is_empty());
    }
}
