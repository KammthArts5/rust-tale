//! Exemple pédagogique : generics, trait objects (`dyn`) et enums.
//!
//! CONCEPT: trois façons de traiter le polymorphisme — générique
//! (monomorphisation), `dyn` (vtable à l'exécution) et enum fermé.
//! WHY: le jeu utilise des enums pour les variantes fermées (`InventoryItem`)
//! et `dyn` quand les implémentations sont ouvertes (`Box<dyn Consumable>`).
//! ALTERNATIVE: générique partout ; zéro coût runtime, mais interdit les
//! collections hétérogènes et duplique le code par type.
//! WARNING: `dyn Fighter` impose l'object safety : pas de méthode générique
//! ni de `Self` par valeur dans le trait (sinon erreur E0038).
//! EXERCICE: ajoute `fn compare<T: Fighter>(&self, other: &T)` au trait et
//! constate E0038, puis remplace `T` par `&dyn Fighter`.
//! RUST BOOK: ch. 10.1 (Generics), ch. 10.2 (Traits) et ch. 18.2 (Trait Objects).

trait Fighter {
    fn name(&self) -> &str;
    fn power(&self) -> u32;
}

struct Warrior;
struct Mage;

impl Fighter for Warrior {
    fn name(&self) -> &str {
        "Guerrier"
    }
    fn power(&self) -> u32 {
        14
    }
}

impl Fighter for Mage {
    fn name(&self) -> &str {
        "Mage"
    }
    fn power(&self) -> u32 {
        8
    }
}

// 1. GENERIC : une version par type concret, résolue à la compilation.
fn strike_generic<T: Fighter>(fighter: &T) -> String {
    format!(
        "{} frappe avec {} de force",
        fighter.name(),
        fighter.power()
    )
}

// 2. DYN : un seul code, dispatch à l'exécution via la vtable.
fn strike_dyn(fighter: &dyn Fighter) -> String {
    format!(
        "{} frappe avec {} de force",
        fighter.name(),
        fighter.power()
    )
}

// 3. ENUM : variantes fermées, match exhaustif, aucune allocation.
enum Class {
    Warrior,
    Mage,
}

impl Class {
    fn name(&self) -> &'static str {
        match self {
            Class::Warrior => "Guerrier",
            Class::Mage => "Mage",
        }
    }

    fn power(&self) -> u32 {
        match self {
            Class::Warrior => 14,
            Class::Mage => 8,
        }
    }
}

fn main() {
    let warrior = Warrior;
    let mage = Mage;

    // Generic : monomorphisé pour `Warrior` puis pour `Mage`.
    println!("{}", strike_generic(&warrior));
    println!("{}", strike_generic(&mage));

    // Dyn : collection hétérogène de types différents.
    let group: Vec<Box<dyn Fighter>> = vec![Box::new(Warrior), Box::new(Mage)];
    for fighter in &group {
        println!("{}", strike_dyn(fighter.as_ref()));
    }

    // Enum : pas de Box, match exhaustif garanti par le compilateur.
    let classes = [Class::Warrior, Class::Mage];
    for class in &classes {
        println!("{} frappe avec {} de force", class.name(), class.power());
    }

    println!("Récapitulatif : generics, dyn et enums comparés.");
}
