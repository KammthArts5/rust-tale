//! Exemple pédagogique : ownership, borrowing et mutation en Rust.
//!
//! CONCEPT: une valeur a un seul propriétaire ; emprunter (`&`) permet de la
//! lire, emprunter mutuellement (`&mut`) permet de la modifier sans la déplacer.
//! RUST BOOK: ch. 4 (Understanding Ownership).

/// Potion minimaliste pour illustrer un type qui possède un `String`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Potion {
    name: String,
    heal: u32,
}

impl Potion {
    /// Crée une potion ; `impl Into<String>` accepte `&str` comme `String`.
    fn new(name: impl Into<String>, heal: u32) -> Self {
        Self {
            name: name.into(),
            heal,
        }
    }
}

/// Consomme la potion : la valeur est **déplacée** dans la fonction.
/// CONCEPT: après l'appel, l'appelant ne possède plus `potion`.
fn consume(potion: Potion) -> u32 {
    potion.heal
}

/// Lit la potion sans la déplacer.
/// WHY: `&Potion` évite un clone coûteux quand on veut seulement lire.
fn peek(potion: &Potion) -> &str {
    &potion.name
}

/// Modifie la potion en place via un emprunt exclusif.
/// WARNING: un seul `&mut` à la fois ; impossible d'avoir `&` et `&mut`
/// simultanément sur la même valeur.
fn boost(potion: &mut Potion, bonus: u32) {
    potion.heal += bonus;
}

// ALTERNATIVE: `#[derive(Copy)]` est impossible ici car `String` n'est pas `Copy`.
// EXERCICE: essayez `consume(potion); peek(&potion);` : le compilateur signale
// E0382 (utilisation d'une valeur déplacée).
// EXERCICE: essayez `let name = &potion.name; boost(&mut potion, 5);` : le
// compilateur signale E0502 (emprunt partagé encore actif pendant `&mut`).

fn main() {
    // 1. Move : `potion` est transférée dans `consume`.
    let potion = Potion::new("Potion de soin", 30);
    let name = peek(&potion);
    println!("Avant consommation : {name} (+{} PV)", potion.heal);
    let healed = consume(potion);
    // WARNING: `potion` est inutilisable après le move (E0382).
    println!("Move : {healed} PV rendus.");

    // 2. Clone : deux exemplaires indépendants du même objet.
    let original = Potion::new("Élixir", 15);
    let copie = original.clone();
    let total = consume(original) + consume(copie);
    println!("Clone : deux potions consommées, {total} PV au total.");

    // 3. Emprunt mutable : on modifie sans déplacer.
    let mut improved = Potion::new("Potion améliorée", 10);
    boost(&mut improved, 5);
    assert_eq!(improved.heal, 15);
    println!(
        "&mut : {} vaut désormais {} PV.",
        improved.name, improved.heal
    );

    println!("Récapitulatif : move, clone, borrow et &mut maîtrisés.");
}
