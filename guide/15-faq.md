[← Sommaire](../GUIDE.md)

# 15. FAQ

Les questions que tu te poseras en lisant le code, avec des réponses courtes qui renvoient aux fiches détaillées.

**Pourquoi pas de classes ?**
Une classe mélange données, comportement et héritage. Rust sépare : `struct` (données), `impl` (comportement), `trait` (contrat), composition (réutilisation). Résultat : pas de hiérarchies fragiles, pas de « diamond problem ».

**Pourquoi `Box<dyn Trait>` et pas `dyn Trait` tout seul ?**
`dyn Trait` est un DST — un type de taille inconnue à la compilation : on ne peut pas le poser sur la pile ni le retourner par valeur. `Box` fournit un pointeur possédé, et `&` un simple emprunt.

**Quelle différence entre `impl Trait` et `dyn Trait` dans un argument ?**
`fn f(x: impl Trait)` est générique : le compilateur monomorphise, donc zéro coût à l'exécution. `fn f(x: &dyn Trait)` fait un dispatch dynamique : un seul code compilé, avec un léger coût d'indirection. Seule la seconde permet une collection hétérogène.

**Pourquoi `self: Box<Self>` pour consommer un objet ?**
Pour prendre possession de la valeur cachée derrière le pointeur. Un `self` nu est interdit sur un trait object, car sa taille est inconnue ; `Box<Self>` est le receiver object-safe adapté à ce cas.

**Pourquoi mes quêtes n'utilisent-elles pas de lifetimes ?**
Parce qu'elles référencent des identifiants (`LocationId`, `NpcId`) au lieu d'emprunter le monde : moins de contraintes, et une sauvegarde simple. Les lifetimes sont pratiquées ailleurs, là où elles sont naturelles ([§3.3](03-concepts-rust.md#sec-3.3)).

**`String` ou `&str` ?**
`&str` est un emprunt : lecture seule, pas de propriété. `String` est une chaîne possédée, donc modifiable. En pratique : les paramètres acceptent `impl Into<String>` ou `&str`, et les retours possédés renvoient `String`.

**Quand `clone()` est-il acceptable ?**
Quand deux propriétaires indépendants sont réellement nécessaires (données de sauvegarde, envoi à un autre composant), ou pour simplifier un prototype. Jamais pour « faire taire » le borrow checker sans comprendre pourquoi il se plaint.

**Comment tester un jeu interactif ?**
En injectant l'I/O : `run_with(input: impl BufRead, output: impl Write)`. Les tests passent un `Cursor<&str>` et un `Vec<u8>`, et comparent la sortie.

**Comment rendre les combats reproductibles ?**
En injectant aussi le hasard : `Game` possède un `Dice<StdRng>` ; `Game::new_seeded(42)` et `Dice::new(StdRng::seed_from_u64(42))` donnent des séquences identiques. Aucun appel à `rand::rng()` global dans le cœur du jeu.

**Pourquoi un `lib.rs` en plus de `main.rs` ?**
Pour que les tests d'intégration (`tests/`) puissent importer le crate, et pour activer les doc tests. `main.rs` devient un mince point d'entrée.

**Pourquoi `thiserror` et pas `anyhow` ?**
`thiserror` définit des **types d'erreur** précis dans le cœur du jeu (récupérables, matchables). `anyhow` est pratique pour les applications jetables, mais efface les types. On peut l'utiliser plus tard pour les binaires.

---

[← §14. Correspondance avec le Rust Book](14-correspondance-rust-book.md) · [§16. Auto-évaluation →](16-auto-evaluation.md)
