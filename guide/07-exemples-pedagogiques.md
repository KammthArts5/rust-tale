[← Sommaire](../GUIDE.md)

# 7. Exemples pédagogiques

## 7.1 Pourquoi des exemples séparés ?

Le jeu mélange beaucoup de concepts. Les fichiers `examples/` isolent **un** concept à la fois, exécutables indépendamment :

```bash
cargo run --example 01_ownership
cargo run --example 04_generics_vs_dyn
```

Chaque exemple fait 60 à 120 lignes, entièrement commentées, et se termine par un `println!` récapitulatif.

## 7.2 Contenu des exemples

Chaque exemple vise un concept précis ; la colonne « À observer » dit où regarder :

| Fichier | Démontre | À observer |
|---------|----------|------------|
| `01_ownership.rs` | move, clone, borrow, `&mut` | erreurs commentées (E0382, E0502) |
| `02_structs_enums.rs` | structs, enums, `match`, `Option` | un mini-inventaire autonome |
| `03_traits.rs` | trait + impl + méthodes par défaut | `Entity`/`Combatant` minimalistes |
| `04_generics_vs_dyn.rs` | 3 versions d'une même fonction | generics, `dyn`, enum ; object safety |
| `05_lifetimes.rs` | références retournées, `Quest<'world>` | elision, `PhantomData` |
| `06_errors.rs` | `Result`, `?`, `thiserror`, `From` | une mini-sauvegarde qui échoue proprement |

> **À consulter** : les codes d'erreur commentés dans les exemples (`E0382`, `E0502`, `E0038`) sont détaillés au [§11](11-erreurs-compilateur.md), et la table [§14](14-correspondance-rust-book.md) relie chaque exemple au chapitre du Rust Book correspondant.

## 7.3 Exemple type — `04_generics_vs_dyn.rs`

```rust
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
```

> **EXERCICE** : ajouter une méthode générique `fn compare<T>(&self, other: &T)` au trait, constater l'erreur E0038 (voir [§11](11-erreurs-compilateur.md)), puis corriger avec `&dyn Fighter` ou `where Self: Sized`.

---

[← §6. Spécifications des modules](06-specifications/README.md) · [§8. Plan d'implémentation →](08-plan-implementation.md)
