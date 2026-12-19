//! Personnages : données partagées (`Character`) + compositions.
//!
//! // CONCEPT: `Player` et `Enemy` possèdent un `Character` (composition) et
//! implémentent `Entity`/`Combatant` en déléguant explicitement.
//! // WHY: pas d'héritage en Rust ; la composition rend explicites les champs
//! partagés et les statistiques effectives (bonus d'équipement inclus).
//! // ALTERNATIVE: un trait `Character` commun avec downcast ; fragile et
//! inutile puisque les traits `Entity`/`Combatant` suffisent au polymorphisme.
//! // WARNING: `Player::equip_item`/`unequip_slot` doivent reborner `hp` aux
//! PV max effectifs après modification de l'équipement (amulette).
//! // EXERCICE: ajouter une classe `Paladin` avec ses stats de base et ses
//! gains par niveau, puis vérifier les tests de création et de level-up.
//! // RUST BOOK: ch. 5.1 (Structs), ch. 10.2 (Traits) et ch. 18.1 (OOP).

use std::fmt;

use crate::errors::{InventoryError, UseError};
use crate::game::inventory::{Inventory, MAX_INVENTORY_CAPACITY};
use crate::items::{InventoryItem, POTION_NAME, Potion, Weapon};
use crate::traits::{Combatant, Entity, EquipmentSlot};

/// Données de base partagées par le joueur et les ennemis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Character {
    /// Nom affiché.
    pub name: String,
    /// PV courants.
    pub hp: u32,
    /// PV maximum de base (hors bonus d'équipement).
    pub max_hp: u32,
    /// Attaque de base (hors bonus d'équipement).
    pub attack: u32,
    /// Défense de base (hors bonus d'équipement).
    pub defense: u32,
    /// Vitesse de base (hors bonus d'équipement).
    pub speed: u32,
}

impl Character {
    /// `hp` démarre au maximum (`max_hp`).
    pub fn new(
        name: impl Into<String>,
        max_hp: u32,
        attack: u32,
        defense: u32,
        speed: u32,
    ) -> Self {
        Self {
            name: name.into(),
            hp: max_hp,
            max_hp,
            attack,
            defense,
            speed,
        }
    }
}

/// Classe du joueur, déterminant stats de départ, level-up et spéciale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CharacterClass {
    /// Guerrier : gros PV, attaque et défense solides.
    Warrior,
    /// Mage : PV faibles, spéciale ignorant la défense.
    Mage,
    /// Voleur : rapide et critique élevé.
    Rogue,
}

impl CharacterClass {
    /// (PV max, attaque, défense, vitesse) de départ — table §4.2.
    pub fn base_stats(self) -> (u32, u32, u32, u32) {
        match self {
            CharacterClass::Warrior => (120, 14, 8, 8),
            CharacterClass::Mage => (80, 8, 4, 10),
            CharacterClass::Rogue => (95, 11, 6, 14),
        }
    }

    /// Gains par niveau (PV max, attaque, défense, vitesse) — table §4.3.
    pub fn level_gains(self) -> (u32, u32, u32, u32) {
        match self {
            CharacterClass::Warrior => (12, 2, 1, 0),
            CharacterClass::Mage => (6, 2, 0, 1),
            CharacterClass::Rogue => (8, 1, 0, 2),
        }
    }
}

impl fmt::Display for CharacterClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            CharacterClass::Warrior => "Guerrier",
            CharacterClass::Mage => "Mage",
            CharacterClass::Rogue => "Voleur",
        })
    }
}

/// Type d'ennemi et nom affiché correspondant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnemyKind {
    /// Gobelin de la Forêt.
    Goblin,
    /// Loup de la Forêt.
    Wolf,
    /// Squelette des Ruines ou des Cavernes.
    Skeleton,
    /// Bandit des Routes.
    Bandit,
    /// Ogre des Cavernes.
    Ogre,
    /// Dragon de cendre, boss du Donjon.
    Dragon,
}

impl fmt::Display for EnemyKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            EnemyKind::Goblin => "Gobelin",
            EnemyKind::Wolf => "Loup",
            EnemyKind::Skeleton => "Squelette",
            EnemyKind::Bandit => "Bandit",
            EnemyKind::Ogre => "Ogre",
            EnemyKind::Dragon => "Dragon de cendre",
        })
    }
}

/// Identifiant stable d'un PNJ (utilisé par les quêtes et la sauvegarde).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct NpcId(
    /// Valeur numérique de l'identifiant.
    pub u32,
);

/// Joueur : personnage, classe, progression et inventaire.
pub struct Player {
    /// Données de combat de base (hors bonus d'équipement).
    pub character: Character,
    /// Classe choisie à la création.
    pub class: CharacterClass,
    /// Niveau courant (commence à 1).
    pub level: u32,
    /// Progression dans le niveau courant (toujours < `xp_to_next_level()`).
    pub xp: u32,
    /// Sac et équipement du joueur.
    pub inventory: Inventory,
    /// 0 = spéciale disponible ; remis à 3 après usage, décrémenté en fin de round.
    pub special_cooldown: u32,
}

/// Ennemi : données de combat, type et récompense d'XP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enemy {
    /// Données de combat de l'ennemi.
    pub character: Character,
    /// Type d'ennemi (utilisé par les quêtes et le butin).
    pub kind: EnemyKind,
    /// XP accordée à la victoire.
    pub xp_reward: u32,
}

/// PNJ : identifiant stable, nom et lignes de dialogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Npc {
    /// Identifiant stable du PNJ.
    pub id: NpcId,
    /// Nom affiché.
    pub name: String,
    /// Lignes de dialogue affichées dans l'ordre.
    pub dialogue: Vec<String>,
}

impl Enemy {
    /// Construit un ennemi avec les stats fixes de la table §4.8.
    pub fn new(kind: EnemyKind) -> Self {
        let (name, max_hp, attack, defense, speed, xp_reward) = match kind {
            EnemyKind::Goblin => ("Gobelin", 30, 6, 2, 9, 20),
            EnemyKind::Wolf => ("Loup", 25, 8, 1, 13, 18),
            EnemyKind::Skeleton => ("Squelette", 45, 9, 5, 7, 35),
            EnemyKind::Bandit => ("Bandit", 55, 11, 4, 11, 40),
            EnemyKind::Ogre => ("Ogre", 90, 15, 7, 6, 70),
            EnemyKind::Dragon => ("Dragon de cendre", 200, 20, 10, 10, 250),
        };
        Self {
            character: Character::new(name, max_hp, attack, defense, speed),
            kind,
            xp_reward,
        }
    }
}

impl Npc {
    /// Crée un PNJ avec son dialogue.
    pub fn new(id: NpcId, name: impl Into<String>, dialogue: Vec<String>) -> Self {
        Self {
            id,
            name: name.into(),
            dialogue,
        }
    }
}

impl Player {
    /// Crée un joueur niveau 1 avec le sac de départ :
    /// Épée rouillée (non équipée) + 2 Potions de soin (cf. §4.5).
    pub fn new(name: impl Into<String>, class: CharacterClass) -> Self {
        let (max_hp, attack, defense, speed) = class.base_stats();
        let mut inventory = Inventory::new(MAX_INVENTORY_CAPACITY);
        // Invariants : sac vide et capacité 12 → ces ajouts ne peuvent échouer.
        inventory
            .add(InventoryItem::Equippable(Box::new(Weapon::new(
                "Épée rouillée",
                5,
            ))))
            .expect("invariant : inventaire initial vide");
        for _ in 0..2 {
            inventory
                .add(InventoryItem::Consumable(Box::new(Potion::new(
                    POTION_NAME,
                    30,
                ))))
                .expect("invariant : capacité initiale suffisante");
        }
        Self {
            character: Character::new(name, max_hp, attack, defense, speed),
            class,
            level: 1,
            xp: 0,
            inventory,
            special_cooldown: 0,
        }
    }

    /// Équipe l'objet `index` en passant par des emprunts disjoints de champs,
    /// puis borne les PV courants aux PV max effectifs (bonus d'amulette).
    pub fn equip_item(&mut self, index: usize) -> Result<String, InventoryError> {
        let message = {
            // WHY: découpage des champs de `Player` pour emprunter `character`
            // (nom) et `inventory` séparément, sans conflit de borrow checker.
            let Player {
                character,
                inventory,
                ..
            } = self;
            inventory.equip(index, &character.name)?
        };
        self.character.hp = self.character.hp.min(self.max_hp());
        Ok(message)
    }

    /// Déséquipe un slot et borne les PV courants aux PV max effectifs.
    pub fn unequip_slot(&mut self, slot: EquipmentSlot) -> Result<String, InventoryError> {
        let message = {
            let Player {
                character,
                inventory,
                ..
            } = self;
            inventory.unequip(slot, &character.name)?
        };
        self.character.hp = self.character.hp.min(self.max_hp());
        Ok(message)
    }

    /// Utilise (consomme) un consommable du sac sur le joueur lui-même.
    /// On valide le type AVANT de retirer l'objet (pas de réordonnancement en
    /// cas d'erreur), puis l'emprunt de `inventory` est terminé avant de passer
    /// `&mut self` comme cible (`&mut dyn Entity`).
    pub fn use_item(&mut self, index: usize) -> Result<String, InventoryError> {
        match self.inventory.items().get(index) {
            Some(InventoryItem::Consumable(_)) => {}
            Some(_) => return Err(UseError::NotConsumable.into()),
            None => return Err(InventoryError::InvalidIndex),
        }
        let item = self.inventory.remove(index)?;
        match item {
            InventoryItem::Consumable(c) => {
                let report = c.consume(&mut *self)?;
                Ok(report.message)
            }
            _ => unreachable!("invariant : type consommable vérifié avant retrait"),
        }
    }

    /// XP nécessaire pour passer au niveau suivant depuis le niveau courant.
    pub fn xp_to_next_level(&self) -> u32 {
        100 * self.level
    }

    /// Ajoute de l'XP ; retourne les niveaux gagnés (pour les messages).
    ///
    /// WHY: `xp` ne stocke que le reste dans le niveau courant ; chaque seuil
    /// atteint est soustrait et déclenche un level-up (soin complet).
    pub fn gain_xp(&mut self, amount: u32) -> u32 {
        self.xp = self.xp.saturating_add(amount);
        let mut levels = 0;
        while self.xp >= self.xp_to_next_level() {
            self.xp -= self.xp_to_next_level();
            self.level += 1;
            levels += 1;
            self.apply_level_up();
        }
        levels
    }

    /// Applique les gains de niveau et restaure les PV au maximum effectif.
    fn apply_level_up(&mut self) {
        let (hp, atk, def, spd) = self.class.level_gains();
        self.character.max_hp += hp;
        self.character.attack += atk;
        self.character.defense += def;
        self.character.speed += spd;
        self.character.hp = self.max_hp();
    }

    /// Remet le cooldown de spéciale à zéro au début d'un combat.
    pub fn reset_special_cooldown(&mut self) {
        self.special_cooldown = 0;
    }
}

impl Entity for Player {
    fn name(&self) -> &str {
        &self.character.name
    }

    fn max_hp(&self) -> u32 {
        let bonus = self.inventory.total_bonus();
        (self.character.max_hp as i32 + bonus.max_hp).max(1) as u32
    }

    fn current_hp(&self) -> u32 {
        self.character.hp
    }

    fn current_hp_mut(&mut self) -> &mut u32 {
        &mut self.character.hp
    }
}

impl Combatant for Player {
    fn attack_power(&self) -> u32 {
        let bonus = self.inventory.total_bonus();
        (self.character.attack as i32 + bonus.attack).max(1) as u32
    }

    fn defense(&self) -> u32 {
        let bonus = self.inventory.total_bonus();
        (self.character.defense as i32 + bonus.defense).max(0) as u32
    }

    fn speed(&self) -> u32 {
        let bonus = self.inventory.total_bonus();
        (self.character.speed as i32 + bonus.speed).max(0) as u32
    }

    fn crit_chance(&self) -> u32 {
        if self.class == CharacterClass::Rogue {
            20
        } else {
            5
        }
    }
}

impl Entity for Enemy {
    fn name(&self) -> &str {
        &self.character.name
    }

    fn max_hp(&self) -> u32 {
        self.character.max_hp
    }

    fn current_hp(&self) -> u32 {
        self.character.hp
    }

    fn current_hp_mut(&mut self) -> &mut u32 {
        &mut self.character.hp
    }
}

impl Combatant for Enemy {
    fn attack_power(&self) -> u32 {
        self.character.attack
    }

    fn defense(&self) -> u32 {
        self.character.defense
    }

    fn speed(&self) -> u32 {
        self.character.speed
    }
    // crit_chance() par défaut : 5 %
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{Amulet, Armor};
    use crate::traits::Item;

    fn add_equippable(player: &mut Player, item: Box<dyn crate::traits::Equippable>) {
        player
            .inventory
            .add(InventoryItem::Equippable(item))
            .expect("capacité suffisante dans les tests");
    }

    #[test]
    fn damage_is_saturating() {
        let mut player = Player::new("Test", CharacterClass::Warrior);
        player.take_damage(10_000);
        assert_eq!(player.current_hp(), 0);
        assert!(!player.is_alive());

        player.heal(1_000);
        assert_eq!(player.current_hp(), player.max_hp());
    }

    #[test]
    fn players_start_with_expected_class_stats_and_gear() {
        let cases = [
            (CharacterClass::Warrior, 120, 14, 8, 8, 5),
            (CharacterClass::Mage, 80, 8, 4, 10, 5),
            (CharacterClass::Rogue, 95, 11, 6, 14, 20),
        ];
        for (class, hp, attack, defense, speed, crit) in cases {
            let player = Player::new("Aria", class);
            assert_eq!(player.character.name, "Aria");
            assert_eq!(player.character.hp, hp);
            assert_eq!(player.character.max_hp, hp);
            assert_eq!(player.character.attack, attack);
            assert_eq!(player.character.defense, defense);
            assert_eq!(player.character.speed, speed);
            assert_eq!(player.level, 1);
            assert_eq!(player.xp, 0);
            assert_eq!(player.special_cooldown, 0);
            assert_eq!(player.max_hp(), hp);
            assert_eq!(player.attack_power(), attack);
            assert_eq!(player.defense(), defense);
            assert_eq!(player.speed(), speed);
            assert_eq!(player.crit_chance(), crit);
            assert_eq!(player.inventory.len(), 3);
            assert_eq!(player.inventory.count_named("Épée rouillée"), 1);
            assert_eq!(player.inventory.count_named(POTION_NAME), 2);
            assert!(player.inventory.equipped().is_empty());
            assert_eq!(player.inventory.items()[0].name(), "Épée rouillée");
        }
    }

    #[test]
    fn level_up_gains_stats_restores_hp_and_keeps_xp_remainder() {
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        player.take_damage(50);
        assert_eq!(player.current_hp(), 70);

        let levels = player.gain_xp(350);
        assert_eq!(levels, 2);
        assert_eq!(player.level, 3);
        assert_eq!(player.xp, 50);
        assert_eq!(player.xp_to_next_level(), 300);
        assert_eq!(player.character.max_hp, 144);
        assert_eq!(player.character.attack, 18);
        assert_eq!(player.character.defense, 10);
        assert_eq!(player.character.speed, 8);
        assert_eq!(player.current_hp(), player.max_hp());

        let levels = player.gain_xp(250);
        assert_eq!(levels, 1);
        assert_eq!(player.level, 4);
        assert_eq!(player.xp, 0);
        assert_eq!(player.character.max_hp, 156);
    }

    #[test]
    fn level_up_uses_effective_max_hp_with_equipment() {
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        add_equippable(&mut player, Box::new(Amulet::new("Amulette", 0, 0, 20)));
        player.equip_item(3).unwrap();
        assert_eq!(player.max_hp(), 140);
        player.take_damage(100);
        assert_eq!(player.current_hp(), 20);

        player.gain_xp(100);
        assert_eq!(player.level, 2);
        assert_eq!(player.max_hp(), 152);
        assert_eq!(player.current_hp(), 152);
    }

    #[test]
    fn equip_and_unequip_update_effective_stats_and_messages() {
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        let message = player.equip_item(0).unwrap();
        assert!(message.contains("⚔️ Aria équipe Épée rouillée."));
        assert_eq!(player.attack_power(), 19);
        assert_eq!(player.inventory.len(), 2);

        let message = player.unequip_slot(EquipmentSlot::MainHand).unwrap();
        assert_eq!(message, "Épée rouillée déséquipé.");
        assert_eq!(player.attack_power(), 14);
        assert_eq!(player.inventory.len(), 3);
    }

    #[test]
    fn equip_and_unequip_propagate_inventory_errors() {
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        assert!(matches!(
            player.equip_item(1),
            Err(InventoryError::NotEquippable)
        ));
        assert!(matches!(
            player.equip_item(99),
            Err(InventoryError::InvalidIndex)
        ));
        assert!(matches!(
            player.unequip_slot(EquipmentSlot::Chest),
            Err(InventoryError::SlotEmpty)
        ));
    }

    #[test]
    fn unequipping_amulet_clamps_current_hp() {
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        add_equippable(&mut player, Box::new(Amulet::new("Amulette", 2, 2, 20)));
        player.equip_item(3).unwrap();
        assert_eq!(player.max_hp(), 140);
        player.heal(1_000);
        assert_eq!(player.current_hp(), 140);

        player.unequip_slot(EquipmentSlot::Amulet).unwrap();
        assert_eq!(player.max_hp(), 120);
        assert_eq!(player.current_hp(), 120);
    }

    #[test]
    fn player_bonuses_cover_attack_defense_speed_and_max_hp() {
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        add_equippable(&mut player, Box::new(Weapon::with_bonus("Arc court", 8, 2)));
        add_equippable(&mut player, Box::new(Armor::new("Armure de cuir", 4)));
        add_equippable(&mut player, Box::new(Amulet::new("Amulette", 2, 2, 20)));
        player.equip_item(5).unwrap();
        player.equip_item(4).unwrap();
        player.equip_item(3).unwrap();

        assert_eq!(player.attack_power(), 24);
        assert_eq!(player.defense(), 14);
        assert_eq!(player.speed(), 10);
        assert_eq!(player.max_hp(), 140);
    }

    #[test]
    fn use_item_heals_and_consumes_potion() {
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        player.take_damage(50);
        assert_eq!(player.current_hp(), 70);

        let message = player.use_item(1).unwrap();
        assert_eq!(message, "Potion de soin rend 30 PV.");
        assert_eq!(player.current_hp(), 100);
        assert_eq!(player.inventory.len(), 2);
        assert_eq!(player.inventory.count_named(POTION_NAME), 1);
    }

    #[test]
    fn use_item_caps_healing_and_reports_errors() {
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        player.take_damage(10);
        player.use_item(1).unwrap();
        assert_eq!(player.current_hp(), 120);

        assert!(matches!(
            player.use_item(0),
            Err(InventoryError::Use(UseError::NotConsumable))
        ));
        assert_eq!(player.inventory.len(), 2);
        assert!(matches!(
            player.use_item(99),
            Err(InventoryError::InvalidIndex)
        ));
    }

    #[test]
    fn reset_special_cooldown_sets_zero() {
        let mut player = Player::new("Aria", CharacterClass::Mage);
        player.special_cooldown = 3;
        player.reset_special_cooldown();
        assert_eq!(player.special_cooldown, 0);
        assert_eq!(CharacterClass::Mage.to_string(), "Mage");
        assert_eq!(CharacterClass::Rogue.to_string(), "Voleur");
        assert_eq!(CharacterClass::Warrior.to_string(), "Guerrier");
    }

    #[test]
    fn enemies_match_reference_table() {
        let cases = [
            (EnemyKind::Goblin, "Gobelin", 30, 6, 2, 9, 20),
            (EnemyKind::Wolf, "Loup", 25, 8, 1, 13, 18),
            (EnemyKind::Skeleton, "Squelette", 45, 9, 5, 7, 35),
            (EnemyKind::Bandit, "Bandit", 55, 11, 4, 11, 40),
            (EnemyKind::Ogre, "Ogre", 90, 15, 7, 6, 70),
            (EnemyKind::Dragon, "Dragon de cendre", 200, 20, 10, 10, 250),
        ];
        for (kind, name, hp, attack, defense, speed, xp) in cases {
            let enemy = Enemy::new(kind);
            assert_eq!(enemy.kind, kind);
            assert_eq!(enemy.name(), name);
            assert_eq!(enemy.kind.to_string(), name);
            assert_eq!(enemy.max_hp(), hp);
            assert_eq!(enemy.current_hp(), hp);
            assert_eq!(enemy.attack_power(), attack);
            assert_eq!(enemy.defense(), defense);
            assert_eq!(enemy.speed(), speed);
            assert_eq!(enemy.crit_chance(), 5);
            assert_eq!(enemy.xp_reward, xp);
        }
    }

    #[test]
    fn enemy_entity_damage_and_npc_creation_work() {
        let mut enemy = Enemy::new(EnemyKind::Goblin);
        enemy.take_damage(10_000);
        assert_eq!(enemy.current_hp(), 0);
        assert!(!enemy.is_alive());

        let npc = Npc::new(
            NpcId(1),
            "Ancien",
            vec!["Les ténèbres montent du Donjon…".into()],
        );
        assert_eq!(npc.id, NpcId(1));
        assert_eq!(npc.name, "Ancien");
        assert_eq!(npc.dialogue.len(), 1);
    }
}
