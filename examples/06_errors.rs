//! Exemple pédagogique : erreurs typées, `?`, `From` et sauvegarde qui échoue.
//!
//! CONCEPT: une fonction retourne `Result<T, E>` ; `?` convertit l'erreur via
//! `From` puis la propage. `thiserror` génère `Display` et `Error` sans code
//! répétitif, et `GameError` agrège les erreurs internes.
//! WHY: le jeu distingue les erreurs attendues (sauvegarde invalide, sac plein,
//! JSON mal formé) des bugs : il ne panique pas, il affiche un message clair.
//! ALTERNATIVE: `anyhow::Error` simplifie les binaires, mais efface le type
//! précis ; on perdrait les variantes testables de `SaveError`.
//! WARNING: `unwrap()` est réservé aux tests et aux invariants démontrés ; ici
//! chaque échec passe par `?` ou `match` pour rester récupérable.
//! EXERCICE: ajoutez un variant `SaveError::Corrupt(String)` et propagez-le
//! depuis une validation de version négative, puis affichez-le en français.
//! RUST BOOK: ch. 9 (Error Handling), en particulier 9.2 et 9.3 (`?`).

use rust_tale::errors::{GameError, InventoryError, Result, SaveError};
use rust_tale::prelude::{Item, ItemBlueprint};

/// Mini-sauvegarde JSON volontairement réduite pour l'exemple.
#[derive(Debug, serde::Deserialize)]
struct MiniSave {
    version: u32,
    hero: String,
    level: u32,
}

/// Valide et charge une mini-sauvegarde : toutes les erreurs remontent en
/// `GameError` grâce aux conversions `From` de `thiserror`.
fn load_mini_save(json: &str) -> Result<MiniSave> {
    let save: MiniSave = serde_json::from_str(json)?; // Serde -> GameError
    if save.version > 1 {
        return Err(SaveError::UnsupportedVersion(save.version).into());
    }
    if save.hero.trim().is_empty() || save.level == 0 {
        return Err(SaveError::InvalidData("héros ou niveau invalide".into()).into());
    }
    Ok(save)
}

/// Simule l'ajout d'un butin dans un sac plein pour montrer `?` sur une
/// erreur interne convertie en erreur agrégée.
fn add_loot(inventory_full: bool, blueprint: &ItemBlueprint) -> Result<String> {
    if inventory_full {
        return Err(InventoryError::Full.into());
    }
    let item = blueprint.instantiate();
    Ok(format!("{} ajouté ({})", item.name(), item.description()))
}

fn describe_error(error: &GameError) -> String {
    // CONCEPT: pattern matching sur les variantes agrégées.
    match error {
        GameError::Save(SaveError::UnsupportedVersion(version)) => {
            format!("version {} trop récente", version)
        }
        GameError::Save(SaveError::InvalidData(reason)) => format!("données invalides : {reason}"),
        GameError::Inventory(InventoryError::Full) => "le sac est plein".into(),
        GameError::Serde(inner) => format!("JSON illisible : {inner}"),
        other => format!("autre erreur : {other}"),
    }
}

fn main() {
    let valid = r#"{"version": 1, "hero": "Aria", "level": 3}"#;
    match load_mini_save(valid) {
        Ok(save) => println!("Sauvegarde chargée : {} niveau {}.", save.hero, save.level),
        Err(error) => println!("Échec inattendu : {}", describe_error(&error)),
    }

    let too_recent = r#"{"version": 9, "hero": "Aria", "level": 3}"#;
    if let Err(error) = load_mini_save(too_recent) {
        println!("Rejet version : {} ({error})", describe_error(&error));
    }

    let malformed = r#"{"version": 1, "hero": "Aria""#;
    if let Err(error) = load_mini_save(malformed) {
        println!("Rejet JSON : {}", describe_error(&error));
    }

    let empty_hero = r#"{"version": 1, "hero": "  ", "level": 3}"#;
    if let Err(error) = load_mini_save(empty_hero) {
        println!("Rejet données : {}", describe_error(&error));
    }

    let sword = ItemBlueprint::Weapon {
        name: "Épée d'acier".into(),
        attack: 10,
        speed: 0,
    };
    match add_loot(false, &sword) {
        Ok(message) => println!("Sac : {message}"),
        Err(error) => println!("Sac : {}", describe_error(&error)),
    }
    match add_loot(true, &sword) {
        Ok(message) => println!("Sac : {message}"),
        Err(error) => println!("Sac : {}", describe_error(&error)),
    }

    println!("Récapitulatif : Result, ?, thiserror et conversions maîtrisés.");
}
