//! Erreurs du jeu et alias `Result`.
//!
//! Toutes les erreurs métier vivent ici : les modules internes renvoient des
//! erreurs précises (`InventoryError`, `CombatError`, …), et `GameError` les
//! agrège pour la couche d'orchestration.
//!
//! // CONCEPT: un enum d'erreurs rend chaque cas explicite et filtrable avec
//! `match` ; `thiserror` génère `Display` et `Error`.
//! // WHY: `#[from]` fait le pont entre les modules et permet `?` sans
//! conversion manuelle.
//! // ALTERNATIVE: `anyhow::Error` simplifie les binaires jetables, mais
//! efface les types ; ici on veut des erreurs typées et pédagogiques.
//! // WARNING: ne jamais importer l'alias `Result<T>` dans un module qui
//! manipule un `Result<A, B>` à deux paramètres sans le qualifier.
//! // EXERCICE: ajouter un variant `Timeout` à `CombatError` et observer les
//! `match` exhaustifs à mettre à jour.
//! // RUST BOOK: ch. 9 (Error Handling).

use thiserror::Error;

/// Erreur agrégée du jeu — convertit automatiquement les erreurs internes.
#[derive(Debug, Error)]
pub enum GameError {
    /// Erreur survenue pendant un round ou une action de combat.
    #[error("combat : {0}")]
    Combat(#[from] CombatError),
    /// Erreur liée au sac ou à l'équipement du joueur.
    #[error("inventaire : {0}")]
    Inventory(#[from] InventoryError),
    /// Erreur liée au journal de quêtes.
    #[error("quête : {0}")]
    Quest(#[from] QuestError),
    /// Erreur de lecture ou d'écriture de sauvegarde.
    #[error("sauvegarde : {0}")]
    Save(#[from] SaveError),
    /// Erreur d'entrée/sortie (fichier, terminal, etc.).
    #[error("E/S : {0}")]
    Io(#[from] std::io::Error),
    /// Erreur de (dé)sérialisation JSON.
    #[error("json : {0}")]
    Serde(#[from] serde_json::Error),
}

/// Alias local : `Result<T>` = `Result<T, GameError>`.
///
/// WARNING: `Result<A, B>` (deux paramètres) ne doit pas être écrit dans un
/// module qui a importé cet alias ; utilisez `std::result::Result<A, B>`.
pub type Result<T> = std::result::Result<T, GameError>;

/// Erreur rencontrée lors de la résolution d'une action de combat.
#[derive(Debug, Error)]
pub enum CombatError {
    /// La cible désignée par son index est déjà morte.
    #[error("la cible est déjà morte")]
    TargetDead,
    /// L'attaquant n'est plus en état d'agir (PV à zéro).
    #[error("l'attaquant ne peut pas agir")]
    AttackerIncapacitated,
    /// Index de cible hors des ennemis du combat.
    #[error("cible invalide")]
    InvalidTarget,
    /// Action indisponible (spéciale en cooldown, combat terminé, etc.).
    #[error("action indisponible")]
    ActionUnavailable,
    /// L'objet choisi n'est pas utilisable en combat (inventaire, type).
    #[error("objet inutilisable : {0}")]
    Item(#[from] InventoryError),
}

/// Erreur d'opération sur l'inventaire.
#[derive(Debug, Error)]
pub enum InventoryError {
    /// Le sac a atteint sa capacité maximale.
    #[error("inventaire plein")]
    Full,
    /// Index d'objet hors du sac.
    #[error("index invalide")]
    InvalidIndex,
    /// L'objet ciblé n'est pas équipable.
    #[error("cet objet n'est pas équipable")]
    NotEquippable,
    /// Aucun objet n'est équipé dans cet emplacement.
    #[error("emplacement vide")]
    SlotEmpty,
    /// L'objet équipé ne correspond pas à l'emplacement demandé.
    #[error("l'objet ne correspond pas à cet emplacement")]
    SlotMismatch,
    /// L'objet n'a pas pu être utilisé comme consommable.
    #[error("utilisation impossible : {0}")]
    Use(#[from] UseError),
}

/// Erreur d'utilisation d'un consommable.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum UseError {
    /// L'objet ciblé n'est pas un consommable.
    #[error("cet objet n'est pas consommable")]
    NotConsumable,
    /// L'effet du consommable ne s'applique pas à cette cible.
    #[error("effet inapplicable à cette cible")]
    InvalidTarget,
}

/// Erreur de saisie utilisateur (imprimée par la boucle, jamais fatale).
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseError {
    /// La ligne ne contenait aucune commande.
    #[error("commande vide")]
    Empty,
    /// Le verbe saisi ne correspond à aucune commande connue.
    #[error("commande inconnue : {0}")]
    Unknown(String),
    /// La commande attend un argument qui manque.
    #[error("argument manquant")]
    MissingArgument,
    /// L'argument fourni est syntaxiquement invalide.
    #[error("argument invalide : {0}")]
    InvalidArgument(String),
}

/// Erreur d'opération sur les quêtes.
#[derive(Debug, Error)]
pub enum QuestError {
    /// L'identifiant de quête ne correspond à aucune quête connue.
    #[error("quête inconnue : id {0}")]
    Unknown(u32),
    /// La quête est déjà terminée et ne peut plus être (re)lancée.
    #[error("quête déjà terminée")]
    AlreadyCompleted,
}

/// Erreur de sauvegarde ou de chargement.
#[derive(Debug, Error)]
pub enum SaveError {
    /// Le fichier utilise une version de format plus récente que le jeu.
    #[error("version de sauvegarde non supportée : {0}")]
    UnsupportedVersion(u32),
    /// Le contenu du fichier est incohérent avec l'état du jeu.
    #[error("sauvegarde invalide : {0}")]
    InvalidData(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn propagate_inventory() -> Result<()> {
        let result: std::result::Result<(), InventoryError> = Err(InventoryError::Full);
        result?;
        Ok(())
    }

    fn propagate_save() -> Result<()> {
        let result: std::result::Result<(), SaveError> =
            Err(SaveError::InvalidData("lieu inconnu".into()));
        result?;
        Ok(())
    }

    fn propagate_use() -> std::result::Result<(), InventoryError> {
        let result: std::result::Result<(), UseError> = Err(UseError::NotConsumable);
        result?;
        Ok(())
    }

    #[test]
    fn inventory_error_display_is_french() {
        assert_eq!(InventoryError::Full.to_string(), "inventaire plein");
        assert_eq!(InventoryError::InvalidIndex.to_string(), "index invalide");
        assert_eq!(
            InventoryError::SlotMismatch.to_string(),
            "l'objet ne correspond pas à cet emplacement"
        );
    }

    #[test]
    fn use_error_display_and_conversion() {
        assert_eq!(
            UseError::NotConsumable.to_string(),
            "cet objet n'est pas consommable"
        );
        assert_eq!(
            UseError::InvalidTarget.to_string(),
            "effet inapplicable à cette cible"
        );
        let converted: InventoryError = UseError::NotConsumable.into();
        assert_eq!(
            converted.to_string(),
            "utilisation impossible : cet objet n'est pas consommable"
        );
    }

    #[test]
    fn parse_error_display_is_french() {
        assert_eq!(ParseError::Empty.to_string(), "commande vide");
        assert_eq!(
            ParseError::Unknown("danser".into()).to_string(),
            "commande inconnue : danser"
        );
        assert_eq!(ParseError::MissingArgument.to_string(), "argument manquant");
        assert_eq!(
            ParseError::InvalidArgument("nord-ouest".into()).to_string(),
            "argument invalide : nord-ouest"
        );
    }

    #[test]
    fn quest_and_save_error_display_is_french() {
        assert_eq!(
            QuestError::Unknown(42).to_string(),
            "quête inconnue : id 42"
        );
        assert_eq!(
            QuestError::AlreadyCompleted.to_string(),
            "quête déjà terminée"
        );
        assert_eq!(
            SaveError::UnsupportedVersion(2).to_string(),
            "version de sauvegarde non supportée : 2"
        );
        assert_eq!(
            SaveError::InvalidData("objet inconnu".into()).to_string(),
            "sauvegarde invalide : objet inconnu"
        );
    }

    #[test]
    fn question_mark_converts_inventory_error() {
        let error = propagate_inventory().unwrap_err();
        assert!(matches!(error, GameError::Inventory(InventoryError::Full)));
    }

    #[test]
    fn question_mark_converts_save_error() {
        let error = propagate_save().unwrap_err();
        assert!(matches!(error, GameError::Save(SaveError::InvalidData(_))));
    }

    #[test]
    fn question_mark_converts_use_error_to_inventory_error() {
        let error = propagate_use().unwrap_err();
        assert!(matches!(
            error,
            InventoryError::Use(UseError::NotConsumable)
        ));
    }

    #[test]
    fn game_error_prefixes_inner_error() {
        let error: GameError = InventoryError::Full.into();
        assert_eq!(error.to_string(), "inventaire : inventaire plein");
        assert_eq!(
            GameError::from(QuestError::Unknown(1)).to_string(),
            "quête : quête inconnue : id 1"
        );
    }
}
