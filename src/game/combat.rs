//! Combat tour par tour.
//!
//! // CONCEPT: `Combat` possède les ennemis et le journal, tandis que le
//! joueur est emprunté (`&mut Player`) à chaque round : pas de double
//! propriété des combattants.
//! // WHY: le hasard est injecté (`Dice<R>`) pour rejouer un combat seedé
//! à l'identique dans les tests ; aucune source globale n'est utilisée.
//! // ALTERNATIVE: un tour par événements/traits `Action` ; plus extensible,
//! mais inutile pour un MVP tour par tour dont les actions sont fermées.
//! // WARNING: valider l'action AVANT toute mutation (cible vivante, index
//! borné, cooldown) ; sinon une erreur consommerait le tour ou un objet.
//! // EXERCICE: ajouter une action `Defend` qui divise les dégâts du round
//! par deux et vérifier qu'elle ne consomme pas le cooldown de spéciale.
//! // RUST BOOK: ch. 6.2 (match), ch. 9.2 (Recoverable Errors) et ch. 10.2
//! (Trait Objects).

use rand::Rng;

use crate::errors::{CombatError, InventoryError, UseError};
use crate::game::entity::{CharacterClass, Enemy, Player};
use crate::items::InventoryItem;
use crate::systems::dice::Dice;
use crate::traits::{AttackOutcome, Combatant, Entity};

/// État d'un combat à la fin du dernier round joué.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombatState {
    /// Le combat continue (les deux camps ont des combattants vivants).
    Ongoing,
    /// Tous les ennemis sont morts.
    Victory,
    /// Le joueur est tombé à zéro PV.
    Defeat,
    /// Le joueur a réussi à fuir : aucun butin, aucune XP.
    Fled,
}

/// Action choisie par le joueur pour un round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombatAction {
    /// Attaque de base sur l'ennemi à l'index 0-based (morts compris).
    Attack(usize),
    /// Attaque spéciale de classe (cooldown de 3 tours).
    Special,
    /// Utilise le consommable à l'index 0-based du sac.
    UseItem(usize),
    /// Tente de fuir le combat.
    Flee,
}

/// État d'un combat tour par tour contre un ou plusieurs ennemis.
pub struct Combat {
    enemies: Vec<Enemy>,
    /// Numéro du round courant (0 avant le premier round).
    round: u32,
    /// Vrai si le joueur a gagné l'initiative (≥ tous les ennemis).
    player_first: bool,
    state: CombatState,
    log: Vec<String>,
}

impl Combat {
    /// Jet d'initiative avec le RNG injecté : d20 + vitesse pour le joueur
    /// et pour chaque ennemi. Le joueur agit en premier si son score est
    /// ≥ celui du meilleur ennemi ; sinon les ennemis agissent avant lui
    /// lors du premier round (géré par `play_round`).
    pub fn new<R: Rng>(enemies: Vec<Enemy>, player: &Player, dice: &mut Dice<R>) -> Self {
        let player_initiative = dice.d20() + player.speed();
        let best_enemy_initiative = enemies
            .iter()
            .map(|enemy| dice.d20() + enemy.speed())
            .max()
            .unwrap_or(0);
        Self {
            enemies,
            round: 0,
            player_first: player_initiative >= best_enemy_initiative,
            state: CombatState::Ongoing,
            log: Vec::new(),
        }
    }

    /// Joue un round complet : (ennemis si initiative adverse au round 1),
    /// action du joueur, puis tours des ennemis vivants, puis fin de round.
    /// Retourne les messages du round. Les erreurs de ciblage/action ne
    /// consomment pas le tour : elles sont retournées avant toute mutation.
    pub fn play_round<R: Rng>(
        &mut self,
        player: &mut Player,
        action: CombatAction,
        dice: &mut Dice<R>,
    ) -> std::result::Result<Vec<String>, CombatError> {
        if self.state != CombatState::Ongoing {
            return Err(CombatError::ActionUnavailable);
        }
        if !player.is_alive() {
            return Err(CombatError::AttackerIncapacitated);
        }

        // Validation complète avant toute mutation : une erreur ne consomme
        // ni le tour ni de consommable.
        match action {
            CombatAction::Attack(index) => {
                let enemy = self.enemies.get(index).ok_or(CombatError::InvalidTarget)?;
                if !enemy.is_alive() {
                    return Err(CombatError::TargetDead);
                }
            }
            CombatAction::Special => {
                if player.special_cooldown > 0 {
                    return Err(CombatError::ActionUnavailable);
                }
                if !self.enemies.iter().any(|enemy| enemy.is_alive()) {
                    return Err(CombatError::InvalidTarget);
                }
            }
            CombatAction::UseItem(index) => match player.inventory.items().get(index) {
                None => return Err(CombatError::Item(InventoryError::InvalidIndex)),
                Some(InventoryItem::Consumable(_)) => {}
                Some(_) => return Err(CombatError::Item(UseError::NotConsumable.into())),
            },
            CombatAction::Flee => {}
        }

        let mut messages = Vec::new();

        // Initiative du round 1 : les ennemis frappent avant le joueur.
        if self.round == 0 && !self.player_first {
            messages.extend(self.enemies_act(player, dice));
            if !player.is_alive() {
                self.state = CombatState::Defeat;
                self.log.extend(messages.iter().cloned());
                return Ok(messages);
            }
        }

        match action {
            CombatAction::Attack(index) => {
                let outcome = resolve_attack(dice, &*player, &mut self.enemies[index]);
                messages.push(format!(
                    "{} attaque {} : {} dégâts{}.",
                    player.name(),
                    self.enemies[index].name(),
                    outcome.damage,
                    if outcome.crit { " (critique)" } else { "" }
                ));
            }
            CombatAction::Special => {
                let index = self
                    .enemies
                    .iter()
                    .position(|enemy| enemy.is_alive())
                    .ok_or(CombatError::InvalidTarget)?;
                let damage = special_damage(&*player, &self.enemies[index]);
                self.enemies[index].take_damage(damage);
                player.special_cooldown = 3;
                messages.push(format!(
                    "{} utilise {} sur {} : {} dégâts.",
                    player.name(),
                    special_name(player.class),
                    self.enemies[index].name(),
                    damage
                ));
            }
            CombatAction::UseItem(index) => {
                let message = player.use_item(index)?;
                messages.push(message);
            }
            CombatAction::Flee => {
                let enemy_max_speed = self
                    .enemies
                    .iter()
                    .filter(|enemy| enemy.is_alive())
                    .map(|enemy| enemy.speed())
                    .max()
                    .unwrap_or(0);
                let chance = flee_chance(player, enemy_max_speed);
                if dice.percent(chance) {
                    self.state = CombatState::Fled;
                } else {
                    messages.push("Fuite échouée.".into());
                }
            }
        }

        // Les ennemis ripostent, sauf si le joueur a fui.
        if self.state == CombatState::Ongoing {
            messages.extend(self.enemies_act(player, dice));
        }

        // Fin de round : horloge, cooldown et détection des états terminaux.
        self.round += 1;
        if player.special_cooldown > 0 {
            player.special_cooldown -= 1;
        }
        if self.state == CombatState::Ongoing && self.enemies.iter().all(|enemy| !enemy.is_alive())
        {
            self.state = CombatState::Victory;
        } else if self.state == CombatState::Ongoing && !player.is_alive() {
            self.state = CombatState::Defeat;
        }

        self.log.extend(messages.iter().cloned());
        Ok(messages)
    }

    /// Tours des ennemis vivants, par vitesse décroissante (ordre du `Vec` à
    /// égalité). Chaque ennemi vivant attaque le joueur ; on s'arrête s'il meurt.
    fn enemies_act<R: Rng>(&mut self, player: &mut Player, dice: &mut Dice<R>) -> Vec<String> {
        let mut messages = Vec::new();
        let mut order: Vec<usize> = (0..self.enemies.len()).collect();
        // `sort_by_key` est stable : à vitesse égale, l'ordre du Vec est gardé.
        order.sort_by_key(|&index| std::cmp::Reverse(self.enemies[index].speed()));
        for index in order {
            let enemy = &mut self.enemies[index];
            if !enemy.is_alive() || !player.is_alive() {
                continue;
            }
            let outcome = resolve_attack(dice, &*enemy, &mut *player);
            messages.push(format!(
                "{} attaque : {} dégâts{}.",
                enemy.name(),
                outcome.damage,
                if outcome.crit { " (critique)" } else { "" }
            ));
        }
        messages
    }

    /// État courant du combat.
    pub fn state(&self) -> CombatState {
        self.state
    }

    /// Ennemis du combat, dans leur ordre initial (index 0-based).
    pub fn enemies(&self) -> &[Enemy] {
        &self.enemies
    }

    /// Journal cumulé des messages de tous les rounds joués.
    pub fn log(&self) -> &[String] {
        &self.log
    }

    /// XP des ennemis vaincus (à n'utiliser qu'en cas de `Victory`).
    pub fn total_xp(&self) -> u32 {
        self.enemies
            .iter()
            .filter(|enemy| !enemy.is_alive())
            .map(|enemy| enemy.xp_reward)
            .sum()
    }
}

/// Nom français de l'attaque spéciale de chaque classe (table §4.2).
fn special_name(class: CharacterClass) -> &'static str {
    match class {
        CharacterClass::Warrior => "Frappe puissante",
        CharacterClass::Mage => "Boule de feu",
        CharacterClass::Rogue => "Attaque sournoise",
    }
}

/// Chance de fuite en pourcentage : `40 + vitesse_joueur − vitesse_ennemi_max`,
/// bornée dans `[10, 90]`.
fn flee_chance(player: &Player, enemy_max_speed: u32) -> u32 {
    // WHY: `u32` déborderait sous zéro si l'ennemi est beaucoup plus rapide.
    let raw = 40i64 + i64::from(player.speed()) - i64::from(enemy_max_speed);
    raw.clamp(10, 90) as u32
}

/// Résout une attaque de base avec aléa (critique), hors trait `Combatant`.
fn resolve_attack<R: Rng>(
    dice: &mut Dice<R>,
    attacker: &dyn Combatant,
    defender: &mut dyn Combatant,
) -> AttackOutcome {
    let crit = dice.percent(attacker.crit_chance());
    let base = attacker.base_damage_against(defender);
    let damage = if crit { base.saturating_mul(2) } else { base };
    defender.take_damage(damage);
    AttackOutcome { damage, crit }
}

/// Dégâts de la spéciale de classe (sans jet de critique, cf. table §4.4).
/// La cible est le premier ennemi vivant (cf. `play_round`).
fn special_damage(player: &Player, target: &Enemy) -> u32 {
    match player.class {
        CharacterClass::Warrior | CharacterClass::Rogue => {
            player.base_damage_against(target).saturating_mul(2)
        }
        CharacterClass::Mage => player.attack_power().max(1), // ignore la défense
    }
}

// ALTERNATIVE: lancer le critique avec `rand::rng()` directement dans
// `resolve_attack` ; plus court, mais impossible à rejouer en test.
// WARNING: un spécial de Mage utilise `attack_power()` (bonus d'arme inclus)
// et non `base_damage_against` : ne pas "corriger" en soustrayant la défense.
// EXERCICE: ajouter `Combat::status_line()` affichant les PV de chaque ennemi
// et vérifier qu'elle ne consomme aucun hasard.
// RUST BOOK: ch. 4.2 (References and Borrowing) et ch. 18.2 (Trait Objects).

#[cfg(test)]
mod tests {
    use rand::{SeedableRng, rngs::StdRng};

    use super::*;
    use crate::errors::CombatError;
    use crate::game::entity::EnemyKind;
    use crate::items::InventoryItem;

    fn seeded(seed: u64) -> Dice<StdRng> {
        Dice::new(StdRng::seed_from_u64(seed))
    }

    fn play_seeded(seed: u64) -> (CombatState, Vec<String>) {
        let mut dice = seeded(seed);
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        let mut combat = Combat::new(vec![Enemy::new(EnemyKind::Goblin)], &player, &mut dice);
        let mut log = Vec::new();
        while combat.state() == CombatState::Ongoing {
            let messages = combat
                .play_round(&mut player, CombatAction::Attack(0), &mut dice)
                .expect("Attack(0) valide tant que le combat continue");
            log.extend(messages);
        }
        (combat.state(), log)
    }

    #[test]
    fn seeded_combat_is_reproducible() {
        assert_eq!(play_seeded(42), play_seeded(42));
        let (state, _) = play_seeded(7);
        assert!(matches!(state, CombatState::Victory | CombatState::Defeat));
        assert_eq!(play_seeded(42).0, CombatState::Victory);
    }

    #[test]
    fn initiative_decides_who_acts_first_on_round_one() {
        let mut dice = seeded(1);
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        player.character.speed = 1_000;
        let mut enemy = Enemy::new(EnemyKind::Goblin);
        enemy.character.hp = 1;
        let mut combat = Combat::new(vec![enemy], &player, &mut dice);

        let messages = combat
            .play_round(&mut player, CombatAction::Attack(0), &mut dice)
            .expect("action valide");
        assert_eq!(combat.state(), CombatState::Victory);
        assert_eq!(messages.len(), 1);
        assert!(messages[0].starts_with("Aria attaque"));
        assert_eq!(player.current_hp(), player.max_hp());
    }

    #[test]
    fn slower_player_can_die_before_acting_on_round_one() {
        let mut dice = seeded(1);
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        player.character.hp = 1;
        let mut enemy = Enemy::new(EnemyKind::Dragon);
        enemy.character.speed = 1_000;
        let mut combat = Combat::new(vec![enemy], &player, &mut dice);

        let messages = combat
            .play_round(&mut player, CombatAction::Attack(0), &mut dice)
            .expect("le round se termine par la défaite");
        assert_eq!(combat.state(), CombatState::Defeat);
        assert_eq!(messages.len(), 1);
        assert!(messages[0].starts_with("Dragon de cendre attaque"));
        assert_eq!(combat.enemies()[0].current_hp(), 200);
        assert_eq!(combat.round, 0);
    }

    #[test]
    fn enemies_act_by_descending_speed_and_keep_vec_order_on_ties() {
        let mut dice = seeded(3);
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        player.character.speed = 1_000;
        let mut goblin_a = Enemy::new(EnemyKind::Goblin);
        goblin_a.character.name = "Gobelin A".into();
        let mut goblin_b = Enemy::new(EnemyKind::Goblin);
        goblin_b.character.name = "Gobelin B".into();
        let wolf = Enemy::new(EnemyKind::Wolf);
        let mut combat = Combat::new(vec![goblin_a, wolf, goblin_b], &player, &mut dice);

        // Utiliser une potion est une action valide sans tuer d'ennemi.
        let messages = combat
            .play_round(&mut player, CombatAction::UseItem(1), &mut dice)
            .expect("potion valide");
        let wolf_pos = messages
            .iter()
            .position(|m| m.starts_with("Loup attaque"))
            .expect("le loup agit");
        let goblin_a_pos = messages
            .iter()
            .position(|m| m.starts_with("Gobelin A attaque"))
            .expect("le gobelin A agit");
        let goblin_b_pos = messages
            .iter()
            .position(|m| m.starts_with("Gobelin B attaque"))
            .expect("le gobelin B agit");
        assert!(wolf_pos < goblin_a_pos);
        assert!(goblin_a_pos < goblin_b_pos);
    }

    #[test]
    fn enemies_stop_acting_once_the_player_is_dead() {
        let mut dice = seeded(5);
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        player.character.hp = 1;
        player.character.speed = 1_000;
        let mut wolf = Enemy::new(EnemyKind::Wolf);
        wolf.character.hp = 1_000;
        wolf.character.max_hp = 1_000;
        let goblin = Enemy::new(EnemyKind::Goblin);
        let mut combat = Combat::new(vec![wolf, goblin], &player, &mut dice);

        let messages = combat
            .play_round(&mut player, CombatAction::Attack(0), &mut dice)
            .expect("le round se termine par la défaite");
        assert_eq!(combat.state(), CombatState::Defeat);
        assert_eq!(messages.len(), 2);
        assert!(messages[0].starts_with("Aria attaque"));
        assert!(messages[1].starts_with("Loup attaque"));
        assert!(!messages.iter().any(|m| m.contains("Gobelin")));
    }

    #[test]
    fn special_damage_matches_class_formulas() {
        let warrior = Player::new("W", CharacterClass::Warrior);
        let rogue = Player::new("R", CharacterClass::Rogue);
        let mut mage = Player::new("M", CharacterClass::Mage);
        let dragon = Enemy::new(EnemyKind::Dragon);

        assert_eq!(special_damage(&warrior, &dragon), 8);
        assert_eq!(special_damage(&rogue, &dragon), 2);
        assert_eq!(special_damage(&mage, &dragon), 8);

        mage.equip_item(0).expect("épée de départ équipable");
        assert_eq!(mage.attack_power(), 13);
        assert_eq!(special_damage(&mage, &dragon), 13);
    }

    #[test]
    fn special_targets_first_living_enemy_and_respects_cooldown() {
        let mut dice = seeded(11);
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        player.character.speed = 1_000;
        let mut dragon = Enemy::new(EnemyKind::Dragon);
        dragon.character.hp = 1_000;
        dragon.character.max_hp = 1_000;
        dragon.character.attack = 0;
        let mut combat = Combat::new(vec![dragon], &player, &mut dice);

        let messages = combat
            .play_round(&mut player, CombatAction::Special, &mut dice)
            .expect("spéciale disponible");
        assert!(messages[0].contains("Frappe puissante"));
        assert_eq!(combat.enemies()[0].current_hp(), 992);
        assert_eq!(player.special_cooldown, 2);
        assert_eq!(combat.state(), CombatState::Ongoing);

        let before = combat.enemies()[0].current_hp();
        let result = combat.play_round(&mut player, CombatAction::Special, &mut dice);
        assert!(matches!(result, Err(CombatError::ActionUnavailable)));
        assert_eq!(combat.enemies()[0].current_hp(), before);
        assert_eq!(combat.round, 1);

        combat
            .play_round(&mut player, CombatAction::Attack(0), &mut dice)
            .expect("attaque valide");
        assert_eq!(player.special_cooldown, 1);
        combat
            .play_round(&mut player, CombatAction::Attack(0), &mut dice)
            .expect("attaque valide");
        assert_eq!(player.special_cooldown, 0);

        let messages = combat
            .play_round(&mut player, CombatAction::Special, &mut dice)
            .expect("spéciale de nouveau disponible au round 4");
        assert!(messages[0].contains("Frappe puissante"));
        assert_eq!(player.special_cooldown, 2);
    }

    #[test]
    fn special_skips_dead_enemies() {
        let mut dice = seeded(13);
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        player.character.speed = 1_000;
        let mut goblin = Enemy::new(EnemyKind::Goblin);
        goblin.character.hp = 0;
        let wolf = Enemy::new(EnemyKind::Wolf);
        let mut combat = Combat::new(vec![goblin, wolf], &player, &mut dice);

        let messages = combat
            .play_round(&mut player, CombatAction::Special, &mut dice)
            .expect("premier vivant ciblé");
        assert!(messages[0].contains("sur Loup"));
        assert_eq!(combat.enemies()[0].current_hp(), 0);
        assert_eq!(combat.enemies()[1].current_hp(), 0);
        assert_eq!(combat.state(), CombatState::Victory);
    }

    #[test]
    fn invalid_actions_do_not_mutate_or_consume_a_round() {
        let mut dice = seeded(17);
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        player.character.speed = 1_000;
        let mut dead = Enemy::new(EnemyKind::Goblin);
        dead.character.hp = 0;
        let goblin = Enemy::new(EnemyKind::Goblin);
        let mut combat = Combat::new(vec![dead, goblin], &player, &mut dice);

        assert!(matches!(
            combat.play_round(&mut player, CombatAction::Attack(5), &mut dice),
            Err(CombatError::InvalidTarget)
        ));
        assert!(matches!(
            combat.play_round(&mut player, CombatAction::Attack(0), &mut dice),
            Err(CombatError::TargetDead)
        ));
        assert!(matches!(
            combat.play_round(&mut player, CombatAction::UseItem(99), &mut dice),
            Err(CombatError::Item(InventoryError::InvalidIndex))
        ));
        assert!(matches!(
            combat.play_round(&mut player, CombatAction::UseItem(0), &mut dice),
            Err(CombatError::Item(InventoryError::Use(
                UseError::NotConsumable
            )))
        ));
        assert_eq!(combat.round, 0);
        assert_eq!(player.inventory.len(), 3);
        assert_eq!(combat.enemies()[1].current_hp(), 30);
    }

    #[test]
    fn terminal_combat_and_dead_player_are_rejected() {
        let mut dice = seeded(19);
        let mut dead_player = Player::new("Aria", CharacterClass::Warrior);
        dead_player.character.hp = 0;
        let mut combat = Combat::new(vec![Enemy::new(EnemyKind::Goblin)], &dead_player, &mut dice);
        assert!(matches!(
            combat.play_round(&mut dead_player, CombatAction::Flee, &mut dice),
            Err(CombatError::AttackerIncapacitated)
        ));

        let mut player = Player::new("Aria", CharacterClass::Warrior);
        let mut weak = Enemy::new(EnemyKind::Goblin);
        weak.character.hp = 1;
        let mut combat = Combat::new(vec![weak], &player, &mut dice);
        combat
            .play_round(&mut player, CombatAction::Attack(0), &mut dice)
            .expect("victoire en un coup");
        assert_eq!(combat.state(), CombatState::Victory);
        assert_eq!(combat.total_xp(), 20);
        assert!(matches!(
            combat.play_round(&mut player, CombatAction::Attack(0), &mut dice),
            Err(CombatError::ActionUnavailable)
        ));
    }

    #[test]
    fn use_item_heals_consumes_and_reports() {
        let mut dice = seeded(23);
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        player.character.speed = 1_000;
        player.take_damage(50);
        let mut enemy = Enemy::new(EnemyKind::Goblin);
        enemy.character.speed = 0;
        let mut combat = Combat::new(vec![enemy], &player, &mut dice);

        let messages = combat
            .play_round(&mut player, CombatAction::UseItem(1), &mut dice)
            .expect("potion valide");
        assert!(messages[0].contains("Potion de soin rend 30 PV."));
        assert_eq!(player.inventory.len(), 2);
        assert_eq!(player.inventory.count_named(crate::items::POTION_NAME), 1);
        assert!(player.current_hp() > 70);
        assert!(player.current_hp() <= 120);
    }

    #[test]
    fn flee_chance_formula_is_clamped() {
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        assert_eq!(flee_chance(&player, 9), 39);
        assert_eq!(flee_chance(&player, 0), 48);
        player.character.speed = 0;
        assert_eq!(flee_chance(&player, 500), 10);
        player.character.speed = 500;
        assert_eq!(flee_chance(&player, 0), 90);
    }

    #[test]
    fn flee_success_skips_enemy_retaliation_and_failure_does_not() {
        let mut saw_success = false;
        let mut saw_failure = false;
        for seed in 0..200 {
            let mut dice = seeded(seed);
            let mut player = Player::new("Aria", CharacterClass::Warrior);
            player.character.speed = 100; // chance bornée à 90 %
            let enemy = Enemy::new(EnemyKind::Goblin);
            let mut combat = Combat::new(vec![enemy], &player, &mut dice);
            let messages = combat
                .play_round(&mut player, CombatAction::Flee, &mut dice)
                .expect("fuite toujours valide");
            match combat.state() {
                CombatState::Fled => {
                    saw_success = true;
                    assert_eq!(player.current_hp(), player.max_hp());
                    assert!(messages.is_empty());
                }
                CombatState::Ongoing => {
                    saw_failure = true;
                    assert!(messages.iter().any(|m| m.contains("Fuite échouée")));
                    assert!(player.current_hp() < player.max_hp());
                }
                other => panic!("état inattendu après fuite : {other:?}"),
            }
            if saw_success && saw_failure {
                break;
            }
        }
        assert!(saw_success && saw_failure);
    }

    #[test]
    fn combat_log_accumulates_round_messages() {
        let mut dice = seeded(29);
        let mut player = Player::new("Aria", CharacterClass::Warrior);
        player.character.speed = 1_000;
        let mut enemy = Enemy::new(EnemyKind::Goblin);
        enemy.character.hp = 1_000;
        enemy.character.max_hp = 1_000;
        enemy.character.attack = 0;
        let mut combat = Combat::new(vec![enemy], &player, &mut dice);

        let first = combat
            .play_round(&mut player, CombatAction::Attack(0), &mut dice)
            .expect("attaque valide");
        let second = combat
            .play_round(&mut player, CombatAction::Attack(0), &mut dice)
            .expect("attaque valide");
        assert_eq!(combat.log().len(), first.len() + second.len());
        assert_eq!(&combat.log()[..first.len()], first.as_slice());
        assert_eq!(&combat.log()[first.len()..], second.as_slice());
    }

    #[test]
    fn potion_item_blueprint_is_preserved_in_inventory() {
        // Vérifie que l'inventaire contient bien des consommables utilisables
        // en combat sans downcast.
        let player = Player::new("Aria", CharacterClass::Warrior);
        assert!(matches!(
            player.inventory.items()[1],
            InventoryItem::Consumable(_)
        ));
    }
}
