[← Sommaire](../GUIDE.md)

# 3. Concepts Rust illustrés

**Sommaire des fiches**

- [3.1 Ownership — le socle](#sec-3.1)
- [3.2 Borrowing — prêter sans donner](#sec-3.2)
- [3.3 Lifetimes — des références qui restent valides](#sec-3.3)
- [3.4 Structs et `impl`](#sec-3.4)
- [3.5 Enums — des types somme](#sec-3.5)
- [3.6 Pattern matching](#sec-3.6)
- [3.7 Traits — les contrats](#sec-3.7)
- [3.8 Generics — le polymorphisme à coût nul](#sec-3.8)
- [3.9 Trait objects — le polymorphisme dynamique](#sec-3.9)
- [3.10 Modules et visibilité](#sec-3.10)
- [3.11 Gestion d'erreurs](#sec-3.11)
- [3.12 Derive et traits standards](#sec-3.12)
- [3.13 Interior mutability — et pourquoi on l'évite ici](#sec-3.13)
- [3.14 Récapitulatif : concept → fichier → exemple](#sec-3.14)

Chaque fiche ci-dessous présente un concept Rust, l'illustre avec du code **du projet**, puis le relie au fichier réel de la section 7 où il vit. Les fiches se lisent indépendamment, mais elles suivent un ordre logique : posséder ([§3.1](#sec-3.1)), prêter ([§3.2](#sec-3.2)), garantir la validité ([§3.3](#sec-3.3)), structurer et modéliser ([§3.4](#sec-3.4) à [§3.6](#sec-3.6)), partager des comportements ([§3.7](#sec-3.7) à [§3.9](#sec-3.9)), organiser le code ([§3.10](#sec-3.10)), gérer les erreurs ([§3.11](#sec-3.11)) et enfin les mécanismes de confort ([§3.12](#sec-3.12), [§3.13](#sec-3.13)). Les exemples emploient déjà le vocabulaire du jeu (`Character`, `World`, `Command`, `InventoryItem`…) : tu peux suivre une fiche sans connaître le détail du projet. Une fois les fiches parcourues, les exemples autonomes du [§4](04-exemples-pedagogiques.md), juste après, reprennent chaque notion de façon exécutable (`cargo run --example …`) ; la conception du jeu est présentée en [§5](05-conception-du-jeu.md), son architecture en [§6](06-architecture.md) et ses modules en [§7](07-specifications/README.md).

> **À consulter** : si un terme technique échappe, le glossaire ([§13](13-glossaire.md)) le définit ; la table [§14](14-correspondance-rust-book.md) relie chaque fiche au chapitre du Rust Book, la FAQ ([§15](15-faq.md)) répond aux questions fréquentes et le [§16](16-auto-evaluation.md) te permet de t'auto-évaluer.

## <a id="sec-3.1"></a>3.1 Ownership — le socle

La règle d'ownership est le fondement du langage : tout le reste — emprunts, lifetimes, choix de conception — en découle. La voici :

**Définition.** Chaque valeur a **un seul propriétaire** à un instant donné. Quand le propriétaire sort de portée, la valeur est libérée (`Drop`). Assigner une valeur à une autre variable la **déplace** (move) — sauf si le type est `Copy`.

```rust
pub struct Weapon {
    pub name: String,   // String : possédée (allouée sur le tas)
    pub attack: u32,    // u32 : Copy
}

fn main() {
    let sword = Weapon { name: String::from("Épée rouillée"), attack: 5 };

    let player_weapon = sword;           // MOVE : sword n'est plus valide
    // println!("{}", sword.name);       // ❌ E0382: use of moved value

    let attack = player_weapon.attack;    // u32 est Copy : copie d'un champ
    let attack_copy = attack;             // copie : attack reste valide
}
```

**Pourquoi cette règle existe.** Rust n'a pas de ramasse-miettes : dès que le propriétaire d'une valeur sort de portée, la mémoire est libérée, de façon déterministe. C'est la règle du propriétaire unique qui permet au compilateur de garantir l'absence de double libération et d'usage après libération, sans aucune vérification à l'exécution. (Les fuites restent possibles si tu les provoques volontairement — `Box::leak`, `std::mem::forget`, un cycle de `Rc` — mais elles ne surviennent jamais « par accident » tant que les règles d'ownership et d'emprunt sont respectées.)

**Sous le capot : pile et tas.** `Weapon` est posé sur la pile, mais son champ `name: String` possède un tampon alloué sur le tas. Déplacer la struct copie les pointeurs et la longueur (quelques octets), **pas** le tampon — et le propriétaire unique garantit qu'un seul responsable libérera ce tampon, exactement une fois, en fin de portée. Une copie profonde ne se produit donc que si tu l'écris explicitement (`clone`) : c'est toute l'économie du modèle.

**Copy vs Clone — la distinction à retenir.** Les deux produisent des copies ; ils ne se distinguent que par la manière :

| | `Copy` | `Clone` |
|--|--------|---------|
| Copie | implicite (à l'assignation, à l'appel de fonction) | explicite (`valeur.clone()`) |
| Types concernés | « plats » : entiers, booléens, `char`, tuples et structs de `Copy` | presque tout : `String`, `Vec`, les structs du jeu |
| Lien entre eux | impliquer `Copy` exige `Clone` | un type peut être `Clone` sans être `Copy` (`String` !) |

Concrètement, `let b = a;` **déplace** un type `Clone` non-`Copy` (comme `String`) mais **copie** un type `Copy` (comme `u32`). C'est pourquoi le code du jeu passe partout par `&` et clone rarement : cloner un `String` alloue sur le tas, copier un `u32` ne coûte rien.

**Dans le jeu.** Cette règle structure tout :
- l'inventaire **possède** ses objets (ils vivent dans un `Vec<InventoryItem>`, et meurent avec lui) ;
- retirer un objet du sac (`Inventory::remove`) le **déplace** vers l'appelant : le sac ne peut plus s'en servir — c'est ainsi que `Player::use_item` sort une potion de l'inventaire avant de la consommer ([§7.7](07-specifications/07.07-game-entity.md)) ;
- `Player` possède `Character` et `Inventory`, et `Enemy` possède son propre `Character` : chaque donnée a exactement un responsable.

**Pièges.**

```rust
fn consume(potion: Potion) { /* prend possession de l'objet */ }
fn peek(potion: &Potion) { /* simple lecture */ }

// ❌ Utiliser après move
let potion = Potion::new("Soin", 30);
consume(potion);              // potion est déplacée dans consume()
// potion.clone();            // ❌ E0382 : use of moved value

// ✅ Emprunter si l'on veut garder l'objet
let potion = Potion::new("Soin", 30);
peek(&potion);
peek(&potion);                // toujours valide

// ✅ Ou cloner explicitement si l'on veut deux exemplaires indépendants
let potion = Potion::new("Soin", 30);
let potion2 = potion.clone();
consume(potion);
consume(potion2);
```

> Précision sur l'exemple : `consume` prend la valeur par move ; dans le vrai jeu, `Consumable::consume` prend `self: Box<Self>` (voir [§3.9](#sec-3.9)), et `Potion` dérive `Clone` (voir [§7.6](07-specifications/07.06-items.md)). Cloner avant de consommer crée donc bien deux exemplaires indépendants.

> **RUST BOOK** : ch. 4.1 (What is Ownership?).
>
> **À consulter** : le code `E0382` est détaillé au [§11](11-erreurs-compilateur.md) ; le piège « je clone pour faire taire le compilateur » est au [§12.1](12-pieges-et-anti-patterns.md#sec-12.1), et la FAQ ([§15](15-faq.md)) dit quand `clone()` est acceptable.

## <a id="sec-3.2"></a>3.2 Borrowing — prêter sans donner

Déplacer une valeur à chaque lecture serait insupportable : Rust permet aussi d'**emprunter**, c'est-à-dire de donner un accès temporaire sans abandonner la propriété.

**Définition.** Un emprunt est une référence vers une valeur que tu possèdes toujours. Il prend deux formes :

- `&T` : emprunt **partagé** (lecture seule) — tu peux en prendre plusieurs en même temps ;
- `&mut T` : emprunt **exclusif** (lecture-écriture) — un seul à la fois, et aucun emprunt partagé simultané.

> **Règle** : à tout instant, soit *N* lecteurs, soit *1* écrivain. Jamais les deux.

**Pourquoi une règle si stricte ?** Parce qu'elle élimine d'un coup deux familles de bugs classiques des langages à pointeurs : muter une donnée pendant que quelqu'un la lit — l'itérateur qui pointe sur un `Vec` qu'on vient de réallouer, par exemple — et les incohérences de lecture. En imposant « soit N lecteurs, soit 1 écrivain », le compilateur garantit qu'aucune lecture ne peut observer une donnée à moitié modifiée, sans verrou ni vérification à l'exécution.

```rust
pub struct Player {
    pub character: Character,
    pub inventory: Inventory,
}

impl Player {
    // &self : lecture seule
    pub fn describe(&self) -> String {
        format!("{} ({} PV)", self.character.name, self.character.hp)
    }

    // &mut self : mutation
    pub fn lose_hp(&mut self, amount: u32) {
        self.character.hp = self.character.hp.saturating_sub(amount);
    }
}

fn main() {
    let mut player = Player::new("Aria", CharacterClass::Warrior);
    println!("{}", player.describe());   // &player
    player.lose_hp(10);                  // &mut player
    // Ici les deux emprunts ne se chevauchent pas.
}
```

> *Extrait pédagogique* : `describe` et `lose_hp` n'existent pas tels quels dans le code final — la lecture et la mutation des PV passent par le trait `Entity` (`current_hp`, `take_damage`, `heal`, [§7.2](07-specifications/07.02-traits-entity.md)). Les signatures et le mécanisme d'emprunt, eux, sont exacts.

**Le cas délicat : emprunts disjoints.** Dans le jeu, équiper un objet pose un problème de structure : l'inventaire vit **dans** le joueur, mais `Inventory::equip` a besoin d'informations sur le propriétaire (le nom, pour les messages des hooks, cf. [§7.4](07-specifications/07.04-traits-item.md)). Si les hooks recevaient tout le joueur, l'appel échouerait :

```rust
// ❌ (version hypothétique) si `Inventory::equip` prenait `&mut Player`
// pour appeler les hooks, l'appel suivant échouerait : le récepteur
// emprunte `self.inventory` en mutation, et l'argument ré-emprunterait
// `self` en entier → E0499.
// self.inventory.equip(index, self);

// ✅ Le code réel : les hooks ne reçoivent que le nom (`&str`), et
// l'emprunt est scindé champ par champ.
impl Player {
    pub fn equip_item(&mut self, index: usize) -> Result<String, InventoryError> {
        let Player { character, inventory, .. } = self;
        inventory.equip(index, &character.name)
    }
}
```

Le compilateur sait que `character` et `inventory` sont **deux champs différents** : il autorise `&character.name` (lecture) et `&mut inventory` (écriture) en même temps. Quant aux hooks, ils ne reçoivent que le nom et retournent leur message en valeur : c'est la décision détaillée en [§7.4](07-specifications/07.04-traits-item.md).

**Dans le jeu.** Deux exemples d'emprunts qui vivent bien ensemble :
- pendant un combat, les ennemis vivent dans un `Vec<Enemy>` séparé et le joueur est passé comme `&mut Player` aux actions : deux valeurs distinctes, donc aucun conflit ;
- de même, `Combat::play_round(&mut self, player: &mut Player, action, dice)` emprunte le combat et le joueur en même temps — permis, car ce sont deux valeurs différentes.

**Pièges.**

```rust
// ❌ E0502 : le MÊME champ est emprunté partagé puis muté
// (deux champs différents comme name et hp ne se gênent pas !)
let hp = &player.character.hp;        // emprunt partagé du champ hp
player.character.hp -= 10;            // ❌ mutable alors que hp vit encore
println!("{}", hp);

// ✅ Copier la valeur (u32 est Copy) pour terminer l'emprunt
let hp = player.character.hp;
player.character.hp -= 10;
println!("{}", hp);

// ✅ Ou réduire la portée de l'emprunt
{
    let hp = &player.character.hp;
    println!("{}", hp);
}
player.character.hp -= 10;
```

> **Détail qui explique les exemples ✅ :** un emprunt ne vit pas jusqu'à la fin du bloc, mais **de sa création à sa dernière utilisation** (règle dite « NLL », Non-Lexical Lifetimes). Dans le premier exemple, `hp` est lue par le `println!` *après* la mutation : l'emprunt est donc encore vivant à ce moment-là → erreur. Supprime ce `println!` et le même code compile : l'emprunt est terminé avant la mutation.

> **RUST BOOK** : ch. 4.2 (References and Borrowing).
>
> **À consulter** : `E0502` et `E0499` sont dans le tableau du [§11](11-erreurs-compilateur.md) ; le [§12.6](12-pieges-et-anti-patterns.md#sec-12.6) montre comment résoudre les conflits d'emprunt par l'architecture plutôt que par des conteneurs magiques.

## <a id="sec-3.3"></a>3.3 Lifetimes — des références qui restent valides

Emprunter pose une question nouvelle : combien de temps la référence reste-t-elle utilisable ? C'est exactement ce que vérifient les lifetimes.

**Définition.** Une lifetime est la **durée de validité** d'une référence : le compilateur vérifie qu'aucune référence ne survit aux données vers lesquelles elle pointe. La plupart du temps, tout est **inféré** — on parle d'« élision » — et tu n'écris des lifetimes explicites que quand le compilateur ne peut pas deviner.

**Cas réel du projet — retour de référence :**

```rust
use std::collections::HashMap;

pub struct World {
    locations: HashMap<LocationId, Location>,
}

impl World {
    // Le &Location retourné vit aussi longtemps que &self (règle d'élision).
    // Signature équivalente explicite :
    //   fn location<'a>(&'a self, id: LocationId) -> Option<&'a Location>
    pub fn location(&self, id: LocationId) -> Option<&Location> {
        self.locations.get(&id)
    }
}
```

`Option<T>` (expliqué en [§3.5](#sec-3.5)) signifie « soit une valeur de type `T`, soit rien » : ici, soit une référence vers le lieu, soit son absence. La différence entre `HashMap` et `BTreeMap` est expliquée avec les collections en [§3.12](#sec-3.12).

Cette signature dit aussi une chose utile : le `&Location` retourné est **branché sur `&self`**. Tant qu'un lieu est emprunté, le `World` ne peut pas être muté (pas d'ajout de lieu ni de PNJ), et cette référence ne peut pas survivre au `World` lui-même.

> **Ce qu'une lifetime n'est pas.** Écrire `'a` ne prolonge ni ne raccourcit la vie d'aucune valeur : les valeurs naissent et meurent selon leur portée, indépendamment des annotations. Une lifetime **décrit une relation** (« cette référence ne vivra pas plus longtemps que ces données ») que le compilateur vérifie ; c'est un outil de lecture, pas un outil de contrôle.

**Pourquoi le projet n'utilise pas `Quest<'world>` partout.** Une quête qui stockerait des `&'world Location` obligerait le `World` à vivre plus longtemps que les quêtes : la sauvegarde et la boucle de jeu se compliqueraient, pour très peu de bénéfice. Le projet utilise donc des **identifiants** (`LocationId(u32)`), comme la plupart des jeux (architecture ECS, « Entity Component System »). Les lifetimes restent pratiquées là où elles sont naturelles : dans les méthodes qui retournent des références.

**Variante pédagogique avancée** (uniquement dans `examples/05_lifetimes.rs`, pas dans le jeu) :

```rust
use std::marker::PhantomData;

// Types simplifiés pour que l'exemple soit autonome et compilable.
pub struct World;
pub struct Location { pub name: String }
pub enum EnemyKind { Goblin }

pub struct Quest<'world> {
    pub title: String,
    pub objectives: Vec<Objective<'world>>,
    // PhantomData dit au compilateur : « ce type utilise 'world »
    // sans stocker de donnée runtime supplémentaire.
    _world: PhantomData<&'world World>,
}

pub struct Objective<'world> {
    pub description: String,
    pub target: ObjectiveTarget<'world>,
    pub completed: bool,
}

pub enum ObjectiveTarget<'world> {
    Visit { location: &'world Location },
    Kill { kind: EnemyKind, required: u32, current: u32 },
}

impl<'world> Quest<'world> {
    pub fn visit_objective(&mut self, location: &'world Location) {
        self.objectives.push(Objective {
            description: format!("Visiter {}", location.name),
            target: ObjectiveTarget::Visit { location },
            completed: false,
        });
    }
}
```

Ici, le compilateur interdit de garder une `Quest` vivante après le `Location` qu'elle référence (donc après le `World` qui le possède).

**Pièges.**
- **E0106** : une lifetime manque sur un retour de référence — le compilateur ne peut pas deviner combien de temps la référence vit.
- **Retourner une référence vers une variable locale** : interdit, car la variable meurt à la fin de la fonction.
- **Écrire des lifetimes « partout »** : c'est le symptôme d'un design à revoir — préfère posséder les données ou utiliser des identifiants.

> **RUST BOOK** : ch. 10.3 (Validating References with Lifetimes).
>
> **À consulter** : `E0106` est au [§11](11-erreurs-compilateur.md) ; la FAQ ([§15](15-faq.md)) résume pourquoi les quêtes du projet préfèrent des identifiants à des lifetimes, et le [§12.6](12-pieges-et-anti-patterns.md#sec-12.6) en fait un remède général aux conflits d'emprunt.

## <a id="sec-3.4"></a>3.4 Structs et `impl`

Où met-on les méthodes en Rust, puisqu'il n'y a pas de classes ? À côté des données, dans un bloc `impl`.

**Définition.** Une `struct` regroupe des données nommées ; un bloc `impl` attache des méthodes **au type**. Il n'y a pas de « méthode dans la classe » : le comportement est écrit séparément des données, mais leur reste associé.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Character {
    pub name: String,
    pub hp: u32,
    pub max_hp: u32,
    pub attack: u32,
    pub defense: u32,
    pub speed: u32,
}

// NOTE: extrait pédagogique — dans le code final (§7.7), `Character` ne
// garde que ses données et `new` ; `heal` et `take_damage` sont fournis
// par le trait `Entity` (§7.2). Les deux méthodes ci-dessous n'existent
// pas dans le jeu : elles illustrent `&self` et `&mut self`.
impl Character {
    /// Fonction associée (pas de `self`) : le « constructeur » idiomatique.
    /// `max_hp` vient des stats de classe (cf. §5.2) ; les PV courants
    /// commencent au maximum.
    pub fn new(name: impl Into<String>, max_hp: u32, attack: u32, defense: u32, speed: u32) -> Self {
        Self {
            name: name.into(),   // impl Into<String> accepte &str ET String
            hp: max_hp,
            max_hp,
            attack,
            defense,
            speed,
        }
    }

    /// Méthode : reçoit `&self` (lecture seule).
    pub fn hp_ratio(&self) -> f64 {
        self.hp as f64 / self.max_hp as f64
    }

    /// Méthode : reçoit `&mut self` (mutation).
    pub fn restore_hp(&mut self, amount: u32) {
        self.hp = self.hp.saturating_add(amount).min(self.max_hp);
    }
}
```

**Points clés.**
- **`Self`** est un alias du type en cours d'implémentation.
- **`impl Into<String>`** est un raccourci d'écriture (du « sucre syntaxique ») pour `T: Into<String>` : la fonction accepte aussi bien une chaîne littérale (`&str`) qu'un `String`.
- La **mise à jour de struct** `Character { hp: 50, ..old_character }` reprend tous les champs de `old_character` sauf ceux cités explicitement (syntaxe `..`).
- **Pas de surcharge** : deux `fn heal` de signatures différentes dans le même `impl` sont interdites — pour varier le comportement, utilise des traits ([§3.7](#sec-3.7)).

**Trois formes de structs.** Le projet utilise les trois :

```rust
pub struct Weapon {              // nommée : champs nommés, le cas courant
    pub name: String,
    pub attack: u32,
}
pub struct LocationId(pub u32);  // tuple : un champ anonyme — le « newtype »
pub struct World;                // unit : aucun champ — marqueur de type (examples/05_lifetimes.rs)
```

La forme tuple est la façon idiomatique de créer un **identifiant typé** : `LocationId(1)` et un simple `u32` ne sont pas interchangeables, ce qui empêche de passer un identifiant de PNJ là où un identifiant de lieu est attendu — c'est exactement le mécanisme qu'utilisent les quêtes ([§7.10](07-specifications/07.10-game-quest.md)). Enfin, chaque champ porte sa propre visibilité, indépendamment du `pub` de la struct : dans le projet, `Player` expose ses champs en `pub` par simplicité ([§7.7](07-specifications/07.07-game-entity.md)), tandis que `Inventory` garde `items` et `equipped` privés et ne passe que par ses méthodes ([§7.8](07-specifications/07.08-game-inventory.md)) — l'encapsulation du [§3.10](#sec-3.10) appliquée aux données.

**Dans le jeu.** `Character` est **partagé par composition** entre `Player` et `Enemy` — c'est le cœur de la leçon « composition plutôt qu'héritage ». `Npc` n'a pas de PV : il ne contient que son identité et ses dialogues.

> **RUST BOOK** : ch. 5 (Using Structs to Structure Related Data).

## <a id="sec-3.5"></a>3.5 Enums — des types somme

« La commande saisie est un déplacement, ou une attaque, ou un dialogue… » En Java, tu modéliserais cela par une classe abstraite et des sous-classes ; Rust fait plus simple avec un seul type.

**Définition.** Un `enum` est une valeur qui est **exactement l'une** de plusieurs variantes, chaque variante pouvant porter des données — on parle de « type somme » ou d'« union discriminée ». C'est l'outil de prédilection de Rust pour modéliser un domaine.

Les dérivations `serde::Serialize` et `serde::Deserialize` que tu croises ci-dessous sont expliquées en [§3.12](#sec-3.12) et [§5.9](05-conception-du-jeu.md#sec-5.9).

```rust
/// Classe du joueur : détermine les statistiques de départ et la progression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CharacterClass {
    Warrior,
    Mage,
    Rogue,
}

/// Commandes interprétées depuis l'entrée utilisateur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Look,
    Status,
    Inventory,
    Quest,
    Go(Direction),
    Attack(usize),     // cible n° X
    Use(usize),        // objet n° X
    Equip(usize),      // objet n° X
    Unequip(EquipmentSlot), // emplacement à libérer
    Special,           // attaque spéciale de classe (en combat)
    Flee,
    Talk(String),      // nom du PNJ à qui parler
    Help,
    Save,
    Quit,
}

/// Événements du jeu qui font progresser les quêtes.
/// (défini dans `game/quest.rs`, ré-exporté par `game/mod.rs`)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameEvent {
    EnemyKilled(EnemyKind),
    ItemGained(String),
    LocationVisited(LocationId),
    NpcTalked(NpcId),
}
```

**Pourquoi pas de `null` ?** En Java ou en C#, une référence « non renseignée » existe à tout instant, et un seul oubli de vérification produit une exception à l'exécution. Rust n'a pas de `null` : l'absence est un cas à part entière, modélisé par l'enum standard `Option<T>`, qui vaut soit `Some(valeur)`, soit `None`. La conséquence décisive : une valeur de type `T` n'est **jamais** absente — seul un `Option<T>` peut l'être, et le compilateur oblige à traiter le cas `None` avant d'accéder à la valeur.

Le `match` ci-dessous sera détaillé en [§3.6](#sec-3.6) ; retiens pour l'instant qu'il sélectionne un cas selon des motifs.

```rust
use crate::traits::Item; // requis pour appeler `item.name()` sur `InventoryItem`

pub fn find_item(inventory: &Inventory, name: &str) -> Option<usize> {
    inventory.items().iter().position(|item| item.name() == name)
}

// Le compilateur OBLIGE à traiter None :
match find_item(&player.inventory, "Potion de soin") {
    Some(index) => println!("Trouvée à l'index {}", index),
    None => println!("Aucune potion en stock."),
}
```

`Result<T, E>` est aussi un enum : `Ok(T)` ou `Err(E)`. C'est pourquoi le `?` fonctionne partout (détail en [§3.11](#sec-3.11)).

Comme une struct, un enum peut avoir un bloc `impl` : le projet y implémente le trait `FromStr` pour `Direction` et `EquipmentSlot` ([§7.14](07-specifications/07.14-systems-input.md)), ce qui permet de convertir une saisie utilisateur en valeur de l'enum.

> **RUST BOOK** : ch. 6 (Enums and Pattern Matching).
>
> **À consulter** : le piège des types « stringly-typed » — représenter des variantes par des chaînes au lieu d'un `enum` — est au [§12.3](12-pieges-et-anti-patterns.md#sec-12.3).

## <a id="sec-3.6"></a>3.6 Pattern matching

Les enums seraient peu utiles sans l'outil qui les déplie : `match`. Tu l'as déjà croisé en [§3.5](#sec-3.5) ; voici sa fiche complète.

**Définition.** `match` compare une valeur à des motifs, et **doit couvrir tous les cas** — le compilateur vérifie cette exhaustivité. Plusieurs variantes utiles existent : `if let`, `while let`, `let ... else`, des gardes `if`, et des liaisons `@`.

```rust
pub fn describe_command(cmd: &Command) -> String {
    match cmd {
        Command::Look => "Observer les environs".into(),
        Command::Go(direction) => format!("Se déplacer vers {direction}"),
        Command::Attack(target) if *target == 0 => {
            "Attaquer la première cible".into()
        }
        Command::Attack(target) => format!("Attaquer la cible {target}"),
        Command::Use(index) => format!("Utiliser l'objet {index}"),
        Command::Equip(index) => format!("Équiper l'objet {index}"),
        Command::Unequip(slot) => format!("Déséquiper {slot}"),
        Command::Special => "Lancer la spéciale de classe".into(),
        Command::Talk(npc) => format!("Parler à {npc}"),
        Command::Flee => "Fuir le combat".into(),
        Command::Inventory => "Ouvrir l'inventaire".into(),
        Command::Quest => "Consulter le journal de quêtes".into(),
        Command::Status => "Voir la fiche du personnage".into(),
        Command::Help => "Afficher l'aide".into(),
        Command::Save => "Sauvegarder la partie".into(),
        Command::Quit => "Quitter".into(),
    }
}
```

**Déstructuration + gardes + `@` :**

```rust
match event {
    GameEvent::EnemyKilled(EnemyKind::Goblin) => println!("Un gobelin de moins !"),
    GameEvent::EnemyKilled(kind @ (EnemyKind::Dragon | EnemyKind::Ogre)) => {
        println!("Gros gibier : {kind:?}")
    }
    GameEvent::ItemGained(name) if name == "Herbe de lune" => {
        println!("Ingrédient de quête récupéré")
    }
    _ => {}
}
```

**Le vocabulaire des motifs**, en un tableau :

| Motif | Exemple | Signification |
|-------|---------|---------------|
| littéral | `1`, `"look"` | valeur exacte |
| variante | `Command::Go(direction)` | variante d'enum, en liant son contenu |
| intervalle | `1..=6`, `1..` | plage de valeurs |
| alternative | `Dragon \| Ogre` | l'un **ou** l'autre |
| liaison `@` | `kind @ (A \| B)` | teste **et** lie la valeur |
| garde | `Attack(t) if *t == 0` | condition supplémentaire |
| joker | `_`, `..` | « le reste », sans lier |
| tuple / struct | `(x, y)`, `Player { character, .. }` | déstructuration |

**Pourquoi l'exhaustivité est un cadeau.** Le jour où une commande s'ajoute à `Command` — disons une variante `Craft` —, le compilateur **liste tous les `match` qui ne couvrent pas la nouvelle variante** : impossible d'oublier un site. Dans la plupart des autres langages, un cas oublié se découvre à l'exécution, ou pas du tout. C'est la même logique que le type somme : le modèle évolue sous la surveillance du compilateur.

**Dans le jeu.** Le pattern matching pilote presque tout : le parsing des commandes, la résolution des actions de combat, la progression des objectifs de quête et l'affichage des objets.

> **RUST BOOK** : ch. 6.2 et ch. 19 (Patterns) dans l'édition actuelle.

## <a id="sec-3.7"></a>3.7 Traits — les contrats

En Java ou en C#, tu garantirais que plusieurs types savent faire la même chose avec une `interface`. Rust a son équivalent, plus flexible.

**Définition.** Un trait déclare des méthodes qu'un type **doit** fournir — ou qu'il hérite d'une implémentation par défaut. C'est l'équivalent d'une interface, en plus flexible.

```rust
/// Contrat minimal d'une entité vivante.
pub trait Entity {
    fn name(&self) -> &str;
    fn max_hp(&self) -> u32;
    fn current_hp(&self) -> u32;
    fn current_hp_mut(&mut self) -> &mut u32;

    /// Méthode par défaut : héritée sans héritage de données.
    fn is_alive(&self) -> bool {
        self.current_hp() > 0
    }

    fn take_damage(&mut self, amount: u32) {
        let hp = self.current_hp_mut();
        *hp = hp.saturating_sub(amount);
    }
}

/// Super-trait : tout Combatant EST un Entity.
pub trait Combatant: Entity {
    fn attack_power(&self) -> u32;
    fn defense(&self) -> u32;
    fn speed(&self) -> u32;
    fn crit_chance(&self) -> u32 { 5 }

    /// Dégâts déterministes. Le hasard (critiques) est géré par le
    /// système de combat, pas par le trait — plus facile à tester.
    fn base_damage_against(&self, target: &dyn Combatant) -> u32 {
        self.attack_power()
            .saturating_sub(target.defense())
            .max(1)
    }
}
```

> *Extrait simplifié* : le trait `Entity` complet ajoute une troisième méthode par défaut, `heal`, montrée en [§7.2](07-specifications/07.02-traits-entity.md) ; le principe reste le même.

**Points clés.**
- Un type peut implémenter **plusieurs traits** : pas de hiérarchie unique à respecter.
- Une méthode par défaut peut être **redéfinie** (override) par chaque implémentation.
- **Orphan rule** : tu ne peux implémenter un trait externe que pour un type local — ou un trait local pour un type externe. Cette règle évite les conflits entre crates.

| Cas | Autorisé ? |
|-----|-----------|
| `impl MonTrait for MonType` | ✅ |
| `impl TraitExterne for MonType` | ✅ |
| `impl MonTrait for TypeExterne` | ✅ |
| `impl TraitExterne for TypeExterne` | ❌ (orphan rule) |

**Un trait est un contrat, pas une classe de base.** Un trait ne contient **aucune donnée** : impossible d'y déclarer un champ. Les données vivent dans la struct (ici, `Character`), le comportement dans le trait — c'est la répartition propre à la composition. Corollaire : une méthode par défaut ne peut utiliser que les méthodes du contrat lui-même — `is_alive` repose sur `current_hp`, pas sur un champ `hp`.

**Supertrait.** `pub trait Combatant: Entity` signifie « tout `Combatant` est aussi un `Entity` » : il faut implémenter `Entity` pour implémenter `Combatant`, et une valeur `&dyn Combatant` est utilisable partout où `&dyn Entity` est attendue (conversions ascendantes — « upcasting » — stables depuis Rust 1.86 ; le repli pour 1.85 est décrit en [§11](11-erreurs-compilateur.md)).

**Quand utiliser une méthode par défaut ?** Quand l'algorithme est le même pour tous, mais repose sur des primitives que chaque type fournit (`is_alive` repose sur `current_hp`).

**Piège fréquent : le trait doit être importé.** Les méthodes d'un trait ne sont visibles que si le trait est dans la portée : sans `use crate::traits::Item;`, appeler `item.name()` sur un `InventoryItem` ne compile pas (`E0599`, voir [§11](11-erreurs-compilateur.md)), même si le type implémente bien le trait — c'est déjà croisé en [§3.5](#sec-3.5).

> **RUST BOOK** : ch. 10.2 (Traits: Defining Shared Behavior).
>
> **À consulter** : les erreurs de traits (`E0277`, `E0038`, `E0119`) sont au [§11](11-erreurs-compilateur.md), et le piège de l'abstraction prématurée — un trait avant deux implémentations réelles — est au [§12.4](12-pieges-et-anti-patterns.md#sec-12.4).

## <a id="sec-3.8"></a>3.8 Generics — le polymorphisme à coût nul

Écrire une version d'une fonction pour chaque type serait épuisant ; les génériques écrivent le code une seule fois, sans rien payer à l'exécution.

**Définition.** Un paramètre de type `T` rend une fonction ou un struct réutilisable pour tout type satisfaisant les bornes (`T: Trait`). À la compilation, Rust **monomorphise** : il génère une version spécialisée pour chaque type concret utilisé.

```rust
use std::io::{BufRead, Write};

use rand::Rng;

/// Source de hasard typée : le générateur est un paramètre de type.
/// CONCEPT: `R: Rng` = trait bound. La struct est générique sur la source
/// d'aléa → testable avec un générateur seedé, sans variable globale.
/// (extrait de `systems/dice.rs`, définition complète en §7.13)
pub struct Dice<R: Rng> {
    rng: R,
}

impl<R: Rng> Dice<R> {
    /// Construit un dé autour du générateur fourni.
    pub fn new(rng: R) -> Self {
        Self { rng }
    }

    /// Lance un dé à `sides` faces (résultat dans `1..=sides`).
    pub fn roll(&mut self, sides: u32) -> u32 {
        self.rng.random_range(1..=sides.max(1))
    }
}

impl Game {
    /// Boucle testable : entrée et sortie injectées en paramètres
    /// génériques (définition complète en §7.12).
    pub fn run_with(&mut self, reader: impl BufRead, output: impl Write) -> Result<()> {
        // ...
    }
}
```

**Trois écritures, deux sémantiques.** Pour un **paramètre**, `T: Clone` et `impl Clone` sont équivalents : le site d'appel choisit le type concret. Pour une **valeur de retour**, non — et c'est l'erreur la plus fréquente : `-> impl Clone` ne signifie pas « n'importe quel type Clone », mais « **un seul** type concret, fixé par le corps de la fonction, que l'appelant ne connaît que par son contrat ». C'est le bon outil quand le type exact est un détail d'implémentation ; c'est le mauvais choix si l'appelant doit choisir le type — alors, paramètre générique.

```rust
fn a<T: Clone + Debug>(x: T) -> T { x.clone() }         // bornes multiples avec +
fn b<T>(x: T) -> T where T: Clone + Debug { x.clone() } // where : mêmes bornes, plus lisible
fn c(x: impl Clone) -> impl Clone { x }                 // argument générique ;
                                                        // retour = UN type concret
```

**Monomorphisation — ce que fait le compilateur :**

```text
fn identity<T>(x: T) -> T { x }
        │
        ├── identity::<u32>    (code généré pour u32)
        └── identity::<String> (code généré pour String)
```

**Dans le jeu.** Trois usages concrets :
- `Dice<R: Rng>` ([§7.13](07-specifications/07.13-systems-dice.md)) : les dés acceptent n'importe quel générateur, donc un générateur seedé pour des tests reproductibles ;
- `Combat::new<R: Rng>` ([§7.9](07-specifications/07.09-game-combat.md)) et `Game::run_with(&mut self, reader: impl BufRead, output: impl Write)` ([§7.12](07-specifications/07.12-game-mod.md)) : combat et boucle de jeu tournent sans terminal réel, avec une entrée, une sortie et un hasard injectés ;
- `Character::new(name: impl Into<String>, …)` ([§7.7](07-specifications/07.07-game-entity.md)) : les appels passent aussi bien une chaîne littérale qu'un `String`.

> **RUST BOOK** : ch. 10.1 (Generic Data Types).

## <a id="sec-3.9"></a>3.9 Trait objects — le polymorphisme dynamique

Il reste un cas que les génériques ne couvrent pas : celui où tu ne connais pas le type concret au moment d'écrire le code — une collection qui mélange des types différents, par exemple. Rust le résout avec `dyn Trait`.

**Définition.** `dyn Trait` désigne « un type quelconque qui implémente `Trait` », dont la taille n'est pas connue à la compilation. On l'utilise donc toujours derrière un pointeur : `&dyn Trait`, `Box<dyn Trait>`, `Rc<dyn Trait>` ou `Arc<dyn Trait>`.

```rust
// Extraits réels de `game/inventory.rs` (définitions complètes en §7.6 et §7.8).

/// Les emplacements d'équipement contiennent N'IMPORTE QUEL équipement :
/// une arme, une armure, une amulette… types différents, même collection.
pub struct Inventory {
    items: Vec<InventoryItem>,
    // BTreeMap (et non HashMap) : ordre déterministe, utile pour les tests et la sauvegarde.
    equipped: BTreeMap<EquipmentSlot, BoxedEquippable>,
    capacity: usize,
}

/// Le sac mélange équipements, consommables et objets de quête : c'est
/// l'enum de trait objects du projet (les alias `BoxedEquippable` et
/// `BoxedConsumable` sont définis en §7.5).
pub enum InventoryItem {
    Equippable(BoxedEquippable),
    Consumable(BoxedConsumable),
    Quest(QuestItem),
}
```

Le choix `BTreeMap` plutôt que `HashMap` est détaillé avec les collections en [§3.12](#sec-3.12).

**Représentation mémoire :**

```text
&dyn Trait (fat pointer)              Box<dyn Trait> (pointeur possédé)
┌──────────────┬──────────────┐       ┌──────────────┬──────────────┐
│ data ptr     │ vtable ptr   │       │ heap ptr     │ vtable ptr   │
└──────┬───────┴──────┬───────┘       └──────┬───────┴──────┬───────┘
       │              │                      │              │
       ▼              ▼                      ▼              ▼
  données sur     table des            données sur     table des
  la stack        méthodes             le tas          méthodes
```

**Le prix du `dyn`.** Chaque appel via un trait object passe par la vtable : une indirection de plus qu'un appel statique — invisible pour un jeu tour par tour, réelle pour du code très chaud. La règle pratique du projet : si le type concret est connu à la compilation, préfère le type direct ou le générique ([§3.8](#sec-3.8)) ; garde `dyn` pour les collections hétérogènes et les frontières ouvertes — l'inventaire, l'I/O injectée.

**Object safety — le piège n°1.** Un trait ne peut devenir `dyn Trait` que si toutes ses méthodes sont « object-safe » :

```rust
pub trait Bad {
    // ❌ Méthode générique → trait non object-safe
    fn compare<T>(&self, other: &T) -> bool;
}

pub trait Good {
    // ✅ Paramètre dyn → object-safe
    fn compare(&self, other: &dyn Entity) -> bool;

    // ✅ Méthode générique tolérée si réservée aux types Sized
    fn generic_only<T>(&self, value: T)
    where
        Self: Sized;
}
```

Deux autres restrictions existent : une méthode ne peut pas retourner `Self` ni prendre `Self` par valeur (sauf derrière un pointeur, comme `Box<Self>`), et une constante associée du trait n'est pas accessible à travers un `dyn Trait` — de même qu'une méthode sans récepteur `self` n'est pas appelable sur un trait object.

**Consommer un objet dans une `Box` :**

```rust
pub trait Consumable: Item {
    /// `self: Box<Self>` : la méthode consomme la boîte.
    /// C'est LE receiver à utiliser pour « utiliser et détruire » un objet
    /// derrière un trait object.
    fn consume(
        self: Box<Self>,
        target: &mut dyn Entity,
    ) -> std::result::Result<ConsumeReport, UseError>;
}
```

**Quand préférer un enum à `dyn Trait` ?** Quand l'ensemble des variantes est **fermé** et connu du code (items, commandes, événements) : pas d'allocation, match exhaustif, sérialisation facile. On utilise `dyn` quand le jeu de types doit rester **ouvert** (plugins, extensions).

> **RUST BOOK** : ch. 18.2 (Using Trait Objects That Allow for Values of Different Types), édition actuelle.
>
> **À consulter** : object safety, DST, fat pointer et vtable sont définis au glossaire ([§13](13-glossaire.md)) ; `E0038` est au [§11](11-erreurs-compilateur.md), et la FAQ ([§15](15-faq.md)) répond à « Pourquoi `Box<dyn Trait>` et pas `dyn Trait` tout seul ? » et « Pourquoi `self: Box<Self>` pour consommer un objet ? ».

## <a id="sec-3.10"></a>3.10 Modules et visibilité

Un vrai projet dépasse vite les quelques types de tes débuts : il faut du rangement et des frontières. C'est le rôle des modules.

**Définition.** Un module (`mod`) organise le code et contrôle la visibilité. Par défaut, tout est **privé** au module : rien n'est visible de l'extérieur tant que tu ne l'as pas déclaré comme tel.

```rust
// src/traits/mod.rs
//! Contrats de comportement du jeu.

pub use self::combatant::{AttackOutcome, Combatant}; // ré-exports
pub use self::entity::Entity;
pub use self::item::{
    ConsumeReport, Consumable, Equippable, EquipmentSlot, Item, ItemBlueprint, StatBonus,
};
pub use self::dynamic::{BoxedConsumable, BoxedEquippable};

mod combatant;   // fichier traits/combatant.rs
mod entity;
mod item;
mod dynamic;
```

**Deux verbes à ne pas confondre.** `mod entity;` **déclare** le module (et le rattache au fichier `traits/entity.rs`) ; `pub use self::entity::Entity;` **ré-exporte** un élément existant, pour que les utilisateurs écrivent `rust_tale::traits::Entity` au lieu de `rust_tale::traits::entity::Entity`. Le premier construit l'arborescence, le second en lisse l'accès — c'est pourquoi `mod` est privé par défaut tandis que les ré-exports sont `pub`. Pour les chemins, trois préfixes suffisent : `crate::…` part de la racine du crate, `super::…` remonte au module parent, `self::…` reste dans le module courant (c'est lui qu'utilisent les ré-exports ci-dessus).

| Visibilité | Accessible depuis |
|------------|-------------------|
| `pub` | partout |
| `pub(crate)` | tout le crate, pas les crates externes |
| `pub(super)` | module parent |
| `pub(in crate::game)` | sous-arbre précis |
| *(rien)* | module courant et descendants seulement |

Dans ce projet, seule `pub` et la visibilité par défaut (privée) sont utilisées ; les trois niveaux intermédiaires existent pour des cas plus fins.

**Le prelude du projet** est un raccourci d'imports : un fichier créé vide en Phase 0, complété au fil des phases, et finalisé en Phase 4 :

```rust
// src/prelude.rs
//! Ré-exports des types les plus utilisés.
//! Usage : `use rust_tale::prelude::*;`
//!
//! WARNING: ce module exporte l'alias `Result<T>` (un seul paramètre).
//! Évite de le combiner avec un `Result<A, B>` à deux paramètres : le nom
//! serait ambigu. Pour les autres erreurs, utilise `std::result::Result`.

pub use crate::errors::{GameError, Result};
pub use crate::game::entity::{Character, CharacterClass, Enemy, EnemyKind, Npc, NpcId, Player};
pub use crate::game::{Game, GameEvent};
pub use crate::items::{Amulet, Armor, InventoryItem, Potion, QuestItem, Weapon};
pub use crate::systems::dice::Dice;
pub use crate::traits::{
    Combatant, Consumable, Entity, Equippable, EquipmentSlot, Item, ItemBlueprint, StatBonus,
};
```

> **CONCEPT** : `prelude` ne crée aucune dépendance magique ; c'est juste un module dont on ré-exporte publiquement des éléments. En Phase 1, `prelude.rs` reste minimal : on n'y ré-exporte que les types déjà définis (les types `game`/`items` arrivent ensuite) ; il est complété en Phase 4.

> **RUST BOOK** : ch. 7 (Managing Growing Projects with Packages, Crates, and Modules).
>
> **À consulter** : crate, module, prelude et visibilité sont définis au glossaire ([§13](13-glossaire.md)) ; la FAQ ([§15](15-faq.md)) explique pourquoi le projet a un `lib.rs` en plus de `main.rs`.

## <a id="sec-3.11"></a>3.11 Gestion d'erreurs

Et quand quelque chose échoue — un index invalide, un fichier absent ? Rust n'a pas d'exceptions : l'échec fait partie des types.

Tu as déjà croisé `Result` en [§3.5](#sec-3.5) ; voici comment le projet l'utilise et pourquoi `?` propage l'erreur.

**Définition.** Une opération faillible retourne `Result<T, E>` : soit `Ok(valeur)`, soit `Err(erreur)`. L'opérateur `?` propage l'erreur vers l'appelant, et `panic!` est réservé aux bugs (invariants violés), jamais aux erreurs attendues.

```rust
// src/errors.rs — extrait ; définition canonique complète en §7.1
use thiserror::Error;

/// Erreur agrégée du jeu — convertit automatiquement les erreurs internes.
#[derive(Debug, Error)]
pub enum GameError {
    #[error("combat : {0}")]
    Combat(#[from] CombatError),
    #[error("inventaire : {0}")]
    Inventory(#[from] InventoryError),
    #[error("quête : {0}")]
    Quest(#[from] QuestError),
    #[error("sauvegarde : {0}")]
    Save(#[from] SaveError),
    #[error("E/S : {0}")]
    Io(#[from] std::io::Error),
    #[error("json : {0}")]
    Serde(#[from] serde_json::Error),
}

/// Alias local : `Result<T>` = `Result<T, GameError>`.
/// WARNING: pour les autres erreurs (ParseError, UseError…), écris
/// `std::result::Result<T, E>` à deux paramètres pour rester explicite.
pub type Result<T> = std::result::Result<T, GameError>;

#[derive(Debug, Error)]
pub enum CombatError {
    #[error("la cible est déjà morte")]
    TargetDead,
    #[error("l'attaquant ne peut pas agir")]
    AttackerIncapacitated,
    #[error("cible invalide")]
    InvalidTarget,
    #[error("action indisponible")]
    ActionUnavailable,
    #[error("objet inutilisable : {0}")]
    Item(#[from] InventoryError),
}

#[derive(Debug, Error)]
pub enum InventoryError {
    #[error("inventaire plein")]
    Full,
    #[error("index invalide")]
    InvalidIndex,
    #[error("cet objet n'est pas équipable")]
    NotEquippable,
    #[error("emplacement vide")]
    SlotEmpty,
    #[error("l'objet ne correspond pas à cet emplacement")]
    SlotMismatch,
    #[error("utilisation impossible : {0}")]
    Use(#[from] UseError),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum UseError {
    #[error("cet objet n'est pas consommable")]
    NotConsumable,
    #[error("effet inapplicable à cette cible")]
    InvalidTarget,
}
```

**Avec `thiserror`.** `#[derive(Debug, Error)]` utilise le derive `Error` du crate `thiserror`. `#[error("...")]` génère l'implémentation de `Display` et fournit le message affiché ; `#[from]` génère `impl From<E>` et permet à `?` de convertir automatiquement l'erreur interne en variante englobante. `Debug` reste requis par le trait `Error`.

**La chaîne de conversions du projet, en un coup d'œil :**

```text
UseError ──#[from]──► InventoryError ──#[from]──► GameError ──?──► retour de fonction
SaveError ──────────────────#[from]─────────────────────► GameError
ParseError   (hors GameError : affichée par la boucle de jeu, cf. §7.14)
```

**Propagation en cascade :**

```rust
pub fn player_equip(player: &mut Player, index: usize) -> Result<String> {
    // InventoryError → GameError automatiquement grâce à #[from]
    let message = player.equip_item(index)?;
    Ok(message)
}
```

**Ce que `?` fait vraiment.** `expr ?` est du sucre pour : extraire la valeur en cas de `Ok`, et **retourner immédiatement** `Err(...)` en cas d'échec, en convertissant l'erreur par `From` si besoin. D'où les deux limites déjà croisées : `?` n'applique qu'une conversion à la fois, et il n'existe que dans une fonction qui retourne un `Result`.

> **Note** : `UseError`, `ParseError` et `SaveError` vivent aussi dans `errors.rs` ([§7.1](07-specifications/07.01-errors.md)). Les erreurs de saisie (`ParseError`) sont imprimées par la boucle de jeu et ne remontent pas dans `GameError`. `UseError` est convertie en `InventoryError` par `#[from]`, puis cette dernière en `GameError` ; `SaveError`, elle, devient directement une `GameError`. Garde en tête que `?` n'applique qu'une conversion à la fois.

**Quand `panic!` ?** Uniquement pour des invariants impossibles : `unreachable!`, un index hors bornes d'une constante connue, ou un test. Quant à `unwrap()` et `expect()`, ils sont acceptables dans les tests et les prototypes, mais à éliminer du code de jeu.

> **RUST BOOK** : ch. 9 (Error Handling).
>
> **À consulter** : le piège d'`unwrap()` dans le code de jeu est au [§12.5](12-pieges-et-anti-patterns.md#sec-12.5), et la FAQ ([§15](15-faq.md)) justifie le choix de `thiserror` plutôt qu'`anyhow` dans le cœur.

## <a id="sec-3.12"></a>3.12 Derive et traits standards

Tu as croisé des `#[derive(...)]` dans presque tous les exemples depuis le début du guide : voici ce qu'ils font.

**Définition.** L'attribut `#[derive(...)]` demande au compilateur de générer, à la compilation, l'implémentation de certains traits standard. Le tableau ci-dessous récapitule les principaux.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnemyKind {
    Goblin,
    Wolf,
    Skeleton,
    Bandit,
    Ogre,
    Dragon,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Weapon {
    pub name: String,
    pub attack: u32,
    pub speed: u32,
    pub description: String,
}
```

| Trait | Donne | Derivable | Remarque |
|-------|-------|-----------|----------|
| `Debug` | `{:?}` | ✅ | indispensable au développement |
| `Display` | `{}` | ❌ | à implémenter à la main (texte joueur) |
| `Clone` | `.clone()` | ✅ | copie explicite et coûteuse possible |
| `Copy` | copie implicite | ✅ | uniquement si tous les champs sont `Copy` |
| `PartialEq` / `Eq` | `==`, `!=` | ✅ | `Eq` = égalité totale (pas de NaN) |
| `PartialOrd` / `Ord` | `<`, `>`, `sort()` | ✅ | `Ord` = ordre total |
| `Hash` | clé de `HashMap` | ✅ | `HashMap` exige aussi `Eq` sur sa clé |
| `Default` | `Type::default()` | ✅ | souvent utile pour les bonus |
| `From` / `Into` | conversions | ❌ | à implémenter (pattern newtype) |

**Avec `serde`.** `Serialize` et `Deserialize` ne sont pas des traits standard : ils viennent du crate `serde` (déclaré avec `features = ["derive"]` en [§1.3](01-mise-en-place.md#sec-1.3)). Les dériver rend un type sérialisable et désérialisable ; `serde_json` s'en sert pour le convertir vers JSON et depuis JSON. Le projet les dérive sur les DTO (`ItemBlueprint`, `SaveData`…) et les enums simples, jamais sur les trait objects : la sauvegarde stocke des données, pas du comportement (voir [§5.9](05-conception-du-jeu.md#sec-5.9)).

**Collections usuelles.** `Vec<T>` est une séquence ordonnée ; `HashMap<K, V>` associe une clé à une valeur sans ordre garanti ; `BTreeMap<K, V>` fait de même en maintenant les clés triées. `HashMap` exige `K: Hash + Eq`, `BTreeMap` exige `K: Ord`. Le projet utilise `HashMap` pour les lieux et les PNJ (accès par clé, l'ordre importe peu), et `BTreeMap` pour l'équipement, afin que sa sauvegarde, les tests et son affichage restent déterministes (voir [§7.8](07-specifications/07.08-game-inventory.md) et [§7.11](07-specifications/07.11-game-world.md)).

**Exemple de surcharge d'opérateur utile — `StatBonus` s'additionne :**

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatBonus {
    pub attack: i32,
    pub defense: i32,
    pub max_hp: i32,
    pub speed: i32,
}

// Implémenté dans `traits/item.rs` (à côté de la définition de StatBonus).
impl Add for StatBonus {
    type Output = StatBonus;

    fn add(self, other: StatBonus) -> StatBonus {
        StatBonus {
            attack: self.attack + other.attack,
            defense: self.defense + other.defense,
            max_hp: self.max_hp + other.max_hp,
            speed: self.speed + other.speed,
        }
    }
}

// Somme des bonus de tous les objets équipés :
let total = bonuses.into_iter().fold(StatBonus::default(), Add::add);
```

> **RUST BOOK** : appendix C (Derivable Traits), ch. 10.2.

## <a id="sec-3.13"></a>3.13 Interior mutability — et pourquoi on l'évite ici

Il existe une échappatoire aux règles d'emprunt : muter des données à travers une simple référence partagée. Rust l'autorise, mais ce projet choisit de s'en passer — et cette fiche explique pourquoi.

**Définition.** L'« interior mutability » permet la mutation à travers `&self`, grâce à un contrôle déplacé **au runtime** : `Cell<T>`, `RefCell<T>`, `Mutex<T>`, `RwLock<T>` ou des atomes. On les combine souvent à `Rc`/`Arc` pour partager la donnée.

Les deux briques à connaître : `Rc<T>` (« Reference Counted ») **partage la propriété** d'une valeur entre plusieurs détenteurs via un compteur de références (mono-thread ; `Arc` en est la version sûre entre threads) ; `RefCell<T>` **déplace le contrôle d'emprunt au runtime**. Combinés, ils autorisent ce que le borrow checker interdit — c'est précisément pourquoi il faut savoir ce qu'on y perd.

```rust
use std::cell::RefCell;
use std::rc::Rc;

/// Contre-exemple conceptuel (hors du projet) : journal partagé entre plusieurs entités.
pub struct SharedLog {
    lines: Rc<RefCell<Vec<String>>>,
}

impl SharedLog {
    pub fn push(&self, line: impl Into<String>) {
        // Emprunt mutable vérifié AU RUNTIME.
        // Si un autre borrow_mut() est actif → panic.
        self.lines.borrow_mut().push(line.into());
    }
}
```

**Pourquoi le projet ne l'utilise pas dans son cœur.** Les trois raisons tiennent en une idée : une erreur détectée à la compilation vaut mieux qu'un panic à l'exécution.
- `RefCell` déplace les erreurs d'emprunt de la compilation vers l'exécution : un conflit devient un panic.
- Le jeu est mono-thread et structuré en propriétaires clairs (`Game` possède tout) : aucun besoin réel.
- Les conflits d'emprunt se résolvent par **architecture** — champs disjoints, identifiants, `split_at_mut`, passage de `&mut` ciblé — plutôt que par un conteneur magique.

**Règle** : `Rc<RefCell<T>>` est un dernier recours, pas un outil par défaut. Si le borrow checker bloque, c'est souvent le signe qu'une donnée devrait être possédée à un autre endroit.

> **RUST BOOK** : ch. 15 (Smart Pointers), en particulier 15.4 et 15.5.
>
> **À consulter** : le piège « `Rc<RefCell<T>>` partout » est au [§12.2](12-pieges-et-anti-patterns.md#sec-12.2), et la checklist anti-piège du [§12.7](12-pieges-et-anti-patterns.md#sec-12.7) t'aide à vérifier avant chaque commit.

## <a id="sec-3.14"></a>3.14 Récapitulatif : concept → fichier → exemple

Pour te repérer dans le code du projet, ce tableau relie chaque concept à ses fichiers principaux et à l'exemple isolé qui le démontre :

| Concept | Fichier(s) principal(aux) | Exemple isolé |
|---------|---------------------------|---------------|
| Ownership / move | `game/inventory.rs`, `items/*` | `01_ownership.rs` |
| Borrowing / `&mut` | `game/entity.rs`, `game/combat.rs` | `01_ownership.rs` |
| Lifetimes | `game/world.rs`, `systems/input.rs` | `05_lifetimes.rs` |
| Structs / `impl` | `game/entity.rs`, `items/weapon.rs` | `02_structs_enums.rs` |
| Enums / `Option` | `systems/input.rs`, `game/quest.rs` | `02_structs_enums.rs` |
| Pattern matching | `systems/input.rs`, `game/combat.rs` | `02_structs_enums.rs` |
| Traits / defaults | `traits/entity.rs`, `traits/combatant.rs` | `03_traits.rs` |
| Generics | `systems/dice.rs`, `game/mod.rs` | `04_generics_vs_dyn.rs` |
| Trait objects | `items/mod.rs`, `traits/dynamic.rs` | `04_generics_vs_dyn.rs` |
| Modules / visibilité | toute l'arborescence | — |
| Erreurs / `?` | `errors.rs`, tous les systèmes | `06_errors.rs` |
| Derive | `items/*`, `game/entity.rs` | `02_structs_enums.rs` |
| Interior mutability | *évité dans le cœur* | — (voir [§3.13](#sec-3.13)) |

> **À consulter** : transforme ce récapitulatif en révision active avec les questions du [§16](16-auto-evaluation.md), et retrouve chaque concept dans le Rust Book grâce à la table [§14](14-correspondance-rust-book.md).

---

[← §2. Rust et la POO](02-rust-et-la-poo.md) · [§4. Exemples pédagogiques →](04-exemples-pedagogiques.md)
