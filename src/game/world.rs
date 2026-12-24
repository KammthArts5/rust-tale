//! Carte du monde : lieux, sorties, PNJ, rencontres.
//!
//! // CONCEPT: `World` possède ses lieux et PNJ dans des `HashMap` indexés
//! par des identifiants newtype (`LocationId`, `NpcId`) ; les quêtes et la
//! sauvegarde ne manipulent que ces IDs.
//! // WHY: `location(&self, id) -> Option<&Location>` emprunte `World` pour
//! la durée de la référence rendue (règle d'élision), sans lifetime à gérer
//! dans l'état du jeu.
//! // ALTERNATIVE: des `&'world Location` dans les objectifs de quête ;
//! pédagogique (cf. `examples/05_lifetimes.rs`), mais alourdit tout le jeu.
//! // WARNING: le verrou Forêt → Ruines n'est PAS dans `World` (aucune
//! connaissance de l'inventaire) : c'est `Game` qui exige la Clé de la crypte.
//! // EXERCICE: ajouter une zone « Marais » (id 7) reliée aux Routes par
//! l'ouest et vérifier la symétrie aller-retour dans les tests.
//! // RUST BOOK: ch. 8.3 (Hash Maps) et ch. 10.3 (Lifetimes).

use std::collections::HashMap;
use std::fmt;

use crate::game::entity::{EnemyKind, Npc, NpcId};

/// Identifiant stable d'un lieu (Village = 1, …, Donjon = 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct LocationId(
    /// Valeur numérique de l'identifiant.
    pub u32,
);

/// Direction de déplacement entre deux lieux.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Vers le nord.
    North,
    /// Vers le sud.
    South,
    /// Vers l'est.
    East,
    /// Vers l'ouest.
    West,
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // WHY: les noms de variantes restent en anglais, l'affichage est français.
        f.write_str(match self {
            Direction::North => "nord",
            Direction::South => "sud",
            Direction::East => "est",
            Direction::West => "ouest",
        })
    }
}

/// Lieu explorable : description, sorties, rencontres et PNJ présents.
pub struct Location {
    /// Identifiant stable du lieu.
    pub id: LocationId,
    /// Nom affiché.
    pub name: String,
    /// Description textuelle.
    pub description: String,
    /// Sorties explicites `(direction, destination)`.
    pub exits: Vec<(Direction, LocationId)>,
    /// Pourcentage de chance de rencontre à chaque entrée (0 = zone sûre).
    pub encounter_chance: u32,
    /// Ennemis possibles pour les rencontres aléatoires (pas le boss).
    pub enemies: Vec<EnemyKind>,
    /// PNJ présents dans ce lieu.
    pub npcs: Vec<NpcId>,
}

/// Monde du jeu : lieu de départ, lieux et PNJ indexés par identifiant.
pub struct World {
    locations: HashMap<LocationId, Location>,
    npcs: HashMap<NpcId, Npc>,
    start: LocationId,
}

impl World {
    /// Construit les 6 zones (IDs 1..=6) et l'Ancien (Village, `NpcId(1)`)
    /// avec les sorties symétriques et les chances de rencontre du tableau §5.6.
    /// Aucun verrou ici : la Clé de la crypte est vérifiée par `Game`.
    pub fn starter() -> Self {
        let mut locations = HashMap::new();
        locations.insert(
            LocationId(1),
            Location {
                id: LocationId(1),
                name: "Village".into(),
                description:
                    "Un havre paisible où les voyageurs se reposent avant de partir à l'aventure."
                        .into(),
                exits: vec![
                    (Direction::East, LocationId(2)),
                    (Direction::South, LocationId(3)),
                ],
                encounter_chance: 0,
                enemies: vec![],
                npcs: vec![NpcId(1)],
            },
        );
        locations.insert(
            LocationId(2),
            Location {
                id: LocationId(2),
                name: "Forêt".into(),
                description: "Des bois sombres où rôdent gobelins et loups.".into(),
                exits: vec![
                    (Direction::West, LocationId(1)),
                    (Direction::East, LocationId(4)),
                ],
                encounter_chance: 40,
                enemies: vec![EnemyKind::Goblin, EnemyKind::Wolf],
                npcs: vec![],
            },
        );
        locations.insert(
            LocationId(3),
            Location {
                id: LocationId(3),
                name: "Routes".into(),
                description: "Des chemins poussiéreux fréquentés par les bandits.".into(),
                exits: vec![
                    (Direction::North, LocationId(1)),
                    (Direction::East, LocationId(5)),
                ],
                encounter_chance: 35,
                enemies: vec![EnemyKind::Bandit],
                npcs: vec![],
            },
        );
        locations.insert(
            LocationId(4),
            Location {
                id: LocationId(4),
                name: "Ruines".into(),
                description: "Les vestiges d'une cité antique, hantés par des squelettes.".into(),
                exits: vec![
                    (Direction::West, LocationId(2)),
                    (Direction::North, LocationId(6)),
                ],
                encounter_chance: 45,
                enemies: vec![EnemyKind::Skeleton],
                npcs: vec![],
            },
        );
        locations.insert(
            LocationId(5),
            Location {
                id: LocationId(5),
                name: "Cavernes".into(),
                description: "Des galeries profondes où rôdent ogres et squelettes.".into(),
                exits: vec![
                    (Direction::West, LocationId(3)),
                    (Direction::South, LocationId(6)),
                ],
                encounter_chance: 50,
                enemies: vec![EnemyKind::Ogre, EnemyKind::Skeleton],
                npcs: vec![],
            },
        );
        locations.insert(
            LocationId(6),
            Location {
                id: LocationId(6),
                name: "Donjon".into(),
                description: "Le repaire du Dragon de cendre, au cœur des ténèbres.".into(),
                exits: vec![
                    (Direction::South, LocationId(4)),
                    (Direction::North, LocationId(5)),
                ],
                encounter_chance: 0,
                enemies: vec![],
                npcs: vec![],
            },
        );

        let mut npcs = HashMap::new();
        npcs.insert(
            NpcId(1),
            Npc::new(
                NpcId(1),
                "Ancien",
                vec!["Les ténèbres montent du Donjon…".into()],
            ),
        );

        Self {
            locations,
            npcs,
            start: LocationId(1),
        }
    }

    /// Lieu de départ d'une nouvelle partie (le Village).
    pub fn start(&self) -> LocationId {
        self.start
    }

    /// Retourne le lieu correspondant à l'identifiant, s'il existe.
    pub fn location(&self, id: LocationId) -> Option<&Location> {
        self.locations.get(&id)
    }

    /// Destination d'une sortie depuis un lieu, si elle existe.
    pub fn exit_target(&self, from: LocationId, dir: Direction) -> Option<LocationId> {
        self.locations
            .get(&from)?
            .exits
            .iter()
            .find(|(direction, _)| *direction == dir)
            .map(|(_, target)| *target)
    }

    /// Description textuelle d'un lieu (nom, description, sorties, PNJ).
    pub fn describe(&self, id: LocationId) -> Option<String> {
        let location = self.location(id)?;
        let mut text = format!("{}\n{}\nSorties : ", location.name, location.description);
        if location.exits.is_empty() {
            text.push_str("aucune");
        } else {
            let exits: Vec<String> = location
                .exits
                .iter()
                .map(|(direction, target)| {
                    let target_name = self
                        .location(*target)
                        .map_or("lieu inconnu", |place| place.name.as_str());
                    format!("{direction} → {target_name}")
                })
                .collect();
            text.push_str(&exits.join(", "));
        }
        if !location.npcs.is_empty() {
            let names: Vec<&str> = location
                .npcs
                .iter()
                .map(|npc_id| {
                    self.npc(*npc_id)
                        .map_or("PNJ inconnu", |npc| npc.name.as_str())
                })
                .collect();
            text.push_str(&format!("\nPNJ : {}", names.join(", ")));
        }
        Some(text)
    }

    /// Retourne le PNJ correspondant à l'identifiant, s'il existe.
    pub fn npc(&self, id: NpcId) -> Option<&Npc> {
        self.npcs.get(&id)
    }

    /// Recherche un PNJ par nom (insensible à la casse ASCII).
    pub fn find_npc_by_name(&self, name: &str) -> Option<&Npc> {
        self.npcs
            .values()
            .find(|npc| npc.name.eq_ignore_ascii_case(name))
    }
}

// ALTERNATIVE: une grille `[Option<Location>; N]` indexée par `id.0` ; plus
// rapide, mais impose des trous et des conversions d'index à chaque accès.
// WARNING: `describe` ne doit pas révéler le verrou des Ruines ici : c'est
// une règle de `Game` (dépend de l'inventaire du joueur).
// EXERCICE: ajouter `World::neighbors(&self, id)` retournant un itérateur de
// `(Direction, &Location)` et tester la symétrie sur ce résultat.
// RUST BOOK: ch. 8.3 (Hash Maps) et ch. 10.3 (Lifetime Elision).

#[cfg(test)]
mod tests {
    use super::*;

    fn reverse(direction: Direction) -> Direction {
        match direction {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
            Direction::West => Direction::East,
        }
    }

    #[test]
    fn starter_matches_reference_table() {
        let world = World::starter();
        let cases = [
            (
                1,
                "Village",
                vec![(Direction::East, 2), (Direction::South, 3)],
                0,
                vec![],
                vec![NpcId(1)],
            ),
            (
                2,
                "Forêt",
                vec![(Direction::West, 1), (Direction::East, 4)],
                40,
                vec![EnemyKind::Goblin, EnemyKind::Wolf],
                vec![],
            ),
            (
                3,
                "Routes",
                vec![(Direction::North, 1), (Direction::East, 5)],
                35,
                vec![EnemyKind::Bandit],
                vec![],
            ),
            (
                4,
                "Ruines",
                vec![(Direction::West, 2), (Direction::North, 6)],
                45,
                vec![EnemyKind::Skeleton],
                vec![],
            ),
            (
                5,
                "Cavernes",
                vec![(Direction::West, 3), (Direction::South, 6)],
                50,
                vec![EnemyKind::Ogre, EnemyKind::Skeleton],
                vec![],
            ),
            (
                6,
                "Donjon",
                vec![(Direction::South, 4), (Direction::North, 5)],
                0,
                vec![],
                vec![],
            ),
        ];

        for (raw_id, name, exits, chance, enemies, npcs) in cases {
            let id = LocationId(raw_id);
            let location = world.location(id).expect("lieu de la table présent");
            assert_eq!(location.id, id);
            assert_eq!(location.name, name);
            let exits: Vec<(Direction, LocationId)> = exits
                .into_iter()
                .map(|(direction, target)| (direction, LocationId(target)))
                .collect();
            assert_eq!(location.exits, exits);
            assert_eq!(location.encounter_chance, chance);
            assert_eq!(location.enemies, enemies);
            assert_eq!(location.npcs, npcs);
            assert!(!location.description.is_empty());
        }
        assert_eq!(world.start(), LocationId(1));
    }

    #[test]
    fn every_exit_has_a_symmetric_return_and_valid_target() {
        let world = World::starter();
        let mut total_exits = 0;
        for raw_id in 1..=6 {
            let from = LocationId(raw_id);
            let location = world.location(from).unwrap();
            total_exits += location.exits.len();
            for &(direction, target) in &location.exits {
                let target_location = world.location(target).expect("cible existante");
                assert!(
                    target_location
                        .exits
                        .iter()
                        .any(|&(back, origin)| { origin == from && back == reverse(direction) }),
                    "sortie {direction} de {from:?} vers {target:?} sans retour"
                );
                assert_eq!(world.exit_target(from, direction), Some(target));
            }
        }
        assert_eq!(total_exits, 12);
    }

    #[test]
    fn exit_target_handles_missing_direction_and_unknown_location() {
        let world = World::starter();
        assert_eq!(world.exit_target(LocationId(1), Direction::North), None);
        assert_eq!(world.exit_target(LocationId(99), Direction::East), None);
        assert!(world.location(LocationId(0)).is_none());
        assert!(world.location(LocationId(7)).is_none());
    }

    #[test]
    fn cycle_path_crosses_all_six_zones() {
        let world = World::starter();
        let steps = [
            (1, Direction::East, 2),
            (2, Direction::East, 4),
            (4, Direction::North, 6),
            (6, Direction::North, 5),
            (5, Direction::West, 3),
            (3, Direction::North, 1),
        ];
        for (from, direction, expected) in steps {
            assert_eq!(
                world.exit_target(LocationId(from), direction),
                Some(LocationId(expected))
            );
        }
    }

    #[test]
    fn describe_lists_name_description_exits_and_npcs() {
        let world = World::starter();
        let village = world.describe(LocationId(1)).expect("Village décrit");
        assert!(village.contains("Village"));
        assert!(village.contains("havre paisible"));
        assert!(village.contains("est → Forêt"));
        assert!(village.contains("sud → Routes"));
        assert!(village.contains("PNJ : Ancien"));

        let forest = world.describe(LocationId(2)).unwrap();
        assert!(forest.contains("Forêt"));
        assert!(forest.contains("ouest → Village"));
        assert!(forest.contains("est → Ruines"));
        assert!(!forest.contains("PNJ :"));

        assert!(world.describe(LocationId(99)).is_none());
    }

    #[test]
    fn ancient_npc_is_found_by_id_and_case_insensitive_name() {
        let world = World::starter();
        let ancient = world.npc(NpcId(1)).expect("Ancien présent");
        assert_eq!(ancient.id, NpcId(1));
        assert_eq!(ancient.name, "Ancien");
        assert_eq!(ancient.dialogue, vec!["Les ténèbres montent du Donjon…"]);

        assert_eq!(
            world.find_npc_by_name("ancien").map(|npc| npc.id),
            Some(NpcId(1))
        );
        assert_eq!(
            world.find_npc_by_name("ANCIEN").map(|npc| npc.id),
            Some(NpcId(1))
        );
        assert!(world.find_npc_by_name("Marchand").is_none());
        assert!(world.npc(NpcId(2)).is_none());
    }

    #[test]
    fn directions_display_in_french() {
        assert_eq!(Direction::North.to_string(), "nord");
        assert_eq!(Direction::South.to_string(), "sud");
        assert_eq!(Direction::East.to_string(), "est");
        assert_eq!(Direction::West.to_string(), "ouest");
    }

    #[test]
    fn location_id_round_trips_through_json() {
        let json = serde_json::to_string(&LocationId(6)).unwrap();
        assert_eq!(json, "6");
        let restored: LocationId = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, LocationId(6));
    }
}
