//! Sauvegarde / chargement JSON.
//!
//! // CONCEPT: la persistance passe par des DTO (`SaveData`, `PlayerSave`,
//! `QuestSave`, `ObjectiveSave`) dérivés de `serde` ; les trait objects du jeu
//! sont remplacés par des `ItemBlueprint`.
//! // WHY: sérialiser des données plutôt que des comportements évite `Any`,
//! les downcasts et les formats fragiles.
//! // ALTERNATIVE: un format binaire (`bincode`) ; plus compact, mais illisible
//! pour un joueur et impossible à corriger à la main.
//! // WARNING: `load` ne valide que le JSON et la version ; la cohérence
//! complète (lieu, quêtes, objets, slots) appartient à `Game::from_save`.
//! // EXERCICE: ajouter un champ `saved_at` au DTO et vérifier qu'un ancien
//! fichier sans ce champ reste refusé proprement.
//! // RUST BOOK: ch. 9.2 (Recoverable Errors), ch. 11.2 (Controlling Test
//! Organization) ; `serde` : dérivation `Serialize` / `Deserialize`.

use std::collections::BTreeMap;
use std::path::Path;

use crate::errors::{Result, SaveError};
use crate::game::Game;
use crate::game::entity::CharacterClass;
use crate::game::quest::{QuestId, QuestState};
use crate::game::world::LocationId;
use crate::traits::{EquipmentSlot, ItemBlueprint};

/// Version courante du format de sauvegarde.
pub const SAVE_VERSION: u32 = 1;

/// Chemin relatif du fichier de sauvegarde chargé au démarrage.
pub const SAVE_PATH: &str = "save.json";

/// Contenu complet d'un fichier `save.json`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SaveData {
    /// Version du format (voir [`SAVE_VERSION`]).
    pub version: u32,
    /// État du joueur (stats de base et objets).
    pub player: PlayerSave,
    /// Lieu où se trouve le joueur.
    pub current_location: LocationId,
    /// Vrai si le Dragon de cendre a déjà été vaincu.
    pub boss_defeated: bool,
    /// Quêtes connues et leur avancement.
    pub quests: Vec<QuestSave>,
}

/// Statistiques de BASE du personnage (hors bonus d'équipement) et objets.
///
/// Les bonus d'équipement sont recalculés au chargement depuis `equipped`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PlayerSave {
    /// Nom affiché du joueur.
    pub name: String,
    /// Classe du joueur.
    pub class: CharacterClass,
    /// Niveau courant.
    pub level: u32,
    /// XP accumulée dans le niveau courant.
    pub xp: u32,
    /// PV courants au moment de la sauvegarde.
    pub hp: u32,
    /// PV maximum de base (hors bonus d'équipement).
    pub max_hp: u32,
    /// Attaque de base (hors bonus d'équipement).
    pub attack: u32,
    /// Défense de base (hors bonus d'équipement).
    pub defense: u32,
    /// Vitesse de base (hors bonus d'équipement).
    pub speed: u32,
    /// Objets non équipés dans l'ordre du sac.
    pub inventory: Vec<ItemBlueprint>,
    /// Objets équipés par emplacement (`BTreeMap` : ordre déterministe).
    pub equipped: BTreeMap<EquipmentSlot, ItemBlueprint>,
}

/// État sauvegardé d'une quête.
///
/// `objectives[index]` référence l'objectif de même index dans la quête
/// statique (`Quest::from_id(id)`), dont le texte n'est pas dupliqué.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct QuestSave {
    /// Identifiant de la quête.
    pub id: QuestId,
    /// État de la quête.
    pub state: QuestState,
    /// Progression de chaque objectif.
    pub objectives: Vec<ObjectiveSave>,
}

/// Progression sauvegardée d'un objectif de quête.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ObjectiveSave {
    /// Index de l'objectif dans la définition statique de la quête.
    pub index: usize,
    /// Compteur des objectifs `Kill` / `Collect` (0 pour `Visit` / `TalkTo`).
    pub current: u32,
    /// Vrai si l'objectif est validé.
    pub completed: bool,
}

/// Vérifie qu'une version de format est supportée par ce binaire.
///
/// Utilise `std::result::Result` explicite car [`crate::errors::Result`] est
/// l'alias à un seul paramètre de `GameError`.
///
/// # Erreurs
///
/// Retourne [`SaveError::UnsupportedVersion`] si `version > SAVE_VERSION`.
pub fn validate_version(version: u32) -> std::result::Result<(), SaveError> {
    if version > SAVE_VERSION {
        Err(SaveError::UnsupportedVersion(version))
    } else {
        Ok(())
    }
}

/// Sérialise l'état de `game` et l'écrit en JSON lisible dans `path`.
///
/// # Erreurs
///
/// Propage les erreurs d'E/S d'écriture, de sérialisation JSON et les erreurs
/// de sauvegarde converties en [`crate::errors::GameError`].
pub fn save(game: &Game, path: &Path) -> Result<()> {
    let data = game.to_save();
    let json = serde_json::to_string_pretty(&data)?;
    std::fs::write(path, json)?;
    Ok(())
}

/// Lit un fichier JSON et vérifie la version du format.
///
/// La cohérence complète (lieu, quêtes, objectifs, inventaire) est validée
/// ensuite par [`Game::from_save`].
///
/// # Erreurs
///
/// Propage les erreurs d'E/S, de désérialisation JSON et retourne
/// [`SaveError::UnsupportedVersion`] pour un format plus récent.
pub fn load(path: &Path) -> Result<SaveData> {
    let json = std::fs::read_to_string(path)?;
    let data: SaveData = serde_json::from_str(&json)?;
    validate_version(data.version)?;
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::GameError;

    fn temp_path(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("rust_tale_save_{tag}_{}.json", std::process::id()))
    }

    #[test]
    fn validate_version_accepts_current_and_rejects_future() {
        assert!(validate_version(SAVE_VERSION).is_ok());
        assert!(validate_version(0).is_ok());
        assert!(matches!(
            validate_version(SAVE_VERSION + 1),
            Err(SaveError::UnsupportedVersion(version)) if version == SAVE_VERSION + 1
        ));
    }

    #[test]
    fn save_then_load_round_trips_save_data() {
        let game = Game::new_seeded(42);
        let expected = game.to_save();
        let path = temp_path("roundtrip");

        save(&game, &path).expect("écriture du fichier");
        let loaded = load(&path).expect("lecture du fichier");
        let _ = std::fs::remove_file(&path);

        assert_eq!(loaded, expected);
        assert_eq!(loaded.version, SAVE_VERSION);
    }

    #[test]
    fn load_rejects_unsupported_version() {
        let game = Game::new_seeded(42);
        let mut value = serde_json::to_value(game.to_save()).expect("DTO en JSON");
        value["version"] = serde_json::json!(SAVE_VERSION + 1);
        let path = temp_path("future_version");
        std::fs::write(&path, value.to_string()).expect("fichier temporaire");

        let result = load(&path);
        let _ = std::fs::remove_file(&path);

        assert!(matches!(
            result,
            Err(GameError::Save(SaveError::UnsupportedVersion(version)))
                if version == SAVE_VERSION + 1
        ));
    }

    #[test]
    fn load_reports_malformed_json_as_serde_error() {
        let path = temp_path("malformed");
        std::fs::write(&path, "{").expect("fichier temporaire");

        let result = load(&path);
        let _ = std::fs::remove_file(&path);

        assert!(matches!(result, Err(GameError::Serde(_))));
    }
}
