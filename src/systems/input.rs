//! Parsing des commandes utilisateur.
//!
//! // CONCEPT: `Command` est un enum fermé ; `parse` transforme une ligne de
//! texte en variante typée, et `FromStr` implémente un trait standard pour
//! `Direction` et `EquipmentSlot`.
//! // WHY: isoler la saisie dans un système sans I/O permet de tester toutes
//! les commandes et les erreurs de syntaxe sans terminal.
//! // ALTERNATIVE: `clap` ou une grammaire dédiée ; plus riche mais inutile
//! pour une poignée de mots-clés français.
//! // WARNING: les index sont 0-based ; `parse("")` renvoie `ParseError::Empty`
//! et jamais un `Command` vide. Les erreurs de saisie ne terminent pas le jeu.
//! // EXERCICE: ajouter l'alias « examiner » pour `Look` et un test de casse.
//! // RUST BOOK: ch. 6.1 (Enums), ch. 7.3 (Paths) et ch. 9.2 (Recoverable Errors).

use std::str::FromStr;

use crate::errors::ParseError;
use crate::game::world::Direction;
use crate::traits::EquipmentSlot;

/// Commandes interprétées depuis l'entrée utilisateur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Décrit le lieu courant.
    Look,
    /// Affiche la fiche détaillée du personnage.
    Status,
    /// Affiche le sac et l'équipement.
    Inventory,
    /// Affiche le journal de quêtes.
    Quest,
    /// Se déplace dans une direction.
    Go(Direction),
    /// Attaque l'ennemi à l'index 0-based.
    Attack(usize),
    /// Utilise le consommable à l'index 0-based du sac.
    Use(usize),
    /// Équipe l'objet à l'index 0-based du sac.
    Equip(usize),
    /// Déséquipe l'emplacement indiqué.
    Unequip(EquipmentSlot),
    /// Lance l'attaque spéciale de classe (en combat).
    Special,
    /// Tente de fuir le combat.
    Flee,
    /// Parle au PNJ nommé (nom fourni en argument).
    Talk(String),
    /// Affiche la liste des commandes.
    Help,
    /// Demande une sauvegarde de la partie.
    Save,
    /// Quitte la boucle de jeu.
    Quit,
}

/// Normalise une saisie : minuscules, accents courants retirés, `œ` → `oe`.
fn normalize(input: &str) -> String {
    let lowered = input.trim().to_lowercase().replace('œ', "oe");
    lowered
        .chars()
        .map(|character| match character {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ÿ' => 'y',
            other => other,
        })
        .collect()
}

/// Refuse un argument inattendu pour une commande sans paramètre.
fn ensure_no_argument(rest: Option<&str>) -> std::result::Result<(), ParseError> {
    match rest {
        Some(extra) => Err(ParseError::InvalidArgument(extra.to_string())),
        None => Ok(()),
    }
}

/// Parse un index 0-based non négatif.
fn parse_index(argument: Option<&str>) -> std::result::Result<usize, ParseError> {
    let argument = argument.ok_or(ParseError::MissingArgument)?;
    argument
        .parse::<usize>()
        .map_err(|_| ParseError::InvalidArgument(argument.to_string()))
}

/// Parse une ligne de commande. Espaces ignorés ; casse et accents
/// normalisés (ex. « Équiper » = « equiper »).
pub fn parse(raw: &str) -> std::result::Result<Command, ParseError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }
    let mut parts = trimmed.splitn(2, char::is_whitespace);
    let verb_raw = parts.next().unwrap_or(trimmed);
    let rest = parts.next().map(str::trim).filter(|arg| !arg.is_empty());
    let verb = normalize(verb_raw);

    match verb.as_str() {
        "look" | "regarder" => {
            ensure_no_argument(rest)?;
            Ok(Command::Look)
        }
        "status" | "statut" => {
            ensure_no_argument(rest)?;
            Ok(Command::Status)
        }
        "inventory" | "inventaire" => {
            ensure_no_argument(rest)?;
            Ok(Command::Inventory)
        }
        "quest" | "quetes" => {
            ensure_no_argument(rest)?;
            Ok(Command::Quest)
        }
        "go" | "aller" => {
            let argument = rest.ok_or(ParseError::MissingArgument)?;
            let direction = Direction::from_str(&normalize(argument))?;
            Ok(Command::Go(direction))
        }
        "nord" | "n" | "sud" | "s" | "est" | "e" | "ouest" | "o" => {
            ensure_no_argument(rest)?;
            let direction = Direction::from_str(&verb)?;
            Ok(Command::Go(direction))
        }
        "attack" | "attaque" | "attaquer" => Ok(Command::Attack(parse_index(rest)?)),
        "special" | "speciale" => {
            ensure_no_argument(rest)?;
            Ok(Command::Special)
        }
        "use" | "utiliser" => Ok(Command::Use(parse_index(rest)?)),
        "equip" | "equiper" => Ok(Command::Equip(parse_index(rest)?)),
        "unequip" | "desequiper" => {
            let argument = rest.ok_or(ParseError::MissingArgument)?;
            let slot = EquipmentSlot::from_str(&normalize(argument))?;
            Ok(Command::Unequip(slot))
        }
        "talk" | "parler" => {
            let argument = rest.ok_or(ParseError::MissingArgument)?;
            Ok(Command::Talk(normalize(argument)))
        }
        "flee" | "fuir" => {
            ensure_no_argument(rest)?;
            Ok(Command::Flee)
        }
        "help" | "aide" | "?" => {
            ensure_no_argument(rest)?;
            Ok(Command::Help)
        }
        "save" | "sauver" | "sauvegarder" => {
            ensure_no_argument(rest)?;
            Ok(Command::Save)
        }
        "quit" | "quitter" => {
            ensure_no_argument(rest)?;
            Ok(Command::Quit)
        }
        other => Err(ParseError::Unknown(other.to_string())),
    }
}

impl FromStr for Direction {
    type Err = ParseError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match normalize(s).as_str() {
            "nord" | "n" => Ok(Direction::North),
            "sud" | "s" => Ok(Direction::South),
            "est" | "e" => Ok(Direction::East),
            "ouest" | "o" => Ok(Direction::West),
            other => Err(ParseError::InvalidArgument(other.to_string())),
        }
    }
}

impl FromStr for EquipmentSlot {
    type Err = ParseError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match normalize(s).as_str() {
            "mainhand" | "main" | "arme" => Ok(EquipmentSlot::MainHand),
            "offhand" | "off" => Ok(EquipmentSlot::OffHand),
            "head" | "tete" => Ok(EquipmentSlot::Head),
            "chest" | "torse" => Ok(EquipmentSlot::Chest),
            "feet" | "pieds" => Ok(EquipmentSlot::Feet),
            "amulet" | "amulette" => Ok(EquipmentSlot::Amulet),
            other => Err(ParseError::InvalidArgument(other.to_string())),
        }
    }
}

// ALTERNATIVE: un `match` direct qui accepte aussi les accents sans
// normalisation ; plus long et propice aux oublis entre « équiper » et « equiper ».
// WARNING: ne pas utiliser l'alias `errors::Result<T>` ici : `parse` renvoie
// deux paramètres (`Result<Command, ParseError>`) et l'alias masquerait l'erreur.
// EXERCICE: ajouter « nord-est » comme combinaison de deux déplacements et
// réfléchir à la gestion d'une direction supplémentaire dans `Direction`.
// RUST BOOK: ch. 9.2 (Recoverable Errors) et ch. 10.2 (Traits / FromStr).

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_is_rejected() {
        assert!(matches!(parse(""), Err(ParseError::Empty)));
        assert!(matches!(parse("   \t  "), Err(ParseError::Empty)));
    }

    #[test]
    fn simple_and_localized_keywords_are_recognized() {
        let cases = [
            ("look", Command::Look),
            ("regarder", Command::Look),
            ("status", Command::Status),
            ("statut", Command::Status),
            ("inventory", Command::Inventory),
            ("inventaire", Command::Inventory),
            ("quest", Command::Quest),
            ("quêtes", Command::Quest),
            ("quetes", Command::Quest),
            ("special", Command::Special),
            ("spéciale", Command::Special),
            ("speciale", Command::Special),
            ("flee", Command::Flee),
            ("fuir", Command::Flee),
            ("help", Command::Help),
            ("aide", Command::Help),
            ("save", Command::Save),
            ("sauver", Command::Save),
            ("quit", Command::Quit),
            ("quitter", Command::Quit),
        ];
        for (input, expected) in cases {
            assert_eq!(parse(input), Ok(expected), "entrée : {input}");
        }
    }

    #[test]
    fn whitespace_and_case_are_ignored() {
        assert_eq!(parse("  LOOK  "), Ok(Command::Look));
        assert_eq!(parse("\tQuIt\n"), Ok(Command::Quit));
        assert_eq!(parse("  go    NORD  "), Ok(Command::Go(Direction::North)));
    }

    #[test]
    fn accented_actions_are_normalized() {
        assert_eq!(parse("Équiper 2"), Ok(Command::Equip(2)));
        assert_eq!(parse("équiper 0"), Ok(Command::Equip(0)));
        assert_eq!(
            parse("Déséquiper Tête"),
            Ok(Command::Unequip(EquipmentSlot::Head))
        );
        assert_eq!(
            parse("desequiper torse"),
            Ok(Command::Unequip(EquipmentSlot::Chest))
        );
        assert_eq!(parse("Parler Ancien"), Ok(Command::Talk("ancien".into())));
    }

    #[test]
    fn directions_accept_go_and_bare_shortcuts() {
        assert_eq!(parse("go nord"), Ok(Command::Go(Direction::North)));
        assert_eq!(parse("nord"), Ok(Command::Go(Direction::North)));
        assert_eq!(parse("n"), Ok(Command::Go(Direction::North)));
        assert_eq!(parse("go sud"), Ok(Command::Go(Direction::South)));
        assert_eq!(parse("s"), Ok(Command::Go(Direction::South)));
        assert_eq!(parse("go est"), Ok(Command::Go(Direction::East)));
        assert_eq!(parse("e"), Ok(Command::Go(Direction::East)));
        assert_eq!(parse("go ouest"), Ok(Command::Go(Direction::West)));
        assert_eq!(parse("o"), Ok(Command::Go(Direction::West)));
    }

    #[test]
    fn numeric_arguments_are_zero_based_and_required() {
        assert_eq!(parse("attack 0"), Ok(Command::Attack(0)));
        assert_eq!(parse("attaque 12"), Ok(Command::Attack(12)));
        assert_eq!(parse("use 1"), Ok(Command::Use(1)));
        assert_eq!(parse("utiliser 3"), Ok(Command::Use(3)));
        assert_eq!(parse("equip 2"), Ok(Command::Equip(2)));
        assert_eq!(parse("attack"), Err(ParseError::MissingArgument));
        assert_eq!(parse("use"), Err(ParseError::MissingArgument));
        assert_eq!(parse("equip"), Err(ParseError::MissingArgument));
        assert_eq!(
            parse("attack abc"),
            Err(ParseError::InvalidArgument("abc".into()))
        );
        assert_eq!(
            parse("attack -1"),
            Err(ParseError::InvalidArgument("-1".into()))
        );
        assert_eq!(
            parse("use 1 2"),
            Err(ParseError::InvalidArgument("1 2".into()))
        );
    }

    #[test]
    fn talk_captures_the_rest_of_the_line() {
        assert_eq!(parse("talk ancien"), Ok(Command::Talk("ancien".into())));
        assert_eq!(
            parse("parler   Ancien   "),
            Ok(Command::Talk("ancien".into()))
        );
        assert_eq!(
            parse("talk Ancien du village"),
            Ok(Command::Talk("ancien du village".into()))
        );
        assert_eq!(parse("talk"), Err(ParseError::MissingArgument));
        assert_eq!(parse("talk    "), Err(ParseError::MissingArgument));
    }

    #[test]
    fn unequip_parses_every_slot_and_reports_errors() {
        assert_eq!(
            parse("unequip mainhand"),
            Ok(Command::Unequip(EquipmentSlot::MainHand))
        );
        assert_eq!(
            parse("unequip arme"),
            Ok(Command::Unequip(EquipmentSlot::MainHand))
        );
        assert_eq!(
            parse("unequip off"),
            Ok(Command::Unequip(EquipmentSlot::OffHand))
        );
        assert_eq!(
            parse("unequip head"),
            Ok(Command::Unequip(EquipmentSlot::Head))
        );
        assert_eq!(
            parse("unequip chest"),
            Ok(Command::Unequip(EquipmentSlot::Chest))
        );
        assert_eq!(
            parse("unequip pieds"),
            Ok(Command::Unequip(EquipmentSlot::Feet))
        );
        assert_eq!(
            parse("unequip amulette"),
            Ok(Command::Unequip(EquipmentSlot::Amulet))
        );
        assert_eq!(parse("unequip"), Err(ParseError::MissingArgument));
        assert_eq!(
            parse("unequip chapeau"),
            Err(ParseError::InvalidArgument("chapeau".into()))
        );
    }

    #[test]
    fn unknown_commands_and_invalid_directions_are_rejected() {
        assert_eq!(parse("danser"), Err(ParseError::Unknown("danser".into())));
        assert_eq!(parse("go"), Err(ParseError::MissingArgument));
        assert_eq!(
            parse("go nord-ouest"),
            Err(ParseError::InvalidArgument("nord-ouest".into()))
        );
        assert_eq!(
            parse("look maintenant"),
            Err(ParseError::InvalidArgument("maintenant".into()))
        );
    }

    #[test]
    fn from_str_works_directly_for_direction_and_slot() {
        assert_eq!("Nord".parse::<Direction>(), Ok(Direction::North));
        assert_eq!("ouest".parse::<Direction>(), Ok(Direction::West));
        assert!("haut".parse::<Direction>().is_err());
        assert_eq!("Tête".parse::<EquipmentSlot>(), Ok(EquipmentSlot::Head));
        assert_eq!(
            "MainHand".parse::<EquipmentSlot>(),
            Ok(EquipmentSlot::MainHand)
        );
        assert!("chapeau".parse::<EquipmentSlot>().is_err());
    }
}
