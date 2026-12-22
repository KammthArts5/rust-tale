[← Sommaire](../GUIDE.md)

# 11. Lire les erreurs du compilateur

Le compilateur Rust est un professeur. Face à une erreur, lis **le premier** message — les suivants sont souvent de simples conséquences — puis les suggestions (`help:`), puis la ligne pointée. Le tableau ci-dessous récapitule les erreurs que tu rencontreras le plus dans ce projet.

| Code | Nom | Cause typique | Correctif |
|------|-----|---------------|-----------|
| `E0382` | use of moved value | valeur utilisée après un move | emprunter (`&`), cloner, réordonner |
| `E0502` | borrow conflict (immut + mut) | lecture et écriture simultanées | réduire la portée, cloner, champs disjoints |
| `E0499` | two mutable borrows | deux `&mut` sur la même valeur | un seul à la fois, `split_at_mut`, `get_disjoint_mut` |
| `E0505` | cannot move out while borrowed | move pendant un emprunt actif | cloner, réordonner, terminer l'emprunt d'abord |
| `E0507` | cannot move out of borrowed content | déplacement derrière `&` | `clone()`, `std::mem::take`, `Option::take` |
| `E0716` | temporary value dropped while borrowed | valeur temporaire empruntée (`String::from(..).trim()`) | lier le temporaire à un `let` avant d'emprunter |
| `E0106` | missing lifetime specifier | retour de référence ambigu | annoter `<'a>` ou retourner une valeur possédée |
| `E0277` | trait bound not satisfied | type sans le trait requis | implémenter le trait, corriger la borne |
| `E0038` | trait not object-safe | méthode générique, `Self` en retour | rendre la méthode object-safe (`&dyn Trait` en paramètre, `where Self: Sized`) ou renoncer à `dyn` pour ce trait |
| `E0119` | conflicting implementations | deux impls incompatibles | newtype, spécialiser, retirer un impl |
| `E0308` | mismatched types | types incompatibles | lire `expected` / `found`, corriger |
| `E0282` | type annotations needed | type non déductible par le compilateur | annoter le type (`: u32`, `::<T>`) |
| `E0433` | failed to resolve | chemin erroné (module non déclaré, `use` manquant) | vérifier `mod` / `use` et le chemin (`crate::`, `super::`) |
| `E0599` | no method found | trait non importé, méthode absente | `use` le trait, vérifier l'impl |
| `E0004` | non-exhaustive patterns | `match` sans tous les variants | ajouter le(s) bras manquant(s), ou `_` assumé |
| `E0658` | unstable feature | API nightly | utiliser une alternative stable |

> **Note de version** : `get_disjoint_mut` (Rust 1.86) et l'upcasting de trait objects (`&dyn Sub` vers `&dyn Super`, 1.86) ne sont pas disponibles sur rustc 1.85. Le guide demande rustc ≥ 1.85 (édition 2024) et **recommande 1.86** pour ces deux API ; sur 1.85, remplace-les par `split_at_mut` et des méthodes de conversion explicites.

## <a id="sec-11.1"></a>11.1 Six diagnostics annotés

Les messages ci-dessous sont des sorties **réelles** de `rustc` (édition 2024), reproduites sur des extraits minimaux — les chemins et numéros de ligne varient, le contenu non. Pour chaque diagnostic : le code qui le déclenche, ce que le compilateur affiche, comment le lire, et le correctif.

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
let first = &mut hp;
let second = &mut hp; // ❌
*first += 5;
*second += 5;
```

```text
error[E0499]: cannot borrow `hp` as mutable more than once at a time
 --> src/main.rs:4:18
  |
3 |     let first = &mut hp;
  |                 ------- first mutable borrow occurs here
4 |     let second = &mut hp;
  |                  ^^^^^^^ second mutable borrow occurs here
5 |     *first += 5;
  |     ----------- first borrow later used here
```

**Ce qu'il faut lire.** Le compilateur montre les deux `&mut` : le second est refusé tant que le premier a encore une utilisation après lui. Si tu terminais avec `first` avant de créer `second`, le code passerait (NLL).

**Correctif.** Séquentieliser les mutations, découper la donnée (`split_at_mut`, `get_disjoint_mut`) ou passer par des champs disjoints. Fiche : [§3.2](03-concepts-rust.md#sec-3.2).

### E0716 — temporaire libéré pendant l'emprunt

```rust
let title: &str = String::from("Rust-Tale").trim(); // ❌
println!("{title}");
```

```text
error[E0716]: temporary value dropped while borrowed
 --> src/main.rs:2:23
  |
2 |     let title: &str = String::from("Rust-Tale").trim();
  |                       ^^^^^^^^^^^^^^^^^^^^^^^^^       - temporary value
  |                       |                                is freed at the end
  |                       |                                of this statement
  |                       creates a temporary value which is freed while
  |                       still in use
  |
help: consider using a `let` binding to create a longer lived value
  |
2 ~     let binding = String::from("Rust-Tale");
3 ~     let title: &str = binding.trim();
```

**Ce qu'il faut lire.** La chaîne construite dans l'expression est un **temporaire** : il meurt en fin d'instruction, et `trim()` — qui retourne une référence — ne peut pas lui survivre. Le `help:` suggère exactement le remède.

**Correctif.** Lier le temporaire à un `let` d'abord, puis emprunter ; ou posséder la donnée (`to_string()`). Fiche : [§3.3](03-concepts-rust.md#sec-3.3).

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
error[E0599]: no method named `shout` found for struct `Wolf` in the
              current scope
  --> src/main.rs:16:25
   |
 3 |         fn shout(&self) -> &'static str;
   |            ----- the method is available for `Wolf` here
...
16 |     println!("{}", Wolf.shout());
   |                         ^^^^^ method not found in `Wolf`
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Loud` which provides `shout` is implemented but not in scope;
      perhaps you want to import it
   |
 1 + use crate::traits::Loud;
```

**Ce qu'il faut lire.** Le message dit où la méthode **existe** (l'impl du trait) et explique la règle : les méthodes de trait ne sont visibles que si le trait est dans la portée. La suggestion `use …` est souvent le correctif complet.

**Correctif.** Importer le trait (`use rust_tale::traits::Item;`) ou passer par le prelude. Fiche : [§3.7](03-concepts-rust.md#sec-3.7).

### E0038 — trait non compatible `dyn`

```rust
trait Fighter {
    fn name(&self) -> &'static str;
    fn compare<T: Fighter>(&self, other: &T); // ❌ méthode générique
}

let fighter: Box<dyn Fighter> = Box::new(Wolf);
```

```text
error[E0038]: the trait `Fighter` is not dyn compatible
  --> src/main.rs:16:26
   |
16 |     let fighter: Box<dyn Fighter> = Box::new(Wolf);
   |                          ^^^^^^^ `Fighter` is not dyn compatible
   |
note: for a trait to be dyn compatible it needs to allow building a vtable
  --> src/main.rs:3:8
   |
 2 |     fn name(&self) -> &'static str;
 3 |     fn compare<T: Fighter>(&self, other: &T);
   |        ^^^^^^^ ...because method `compare` has generic type parameters
   = help: consider moving `compare` to another trait
```

**Ce qu'il faut lire.** Les compilateurs récents disent **« dyn compatible »** là où la documentation parle encore d'« object safety » : c'est la même chose. La note liste précisément la méthode fautive et la raison (paramètres génériques → pas de vtable possible).

**Correctif.** Déplacer la méthode générique dans un autre trait, la rendre object-safe (`&dyn Trait` en paramètre) ou la marquer `where Self: Sized`. Fiche : [§3.9](03-concepts-rust.md#sec-3.9).

## <a id="sec-11.2"></a>11.2 Méthode de débogage d'emprunt

Quand le borrow checker refuse, suis ces cinq étapes :

1. Repère la variable disputée : laquelle se fait emprunter deux fois ?
2. Dessine les portées : qui emprunte quoi, et jusqu'où chaque prêt vit-il ?
3. Réduis les portées (`{ }`, `let ... ;`) ou réordonne les instructions.
4. Si un `&mut` et un `&` coexistent, sépare en deux phases : lire d'abord, écrire ensuite.
5. En dernier recours, possède la donnée (`clone`, `to_owned`) — en comprenant le coût.

> **À consulter** : les pièges que ces erreurs illustrent sont regroupés par thème au [§12](12-pieges-et-anti-patterns.md), et la table [§14](14-correspondance-rust-book.md) relie chaque thème au chapitre du Rust Book correspondant.

---

[← §10. Conventions de code](10-conventions-de-code.md) · [§12. Pièges et anti-patterns →](12-pieges-et-anti-patterns.md)
