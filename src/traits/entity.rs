//! Contrat de base : toute entité vivante du jeu.
//!
//! // CONCEPT: un trait regroupe des méthodes que plusieurs types peuvent
//! implémenter ; les méthodes par défaut évitent de répéter du code.
//! // WHY: `Player` et `Enemy` partagent les PV sans hériter d'une classe :
//! ils délèguent à un `Character` et implémentent `Entity`.
//! // WARNING: implémenter `Entity` ne donne pas accès aux champs ; seuls les
//! accesseurs définis par le contrat sont utilisables via `dyn Entity`.
//! // RUST BOOK: ch. 10.2 (Traits: Defining Shared Behavior).

/// Toute entité possédant un nom, des PV courants et des PV maximum.
pub trait Entity {
    /// Nom affiché de l'entité.
    fn name(&self) -> &str;

    /// PV maximum effectifs de l'entité.
    fn max_hp(&self) -> u32;

    /// PV courants de l'entité.
    fn current_hp(&self) -> u32;

    /// Accès mutable aux PV courants (utilisé par les méthodes par défaut).
    fn current_hp_mut(&mut self) -> &mut u32;

    /// Vérifie si l'entité est en vie.
    ///
    /// CONCEPT: méthode par défaut = comportement partagé sans héritage de
    /// données. Chaque `impl` peut la redéfinir si nécessaire.
    fn is_alive(&self) -> bool {
        self.current_hp() > 0
    }

    /// Retire `amount` PV sans jamais passer sous zéro.
    ///
    /// WHY: `saturating_sub` évite un underflow et borne les dégâts à zéro.
    fn take_damage(&mut self, amount: u32) {
        let hp = self.current_hp_mut();
        *hp = hp.saturating_sub(amount);
    }

    /// Soigne sans dépasser le maximum.
    ///
    /// ```
    /// # use rust_tale::traits::Entity;
    /// # struct Dummy { hp: u32, max_hp: u32 }
    /// # impl Entity for Dummy {
    /// #     fn name(&self) -> &str { "Dummy" }
    /// #     fn max_hp(&self) -> u32 { self.max_hp }
    /// #     fn current_hp(&self) -> u32 { self.hp }
    /// #     fn current_hp_mut(&mut self) -> &mut u32 { &mut self.hp }
    /// # }
    /// let mut d = Dummy { hp: 10, max_hp: 20 };
    /// d.take_damage(5);       // méthode par défaut du trait Entity
    /// assert_eq!(d.current_hp(), 5);
    /// d.heal(1_000);
    /// assert_eq!(d.current_hp(), 20);
    /// ```
    fn heal(&mut self, amount: u32) {
        // WARNING: `self.max_hp()` emprunte `self` en partagé ; on termine cet
        // emprunt avant d'obtenir `&mut` via `current_hp_mut` (NLL).
        let max = self.max_hp();
        let hp = self.current_hp_mut();
        *hp = hp.saturating_add(amount).min(max);
    }
}

// ALTERNATIVE: une classe de base `Living` en Java/C++ ; en Rust on préfère
// la composition (`Character`) + un trait pour le comportement polymorphe.
// EXERCICE: ajouter une méthode par défaut `fn is_full_hp(&self) -> bool` qui
// renvoie `self.current_hp() == self.max_hp()`.

#[cfg(test)]
mod tests {
    use super::*;

    struct Dummy {
        hp: u32,
        max_hp: u32,
    }

    impl Entity for Dummy {
        fn name(&self) -> &str {
            "Dummy"
        }

        fn max_hp(&self) -> u32 {
            self.max_hp
        }

        fn current_hp(&self) -> u32 {
            self.hp
        }

        fn current_hp_mut(&mut self) -> &mut u32 {
            &mut self.hp
        }
    }

    #[test]
    fn take_damage_is_saturating() {
        let mut dummy = Dummy { hp: 10, max_hp: 20 };
        dummy.take_damage(10_000);
        assert_eq!(dummy.current_hp(), 0);
        assert!(!dummy.is_alive());
    }

    #[test]
    fn heal_is_capped_at_max_hp() {
        let mut dummy = Dummy { hp: 10, max_hp: 20 };
        dummy.take_damage(5);
        dummy.heal(1_000);
        assert_eq!(dummy.current_hp(), 20);
        assert!(dummy.is_alive());
    }

    #[test]
    fn damage_keeps_entity_alive_when_hp_remains() {
        let mut dummy = Dummy { hp: 12, max_hp: 20 };
        dummy.take_damage(3);
        assert_eq!(dummy.current_hp(), 9);
        assert!(dummy.is_alive());
        assert_eq!(dummy.name(), "Dummy");
        assert_eq!(dummy.max_hp(), 20);
    }
}
