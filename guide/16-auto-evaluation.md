[← Sommaire](../GUIDE.md)

# 16. Auto-évaluation

Après chaque phase, vérifie que tu sais répondre **sans regarder le code**. Cherche d'abord ta réponse, puis déplie le corrigé : chaque réponse tient en deux ou trois phrases et renvoie à la fiche qui la détaille.

## Ownership et borrowing

1. Pourquoi `let b = a;` invalide-t-il `a` pour un `String` mais pas pour un `u32` ?

    <details>
    <summary>Réponse</summary>

    `String` n'est pas `Copy` : l'assignation **déplace** la valeur et rend `a` inutilisable. `u32` est `Copy` : la copie est implicite et `a` reste utilisable. Détails en [§3.1](03-concepts-rust.md#sec-3.1).

    </details>

2. Quelle différence entre `Copy` et `Clone` ? Donner un type `Clone` mais pas `Copy`.

    <details>
    <summary>Réponse</summary>

    `Copy` copie **implicitement** (à l'assignation, à l'appel de fonction) et ne concerne que les types « plats » ; `Clone` copie **explicitement** (`valeur.clone()`) et convient à presque tout. Tout type `Copy` doit être `Clone`, mais l'inverse est faux : `String` est `Clone` sans être `Copy`. Voir [§3.1](03-concepts-rust.md#sec-3.1).

    </details>

3. Combien de `&mut T` simultanés sont autorisés ? Et de `&T` ?

    <details>
    <summary>Réponse</summary>

    Un seul `&mut T`, ou autant de `&T` que voulu — jamais les deux à la fois sur la même donnée. C'est la règle énoncée en [§3.2](03-concepts-rust.md#sec-3.2).

    </details>

4. Un emprunt vit-il toujours jusqu'à la fin du bloc ?

    <details>
    <summary>Réponse</summary>

    Non : règle NLL (Non-Lexical Lifetimes), un emprunt vit de sa création à sa **dernière utilisation**. C'est pourquoi certains exemples du guide compile malgré la présence d'un emprunt « après » une mutation. Voir [§3.2](03-concepts-rust.md#sec-3.2).

    </details>

5. Pourquoi passer `&mut player` à une méthode appelée sur `player.inventory` échoue-t-il, et comment `Player::equip_item` résout-il le conflit ?

    <details>
    <summary>Réponse</summary>

    `&mut player` emprunte tout le `Player` ; accéder à `player.inventory` derrière un autre emprunt crée un conflit (E0499 ou E0502). `Player::equip_item` découpe les champs (`let Player { character, inventory, .. } = self`) pour emprunter les deux **disjointement**. Voir [§3.2](03-concepts-rust.md#sec-3.2) et [§7.7](07-specifications/07.07-game-entity.md).

    </details>

6. Quand une lifetime explicite est-elle nécessaire ?

    <details>
    <summary>Réponse</summary>

    Quand le compilateur ne peut pas la déduire : typiquement quand **plusieurs** paramètres passés par référence rendent ambigu le choix pour la valeur de retour, ou quand une struct porte une référence. Avec un seul `&` en entrée, l'éllision suffit. Voir [§3.3](03-concepts-rust.md#sec-3.3).

    </details>

## Traits et génériques

7. Quelle est la différence entre une méthode par défaut et une méthode requise ?

    <details>
    <summary>Réponse</summary>

    Une méthode **requise** n'a pas de corps : chaque `impl` doit la fournir. Une méthode **par défaut** a un corps fourni par le trait, redéfinissable, et ne s'appuie que sur les primitives du contrat (comme `is_alive` sur `current_hp`). Voir [§3.7](03-concepts-rust.md#sec-3.7).

    </details>

8. Que promet exactement `-> impl Trait` et en quoi diffère-t-il d'un paramètre générique ?

    <details>
    <summary>Réponse</summary>

    `-> impl Trait` promet **un seul** type concret, fixé par le corps de la fonction, que l'appelant ne connaît que par son contrat. Un paramètre générique laisse **l'appelant** choisir le type concret. Voir [§3.8](03-concepts-rust.md#sec-3.8).

    </details>

9. Pourquoi une méthode générique dans un trait empêche-t-elle `Box<dyn Trait>` ?

    <details>
    <summary>Réponse</summary>

    Une méthode générique existerait en une infinité de versions (une par type concret), alors que la vtable de `dyn Trait` n'en contient qu'une : le compilateur refuse (E0038). Voir [§3.9](03-concepts-rust.md#sec-3.9).

    </details>

10. Que signifie `where Self: Sized` ?

    <details>
    <summary>Réponse</summary>

    C'est un opt-out de la compatibilité `dyn` : la méthode exige un type de taille connue, elle est retirée de la vtable et n'existe pas sur `dyn Trait`. Voir [§3.9](03-concepts-rust.md#sec-3.9).

    </details>

11. Quand préférer un enum à `dyn Trait` ?

    <details>
    <summary>Réponse</summary>

    Enum quand l'ensemble de cas est **fermé** et connu (match exhaustif, zéro allocation) ; `dyn Trait` quand les implémentations sont **ouvertes** (types futurs ou externes) ou qu'il faut une collection hétérogène. Voir [§2.3](02-rust-et-la-poo.md#sec-2.3) et [§3.9](03-concepts-rust.md#sec-3.9).

    </details>

## Enums et matching

12. Pourquoi `Option<T>` est-il préférable à `null` ?

    <details>
    <summary>Réponse</summary>

    Une valeur de type `T` n'est **jamais** absente ; seule une valeur `Option<T>` peut l'être, et le compilateur oblige à traiter le cas `None` avant d'accéder à la valeur. Pas d'exception « pointeur nul » à l'exécution. Voir [§3.5](03-concepts-rust.md#sec-3.5).

    </details>

13. Que se passe-t-il si un `match` oublie un variant ?

    <details>
    <summary>Réponse</summary>

    Le code ne **compile pas** (E0004, motif non exhaustif) : le compilateur liste les variantes manquantes. Impossible d'oublier un site d'appel quand l'enum évolue. Voir [§3.6](03-concepts-rust.md#sec-3.6).

    </details>

14. Différence entre `if let` et `match` ?

    <details>
    <summary>Réponse</summary>

    `if let` teste **un** motif ; `match` est exhaustif et peut combiner variantes, alternatives et gardes. `if let` pour un seul cas, `match` dès qu'il y en a plusieurs. Voir [§3.6](03-concepts-rust.md#sec-3.6).

    </details>

## Erreurs

15. Quand utiliser `panic!` plutôt que `Result` ?

    <details>
    <summary>Réponse</summary>

    `panic!` pour les **bugs** (invariant violé, état impossible) ; `Result` pour les **échecs attendus** (saisie invalide, fichier absent) que l'appelant peut traiter. Voir [§3.11](03-concepts-rust.md#sec-3.11).

    </details>

16. Que fait `?` exactement ? Quel trait est requis ?

    <details>
    <summary>Réponse</summary>

    `expr ?` **extrait** la valeur en cas de `Ok` et **retourne immédiatement** `Err(...)` en cas d'échec, en convertissant l'erreur par `From` si besoin — d'où le trait `From` requis, et une fonction qui retourne un `Result`. Voir [§3.11](03-concepts-rust.md#sec-3.11).

    </details>

17. Pourquoi `#[from]` simplifie-t-il la propagation ?

    <details>
    <summary>Réponse</summary>

    `#[from]` génère `impl From<E>` sur la variante englobante : `?` convertit alors automatiquement l'erreur interne, sans code de conversion manuel. Voir [§3.11](03-concepts-rust.md#sec-3.11).

    </details>

## Architecture

18. Pourquoi `Player` contient-il `Character` au lieu d'en hériter ?

    <details>
    <summary>Réponse</summary>

    Parce qu'il n'y a pas d'héritage en Rust : `Player` **contient** un `Character` et délègue explicitement via le trait `Entity`. La composition rend les comportements partagés et leurs dépendances visibles, et évite les hiérarchies fragiles. Voir [§2.2](02-rust-et-la-poo.md#sec-2.2).

    </details>

19. Pourquoi l'inventaire ne contient-il pas des `&dyn Item` ?

    <details>
    <summary>Réponse</summary>

    Parce que l'inventaire doit **posséder** ses objets : une référence imposerait une lifetime à toute la structure et interdirait de stocker ou déplacer les objets librement. D'où `InventoryItem`, un enum de `Box<dyn …>`. Voir [§3.9](03-concepts-rust.md#sec-3.9) et [§7.6](07-specifications/07.06-items.md).

    </details>

20. Pourquoi `Game` possède-t-il toutes les données au lieu de les partager ?

    <details>
    <summary>Réponse</summary>

    Un seul propriétaire évite `Rc<RefCell<…>>` et les conflits d'emprunt : chaque action reçoit `&mut` (ou des emprunts disjoints de champs) là où il faut, et tout reste testable sans état global. Voir [§3.13](03-concepts-rust.md#sec-3.13) et [§6.4](06-architecture.md#sec-6.4).

    </details>

---

[← §15. FAQ](15-faq.md) · [§17. Journal de progression →](17-journal-de-progression.md)
