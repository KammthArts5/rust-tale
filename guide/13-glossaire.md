[← Sommaire](../GUIDE.md)

# 13. Glossaire

Les termes techniques employés dans le guide, regroupés par thème. Chaque définition est courte ; la colonne « Dans le projet » donne un exemple concret ou un lien vers la fiche qui approfondit. Quand un terme t'échappe en lisant un chapitre, reviens ici puis ouvre la fiche [§3](03-concepts-rust.md) correspondante : le vocabulaire Rust est précis, et le confondre mène souvent à une erreur de raisonnement.

## Ownership, mémoire et références

| Terme | Définition | Dans le projet |
|-------|-----------|----------------|
| **Ownership** | Règle fondamentale : chaque valeur a un seul propriétaire ; quand il sort de portée, la valeur est libérée. | `Game` possède `player`, `world`, `quests`, `dice` ; voir [§3.1](03-concepts-rust.md#sec-3.1). |
| **Move** | Transfert de propriété d'une valeur non `Copy` ; la source devient inutilisable. | `let item = inventory.remove(0)?;` déplace l'objet hors du sac. |
| **Copy** | Type copié bit à bit implicitement à l'assignation ou au passage d'argument. | `Direction`, `EquipmentSlot`, `u32`, `CharacterClass` ; voir [§3.1](03-concepts-rust.md#sec-3.1). |
| **Clone** | Duplication explicite via `.clone()`, éventuellement coûteuse. | `SaveData` et `ItemBlueprint` dérivent `Clone` pour les sauvegardes et les tests. |
| **Borrow** | Emprunt temporaire d'une valeur : `&T` (partagé) ou `&mut T` (exclusif). | `World::location(&self)` renvoie `Option<&Location>` ; voir [§3.2](03-concepts-rust.md#sec-3.2). |
| **Borrow checker** | Analyse du compilateur qui vérifie les règles d'emprunt et de durée de vie à la compilation. | Il refuse deux `&mut` simultanés et les retours de temporaires ([§11](11-erreurs-compilateur.md)). |
| **Lifetime** | Durée pendant laquelle une référence reste valide, vérifiée à la compilation. | Annotée `'a`, `'world` dans les exemples de [§3.3](03-concepts-rust.md#sec-3.3) ; élidée dans `World::location`. |
| **Elision** | Règles qui permettent d'omettre les lifetimes explicites dans certains cas (un seul `&` en entrée, `&self`…). | `fn location(&self, id: LocationId) -> Option<&Location>` n'a pas besoin d'annotation. |
| **NLL** | *Non-Lexical Lifetimes* : un emprunt vit jusqu'à sa dernière utilisation, pas jusqu'à la fin du bloc. | Permet de réordonner des lectures et écritures sans `RefCell` ([§3.2](03-concepts-rust.md#sec-3.2)). |
| **Drop** | Destruction automatique et déterministe d'une valeur à la fin de sa portée (RAII). | Un `Box<dyn Item>` libère l'objet possédé quand le sac ou le combat se termine. |
| **RAII** | *Resource Acquisition Is Initialization* : la durée de vie d'une ressource est liée à celle de la valeur qui la possède. | Fichier, `String`, `Vec`, `Box` sont libérés automatiquement par `Drop`. |
| **Mutabilité** | Capacité à modifier une valeur ; en Rust, une variable doit être déclarée `mut` pour être mutée. | `let mut game = Game::new();` ; `&mut self` sur `Player::equip_item`. |
| **DST** | *Dynamically Sized Type* : type dont la taille n'est pas connue à la compilation (`str`, `[T]`, `dyn Trait`). | `dyn Equippable` derrière `Box` ([§3.9](03-concepts-rust.md#sec-3.9)). |
| **Fat pointer** | Pointeur accompagné d'une métadonnée : longueur pour une slice, pointeur de vtable pour `dyn Trait`. | `&dyn Combatant` et `Box<dyn Item>` sont des pointeurs épais. |
| **Smart pointer** | Type qui possède une valeur et implémente `Deref`/`Drop` (`Box`, `Rc`, `RefCell`…). | `Box<dyn Equippable>` pour les objets de l'inventaire ; `Rc<RefCell>` volontairement absent du cœur. |
| **Interior mutability** | Mutation à travers un `&self` partagé, vérifiée à l'exécution (`Cell`, `RefCell`, `Mutex`). | Expliquée et mise en garde en [§3.13](03-concepts-rust.md#sec-3.13) et [§12.2](12-pieges-et-anti-patterns.md#sec-12.2). |

## Types, données et pattern matching

| Terme | Définition | Dans le projet |
|-------|-----------|----------------|
| **Struct** | Agrégat nommé de champs, avec des méthodes via `impl`. | `Character`, `Player`, `Inventory`, `SaveData` ; voir [§3.4](03-concepts-rust.md#sec-3.4). |
| **Enum** | Type somme : une valeur est l'une des variantes déclarées. | `Command`, `ItemBlueprint`, `GameEvent`, `EquipmentSlot` ; voir [§3.5](03-concepts-rust.md#sec-3.5). |
| **Type somme** | Autre nom d'un enum : un ensemble fini de cas mutuellement exclusifs. | `CombatState::{Ongoing, Victory, Defeat, Fled}`. |
| **Variante** | Un des cas d'un enum, éventuellement porteur de données. | `ItemBlueprint::Weapon { name, attack, speed }`. |
| **Newtype** | Struct à un seul champ qui type fortement une valeur. | `LocationId(u32)`, `NpcId(u32)`, `QuestId(u32)`. |
| **Tuple struct** | Struct dont les champs sont positionnels (`struct A(u32, u32);`). | `LocationId(pub u32)` se construit et s'indexe comme un tuple. |
| **Pattern matching** | Décomposition et test de valeurs par motif (`match`, `if let`, `let ... else`). | `match command { ... }` dans `Game::handle` ; voir [§3.6](03-concepts-rust.md#sec-3.6). |
| **Exhaustivité** | Propriété d'un `match` qui couvre toutes les variantes possibles ; sinon le compilateur émet E0004. | Garantit qu'ajouter un variant à `Command` force à traiter tous les sites. |
| **`_` (wildcard)** | Motif qui ignore une valeur ou couvre les cas restants. | `let Player { character, inventory, .. } = self;` ignore les autres champs. |
| **Garde de motif** | Condition supplémentaire après un motif : `Some(x) if x > 0`. | Utilisée dans certains `match` de tests et d'erreurs. |
| **`Option<T>`** | Enum `Some(T)` ou `None` pour représenter une absence sans pointeur nul. | `self.combat.as_mut()` renvoie `Option<&mut Combat>`. |
| **`Result<T, E>`** | Enum `Ok(T)` ou `Err(E)` pour une opération faillible. | `parse` renvoie `Result<Command, ParseError>` ; voir [§3.11](03-concepts-rust.md#sec-3.11). |
| **`String`** | Chaîne UTF-8 possédée, extensible, allouée sur le tas. | `character.name: String`, `Command::Talk(String)`. |
| **`&str`** | Emprunt de chaîne UTF-8, généralement une slice de `String` ou une chaîne statique. | `fn name(&self) -> &str`, constantes `POTION_NAME`. |
| **`Vec<T>`** | Tableau dynamique possédé, ordonné. | `Inventory::items`, `Combat::enemies`, `QuestLog::quests`. |
| **`HashMap<K, V>`** | Table de hachage possédée ; ordre d'itération non garanti. | `World` retrouve ses lieux et PNJ par `LocationId` / `NpcId`. |
| **`BTreeMap<K, V>`** | Table triée possédée ; nécessite `K: Ord`, itération déterministe. | Équipement du joueur : `BTreeMap<EquipmentSlot, BoxedEquippable>`, JSON lisible. |
| **`Ord`** | Trait d'ordre total (`PartialOrd` + `Eq`), requis par `BTreeMap` et `sort`. | Dérivé sur `EquipmentSlot` pour un affichage et une sérialisation stables. |
| **`PartialEq`** | Trait de comparaison `==`/`!=` ; `Eq` en est la version d'équivalence totale. | Dérivé sur `SaveData` pour les tests d'aller-retour. |
| **`Display`** | Trait de formatage destiné à l'utilisateur (`{}`), distinct de `Debug` (`{:?}`). | Implémenté pour `EquipmentSlot` et `Direction` pour afficher en français. |
| **`#[derive(...)]`** | Génère automatiquement des impls de traits standards ou de macros comme `serde`. | `#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]` sur `SaveData`. |

## Traits, génériques et polymorphisme

| Terme | Définition | Dans le projet |
|-------|-----------|----------------|
| **Trait** | Contrat de méthodes, avec méthodes requises et/ou méthodes par défaut. | `Entity`, `Combatant`, `Item`, `Consumable`, `Equippable` ; voir [§3.7](03-concepts-rust.md#sec-3.7). |
| **Méthode requise** | Méthode sans corps que chaque `impl` doit fournir. | `Entity::current_hp`, `Item::blueprint`. |
| **Méthode par défaut** | Méthode avec corps fournie par le trait, redéfinissable. | `Entity::is_alive`, `Combatant::crit_chance`. |
| **Trait bound** | Contrainte `T: Trait` ou `impl Trait` sur un paramètre générique. | `Dice<R: Rng>`, `run_with(&mut self, input: impl BufRead, output: impl Write)`. |
| **`where`** | Clause pour écrire des bornes plus lisibles ou complexes. | `where Self: Sized` pour retirer une méthode de la vtable. |
| **Supertrait** | `trait A: B` : implémenter `A` exige de respecter `B`. | `Consumable: Item`, `Equippable: Item`. |
| **Object safety / dyn-compatibilité** | Conditions pour qu'un trait soit utilisable comme `dyn Trait` (pas de méthode générique, pas de `Self` par valeur…). | `Equippable` est dyn-compatible ; `Dice<R>` est générique, pas un trait object. |
| **Trait object** | Valeur de type effacé `dyn Trait`, dispatchée dynamiquement via vtable. | `Box<dyn Consumable>`, `&dyn Entity`, `&dyn Combatant`. |
| **VTable** | Table de pointeurs de fonctions associée à un trait object. | Permet d'appeler `consume` sur `Box<dyn Consumable>` sans connaître `Potion`. |
| **Monomorphisation** | Génération d'une version spécialisée du code pour chaque type concret d'un générique. | `Dice<StdRng>` est compilé pour `StdRng` ; `run_with` pour `Cursor`/`Vec<u8>`. |
| **Dispatch statique** | Résolution de l'appel à la compilation (génériques). | `Dice<R>::roll` par monomorphisation. |
| **Dispatch dynamique** | Résolution de l'appel à l'exécution via vtable (`dyn Trait`). | `item.blueprint()` sur un `InventoryItem` contenant un `Box<dyn Equippable>`. |
| **`impl Trait`** | Sucre syntaxique : en paramètre, équivaut à un générique ; en retour, désigne un type concret anonyme. | `pub fn new(name: impl Into<String>) -> Self`. |
| **Type associé** | Type déclaré dans un trait et fixé par l'implémentation. | `impl FromStr for Direction { type Err = ParseError; ... }`. |
| **Orphan rule** | On ne peut implémenter un trait que si le type ou le trait est local au crate. | `impl FromStr for Direction` est permis car `Direction` est local. |
| **`self: Box<Self>`** | Receiver qui prend possession d'un objet boxé tout en restant dyn-compatible. | `Consumable::consume(self: Box<Self>, ...)` libère l'objet après usage. |
| **`PhantomData`** | Marqueur de type sans données à l'exécution, utile pour la variance ou les lifetimes. | Non utilisé dans le cœur du jeu ; mentionné pour mémoire ([`examples/05_lifetimes.rs`](../examples/05_lifetimes.rs)). |

## Erreurs, tests et outillage

| Terme | Définition | Dans le projet |
|-------|-----------|----------------|
| **`?`** | Opérateur qui extrait `Ok`/`Some` et retourne immédiatement l'erreur en la convertissant via `From`. | `std::fs::read_to_string(path)?` dans `systems::save::load`. |
| **`From` / `#[from]`** | Trait de conversion d'erreur ; `thiserror` génère `From` avec `#[from]`. | `GameError::Io(#[from] std::io::Error)` ; voir [§3.11](03-concepts-rust.md#sec-3.11). |
| **Erreur typée** | Erreur représentée par un enum/variant précis plutôt qu'une chaîne. | `InventoryError::Full`, `CombatError::TargetDead`, `SaveError::InvalidData(String)`. |
| **Alias de type** | Nom donné à un type (`type Result<T> = ...`). | `errors::Result<T>` = `Result<T, GameError>` ; attention au piège `Result<A, B>` ([§7.1](07-specifications/07.01-errors.md)). |
| **`thiserror`** | Crate qui génère `Display`/`Error`/`From` pour des enums d'erreurs via `#[derive(Error)]`. | `errors.rs`. |
| **`anyhow`** | Crate d'erreur effacée pratique pour les binaires ; non utilisé dans le cœur. | Justifié dans la FAQ ([§15](15-faq.md)). |
| **Panic** | Erreur irrécupérable qui déroule la pile ; réservée aux bugs et `unwrap()` interdits hors tests. | `panic!`/`unwrap()` expliqués en [§12.5](12-pieges-et-anti-patterns.md#sec-12.5). |
| **`unwrap()` / `expect()`** | Extrait la valeur ou panique ; `expect` ajoute un message. | Interdits dans le code de jeu sauf `expect("invariant : …")` ; normaux dans les tests. |
| **Assertion** | Vérification qui fait échouer le test si la condition est fausse. | `assert!(text.contains("Village"))`, `assert_eq!(loaded, expected)`, `matches!`. |
| **Test unitaire** | Test dans `#[cfg(test)] mod tests` du module, accédant aux items privés. | 131 tests dans `src/` ; voir [§9.2](09-strategie-de-tests.md#sec-9.2). |
| **Test d'intégration** | Test dans `tests/` qui utilise l'API publique du crate comme un utilisateur externe. | `tests/game_flow.rs` (5 scénarios) et `tests/guide_links.rs` ([§9.4](09-strategie-de-tests.md#sec-9.4)). |
| **Doc test** | Bloc de code d'un commentaire `///` compilé et exécuté par `cargo test`. | Exemples de `Entity::heal` et `Dice` ([§9.5](09-strategie-de-tests.md#sec-9.5)). |
| **`#[cfg(test)]`** | Attribut qui compile le bloc uniquement pour `cargo test`. | `#[cfg(test)] mod tests` dans chaque fichier de jeu. |
| **RNG** | Générateur de nombres aléatoires (*Random Number Generator*). | `rand::Rng`, `StdRng` dans `Dice<R: Rng>`. |
| **Seed** | Graine qui rend un générateur aléatoire reproductible. | `StdRng::seed_from_u64(42)`, `Game::new_seeded(42)` ; voir [§9.3](09-strategie-de-tests.md#sec-9.3). |
| **CI** | *Continuous Integration* : chaîne automatisée qui rejoue fmt, clippy et tests à chaque changement. | Ici le rituel local équivalent est `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`. |
| **`Cursor` / `Vec<u8>`** | Adaptateur de lecture en mémoire (`std::io::Cursor`) et tampon de sortie qui implémente `Write`. | Injectés dans `Game::run_with` pour tester sans terminal. |
| **`BufRead` / `Write`** | Traits d'E/S standard pour lire ligne par ligne / écrire des octets ; acceptés en paramètres génériques. | `run_with(input: impl BufRead, output: impl Write)`. |

## Organisation, compilation et projet

| Terme | Définition | Dans le projet |
|-------|-----------|----------------|
| **Crate** | Unité de compilation Cargo : bibliothèque ou binaire. | Le crate `rust-tale` produit la lib `rust_tale` et le binaire `rust-tale`. |
| **Bibliothèque (`lib.rs`)** | Crate importable par les tests, exemples et doc tests. | `src/lib.rs` déclare `pub mod …` ; voir [§7.16](07-specifications/07.16-lib-main-prelude.md). |
| **Binaire (`main.rs`)** | Point d'entrée exécutable ; mince ici, il appelle la bibliothèque. | `src/main.rs` charge `save.json` puis lance `Game::run_with`. |
| **Module** | Espace de noms et frontière de visibilité ; déclaré par `mod`. | `game`, `traits`, `items`, `systems` ; voir [§3.10](03-concepts-rust.md#sec-3.10). |
| **`mod.rs`** | Fichier racine d'un module dossier (`src/game/mod.rs`). | `game/mod.rs`, `traits/mod.rs`, `items/mod.rs`, `systems/mod.rs`. |
| **Visibilité** | Contrôle d'accès : privé par défaut, `pub`, `pub(crate)`, `pub(super)`. | Champs privés dans `Game`, `pub` sur l'API publique. |
| **Prelude** | Module de ré-exports pratiques, importé par `use rust_tale::prelude::*;`. | `src/prelude.rs` ré-exporte `GameError`, `Result`, `Player`, `Item`, etc. |
| **Chemin (`crate::`, `super::`)** | Façon de désigner un item dans l'arbre des modules. | `crate::items::Potion`, `super::*` dans les tests. |
| **Feature** | Option de compilation activée dans `Cargo.toml`. | Non utilisée ici ; `serde` est activé avec `features = ["derive"]` pour la dépendance. |
| **`Cargo.toml`** | Manifeste du paquet : nom, édition, dépendances. | Dépendances `rand 0.9`, `serde 1`, `serde_json 1`, `thiserror 2`. |
| **Édition** | Ensemble de règles linguistiques et de compatibilité d'une version de Rust. | Édition 2024 (rustc ≥ 1.85) ; voir [§1](01-mise-en-place.md). |
| **rustfmt** | Formateur officiel du code Rust. | `cargo fmt`, `cargo fmt --check` ([§10.3](10-conventions-de-code.md#sec-10.3)). |
| **clippy** | Linter officiel de Rust. | `cargo clippy --all-targets -- -D warnings` ([§10.3](10-conventions-de-code.md#sec-10.3)). |
| **rustdoc** | Outil et format de documentation des commentaires `///` et `//!`. | `cargo doc --no-deps --open`, doc tests ([§10.4](10-conventions-de-code.md#sec-10.4)). |
| **Marqueur pédagogique** | Commentaire normalisé `CONCEPT`, `WHY`, `ALTERNATIVE`, `WARNING`, `EXERCICE`, `RUST BOOK`. | Présentés en [§0.3](../GUIDE.md#sec-0.3) et détaillés en [§10.2](10-conventions-de-code.md#sec-10.2). |
| **DTO** | *Data Transfer Object* : structure de données plate dédiée à la persistance/transfert. | `SaveData`, `PlayerSave`, `QuestSave`, `ObjectiveSave`, `ItemBlueprint` ([§7.15](07-specifications/07.15-systems-save.md)). |
| **Sérialisation / désérialisation** | Conversion objet → octets/texte et inverse. | `serde_json::to_string_pretty` et `serde_json::from_str` dans `systems/save.rs`. |
| **JSON** | Format texte léger de données ; ici le format de `save.json`. | Versionné par `SAVE_VERSION`, lisible et modifiable à la main avec prudence. |
| **ADR** | *Architecture Decision Record* : décision d'architecture et ses raisons. | AD-1 à AD-10 en [§6.4](06-architecture.md#sec-6.4). |
| **MVP** | *Minimum Viable Product* : périmètre minimal jouable de bout en bout. | Ici les phases 0–5 ; extensions listées en [§5.10](05-conception-du-jeu.md#sec-5.10). |

---

[← §12. Pièges et anti-patterns](12-pieges-et-anti-patterns.md) · [§14. Correspondance avec le Rust Book →](14-correspondance-rust-book.md)
