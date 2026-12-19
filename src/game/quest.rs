//! Quêtes, objectifs et progression par événements.
//!
//! // CONCEPT: les objectifs référencent des identifiants (`LocationId`,
//! `NpcId`, `EnemyKind`) plutôt que des emprunts vers `World` : pas de
//! lifetimes dans l'état du jeu ni dans la sauvegarde.
//! // WHY: `QuestLog` ne connaît pas `Player` ; `notify` retourne les
//! récompenses à appliquer, ce qui garde les quêtes testables seules.
//! // ALTERNATIVE: stocker `&'world Location` dans les objectifs ; plus
//! direct, mais impose des lifetimes à tout le jeu et complique le JSON.
//! // WARNING: un objectif déjà complété ne doit plus être modifié : sans
//! ce garde-fou, un compteur `Collect` pourrait dépasser `required`.
//! // EXERCICE: ajouter un objectif `Visit { location: LocationId(6) }` à la
//! quête principale et vérifier `progress_ratio` après chaque événement.
//! // RUST BOOK: ch. 6 (Enums and Pattern Matching), ch. 10.2 (Traits) et
//! ch. 15.1 (`Box<dyn Trait>` et `PhantomData`).

use crate::errors::QuestError;
use crate::game::entity::{EnemyKind, NpcId};
use crate::game::world::LocationId;
use crate::items::MOON_HERB_NAME;
use crate::traits::ItemBlueprint;

/// Identifiant stable d'une quête (1 = principale, 2 = secondaire).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct QuestId(
    /// Valeur numérique de l'identifiant.
    pub u32,
);

/// Cycle de vie d'une quête.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum QuestState {
    /// Quête connue mais pas encore proposée au joueur.
    NotStarted,
    /// Quête active : ses objectifs reçoivent les événements.
    InProgress,
    /// Tous les objectifs sont complétés et les récompenses sont dues.
    Completed,
}

/// Récompenses attribuées quand une quête passe à `Completed`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestRewards {
    /// XP gagnée à la remise de la quête.
    pub xp: u32,
    /// Objets ajoutés au sac (sous forme de blueprints sérialisables).
    pub items: Vec<ItemBlueprint>,
}

/// Définition complète d'une quête et de ses objectifs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quest {
    /// Identifiant stable de la quête.
    pub id: QuestId,
    /// Titre affiché.
    pub title: String,
    /// Texte introductif.
    pub description: String,
    /// Objectifs ordonnés.
    pub objectives: Vec<Objective>,
    /// État courant de la quête.
    pub state: QuestState,
    /// Récompenses de fin de quête.
    pub rewards: QuestRewards,
}

/// Objectif unitaire d'une quête.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Objective {
    /// Texte affiché de l'objectif.
    pub description: String,
    /// Condition à remplir.
    pub target: ObjectiveTarget,
    /// Vrai si l'objectif est validé.
    pub completed: bool,
}

/// Condition de validation d'un objectif.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObjectiveTarget {
    /// Tuer `required` ennemis du type `kind`.
    Kill {
        /// Type d'ennemi à tuer.
        kind: EnemyKind,
        /// Nombre total demandé.
        required: u32,
        /// Nombre déjà accompli.
        current: u32,
    },
    /// Ramasser `required` exemplaires de l'objet `item_name`.
    Collect {
        /// Nom exact de l'objet à ramasser.
        item_name: String,
        /// Nombre total demandé.
        required: u32,
        /// Nombre déjà accompli.
        current: u32,
    },
    /// Se rendre dans un lieu identifié.
    Visit {
        /// Lieu à visiter.
        location: LocationId,
    },
    /// Parler à un PNJ identifié.
    TalkTo {
        /// PNJ à aborder.
        npc: NpcId,
    },
}

/// Événement de jeu envoyé au journal de quêtes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameEvent {
    /// Un ennemi d'un type donné a été vaincu.
    EnemyKilled(EnemyKind),
    /// Un objet portant ce nom a été ajouté au sac.
    ItemGained(String),
    /// Le joueur est entré dans ce lieu.
    LocationVisited(LocationId),
    /// Le joueur a parlé à ce PNJ.
    NpcTalked(NpcId),
}

/// Résultat d'un `notify` : messages à afficher + récompenses à appliquer
/// pour les quêtes qui viennent de passer à `Completed`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct QuestUpdate {
    /// Messages de progression ou de fin de quête.
    pub messages: Vec<String>,
    /// Récompenses des quêtes terminées par cet événement.
    pub rewards: Vec<QuestRewards>,
}

/// Journal des quêtes connues et actives.
pub struct QuestLog {
    quests: Vec<Quest>,
}

impl QuestLog {
    /// Crée un journal vide.
    pub fn new() -> Self {
        Self { quests: Vec::new() }
    }

    /// Remplace le journal par des quêtes restaurées depuis une sauvegarde
    /// (préserve `state` et les objectifs ; ne repasse pas par `start`).
    pub fn from_quests(quests: Vec<Quest>) -> Self {
        Self { quests }
    }

    /// Toutes les quêtes du journal (quel que soit leur état).
    pub fn all(&self) -> &[Quest] {
        &self.quests
    }

    /// Ajoute une quête (état `InProgress`). Si elle existe déjà :
    /// `Ok(())` si elle est encore active, `Err(AlreadyCompleted)` si terminée.
    pub fn start(&mut self, mut quest: Quest) -> Result<(), QuestError> {
        if let Some(existing) = self.quests.iter().find(|q| q.id == quest.id) {
            if existing.state == QuestState::Completed {
                return Err(QuestError::AlreadyCompleted);
            }
            return Ok(());
        }
        quest.state = QuestState::InProgress;
        self.quests.push(quest);
        Ok(())
    }

    /// Recherche une quête par identifiant.
    pub fn find(&self, id: QuestId) -> Result<&Quest, QuestError> {
        self.quests
            .iter()
            .find(|quest| quest.id == id)
            .ok_or(QuestError::Unknown(id.0))
    }

    /// Itère sur les quêtes en cours.
    pub fn active(&self) -> impl Iterator<Item = &Quest> {
        self.quests
            .iter()
            .filter(|q| q.state == QuestState::InProgress)
    }

    /// Nombre de quêtes terminées.
    pub fn completed_count(&self) -> usize {
        self.quests
            .iter()
            .filter(|q| q.state == QuestState::Completed)
            .count()
    }

    /// Applique un événement à toutes les quêtes actives.
    ///
    /// WHY: retourner un `QuestUpdate` évite que `QuestLog` ne connaisse
    /// `Player` ; `Game` applique XP et objets, et détecte la fin du jeu.
    pub fn notify(&mut self, event: &GameEvent) -> QuestUpdate {
        let mut update = QuestUpdate::default();
        for quest in &mut self.quests {
            if quest.state != QuestState::InProgress {
                continue;
            }
            let mut touched = false;
            for objective in &mut quest.objectives {
                if objective.apply(event) {
                    touched = true;
                    update.messages.push(format!(
                        "{} — {} (objectif {})",
                        quest.title,
                        objective.description,
                        if objective.completed {
                            "terminé"
                        } else {
                            "en cours"
                        }
                    ));
                }
            }
            let all_done = !quest.objectives.is_empty()
                && quest.objectives.iter().all(|objective| objective.completed);
            if touched && all_done {
                quest.state = QuestState::Completed;
                update
                    .messages
                    .push(format!("Quête terminée : {}", quest.title));
                update.rewards.push(quest.rewards.clone());
            }
        }
        update
    }
}

impl Default for QuestLog {
    fn default() -> Self {
        Self::new()
    }
}

impl Quest {
    /// « La Lame de l'Aube » (id 1) : parler à l'Ancien, récolter 3 herbes,
    /// vaincre le Dragon de cendre.
    pub fn main_quest() -> Self {
        Self {
            id: QuestId(1),
            title: "La Lame de l'Aube".into(),
            description: "L'Ancien craint que les ténèbres du Donjon ne se répandent.".into(),
            objectives: vec![
                Objective {
                    description: "Parler à l'Ancien du village".into(),
                    target: ObjectiveTarget::TalkTo { npc: NpcId(1) },
                    completed: false,
                },
                Objective {
                    description: "Récolter 3 Herbes de lune".into(),
                    target: ObjectiveTarget::Collect {
                        item_name: MOON_HERB_NAME.into(),
                        required: 3,
                        current: 0,
                    },
                    completed: false,
                },
                Objective {
                    description: "Vaincre le Dragon de cendre".into(),
                    target: ObjectiveTarget::Kill {
                        kind: EnemyKind::Dragon,
                        required: 1,
                        current: 0,
                    },
                    completed: false,
                },
            ],
            state: QuestState::NotStarted,
            rewards: QuestRewards {
                xp: 250,
                items: vec![ItemBlueprint::Weapon {
                    name: "Lame de l'Aube".into(),
                    attack: 18,
                    speed: 0,
                }],
            },
        }
    }

    /// « Nuisance gobeline » (id 2) : tuer 5 gobelins.
    pub fn goblin_side_quest() -> Self {
        Self {
            id: QuestId(2),
            title: "Nuisance gobeline".into(),
            description: "Les gobelins de la Forêt harcèlent le village.".into(),
            objectives: vec![Objective {
                description: "Tuer 5 gobelins".into(),
                target: ObjectiveTarget::Kill {
                    kind: EnemyKind::Goblin,
                    required: 5,
                    current: 0,
                },
                completed: false,
            }],
            state: QuestState::NotStarted,
            rewards: QuestRewards {
                xp: 80,
                items: vec![ItemBlueprint::Weapon {
                    name: "Arc court".into(),
                    attack: 8,
                    speed: 2,
                }],
            },
        }
    }

    /// Reconstruction par identifiant (utilisée par la sauvegarde).
    pub fn from_id(id: QuestId) -> Option<Self> {
        match id {
            QuestId(1) => Some(Self::main_quest()),
            QuestId(2) => Some(Self::goblin_side_quest()),
            _ => None,
        }
    }

    /// Proportion d'avancement dans [0.0, 1.0] : moyenne des fractions
    /// `current / required` des objectifs (un objectif Visit/TalkTo vaut
    /// 1.0 s'il est complété, 0.0 sinon). Ex. : 3 gobelins sur 5 → 0.60.
    pub fn progress_ratio(&self) -> f64 {
        if self.objectives.is_empty() {
            return 1.0;
        }
        let total: f64 = self
            .objectives
            .iter()
            .map(Objective::progress_fraction)
            .sum();
        total / self.objectives.len() as f64
    }
}

impl Objective {
    /// Fraction de progression de l'objectif (cf. `Quest::progress_ratio`).
    pub fn progress_fraction(&self) -> f64 {
        match &self.target {
            ObjectiveTarget::Kill {
                required, current, ..
            }
            | ObjectiveTarget::Collect {
                required, current, ..
            } => {
                if *required == 0 {
                    1.0
                } else {
                    (*current as f64 / *required as f64).min(1.0)
                }
            }
            ObjectiveTarget::Visit { .. } | ObjectiveTarget::TalkTo { .. } => {
                if self.completed {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }

    /// Retourne `true` si l'événement a fait progresser l'objectif.
    /// Un objectif déjà complété n'est plus mis à jour.
    fn apply(&mut self, event: &GameEvent) -> bool {
        if self.completed {
            return false;
        }
        match (&mut self.target, event) {
            (
                ObjectiveTarget::Kill {
                    kind,
                    required,
                    current,
                },
                GameEvent::EnemyKilled(killed),
            ) if *kind == *killed => {
                *current = (*current + 1).min(*required);
                self.completed = *current >= *required;
                true
            }
            (
                ObjectiveTarget::Collect {
                    item_name,
                    required,
                    current,
                },
                GameEvent::ItemGained(name),
            ) if item_name.as_str() == name.as_str() => {
                *current = (*current + 1).min(*required);
                self.completed = *current >= *required;
                true
            }
            (ObjectiveTarget::Visit { location }, GameEvent::LocationVisited(visited))
                if *location == *visited =>
            {
                self.completed = true;
                true
            }
            (ObjectiveTarget::TalkTo { npc }, GameEvent::NpcTalked(talked)) if *npc == *talked => {
                self.completed = true;
                true
            }
            _ => false,
        }
    }
}

// ALTERNATIVE: un trait `Condition` avec `Box<dyn Condition>` par objectif ;
// inutile ici car les variantes sont fermées et sérialisables simplement.
// WARNING: `Collect` compte les événements `ItemGained` (ramassages), pas
// le contenu actuel du sac : consommer l'herbe ne fait pas régresser.
// EXERCICE: ajouter une quête « Explorateur » avec trois objectifs `Visit`
// et vérifier que la moyenne `progress_ratio` atteint 1.0 seulement à la fin.
// RUST BOOK: ch. 6.3 (Concise Control Flow with if let) et ch. 9.2 (Errors).

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::QuestError;
    use crate::items::CRYPT_KEY_NAME;

    fn kill_goblin(log: &mut QuestLog) -> QuestUpdate {
        log.notify(&GameEvent::EnemyKilled(EnemyKind::Goblin))
    }

    fn current(objective: &Objective) -> u32 {
        match objective.target {
            ObjectiveTarget::Kill { current, .. } | ObjectiveTarget::Collect { current, .. } => {
                current
            }
            ObjectiveTarget::Visit { .. } | ObjectiveTarget::TalkTo { .. } => 0,
        }
    }

    #[test]
    fn goblin_quest_reaches_sixty_percent_after_three_kills() {
        let mut log = QuestLog::new();
        log.start(Quest::goblin_side_quest())
            .expect("premier démarrage");
        let quest_id = QuestId(2);

        for _ in 0..3 {
            let update = kill_goblin(&mut log);
            assert!(!update.messages.is_empty());
            assert!(update.rewards.is_empty());
        }
        let quest = log.find(quest_id).expect("quête présente");
        assert_eq!(quest.state, QuestState::InProgress);
        assert!((quest.progress_ratio() - 0.60).abs() < 1e-9);
        assert_eq!(current(&quest.objectives[0]), 3);
        assert!(!quest.objectives[0].completed);
    }

    #[test]
    fn goblin_quest_completes_once_and_rewards_arc_court() {
        let mut log = QuestLog::new();
        log.start(Quest::goblin_side_quest()).unwrap();
        for _ in 0..4 {
            assert!(kill_goblin(&mut log).rewards.is_empty());
        }
        let update = kill_goblin(&mut log);
        assert!(update.messages.iter().any(|m| m.contains("Quête terminée")));
        assert_eq!(update.rewards.len(), 1);
        assert_eq!(update.rewards[0].xp, 80);
        assert_eq!(
            update.rewards[0].items,
            vec![ItemBlueprint::Weapon {
                name: "Arc court".into(),
                attack: 8,
                speed: 2,
            }]
        );

        let quest = log.find(QuestId(2)).unwrap();
        assert_eq!(quest.state, QuestState::Completed);
        assert_eq!(current(&quest.objectives[0]), 5);
        assert_eq!(quest.progress_ratio(), 1.0);
        assert_eq!(log.completed_count(), 1);

        let extra = kill_goblin(&mut log);
        assert!(extra.messages.is_empty());
        assert!(extra.rewards.is_empty());
    }

    #[test]
    fn main_quest_tracks_talk_collect_and_dragon_objectives() {
        let mut log = QuestLog::new();
        log.start(Quest::main_quest()).unwrap();

        let update = log.notify(&GameEvent::NpcTalked(NpcId(1)));
        assert_eq!(update.messages.len(), 1);
        assert!(update.messages[0].contains("Parler à l'Ancien"));
        assert!(update.rewards.is_empty());
        assert!((log.find(QuestId(1)).unwrap().progress_ratio() - 1.0 / 3.0).abs() < 1e-9);

        for count in 1..=3 {
            let update = log.notify(&GameEvent::ItemGained(MOON_HERB_NAME.into()));
            assert_eq!(update.messages.len(), 1);
            if count == 3 {
                assert!(update.messages[0].contains("terminé"));
            }
            assert!(update.rewards.is_empty());
        }
        let ratio = log.find(QuestId(1)).unwrap().progress_ratio();
        assert!((ratio - 2.0 / 3.0).abs() < 1e-9);

        let update = log.notify(&GameEvent::EnemyKilled(EnemyKind::Dragon));
        assert!(update.messages.iter().any(|m| m.contains("Quête terminée")));
        assert_eq!(update.rewards.len(), 1);
        assert_eq!(update.rewards[0].xp, 250);
        assert_eq!(
            update.rewards[0].items,
            vec![ItemBlueprint::Weapon {
                name: "Lame de l'Aube".into(),
                attack: 18,
                speed: 0,
            }]
        );
        assert_eq!(log.find(QuestId(1)).unwrap().state, QuestState::Completed);
        assert_eq!(log.find(QuestId(1)).unwrap().progress_ratio(), 1.0);
    }

    #[test]
    fn collect_counts_pickups_only_and_caps_at_required() {
        let mut log = QuestLog::new();
        log.start(Quest::main_quest()).unwrap();
        for _ in 0..8 {
            log.notify(&GameEvent::ItemGained(MOON_HERB_NAME.into()));
        }
        let quest = log.find(QuestId(1)).unwrap();
        let ObjectiveTarget::Collect { current, .. } = &quest.objectives[1].target else {
            panic!("objectif Collect attendu");
        };
        assert_eq!(*current, 3);
        assert!(quest.objectives[1].completed);
    }

    #[test]
    fn events_for_other_targets_are_ignored() {
        let mut log = QuestLog::new();
        log.start(Quest::goblin_side_quest()).unwrap();
        let update = log.notify(&GameEvent::EnemyKilled(EnemyKind::Wolf));
        assert!(update.messages.is_empty());
        let update = log.notify(&GameEvent::ItemGained(CRYPT_KEY_NAME.into()));
        assert!(update.messages.is_empty());
        assert_eq!(current(&log.find(QuestId(2)).unwrap().objectives[0]), 0);
    }

    #[test]
    fn start_keeps_progress_and_rejects_completed_quest() {
        let mut log = QuestLog::new();
        log.start(Quest::goblin_side_quest()).unwrap();
        kill_goblin(&mut log);
        kill_goblin(&mut log);
        assert!(log.start(Quest::goblin_side_quest()).is_ok());
        assert_eq!(log.all().len(), 1);
        assert_eq!(current(&log.find(QuestId(2)).unwrap().objectives[0]), 2);

        for _ in 0..3 {
            kill_goblin(&mut log);
        }
        let result = log.start(Quest::goblin_side_quest());
        assert!(matches!(result, Err(QuestError::AlreadyCompleted)));
    }

    #[test]
    fn unknown_quest_is_reported() {
        let log = QuestLog::new();
        assert!(matches!(
            log.find(QuestId(99)),
            Err(QuestError::Unknown(99))
        ));
        assert_eq!(log.active().count(), 0);
        assert_eq!(log.completed_count(), 0);
    }

    #[test]
    fn from_quests_preserves_state_and_objectives() {
        let mut quest = Quest::goblin_side_quest();
        quest.state = QuestState::InProgress;
        quest.objectives[0].target = ObjectiveTarget::Kill {
            kind: EnemyKind::Goblin,
            required: 5,
            current: 2,
        };
        let mut log = QuestLog::from_quests(vec![quest]);

        let restored = log.find(QuestId(2)).unwrap();
        assert_eq!(restored.state, QuestState::InProgress);
        assert_eq!(restored.progress_ratio(), 0.4);
        let update = kill_goblin(&mut log);
        assert_eq!(update.rewards.len(), 0);
        assert_eq!(current(&log.find(QuestId(2)).unwrap().objectives[0]), 3);
    }

    #[test]
    fn visit_and_talk_objectives_use_completion_flag() {
        let mut visit = Objective {
            description: "Visiter la Forêt".into(),
            target: ObjectiveTarget::Visit {
                location: LocationId(2),
            },
            completed: false,
        };
        assert_eq!(visit.progress_fraction(), 0.0);
        visit.completed = true;
        assert_eq!(visit.progress_fraction(), 1.0);

        let talk = Objective {
            description: "Parler".into(),
            target: ObjectiveTarget::TalkTo { npc: NpcId(1) },
            completed: false,
        };
        assert_eq!(talk.progress_fraction(), 0.0);
    }

    #[test]
    fn zero_required_and_empty_quest_ratios_are_safe() {
        let objective = Objective {
            description: "Déjà fait".into(),
            target: ObjectiveTarget::Kill {
                kind: EnemyKind::Wolf,
                required: 0,
                current: 0,
            },
            completed: false,
        };
        assert_eq!(objective.progress_fraction(), 1.0);

        let quest = Quest {
            id: QuestId(9),
            title: "Vide".into(),
            description: "Sans objectif".into(),
            objectives: vec![],
            state: QuestState::InProgress,
            rewards: QuestRewards {
                xp: 0,
                items: vec![],
            },
        };
        assert_eq!(quest.progress_ratio(), 1.0);
    }

    #[test]
    fn visit_and_talk_events_complete_matching_objectives() {
        let quest = Quest {
            id: QuestId(7),
            title: "Explorateur".into(),
            description: "Découvrir la route".into(),
            objectives: vec![
                Objective {
                    description: "Visiter les Ruines".into(),
                    target: ObjectiveTarget::Visit {
                        location: LocationId(4),
                    },
                    completed: false,
                },
                Objective {
                    description: "Parler à l'Ancien".into(),
                    target: ObjectiveTarget::TalkTo { npc: NpcId(1) },
                    completed: false,
                },
            ],
            state: QuestState::NotStarted,
            rewards: QuestRewards {
                xp: 10,
                items: vec![],
            },
        };
        let mut log = QuestLog::new();
        log.start(quest).unwrap();

        let update = log.notify(&GameEvent::LocationVisited(LocationId(2)));
        assert!(update.messages.is_empty());
        assert_eq!(log.find(QuestId(7)).unwrap().progress_ratio(), 0.0);

        let update = log.notify(&GameEvent::LocationVisited(LocationId(4)));
        assert_eq!(update.messages.len(), 1);
        assert!(update.rewards.is_empty());
        assert_eq!(log.find(QuestId(7)).unwrap().progress_ratio(), 0.5);

        let update = log.notify(&GameEvent::NpcTalked(NpcId(1)));
        assert_eq!(update.rewards.len(), 1);
        assert_eq!(update.rewards[0].xp, 10);
        assert_eq!(log.find(QuestId(7)).unwrap().state, QuestState::Completed);
    }

    #[test]
    fn from_id_maps_known_quests_only() {
        assert_eq!(Quest::from_id(QuestId(1)), Some(Quest::main_quest()));
        assert_eq!(Quest::from_id(QuestId(2)), Some(Quest::goblin_side_quest()));
        assert_eq!(Quest::from_id(QuestId(3)), None);
        assert_eq!(QuestLog::default().all().len(), 0);
    }
}
