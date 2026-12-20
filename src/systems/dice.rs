//! Dés et hasard, injectable pour les tests.
//!
//! // CONCEPT: `Dice<R: Rng>` est générique sur la source de hasard ; le
//! compilateur monomorphise une version par type de générateur.
//! // WHY: injecter le RNG (`StdRng::seed_from_u64`) rend les combats et les
//! butins reproductibles en test, sans variable globale.
//! // ALTERNATIVE: appeler directement `rand::rng()` dans le code de jeu ;
//! plus court, mais impossible à rejouer précisément en test.
//! // WARNING: chaque méthode prend `&mut self` : tirer un nombre consomme
//! l'état du générateur.
//! // RUST BOOK: ch. 10.1 (Generic Data Types) et ch. 10.2 (Traits).

use rand::Rng;

/// Source de hasard typée : possède son générateur (`StdRng` en production
/// et dans les tests seedés). Aucun appel à `rand::rng()` global ici.
///
/// ```
/// use rust_tale::systems::dice::Dice;
/// use rand::{rngs::StdRng, SeedableRng};
///
/// let mut dice = Dice::new(StdRng::seed_from_u64(42));
/// let roll = dice.d20();
/// assert!((1..=20).contains(&roll));
/// ```
pub struct Dice<R: Rng> {
    rng: R,
}

impl<R: Rng> Dice<R> {
    /// Enveloppe un générateur de hasard existant.
    pub fn new(rng: R) -> Self {
        Self { rng }
    }

    /// Lance un dé à 20 faces (résultat dans `1..=20`).
    pub fn d20(&mut self) -> u32 {
        self.roll(20)
    }

    /// Lance un dé à 100 faces (résultat dans `1..=100`).
    pub fn d100(&mut self) -> u32 {
        self.roll(100)
    }

    /// Lance un dé à `sides` faces.
    ///
    /// Un dé à 0 ou 1 face renvoie toujours `1` (`sides.max(1)`).
    pub fn roll(&mut self, sides: u32) -> u32 {
        self.rng.random_range(1..=sides.max(1))
    }

    /// Lance `n` dés à `sides` faces et renvoie leur somme.
    pub fn roll_n(&mut self, n: u32, sides: u32) -> u32 {
        (0..n).map(|_| self.roll(sides)).sum()
    }

    /// Jet de pourcentage : vrai avec `chance` % de probabilité.
    ///
    /// La valeur est bornée à `100` par `chance.min(100)`.
    pub fn percent(&mut self, chance: u32) -> bool {
        self.roll(100) <= chance.min(100)
    }
}

// EXERCICE: ajouter `roll_advantage(sides)` qui lance deux dés et garde le
// maximum, puis vérifier la borne supérieure dans un test seedé.

#[cfg(test)]
mod tests {
    use rand::{SeedableRng, rngs::StdRng};

    use super::*;

    #[test]
    fn seeded_dice_sequences_are_identical() {
        let mut left = Dice::new(StdRng::seed_from_u64(42));
        let mut right = Dice::new(StdRng::seed_from_u64(42));
        for _ in 0..1000 {
            assert_eq!(left.d20(), right.d20());
        }
    }

    #[test]
    fn roll_20_stays_in_range() {
        let mut dice = Dice::new(StdRng::seed_from_u64(42));
        for _ in 0..1000 {
            let roll = dice.roll(20);
            assert!((1..=20).contains(&roll));
        }
    }

    #[test]
    fn d100_and_d20_stay_in_range() {
        let mut dice = Dice::new(StdRng::seed_from_u64(7));
        for _ in 0..100 {
            assert!((1..=100).contains(&dice.d100()));
            assert!((1..=20).contains(&dice.d20()));
        }
    }

    #[test]
    fn roll_n_sums_dice_and_handles_zero() {
        let mut dice = Dice::new(StdRng::seed_from_u64(42));
        assert_eq!(dice.roll_n(0, 6), 0);
        for _ in 0..100 {
            let total = dice.roll_n(3, 6);
            assert!((3..=18).contains(&total));
        }
    }

    #[test]
    fn percent_handles_extremes() {
        let mut dice = Dice::new(StdRng::seed_from_u64(42));
        assert!(!dice.percent(0));
        assert!(dice.percent(100));
        assert!(dice.percent(1_000));
    }

    #[test]
    fn zero_sided_die_returns_one() {
        let mut dice = Dice::new(StdRng::seed_from_u64(42));
        assert_eq!(dice.roll(0), 1);
    }
}
