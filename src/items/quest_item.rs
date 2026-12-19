//! Objet de quête non consommable.
//!
//! // CONCEPT: `QuestItem` n'implémente que `Item` : il ne peut être ni
//! équipé ni consommé, ce que le type système garantit à la compilation.
//! // WHY: la clé de la crypte est vérifiée par son nom dans le sac
//! (`Inventory::count_named`) et n'est jamais retirée lors du déverrouillage.
//! // ALTERNATIVE: un booléen `has_key` dans `Player` ; plus simple, mais
//! l'objet ne serait pas dans l'inventaire ni sauvegardé comme les autres.
//! // WARNING: ne pas implémenter `Equippable` pour ce type : le blueprint
//! `Quest` ne se reconstruit pas en objet équipable au chargement.
//! // EXERCICE: ajouter un objet de quête « Lettre scellée » et vérifier
//! qu'il occupe un emplacement de l'inventaire.
//! // RUST BOOK: ch. 10.2 (Traits) et ch. 18.2 (Trait Objects).

use crate::traits::{Item, ItemBlueprint};

/// Objet de quête conservé dans le sac, sans effet actif.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestItem {
    name: String,
    description: String,
}

impl QuestItem {
    /// Crée un objet de quête avec son nom et sa description.
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
        }
    }
}

impl Item for QuestItem {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> String {
        self.description.clone()
    }

    fn blueprint(&self) -> ItemBlueprint {
        ItemBlueprint::Quest {
            name: self.name.clone(),
            description: self.description.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quest_item_round_trips_through_blueprint() {
        let key = QuestItem::new("Clé de la crypte", "Ouvre la porte des Ruines.");
        assert_eq!(key.name(), "Clé de la crypte");
        assert_eq!(key.description(), "Ouvre la porte des Ruines.");
        assert_eq!(
            key.blueprint(),
            ItemBlueprint::Quest {
                name: "Clé de la crypte".into(),
                description: "Ouvre la porte des Ruines.".into(),
            }
        );
    }
}
