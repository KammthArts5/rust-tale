//! Exemple pédagogique : traits, implémentations et méthodes par défaut.
//!
//! CONCEPT: un trait définit un contrat de comportement ; une méthode par
//! défaut fournit un code commun que chaque type peut redéfinir.
//! RUST BOOK: ch. 10.2 (Traits: Defining Shared Behavior).

/// Contrat minimal d'une entité vivante, miroir simplifié du vrai `Entity`.
trait Entity {
    fn hp(&self) -> u32;
    fn hp_mut(&mut self) -> &mut u32;
    fn max_hp(&self) -> u32;

    // Méthode par défaut : commune à tous les types, sans duplication.
    fn is_alive(&self) -> bool {
        self.hp() > 0
    }

    fn take_damage(&mut self, amount: u32) {
        let hp = self.hp_mut();
        *hp = hp.saturating_sub(amount);
    }

    fn heal(&mut self, amount: u32) {
        let max = self.max_hp();
        let hp = self.hp_mut();
        *hp = hp.saturating_add(amount).min(max);
    }
}

/// Supertrait : tout `Combatant` doit d'abord être une `Entity`.
///
/// WHY: `Combatant: Entity` garantit l'accès aux PV dans les méthodes par
/// défaut, sans héritage de données.
trait Combatant: Entity {
    fn attack_power(&self) -> u32;
    fn defense(&self) -> u32;

    // Valeur par défaut, redéfinissable par un type particulier.
    fn crit_chance(&self) -> u32 {
        5
    }

    // CONCEPT: `&dyn Combatant` garde la méthode object-safe et accepte
    // n'importe quel combattant sans monomorphisation.
    fn damage_against(&self, target: &dyn Combatant) -> u32 {
        self.attack_power().saturating_sub(target.defense()).max(1)
    }
}

struct Hero {
    hp: u32,
    max_hp: u32,
    attack: u32,
    defense: u32,
}

impl Entity for Hero {
    fn hp(&self) -> u32 {
        self.hp
    }
    fn hp_mut(&mut self) -> &mut u32 {
        &mut self.hp
    }
    fn max_hp(&self) -> u32 {
        self.max_hp
    }
}

impl Combatant for Hero {
    fn attack_power(&self) -> u32 {
        self.attack
    }
    fn defense(&self) -> u32 {
        self.defense
    }
    // `crit_chance` n'est pas redéfinie : le héros utilise les 5 % par défaut.
}

// ALTERNATIVE: hériter d'une classe `Character` ; en Rust on préfère la
// composition (`struct Hero { character: Character, … }`) + des traits.
// WARNING: ajouter une méthode générique `<T: Combatant>` dans `Combatant`
// casserait l'object safety de `&dyn Combatant` (erreur E0038).
// EXERCICE: créez un type `Goblin` et redéfinissez `crit_chance` à 15 %.

fn main() {
    let mut hero = Hero {
        hp: 30,
        max_hp: 40,
        attack: 14,
        defense: 8,
    };
    let target = Hero {
        hp: 30,
        max_hp: 30,
        attack: 6,
        defense: 2,
    };

    let as_dyn: &dyn Combatant = &target;
    let dealt = hero.damage_against(as_dyn);
    println!(
        "Le héros infligerait {dealt} dégâts (crit {} %).",
        hero.crit_chance()
    );

    let taken = target.damage_against(&hero);
    hero.take_damage(taken);
    println!(
        "Il subit {taken} dégâts : {}/{} PV (vivant : {}).",
        hero.hp(),
        hero.max_hp(),
        hero.is_alive()
    );

    hero.heal(1_000);
    assert_eq!(hero.hp(), hero.max_hp());
    println!("Après soin : {}/{} PV.", hero.hp(), hero.max_hp());
    println!("Récapitulatif : traits, méthodes par défaut et supertrait maîtrisés.");
}
