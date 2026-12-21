[← Sommaire](../GUIDE.md)

# 10. Conventions de code

Cette section fixe les règles de nommage, de commentaires, de formatage et de documentation appliquées dans tout le dépôt — les mêmes que celles que clippy et rustfmt vérifient pour toi.

## 10.1 Nommage

Les conventions de nommage de Rust, en un coup d'œil :

| Élément | Convention | Exemple |
|---------|-----------|---------|
| Types, traits, enums | `UpperCamelCase` | `CharacterClass`, `EnemyKind` |
| Fonctions, variables, champs | `snake_case` | `take_damage`, `xp_reward` |
| Constantes | `SCREAMING_SNAKE_CASE` | `MAX_INVENTORY_CAPACITY` |
| Modules, fichiers | `snake_case` | `inventory.rs`, `quest.rs` |
| Paramètres de type | une lettre majuscule | `T`, `R: Rng` |
| Lifetimes | courte, apostrophe | `'a`, `'world` |

## 10.2 Commentaires

Deux règles gouvernent tous les commentaires du projet :

- **Tout élément public** porte une documentation `///` (rustdoc), et **tout module** commence par une doc `//!`.
- Les **marqueurs pédagogiques** (`CONCEPT`, `WHY`, `ALTERNATIVE`, `WARNING`, `EXERCICE`, `RUST BOOK`, présentés en [§0.3](../GUIDE.md#sec-0.3)) structurent les commentaires de jeu ; la table [§14](14-correspondance-rust-book.md) relie le marqueur `RUST BOOK` aux chapitres du livre.
- **Pas de commentaire qui paraphrase le code** (`i += 1; // incrémente i` ❌) : ce qui se lit ne se commente pas.
- On commente le **pourquoi**, jamais le quoi.

## 10.3 `rustfmt` et `clippy`

```bash
cargo fmt                  # formatage
cargo fmt --check          # vérifie sans modifier (CI, fin de phase)
cargo clippy --all-targets -- -D warnings
```

`--all-targets` vérifie aussi `examples/`, `tests/` et les tests unitaires ; sans lui, une erreur dans un exemple peut passer inaperçue.

Voici les lints clippy que tu rencontreras le plus souvent, avec leur signification :

| Lint | Signification |
|------|---------------|
| `clippy::redundant_clone` | clone dont la valeur clonée n'est jamais utilisée ensuite |
| `clippy::clone_on_copy` | `.clone()` sur un type `Copy` (`Direction`, `u32`, `CharacterClass`…) |
| `clippy::redundant_field_names` | `Self { hp: hp }` → `Self { hp }` |
| `clippy::new_without_default` | `new()` sans `Default` ; le projet implémente `Default` pour `Game` et `QuestLog` (et `Player::new` prend des arguments, donc n'est pas concerné) |
| `clippy::large_enum_variant` | variantes de tailles très différentes → `Box` |
| `clippy::ptr_arg` | `&Vec<T>` au lieu de `&[T]` |

> **À consulter** : les lints attrapent des erreurs de forme ; les pièges de fond (clone réflexe, `unwrap()`, `Rc<RefCell>`) sont au [§12](12-pieges-et-anti-patterns.md), et la checklist [§12.7](12-pieges-et-anti-patterns.md#sec-12.7) les résume avant chaque commit.

## 10.4 Documentation

```bash
cargo doc --open --document-private-items
```

Chaque module et type public doit avoir :

1. une phrase de résumé ;
2. une section `# Exemples` quand c'est utile ;
3. une section `# Erreurs` pour les `Result` ;
4. les références `CONCEPT`/`RUST BOOK` si pertinent.

---

[← §9. Stratégie de tests](09-strategie-de-tests.md) · [§11. Lire les erreurs du compilateur →](11-erreurs-compilateur.md)
