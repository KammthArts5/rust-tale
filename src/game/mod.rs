//! Orchestration : état global et boucle de jeu.
//!
//! // CONCEPT: `Game` possède toutes les données (joueur, monde, quêtes,
//! combat éventuel) et reçoit l'I/O en paramètres génériques `impl BufRead` /
//! `impl Write` ; aucune référence n'est stockée dans l'état.
//! // WHY: l'injection d'I/O et du RNG rend la boucle testable sans terminal
//! ni hasard système, tout en gardant un seul propriétaire des données.
//! // ALTERNATIVE: des `Rc<RefCell<Player>>` partagés entre systèmes ; plus
//! souple en apparence, mais déplace les erreurs d'emprunt à l'exécution.
//! // WARNING: `handle` ne doit jamais paniquer sur une erreur de saisie ou
//! d'action ; seules les erreurs d'E/S, de sauvegarde ou de sérialisation
//! remontent via `Result`.
//! // EXERCICE: ajouter une commande `rest` au Village qui rend 20 PV une
//! seule fois par visite et vérifier qu'elle reste indisponible en combat.
//! // RUST BOOK: ch. 7 (Modules), ch. 9.2 (Recoverable Errors), ch. 10.1
//! (Generic Data Types) et ch. 18.2 (Trait Objects).

pub mod combat;
pub mod entity;
pub mod inventory;
pub mod quest;
pub mod world;

pub use self::quest::GameEvent;

use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use std::path::Path;

use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::errors::{InventoryError, QuestError, Result, SaveError};
use crate::game::combat::{Combat, CombatAction, CombatState};
use crate::game::entity::{CharacterClass, Enemy, EnemyKind, NpcId, Player};
use crate::game::inventory::{Inventory, MAX_INVENTORY_CAPACITY};
use crate::game::quest::{ObjectiveTarget, Quest, QuestId, QuestLog, QuestState};
use crate::game::world::{LocationId, World};
use crate::items::{CRYPT_KEY_NAME, InventoryItem, MOON_HERB_NAME, POTION_NAME};
use crate::systems::dice::Dice;
use crate::systems::input::{Command, parse};
use crate::systems::save::{self, ObjectiveSave, PlayerSave, QuestSave, SaveData};
use crate::traits::{BoxedEquippable, Combatant, Entity, EquipmentSlot, Item, ItemBlueprint};

/// Emplacements d'équipement affichés par la commande `inventory`.
const EQUIPMENT_SLOTS: [EquipmentSlot; 6] = [
    EquipmentSlot::MainHand,
    EquipmentSlot::OffHand,
    EquipmentSlot::Head,
    EquipmentSlot::Chest,
    EquipmentSlot::Feet,
    EquipmentSlot::Amulet,
];

/// Texte d'aide affiché par `help` / `aide`.
const HELP_TEXT: &str = "\
Commandes disponibles :
  look / regarder — décrire le lieu
  status / statut — fiche du personnage
  inventory / inventaire — sac et équipement
  quest / quetes — journal de quêtes
  go <direction> / <nord|sud|est|ouest> — se déplacer
  talk <nom> / parler <nom> — parler à un PNJ
  use <index> / utiliser <index> — utiliser un objet
  equip <index> / equiper <index> — équiper un objet
  unequip <slot> / desequiper <slot> — déséquiper un emplacement
  attack <index> / attaque <index> — attaquer (en combat)
  special / speciale — attaque spéciale (en combat)
  flee / fuir — fuir le combat
  help / aide — afficher cette aide
  save / sauver — sauvegarder la partie
  quit / quitter — quitter le jeu";

/// État complet d'une partie et boucle de jeu.
pub struct Game {
    player: Player,
    world: World,
    quests: QuestLog,
    current_location: LocationId,
    /// Vrai après la victoire contre le Dragon (persisté dans `SaveData`).
    boss_defeated: bool,
    combat: Option<Combat>,
    dice: Dice<StdRng>,
    running: bool,
}

impl Game {
    /// Partie neuve : « Aria » guerrière niveau 1 au Village, RNG du système.
    pub fn new() -> Self {
        Self::with_rng(StdRng::from_os_rng())
    }

    /// Variante déterministe pour les tests et les doc tests.
    pub fn new_seeded(seed: u64) -> Self {
        Self::with_rng(StdRng::seed_from_u64(seed))
    }

    fn with_rng(rng: StdRng) -> Self {
        let world = World::starter();
        let start = world.start();
        Self {
            player: Player::new("Aria", CharacterClass::Warrior),
            world,
            quests: QuestLog::new(),
            current_location: start,
            boss_defeated: false,
            combat: None,
            dice: Dice::new(rng),
            running: true,
        }
    }

    /// Sérialise l'état courant en DTO (utilisé par `systems::save::save`).
    ///
    /// Inclut `boss_defeated` ; les stats de `PlayerSave` sont les stats de
    /// base du `Character` (les bonus d'équipement sont recalculés au
    /// chargement depuis `equipped`, sans double comptage).
    pub fn to_save(&self) -> SaveData {
        let character = &self.player.character;
        let player = PlayerSave {
            name: character.name.clone(),
            class: self.player.class,
            level: self.player.level,
            xp: self.player.xp,
            hp: character.hp,
            max_hp: character.max_hp,
            attack: character.attack,
            defense: character.defense,
            speed: character.speed,
            inventory: self
                .player
                .inventory
                .items()
                .iter()
                .map(Item::blueprint)
                .collect(),
            equipped: self
                .player
                .inventory
                .equipped()
                .iter()
                .map(|(slot, item)| (*slot, item.blueprint()))
                .collect(),
        };
        let quests = self
            .quests
            .all()
            .iter()
            .map(|quest| QuestSave {
                id: quest.id,
                state: quest.state,
                objectives: quest
                    .objectives
                    .iter()
                    .enumerate()
                    .map(|(index, objective)| ObjectiveSave {
                        index,
                        current: match &objective.target {
                            ObjectiveTarget::Kill { current, .. }
                            | ObjectiveTarget::Collect { current, .. } => *current,
                            ObjectiveTarget::Visit { .. } | ObjectiveTarget::TalkTo { .. } => 0,
                        },
                        completed: objective.completed,
                    })
                    .collect(),
            })
            .collect();
        SaveData {
            version: save::SAVE_VERSION,
            player,
            current_location: self.current_location,
            boss_defeated: self.boss_defeated,
            quests,
        }
    }

    /// Reconstruit une partie depuis un DTO chargé.
    ///
    /// Valide la version, le lieu, les quêtes, les objectifs et les
    /// emplacements ; restaure `boss_defeated`. Le RNG n'est pas sauvegardé
    /// (nouveau générateur OS).
    ///
    /// # Erreurs
    ///
    /// Retourne [`crate::errors::GameError::Save`] (`SaveError::InvalidData`)
    /// si le lieu ou une quête est inconnu, si un index d'objectif est hors
    /// bornes, si un objet équipé n'est pas équipable ou ne correspond pas à
    /// son emplacement, ou si le sac dépasse sa capacité.
    pub fn from_save(data: SaveData) -> Result<Self> {
        save::validate_version(data.version)?;
        let SaveData {
            version: _,
            player: player_save,
            current_location,
            boss_defeated,
            quests: quest_saves,
        } = data;

        let world = World::starter();
        if world.location(current_location).is_none() {
            return Err(SaveError::InvalidData(format!(
                "lieu inconnu : id {}",
                current_location.0
            ))
            .into());
        }

        let PlayerSave {
            name,
            class,
            level,
            xp,
            hp,
            max_hp,
            attack,
            defense,
            speed,
            inventory: inventory_blueprints,
            equipped: equipped_blueprints,
        } = player_save;
        let mut player = Player::new(name, class);
        player.level = level;
        player.xp = xp;
        player.character.max_hp = max_hp;
        player.character.attack = attack;
        player.character.defense = defense;
        player.character.speed = speed;

        let items: Vec<InventoryItem> = inventory_blueprints
            .iter()
            .map(ItemBlueprint::instantiate)
            .collect();
        let mut equipped: BTreeMap<EquipmentSlot, BoxedEquippable> = BTreeMap::new();
        for (slot, blueprint) in &equipped_blueprints {
            match blueprint.instantiate() {
                InventoryItem::Equippable(item) => {
                    equipped.insert(*slot, item);
                }
                _ => {
                    return Err(SaveError::InvalidData(format!(
                        "objet non équipable dans l'emplacement {slot}"
                    ))
                    .into());
                }
            }
        }
        // WHY: `restore` vérifie la capacité et la cohérence slot/objet ;
        // ses erreurs deviennent des `InvalidData` pour rester dans Save.
        player.inventory = Inventory::restore(items, equipped)
            .map_err(|error| SaveError::InvalidData(error.to_string()))?;
        // Borne les PV après avoir récupéré les bonus d'équipement (amulette).
        player.character.hp = hp.min(player.max_hp());

        let mut quests = Vec::with_capacity(quest_saves.len());
        for quest_save in quest_saves {
            let QuestSave {
                id,
                state,
                objectives,
            } = quest_save;
            let mut quest = Quest::from_id(id)
                .ok_or_else(|| SaveError::InvalidData(format!("quête inconnue : id {}", id.0)))?;
            quest.state = state;
            for objective_save in objectives {
                let ObjectiveSave {
                    index,
                    current,
                    completed,
                } = objective_save;
                let Some(objective) = quest.objectives.get_mut(index) else {
                    return Err(SaveError::InvalidData(format!(
                        "index d'objectif hors bornes : {index}"
                    ))
                    .into());
                };
                match &mut objective.target {
                    ObjectiveTarget::Kill {
                        current: objective_current,
                        ..
                    }
                    | ObjectiveTarget::Collect {
                        current: objective_current,
                        ..
                    } => *objective_current = current,
                    ObjectiveTarget::Visit { .. } | ObjectiveTarget::TalkTo { .. } => {}
                }
                objective.completed = completed;
            }
            quests.push(quest);
        }

        Ok(Self {
            player,
            world,
            quests: QuestLog::from_quests(quests),
            current_location,
            boss_defeated,
            combat: None,
            dice: Dice::new(StdRng::from_os_rng()),
            running: true,
        })
    }

    /// Boucle testable : I/O injectées (`reader` = entrée, `output` = sortie).
    pub fn run_with(&mut self, mut reader: impl BufRead, mut output: impl Write) -> Result<()> {
        writeln!(output, "Bienvenue dans Rust-Tale !")?;
        while self.running {
            self.render(&mut output)?; // lieu, PV, combat éventuel
            write!(output, "\n> ")?;
            output.flush()?;

            let mut line = String::new();
            if reader.read_line(&mut line)? == 0 {
                break; // EOF → fin
            }

            match parse(line.trim()) {
                Ok(command) => self.handle(command, &mut output)?,
                Err(error) => writeln!(output, "⚠️ {error}")?,
            }
        }
        Ok(())
    }

    /// Traite une commande : `Quit` est toujours disponible ; en combat, seules
    /// Attack/Special/Use/Flee sont acceptées (mappées vers `CombatAction`) ;
    /// sinon exploration/PNJ/menu. Les erreurs de saisie ou d'action sont
    /// affichées et ne terminent pas la partie ; seules les erreurs d'E/S ou
    /// de sauvegarde remontent.
    fn handle(&mut self, command: Command, out: &mut impl Write) -> Result<()> {
        if matches!(&command, Command::Quit) {
            self.running = false;
            return Ok(());
        }

        if self.combat.is_some() {
            let action = match command {
                Command::Attack(index) => CombatAction::Attack(index),
                Command::Special => CombatAction::Special,
                Command::Use(index) => CombatAction::UseItem(index),
                Command::Flee => CombatAction::Flee,
                _ => {
                    writeln!(out, "Action indisponible en combat.")?;
                    return Ok(());
                }
            };
            let (result, finished) = {
                // WHY: emprunts disjoints de `combat`, `player` et `dice` pour
                // la durée du round ; l'emprunt est libéré avant `after_combat`.
                let combat = self
                    .combat
                    .as_mut()
                    .expect("invariant : combat vérifié présent");
                let result = combat.play_round(&mut self.player, action, &mut self.dice);
                let finished = combat.state() != CombatState::Ongoing;
                (result, finished)
            };
            match result {
                Ok(messages) => {
                    for message in messages {
                        writeln!(out, "{message}")?;
                    }
                    if finished {
                        self.after_combat(out)?;
                    }
                }
                Err(error) => writeln!(out, "⚠️ {error}")?,
            }
            return Ok(());
        }

        match command {
            Command::Look => match self.world.describe(self.current_location) {
                Some(description) => writeln!(out, "{description}")?,
                None => writeln!(out, "Lieu inconnu.")?,
            },
            Command::Status => {
                writeln!(
                    out,
                    "{} — {} niveau {}",
                    self.player.name(),
                    self.player.class,
                    self.player.level
                )?;
                writeln!(
                    out,
                    "PV : {}/{} | ATQ : {} | DEF : {} | VIT : {}",
                    self.player.current_hp(),
                    self.player.max_hp(),
                    self.player.attack_power(),
                    self.player.defense(),
                    self.player.speed()
                )?;
                writeln!(
                    out,
                    "XP : {}/{}",
                    self.player.xp,
                    self.player.xp_to_next_level()
                )?;
            }
            Command::Inventory => {
                writeln!(
                    out,
                    "Inventaire ({}/{}) :",
                    self.player.inventory.len(),
                    MAX_INVENTORY_CAPACITY
                )?;
                if self.player.inventory.is_empty() {
                    writeln!(out, "  (vide)")?;
                }
                for (index, item) in self.player.inventory.items().iter().enumerate() {
                    writeln!(out, "  [{index}] {} — {}", item.name(), item.description())?;
                }
                writeln!(out, "Équipement :")?;
                for slot in EQUIPMENT_SLOTS {
                    match self.player.inventory.equipped().get(&slot) {
                        Some(item) => {
                            writeln!(out, "  {slot} : {} — {}", item.name(), item.description())?;
                        }
                        None => writeln!(out, "  {slot} : —")?,
                    }
                }
            }
            Command::Quest => {
                if self.quests.all().is_empty() {
                    writeln!(
                        out,
                        "Aucune quête pour le moment. Parle à l'Ancien du village."
                    )?;
                } else {
                    for quest in self.quests.all() {
                        let state = quest_state_label(quest.state);
                        writeln!(
                            out,
                            "\n{} [{state}] — {:.0} %",
                            quest.title,
                            quest.progress_ratio() * 100.0
                        )?;
                        writeln!(out, "  {}", quest.description)?;
                        for objective in &quest.objectives {
                            let marker = if objective.completed { "x" } else { " " };
                            let progress = match &objective.target {
                                ObjectiveTarget::Kill {
                                    current, required, ..
                                }
                                | ObjectiveTarget::Collect {
                                    current, required, ..
                                } => format!(" ({current}/{required})"),
                                ObjectiveTarget::Visit { .. } | ObjectiveTarget::TalkTo { .. } => {
                                    String::new()
                                }
                            };
                            writeln!(out, "  [{marker}] {}{progress}", objective.description)?;
                        }
                    }
                }
            }
            Command::Go(direction) => {
                match self.world.exit_target(self.current_location, direction) {
                    None => writeln!(out, "Aucune sortie dans cette direction.")?,
                    Some(target) => {
                        let locked = self.current_location == LocationId(2)
                            && target == LocationId(4)
                            && self.player.inventory.count_named(CRYPT_KEY_NAME) == 0;
                        if locked {
                            writeln!(out, "La clé de la crypte est requise.")?;
                        } else {
                            self.enter_location(target, out)?;
                        }
                    }
                }
            }
            Command::Talk(name) => self.talk(&name, out)?,
            Command::Use(index) => match self.player.use_item(index) {
                Ok(message) => writeln!(out, "{message}")?,
                Err(error) => writeln!(out, "⚠️ {error}")?,
            },
            Command::Equip(index) => match self.player.equip_item(index) {
                Ok(message) => writeln!(out, "{message}")?,
                Err(error) => writeln!(out, "⚠️ {error}")?,
            },
            Command::Unequip(slot) => match self.player.unequip_slot(slot) {
                Ok(message) => writeln!(out, "{message}")?,
                Err(error) => writeln!(out, "⚠️ {error}")?,
            },
            Command::Attack(_) | Command::Special | Command::Flee => {
                writeln!(out, "Pas de combat en cours.")?;
            }
            Command::Help => writeln!(out, "{HELP_TEXT}")?,
            Command::Save => {
                save::save(self, Path::new(save::SAVE_PATH))?;
                writeln!(out, "Partie sauvegardée dans {}.", save::SAVE_PATH)?;
            }
            Command::Quit => self.running = false,
        }
        Ok(())
    }

    /// Affiche le lieu courant (nom, description, sorties, PNJ), les PV/niveau
    /// du joueur, et en combat la liste des ennemis avec leurs index 0-based.
    fn render(&self, out: &mut impl Write) -> Result<()> {
        match self.world.describe(self.current_location) {
            Some(description) => writeln!(out, "{description}")?,
            None => writeln!(out, "Lieu inconnu.")?,
        }
        writeln!(
            out,
            "{} — {} niveau {} | PV : {}/{} | XP : {}/{}",
            self.player.name(),
            self.player.class,
            self.player.level,
            self.player.current_hp(),
            self.player.max_hp(),
            self.player.xp,
            self.player.xp_to_next_level()
        )?;
        if let Some(combat) = &self.combat {
            writeln!(out, "Combat en cours :")?;
            for (index, enemy) in combat.enemies().iter().enumerate() {
                writeln!(
                    out,
                    "  [{index}] {} — PV : {}/{}",
                    enemy.name(),
                    enemy.current_hp(),
                    enemy.max_hp()
                )?;
            }
        }
        Ok(())
    }

    /// Parle au PNJ présent dans le lieu courant, puis émet les événements de
    /// quête associés (premier dialogue de l'Ancien, Dragon déjà vaincu).
    fn talk(&mut self, name: &str, out: &mut impl Write) -> Result<()> {
        let Some(npc_id) = self
            .world
            .find_npc_by_name(name)
            .map(|npc| npc.id)
            .filter(|id| {
                self.world
                    .location(self.current_location)
                    .is_some_and(|location| location.npcs.contains(id))
            })
        else {
            writeln!(out, "Aucun PNJ nommé « {name} » dans ce lieu.")?;
            return Ok(());
        };

        let dialogue = self
            .world
            .npc(npc_id)
            .map(|npc| npc.dialogue.clone())
            .unwrap_or_default();
        for line in dialogue {
            writeln!(out, "{line}")?;
        }

        let first_ancient = npc_id == NpcId(1) && self.quests.find(QuestId(1)).is_err();
        if first_ancient {
            // WHY: le premier dialogue démarre les deux quêtes ; une erreur
            // AlreadyCompleted éventuelle ne doit pas interrompre le dialogue.
            for quest in [Quest::main_quest(), Quest::goblin_side_quest()] {
                if let Err(error) = self.quests.start(quest)
                    && !matches!(error, QuestError::AlreadyCompleted)
                {
                    return Err(error.into());
                }
            }
        }

        self.notify_quests(GameEvent::NpcTalked(npc_id), out)?;
        if first_ancient && self.boss_defeated {
            // WHY: si le Dragon a été vaincu avant la quête, l'objectif doit
            // tout de même être validé au premier dialogue avec l'Ancien.
            self.notify_quests(GameEvent::EnemyKilled(EnemyKind::Dragon), out)?;
        }
        Ok(())
    }

    /// Déplacement vers `id` : fixe `current_location = id`, soigne au maximum
    /// en entrant dans le Village, émet `LocationVisited(id)`, puis gère la
    /// rencontre : si Donjon et `!boss_defeated`, combat contre le Dragon ;
    /// sinon tirage `dice.percent(encounter_chance)` et choix aléatoire dans
    /// `enemies` (un seul ennemi). Le verrou Forêt → Ruines est vérifié dans
    /// `handle` avant cet appel.
    fn enter_location(&mut self, id: LocationId, out: &mut impl Write) -> Result<()> {
        self.current_location = id;
        if id == LocationId(1) {
            let max_hp = self.player.max_hp();
            self.player.heal(max_hp);
            writeln!(
                out,
                "Le Village te soigne : PV {}/{}.",
                self.player.current_hp(),
                self.player.max_hp()
            )?;
        }

        self.notify_quests(GameEvent::LocationVisited(id), out)?;
        if !self.running {
            return Ok(());
        }

        let Some(location) = self.world.location(id) else {
            return Ok(());
        };
        let chance = location.encounter_chance;
        let kinds = location.enemies.clone();

        if id == LocationId(6) && !self.boss_defeated {
            return self.maybe_start_combat(vec![Enemy::new(EnemyKind::Dragon)], out);
        }
        if chance > 0 && !kinds.is_empty() && self.dice.percent(chance) {
            let index = (self.dice.roll(kinds.len() as u32) as usize)
                .saturating_sub(1)
                .min(kinds.len() - 1);
            return self.maybe_start_combat(vec![Enemy::new(kinds[index])], out);
        }
        Ok(())
    }

    /// Démarre un combat : `player.reset_special_cooldown()`, `Combat::new`
    /// avec le tirage d'initiative (RNG injecté), `self.combat = Some(combat)`.
    fn maybe_start_combat(&mut self, enemies: Vec<Enemy>, out: &mut impl Write) -> Result<()> {
        self.player.reset_special_cooldown();
        let combat = Combat::new(enemies, &self.player, &mut self.dice);
        let names: Vec<String> = combat
            .enemies()
            .iter()
            .map(|enemy| enemy.name().to_string())
            .collect();
        writeln!(out, "⚔️ Combat contre {} !", names.join(", "))?;
        self.combat = Some(combat);
        Ok(())
    }

    /// Applique la fin d'un combat. `let combat = self.combat.take()` libère
    /// `self` pour les mutations (pas d'emprunt concurrent de `self.combat` et
    /// `self.player`/`self.dice`). En Victory : XP de `total_xp()`, événements
    /// `EnemyKilled` et butin de chaque ennemi vaincu (table §5.8, `ItemGained`,
    /// objet perdu avec message si le sac est plein) ; si le Dragon est vaincu,
    /// `boss_defeated = true`. En Defeat : message et `running = false`. En Fled :
    /// simple message, aucun butin/XP et pas de riposte (déjà garanti par
    /// `play_round`). `combat` est déjà remis à `None` par `take()`.
    fn after_combat(&mut self, out: &mut impl Write) -> Result<()> {
        let Some(combat) = self.combat.take() else {
            return Ok(());
        };
        match combat.state() {
            CombatState::Victory => {
                if combat
                    .enemies()
                    .iter()
                    .any(|enemy| enemy.kind == EnemyKind::Dragon && !enemy.is_alive())
                {
                    self.boss_defeated = true;
                }
                self.grant_xp(combat.total_xp(), out)?;
                for enemy in combat.enemies() {
                    if enemy.is_alive() {
                        continue;
                    }
                    self.notify_quests(GameEvent::EnemyKilled(enemy.kind), out)?;
                    self.drop_loot(enemy.kind, out)?;
                }
            }
            CombatState::Defeat => {
                writeln!(
                    out,
                    "💀 {} est tombé au combat. Partie terminée.",
                    self.player.name()
                )?;
                self.running = false;
            }
            CombatState::Fled => {
                writeln!(out, "Tu as fui le combat.")?;
            }
            CombatState::Ongoing => {}
        }
        Ok(())
    }

    /// Notifie les quêtes puis applique `QuestUpdate` : messages, XP
    /// (`gain_xp` + messages de niveau), objets (`inventory.add`, perdu avec
    /// message si plein ; `ItemGained` émis pour chaque objet ajouté).
    /// Si la quête principale (`QuestId(1)`) est terminée : message de victoire
    /// et `running = false`.
    fn notify_quests(&mut self, event: GameEvent, out: &mut impl Write) -> Result<()> {
        let main_was_completed = matches!(
            self.quests.find(QuestId(1)),
            Ok(quest) if quest.state == QuestState::Completed
        );
        let update = self.quests.notify(&event);
        let main_completed_now = !main_was_completed
            && matches!(
                self.quests.find(QuestId(1)),
                Ok(quest) if quest.state == QuestState::Completed
            );

        for message in &update.messages {
            writeln!(out, "{message}")?;
        }
        for reward in &update.rewards {
            if reward.xp > 0 {
                self.grant_xp(reward.xp, out)?;
            }
            for blueprint in &reward.items {
                self.give_item(blueprint.clone(), "Récompense", out)?;
            }
        }
        if main_completed_now {
            writeln!(out, "🏆 Quête principale terminée : le village est sauvé !")?;
            self.running = false;
        }
        Ok(())
    }

    /// Ajoute de l'XP au joueur et affiche les messages de gain et de niveau.
    fn grant_xp(&mut self, amount: u32, out: &mut impl Write) -> Result<()> {
        let levels = self.player.gain_xp(amount);
        if amount > 0 {
            writeln!(out, "XP gagnée : {amount}.")?;
        }
        if levels > 0 {
            writeln!(
                out,
                "⬆️ Niveau supérieur : {} est maintenant niveau {} !",
                self.player.name(),
                self.player.level
            )?;
        }
        Ok(())
    }

    /// Ajoute un objet au sac, affiche son obtention ou sa perte si le sac est
    /// plein, et émet `ItemGained` pour chaque objet effectivement ajouté.
    fn give_item(
        &mut self,
        blueprint: ItemBlueprint,
        label: &str,
        out: &mut impl Write,
    ) -> Result<()> {
        let item = blueprint.instantiate();
        let name = item.name().to_string();
        match self.player.inventory.add(item) {
            Ok(()) => {
                writeln!(out, "{label} : {name}.")?;
                self.notify_quests(GameEvent::ItemGained(name), out)?;
            }
            Err(InventoryError::Full) => {
                writeln!(out, "Inventaire plein : {name} perdu.")?;
            }
            Err(error) => return Err(error.into()),
        }
        Ok(())
    }

    /// Applique le butin d'un ennemi vaincu (table §5.8). Les butins garantis
    /// ne consomment pas de hasard ; seuls les butins probabilistes tirent
    /// `percent`, dans l'ordre de la ligne.
    fn drop_loot(&mut self, kind: EnemyKind, out: &mut impl Write) -> Result<()> {
        match kind {
            EnemyKind::Goblin => {
                self.give_item(
                    ItemBlueprint::Consumable {
                        name: MOON_HERB_NAME.into(),
                        heal: 10,
                    },
                    "Butin",
                    out,
                )?;
                if self.player.inventory.count_named(CRYPT_KEY_NAME) == 0 {
                    self.give_item(
                        ItemBlueprint::Quest {
                            name: CRYPT_KEY_NAME.into(),
                            description: "Ouvre la porte des Ruines.".into(),
                        },
                        "Butin",
                        out,
                    )?;
                }
                if self.dice.percent(10) {
                    self.give_item(
                        ItemBlueprint::Weapon {
                            name: "Épée d'acier".into(),
                            attack: 10,
                            speed: 0,
                        },
                        "Butin",
                        out,
                    )?;
                }
            }
            EnemyKind::Wolf | EnemyKind::Skeleton => {
                if self.dice.percent(25) {
                    self.give_item(
                        ItemBlueprint::Consumable {
                            name: POTION_NAME.into(),
                            heal: 30,
                        },
                        "Butin",
                        out,
                    )?;
                }
            }
            EnemyKind::Bandit => {
                self.give_item(
                    ItemBlueprint::Armor {
                        name: "Armure de cuir".into(),
                        defense: 4,
                    },
                    "Butin",
                    out,
                )?;
            }
            EnemyKind::Ogre => {
                self.give_item(
                    ItemBlueprint::Armor {
                        name: "Cotte de mailles".into(),
                        defense: 7,
                    },
                    "Butin",
                    out,
                )?;
            }
            EnemyKind::Dragon => {
                self.give_item(
                    ItemBlueprint::Amulet {
                        name: "Amulette du dragon".into(),
                        attack: 2,
                        defense: 2,
                        max_hp: 2,
                    },
                    "Butin",
                    out,
                )?;
            }
        }
        Ok(())
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

/// Libellé français d'un état de quête pour l'affichage.
fn quest_state_label(state: QuestState) -> &'static str {
    match state {
        QuestState::NotStarted => "non commencée",
        QuestState::InProgress => "en cours",
        QuestState::Completed => "terminée",
    }
}

// ALTERNATIVE: stocker une référence `&mut dyn Write` dans `Game` pour éviter
// de la passer à chaque helper ; cela ajouterait une lifetime à toute la
// structure et empêcherait `Game` d'être possédé simplement dans les tests.
// WARNING: ne pas laisser un emprunt de `self.world` vivant pendant
// `notify_quests` ou `enter_location` ; copier les IDs et dialogues avant.
// EXERCICE: ajouter un compteur de tours de jeu et l'afficher dans `render`,
// puis vérifier qu'il augmente aussi pendant les rounds de combat.
// RUST BOOK: ch. 4.2 (Borrowing), ch. 9.2 (Recoverable Errors) et ch. 10.2
// (Traits).

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::GameError;
    use crate::game::inventory::Inventory;
    use crate::game::world::Direction;

    fn output_string(out: &[u8]) -> String {
        String::from_utf8(out.to_vec()).expect("sortie UTF-8")
    }

    #[test]
    fn new_game_starts_with_warrior_at_village() {
        let game = Game::new_seeded(42);
        assert_eq!(game.current_location, LocationId(1));
        assert_eq!(game.world.start(), LocationId(1));
        assert_eq!(game.player.name(), "Aria");
        assert_eq!(game.player.class, CharacterClass::Warrior);
        assert_eq!(game.player.level, 1);
        assert_eq!(game.player.current_hp(), 120);
        assert_eq!(game.quests.all().len(), 0);
        assert!(!game.boss_defeated);
        assert!(game.combat.is_none());
        assert!(game.running);
    }

    #[test]
    fn forest_to_ruins_requires_key_and_does_not_consume_it() {
        let mut game = Game::new_seeded(42);
        game.current_location = LocationId(2);
        let mut out = Vec::new();

        game.handle(Command::Go(Direction::East), &mut out)
            .expect("commande traitée");
        assert!(output_string(&out).contains("La clé de la crypte est requise."));
        assert_eq!(game.current_location, LocationId(2));

        game.player
            .inventory
            .add(
                ItemBlueprint::Quest {
                    name: CRYPT_KEY_NAME.into(),
                    description: "Ouvre la porte des Ruines.".into(),
                }
                .instantiate(),
            )
            .expect("place disponible");
        let mut out = Vec::new();
        game.handle(Command::Go(Direction::East), &mut out)
            .expect("commande traitée");
        assert_eq!(game.current_location, LocationId(4));
        assert_eq!(game.player.inventory.count_named(CRYPT_KEY_NAME), 1);
    }

    #[test]
    fn entering_village_restores_full_hp_with_message() {
        let mut game = Game::new_seeded(42);
        game.current_location = LocationId(2);
        game.player.take_damage(50);
        assert_eq!(game.player.current_hp(), 70);

        let mut out = Vec::new();
        game.handle(Command::Go(Direction::West), &mut out)
            .expect("retour au village");
        let text = output_string(&out);
        assert!(text.contains("Le Village te soigne : PV 120/120."));
        assert_eq!(game.current_location, LocationId(1));
        assert_eq!(game.player.current_hp(), 120);
    }

    #[test]
    fn first_ancient_talk_starts_both_quests_once() {
        let mut game = Game::new_seeded(42);
        let mut out = Vec::new();
        game.handle(Command::Talk("ancien".into()), &mut out)
            .expect("dialogue");
        let text = output_string(&out);
        assert!(text.contains("Les ténèbres montent du Donjon…"));
        assert_eq!(game.quests.all().len(), 2);

        let main = game.quests.find(QuestId(1)).expect("quête principale");
        assert_eq!(main.state, QuestState::InProgress);
        assert!(main.objectives[0].completed);
        assert_eq!(
            game.quests.find(QuestId(2)).unwrap().state,
            QuestState::InProgress
        );

        let mut out = Vec::new();
        game.handle(Command::Talk("ancien".into()), &mut out)
            .expect("second dialogue");
        assert_eq!(game.quests.all().len(), 2);
        assert!(output_string(&out).contains("Les ténèbres montent du Donjon…"));
    }

    #[test]
    fn first_ancient_talk_after_boss_records_dragon_kill() {
        let mut game = Game::new_seeded(42);
        game.boss_defeated = true;
        let mut out = Vec::new();
        game.handle(Command::Talk("ancien".into()), &mut out)
            .expect("dialogue");

        let main = game.quests.find(QuestId(1)).expect("quête principale");
        assert!(main.objectives[0].completed);
        assert!(main.objectives[2].completed);
        assert_eq!(
            main.objectives[2].target,
            ObjectiveTarget::Kill {
                kind: EnemyKind::Dragon,
                required: 1,
                current: 1,
            }
        );
    }

    #[test]
    fn dragon_combat_grants_level_loot_and_sets_boss_defeated() {
        let mut game = Game::new_seeded(42);
        game.player.character.attack = 1_000;
        game.current_location = LocationId(5);
        let mut out = Vec::new();
        game.handle(Command::Go(Direction::South), &mut out)
            .expect("entrée dans le Donjon");
        assert!(game.combat.is_some());
        assert_eq!(game.current_location, LocationId(6));

        let mut out = Vec::new();
        game.handle(Command::Attack(0), &mut out)
            .expect("attaque contre le Dragon");
        let text = output_string(&out);
        assert!(game.boss_defeated);
        assert!(game.combat.is_none());
        assert!(game.running);
        assert!(text.contains("Amulette du dragon"));
        assert!(text.contains("Niveau supérieur"));
        assert_eq!(game.player.inventory.count_named("Amulette du dragon"), 1);
        assert!(game.player.level >= 2);

        let mut out = Vec::new();
        game.enter_location(LocationId(6), &mut out)
            .expect("Donjon déjà vaincu");
        assert!(game.combat.is_none());
    }

    #[test]
    fn defeat_ends_the_game() {
        let mut game = Game::new_seeded(7);
        game.player.character.hp = 1;
        game.player.character.defense = 0;
        let mut out = Vec::new();
        game.maybe_start_combat(vec![Enemy::new(EnemyKind::Dragon)], &mut out)
            .expect("combat lancé");
        game.handle(Command::Attack(0), &mut out)
            .expect("round joué");
        assert!(!game.running);
        assert!(game.combat.is_none());
        assert!(output_string(&out).contains("Partie terminée"));
    }

    #[test]
    fn full_inventory_loses_loot_with_message() {
        let mut game = Game::new_seeded(42);
        game.player.inventory = Inventory::new(1);
        game.player
            .inventory
            .add(
                ItemBlueprint::Consumable {
                    name: POTION_NAME.into(),
                    heal: 30,
                }
                .instantiate(),
            )
            .expect("sac rempli");
        let mut out = Vec::new();
        game.drop_loot(EnemyKind::Dragon, &mut out)
            .expect("butin tenté");
        assert!(output_string(&out).contains("Inventaire plein : Amulette du dragon perdu."));
        assert_eq!(game.player.inventory.len(), 1);
        assert_eq!(game.player.inventory.count_named("Amulette du dragon"), 0);
    }

    #[test]
    fn goblin_loot_updates_collect_quest_progress() {
        let mut game = Game::new_seeded(42);
        game.quests
            .start(Quest::main_quest())
            .expect("quête principale");
        let mut out = Vec::new();
        game.drop_loot(EnemyKind::Goblin, &mut out)
            .expect("butin gobelin");
        let text = output_string(&out);
        assert!(text.contains("Butin : Herbe de lune."));
        assert!(text.contains("Butin : Clé de la crypte."));
        assert_eq!(game.player.inventory.count_named(MOON_HERB_NAME), 1);
        assert_eq!(game.player.inventory.count_named(CRYPT_KEY_NAME), 1);
        let quest = game.quests.find(QuestId(1)).expect("quête");
        let ObjectiveTarget::Collect { current, .. } = quest.objectives[1].target else {
            panic!("objectif Collect attendu");
        };
        assert_eq!(current, 1);

        let mut out = Vec::new();
        game.drop_loot(EnemyKind::Goblin, &mut out)
            .expect("second butin gobelin");
        assert!(!output_string(&out).contains("Clé de la crypte"));
        assert_eq!(game.player.inventory.count_named(MOON_HERB_NAME), 2);
        assert_eq!(game.player.inventory.count_named(CRYPT_KEY_NAME), 1);
    }

    #[test]
    fn completing_main_quest_rewards_player_and_stops_game() {
        let mut game = Game::new_seeded(42);
        game.quests
            .start(Quest::main_quest())
            .expect("quête principale démarrée");

        let mut out = Vec::new();
        game.notify_quests(GameEvent::NpcTalked(NpcId(1)), &mut out)
            .expect("objectif discussion");
        for _ in 0..3 {
            game.notify_quests(GameEvent::ItemGained(MOON_HERB_NAME.into()), &mut out)
                .expect("ramassage d'herbe");
        }
        assert!(game.running);
        assert_eq!(game.player.level, 1);

        let mut out = Vec::new();
        game.notify_quests(GameEvent::EnemyKilled(EnemyKind::Dragon), &mut out)
            .expect("victoire sur le Dragon");
        let text = output_string(&out);
        assert!(text.contains("Quête terminée : La Lame de l'Aube"));
        assert!(text.contains("Quête principale terminée"));
        assert!(text.contains("Lame de l'Aube"));
        assert!(!game.running);
        assert_eq!(game.player.level, 2);
        assert_eq!(game.player.inventory.count_named("Lame de l'Aube"), 1);
        assert_eq!(
            game.quests.find(QuestId(1)).expect("quête").state,
            QuestState::Completed
        );
    }

    fn assert_invalid_data(result: Result<Game>) {
        assert!(matches!(
            result,
            Err(GameError::Save(SaveError::InvalidData(_)))
        ));
    }

    #[test]
    fn save_round_trip_preserves_state_and_boss_defeated() {
        let mut game = Game::new_seeded(42);
        game.player.equip_item(0).expect("épée équipée");
        game.player.gain_xp(150);
        game.player.take_damage(25);
        game.player
            .inventory
            .add(
                ItemBlueprint::Quest {
                    name: CRYPT_KEY_NAME.into(),
                    description: "Ouvre la porte des Ruines.".into(),
                }
                .instantiate(),
            )
            .expect("place dans le sac");
        game.quests
            .start(Quest::main_quest())
            .expect("quête principale");
        game.quests
            .start(Quest::goblin_side_quest())
            .expect("quête secondaire");
        let mut out = Vec::new();
        game.notify_quests(GameEvent::NpcTalked(NpcId(1)), &mut out)
            .expect("objectif discussion");
        game.notify_quests(GameEvent::EnemyKilled(EnemyKind::Goblin), &mut out)
            .expect("objectif gobelin");
        game.boss_defeated = true;
        game.current_location = LocationId(4);

        let data = game.to_save();
        assert_eq!(data.version, save::SAVE_VERSION);
        assert!(data.boss_defeated);

        let json = serde_json::to_string(&data).expect("DTO en JSON");
        assert!(json.contains("\"MainHand\""));
        assert!(json.contains("\"boss_defeated\":true"));
        let decoded: SaveData = serde_json::from_str(&json).expect("DTO depuis JSON");
        assert_eq!(decoded, data);

        let restored = Game::from_save(decoded).expect("chargement valide");
        assert_eq!(restored.to_save(), data);
        assert_eq!(restored.current_location, LocationId(4));
        assert!(restored.boss_defeated);
        assert!(restored.combat.is_none());
        assert!(restored.running);
        assert_eq!(restored.player.level, game.player.level);
        assert_eq!(restored.player.xp, game.player.xp);
        assert_eq!(restored.player.current_hp(), game.player.current_hp());
        assert_eq!(restored.player.max_hp(), game.player.max_hp());
        assert_eq!(restored.player.attack_power(), game.player.attack_power());
        assert_eq!(restored.player.inventory.count_named(CRYPT_KEY_NAME), 1);
        assert_eq!(restored.player.inventory.count_named("Épée rouillée"), 0);
        let main = restored.quests.find(QuestId(1)).expect("quête principale");
        assert!(main.objectives[0].completed);
        let ObjectiveTarget::Kill { current, .. } = restored
            .quests
            .find(QuestId(2))
            .expect("quête secondaire")
            .objectives[0]
            .target
        else {
            panic!("objectif Kill attendu");
        };
        assert_eq!(current, 1);
    }

    #[test]
    fn from_save_bounds_hp_to_effective_max_hp() {
        let game = Game::new_seeded(42);
        let mut data = game.to_save();
        let base_max_hp = data.player.max_hp;
        data.player.hp = 9_999;
        data.player.equipped.insert(
            EquipmentSlot::Amulet,
            ItemBlueprint::Amulet {
                name: "Amulette du dragon".into(),
                attack: 2,
                defense: 2,
                max_hp: 10,
            },
        );

        let restored = Game::from_save(data).expect("chargement valide");
        assert_eq!(restored.player.max_hp(), base_max_hp + 10);
        assert_eq!(restored.player.current_hp(), base_max_hp + 10);
    }

    #[test]
    fn from_save_rejects_unknown_location() {
        let mut data = Game::new_seeded(42).to_save();
        data.current_location = LocationId(99);
        assert_invalid_data(Game::from_save(data));
    }

    #[test]
    fn from_save_rejects_unknown_quest() {
        let mut data = Game::new_seeded(42).to_save();
        data.quests.push(QuestSave {
            id: QuestId(99),
            state: QuestState::InProgress,
            objectives: Vec::new(),
        });
        assert_invalid_data(Game::from_save(data));
    }

    #[test]
    fn from_save_rejects_out_of_bounds_objective_index() {
        let mut data = Game::new_seeded(42).to_save();
        data.quests.push(QuestSave {
            id: QuestId(2),
            state: QuestState::InProgress,
            objectives: vec![ObjectiveSave {
                index: 7,
                current: 2,
                completed: false,
            }],
        });
        assert_invalid_data(Game::from_save(data));
    }

    #[test]
    fn from_save_rejects_non_equippable_in_equipped_slot() {
        let mut data = Game::new_seeded(42).to_save();
        data.player.equipped.insert(
            EquipmentSlot::Chest,
            ItemBlueprint::Quest {
                name: CRYPT_KEY_NAME.into(),
                description: "Ouvre la porte des Ruines.".into(),
            },
        );
        assert_invalid_data(Game::from_save(data));
    }

    #[test]
    fn from_save_rejects_slot_mismatch() {
        let mut data = Game::new_seeded(42).to_save();
        data.player.equipped.insert(
            EquipmentSlot::Chest,
            ItemBlueprint::Weapon {
                name: "Épée d'acier".into(),
                attack: 10,
                speed: 0,
            },
        );
        assert_invalid_data(Game::from_save(data));
    }

    #[test]
    fn from_save_rejects_oversized_inventory() {
        let mut data = Game::new_seeded(42).to_save();
        data.player.inventory = (0..=MAX_INVENTORY_CAPACITY)
            .map(|index| ItemBlueprint::Consumable {
                name: format!("Potion {index}"),
                heal: 5,
            })
            .collect();
        assert_invalid_data(Game::from_save(data));
    }

    #[test]
    fn from_save_rejects_future_version() {
        let mut data = Game::new_seeded(42).to_save();
        data.version = save::SAVE_VERSION + 1;
        assert!(matches!(
            Game::from_save(data),
            Err(GameError::Save(SaveError::UnsupportedVersion(version)))
                if version == save::SAVE_VERSION + 1
        ));
    }
}
