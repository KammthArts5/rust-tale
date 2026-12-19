//! Sac et emplacements d'équipement.
//!
//! // CONCEPT: `Inventory` possède ses objets (`Vec<InventoryItem>`) et ses
//! objets équipés (`BTreeMap<EquipmentSlot, BoxedEquippable>`).
//! // WHY: `BTreeMap` garantit un ordre déterministe (affichage, tests,
//! sauvegarde) et un seul objet par emplacement.
//! // ALTERNATIVE: `HashMap` pour l'équipement ; plus rapide en théorie, mais
//! ordre non déterministe et coût inutile pour au plus six slots.
//! // WARNING: `unequip` vérifie la capacité du sac AVANT de retirer l'objet
//! équipé, sinon l'objet serait perdu silencieusement en cas de sac plein.
//! // EXERCICE: ajouter `Inventory::capacity()` et un test de bord avec
//! `Inventory::new(0)` vérifiant que `add` renvoie `Full`.
//! // RUST BOOK: ch. 6.1 (Enums), ch. 9.2 (Recoverable Errors) et ch. 18.2
//! (Trait Objects).

use std::collections::BTreeMap;

use crate::errors::InventoryError;
use crate::items::InventoryItem;
use crate::traits::{BoxedEquippable, EquipmentSlot, Item, StatBonus};

/// Capacité maximale du sac en nombre d'objets non équipés.
pub const MAX_INVENTORY_CAPACITY: usize = 12;

/// Sac d'objets et emplacements d'équipement du joueur.
pub struct Inventory {
    items: Vec<InventoryItem>,
    /// `BTreeMap` plutôt que `HashMap` : ordre déterministe (sauvegarde, tests, affichage).
    equipped: BTreeMap<EquipmentSlot, BoxedEquippable>,
    capacity: usize,
}

impl Inventory {
    /// Crée un sac vide d'une capacité maximale de `capacity` objets.
    pub fn new(capacity: usize) -> Self {
        Self {
            items: Vec::new(),
            equipped: BTreeMap::new(),
            capacity,
        }
    }

    /// Reconstruit un inventaire depuis une sauvegarde, sans rejouer les hooks.
    /// Vérifie la capacité et la cohérence objet équipé / emplacement.
    pub fn restore(
        items: Vec<InventoryItem>,
        equipped: BTreeMap<EquipmentSlot, BoxedEquippable>,
    ) -> Result<Self, InventoryError> {
        if items.len() > MAX_INVENTORY_CAPACITY {
            return Err(InventoryError::Full);
        }
        // WHY: un blueprint de sauvegarde a pu être modifié à la main ; on
        // refuse un objet placé dans un slot qui n'est pas le sien.
        for (slot, item) in &equipped {
            if item.slot() != *slot {
                return Err(InventoryError::SlotMismatch);
            }
        }
        Ok(Self {
            items,
            equipped,
            capacity: MAX_INVENTORY_CAPACITY,
        })
    }

    /// Ajoute un objet au sac.
    pub fn add(&mut self, item: InventoryItem) -> Result<(), InventoryError> {
        if self.items.len() >= self.capacity {
            return Err(InventoryError::Full);
        }
        self.items.push(item);
        Ok(())
    }

    /// Retire et retourne l'objet à l'index `index` du sac.
    pub fn remove(&mut self, index: usize) -> Result<InventoryItem, InventoryError> {
        if index >= self.items.len() {
            return Err(InventoryError::InvalidIndex);
        }
        Ok(self.items.remove(index))
    }

    /// Objets actuellement dans le sac (hors équipement), dans leur ordre d'ajout.
    pub fn items(&self) -> &[InventoryItem] {
        &self.items
    }

    /// Nombre d'objets dans le sac (hors équipement).
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Vrai si le sac ne contient aucun objet (hors équipement).
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Objets équipés, indexés par emplacement.
    pub fn equipped(&self) -> &BTreeMap<EquipmentSlot, BoxedEquippable> {
        &self.equipped
    }

    /// Équipe l'objet `index` ; l'ancien du slot retourne au sac.
    /// `owner_name` sert aux messages des hooks.
    pub fn equip(&mut self, index: usize, owner_name: &str) -> Result<String, InventoryError> {
        match self.items.get(index) {
            None => return Err(InventoryError::InvalidIndex),
            Some(InventoryItem::Equippable(_)) => {}
            Some(_) => return Err(InventoryError::NotEquippable),
        }
        let item = self.remove(index)?;
        let new_item = match item {
            InventoryItem::Equippable(e) => e,
            _ => unreachable!("invariant : type équipable vérifié avant retrait"),
        };

        let slot = new_item.slot();
        let mut message = String::new();

        if let Some(old) = self.equipped.remove(&slot) {
            // Copier le nom AVANT le move de `old` dans InventoryItem (sinon E0382).
            let old_name = old.name().to_string();
            let hook_message = old.on_unequip(owner_name);
            if !hook_message.is_empty() {
                message.push_str(&hook_message);
                message.push(' ');
            }
            // Le retrait de `new_item` a libéré une place : l'ajout ne peut échouer.
            self.add(InventoryItem::Equippable(old))
                .expect("invariant : place libérée par le retrait");
            message.push_str(&format!("{old_name} déséquipé. "));
        }

        let hook_message = new_item.on_equip(owner_name);
        if !hook_message.is_empty() {
            message.push_str(&hook_message);
            message.push(' ');
        }
        message.push_str(&format!("{} équipé.", new_item.name()));
        self.equipped.insert(slot, new_item);
        Ok(message)
    }

    /// Déséquipe un slot ; l'objet retourne au sac.
    /// Vérifie l'existence du slot puis la capacité AVANT de retirer l'objet
    /// (sinon perte silencieuse).
    pub fn unequip(
        &mut self,
        slot: EquipmentSlot,
        owner_name: &str,
    ) -> Result<String, InventoryError> {
        if !self.equipped.contains_key(&slot) {
            return Err(InventoryError::SlotEmpty);
        }
        if self.items.len() >= self.capacity {
            return Err(InventoryError::Full);
        }
        let old = self
            .equipped
            .remove(&slot)
            .ok_or(InventoryError::SlotEmpty)?;
        let old_name = old.name().to_string();
        let hook_message = old.on_unequip(owner_name);
        self.items.push(InventoryItem::Equippable(old));
        let mut message = String::new();
        if !hook_message.is_empty() {
            message.push_str(&hook_message);
            message.push(' ');
        }
        message.push_str(&format!("{old_name} déséquipé."));
        Ok(message)
    }

    /// Somme des bonus de tous les objets équipés.
    pub fn total_bonus(&self) -> StatBonus {
        self.equipped
            .values()
            .map(|equippable| equippable.equip_bonus())
            .fold(StatBonus::default(), |total, bonus| total + bonus)
    }

    /// Nombre d'objets NON équipés (dans le sac) portant ce nom.
    /// Sert p. ex. à vérifier la présence de la Clé de la crypte.
    pub fn count_named(&self, name: &str) -> usize {
        self.items.iter().filter(|item| item.name() == name).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::InventoryError;
    use crate::items::{Amulet, Armor, InventoryItem, Potion, QuestItem, Weapon};

    fn weapon(name: &str, attack: u32) -> InventoryItem {
        InventoryItem::Equippable(Box::new(Weapon::new(name, attack)))
    }

    fn potion(name: &str) -> InventoryItem {
        InventoryItem::Consumable(Box::new(Potion::new(name, 10)))
    }

    fn armor(name: &str, defense: u32) -> InventoryItem {
        InventoryItem::Equippable(Box::new(Armor::new(name, defense)))
    }

    fn amulet(name: &str, attack: u32, defense: u32, max_hp: u32) -> InventoryItem {
        InventoryItem::Equippable(Box::new(Amulet::new(name, attack, defense, max_hp)))
    }

    #[test]
    fn inventory_rejects_when_full() {
        let mut inventory = Inventory::new(1);
        inventory.add(potion("Soin")).unwrap();
        let result = inventory.add(potion("Soin"));
        assert!(matches!(result, Err(InventoryError::Full)));
        assert_eq!(inventory.len(), 1);
    }

    #[test]
    fn add_remove_and_accessors_work() {
        let mut inventory = Inventory::new(2);
        assert!(inventory.is_empty());
        inventory.add(potion("Soin")).unwrap();
        inventory.add(weapon("Épée", 5)).unwrap();
        assert_eq!(inventory.len(), 2);
        assert!(!inventory.is_empty());

        let removed = inventory.remove(0).unwrap();
        assert_eq!(removed.name(), "Soin");
        assert_eq!(inventory.len(), 1);
        assert!(matches!(
            inventory.remove(5),
            Err(InventoryError::InvalidIndex)
        ));
    }

    #[test]
    fn equip_rejects_invalid_index_and_non_equippable() {
        let mut inventory = Inventory::new(2);
        inventory.add(potion("Soin")).unwrap();

        assert!(matches!(
            inventory.equip(3, "Aria"),
            Err(InventoryError::InvalidIndex)
        ));
        assert!(matches!(
            inventory.equip(0, "Aria"),
            Err(InventoryError::NotEquippable)
        ));
        assert_eq!(inventory.len(), 1);
        assert!(inventory.equipped().is_empty());
    }

    #[test]
    fn equip_moves_item_and_reports_hooks() {
        let mut inventory = Inventory::new(2);
        inventory.add(weapon("Épée rouillée", 5)).unwrap();

        let message = inventory.equip(0, "Aria").unwrap();
        assert!(message.contains("⚔️ Aria équipe Épée rouillée."));
        assert!(message.contains("Épée rouillée équipé."));
        assert!(inventory.is_empty());
        assert!(inventory.equipped().contains_key(&EquipmentSlot::MainHand));
        assert_eq!(inventory.total_bonus().attack, 5);
    }

    #[test]
    fn equipping_same_slot_returns_old_item_to_bag() {
        let mut inventory = Inventory::new(2);
        inventory.add(weapon("Épée rouillée", 5)).unwrap();
        inventory.equip(0, "Aria").unwrap();
        inventory.add(weapon("Épée d'acier", 10)).unwrap();

        let message = inventory.equip(0, "Aria").unwrap();
        assert!(message.contains("Épée rouillée déséquipé."));
        assert!(message.contains("Épée d'acier équipé."));
        assert_eq!(inventory.len(), 1);
        assert_eq!(inventory.items()[0].name(), "Épée rouillée");
        assert_eq!(
            inventory
                .equipped()
                .get(&EquipmentSlot::MainHand)
                .unwrap()
                .name(),
            "Épée d'acier"
        );
        assert_eq!(inventory.total_bonus().attack, 10);
    }

    #[test]
    fn unequip_rejects_empty_slot() {
        let mut inventory = Inventory::new(2);
        assert!(matches!(
            inventory.unequip(EquipmentSlot::Chest, "Aria"),
            Err(InventoryError::SlotEmpty)
        ));
    }

    #[test]
    fn unequip_when_bag_full_preserves_item() {
        let mut inventory = Inventory::new(1);
        inventory.add(weapon("Épée rouillée", 5)).unwrap();
        inventory.equip(0, "Aria").unwrap();
        inventory.add(potion("Soin")).unwrap();

        let result = inventory.unequip(EquipmentSlot::MainHand, "Aria");
        assert!(matches!(result, Err(InventoryError::Full)));
        assert!(inventory.equipped().contains_key(&EquipmentSlot::MainHand));
        assert_eq!(inventory.len(), 1);
        assert_eq!(inventory.items()[0].name(), "Soin");
        assert_eq!(inventory.count_named("Épée rouillée"), 0);
    }

    #[test]
    fn unequip_returns_item_to_bag() {
        let mut inventory = Inventory::new(2);
        inventory.add(weapon("Épée rouillée", 5)).unwrap();
        inventory.equip(0, "Aria").unwrap();

        let message = inventory.unequip(EquipmentSlot::MainHand, "Aria").unwrap();
        assert_eq!(message, "Épée rouillée déséquipé.");
        assert!(inventory.equipped().is_empty());
        assert_eq!(inventory.len(), 1);
        assert_eq!(inventory.items()[0].name(), "Épée rouillée");
        assert_eq!(inventory.total_bonus(), StatBonus::default());
    }

    #[test]
    fn total_bonus_sums_every_equipped_slot() {
        let mut inventory = Inventory::new(4);
        inventory.add(weapon("Arc court", 8)).unwrap();
        inventory.add(armor("Armure de cuir", 4)).unwrap();
        inventory
            .add(amulet("Amulette du dragon", 2, 2, 2))
            .unwrap();
        inventory.equip(0, "Aria").unwrap();
        inventory.equip(0, "Aria").unwrap();
        inventory.equip(0, "Aria").unwrap();

        assert_eq!(
            inventory.total_bonus(),
            StatBonus {
                attack: 10,
                defense: 6,
                max_hp: 2,
                speed: 0,
            }
        );
        assert!(inventory.equipped().contains_key(&EquipmentSlot::MainHand));
        assert!(inventory.equipped().contains_key(&EquipmentSlot::Chest));
        assert!(inventory.equipped().contains_key(&EquipmentSlot::Amulet));
    }

    #[test]
    fn count_named_only_counts_bag_items() {
        let mut inventory = Inventory::new(3);
        inventory.add(weapon("Épée rouillée", 5)).unwrap();
        inventory.equip(0, "Aria").unwrap();
        inventory.add(potion("Potion de soin")).unwrap();
        inventory.add(potion("Potion de soin")).unwrap();

        assert_eq!(inventory.count_named("Potion de soin"), 2);
        assert_eq!(inventory.count_named("Épée rouillée"), 0);
        assert_eq!(inventory.count_named("Inconnu"), 0);
    }

    #[test]
    fn restore_accepts_coherent_inventory() {
        let mut equipped: BTreeMap<EquipmentSlot, BoxedEquippable> = BTreeMap::new();
        equipped.insert(
            EquipmentSlot::MainHand,
            Box::new(Weapon::new("Épée d'acier", 10)),
        );
        let items = vec![
            InventoryItem::Consumable(Box::new(Potion::new("Potion de soin", 30))),
            InventoryItem::Quest(QuestItem::new("Clé de la crypte", "Ouvre les Ruines.")),
        ];

        let inventory = Inventory::restore(items, equipped).unwrap();
        assert_eq!(inventory.len(), 2);
        assert_eq!(inventory.count_named("Clé de la crypte"), 1);
        assert_eq!(inventory.total_bonus().attack, 10);
    }

    #[test]
    fn restore_rejects_too_many_items() {
        let items = (0..=MAX_INVENTORY_CAPACITY)
            .map(|_| potion("Potion de soin"))
            .collect();
        let result = Inventory::restore(items, BTreeMap::new());
        assert!(matches!(result, Err(InventoryError::Full)));
    }

    #[test]
    fn restore_rejects_slot_mismatch() {
        let mut equipped: BTreeMap<EquipmentSlot, BoxedEquippable> = BTreeMap::new();
        equipped.insert(
            EquipmentSlot::Chest,
            Box::new(Weapon::new("Épée d'acier", 10)),
        );
        let result = Inventory::restore(Vec::new(), equipped);
        assert!(matches!(result, Err(InventoryError::SlotMismatch)));
    }
}
