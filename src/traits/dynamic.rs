//! Alias lisibles pour les trait objects du jeu.
//!
//! // CONCEPT: un alias de type (`type`) donne un nom court à un type
//! existant ; il n'introduit aucun coût à l'exécution.
//! // WHY: `BoxedEquippable` documente l'intention et évite de répéter
//! `Box<dyn Equippable>` partout.
//! // ALTERNATIVE: écrire directement `Box<dyn Equippable>` ; plus verbeux
//! mais sans indirection de lecture.
//! // WARNING: un alias n'ajoute aucune capacité ; les méthodes disponibles
//! restent uniquement celles du trait, sans accès aux champs du type concret.
//! // RUST BOOK: ch. 10.2 (Traits) et ch. 18.2 (Using Trait Objects).
//! // EXERCICE: remplacer `BoxedEquippable` par `Box<dyn Equippable>` dans
//! une déclaration de `BTreeMap` ; le code compilé est identique.

/// Objet équipable possédé dynamiquement (`Box<dyn Equippable>`).
pub type BoxedEquippable = Box<dyn super::Equippable>;

/// Objet consommable possédé dynamiquement (`Box<dyn Consumable>`).
pub type BoxedConsumable = Box<dyn super::Consumable>;

// NOTE: un alias de type ne change rien à l'object safety ; il reste
// strictement équivalent à `Box<dyn Equippable>`.
