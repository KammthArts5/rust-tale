//! Contrats de comportement du jeu.
//!
//! Ce module est la façade des traits : les définitions vivent dans des
//! sous-modules privés et sont ré-exportées ici.

// CONCEPT: `pub use` rend un item visible sans dupliquer son code.
// WHY: les autres modules importent tout depuis `crate::traits::…`, ce qui
// évite de connaître le découpage interne en fichiers.
// RUST BOOK: ch. 7.4 (Bringing Paths Into Scope with the use Keyword).

pub use self::combatant::{AttackOutcome, Combatant};
pub use self::dynamic::{BoxedConsumable, BoxedEquippable};
pub use self::entity::Entity;
pub use self::item::{
    Consumable, ConsumeReport, EquipmentSlot, Equippable, Item, ItemBlueprint, StatBonus,
};

mod combatant;
mod dynamic;
mod entity;
mod item;
