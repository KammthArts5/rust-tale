[← Sommaire](../GUIDE.md)

# 11. Lire les erreurs du compilateur

Le compilateur Rust est un professeur : il ne se contente pas de dire « non », il explique où, pourquoi et souvent comment corriger. Face à une erreur, lis **le premier** message — les suivants sont souvent de simples conséquences — puis les notes (`note:`), les suggestions (`help:`), et enfin la ligne pointée. Corrige une erreur, relance, et recommence : c'est un cycle normal, pas un échec.

**Anatomie d'un diagnostic.** Tous les messages de rustc suivent la même structure :

```text
error[E0308]: mismatched types
 --> src/main.rs:6:20
  |
6 |     character.hp = "120";
  |     ------------   ^^^^^ expected `u32`, found `&str`
  |     |
  |     expected due to the type of this binding
```

1. **`error[E0308]`** : le code d'erreur (cliquable dans le terminal si tu utilises `cargo check --message-format=json` ou un IDE) et un résumé en anglais. Retiens le code : `rustc --explain E0308` affiche une fiche complète avec un exemple erroné et sa correction.
2. **`--> src/main.rs:6:20`** : fichier, ligne et colonne du problème. Les traits `^^^^` ou `----` dans le code pointent l'expression fautive et, parfois, l'endroit qui impose le type ou l'emprunt.
3. **`expected … found …`** : l'écart entre ce que le compilateur attend et ce que tu as fourni. C'est souvent l'information la plus directe.
4. **`note:` / `help:`** : contexte supplémentaire et correction suggérée. Applique-la si elle a du sens ; ne la recopie pas aveuglément sans comprendre pourquoi elle règle le problème.

**Les outils qui parlent.** Tous les messages ne viennent pas de rustc :

| Commande | Qui parle | Ce qu'elle vérifie |
|----------|-----------|--------------------|
| `cargo check` | rustc | La compilation sans produire de binaire : la boucle la plus rapide pour corriger les erreurs de type et d'emprunt |
| `cargo check --all-targets` | rustc | Comme ci-dessus, mais inclut aussi les exemples, les tests et les benchmarks |
| `cargo test --no-run` | rustc | Compile les tests sans les exécuter : idéal pour vérifier que les tests compilent avant de les lancer |
| `cargo clippy --all-targets -- -D warnings` | clippy | Les lints de style et de correction (voir [§10.3](10-conventions-de-code.md#sec-10.3)) |
| `cargo fmt --check` | rustfmt | Le formatage (diffiché ou signalé sans modifier) |
| `cargo test` | rustc puis le lanceur de tests | Les assertions échouées et les panics de tests |
| `rustc --explain E0382` | rustc | La fiche pédagogique complète d'un code d'erreur, sans compiler de fichier |

Le tableau ci-dessous récapitule les erreurs que tu rencontreras le plus dans ce projet :

| Code | Nom | Cause typique | Correctif |
|------|-----|---------------|-----------|
| `E0382` | use of moved value | valeur utilisée après un move | emprunter (`&`), cloner, réordonner |
| `E0502` | borrow conflict (immut + mut) | lecture et écriture simultanées | réduire la portée, cloner, champs disjoints |
| `E0499` | two mutable borrows | deux `&mut` sur la même valeur | un seul à la fois, `split_at_mut`, `get_disjoint_mut` |
| `E0596` | cannot borrow as mutable | variable non déclarée `mut`, ou emprunt `&` au lieu de `&mut` | ajouter `mut` ou passer `&mut` |
| `E0505` | cannot move out while borrowed | move pendant un emprunt actif | cloner, réordonner, terminer l'emprunt d'abord |
| `E0507` | cannot move out of borrowed content | déplacement derrière `&` | `clone()`, `std::mem::take`, `Option::take` |
| `E0716` | temporary value dropped while borrowed | valeur temporaire empruntée (`String::from(..).trim()`) | lier le temporaire à un `let` avant d'emprunter |
| `E0106` | missing lifetime specifier | retour de référence ambigu | annoter `<'a>` ou retourner une valeur possédée |
| `E0277` | trait bound not satisfied | type sans le trait requis | implémenter le trait, corriger la borne |
| `E0038` | trait not dyn compatible | méthode générique, `Self` en retour | rendre la méthode dyn-compatible (`&dyn Trait` en paramètre, `where Self: Sized`) ou renoncer à `dyn` pour ce trait |
| `E0119` | conflicting implementations | deux impls incompatibles | newtype, spécialiser, retirer un impl |
| `E0308` | mismatched types | types incompatibles | lire `expected` / `found`, corriger |
| `E0282` | type annotations needed | type non déductible par le compilateur | annoter le type (`: u32`, `::<T>`) |
| `E0433` | failed to resolve | chemin erroné (module non déclaré, `use` manquant) | vérifier `mod` / `use` et le chemin (`crate::`, `super::`) |
| `E0432` | unresolved import | `use` vers un module ou un item inexistant | vérifier le nom et la visibilité (`pub`) |
| `E0583` | file not found for module | `mod traits;` sans `src/traits/mod.rs` ni `src/traits.rs` | créer le fichier ou corriger le nom |
| `E0061` | wrong number of arguments | appel avec trop ou trop peu d'arguments | comparer avec la signature de la fonction |
| `E0599` | no method found | trait non importé, méthode absente | `use` le trait, vérifier l'impl |
| `E0004` | non-exhaustive patterns | `match` sans tous les variants | ajouter le(s) bras manquant(s), ou `_` assumé |
| `E0658` | unstable feature | API nightly | utiliser une alternative stable |

> **Note de version** : `get_disjoint_mut` (Rust 1.86) et l'upcasting de trait objects (`&dyn Sub` vers `&dyn Super`, 1.86) ne sont pas disponibles sur rustc 1.85. Le guide demande rustc ≥ 1.85 (édition 2024) et **recommande 1.86** pour ces deux API ; sur 1.85, remplace-les par `split_at_mut` et des méthodes de conversion explicites. Les libellés des diagnostics évoluent aussi légèrement d'une version à l'autre (les rustc récents disent « dyn compatible » là où la documentation parle encore d'« object safety ») : le code d'erreur et le raisonnement, eux, restent stables.

## <a id="sec-11.1"></a>11.1 Dix diagnostics annotés

Les messages ci-dessous sont des sorties **réelles** de `rustc` (édition 2024), reproduites sur des extraits minimaux — les chemins et numéros de ligne varient, et les avertissements annexes ou notes de macro ont été omis, le contenu non. Pour chaque diagnostic : le code qui le déclenche, ce que le compilateur affiche, comment le lire, et le correctif.

### E0382 — utilisation d'une valeur déplacée

```rust
fn main() {
    let name = String::from("Aria");
    let owner = name; // move : String n'est pas Copy
    println!("{name}"); // ❌
}
```

```text
error[E0382]: borrow of moved value: `name`
 --> src/main.rs:4:16
  |
2 |     let name = String::from("Aria");
  |         ---- move occurs because `name` has type `String`, which does not
  |              implement the `Copy` trait
3 |     let owner = name;
  |                 ---- value moved here
4 |     println!("{name}");
  |                ^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let owner = name.clone();
  |                     ++++++++
```

**Ce qu'il faut lire.** Le message nomme la valeur disputée (`name`), explique **pourquoi** le move a lieu (pas de `Copy`) et pointe les deux lignes : celle du move (`value moved here`) et celle de l'usage ultérieur (`borrowed here after move`). La suggestion `help:` propose déjà un correctif.

**Correctif.** Emprunter (`&name`), cloner (`name.clone()`, si le coût est acceptable) ou réordonner pour utiliser `name` avant le move. Fiche : [§3.1](03-concepts-rust.md#sec-3.1).

### E0502 — emprunt partagé encore actif pendant un `&mut`

```rust
let name = &hero.name;
hero.take_damage(5); // ❌ take_damage prend &mut self
println!("{name}");
```

```text
error[E0502]: cannot borrow `hero` as mutable because it is also borrowed
              as immutable
  --> src/main.rs:15:5
   |
14 |     let name = &hero.name;
   |                ---------- immutable borrow occurs here
15 |     hero.take_damage(5);
   |     ^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
16 |     println!("{name}");
   |                ---- immutable borrow later used here
```

**Ce qu'il faut lire.** Trois annotations, dans l'ordre : où naît l'emprunt immuable, où se produit l'emprunt mutable, et où l'emprunt immuable est **utilisé plus tard** — c'est ce dernier point qui rend le conflit réel. Attention : les champs disjoints ne sauvent pas ici, car `take_damage` emprunte **tout** `hero` via `&mut self`.

**Correctif.** Réduire la portée de l'emprunt, déplacer la mutation après la dernière utilisation, ou séparer en deux phases (lire, puis écrire). Fiche : [§3.2](03-concepts-rust.md#sec-3.2).

### E0499 — deux `&mut` simultanés

```rust
fn main() {
    let mut hp = 10;
    let first = &mut hp;
    let second = &mut hp; // ❌
    *first += 5;
    *second += 5;
}
```

```text
error[E0499]: cannot borrow `hp` as mutable more than once at a time
 --> src/main.rs:4:18
  |
3 |     let first = &mut hp;
  |                 ------- first mutable borrow occurs here
4 |     let second = &mut hp; // ❌
  |                  ^^^^^^^ second mutable borrow occurs here
5 |     *first += 5;
  |     ----------- first borrow later used here
```

**Ce qu'il faut lire.** Le compilateur montre les deux `&mut` : le second est refusé tant que le premier a encore une utilisation après lui. Si tu terminais avec `first` avant de créer `second`, le code passerait (NLL).

**Correctif.** Séquentieliser les mutations, découper la donnée (`split_at_mut`, `get_disjoint_mut`) ou passer par des champs disjoints. Fiche : [§3.2](03-concepts-rust.md#sec-3.2).

### E0596 — emprunt mutable d'une variable non `mut`

```rust
fn heal(hp: &mut u32) {
    *hp += 10;
}

fn main() {
    let hp = 10;
    heal(&mut hp); // ❌ hp n'est pas déclaré mutable
}
```

```text
error[E0596]: cannot borrow `hp` as mutable, as it is not declared as mutable
 --> src/main.rs:7:10
  |
7 |     heal(&mut hp);
  |          ^^^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
6 |     let mut hp = 10;
  |         +++
```

**Ce qu'il faut lire.** Le message dit exactement ce qui manque : `hp` est déclaré sans `mut`, donc le compilateur refuse de créer un `&mut`. Le `help:` indique où et quoi ajouter (`+` sous le mot à insérer).

**Correctif.** Déclarer `let mut hp = 10;` si tu as réellement besoin de le modifier, ou changer la signature si la fonction n'a pas à muter. Fiche : [§3.2](03-concepts-rust.md#sec-3.2).

### E0716 — temporaire libéré pendant l'emprunt

```rust
fn main() {
    let title: &str = String::from("Rust-Tale").trim(); // ❌
    println!("{title}");
}
```

```text
error[E0716]: temporary value dropped while borrowed
 --> src/main.rs:2:23
  |
2 |     let title: &str = String::from("Rust-Tale").trim(); // ❌
  |                       ^^^^^^^^^^^^^^^^^^^^^^^^^       - temporary value is freed at the end of this statement
  |                       |
  |                       creates a temporary value which is freed while still in use
3 |     println!("{title}");
  |                ----- borrow later used here
  |
help: consider using a `let` binding to create a longer lived value
  |
2 ~     let binding = String::from("Rust-Tale");
3 ~     let title: &str = binding.trim(); // ❌
  |
```

**Ce qu'il faut lire.** La chaîne construite dans l'expression est un **temporaire** : il meurt en fin d'instruction, et `trim()` — qui retourne une référence — ne peut pas lui survivre. Le `help:` suggère exactement le remède.

**Correctif.** Lier le temporaire à un `let` d'abord, puis emprunter ; ou posséder la donnée (`to_string()`). Fiche : [§3.3](03-concepts-rust.md#sec-3.3).

### E0106 — spécificateur de lifetime manquant

```rust
struct Location {
    name: String,
}

fn best(a: &Location, b: &Location) -> &Location {
    if a.name.len() >= b.name.len() { a } else { b }
}
```

```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:5:40
  |
5 | fn best(a: &Location, b: &Location) -> &Location {
  |            ---------     ---------     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the
          signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
5 | fn best<'a>(a: &'a Location, b: &'a Location) -> &'a Location {
  |        ++++     ++               ++               ++
```

**Ce qu'il faut lire.** Avec **deux** références en entrée, les règles d'élision ne savent pas à laquelle rattacher la référence de retour : le compilateur exige une lifetime explicite. Le message dit clairement l'ambiguïté (`from a or b`) et propose la syntaxe complète.

**Correctif.** Annoter `<'a>` quand la fonction retourne réellement une référence empruntée à l'un des paramètres, ou retourner une valeur possédée (`String`, `Location`) si ce n'est pas le cas. Fiche : [§3.3](03-concepts-rust.md#sec-3.3).

### E0277 — borne de trait non satisfaite

```rust
use std::fmt::Display;

struct Wolf;

fn describe<T: Display>(value: &T) -> String {
    format!("{value}")
}

fn main() {
    let wolf = Wolf;
    let _ = describe(&wolf); // ❌ Wolf n'implémente pas Display
}
```

```text
error[E0277]: `Wolf` doesn't implement `std::fmt::Display`
  --> src/main.rs:11:22
   |
11 |     let _ = describe(&wolf);
   |             -------- ^^^^^ unsatisfied trait bound
   |             |
   |             required by a bound introduced by this call
   |
help: the trait `std::fmt::Display` is not implemented for `Wolf`
  --> src/main.rs:3:1
   |
 3 | struct Wolf;
   | ^^^^^^^^^^^
note: required by a bound in `describe`
  --> src/main.rs:5:16
   |
 5 | fn describe<T: Display>(value: &T) -> String {
   |                ^^^^^^^ required by this bound in `describe`
```

**Ce qu'il faut lire.** Le compilateur remonte la chaîne : c'est l'appel à `describe` qui impose `T: Display`, et `Wolf` ne remplit pas la condition. Le `note:` pointe la borne dans la signature, le `help:` rappelle le trait manquant. C'est le type d'erreur que tu verras si tu passes un `Player` à une fonction qui attend un `Combatant` sans implémenter le trait, ou si tu oublies une borne (`R: Rng`) sur un générique.

**Correctif.** Implémenter le trait pour le type concerné, corriger la borne (par exemple accepter `&dyn Display` plutôt qu'un générique), ou utiliser un type qui implémente déjà le trait. Fiche : [§3.7](03-concepts-rust.md#sec-3.7) et [§3.8](03-concepts-rust.md#sec-3.8).

### E0004 — `match` non exhaustif

```rust
enum EquipmentSlot {
    MainHand,
    OffHand,
    Head,
    Chest,
    Feet,
    Amulet,
}

fn label(slot: EquipmentSlot) -> &'static str {
    match slot {
        EquipmentSlot::MainHand => "Main dominante",
        EquipmentSlot::OffHand => "Main secondaire",
    }
}
```

```text
error[E0004]: non-exhaustive patterns: `EquipmentSlot::Head`, `EquipmentSlot::Chest`, `EquipmentSlot::Feet` and 1 more not covered
  --> src/main.rs:11:11
   |
11 |     match slot {
   |           ^^^^ patterns `EquipmentSlot::Head`, `EquipmentSlot::Chest`, `EquipmentSlot::Feet` and 1 more not covered
   |
note: `EquipmentSlot` defined here
  --> src/main.rs:1:6
   |
 1 | enum EquipmentSlot {
   |      ^^^^^^^^^^^^^
...
 4 |     Head,
   |     ---- not covered
 5 |     Chest,
   |     ----- not covered
 6 |     Feet,
   |     ---- not covered
 7 |     Amulet,
   |     ------ not covered
   = note: the matched value is of type `EquipmentSlot`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern as shown, or multiple match arms
   |
13 ~         EquipmentSlot::OffHand => "Main secondaire",
14 ~         _ => todo!(),
   |
```

**Ce qu'il faut lire.** Le compilateur liste les variantes non couvertes **par leur nom** : impossible d'en oublier une quand l'enum évolue. Le `help:` propose un bras `_ => todo!()`, utile pour faire compiler temporairement, mais dans ce projet on préfère traiter explicitement chaque variante (ou un `_` commenté quand le cas par défaut est volontaire).

**Correctif.** Ajouter les bras manquants pour chaque variante — c'est le mécanisme qui fait échouer la compilation quand on ajoute un variant à `ItemBlueprint`, `Command` ou `EquipmentSlot`. Fiche : [§3.6](03-concepts-rust.md#sec-3.6).

### E0599 — méthode introuvable : le trait n'est pas importé

```rust
mod traits {
    pub trait Loud {
        fn shout(&self) -> &'static str;
    }
}

struct Wolf;
impl traits::Loud for Wolf {
    fn shout(&self) -> &'static str {
        "Awoo !"
    }
}

fn main() {
    println!("{}", Wolf.shout()); // ❌ le trait n'est pas importé
}
```

Le cas classique du projet : une méthode de trait (`shout`, `name`, `roll`…) appelée sans `use` du trait :

```text
error[E0599]: no method named `shout` found for struct `Wolf` in the current scope
  --> src/main.rs:15:25
   |
 3 |         fn shout(&self) -> &'static str;
   |            ----- the method is available for `Wolf` here
...
 7 | struct Wolf;
   | ----------- method `shout` not found for this struct
...
15 |     println!("{}", Wolf.shout()); // ❌ le trait n'est pas importé
   |                         ^^^^^ method not found in `Wolf`
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Loud` which provides `shout` is implemented but not in scope; perhaps you want to import it
   |
 1 + use crate::traits::Loud;
   |
```

**Ce qu'il faut lire.** Le message dit où la méthode **existe** (l'impl du trait) et explique la règle : les méthodes de trait ne sont visibles que si le trait est dans la portée. La suggestion `use …` est souvent le correctif complet.

**Correctif.** Importer le trait (`use rust_tale::traits::Item;`) ou passer par le prelude. Fiche : [§3.7](03-concepts-rust.md#sec-3.7).

### E0038 — trait non compatible `dyn`

```rust
struct Wolf;

trait Fighter {
    fn name(&self) -> &'static str;
    fn compare<T: Fighter>(&self, other: &T); // ❌ méthode générique
}

impl Fighter for Wolf {
    fn name(&self) -> &'static str { "Wolf" }
    fn compare<T: Fighter>(&self, _other: &T) {}
}

fn main() {
    let fighter: Box<dyn Fighter> = Box::new(Wolf);
}
```

```text
error[E0038]: the trait `Fighter` is not dyn compatible
  --> src/main.rs:14:26
   |
14 |     let fighter: Box<dyn Fighter> = Box::new(Wolf);
   |                          ^^^^^^^ `Fighter` is not dyn compatible
   |
note: for a trait to be dyn compatible it needs to allow building a vtable
      for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>
  --> src/main.rs:5:8
   |
 3 | trait Fighter {
   |       ------- this trait is not dyn compatible...
 4 |     fn name(&self) -> &'static str;
 5 |     fn compare<T: Fighter>(&self, other: &T); // ❌ méthode générique
   |        ^^^^^^^ ...because method `compare` has generic type parameters
   = help: consider moving `compare` to another trait
   = help: only type `Wolf` implements `Fighter`; consider using it directly instead.
```

**Ce qu'il faut lire.** Les compilateurs récents disent **« dyn compatible »** là où la documentation parle encore d'« object safety » : c'est la même chose. La note liste précisément la méthode fautive et la raison (paramètres génériques → pas de vtable possible).

**Correctif.** Déplacer la méthode générique dans un autre trait, la rendre dyn-compatible (`&dyn Trait` en paramètre) ou la marquer `where Self: Sized`. Fiche : [§3.9](03-concepts-rust.md#sec-3.9).

## <a id="sec-11.2"></a>11.2 Méthode de débogage d'emprunt

Quand le borrow checker refuse, suis ces cinq étapes :

1. Repère la variable disputée : laquelle se fait emprunter deux fois ?
2. Dessine les portées : qui emprunte quoi, et jusqu'où chaque prêt vit-il ? (N'oublie pas la règle NLL : un emprunt vit jusqu'à sa **dernière utilisation**, pas jusqu'à la fin du bloc.)
3. Réduis les portées (`{ }`, `let ... ;`) ou réordonne les instructions.
4. Si un `&mut` et un `&` coexistent, sépare en deux phases : lire d'abord, écrire ensuite.
5. En dernier recours, possède la donnée (`clone`, `to_owned`) — en comprenant le coût.

**Exemple tiré du projet : `Player::equip_item`.** Le code doit passer le nom du joueur à `Inventory::equip` tout en mutant l'inventaire. Le conflit apparaît si le travail passe par une **méthode du joueur lui-même** : le récepteur `&mut *self` emprunte alors tout le joueur, pendant que l'argument n'emprunte qu'un de ses champs :

```rust
// ❌ conflit : le récepteur `&mut *self` de la méthode couvre tout le joueur,
// et l'argument emprunte `self.character.name` en même temps
let message = self.equip_via_inventaire(index, &self.character.name)?;
```

En revanche, deux emprunts de **champs distincts** de `self` sont acceptés, même dans une seule expression : le compilateur raisonne sur des chemins (`(*self).inventory` contre `(*self).character.name`) et les juge disjoints. C'est ce que le code réel rend explicite par un **découpage de champs** :

```rust
let message = {
    let Player { character, inventory, .. } = self;
    inventory.equip(index, &character.name)?
};
```

Le découpage sépare `character` et `inventory` en deux emprunts indépendants : l'équivalent de `split_at_mut` pour une structure, qui reste correct quand plusieurs champs sont empruntés simultanément sur plusieurs instructions. C'est le même principe que `split_at_mut` sur une slice, ou `get_disjoint_mut` sur un tableau (Rust 1.86) quand les indices sont dynamiques. Voir [§3.2](03-concepts-rust.md#sec-3.2), [§7.7](07-specifications/07.07-game-entity.md) et le remède général en [§12.6](12-pieges-et-anti-patterns.md#sec-12.6).

**Quand l'erreur persiste**, réduis le problème à un exemple minimal : copie les types et la fonction fautive dans un petit fichier ou un test, enlève tout ce qui n'est pas nécessaire. Neuf fois sur dix, le conflit devient évident une fois le décor retiré — et tu obtiens une question précise à poser (sur le forum, à un collègue ou à ton propre raisonnement) plutôt qu'un « ça ne compile pas ».

## <a id="sec-11.3"></a>11.3 Après une erreur de test ou de lint

Les erreurs de compilation ne sont qu'une famille de messages. Voici comment lire les deux autres :

| Situation | Message typique | Ce qu'il faut lire | Où creuser |
|-----------|-----------------|--------------------|------------|
| Un test échoue | `assertion failed: ... left: ... right: ...` ou `panicked at ...` | Le nom du test, la ligne de l'assertion, les valeurs `left`/`right` ; relance-le seul avec `cargo test nom_du_test` | [§9.2](09-strategie-de-tests.md#sec-9.2), [§9.3](09-strategie-de-tests.md#sec-9.3) |
| Un lint clippy bloque | `error: redundant clone` ou `error: this `if` has identical blocks` | Le nom du lint, la suggestion `help:`, et la ligne pointée ; `-D warnings` transforme le lint en erreur | [§10.3](10-conventions-de-code.md#sec-10.3) |
| rustfmt refuse | `Diff in ...` | La mise en forme proposée ; lance `cargo fmt` puis vérifie le diff | [§10.3](10-conventions-de-code.md#sec-10.3) |
| `cargo check` échoue sur un module | `E0583` ou `E0432` | Le chemin du fichier ou de l'import : as-tu créé `mod.rs` et déclaré `pub mod` dans `lib.rs` ? | [§7.16](07-specifications/07.16-lib-main-prelude.md), [§3.10](03-concepts-rust.md#sec-3.10) |
| `cargo run` affiche une erreur de sauvegarde | `sauvegarde : ...` ou `E/S : ...` | Le message français de `SaveError`/`GameError` ; le fichier `save.json` est peut-être incohérent ou absent | [§5.9](05-conception-du-jeu.md#sec-5.9), [§7.15](07-specifications/07.15-systems-save.md) |

> **À consulter** : les pièges que ces erreurs illustrent sont regroupés par thème au [§12](12-pieges-et-anti-patterns.md), et la table [§14](14-correspondance-rust-book.md) relie chaque thème au chapitre du Rust Book correspondant.

---

[← §10. Conventions de code](10-conventions-de-code.md) · [§12. Pièges et anti-patterns →](12-pieges-et-anti-patterns.md)
