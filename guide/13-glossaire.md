[← Sommaire](../GUIDE.md)

# 13. Glossaire

Les termes techniques utilisés dans le guide, regroupés par thème :

## Ownership et mémoire

| Terme | Définition |
|-------|-----------|
| **Ownership** | Un seul propriétaire par valeur ; libération automatique à la fin de portée. |
| **Move** | Transfert de propriété ; la source devient invalide. |
| **Copy** | Type copié bit à bit implicitement (types simples sans allocation). |
| **Clone** | Duplication explicite (`.clone()`), potentiellement coûteuse. |
| **Borrow** | Emprunt temporaire d'une valeur (`&T` ou `&mut T`). |
| **Lifetime** | Durée de validité d'une référence, vérifiée à la compilation. |
| **Elision** | Règles qui permettent d'omettre les lifetimes explicites. |
| **Drop** | Destruction automatique et déterministe d'une valeur. |
| **DST** | *Dynamically Sized Type* : taille inconnue à la compilation (`str`, `[T]`, `dyn Trait`). |
| **Fat pointer** | Pointeur + métadonnée (longueur ou vtable). |
| **Interior mutability** | Mutation à travers `&self` (Cell, RefCell, Mutex). |

## Traits et génériques

| Terme | Définition |
|-------|-----------|
| **Trait** | Contrat de méthodes, avec implémentations par défaut optionnelles. |
| **Trait bound** | Contrainte `T: Trait` sur un paramètre générique. |
| **Supertrait** | `trait A: B` : implémenter `A` exige `B`. |
| **Object safety** | Conditions pour utiliser un trait comme `dyn Trait`. |
| **Trait object** | `dyn Trait` : valeur de type effacé, dispatch dynamique. |
| **VTable** | Table de pointeurs de fonctions pour le dispatch dynamique. |
| **Monomorphisation** | Génération d'une version spécialisée par type concret. |
| **impl Trait** | Sucre syntaxique : paramètre générique (argument) ou type concret anonyme (retour). |
| **Type associé** | `trait T { type Item; }` — type défini par l'implémentation. |
| **PhantomData** | Marqueur de type sans données runtime (lifetime, variance). |
| **Orphan rule** | Un impl doit concerner au moins un type ou trait local. |
| **Newtype** | Struct à un champ, pour contourner l'orphan rule ou typer fort. |

## Organisation

| Terme | Définition |
|-------|-----------|
| **Crate** | Unité de compilation (binaire ou bibliothèque). |
| **Module** | Espace de noms et frontière de visibilité. |
| **Prelude** | Module de ré-exports courants. |
| **Visibility** | `pub`, `pub(crate)`, `pub(super)`, privé par défaut. |
| **Feature** | Option de compilation d'un crate (Cargo). |
| **DTO** | *Data Transfer Object* : structure de données pour la persistance. |
| **ADR** | *Architecture Decision Record* : décision d'architecture documentée. |
| **MVP** | *Minimum Viable Product* (produit minimum viable) : périmètre minimal jouable de bout en bout ; ici les phases 0–5, le reste étant des extensions. |

## Erreurs et tests

| Terme | Définition |
|-------|-----------|
| **Result** | Enum `Ok(T)` ou `Err(E)` pour les opérations faillibles. |
| **Option** | Enum `Some(T)` ou `None` pour l'absence de valeur. |
| **`?`** | Opérateur de propagation d'erreur (retour anticipé). |
| **Panic** | Erreur irrécupérable ; doit rester exceptionnelle. |
| **Doc test** | Exemple de documentation compilé et exécuté par `cargo test`. |
| **Seed** | Graine d'un générateur aléatoire, pour des tests déterministes. |

---

[← §12. Pièges et anti-patterns](12-pieges-et-anti-patterns.md) · [§14. Correspondance avec le Rust Book →](14-correspondance-rust-book.md)
