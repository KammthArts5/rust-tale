//! Exemple pédagogique : structs, enums, match et Option.
//!
//! CONCEPT: une `struct` regroupe des données nommées ; un `enum` ferme la
//! liste des variantes possibles ; `match` force à toutes les traiter.
//! WHY: `Option<Item>` exprime l'absence éventuelle d'un objet sans `null`.
//! ALTERNATIVE: des chaînes libres pour le type d'objet ; moins sûr, car
//! une faute de frappe passerait à la compilation.
//! WARNING: `match` doit rester exhaustif : ajouter une variante à `ItemKind`
//! provoque une erreur de compilation tant qu'elle n'est pas traitée.
//! EXERCICE: ajoutez `Armor { defense: u32 }` à `ItemKind` et complétez
//! `describe` pour afficher sa défense.
//! RUST BOOK: ch. 5 (Using Structs) et ch. 6 (Enums and Pattern Matching).

#[derive(Debug, Clone, PartialEq, Eq)]
enum ItemKind {
    Weapon { attack: u32 },
    Potion { heal: u32 },
    Quest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Item {
    name: String,
    kind: ItemKind,
}

impl Item {
    fn new(name: &str, kind: ItemKind) -> Self {
        Self {
            name: name.into(),
            kind,
        }
    }

    fn describe(&self) -> String {
        match &self.kind {
            ItemKind::Weapon { attack } => format!("{} (arme, +{} ATQ)", self.name, attack),
            ItemKind::Potion { heal } => format!("{} (potion, +{} PV)", self.name, heal),
            ItemKind::Quest => format!("{} (objet de quête)", self.name),
        }
    }
}

struct Inventory {
    items: Vec<Item>,
    capacity: usize,
}

impl Inventory {
    fn new(capacity: usize) -> Self {
        Self {
            items: Vec::new(),
            capacity,
        }
    }

    fn add(&mut self, item: Item) -> Result<(), &'static str> {
        if self.items.len() >= self.capacity {
            return Err("Inventaire plein");
        }
        self.items.push(item);
        Ok(())
    }

    fn take(&mut self, index: usize) -> Option<Item> {
        if index < self.items.len() {
            Some(self.items.remove(index))
        } else {
            None
        }
    }
}

fn main() {
    let mut bag = Inventory::new(2);
    let sword = Item::new("Épée rouillée", ItemKind::Weapon { attack: 5 });
    let potion = Item::new("Potion de soin", ItemKind::Potion { heal: 30 });
    let key = Item::new("Clé de la crypte", ItemKind::Quest);

    assert!(bag.add(sword).is_ok());
    assert!(bag.add(potion).is_ok());
    assert_eq!(bag.add(key), Err("Inventaire plein"));

    for (index, item) in bag.items.iter().enumerate() {
        println!("{index}. {}", item.describe());
    }

    match bag.take(1) {
        Some(item) => println!("Retiré : {}", item.describe()),
        None => println!("Index invalide."),
    }
    println!("Reste : {} objet(s).", bag.items.len());
    println!("Récapitulatif : structs, enums, match et Option maîtrisés.");
}
