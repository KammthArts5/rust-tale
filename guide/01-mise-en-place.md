[← Sommaire](../GUIDE.md)

# 1. Mise en place

Cette section t'installe : elle vérifie que tu as les bons outils, décrit le point de départ du projet et montre la structure visée à la fin. Compte un quart d'heure.

## 1.1 Prérequis

Deux outils, et c'est tout :

- **rustup**, le gestionnaire de toolchains de Rust : tu l'installeras depuis <https://rustup.rs> s'il n'est pas déjà présent ;
- un éditeur avec **rust-analyzer**, l'extension qui fournit l'autocomplétion et la vérification en direct (VS Code avec l'extension *rust-analyzer*, ou RustRover).

Vérifie ensuite ta version de Rust :

```bash
rustc --version    # >= 1.85 (édition 2024) ; 1.86 recommandé
cargo --version
```

> **Note de version** : l'édition 2024 de Rust exige rustc ≥ 1.85. Deux API citées dans ce guide, `get_disjoint_mut` (emprunter en même temps plusieurs éléments disjoints d'une slice) et l'upcasting `dyn` (convertir un `&dyn SousTrait` en `&dyn SuperTrait`), ne sont stables que depuis **1.86**. Si tu es en 1.85, remplace-les par `split_at_mut` et des conversions explicites ; tout le reste du guide fonctionne pareil.

## 1.2 Le projet existe déjà

Ton dossier de travail contient déjà le dépôt final du projet. Pour suivre le guide depuis zéro, crée d'abord un crate minimal avec `cargo new` ; voici son point de départ :

```text
rust-tale/
├── Cargo.toml
├── Cargo.lock
├── .gitignore        # contient /target et /save.json
├── src/
│   └── main.rs       # fn main() { println!("Hello, world!"); }
└── target/
```

Le crate s'appelle `rust-tale` : c'est le nom du paquet dans `Cargo.toml`. Comme les identifiants Rust n'acceptent pas de tiret, Cargo en dérive l'identifiant de crate `rust_tale`, celui qu'utilisent les imports externes (`use rust_tale::…` dans `main.rs`, les `tests/` et les doc tests, voir [§7.16](07-specifications/07.16-lib-main-prelude.md)). À l'intérieur du crate, le mot-clé `crate::…` ne dépend pas du nom du package : les imports entre modules restent inchangés.

## <a id="sec-1.3"></a>1.3 `Cargo.toml` cible (commenté)

Voici le `Cargo.toml` complet du projet, chaque dépendance étant commentée. Copie-le tel quel : le guide suppose qu'il est en place dès la Phase 0.

```toml
[package]
name = "rust-tale"
version = "0.1.0"
edition = "2024"          # nécessite rustc >= 1.85 (1.86 recommandé)
description = "Rust-Tale — RPG textuel pédagogique en Rust"

[dependencies]
rand = "0.9"              # dés, hasard (API 0.9 : random_range ; RNG injecté, pas de rand::rng() dans le cœur)
serde = { version = "1", features = ["derive"] }   # types sérialisables, DTO de sauvegarde
serde_json = "1"          # erreurs JSON dès la Phase 1, sauvegarde en Phase 5
thiserror = "2"           # dérivation ergonomique d'erreurs
```

> **Pourquoi déclarer les quatre tout de suite ?** `rand` et `thiserror` servent dès la Phase 1. `serde` et `serde_json` sont aussi utilisés dès la Phase 1 : `GameError::Serde` encapsule `serde_json::Error`, et les types sérialisables (`EquipmentSlot`, `ItemBlueprint`) dérivent `serde`. La sauvegarde complète reste en Phase 5. Tout déclarer dès le départ évite d'avoir à revenir modifier `Cargo.toml` en cours de route : c'est ce que le guide suppose.

## <a id="sec-1.4"></a>1.4 Structure cible des dossiers

Voici à quoi ressemblera l'arborescence à la fin du projet. Ne crée rien pour l'instant : chaque phase crée ses fichiers au fur et à mesure, et le rôle de chacun est détaillé en section 6.

```text
src/
├── lib.rs                 ← racine de la bibliothèque (modules publics)
├── main.rs                ← mince point d'entrée, utilise la lib
├── prelude.rs
├── errors.rs
├── traits/
│   ├── mod.rs
│   ├── entity.rs
│   ├── combatant.rs
│   ├── item.rs
│   └── dynamic.rs
├── items/
│   ├── mod.rs
│   ├── weapon.rs
│   ├── armor.rs
│   ├── amulet.rs
│   ├── consumable.rs
│   └── quest_item.rs
├── game/
│   ├── mod.rs
│   ├── entity.rs
│   ├── inventory.rs
│   ├── combat.rs
│   ├── quest.rs
│   └── world.rs
└── systems/
    ├── mod.rs
    ├── dice.rs
    ├── input.rs
    └── save.rs
examples/
├── 01_ownership.rs
├── 02_structs_enums.rs
├── 03_traits.rs
├── 04_generics_vs_dyn.rs
├── 05_lifetimes.rs
└── 06_errors.rs
tests/
├── game_flow.rs
└── guide_links.rs
```

## 1.5 Vérification de départ

Pour vérifier que tout est en ordre, lance :

```bash
cargo check   # doit réussir sur le "Hello, world!" ou sur le dépôt final
```

Si tu pars du dépôt final, cette commande vérifie l'ensemble du projet. Sinon, elle vérifie d'abord le crate minimal créé à l'étape précédente.

> **À consulter** : si `cargo check` échoue, lis d'abord le premier message — la méthode et les codes d'erreur fréquents sont au [§11](11-erreurs-compilateur.md).

---

[← §0. Comment utiliser ce guide](../GUIDE.md#sec-0) · [§2. Rust et la POO →](02-rust-et-la-poo.md)
