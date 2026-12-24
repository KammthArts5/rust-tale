[← Sommaire](../GUIDE.md)

# 2. Rust et la POO

Avant d'entrer dans le détail des concepts (section 3), ce chapitre replace Rust par rapport à la POO que tu connais : ce qui change, ce qui reste, et comment traduire tes réflexes de Java, C++ ou Python.

## 2.1 Le malentendu

Rust n'a ni classes ni héritage. Et pourtant, on y fait très bien de la POO : l'encapsulation, l'abstraction et le polymorphisme existent tous, simplement portés par d'autres mécanismes (modules et visibilité, traits, génériques et `dyn Trait`). Seul l'héritage d'implémentation disparaît, remplacé par la **composition** et les **traits**. Le tableau ci-dessous fait la traduction pilier par pilier :

| Pilier POO | Java / C++ / Python | Rust |
|------------|---------------------|------|
| **Encapsulation** | `private` / `protected` | Modules + visibilité (`pub`, `pub(crate)`, privé par défaut) |
| **Abstraction** | `interface`, classes abstraites | `trait` (avec méthodes par défaut) |
| **Héritage** | `extends`, `: public Base` | ❌ Remplacé par **composition** + délégation |
| **Polymorphisme** | Sous-typage, méthodes virtuelles | **Generics** (statique) et **`dyn Trait`** (dynamique) |
| **Constructeur** | `new` implicite | Fonction associée `Type::new()` |
| **`this`** | implicite | `self` explicite (`&self`, `&mut self`, `self`) |
| **Destructeur** | `finalize`, `~T()` | `Drop::drop()` (automatique, déterministe) |
| **Surcharge de méthodes** | Oui | ❌ Non (pas de surcharge par signature : un seul item inhérent par nom ; les comportements distincts passent par des traits) |
| **Surcharge d'opérateurs** | Oui | ✅ Via traits (`Add`, `Index`, `Deref`…) |

**Le réflexe à changer n'est pas « la POO disparaît », mais le point d'entrée.** Là où Java, C++ ou Python partent d'une hiérarchie de classes — penser « est-un » —, Rust part des données — « a-un » — et des contrats de comportement — « sait faire ». Ce déplacement seul explique la plupart des différences qui suivent : une fois que tu raisonnes en « contient + contrat », la composition et les traits ne sont plus des rustines à l'héritage, mais la manière naturelle de structurer.

Les deux sections suivantes montrent les transformations les plus importantes : l'héritage devient composition ([§2.2](#sec-2.2)), et le polymorphisme se répartit entre trois outils ([§2.3](#sec-2.3)).

> **À consulter** : la FAQ ([§15](15-faq.md)) revient sur ce malentendu en questions-réponses (« Pourquoi pas de classes ? », « Pourquoi `Box<dyn Trait>` et pas `dyn Trait` tout seul ? »).

## <a id="sec-2.2"></a>2.2 Héritage → composition

En Java, tu traduirais le besoin « un joueur et un ennemi partagent des PV » par une cascade d'héritage :

```java
// Java
class Character { String name; int hp; }
class Player extends Character { Inventory inventory; }
class Enemy extends Character { LootTable loot; }
```

En Rust, l'héritage n'existe pas : tu composes. Concrètement, `Player` et `Enemy` contiennent tous deux un `Character`, et chacun ajoute ce qui lui est propre. Les extraits ci-dessous anticipent les fiches [§3.4](03-concepts-rust.md#sec-3.4) (structs et `impl`) et [§3.7](03-concepts-rust.md#sec-3.7) (traits) : ce sont des extraits simplifiés du code final (définitions canoniques en [§7.7](07-specifications/07.07-game-entity.md) et [§7.2](07-specifications/07.02-traits-entity.md)), dont la syntaxe sera reprise en détail :

```rust
// Rust — Player et Enemy CONTIENNENT un Character
pub struct Character {
    pub name: String,
    pub hp: u32,
    pub max_hp: u32,
    pub attack: u32,
    pub defense: u32,
    pub speed: u32,
}

pub struct Player {
    pub character: Character,   // « Player a un Character »
    pub class: CharacterClass,
    pub inventory: Inventory,
}

pub struct Enemy {
    pub character: Character,
    pub kind: EnemyKind,
    pub xp_reward: u32,
}
```

Et les comportements communs — nom, PV, dégâts — se partagent par un **trait** : chaque type l'implémente en déléguant au `Character` qu'il contient :

```rust
pub trait Entity {
    fn name(&self) -> &str;
    fn current_hp(&self) -> u32;
    fn current_hp_mut(&mut self) -> &mut u32;
    fn max_hp(&self) -> u32;

    fn is_alive(&self) -> bool { self.current_hp() > 0 }

    fn take_damage(&mut self, amount: u32) {
        let hp = self.current_hp_mut();
        *hp = hp.saturating_sub(amount);
    }
}

// Chaque type délègue au Character qu'il contient :
impl Entity for Player {
    fn name(&self) -> &str { &self.character.name }
    fn current_hp(&self) -> u32 { self.character.hp }
    fn current_hp_mut(&mut self) -> &mut u32 { &mut self.character.hp }
    fn max_hp(&self) -> u32 { self.character.max_hp }
}
```

**Ce que Rust ne fait pas à ta place.** En Java, `extends Character` offre gratuitement toutes les méthodes héritées ; en Rust, rien n'est hérité : il faut écrire la délégation soi-même — ici, quatre méthodes d'une ligne chacune. C'est un choix délibéré du langage : la plomberie explicite rend les comportements partagés et leurs dépendances visibles, au prix de quelques lignes. En contrepartie, l'appel se lit exactement comme en Java : `player.take_damage(5)` compile parce que `Player` implémente `Entity`, peu importe que le code effectif vive dans la méthode par défaut du trait.

Au passage, `current_hp_mut`, intrigante au premier regard, est la clé du dispositif : le trait ne peut pas toucher aux champs des implémentations, donc il réclame deux primitives (lire et muter les PV) et écrit tout le reste — `is_alive`, `take_damage`, `heal` — comme méthodes par défaut au-dessus d'elles.

> **Pourquoi ce choix ?** Avec la composition, chaque structure montre explicitement ce qu'elle contient : les dépendances se lisent dans les champs. Les tests peuvent remplacer un composant isolé, et chaque partie évolue indépendamment. Quant au « problème du diamant » de l'héritage multiple (deux classes qui héritent du même grand-parent et se disputent son code), il n'a simplement plus lieu d'exister.
>
> **RUST BOOK** : ch. 18.1 et 18.3 (« Object-Oriented Programming Features ») dans l'édition actuelle du livre ; ces chapitres étaient numérotés 17 avant l'ajout du chapitre asynchrone.

Tu retrouveras cette transformation en détail dans les fiches [§3.4](03-concepts-rust.md#sec-3.4) (structs et `impl`) et [§3.7](03-concepts-rust.md#sec-3.7) (traits), avec le code réel du projet.

## <a id="sec-2.3"></a>2.3 Trois façons de faire du polymorphisme

Quand ton code doit agir sur des types différents — par exemple, faire s'affronter n'importe quels combattants — Rust te propose trois outils, détaillés en [§3.5](03-concepts-rust.md#sec-3.5), [§3.8](03-concepts-rust.md#sec-3.8) et [§3.9](03-concepts-rust.md#sec-3.9). L'arbre de décision suivant t'aide à les choisir :

```
Besoin de comportements différents selon le type ?
│
├─ Non ────────────────────────► pas de trait, garder les types concrets
│
└─ Oui ──► L'ensemble des types est-il fermé et connu du code
           (états, commandes, catégories d'objets) ?
           │
           ├─ Oui ───────────────► ENUM + match
           │                        (souvent le meilleur choix !)
           │
           └─ Non ──► Tous les types concrets sont-ils connus à la
                      compilation (le code se spécialise par type) ?
                      │
                      ├─ Oui ────► GENERICS / impl Trait
                      │            (monomorphisation, zéro indirection)
                      │
                      └─ Non (types mélangés à l'exécution : collection
                         hétérogène, plugins, extensions)
                           ──► Box<dyn Trait>
                               (vtable, coût d'indirection)
```

Trois exemples côte à côte. Le premier modélise un ensemble fermé de rencontres ; les deux suivants traitent le même besoin (faire combattre deux combattants, quel que soit leur type concret) :

```rust
// 1. ENUM : ensemble fermé, pattern matching exhaustif
enum Encounter {
    Monster(Enemy),
    Merchant(Npc),
    Treasure(Treasure),
}

fn resolve(encounter: Encounter) {
    match encounter {
        Encounter::Monster(e) => start_combat(e),
        Encounter::Merchant(n) => open_shop(n),
        Encounter::Treasure(t) => open_chest(t),
    }
}

// 2. GENERICS : le compilateur génère une version par type concret
fn duel<A: Combatant, B: Combatant>(attacker: &A, defender: &mut B) {
    let damage = attacker.attack_power().saturating_sub(defender.defense());
    defender.take_damage(damage);
}

// 3. TRAIT OBJECT : un seul code, dispatch dynamique via vtable
fn duel_dyn(attacker: &dyn Combatant, defender: &mut dyn Combatant) {
    let damage = attacker.attack_power().saturating_sub(defender.defense());
    defender.take_damage(damage);
}
```

> Note : `Treasure`, `start_combat`, `open_shop` et `open_chest` sont des stubs pédagogiques — l'extrait illustre la forme du dispatch, pas des types du jeu.

La différence entre les deux dernières est invisible à l'appel — `duel(&hero, &mut troll)` dans les deux cas — mais change ce que tu peux faire ailleurs : avec les génériques, le code est spécialisé par type concret, connu à chaque site d'appel ; avec `dyn`, des attaquants de types différents peuvent cohabiter derrière un même paramètre ou dans une même collection, au prix d'une indirection.

| Critère | Enum | Generics | `dyn Trait` |
|---------|------|----------|-------------|
| Coût runtime | Tag + table de saut (très léger) | Aucune indirection (monomorphisation) | Indirection + vtable |
| Types hétérogènes dans une collection | ✅ (si variants connus) | ❌ | ✅ |
| Ajouter un type sans modifier le code existant | ❌ (modifier l'enum) | ✅ | ✅ |
| Taille du binaire | Plus petite | Plus grosse (code dupliqué) | Plus petite |
| Erreurs à la compilation | Très tôt (match exhaustif) | Très tôt | Tôt (object safety) |
| Usage typique | États, commandes, items | Hot paths, API génériques | Inventaire, plugins, I/O |

**Dans le jeu, les trois outils cohabitent** : les commandes et les événements sont des enums ([§3.5](03-concepts-rust.md#sec-3.5)), les dés et la boucle d'I/O sont génériques ([§3.8](03-concepts-rust.md#sec-3.8)), et l'équipement passe par des trait objects ([§3.9](03-concepts-rust.md#sec-3.9)). Les deux approches se combinent même : `InventoryItem` est un **enum de trait objects** — un ensemble fermé de catégories (équiper, consommer, quête) dont deux portent des types ouverts (`Box<dyn …>`, alias définis en [§7.5](07-specifications/07.05-traits-dynamic.md)).

Les fiches [§3.5](03-concepts-rust.md#sec-3.5) (enums), [§3.8](03-concepts-rust.md#sec-3.8) (génériques) et [§3.9](03-concepts-rust.md#sec-3.9) (trait objects) reprennent chacun de ces outils avec le code du projet.

## 2.4 Règles d'or

Cinq règles résument ce chapitre ; tu les verras appliquées partout dans le code du projet. Elles sont détaillées en [§3.4](03-concepts-rust.md#sec-3.4) (méthodes et `self`), [§3.5](03-concepts-rust.md#sec-3.5) (enums), [§3.7](03-concepts-rust.md#sec-3.7) (traits) et [§3.11](03-concepts-rust.md#sec-3.11) (erreurs).

1. **Préfère la composition à l'héritage.** En Rust, la question ne se pose même pas : l'héritage n'existe pas.
2. **Utilise les traits pour les contrats** (ce qu'un type sait faire), et les enums pour les ensembles fermés de variantes (états, commandes, types d'objets).
3. **N'abstrais pas trop tôt.** Commence concret, et extrais un trait seulement quand un deuxième type concret apparaît.
4. **Choisis `&self` par défaut**, `&mut self` quand la méthode modifie l'objet, et `self` seulement quand elle doit consommer la valeur.
5. **Traite les erreurs comme des valeurs** : une opération faillible retourne `Result<T, E>`, et Rust n'a pas d'exceptions.

> **À consulter** : ces règles ont leur revers au [§12](12-pieges-et-anti-patterns.md) (les pièges), et leur version questions-réponses au [§15](15-faq.md) ; les questions d'architecture du [§16](16-auto-evaluation.md) permettent de vérifier que tu les as retenues.

---

[← §1. Mise en place](01-mise-en-place.md) · [§3. Concepts Rust illustrés →](03-concepts-rust.md)
