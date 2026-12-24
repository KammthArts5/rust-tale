[← Sommaire](../GUIDE.md)

# 10. Conventions de code

Cette section fixe les règles de nommage, de commentaires, de formatage et de documentation appliquées dans tout le dépôt — les mêmes que celles que clippy et rustfmt vérifient pour toi. Une convention n'est pas là pour faire joli : elle rend le code prévisible, et une règle appliquée partout évite d'avoir à deviner comment un fichier voisin est écrit.

## <a id="sec-10.1"></a>10.1 Nommage

Deux règles de langue d'abord :

- **les identifiants du code sont en anglais** (`Player`, `take_damage`, `current_hp`, `SaveData`) : c'est la convention idiomatique de Rust et de la plupart des écosystèmes ;
- **les commentaires, la documentation, les messages de jeu et les tests affichés sont en français** (`"inventaire plein"`, `"Épée rouillée"`, `// WHY: ...`) : c'est la langue du lecteur du guide et du joueur.

Les conventions de nommage de Rust, en un coup d'œil :

| Élément | Convention | Exemple dans le projet |
|---------|-----------|------------------------|
| Types, traits, enums | `UpperCamelCase` | `CharacterClass`, `EnemyKind`, `InventoryItem`, `Combatant` |
| Variantes d'enum | `UpperCamelCase` | `EquipmentSlot::MainHand`, `ItemBlueprint::Consumable`, `CombatState::Victory` |
| Fonctions, méthodes, variables, champs | `snake_case` | `take_damage`, `xp_reward`, `boss_defeated`, `special_cooldown` |
| Constantes | `SCREAMING_SNAKE_CASE` | `MAX_INVENTORY_CAPACITY`, `SAVE_VERSION`, `SAVE_PATH`, `POTION_NAME` |
| Paramètres de type | une lettre majuscule | `R` dans `Dice<R: Rng>` |
| Lifetimes | courte, avec apostrophe | `'a`, `'world` (surtout dans [§3.3](03-concepts-rust.md#sec-3.3)) |
| Modules et fichiers | `snake_case` | `inventory.rs`, `quest.rs`, `game/mod.rs` |
| Acronymes dans un nom | traités comme un mot | `Npc`, `NpcId`, `LocationId`, `NpcSave` — pas `NPCId` |

Quelques réflexes utiles dans ce dépôt :

- **Un booléen se lit comme une question** : `is_alive()`, `boss_defeated`, `running`, `completed`. Pas de nom ambigu du genre `flag` ou `state2`.
- **Un newtype porte le nom de ce qu'il type** : `LocationId(u32)`, `NpcId(u32)` et `QuestId(u32)` ([§7.7](07-specifications/07.07-game-entity.md), [§7.10](07-specifications/07.10-game-quest.md), [§7.11](07-specifications/07.11-game-world.md)) empêchent de confondre un identifiant de lieu avec un index de sac ou un `u32` quelconque.
- **Les méthodes sont des verbes ou des questions** (`add`, `remove`, `equip`, `notify`, `is_full_hp`), les accesseurs gardent le nom du champ (`name()`, `current_hp()`).
- **Les variables temporaires restent courtes à l'intérieur d'une petite portée** (`let old = ...`, `for enemy in ...`) ; inutile de préfixer par leur type (`let enemy_vec`).

## <a id="sec-10.2"></a>10.2 Commentaires

Cinq règles gouvernent tous les commentaires du projet :

- **Tout élément public** porte une documentation `///` (rustdoc), et **tout module** commence par une doc `//!`.
- Les **marqueurs pédagogiques** (`CONCEPT`, `WHY`, `ALTERNATIVE`, `WARNING`, `EXERCICE`, `RUST BOOK`, présentés en [§0.3](../GUIDE.md#sec-0.3)) structurent les commentaires de jeu ; la table [§14](14-correspondance-rust-book.md) relie le marqueur `RUST BOOK` aux chapitres du livre.
- **Pas de commentaire qui paraphrase le code** (`i += 1; // incrémente i` ❌) : ce qui se lit se commente, ce qui ne se lit pas doit se comprendre.
- On commente le **pourquoi**, jamais le quoi ; un commentaire explique une intention, une contrainte ou un piège, pas la traduction littérale de la ligne suivante.
- Les marqueurs s'écrivent aussi bien en commentaire de ligne (`// WHY: ...`) qu'en commentaire de documentation (`//! CONCEPT: ...` en tête de fichier, `/// WARNING: ...` au-dessus d'un élément) : c'est la pratique suivie par tout le dépôt.

| Marqueur | À quoi il répond | Exemple réel |
|----------|------------------|--------------|
| `CONCEPT:` | Quel concept Rust ce bloc illustre-t-il ? | « `self: Box<Self>` permet d'appeler la méthode sur un `Box<dyn Consumable>` » dans [`traits/item.rs`](../src/traits/item.rs) |
| `WHY:` | Pourquoi ce choix plutôt qu'un autre ? | « injecter le RNG rend les combats reproductibles en test » dans [`systems/dice.rs`](../src/systems/dice.rs) |
| `ALTERNATIVE:` | Quelle autre voie existait, et pourquoi ne pas l'avoir prise ? | « appeler `rand::rng()` directement ; plus court, mais impossible à rejouer » dans [`systems/dice.rs`](../src/systems/dice.rs) |
| `WARNING:` | Quel piège guette le lecteur ou le futur modificateur ? | « ne pas utiliser l'alias `errors::Result<T>` ici » dans [`systems/input.rs`](../src/systems/input.rs) |
| `EXERCICE:` | Quelle petite variation essayer soi-même ? | « ajouter `roll_advantage(sides)` » dans [`systems/dice.rs`](../src/systems/dice.rs) — récapitulatif en [§4.4](04-exemples-pedagogiques.md#sec-4.4) |
| `RUST BOOK:` | Quel chapitre du *Rust Book* approfondit la notion ? | « ch. 10.1 (Generic Data Types) » dans [`systems/dice.rs`](../src/systems/dice.rs) |

> **Bon réflexe** : un commentaire qui commence par reformuler une ligne (`// crée un nouveau joueur`) n'apporte rien ; un commentaire qui explique une contrainte (`// WHY: sac vide et capacité 12 → ces ajouts ne peuvent échouer`) évite une régression. Si tu hésites, demande-toi : « ce commentaire resterait-il vrai si je réécrivais la ligne différemment ? » S'il disparaît avec la ligne, c'est probablement du « quoi ».

## <a id="sec-10.3"></a>10.3 `rustfmt` et `clippy`

```bash
cargo fmt                  # formate tous les fichiers .rs
cargo fmt --check          # vérifie sans modifier (CI, fin de phase)
cargo clippy --all-targets -- -D warnings
```

- **`rustfmt`** s'occupe uniquement de la mise en forme (indentation, retours à la ligne, virgules). Il ne change pas le comportement : tu peux lancer `cargo fmt` yeux fermés avant de committer. `cargo fmt --check` ne modifie rien et échoue si un fichier n'est pas formaté : c'est la commande à utiliser en fin de phase.
- **`clippy`** analyse le code pour repérer des tournures suspectes (clone inutile, `&Vec<T>`, comparaison redondante…). `--all-targets` vérifie aussi `examples/`, `tests/` et les tests unitaires ; sans lui, une erreur dans un exemple peut passer inaperçue. Les options après `--` sont passées à clippy lui-même : `-D warnings` transforme chaque avertissement en erreur, ce qui force à traiter le lint au lieu de l'ignorer.
- **Ordre conseillé avant un commit** : `cargo fmt`, puis `cargo clippy --all-targets -- -D warnings`, puis `cargo test`, puis `cargo fmt --check`. Si clippy signale un lint, lis la suggestion : elle indique souvent exactement la correction (parfois avec un `help:` et un remplacement ligne à ligne).

Voici les lints clippy que tu rencontreras le plus souvent, avec leur signification et le réflexe associé :

| Lint | Signification | Réflexe |
|------|---------------|---------|
| `clippy::redundant_clone` | clone dont la valeur clonée n'est jamais utilisée ensuite | supprimer le `.clone()`, laisser l'emprunt vivre |
| `clippy::clone_on_copy` | `.clone()` sur un type `Copy` (`Direction`, `u32`, `CharacterClass`…) | retirer `.clone()`, la copie est implicite |
| `clippy::redundant_field_names` | `Self { hp: hp }` → `Self { hp }` | utiliser le raccourci de champ |
| `clippy::new_without_default` | `new()` sans `Default` ; le projet implémente `Default` pour `Game` et `QuestLog` (et `Player::new` prend des arguments, donc n'est pas concerné) | vérifier si `Default` a un sens pour le type |
| `clippy::large_enum_variant` | variantes de tailles très différentes → `Box` | boxer la variante la plus lourde |
| `clippy::ptr_arg` | `&Vec<T>` au lieu de `&[T]` | accepter une slice `&[T]`, sauf besoin de méthodes propres à `Vec` |
| `clippy::needless_return` | `return` final superflu dans une fonction qui renvoie une expression | omettre `return` en dernière position |
| `clippy::collapsible_if` | `if` imbriqué dont la condition peut être fusionnée | combiner les conditions ou utiliser un `match` |

> **À consulter** : les lints attrapent des erreurs de forme ; les pièges de fond (clone réflexe, `unwrap()`, `Rc<RefCell>`) sont au [§12](12-pieges-et-anti-patterns.md), et la checklist [§12.7](12-pieges-et-anti-patterns.md#sec-12.7) les résume avant chaque commit. Les messages du compilateur lui-même, distincts des lints, sont expliqués au [§11](11-erreurs-compilateur.md).

## <a id="sec-10.4"></a>10.4 Documentation

```bash
cargo doc --no-deps --open                    # documentation HTML du crate (API publique)
cargo doc --no-deps --open --document-private-items   # ajoute les éléments privés
```

- **`--no-deps`** évite de générer la documentation des dépendances (`rand`, `serde`, `thiserror`…) : la sortie ne contient que `rust_tale`, ce qui est plus rapide et plus lisible.
- **`--document-private-items`** est optionnel : il documente aussi les fonctions et champs privés, utile quand tu lis le code du projet pour comprendre l'implémentation ; pour consulter l'API publique, la première commande suffit.
- Le HTML est écrit dans `target/doc/rust_tale/index.html` ; `--open` ouvre ton navigateur. Les exemples des blocs ` ``` ` de rustdoc sont testés par `cargo test` (et `cargo test --doc` seul) — voir [§9.5](09-strategie-de-tests.md#sec-9.5).

Chaque module et type public doit avoir :

1. une phrase de résumé (la première ligne de la doc, affichée dans les listes de rustdoc) ;
2. une section `# Exemples` quand c'est utile — elle est compilée et exécutée par `cargo test` ;
3. une section `# Erreurs` pour les fonctions qui retournent un `Result` (quelles variantes et dans quels cas) ;
4. une section `# Panics` si la fonction peut paniquer sur un invariant documenté ;
5. les références `CONCEPT`/`RUST BOOK` si pertinent, et des liens intra-doc (`[`SaveError::InvalidData`]`) plutôt que des chemins en texte brut.

Exemple de documentation complète, inspirée de `save::validate_version` :

```rust
/// Vérifie qu'une version de format est supportée par ce binaire.
///
/// # Erreurs
///
/// Retourne [`SaveError::UnsupportedVersion`] si `version > SAVE_VERSION`.
pub fn validate_version(version: u32) -> std::result::Result<(), SaveError> {
    // ...
}
```

| Support | Emplacement | Rôle |
|---------|-------------|------|
| `//!` | En tête de fichier (module) | Présente le module, ses concepts et ses pièges |
| `///` | Au-dessus d'un item public (struct, enum, trait, fonction, champ public) | Documentation rustdoc affichée par `cargo doc` |
| `//` | Dans le corps du code | Explication locale, marqueurs `CONCEPT`/`WHY`/`WARNING`… |
| `///` sur un item privé | Optionnel mais recommandé dans ce projet | Aide le lecteur du code ; visible avec `--document-private-items` |

> **Règle de propreté** : `cargo doc` ne doit produire aucun avertissement (lien intra-doc cassé, code de bloc mal formé…). Les exemples de documentation sont de vrais tests : un exemple qui ne compile plus fait échouer `cargo test` ([§9.5](09-strategie-de-tests.md#sec-9.5)).

---

[← §9. Stratégie de tests](09-strategie-de-tests.md) · [§11. Lire les erreurs du compilateur →](11-erreurs-compilateur.md)
