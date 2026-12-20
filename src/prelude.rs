//! Ré-exports des types les plus utilisés.
//! Usage : `use rust_tale::prelude::*;`
//!
//! WARNING: ce module exporte l'alias `Result<T>` (un seul paramètre).
//! Évitez de le combiner avec un `Result<A, B>` à deux paramètres : le nom
//! serait ambigu. Pour les autres erreurs, utilisez `std::result::Result`.
//!
//! CONCEPT: un prelude regroupe les imports fréquents pour alléger les usages.
//! WHY: les exemples et `main.rs` restent lisibles sans liste d'imports géante.
//! ALTERNATIVE: laisser chaque module importer ses dépendances ; plus explicite
//! mais répétitif pour les types du domaine.
//! EXERCICE: ajouter `Inventory` au prelude et vérifier qu'aucun nom n'entre
//! en conflit avec les imports explicites des exemples.
//! RUST BOOK: ch. 7.4 (Bringing Paths Into Scope with the use Keyword).

pub use crate::errors::{GameError, Result};
pub use crate::game::entity::{Character, CharacterClass, Enemy, EnemyKind, Npc, NpcId, Player};
pub use crate::game::{Game, GameEvent};
pub use crate::items::{Amulet, Armor, InventoryItem, Potion, QuestItem, Weapon};
pub use crate::systems::dice::Dice;
pub use crate::traits::{
    Combatant, Consumable, Entity, EquipmentSlot, Equippable, Item, ItemBlueprint, StatBonus,
};
