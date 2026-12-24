[← Sommaire](../GUIDE.md)

# 4. Exemples pédagogiques

Les fiches du [§3](03-concepts-rust.md) ont posé chaque notion sur un extrait court ; ce chapitre les fait tourner dans des programmes complets et autonomes (`cargo run --example …`). Tu peux les lire et les lancer sans connaître le détail du jeu : ils reprennent son vocabulaire, mais chacun se suffit à lui-même. Le [§5](05-conception-du-jeu.md) enchaîne ensuite avec les règles du jeu réel.

## <a id="sec-4.1"></a>4.1 Pourquoi des exemples séparés ?

Le jeu mélange beaucoup de concepts. Les fichiers `examples/` isolent **un** concept à la fois, exécutables indépendamment :

```bash
cargo run --example 01_ownership
cargo run --example 04_generics_vs_dyn
```

Chaque exemple fait 60 à 120 lignes, entièrement commentées, et se termine par un `println!` récapitulatif.

## <a id="sec-4.2"></a>4.2 Contenu des exemples

Chaque exemple vise un concept précis ; la colonne « À observer » dit où regarder :

| Fichier | Démontre | À observer |
|---------|----------|------------|
| [`01_ownership.rs`](../examples/01_ownership.rs) | move, clone, borrow, `&mut` | erreurs commentées (E0382, E0502) |
| [`02_structs_enums.rs`](../examples/02_structs_enums.rs) | structs, enums, `match`, `Option` | un mini-inventaire autonome |
| [`03_traits.rs`](../examples/03_traits.rs) | trait + impl + méthodes par défaut | `Entity`/`Combatant` minimalistes |
| [`04_generics_vs_dyn.rs`](../examples/04_generics_vs_dyn.rs) | 3 versions d'une même fonction | generics, `dyn`, enum ; object safety |
| [`05_lifetimes.rs`](../examples/05_lifetimes.rs) | références retournées, `Quest<'world>` | elision, `PhantomData` |
| [`06_errors.rs`](../examples/06_errors.rs) | `Result`, `?`, `thiserror`, `From` | une mini-sauvegarde qui échoue proprement |

Le tableau de bord du [§8](08-plan-implementation.md) indique à quelle phase lancer chaque exemple.

> **À consulter** : les codes d'erreur commentés dans les exemples (`E0382`, `E0502`, `E0038`) sont détaillés au [§11](11-erreurs-compilateur.md), et la table [§14](14-correspondance-rust-book.md) relie chaque exemple au chapitre du Rust Book correspondant.

## <a id="sec-4.3"></a>4.3 Exemple type — `04_generics_vs_dyn.rs`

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

## <a id="sec-4.4"></a>4.4 Les exercices disséminés dans le code

> **Tu peux sauter cette sous-section en première lecture** : le tableau ci-dessous est un index de référence, à consulter quand tu travailleras le code avec le plan.

Au-delà des exemples, **tout le code du jeu contient des exercices** : chaque `// EXERCICE:` est annoté juste à l'endroit du fichier où il se réalise. Le tableau ci-dessous les rassemble ; pour les aborder dans l'ordre du projet, suis les blocs « À toi de jouer » du plan ([§8](08-plan-implementation.md)). Difficulté indiquée par le nombre d'étoiles.

**Traits, erreurs et génériques**

| Fichier | Exercice | Piste / résultat attendu |
|---------|----------|--------------------------|
| [`errors.rs`](../src/errors.rs) | ⭐ Ajouter un variant `Timeout` à `CombatError` | Observer les `match` exhaustifs à mettre à jour (E0004) |
| [`traits/entity.rs`](../src/traits/entity.rs) | ⭐ Ajouter la méthode par défaut `is_full_hp()` | `self.current_hp() == self.max_hp()` : une méthode par défaut ne s'appuie que sur le contrat |
| [`traits/item.rs`](../src/traits/item.rs) | ⭐⭐ Ajouter `ItemBlueprint::OffHand` | Le `match` de `items/mod.rs` ne compile plus tant que le variant n'est pas géré |
| [`traits/combatant.rs`](../src/traits/combatant.rs) | ⭐⭐ Redéfinir `crit_chance` pour un type `Boss` | Vérifier que la méthode par défaut n'est plus appelée pour ce type |
| [`traits/dynamic.rs`](../src/traits/dynamic.rs) | ⭐ Remplacer `BoxedEquippable` par `Box<dyn Equippable>` | Le code compilé est identique : l'alias n'est que de la lisibilité |
| [`prelude.rs`](../src/prelude.rs) | ⭐ Ajouter `Inventory` au prelude | Vérifier qu'aucun nom n'entre en conflit avec les imports explicites des exemples |
| [`systems/dice.rs`](../src/systems/dice.rs) | ⭐⭐ Ajouter `roll_advantage(sides)` | Deux dés, garder le maximum ; borne supérieure vérifiée par un test seedé |
| [`examples/03_traits.rs`](../examples/03_traits.rs) | ⭐ Créer un type `Goblin` redéfinissant `crit_chance` à 15 % | Un `impl` suffit, aucune modification du trait |
| [`examples/04_generics_vs_dyn.rs`](../examples/04_generics_vs_dyn.rs) | ⭐⭐ Ajouter `fn compare<T: Fighter>` au trait | Constate l'erreur E0038, puis corrige avec `&dyn Fighter` |

**Objets, entités et inventaire**

| Fichier | Exercice | Piste / résultat attendu |
|---------|----------|--------------------------|
| [`items/armor.rs`](../src/items/armor.rs) | ⭐ Ajouter un casque (`Head`, +2 DEF) en copiant le fichier | Le slot `Head` existe déjà dans `EquipmentSlot` ; seul l'objet est à créer |
| [`items/weapon.rs`](../src/items/weapon.rs) | ⭐⭐ Ajouter `Weapon::two_handed` (slot `OffHand`) | Vérifier qu'`Inventory::equip` remplace bien l'ancien objet du slot |
| [`items/amulet.rs`](../src/items/amulet.rs) | ⭐⭐ Créer une amulette maudite (bonus négatif) | Vérifier que les PV courants sont bornés après déséquipement |
| [`items/consumable.rs`](../src/items/consumable.rs) | ⭐ Créer `Potion::new("Élixir", 60)` | Le soin est plafonné aux PV maximum effectifs |
| [`items/quest_item.rs`](../src/items/quest_item.rs) | ⭐ Ajouter un objet de quête « Lettre scellée » | Vérifier qu'il occupe un emplacement de l'inventaire |
| [`items/mod.rs`](../src/items/mod.rs) | ⭐⭐ Ajouter un consommable « Antidote » | Sans toucher à `Item` : un variant de `InventoryItem` et son blueprint suffisent |
| [`game/inventory.rs`](../src/game/inventory.rs) | ⭐ Ajouter `Inventory::capacity()` | Test de bord : `Inventory::new(0)` puis `add` → `InventoryError::Full` |
| [`game/entity.rs`](../src/game/entity.rs) | ⭐⭐⭐ Ajouter une classe `Paladin` | Stats de base + gains par niveau, puis tests de création et de level-up |
| [`examples/02_structs_enums.rs`](../examples/02_structs_enums.rs) | ⭐ Ajouter `Armor { defense: u32 }` à `ItemKind` | Compléter `describe` : le `match` non exhaustif guide la modification |

**Combat, quêtes et monde**

| Fichier | Exercice | Piste / résultat attendu |
|---------|----------|--------------------------|
| [`game/combat.rs`](../src/game/combat.rs) | ⭐ Ajouter `Combat::status_line()` | Les PV de chaque ennemi, sans consommer de hasard — testable sans I/O |
| [`game/combat.rs`](../src/game/combat.rs) | ⭐⭐ Ajouter une action `Defend` | Dégâts du round divisés par deux ; le cooldown de spéciale reste intact |
| [`game/quest.rs`](../src/game/quest.rs) | ⭐⭐ Ajouter un objectif `Visit { location: LocationId(6) }` | Vérifier `progress_ratio` après chaque événement |
| [`game/quest.rs`](../src/game/quest.rs) | ⭐⭐⭐ Ajouter une quête « Explorateur » | Trois objectifs `Visit` ; la moyenne `progress_ratio` n'atteint 1.0 qu'à la fin |
| [`game/world.rs`](../src/game/world.rs) | ⭐⭐ Ajouter une zone « Marais » (id 7) | Reliée aux Routes par l'ouest ; symétrie aller-retour vérifiée en test |
| [`game/world.rs`](../src/game/world.rs) | ⭐⭐ Ajouter `World::neighbors(&self, id)` | Itérateur de `(Direction, &Location)` ; tester la symétrie sur ce résultat |

**I/O, sauvegarde et point d'entrée**

| Fichier | Exercice | Piste / résultat attendu |
|---------|----------|--------------------------|
| [`systems/input.rs`](../src/systems/input.rs) | ⭐ Ajouter l'alias « examiner » pour `Look` | Plus un test de casse ; la normalisation gère déjà accents et majuscules |
| [`systems/input.rs`](../src/systems/input.rs) | ⭐⭐⭐ Ajouter « nord-est » | Combiner deux déplacements ; réfléchir à l'évolution de `Direction` |
| [`game/mod.rs`](../src/game/mod.rs) | ⭐⭐ Ajouter une commande `rest` au Village | +20 PV une seule fois par visite ; indisponible en combat |
| [`game/mod.rs`](../src/game/mod.rs) | ⭐⭐ Ajouter un compteur de tours de jeu | Affiché dans `render` ; augmente aussi pendant les rounds de combat |
| [`systems/save.rs`](../src/systems/save.rs) | ⭐⭐ Ajouter un champ `saved_at` au DTO | Un ancien fichier sans ce champ doit rester refusé proprement |
| [`main.rs`](../src/main.rs) | ⭐⭐ Ajouter l'option `--nouvelle-partie` | Ignore `save.json` ; comparer le démarrage avec et sans fichier |

**Exemples autonomes**

| Fichier | Exercice | Piste / résultat attendu |
|---------|----------|--------------------------|
| [`examples/01_ownership.rs`](../examples/01_ownership.rs) | ⭐ `consume(potion); peek(&potion);` | Le compilateur signale E0382 (valeur déplacée) |
| [`examples/01_ownership.rs`](../examples/01_ownership.rs) | ⭐ `let name = &potion.name; boost(&mut potion, 5);` | E0502 : l'emprunt partagé est encore actif pendant le `&mut` |
| [`examples/05_lifetimes.rs`](../examples/05_lifetimes.rs) | ⭐⭐ Garder `quest` après `drop(world)` | Le borrow checker refuse (E0505) : la référence ne survit pas aux données |
| [`examples/06_errors.rs`](../examples/06_errors.rs) | ⭐⭐ Ajouter `SaveError::Corrupt(String)` | Le propager depuis une validation, puis l'afficher en français |

> **À consulter** : les codes d'erreur cités ici (E0004, E0038, E0382, E0502, E0505) sont annotés avec de vrais messages du compilateur au [§11](11-erreurs-compilateur.md).

---

[← §3. Concepts Rust illustrés](03-concepts-rust.md) · [§5. Conception du jeu →](05-conception-du-jeu.md)
