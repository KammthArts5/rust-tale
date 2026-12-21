# 🎲 Rust-Tale — Guide complet d'apprentissage Rust

> **Statut** : guide général pour créer ce programme, pas à pas — le code qu'il décrit est entièrement implémenté dans ce dépôt.
> **But** : apprendre Rust (et le "faire de la POO en Rust") à travers un vrai projet, avec du code abondamment commenté.
> **Langue** : documentation et commentaires en français, identifiants du code en anglais (convention idiomatique).

| | |
|---|---|
| **Projet** | Rust-Tale — RPG textuel en ligne de commande |
| **Crate** | `rust-tale` (identifiant de crate `rust_tale`) |
| **Édition Rust** | 2024 (rustc ≥ 1.85 ; 1.86 recommandé pour `get_disjoint_mut`/upcasting) |
| **Dépendances prévues** | `rand`, `serde`, `serde_json`, `thiserror` |
| **Découpage** | 6 phases (0 à 5), chacune compilable et testable |
| **Objectif pédagogique** | Ownership, borrowing, lifetimes, traits, generics, trait objects, enums, pattern matching, modules, erreurs, serde |

---

## Table des matières

- [0. Comment utiliser ce guide](#0-comment-utiliser-ce-guide)
- [1. Mise en place](#1-mise-en-place)
- [2. Rust et la POO](#2-rust-et-la-poo)
- [3. Concepts Rust illustrés](#3-concepts-rust-illustrés)
- [4. Conception du jeu](#4-conception-du-jeu)
- [5. Architecture du projet](#5-architecture-du-projet)
- [6. Spécifications des modules](#6-spécifications-des-modules)
- [7. Exemples pédagogiques](#7-exemples-pédagogiques)
- [8. Plan d'implémentation](#8-plan-dimplémentation)
- [9. Stratégie de tests](#9-stratégie-de-tests)
- [10. Conventions de code](#10-conventions-de-code)
- [11. Lire les erreurs du compilateur](#11-lire-les-erreurs-du-compilateur)
- [12. Pièges et anti-patterns](#12-pièges-et-anti-patterns)
- [13. Glossaire](#13-glossaire)
- [14. Correspondance avec le Rust Book](#14-correspondance-avec-le-rust-book)
- [15. FAQ](#15-faq)
- [16. Auto-évaluation](#16-auto-évaluation)
- [17. Journal de progression](#17-journal-de-progression)

---

**Le projet en deux mots.** Ce dépôt contient un **RPG en ligne de commande** : tu joues Aria, une guerrière qui explore six zones (Village, Forêt, Routes, Ruines, Cavernes, Donjon), combat gobelins, loups et autres créatures au tour par tour, équipe son inventaire, accomplit deux quêtes, et finit par affronter le Dragon de cendre — le tout au clavier, avec des commandes texte (`look`, `go nord`, `attack 0`…).

Mais ce RPG est avant tout un **prétexte pédagogique** : il sert de support concret pour apprendre Rust, et en particulier « faire de la POO en Rust » — composition plutôt qu'héritage, traits plutôt qu'interfaces, ownership et borrowing, génériques et trait objects. Chaque règle du jeu illustre un concept du langage, et le code est abondamment commenté pour lier les deux. Le guide que tu lis décrit ce programme pas à pas ; le code, entièrement implémenté, vit dans ce dépôt.

---

**La structure du guide, et pourquoi.** Au-delà de la table des matières, voici comment les dix-huit sections s'organisent et pourquoi elles se suivent dans cet ordre.

- **Poser le cadre (§0 à §2).** §0 te donne le mode d'emploi — les six phases, deux parcours de lecture, les conventions de commentaires et les commandes Cargo utiles —, §1 vérifie tes outils et fixe la structure de dossiers visée, et §2 déplace le regard : la POO en Rust ne passe pas par l'héritage, mais par la composition, les traits et le polymorphisme assuré par les génériques ou `dyn Trait`.
- **Apprendre les concepts (§3 et §7).** §3 réunit treize fiches courtes, chacune illustrée par un extrait du projet et reliée au fichier réel où le concept vit, puis un récapitulatif (§3.14) qui relie chaque concept à ses fichiers et à l'exemple qui le démontre ; §7 isole les mêmes notions dans des exemples autonomes exécutables (`cargo run --example …`), dont un exemple commenté de bout en bout. Les deux se lisent par petits bouts, au gré des besoins.
- **Concevoir le jeu (§4 à §6).** §4 fixe les règles — boucle de jeu, classes, progression, combat, objets, monde, quêtes, sauvegarde — et délimite le périmètre du MVP ; §5 en tire l'architecture (arborescence, dépendances entre modules, décisions d'architecture) ; §6 détaille l'API publique et les choix d'implémentation module par module. C'est le cœur conceptuel du guide : les règles du jeu expliquent pourquoi le code est découpé ainsi.
- **Construire (§8 à §10).** §8 découpe la réalisation en six phases compilables et testables, avec pour chacune les fichiers, les concepts et le critère d'acceptation ; §9 explique comment les tests sont organisés (pyramide, RNG déterministe, test d'intégration, doc tests) ; §10 fixe les conventions de nommage, de commentaire, de formatage et de documentation que clippy et rustfmt vérifient.
- **Consulter (§11 à §17).** §11 apprend à lire les erreurs du compilateur, §12 recense les pièges classiques et leurs remèdes, §13 définit le vocabulaire technique, §14 relie chaque chapitre du Rust Book à une fiche et à un fichier, §15 répond aux questions fréquentes, §16 propose une auto-évaluation par thème et §17 un journal de progression à cocher. Ces chapitres sont faits pour être feuilletés régulièrement, pas seulement à la fin.

L'ordre est délibéré. Les concepts (§3) précèdent la conception du jeu (§4) pour que chaque notion Rust s'apprenne sur un extrait court, sans attendre toutes les règles ; ces règles viennent ensuite, puis l'architecture (§5) et les spécifications (§6) montrent comment elles se traduisent en modules. Les exemples autonomes (§7) prolongent §3 et se lancent juste avant d'attaquer le plan de construction (§8) ; chaque phase du plan s'appuie ensuite sur les tests (§9) et les conventions (§10).

Enfin, ne garde pas les sections 11 à 17 pour la fin et n'hésite pas à y sauter régulièrement, même en cours de lecture ou de code : elles sont faites pour être consultées par petits bouts. Quand une erreur pointe, qu'un terme échappe ou qu'une question se pose, le glossaire (§13), la correspondance avec le Rust Book (§14), les pièges (§12) ou la FAQ (§15) répondent souvent en quelques lignes. Les deux parcours de §0.2 déclinent cette carte selon que tu préfères comprendre avant de coder ou apprendre au fil du code.

---

## 0. Comment utiliser ce guide

**Les phases d'implémentation.** Le projet se construit en six phases (0 à 5), et une seule règle les gouverne : à la fin de chaque phase, le dépôt compile et les tests passent. Elles se succèdent dans cet ordre :

- **Phase 0 — Mise en place** (~15 min) : mise à jour de `Cargo.toml`, création de l'arborescence et des modules vides. À la fin, le squelette compile.
- **Phase 1 — Fondations** (2–3 h) : erreurs typées, traits de base (`Entity`, `Combatant`, `Item`…), dés à RNG injecté, prelude minimal. À la fin, les briques de base sont testées et les premiers exemples pédagogiques tournent.
- **Phase 2 — Entités, objets et inventaire** (3–4 h) : personnages (`Player`, `Enemy`, `Npc`), objets concrets, sac et équipement. À la fin, on sait créer un joueur, l'équiper et le soigner.
- **Phase 3 — Systèmes de jeu** (4–6 h) : combat au tour par tour, quêtes pilotées par événements, carte du monde. À la fin, combat et exploration se déroulent en tests, sans I/O.
- **Phase 4 — Boucle de jeu et I/O** (2–3 h) : parsing des commandes, boucle de `Game`, point d'entrée du binaire, test d'intégration. À la fin, le jeu devient jouable au clavier.
- **Phase 5 — Sauvegarde et finitions** (2–3 h) : sauvegarde et chargement JSON, commande `save`, README. À la fin, on peut quitter et reprendre la partie.

Le détail de chaque phase — fichiers à créer, concepts mis en œuvre, tests attendus, critère d'acceptation — est dans la section 8. Dans la suite du guide, « Phase 1 », « Phase 2 »… renvoient toujours à ce découpage.

Cette section te dit ensuite à qui le guide s'adresse, comment le lire et quelles conventions il suit. Deux minutes de lecture, et tu sauras où chercher quoi.

### 0.1 À qui s'adresse ce guide

Ce guide est fait pour toi si tu sais déjà programmer (variables, boucles, fonctions, et quelques notions de classes ou d'interfaces) et que tu veux apprendre Rust en profondeur. Concrètement, tu vas apprendre à :

- remplacer l'héritage par la **composition**, c'est-à-dire construire des types qui *contiennent* d'autres types au lieu d'en dériver ;
- remplacer les interfaces par les **traits**, les contrats de comportement de Rust ;
- obtenir du **polymorphisme**, grâce aux génériques et à `dyn Trait` ;
- comprendre comment le compilateur garantit la **sécurité mémoire** (ownership, borrowing, lifetimes) ;
- **structurer** un projet proprement (modules, erreurs, tests).

Aucune connaissance préalable de Rust n'est nécessaire : le guide part de zéro. Si tu viens de Java, C++ ou Python, tu iras plus vite, car de nombreux concepts s'y retrouvent.

### 0.2 Deux façons de lire ce document

Tu peux lire ce guide de deux façons ; choisis celle qui te ressemble, et n'hésite pas à mélanger.

**Parcours A — lire le guide avant de coder (recommandé).** Lis d'abord les sections 1 à 5 : tu auras une carte mentale complète du projet. Ensuite, survole les sections 6 à 8. Quand tu passes à l'implémentation, garde le guide ouvert et relis les fiches de la section 3 en même temps que le fichier de code correspondant.

**Parcours B — apprendre au fil du code.** Commence par la Phase 0 (mise en place : `Cargo.toml` et arborescence, §8), puis enchaîne directement sur la Phase 1 ; lis ensuite les fiches de la section 3 au fur et à mesure des concepts que tu rencontres (§3.1, §3.4, §3.7, §3.11…). Chaque module de la section 6 indique quels concepts il illustre : tu sauras donc toujours quelle fiche ouvrir.

### 0.3 Conventions de commentaires dans le code

Dans tout le code de ce projet, tu rencontreras les mêmes marqueurs de commentaire. Chacun signale un type d'information précis : les reconnaître te dit instantanément si un commentaire explique un concept, prévient d'un piège ou te propose un exercice.

| Marqueur | Signification |
|----------|---------------|
| `// CONCEPT:` | Le concept Rust illustré par ce bloc de code |
| `// WHY:` | Pourquoi cette approche plutôt qu'une autre |
| `// ALTERNATIVE:` | Autre façon de faire, avec ses compromis |
| `// WARNING:` | Piège classique, erreur fréquente |
| `// EXERCICE:` | Petite variation à essayer soi-même |
| `// RUST BOOK:` | Référence au chapitre du *Rust Book* |
| `///` | Documentation rustdoc (visible via `cargo doc`) |
| `//!` | Documentation du module (en tête de fichier) |

Ces marqueurs s'emploient indifféremment dans les commentaires de ligne (`// CONCEPT: …`) et dans les commentaires de documentation (`/// CONCEPT: …` au-dessus d'un élément, `//! CONCEPT: …` en tête de module) : c'est la pratique suivie par tout le code de ce dépôt.

Voici un extrait du trait `Entity` commenté selon ces conventions — la définition canonique complète est en §6.2, et sa syntaxe (`trait`, méthode par défaut, `&self`) est expliquée en §3.7.

```rust
/// Trait de base pour toute entité du jeu.
///
/// CONCEPT: un trait définit un contrat de comportement. Contrairement
/// à une interface Java, il peut fournir des méthodes par défaut.
///
/// WHY: on préfère un trait à une classe de base pour éviter l'héritage
/// et favoriser la composition.
///
/// RUST BOOK: ch. 10.2 (Traits)
pub trait Entity {
    /// Nom affiché de l'entité.
    fn name(&self) -> &str;

    /// Vérifie si l'entité est en vie.
    ///
    /// CONCEPT: méthode par défaut = comportement hérité sans héritage
    /// de données. Redéfinissable dans chaque `impl`.
    fn is_alive(&self) -> bool {
        self.current_hp() > 0
    }

    fn current_hp(&self) -> u32;
}
```

### 0.4 Commandes utiles

Tu utiliseras surtout ces commandes Cargo. Reviens à cette liste dès que l'une d'elles t'échappe :

```bash
cargo check                 # compile sans produire d'exécutable (rapide)
cargo build                 # compile
cargo run                   # compile et lance le jeu
cargo test                  # lance tous les tests
cargo test -- --nocapture   # tests avec les println! visibles
cargo clippy --all-targets -- -D warnings # lints stricts (lib, binaire, exemples, tests)
cargo fmt                   # formate le code
cargo fmt --check           # vérifie le formatage sans modifier (CI/fin de phase)
cargo doc --open            # documentation HTML du crate
cargo run --example 03_traits   # lance un exemple pédagogique
```

### 0.5 Ce que la relecture a corrigé

Avant d'écrire la moindre ligne de code, ce guide a été relu d'un œil critique — et cette relecture a permis de corriger plusieurs incohérences. Le tableau ci-dessous les récapitule : pour chacune, tu trouveras la correction appliquée et la leçon à en tirer.

Tu n'as pas encore rencontré la plupart des types et des erreurs cités dans la colonne de gauche, et c'est normal : concentre-toi sur la colonne « Leçon », et reviens à ce tableau quand ces éléments apparaîtront dans le code.

| Piège initial | Correction apportée | Leçon |
|---------------|---------------------|-------|
| `Inventory::equip` déplaçait `old` dans `self.add(...)` puis appelait `old.name()` | Nom copié avant le déplacement | Un **move** rend la variable inutilisable ; l'ordre des opérations compte (E0382) |
| Exemple « E0502 » sur `player.character.name` puis `player.character.hp -= 10` | Exemple refait sur **le même champ** | Le borrow checker distingue les **champs disjoints** : deux champs différents ne se gênent pas |
| `Command` sans variante `Special` et match « exhaustif » sans bras `Special` | `Special` et `Unequip` ajoutés partout | Un `match` exhaustif doit suivre l'enum ; le compilateur détecte l'oubli |
| `Combat::new` / `Dice` utilisaient un RNG global | RNG injecté (`Dice<R>`, `Game::new_seeded`) | Pour tester, les **effets de bord** (hasard, I/O) doivent être injectés |
| `examples/04` importés via `rust_tale::…` sans `lib.rs` | `src/lib.rs` créé en Phase 0 | Un crate binaire seul n'est pas importable par `tests/` ni par les doc tests |
| `UseError` / `ParseError` hors de `errors.rs`, `QuestId` non défini | Toutes les erreurs dans `errors.rs`, types ID définis | Une convention n'est utile que si tout le code la respecte |
| `StatBonus.speed` / `max_hp` calculés mais jamais appliqués | Stats effectives (`speed`, `max_hp`) définies | Un champ calculé mais ignoré est un bug silencieux |
| `on_equip` imprimait sur stdout | Les hooks retournent un message | Toute sortie passe par l'I/O injectée (testabilité) |
| JSON de sauvegarde incompatible avec `Vec<(EquipmentSlot, …)>` | DTO explicites (`BTreeMap`, `QuestSave`, `ObjectiveSave`) | Un format de fichier est un **contrat** : il doit correspondre aux types |
| `errors::Result<T>` importé par `prelude::*` cassait `Result<A, B>` | Avertissement + imports explicites | Un alias de type ne remplace pas le `Result` à deux paramètres partout |
| Références au Rust Book ch. 17 pour la POO | Ch. 18 (POO) / 19 (Patterns) | Vérifier la version d'une documentation datée (la version actuelle du Rust Book a décalé les chapitres avec l'ajout du ch. 17 sur l'asynchronisme) |
| Sauvegarde sans état du boss, chargement sans validation de slot | `boss_defeated` persisté, `Inventory::restore` + `SaveError::InvalidData` | Un état persistant doit être sauvegardé et revalidé au chargement |
| `BTreeMap<EquipmentSlot, _>` sans `Ord` sur la clé | `EquipmentSlot` dérive `PartialOrd, Ord` | Une collection triée exige une relation d'ordre total sur sa clé |

Si un jour tu repères une incohérence dans une documentation ou dans ton propre code, cherche quelle règle elle viole : c'est souvent là que se cache la leçon la plus utile.

> **À consulter** : les codes d'erreur de ce tableau (`E0382`, `E0502`…) sont détaillés au §11, et les pièges qu'ils illustrent sont regroupés par thème au §12.

---

## 1. Mise en place

Cette section t'installe : elle vérifie que tu as les bons outils, décrit le point de départ du projet et montre la structure visée à la fin. Compte un quart d'heure.

### 1.1 Prérequis

Deux outils, et c'est tout :

- **rustup**, le gestionnaire de toolchains de Rust : tu l'installeras depuis <https://rustup.rs> s'il n'est pas déjà présent ;
- un éditeur avec **rust-analyzer**, l'extension qui fournit l'autocomplétion et la vérification en direct (VS Code avec l'extension *rust-analyzer*, ou RustRover).

Vérifie ensuite ta version de Rust :

```bash
rustc --version    # >= 1.85 (édition 2024) ; 1.86 recommandé
cargo --version
```

> **Note de version** : l'édition 2024 de Rust exige rustc ≥ 1.85. Deux API citées dans ce guide, `get_disjoint_mut` (emprunter en même temps plusieurs éléments disjoints d'une slice) et l'upcasting `dyn` (convertir un `&dyn SousTrait` en `&dyn SuperTrait`), ne sont stables que depuis **1.86**. Si tu es en 1.85, remplace-les par `split_at_mut` et des conversions explicites ; tout le reste du guide fonctionne pareil.

### 1.2 Le projet existe déjà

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

Le crate s'appelle `rust-tale` : c'est le nom du paquet dans `Cargo.toml`. Comme les identifiants Rust n'acceptent pas de tiret, Cargo en dérive l'identifiant de crate `rust_tale`, celui qu'utilisent les imports externes (`use rust_tale::…` dans `main.rs`, les `tests/` et les doc tests, voir §6.16). À l'intérieur du crate, le mot-clé `crate::…` ne dépend pas du nom du package : les imports entre modules restent inchangés.

### 1.3 `Cargo.toml` cible (commenté)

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

### 1.4 Structure cible des dossiers

Voici à quoi ressemblera l'arborescence à la fin du projet. Ne crée rien pour l'instant : chaque phase crée ses fichiers au fur et à mesure, et le rôle de chacun est détaillé en section 5.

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
└── game_flow.rs
```

### 1.5 Vérification de départ

Pour vérifier que tout est en ordre, lance :

```bash
cargo check   # doit réussir sur le "Hello, world!" ou sur le dépôt final
```

Si tu pars du dépôt final, cette commande vérifie l'ensemble du projet. Sinon, elle vérifie d'abord le crate minimal créé à l'étape précédente.

> **À consulter** : si `cargo check` échoue, lis d'abord le premier message — la méthode et les codes d'erreur fréquents sont au §11.

---

## 2. Rust et la POO

Avant d'entrer dans le détail des concepts (section 3), ce chapitre replace Rust par rapport à la POO que tu connais : ce qui change, ce qui reste, et comment traduire tes réflexes de Java, C++ ou Python.

### 2.1 Le malentendu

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

Les deux sections suivantes montrent les transformations les plus importantes : l'héritage devient composition (§2.2), et le polymorphisme se répartit entre trois outils (§2.3).

> **À consulter** : la FAQ (§15) revient sur ce malentendu en questions-réponses (« Pourquoi pas de classes ? », « Pourquoi `Box<dyn Trait>` et pas `dyn Trait` tout seul ? »).

### 2.2 Héritage → composition

En Java, tu traduirais le besoin « un joueur et un ennemi partagent des PV » par une cascade d'héritage :

```java
// Java
class Character { String name; int hp; }
class Player extends Character { Inventory inventory; }
class Enemy extends Character { LootTable loot; }
```

En Rust, l'héritage n'existe pas : tu composes. Concrètement, `Player` et `Enemy` contiennent tous deux un `Character`, et chacun ajoute ce qui lui est propre. Les extraits ci-dessous anticipent les fiches §3.4 (structs et `impl`) et §3.7 (traits) : ce sont des extraits simplifiés du code final (définitions canoniques en §6.7 et §6.2), dont la syntaxe sera reprise en détail :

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

> **Pourquoi ce choix ?** Avec la composition, chaque structure montre explicitement ce qu'elle contient : les dépendances se lisent dans les champs. Les tests peuvent remplacer un composant isolé, et chaque partie évolue indépendamment. Quant au « problème du diamant » de l'héritage multiple (deux classes qui héritent du même grand-parent et se disputent son code), il n'a simplement plus lieu d'exister.
>
> **RUST BOOK** : ch. 18.1 et 18.3 (« Object-Oriented Programming Features ») dans l'édition actuelle du livre ; ces chapitres étaient numérotés 17 avant l'ajout du chapitre asynchrone.

Tu retrouveras cette transformation en détail dans les fiches §3.4 (structs et `impl`) et §3.7 (traits), avec le code réel du projet.

### 2.3 Trois façons de faire du polymorphisme

Quand ton code doit agir sur des types différents — par exemple, faire s'affronter n'importe quels combattants — Rust te propose trois outils, détaillés en §3.5, §3.8 et §3.9. L'arbre de décision suivant t'aide à les choisir :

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

| Critère | Enum | Generics | `dyn Trait` |
|---------|------|----------|-------------|
| Coût runtime | Tag + table de saut (très léger) | Aucune indirection (monomorphisation) | Indirection + vtable |
| Types hétérogènes dans une collection | ✅ (si variants connus) | ❌ | ✅ |
| Ajouter un type sans modifier le code existant | ❌ (modifier l'enum) | ✅ | ✅ |
| Taille du binaire | Plus petite | Plus grosse (code dupliqué) | Plus petite |
| Erreurs à la compilation | Très tôt (match exhaustif) | Très tôt | Tôt (object safety) |
| Usage typique | États, commandes, items | Hot paths, API génériques | Inventaire, plugins, I/O |

Les fiches §3.5 (enums), §3.8 (génériques) et §3.9 (trait objects) reprennent chacun de ces outils avec le code du projet.

### 2.4 Règles d'or

Cinq règles résument ce chapitre ; tu les verras appliquées partout dans le code du projet. Elles sont détaillées en §3.4 (méthodes et `self`), §3.5 (enums), §3.7 (traits) et §3.11 (erreurs).

1. **Préfère la composition à l'héritage.** En Rust, la question ne se pose même pas : l'héritage n'existe pas.
2. **Utilise les traits pour les contrats** (ce qu'un type sait faire), et les enums pour les ensembles fermés de variantes (états, commandes, types d'objets).
3. **N'abstrais pas trop tôt.** Commence concret, et extrais un trait seulement quand un deuxième type concret apparaît.
4. **Choisis `&self` par défaut**, `&mut self` quand la méthode modifie l'objet, et `self` seulement quand elle doit consommer la valeur.
5. **Traite les erreurs comme des valeurs** : une opération faillible retourne `Result<T, E>`, et Rust n'a pas d'exceptions.

> **À consulter** : ces règles ont leur revers au §12 (les pièges), et leur version questions-réponses au §15 ; les questions d'architecture du §16 permettent de vérifier que tu les as retenues.

---

## 3. Concepts Rust illustrés

Chaque fiche ci-dessous présente un concept Rust, l'illustre avec du code **du projet**, puis le relie au fichier réel de la section 6 où il vit. Les fiches se lisent indépendamment, mais elles suivent un ordre logique : posséder (§3.1), prêter (§3.2), garantir la validité (§3.3), structurer et modéliser (§3.4 à §3.6), partager des comportements (§3.7 à §3.9), organiser le code (§3.10), gérer les erreurs (§3.11) et enfin les mécanismes de confort (§3.12, §3.13). Les exemples emploient déjà le vocabulaire du jeu (`Character`, `World`, `Command`, `InventoryItem`…) : tu peux suivre une fiche sans connaître le détail du projet ; sa conception est présentée en §4, son architecture en §5 et ses modules en §6.

> **À consulter** : si un terme technique échappe, le glossaire (§13) le définit ; la table §14 relie chaque fiche au chapitre du Rust Book, la FAQ (§15) répond aux questions fréquentes et le §16 te permet de t'auto-évaluer.

### 3.1 Ownership — le socle

La règle d'ownership est le fondement du langage : tout le reste — emprunts, lifetimes, choix de conception — en découle. La voici :

**Définition.** Chaque valeur a **un seul propriétaire** à un instant donné. Quand le propriétaire sort de portée, la valeur est libérée (`Drop`). Assigner une valeur à une autre variable la **déplace** (move) — sauf si le type est `Copy`.

```rust
pub struct Weapon {
    pub name: String,   // String : possédée (allouée sur le tas)
    pub attack: u32,    // u32 : Copy
}

fn main() {
    let sword = Weapon { name: String::from("Épée rouillée"), attack: 5 };

    let player_weapon = sword;           // MOVE : sword n'est plus valide
    // println!("{}", sword.name);       // ❌ E0382: use of moved value

    let attack = player_weapon.attack;    // u32 est Copy : copie d'un champ
    let attack_copy = attack;             // copie : attack reste valide
}
```

**Pourquoi cette règle existe.** Rust n'a pas de ramasse-miettes : dès que le propriétaire d'une valeur sort de portée, la mémoire est libérée, de façon déterministe. C'est la règle du propriétaire unique qui permet au compilateur de garantir l'absence de double libération et d'usage après libération, sans aucune vérification à l'exécution. (Les fuites restent possibles si tu les provoques volontairement — `Box::leak`, `std::mem::forget`, un cycle de `Rc` — mais elles ne surviennent jamais « par accident » tant que les règles d'ownership et d'emprunt sont respectées.)

**Dans le jeu.** Cette règle structure tout :
- l'inventaire **possède** ses objets (ils vivent dans un `Vec<InventoryItem>`, et meurent avec lui) ;
- retirer un objet du sac (`Inventory::remove`) le **déplace** vers l'appelant : le sac ne peut plus s'en servir — c'est ainsi que `Player::use_item` sort une potion de l'inventaire avant de la consommer (§6.7) ;
- `Player` possède `Character` et `Inventory`, et `Enemy` possède son propre `Character` : chaque donnée a exactement un responsable.

**Pièges.**

```rust
fn consume(potion: Potion) { /* prend possession de l'objet */ }
fn peek(potion: &Potion) { /* simple lecture */ }

// ❌ Utiliser après move
let potion = Potion::new("Soin", 30);
consume(potion);              // potion est déplacée dans consume()
// potion.clone();            // ❌ E0382 : use of moved value

// ✅ Emprunter si l'on veut garder l'objet
let potion = Potion::new("Soin", 30);
peek(&potion);
peek(&potion);                // toujours valide

// ✅ Ou cloner explicitement si l'on veut deux exemplaires indépendants
let potion = Potion::new("Soin", 30);
let potion2 = potion.clone();
consume(potion);
consume(potion2);
```

> Précision sur l'exemple : `consume` prend la valeur par move ; dans le vrai jeu, `Consumable::consume` prend `self: Box<Self>` (voir §3.9), et `Potion` dérive `Clone` (voir §6.6). Cloner avant de consommer crée donc bien deux exemplaires indépendants.

> **RUST BOOK** : ch. 4.1 (What is Ownership?).
>
> **À consulter** : le code `E0382` est détaillé au §11 ; le piège « je clone pour faire taire le compilateur » est au §12.1, et la FAQ (§15) dit quand `clone()` est acceptable.

### 3.2 Borrowing — prêter sans donner

Déplacer une valeur à chaque lecture serait insupportable : Rust permet aussi d'**emprunter**, c'est-à-dire de donner un accès temporaire sans abandonner la propriété.

**Définition.** Un emprunt est une référence vers une valeur que tu possèdes toujours. Il prend deux formes :

- `&T` : emprunt **partagé** (lecture seule) — tu peux en prendre plusieurs en même temps ;
- `&mut T` : emprunt **exclusif** (lecture-écriture) — un seul à la fois, et aucun emprunt partagé simultané.

> **Règle** : à tout instant, soit *N* lecteurs, soit *1* écrivain. Jamais les deux.

```rust
pub struct Player {
    pub character: Character,
    pub inventory: Inventory,
}

impl Player {
    // &self : lecture seule
    pub fn describe(&self) -> String {
        format!("{} ({} PV)", self.character.name, self.character.hp)
    }

    // &mut self : mutation
    pub fn lose_hp(&mut self, amount: u32) {
        self.character.hp = self.character.hp.saturating_sub(amount);
    }
}

fn main() {
    let mut player = Player::new("Aria", CharacterClass::Warrior);
    println!("{}", player.describe());   // &player
    player.lose_hp(10);                  // &mut player
    // Ici les deux emprunts ne se chevauchent pas.
}
```

> *Extrait pédagogique* : `describe` et `lose_hp` n'existent pas tels quels dans le code final — la lecture et la mutation des PV passent par le trait `Entity` (`current_hp`, `take_damage`, `heal`, §6.2). Les signatures et le mécanisme d'emprunt, eux, sont exacts.

**Le cas délicat : emprunts disjoints.** Dans le jeu, équiper un objet pose un problème de structure : l'inventaire vit **dans** le joueur, mais `Inventory::equip` a besoin d'informations sur le propriétaire (le nom, pour les messages des hooks, cf. §6.4). Si les hooks recevaient tout le joueur, l'appel échouerait :

```rust
// ❌ (version hypothétique) si `Inventory::equip` prenait `&mut Player`
// pour appeler les hooks, l'appel suivant échouerait : le récepteur
// emprunte `self.inventory` en mutation, et l'argument ré-emprunterait
// `self` en entier → E0499.
// self.inventory.equip(index, self);

// ✅ Le code réel : les hooks ne reçoivent que le nom (`&str`), et
// l'emprunt est scindé champ par champ.
impl Player {
    pub fn equip_item(&mut self, index: usize) -> Result<String, InventoryError> {
        let Player { character, inventory, .. } = self;
        inventory.equip(index, &character.name)
    }
}
```

Le compilateur sait que `character` et `inventory` sont **deux champs différents** : il autorise `&character.name` (lecture) et `&mut inventory` (écriture) en même temps. Quant aux hooks, ils ne reçoivent que le nom et retournent leur message en valeur : c'est la décision détaillée en §6.4.

**Dans le jeu.** Deux exemples d'emprunts qui vivent bien ensemble :
- pendant un combat, les ennemis vivent dans un `Vec<Enemy>` séparé et le joueur est passé comme `&mut Player` aux actions : deux valeurs distinctes, donc aucun conflit ;
- de même, `Combat::play_round(&mut self, player: &mut Player, action, dice)` emprunte le combat et le joueur en même temps — permis, car ce sont deux valeurs différentes.

**Pièges.**

```rust
// ❌ E0502 : le MÊME champ est emprunté partagé puis muté
// (deux champs différents comme name et hp ne se gênent pas !)
let hp = &player.character.hp;        // emprunt partagé du champ hp
player.character.hp -= 10;            // ❌ mutable alors que hp vit encore
println!("{}", hp);

// ✅ Copier la valeur (u32 est Copy) pour terminer l'emprunt
let hp = player.character.hp;
player.character.hp -= 10;
println!("{}", hp);

// ✅ Ou réduire la portée de l'emprunt
{
    let hp = &player.character.hp;
    println!("{}", hp);
}
player.character.hp -= 10;
```

> **RUST BOOK** : ch. 4.2 (References and Borrowing).
>
> **À consulter** : `E0502` et `E0499` sont dans le tableau du §11 ; le §12.6 montre comment résoudre les conflits d'emprunt par l'architecture plutôt que par des conteneurs magiques.

### 3.3 Lifetimes — des références qui restent valides

Emprunter pose une question nouvelle : combien de temps la référence reste-t-elle utilisable ? C'est exactement ce que vérifient les lifetimes.

**Définition.** Une lifetime est la **durée de validité** d'une référence : le compilateur vérifie qu'aucune référence ne survit aux données vers lesquelles elle pointe. La plupart du temps, tout est **inféré** — on parle d'« élision » — et tu n'écris des lifetimes explicites que quand le compilateur ne peut pas deviner.

**Cas réel du projet — retour de référence :**

```rust
use std::collections::HashMap;

pub struct World {
    locations: HashMap<LocationId, Location>,
}

impl World {
    // Le &Location retourné vit aussi longtemps que &self (règle d'élision).
    // Signature équivalente explicite :
    //   fn location<'a>(&'a self, id: LocationId) -> Option<&'a Location>
    pub fn location(&self, id: LocationId) -> Option<&Location> {
        self.locations.get(&id)
    }
}
```

`Option<T>` (expliqué en §3.5) signifie « soit une valeur de type `T`, soit rien » : ici, soit une référence vers le lieu, soit son absence. La différence entre `HashMap` et `BTreeMap` est expliquée avec les collections en §3.12.

**Pourquoi le projet n'utilise pas `Quest<'world>` partout.** Une quête qui stockerait des `&'world Location` obligerait le `World` à vivre plus longtemps que les quêtes : la sauvegarde et la boucle de jeu se compliqueraient, pour très peu de bénéfice. Le projet utilise donc des **identifiants** (`LocationId(u32)`), comme la plupart des jeux (architecture ECS, « Entity Component System »). Les lifetimes restent pratiquées là où elles sont naturelles : dans les méthodes qui retournent des références.

**Variante pédagogique avancée** (uniquement dans `examples/05_lifetimes.rs`, pas dans le jeu) :

```rust
use std::marker::PhantomData;

// Types simplifiés pour que l'exemple soit autonome et compilable.
pub struct World;
pub struct Location { pub name: String }
pub enum EnemyKind { Goblin }

pub struct Quest<'world> {
    pub title: String,
    pub objectives: Vec<Objective<'world>>,
    // PhantomData dit au compilateur : « ce type utilise 'world »
    // sans stocker de donnée runtime supplémentaire.
    _world: PhantomData<&'world World>,
}

pub struct Objective<'world> {
    pub description: String,
    pub target: ObjectiveTarget<'world>,
    pub completed: bool,
}

pub enum ObjectiveTarget<'world> {
    Visit { location: &'world Location },
    Kill { kind: EnemyKind, required: u32, current: u32 },
}

impl<'world> Quest<'world> {
    pub fn visit_objective(&mut self, location: &'world Location) {
        self.objectives.push(Objective {
            description: format!("Visiter {}", location.name),
            target: ObjectiveTarget::Visit { location },
            completed: false,
        });
    }
}
```

Ici, le compilateur interdit de garder une `Quest` vivante après le `Location` qu'elle référence (donc après le `World` qui le possède).

**Pièges.**
- **E0106** : une lifetime manque sur un retour de référence — le compilateur ne peut pas deviner combien de temps la référence vit.
- **Retourner une référence vers une variable locale** : interdit, car la variable meurt à la fin de la fonction.
- **Écrire des lifetimes « partout »** : c'est le symptôme d'un design à revoir — préfère posséder les données ou utiliser des identifiants.

> **RUST BOOK** : ch. 10.3 (Validating References with Lifetimes).
>
> **À consulter** : `E0106` est au §11 ; la FAQ (§15) résume pourquoi les quêtes du projet préfèrent des identifiants à des lifetimes, et le §12.6 en fait un remède général aux conflits d'emprunt.

### 3.4 Structs et `impl`

Où met-on les méthodes en Rust, puisqu'il n'y a pas de classes ? À côté des données, dans un bloc `impl`.

**Définition.** Une `struct` regroupe des données nommées ; un bloc `impl` attache des méthodes **au type**. Il n'y a pas de « méthode dans la classe » : le comportement est écrit séparément des données, mais leur reste associé.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Character {
    pub name: String,
    pub hp: u32,
    pub max_hp: u32,
    pub attack: u32,
    pub defense: u32,
    pub speed: u32,
}

// NOTE: extrait pédagogique — dans le code final (§6.7), `Character` ne
// garde que ses données et `new` ; `heal` et `take_damage` sont fournis
// par le trait `Entity` (§6.2). Les deux méthodes ci-dessous n'existent
// pas dans le jeu : elles illustrent `&self` et `&mut self`.
impl Character {
    /// Fonction associée (pas de `self`) : le « constructeur » idiomatique.
    /// `max_hp` vient des stats de classe (cf. §4.2) ; les PV courants
    /// commencent au maximum.
    pub fn new(name: impl Into<String>, max_hp: u32, attack: u32, defense: u32, speed: u32) -> Self {
        Self {
            name: name.into(),   // impl Into<String> accepte &str ET String
            hp: max_hp,
            max_hp,
            attack,
            defense,
            speed,
        }
    }

    /// Méthode : reçoit `&self` (lecture seule).
    pub fn hp_ratio(&self) -> f64 {
        self.hp as f64 / self.max_hp as f64
    }

    /// Méthode : reçoit `&mut self` (mutation).
    pub fn restore_hp(&mut self, amount: u32) {
        self.hp = self.hp.saturating_add(amount).min(self.max_hp);
    }
}
```

**Points clés.**
- **`Self`** est un alias du type en cours d'implémentation.
- **`impl Into<String>`** est un raccourci d'écriture (du « sucre syntaxique ») pour `T: Into<String>` : la fonction accepte aussi bien une chaîne littérale (`&str`) qu'un `String`.
- La **mise à jour de struct** `Character { hp: 50, ..old_character }` reprend tous les champs de `old_character` sauf ceux cités explicitement (syntaxe `..`).
- **Pas de surcharge** : deux `fn heal` de signatures différentes dans le même `impl` sont interdites — pour varier le comportement, utilise des traits (§3.7).

**Dans le jeu.** `Character` est **partagé par composition** entre `Player` et `Enemy` — c'est le cœur de la leçon « composition plutôt qu'héritage ». `Npc` n'a pas de PV : il ne contient que son identité et ses dialogues.

> **RUST BOOK** : ch. 5 (Using Structs to Structure Related Data).

### 3.5 Enums — des types somme

« La commande saisie est un déplacement, ou une attaque, ou un dialogue… » En Java, tu modéliserais cela par une classe abstraite et des sous-classes ; Rust fait plus simple avec un seul type.

**Définition.** Un `enum` est une valeur qui est **exactement l'une** de plusieurs variantes, chaque variante pouvant porter des données. C'est l'outil de prédilection de Rust pour modéliser un domaine.

Les dérivations `serde::Serialize` et `serde::Deserialize` que tu croises ci-dessous sont expliquées en §3.12 et §4.9.

```rust
/// Classe du joueur : détermine les statistiques de départ et la progression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CharacterClass {
    Warrior,
    Mage,
    Rogue,
}

/// Commandes interprétées depuis l'entrée utilisateur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Look,
    Status,
    Inventory,
    Quest,
    Go(Direction),
    Attack(usize),     // cible n° X
    Use(usize),        // objet n° X
    Equip(usize),      // objet n° X
    Unequip(EquipmentSlot), // emplacement à libérer
    Special,           // attaque spéciale de classe (en combat)
    Flee,
    Talk(String),      // nom du PNJ à qui parler
    Help,
    Save,
    Quit,
}

/// Événements du jeu qui font progresser les quêtes.
/// (défini dans `game/quest.rs`, ré-exporté par `game/mod.rs`)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameEvent {
    EnemyKilled(EnemyKind),
    ItemGained(String),
    LocationVisited(LocationId),
    NpcTalked(NpcId),
}
```

**Pourquoi pas de `null` ?** L'absence est un cas à part entière, modélisé par `Option<T>` :

Le `match` ci-dessous sera détaillé en §3.6 ; retiens pour l'instant qu'il sélectionne un cas selon des motifs.

```rust
use crate::traits::Item; // requis pour appeler `item.name()` sur `InventoryItem`

pub fn find_item(inventory: &Inventory, name: &str) -> Option<usize> {
    inventory.items().iter().position(|item| item.name() == name)
}

// Le compilateur OBLIGE à traiter None :
match find_item(&player.inventory, "Potion de soin") {
    Some(index) => println!("Trouvée à l'index {}", index),
    None => println!("Aucune potion en stock."),
}
```

`Result<T, E>` est aussi un enum : `Ok(T)` ou `Err(E)`. C'est pourquoi le `?` fonctionne partout (détail en §3.11).

> **RUST BOOK** : ch. 6 (Enums and Pattern Matching).
>
> **À consulter** : le piège des types « stringly-typed » — représenter des variantes par des chaînes au lieu d'un `enum` — est au §12.3.

### 3.6 Pattern matching

Les enums seraient peu utiles sans l'outil qui les déplie : `match`. Tu l'as déjà croisé en §3.5 ; voici sa fiche complète.

**Définition.** `match` compare une valeur à des motifs, et **doit couvrir tous les cas** — le compilateur vérifie cette exhaustivité. Plusieurs variantes utiles existent : `if let`, `while let`, `let ... else`, des gardes `if`, et des liaisons `@`.

```rust
pub fn describe_command(cmd: &Command) -> String {
    match cmd {
        Command::Look => "Observer les environs".into(),
        Command::Go(direction) => format!("Se déplacer vers {direction}"),
        Command::Attack(target) if *target == 0 => {
            "Attaquer la première cible".into()
        }
        Command::Attack(target) => format!("Attaquer la cible {target}"),
        Command::Use(index) => format!("Utiliser l'objet {index}"),
        Command::Equip(index) => format!("Équiper l'objet {index}"),
        Command::Unequip(slot) => format!("Déséquiper {slot}"),
        Command::Special => "Lancer la spéciale de classe".into(),
        Command::Talk(npc) => format!("Parler à {npc}"),
        Command::Flee => "Fuir le combat".into(),
        Command::Inventory => "Ouvrir l'inventaire".into(),
        Command::Quest => "Consulter le journal de quêtes".into(),
        Command::Status => "Voir la fiche du personnage".into(),
        Command::Help => "Afficher l'aide".into(),
        Command::Save => "Sauvegarder la partie".into(),
        Command::Quit => "Quitter".into(),
    }
}
```

**Déstructuration + gardes + `@` :**

```rust
match event {
    GameEvent::EnemyKilled(EnemyKind::Goblin) => println!("Un gobelin de moins !"),
    GameEvent::EnemyKilled(kind @ (EnemyKind::Dragon | EnemyKind::Ogre)) => {
        println!("Gros gibier : {kind:?}")
    }
    GameEvent::ItemGained(name) if name == "Herbe de lune" => {
        println!("Ingrédient de quête récupéré")
    }
    _ => {}
}
```

**Dans le jeu.** Le pattern matching pilote presque tout : le parsing des commandes, la résolution des actions de combat, la progression des objectifs de quête et l'affichage des objets.

> **RUST BOOK** : ch. 6.2 et ch. 19 (Patterns) dans l'édition actuelle.

### 3.7 Traits — les contrats

En Java ou en C#, tu garantirais que plusieurs types savent faire la même chose avec une `interface`. Rust a son équivalent, plus flexible.

**Définition.** Un trait déclare des méthodes qu'un type **doit** fournir — ou qu'il hérite d'une implémentation par défaut. C'est l'équivalent d'une interface, en plus flexible.

```rust
/// Contrat minimal d'une entité vivante.
pub trait Entity {
    fn name(&self) -> &str;
    fn max_hp(&self) -> u32;
    fn current_hp(&self) -> u32;
    fn current_hp_mut(&mut self) -> &mut u32;

    /// Méthode par défaut : héritée sans héritage de données.
    fn is_alive(&self) -> bool {
        self.current_hp() > 0
    }

    fn take_damage(&mut self, amount: u32) {
        let hp = self.current_hp_mut();
        *hp = hp.saturating_sub(amount);
    }
}

/// Super-trait : tout Combatant EST un Entity.
pub trait Combatant: Entity {
    fn attack_power(&self) -> u32;
    fn defense(&self) -> u32;
    fn speed(&self) -> u32;
    fn crit_chance(&self) -> u32 { 5 }

    /// Dégâts déterministes. Le hasard (critiques) est géré par le
    /// système de combat, pas par le trait — plus facile à tester.
    fn base_damage_against(&self, target: &dyn Combatant) -> u32 {
        self.attack_power()
            .saturating_sub(target.defense())
            .max(1)
    }
}
```

> *Extrait simplifié* : le trait `Entity` complet ajoute une troisième méthode par défaut, `heal`, montrée en §6.2 ; le principe reste le même.

**Points clés.**
- Un type peut implémenter **plusieurs traits** : pas de hiérarchie unique à respecter.
- Une méthode par défaut peut être **redéfinie** (override) par chaque implémentation.
- **Orphan rule** : tu ne peux implémenter un trait externe que pour un type local — ou un trait local pour un type externe. Cette règle évite les conflits entre crates.

| Cas | Autorisé ? |
|-----|-----------|
| `impl MonTrait for MonType` | ✅ |
| `impl TraitExterne for MonType` | ✅ |
| `impl MonTrait for TypeExterne` | ✅ |
| `impl TraitExterne for TypeExterne` | ❌ (orphan rule) |

**Quand utiliser une méthode par défaut ?** Quand l'algorithme est le même pour tous, mais repose sur des primitives que chaque type fournit (`is_alive` repose sur `current_hp`).

> **RUST BOOK** : ch. 10.2 (Traits: Defining Shared Behavior).
>
> **À consulter** : les erreurs de traits (`E0277`, `E0038`, `E0119`) sont au §11, et le piège de l'abstraction prématurée — un trait avant deux implémentations réelles — est au §12.4.

### 3.8 Generics — le polymorphisme à coût nul

Écrire une version d'une fonction pour chaque type serait épuisant ; les génériques écrivent le code une seule fois, sans rien payer à l'exécution.

**Définition.** Un paramètre de type `T` rend une fonction ou un struct réutilisable pour tout type satisfaisant les bornes (`T: Trait`). À la compilation, Rust **monomorphise** : il génère une version spécialisée pour chaque type concret utilisé.

```rust
use std::io::{BufRead, Write};

use rand::Rng;

/// Source de hasard typée : le générateur est un paramètre de type.
/// CONCEPT: `R: Rng` = trait bound. La struct est générique sur la source
/// d'aléa → testable avec un générateur seedé, sans variable globale.
/// (extrait de `systems/dice.rs`, définition complète en §6.13)
pub struct Dice<R: Rng> {
    rng: R,
}

impl<R: Rng> Dice<R> {
    /// Construit un dé autour du générateur fourni.
    pub fn new(rng: R) -> Self {
        Self { rng }
    }

    /// Lance un dé à `sides` faces (résultat dans `1..=sides`).
    pub fn roll(&mut self, sides: u32) -> u32 {
        self.rng.random_range(1..=sides.max(1))
    }
}

impl Game {
    /// Boucle testable : entrée et sortie injectées en paramètres
    /// génériques (définition complète en §6.12).
    pub fn run_with(&mut self, reader: impl BufRead, output: impl Write) -> Result<()> {
        // ...
    }
}
```

**Syntaxes équivalentes :**

```rust
fn a<T: Clone>(x: T) -> T { x.clone() }
fn b<T>(x: T) -> T where T: Clone { x.clone() }
fn c(x: impl Clone) -> impl Clone { x }   // impl Trait (argument / retour)
```

**Monomorphisation — ce que fait le compilateur :**

```text
fn identity<T>(x: T) -> T { x }
        │
        ├── identity::<u32>    (code généré pour u32)
        └── identity::<String> (code généré pour String)
```

**Dans le jeu.** Trois usages concrets :
- `Dice<R: Rng>` (§6.13) : les dés acceptent n'importe quel générateur, donc un générateur seedé pour des tests reproductibles ;
- `Combat::new<R: Rng>` (§6.9) et `Game::run_with(&mut self, reader: impl BufRead, output: impl Write)` (§6.12) : combat et boucle de jeu tournent sans terminal réel, avec une entrée, une sortie et un hasard injectés ;
- `Character::new(name: impl Into<String>, …)` (§6.7) : les appels passent aussi bien une chaîne littérale qu'un `String`.

> **RUST BOOK** : ch. 10.1 (Generic Data Types).

### 3.9 Trait objects — le polymorphisme dynamique

Il reste un cas que les génériques ne couvrent pas : celui où tu ne connais pas le type concret au moment d'écrire le code — une collection qui mélange des types différents, par exemple. Rust le résout avec `dyn Trait`.

**Définition.** `dyn Trait` désigne « un type quelconque qui implémente `Trait` », dont la taille n'est pas connue à la compilation. On l'utilise donc toujours derrière un pointeur : `&dyn Trait`, `Box<dyn Trait>`, `Rc<dyn Trait>` ou `Arc<dyn Trait>`.

```rust
// Extraits réels de `game/inventory.rs` (définitions complètes en §6.6 et §6.8).

/// Les emplacements d'équipement contiennent N'IMPORTE QUEL équipement :
/// une arme, une armure, une amulette… types différents, même collection.
pub struct Inventory {
    items: Vec<InventoryItem>,
    // BTreeMap (et non HashMap) : ordre déterministe, utile pour les tests et la sauvegarde.
    equipped: BTreeMap<EquipmentSlot, BoxedEquippable>,
    capacity: usize,
}

/// Le sac mélange équipements, consommables et objets de quête : c'est
/// l'enum de trait objects du projet (les alias `BoxedEquippable` et
/// `BoxedConsumable` sont définis en §6.5).
pub enum InventoryItem {
    Equippable(BoxedEquippable),
    Consumable(BoxedConsumable),
    Quest(QuestItem),
}
```

Le choix `BTreeMap` plutôt que `HashMap` est détaillé avec les collections en §3.12.

**Représentation mémoire :**

```text
&dyn Trait (fat pointer)              Box<dyn Trait> (pointeur possédé)
┌──────────────┬──────────────┐       ┌──────────────┬──────────────┐
│ data ptr     │ vtable ptr   │       │ heap ptr     │ vtable ptr   │
└──────┬───────┴──────┬───────┘       └──────┬───────┴──────┬───────┘
       │              │                      │              │
       ▼              ▼                      ▼              ▼
  données sur     table des            données sur     table des
  la stack        méthodes             le tas          méthodes
```

**Object safety — le piège n°1.** Un trait ne peut devenir `dyn Trait` que si toutes ses méthodes sont « object-safe » :

```rust
pub trait Bad {
    // ❌ Méthode générique → trait non object-safe
    fn compare<T>(&self, other: &T) -> bool;
}

pub trait Good {
    // ✅ Paramètre dyn → object-safe
    fn compare(&self, other: &dyn Entity) -> bool;

    // ✅ Méthode générique tolérée si réservée aux types Sized
    fn generic_only<T>(&self, value: T)
    where
        Self: Sized;
}
```

Deux autres restrictions existent : une méthode ne peut pas retourner `Self` ni prendre `Self` par valeur (sauf derrière un pointeur, comme `Box<Self>`), et une constante associée du trait n'est pas accessible à travers un `dyn Trait` — de même qu'une méthode sans récepteur `self` n'est pas appelable sur un trait object.

**Consommer un objet dans une `Box` :**

```rust
pub trait Consumable: Item {
    /// `self: Box<Self>` : la méthode consomme la boîte.
    /// C'est LE receiver à utiliser pour « utiliser et détruire » un objet
    /// derrière un trait object.
    fn consume(self: Box<Self>, target: &mut dyn Entity) -> Result<ConsumeReport, UseError>;
}
```

**Quand préférer un enum à `dyn Trait` ?** Quand l'ensemble des variantes est **fermé** et connu du code (items, commandes, événements) : pas d'allocation, match exhaustif, sérialisation facile. On utilise `dyn` quand le jeu de types doit rester **ouvert** (plugins, extensions).

> **RUST BOOK** : ch. 18.2 (Using Trait Objects That Allow for Values of Different Types), édition actuelle.
>
> **À consulter** : object safety, DST, fat pointer et vtable sont définis au glossaire (§13) ; `E0038` est au §11, et la FAQ (§15) répond à « Pourquoi `Box<dyn Trait>` et pas `dyn Trait` tout seul ? » et « Pourquoi `self: Box<Self>` pour consommer un objet ? ».

### 3.10 Modules et visibilité

Un vrai projet dépasse vite les quelques types de tes débuts : il faut du rangement et des frontières. C'est le rôle des modules.

**Définition.** Un module (`mod`) organise le code et contrôle la visibilité. Par défaut, tout est **privé** au module : rien n'est visible de l'extérieur tant que tu ne l'as pas déclaré comme tel.

```rust
// src/traits/mod.rs
//! Contrats de comportement du jeu.

pub use self::combatant::{AttackOutcome, Combatant}; // ré-exports
pub use self::entity::Entity;
pub use self::item::{
    ConsumeReport, Consumable, Equippable, EquipmentSlot, Item, ItemBlueprint, StatBonus,
};
pub use self::dynamic::{BoxedConsumable, BoxedEquippable};

mod combatant;   // fichier traits/combatant.rs
mod entity;
mod item;
mod dynamic;
```

| Visibilité | Accessible depuis |
|------------|-------------------|
| `pub` | partout |
| `pub(crate)` | tout le crate, pas les crates externes |
| `pub(super)` | module parent |
| `pub(in crate::game)` | sous-arbre précis |
| *(rien)* | module courant et descendants seulement |

**Le prelude du projet** est un raccourci d'imports : un fichier créé vide en Phase 0, complété au fil des phases, et finalisé en Phase 4 :

```rust
// src/prelude.rs
//! Ré-exports des types les plus utilisés.
//! Usage : `use rust_tale::prelude::*;`
//!
//! WARNING: ce module exporte l'alias `Result<T>` (un seul paramètre).
//! Évite de le combiner avec un `Result<A, B>` à deux paramètres : le nom
//! serait ambigu. Pour les autres erreurs, utilise `std::result::Result`.

pub use crate::errors::{GameError, Result};
pub use crate::game::entity::{Character, CharacterClass, Enemy, EnemyKind, Npc, NpcId, Player};
pub use crate::game::{Game, GameEvent};
pub use crate::items::{Amulet, Armor, InventoryItem, Potion, QuestItem, Weapon};
pub use crate::systems::dice::Dice;
pub use crate::traits::{
    Combatant, Consumable, Entity, Equippable, EquipmentSlot, Item, ItemBlueprint, StatBonus,
};
```

> **CONCEPT** : `prelude` ne crée aucune dépendance magique ; c'est juste un module dont on ré-exporte publiquement des éléments. En Phase 1, `prelude.rs` reste minimal : on n'y ré-exporte que les types déjà définis (les types `game`/`items` arrivent ensuite) ; il est complété en Phase 4.

> **RUST BOOK** : ch. 7 (Managing Growing Projects with Packages, Crates, and Modules).
>
> **À consulter** : crate, module, prelude et visibilité sont définis au glossaire (§13) ; la FAQ (§15) explique pourquoi le projet a un `lib.rs` en plus de `main.rs`.

### 3.11 Gestion d'erreurs

Et quand quelque chose échoue — un index invalide, un fichier absent ? Rust n'a pas d'exceptions : l'échec fait partie des types.

Tu as déjà croisé `Result` en §3.5 ; voici comment le projet l'utilise et pourquoi `?` propage l'erreur.

**Définition.** Une opération faillible retourne `Result<T, E>` : soit `Ok(valeur)`, soit `Err(erreur)`. L'opérateur `?` propage l'erreur vers l'appelant, et `panic!` est réservé aux bugs (invariants violés), jamais aux erreurs attendues.

```rust
// src/errors.rs — extrait ; définition canonique complète en §6.1
use thiserror::Error;

/// Erreur agrégée du jeu — convertit automatiquement les erreurs internes.
#[derive(Debug, Error)]
pub enum GameError {
    #[error("combat : {0}")]
    Combat(#[from] CombatError),
    #[error("inventaire : {0}")]
    Inventory(#[from] InventoryError),
    #[error("quête : {0}")]
    Quest(#[from] QuestError),
    #[error("sauvegarde : {0}")]
    Save(#[from] SaveError),
    #[error("E/S : {0}")]
    Io(#[from] std::io::Error),
    #[error("json : {0}")]
    Serde(#[from] serde_json::Error),
}

/// Alias local : `Result<T>` = `Result<T, GameError>`.
/// WARNING: pour les autres erreurs (ParseError, UseError…), écris
/// `std::result::Result<T, E>` à deux paramètres pour rester explicite.
pub type Result<T> = std::result::Result<T, GameError>;

#[derive(Debug, Error)]
pub enum CombatError {
    #[error("la cible est déjà morte")]
    TargetDead,
    #[error("l'attaquant ne peut pas agir")]
    AttackerIncapacitated,
    #[error("cible invalide")]
    InvalidTarget,
    #[error("action indisponible")]
    ActionUnavailable,
    #[error("objet inutilisable : {0}")]
    Item(#[from] InventoryError),
}

#[derive(Debug, Error)]
pub enum InventoryError {
    #[error("inventaire plein")]
    Full,
    #[error("index invalide")]
    InvalidIndex,
    #[error("cet objet n'est pas équipable")]
    NotEquippable,
    #[error("emplacement vide")]
    SlotEmpty,
    #[error("l'objet ne correspond pas à cet emplacement")]
    SlotMismatch,
    #[error("utilisation impossible : {0}")]
    Use(#[from] UseError),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum UseError {
    #[error("cet objet n'est pas consommable")]
    NotConsumable,
    #[error("effet inapplicable à cette cible")]
    InvalidTarget,
}
```

**Avec `thiserror`.** `#[derive(Debug, Error)]` utilise le derive `Error` du crate `thiserror`. `#[error("...")]` génère l'implémentation de `Display` et fournit le message affiché ; `#[from]` génère `impl From<E>` et permet à `?` de convertir automatiquement l'erreur interne en variante englobante. `Debug` reste requis par le trait `Error`.

**Propagation en cascade :**

```rust
pub fn player_equip(player: &mut Player, index: usize) -> Result<String> {
    // InventoryError → GameError automatiquement grâce à #[from]
    let message = player.equip_item(index)?;
    Ok(message)
}
```

> **Note** : `UseError`, `ParseError` et `SaveError` vivent aussi dans `errors.rs` (§6.1). Les erreurs de saisie (`ParseError`) sont imprimées par la boucle de jeu et ne remontent pas dans `GameError`. `UseError` est convertie en `InventoryError` par `#[from]`, puis cette dernière en `GameError` ; `SaveError`, elle, devient directement une `GameError`. Garde en tête que `?` n'applique qu'une conversion à la fois.

**Quand `panic!` ?** Uniquement pour des invariants impossibles : `unreachable!`, un index hors bornes d'une constante connue, ou un test. Quant à `unwrap()` et `expect()`, ils sont acceptables dans les tests et les prototypes, mais à éliminer du code de jeu.

> **RUST BOOK** : ch. 9 (Error Handling).
>
> **À consulter** : le piège d'`unwrap()` dans le code de jeu est au §12.5, et la FAQ (§15) justifie le choix de `thiserror` plutôt qu'`anyhow` dans le cœur.

### 3.12 Derive et traits standards

Tu as croisé des `#[derive(...)]` dans presque tous les exemples depuis le début du guide : voici ce qu'ils font.

**Définition.** L'attribut `#[derive(...)]` demande au compilateur de générer, à la compilation, l'implémentation de certains traits standard. Le tableau ci-dessous récapitule les principaux.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnemyKind {
    Goblin,
    Wolf,
    Skeleton,
    Bandit,
    Ogre,
    Dragon,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Weapon {
    pub name: String,
    pub attack: u32,
    pub speed: u32,
    pub description: String,
}
```

| Trait | Donne | Derivable | Remarque |
|-------|-------|-----------|----------|
| `Debug` | `{:?}` | ✅ | indispensable au développement |
| `Display` | `{}` | ❌ | à implémenter à la main (texte joueur) |
| `Clone` | `.clone()` | ✅ | copie explicite et coûteuse possible |
| `Copy` | copie implicite | ✅ | uniquement si tous les champs sont `Copy` |
| `PartialEq` / `Eq` | `==`, `!=` | ✅ | `Eq` = égalité totale (pas de NaN) |
| `PartialOrd` / `Ord` | `<`, `>`, `sort()` | ✅ | `Ord` = ordre total |
| `Hash` | clé de `HashMap` | ✅ | `HashMap` exige aussi `Eq` sur sa clé |
| `Default` | `Type::default()` | ✅ | souvent utile pour les bonus |
| `From` / `Into` | conversions | ❌ | à implémenter (pattern newtype) |

**Avec `serde`.** `Serialize` et `Deserialize` ne sont pas des traits standard : ils viennent du crate `serde` (déclaré avec `features = ["derive"]` en §1.3). Les dériver rend un type sérialisable et désérialisable ; `serde_json` s'en sert pour le convertir vers JSON et depuis JSON. Le projet les dérive sur les DTO (`ItemBlueprint`, `SaveData`…) et les enums simples, jamais sur les trait objects : la sauvegarde stocke des données, pas du comportement (voir §4.9).

**Collections usuelles.** `Vec<T>` est une séquence ordonnée ; `HashMap<K, V>` associe une clé à une valeur sans ordre garanti ; `BTreeMap<K, V>` fait de même en maintenant les clés triées. `HashMap` exige `K: Hash + Eq`, `BTreeMap` exige `K: Ord`. Le projet utilise `HashMap` pour les lieux et les PNJ (accès par clé, l'ordre importe peu), et `BTreeMap` pour l'équipement, afin que sa sauvegarde, les tests et son affichage restent déterministes (voir §6.8 et §6.11).

**Exemple de surcharge d'opérateur utile — `StatBonus` s'additionne :**

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatBonus {
    pub attack: i32,
    pub defense: i32,
    pub max_hp: i32,
    pub speed: i32,
}

// Implémenté dans `traits/item.rs` (à côté de la définition de StatBonus).
impl Add for StatBonus {
    type Output = StatBonus;

    fn add(self, other: StatBonus) -> StatBonus {
        StatBonus {
            attack: self.attack + other.attack,
            defense: self.defense + other.defense,
            max_hp: self.max_hp + other.max_hp,
            speed: self.speed + other.speed,
        }
    }
}

// Somme des bonus de tous les objets équipés :
let total = bonuses.into_iter().fold(StatBonus::default(), Add::add);
```

> **RUST BOOK** : appendix C (Derivable Traits), ch. 10.2.

### 3.13 Interior mutability — et pourquoi on l'évite ici

Il existe une échappatoire aux règles d'emprunt : muter des données à travers une simple référence partagée. Rust l'autorise, mais ce projet choisit de s'en passer — et cette fiche explique pourquoi.

**Définition.** L'« interior mutability » permet la mutation à travers `&self`, grâce à un contrôle déplacé **au runtime** : `Cell<T>`, `RefCell<T>`, `Mutex<T>`, `RwLock<T>` ou des atomes. On les combine souvent à `Rc`/`Arc` pour partager la donnée.

```rust
use std::cell::RefCell;
use std::rc::Rc;

/// Contre-exemple conceptuel (hors du projet) : journal partagé entre plusieurs entités.
pub struct SharedLog {
    lines: Rc<RefCell<Vec<String>>>,
}

impl SharedLog {
    pub fn push(&self, line: impl Into<String>) {
        // Emprunt mutable vérifié AU RUNTIME.
        // Si un autre borrow_mut() est actif → panic.
        self.lines.borrow_mut().push(line.into());
    }
}
```

**Pourquoi le projet ne l'utilise pas dans son cœur.** Les trois raisons tiennent en une idée : une erreur détectée à la compilation vaut mieux qu'un panic à l'exécution.
- `RefCell` déplace les erreurs d'emprunt de la compilation vers l'exécution : un conflit devient un panic.
- Le jeu est mono-thread et structuré en propriétaires clairs (`Game` possède tout) : aucun besoin réel.
- Les conflits d'emprunt se résolvent par **architecture** — champs disjoints, identifiants, `split_at_mut`, passage de `&mut` ciblé — plutôt que par un conteneur magique.

**Règle** : `Rc<RefCell<T>>` est un dernier recours, pas un outil par défaut. Si le borrow checker bloque, c'est souvent le signe qu'une donnée devrait être possédée à un autre endroit.

> **RUST BOOK** : ch. 15 (Smart Pointers), en particulier 15.4 et 15.5.
>
> **À consulter** : le piège « `Rc<RefCell<T>>` partout » est au §12.2, et la checklist anti-piège du §12.7 t'aide à vérifier avant chaque commit.

### 3.14 Récapitulatif : concept → fichier → exemple

Pour te repérer dans le code du projet, ce tableau relie chaque concept à ses fichiers principaux et à l'exemple isolé qui le démontre :

| Concept | Fichier(s) principal(aux) | Exemple isolé |
|---------|---------------------------|---------------|
| Ownership / move | `game/inventory.rs`, `items/*` | `01_ownership.rs` |
| Borrowing / `&mut` | `game/entity.rs`, `game/combat.rs` | `01_ownership.rs` |
| Lifetimes | `game/world.rs`, `systems/input.rs` | `05_lifetimes.rs` |
| Structs / `impl` | `game/entity.rs`, `items/weapon.rs` | `02_structs_enums.rs` |
| Enums / `Option` | `systems/input.rs`, `game/quest.rs` | `02_structs_enums.rs` |
| Pattern matching | `systems/input.rs`, `game/combat.rs` | `02_structs_enums.rs` |
| Traits / defaults | `traits/entity.rs`, `traits/combatant.rs` | `03_traits.rs` |
| Generics | `systems/dice.rs`, `game/mod.rs` | `04_generics_vs_dyn.rs` |
| Trait objects | `items/mod.rs`, `traits/dynamic.rs` | `04_generics_vs_dyn.rs` |
| Modules / visibilité | toute l'arborescence | — |
| Erreurs / `?` | `errors.rs`, tous les systèmes | `06_errors.rs` |
| Derive | `items/*`, `game/entity.rs` | `02_structs_enums.rs` |
| Interior mutability | *évité dans le cœur* | — (voir §3.13) |

> **À consulter** : transforme ce récapitulatif en révision active avec les questions du §16, et retrouve chaque concept dans le Rust Book grâce à la table §14.

---

## 4. Conception du jeu

Cette section définit les règles du jeu lui-même : ce que le joueur peut faire, ce qu'il rencontre, et comment la partie se sauvegarde. Chaque règle correspond à du code réel ; les renvois pointent vers les spécifications détaillées de la section 6.

### 4.1 Boucle de gameplay

Voici le cycle que vit le joueur, du lancement à la fin de partie :

```text
┌────────────────────────────────────────────────────────────┐
│                        BOUCLE PRINCIPALE                   │
│                                                            │
│   ┌────────────┐    commande     ┌──────────────────┐      │
│   │ Exploration│◄───────────────►│  Input (parse)   │      │
│   └─────┬──────┘                 └──────────────────┘      │
│         │ rencontre aléatoire / boss                       │
│         ▼                                                  │
│   ┌────────────┐   victoire (XP, objets)   ┌───────────┐   │
│   │   Combat   ├──────────────────────────►│ Récompenses│  │
│   └─────┬──────┘                           └─────┬─────┘   │
│         │ défaite                                │         │
│         ▼                                        │         │
│   ┌────────────┐                                 │         │
│   │ Game Over  │ (fin de partie)                 │         │
│   └────────────┘                                 │         │
│                                                  ▼         │
│   ┌────────────┐    GameEvent     ┌──────────────────┐     │
│   │   Quêtes   │◄──notify─────────│  GameEvent émis  │     │
│   └────────────┘                  └──────────────────┘     │
└────────────────────────────────────────────────────────────┘
```

> Deux précisions sur ce schéma : les `GameEvent` ne circulent pas dans un « bus » asynchrone — c'est une simple valeur d'enum que `Game` passe à `QuestLog::notify`, qui met à jour les quêtes et retourne les messages à afficher (§6.10) ; et la boucle ne s'arrête qu'à la défaite ou à la fin de la quête principale, alors qu'après une victoire ou une fuite elle reprend à l'exploration.

Concrètement, chaque tour de jeu se déroule ainsi :

1. Afficher le lieu, sa description, les sorties et l'état du joueur (PV, niveau).
2. Lire une commande (`look`, `go nord`, `inventory`, `attack 0`, `use 1`…).
3. Si un combat est en cours : exécuter l'action, puis les tours des ennemis.
4. Sinon : exécuter la commande d'exploration (déplacement, discussion, examen).
5. Émettre les `GameEvent` correspondants (lieu visité, objet ramassé, ennemi tué, PNJ abordé…).
6. Mettre à jour les quêtes (`QuestLog::notify`) ; afficher les messages de progression et appliquer les récompenses des quêtes terminées.
7. Vérifier les conditions de fin : la défaite ou la quête principale terminée met fin à la partie, et la partie se sauvegarde si le joueur l'a demandé.

### 4.2 Classes et statistiques

Dans le MVP, une partie neuve incarne Aria, guerrière. Les trois classes restent disponibles via `Player::new` (tests et extensions) ; chacune détermine les statistiques de départ, la chance de coup critique et l'attaque spéciale :

| Classe | PV | Attaque | Défense | Vitesse | Critique | Spéciale (tous les 3 tours) |
|--------|----|---------|---------|---------|----------|------------------------------|
| **Guerrier** | 120 | 14 | 8 | 8 | 5 % | *Frappe puissante* : dégâts ×2 |
| **Mage** | 80 | 8 | 4 | 10 | 5 % | *Boule de feu* : ignore la défense |
| **Voleur** | 95 | 11 | 6 | 14 | 20 % | *Attaque sournoise* : coup critique garanti |

- La **spéciale** ne consomme pas de mana, pour rester simple : un compteur de temps de recharge, `special_cooldown`, fait le travail. À 0, la spéciale est disponible. L'utiliser remet le compteur à 3 ; à la fin de chaque round, s'il est positif, il diminue de 1 ; au début de chaque combat, `Game::maybe_start_combat` le remet à 0. Concrètement, une spéciale utilisée au tour 1 redevient disponible au tour 4. Si tu veux aller plus loin, des points de mana sont une extension possible.
- La **fuite** est une action de combat résolue par un jet de dé — sa formule est en §4.4.

### 4.3 Progression

Le joueur gagne de l'XP en vainquant des ennemis ; voici comment elle se convertit en niveaux.

- Il faut `100 × L` XP pour passer du niveau `L` au niveau `L+1` : 100 pour passer au niveau 2, puis 200, puis 300… Le champ `player.xp` stocke uniquement la **progression dans le niveau courant** (toujours inférieure à `xp_to_next_level()`) : à chaque montée de niveau, le seuil atteint est soustrait. L'XP totale de toute la partie n'est donc pas stockée, mais tu peux la reconstruire en additionnant les seuils.
- Gains par niveau :

| Classe | PV max | Attaque | Défense | Vitesse |
|--------|--------|---------|---------|---------|
| Guerrier | +12 | +2 | +1 | +0 |
| Mage | +6 | +2 | +0 | +1 |
| Voleur | +8 | +1 | +0 | +2 |

- À chaque montée de niveau, les PV sont restaurés au maximum — un choix classique, qui garde le jeu lisible.

### 4.4 Combat

**Formules de combat** (toutes documentées dans le code) :

```text
initiative      = d20 + vitesse             (jet par participant, au début du combat)
dégâts de base  = max(1, attaque − défense_cible)
critique        = d100 ≤ chance_critique    → dégâts de base × 2 (attaque de base uniquement)
spéciale        = effet de classe (voir ci-dessous), sans jet de critique
fuite           = d100 ≤ clamp(40 + vitesse_joueur − vitesse_ennemi_max, 10, 90)
                  où vitesse_ennemi_max = vitesse du plus rapide des ennemis vivants
```

**Effet des spéciales (cooldown de 3 tours, voir §4.2) :**

| Classe | Spéciale | Dégâts |
|--------|----------|--------|
| Guerrier | *Frappe puissante* | `2 × base_damage_against(cible)` |
| Mage | *Boule de feu* | `max(1, attack_power())` (ignore la défense) |
| Voleur | *Attaque sournoise* | `2 × base_damage_against(cible)` (critique garanti, sans jet supplémentaire) |

La spéciale cible le **premier ennemi vivant** (plus petit index de `Combat::enemies()`).

**Déroulement d'un round (`Combat::play_round`) :**

1. **Initiative** : au début du combat (`Combat::new`), chaque participant lance `d20 + vitesse`, avec le RNG injecté. Le joueur agit en premier si son initiative atteint au moins celle du meilleur ennemi ; sinon **tous les ennemis agissent avant lui lors du premier round**. Entre ennemis, l'ordre suit la vitesse décroissante ; en cas d'égalité, l'ordre du `Vec` tranche. Les rounds suivants commencent toujours par le joueur.
2. **Validation de l'action du joueur**, avant toute mutation : `attack <n>` désigne l'ennemi d'index `n` dans `Combat::enemies()` (index 0-based, morts compris : viser un mort donne `TargetDead`), `special` lance la spéciale, `use <n>` consomme l'objet d'index `n` de l'inventaire (index 0-based aussi), et `flee` tente la fuite. Les cas invalides produisent des erreurs explicites :
   - un combat déjà terminé produit `CombatError::ActionUnavailable`, et un joueur déjà mort `CombatError::AttackerIncapacitated` ;
   - cibler un index hors bornes produit `CombatError::InvalidTarget` ;
   - une spéciale dont le cooldown est positif produit `CombatError::ActionUnavailable` ;
   - `use <n>` avec un index hors bornes ou un objet non consommable produit `CombatError::Item(...)`.
3. **Initiative au round 1** : si le joueur n'a pas gagné l'initiative, les ennemis vivants agissent **avant** lui — et, comme ils ripostent aussi après son action (étape 4), une initiative adverse leur donne deux salves d'attaques dans ce round. Si le joueur meurt pendant le premier tour, le round s'arrête (`Defeat`) sans exécuter son action. Sinon, son action validée est exécutée.
4. **Tours des ennemis vivants** (ordre de vitesse décroissante) : chacun attaque le joueur avec `resolve_attack` (critique possible à 5 %). Si le joueur meurt, les ennemis restants n'agissent pas.
5. **Fin du round** : le cooldown de spéciale décrémente s'il est positif, puis on vérifie la fin du combat — `Victory` si tous les ennemis sont morts, `Defeat` si le joueur est à 0 PV, `Fled` si la fuite a réussi. En cas de fuite réussie, les ennemis n'attaquent pas ce round.
6. **Butin et XP** : gérés par `Game::after_combat`, uniquement en cas de `Victory` — l'XP vaut la somme des `xp_reward` des ennemis vaincus, et le butin suit la table §4.8. Une fois le combat terminé, `Game` remet `combat` à `None`.

**Note d'architecture** : le combat n'emprunte jamais le joueur en même temps que les ennemis. `Combat` possède le `Vec<Enemy>`, et reçoit à chaque action un `&mut Player` et un `&mut Dice<R>`. Aucun `RefCell` n'est nécessaire (voir §3.13).

### 4.5 Objets et équipement

| Objet | Catégorie | Effet | Où le trouver |
|-------|-----------|-------|---------------|
| Potion de soin | Consommable | +30 PV | Départ (×2), butin (Loup, Squelette : 25 %) |
| Herbe de lune | Consommable | +10 PV | Butin garanti des gobelins (Forêt) |
| Épée rouillée | Arme (MainHand) | +5 ATQ | Départ |
| Épée d'acier | Arme (MainHand) | +10 ATQ | Butin de gobelin (Forêt, 10 %) |
| Arc court | Arme (MainHand) | +8 ATQ, +2 VIT | Récompense de la quête secondaire |
| Armure de cuir | Armure (Chest) | +4 DEF | Butin garanti du bandit (Routes) |
| Cotte de mailles | Armure (Chest) | +7 DEF | Butin garanti de l'ogre (Cavernes) |
| Amulette du dragon | Amulette (Amulet) | +2 ATQ, +2 DEF, +2 PV max | Butin garanti du Dragon de cendre (Donjon) |
| Clé de la crypte | Objet de quête | débloque l'accès aux Ruines depuis la Forêt | Butin garanti d'un gobelin vaincu en Forêt (si absente du sac) |
| Lame de l'Aube | Arme (MainHand) | +18 ATQ | Récompense de la quête principale |

**Slots d'équipement** : `MainHand`, `OffHand`, `Chest`, `Head`, `Feet` et `Amulet`. Les slots `OffHand`, `Head` et `Feet` ne servent qu'aux extensions ; le MVP n'utilise que `MainHand`, `Chest` et `Amulet`.

**Règles :**
- Un seul objet par slot ; équiper remplace l'ancien, qui retourne dans le sac.
- L'inventaire a une capacité de 12 emplacements (`MAX_INVENTORY_CAPACITY`). Un sac plein produit `InventoryError::Full` : un butin ou une récompense non ajoutable est perdu, avec un message clair.
- Un consommable disparaît après usage.
- Les bonus s'additionnent (`StatBonus` implémente `Add`) et s'appliquent aux statistiques **effectives** : attaque, défense, vitesse et PV max valent leur valeur de base plus le bonus correspondant. Après un changement d'équipement, les PV courants sont bornés aux PV max effectifs — voir `Player::equip_item` et `Player::unequip_slot`.
- Les noms d'objets comparés par le jeu — « Potion de soin », « Herbe de lune », « Clé de la crypte » — sont centralisés dans `items/mod.rs` sous forme de constantes (`POTION_NAME`, `MOON_HERB_NAME`, `CRYPT_KEY_NAME`), importées par `game` pour éviter les fautes de frappe.

### 4.6 Monde et exploration

**Carte (sorties explicites et symétriques) :**

| Zone | Sûre ? | Sorties (direction → destination) | Rencontres |
|------|--------|-----------------------------------|------------|
| Village (id 1) | ✅ | Est → Forêt ; Sud → Routes | — (soins gratuits : entrer dans le Village restaure tous les PV) |
| Forêt (id 2) | ❌ | Ouest → Village ; Est → Ruines *(verrouillée : Clé de la crypte requise)* | Gobelins, Loups (40 % à chaque entrée) |
| Routes (id 3) | ❌ | Nord → Village ; Est → Cavernes | Bandits (35 % à chaque entrée) |
| Ruines (id 4) | ❌ | Ouest → Forêt ; Nord → Donjon | Squelettes (45 % à chaque entrée) |
| Cavernes (id 5) | ❌ | Ouest → Routes ; Sud → Donjon (raccourci) | Ogre, Squelettes (50 % à chaque entrée) |
| Donjon (id 6) | ❌ | Sud → Ruines ; Nord → Cavernes | Boss : Dragon de cendre tant qu'il n'est pas vaincu (`boss_defeated == false`) ; pas de rencontre aléatoire |

```text
Cycle des six zones (les directions sont explicites ; ce n'est pas une carte à l'échelle) :
Village ──est──► Forêt ──est (🔒 clé)──► Ruines ──nord──► Donjon ──nord──► Cavernes ──ouest──► Routes ──nord──► Village
```

Les sorties sont symétriques : chaque arête du cycle se parcourt dans les deux sens (la direction inverse est l'opposée de celle indiquée). Seul l'accès Forêt → Ruines par l'est exige la clé ; le retour Ruines → Forêt par l'ouest est libre.

> Les six zones ont un identifiant `LocationId` explicite : Village = 1, Forêt = 2, Routes = 3, Ruines = 4, Cavernes = 5, Donjon = 6. Le verrou des Ruines est vérifié dans `Game` au moment de quitter **la Forêt vers l'Est** : sans `Clé de la crypte` dans l'inventaire, le déplacement est refusé avec un message (« La clé de la crypte est requise. ») et le joueur reste dans la Forêt. La clé n'est pas consommée. Les autres accès aux Ruines (par exemple depuis le Donjon) ne sont pas verrouillés.

**Rencontres aléatoires.** Chaque entrée dans une zone non sûre suit trois règles :
1. un jet `dice.percent(location.encounter_chance)` décide si une rencontre se produit ;
2. en cas de succès, un ennemi est tiré au hasard parmi `location.enemies` (tirage uniforme, via un index `Dice::roll`), et un combat démarre ;
3. les ennemis utilisent les statistiques fixes de la table §4.8 — aucun ajustement selon le niveau du joueur dans le MVP ; un tel ajustement est une extension possible.

Le Donjon fait exception : aucune rencontre aléatoire (`encounter_chance = 0`, `enemies = []`). Entrer dans le Donjon alors que `boss_defeated` est faux déclenche directement le combat contre le Dragon de cendre. Après la victoire, `boss_defeated` passe à vrai et est sauvegardé : le Donjon reste vide aux entrées suivantes. Enfin, si le Dragon a été vaincu avant de parler à l'Ancien, le premier dialogue avec l'Ancien émet aussi `EnemyKilled(Dragon)`, pour que l'objectif de la quête principale ne reste pas bloqué.

**Soins gratuits** : entrer dans le Village soigne automatiquement le joueur au maximum (`Entity::heal` jusqu'à `max_hp()`), avec un message.

---

### 4.7 Quêtes

**Quête principale — « La Lame de l'Aube »** (`QuestId(1)`)

| Étape | Objectif | Type | Récompense de la quête |
|-------|----------|------|------------------------|
| 1 | Parler à l'Ancien du village | `TalkTo { npc: NpcId(1) }` | — |
| 2 | Récolter 3 Herbes de lune | `Collect { item_name: "Herbe de lune", required: 3 }` | — |
| 3 | Vaincre le Dragon de cendre | `Kill { kind: EnemyKind::Dragon, required: 1 }` | Lame de l'Aube + 250 XP |

**Quête secondaire — « Nuisance gobeline »** (`QuestId(2)`)

| Étape | Objectif | Type | Récompense de la quête |
|-------|----------|------|------------------------|
| 1 | Tuer 5 gobelins | `Kill { kind: EnemyKind::Goblin, required: 5 }` | Arc court + 80 XP |

**Déclenchement** :
- En parlant à l'Ancien (Village, `NpcId(1)`) pour la première fois, `Game` ajoute la quête principale et la quête secondaire au journal `QuestLog`, dans l'état `InProgress`, puis émet `GameEvent::NpcTalked(NpcId(1))`. L'objectif `TalkTo` de la quête principale est donc validé immédiatement après l'ajout, et les dialogues suivants rappellent l'objectif courant sans redémarrer les quêtes.
- La quête secondaire est donc active dès le premier dialogue avec l'Ancien (elle n'a qu'un seul objectif).
- Les objectifs `Collect` comptent les **ramassages** (événements `ItemGained`) ; utiliser une Herbe de lune après l'avoir ramassée ne fait pas régresser la progression. Un objectif déjà complété n'est plus mis à jour.
- Terminer la quête principale (tous ses objectifs complétés) déclenche la victoire : récompenses appliquées, message de félicitations, puis `Game::running = false`.

**Modèle de données (`game/quest.rs`) :**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct QuestId(pub u32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quest {
    pub id: QuestId,
    pub title: String,
    pub description: String,
    pub objectives: Vec<Objective>,
    pub state: QuestState,
    pub rewards: QuestRewards,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum QuestState {
    NotStarted,
    InProgress,
    Completed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestRewards {
    pub xp: u32,
    pub items: Vec<ItemBlueprint>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Objective {
    pub description: String,
    pub target: ObjectiveTarget,
    pub completed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObjectiveTarget {
    Kill { kind: EnemyKind, required: u32, current: u32 },
    Collect { item_name: String, required: u32, current: u32 },
    Visit { location: LocationId },
    TalkTo { npc: NpcId },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameEvent {
    EnemyKilled(EnemyKind),
    ItemGained(String),
    LocationVisited(LocationId),
    NpcTalked(NpcId),
}
```

> **Choix assumé** : les objectifs référencent des **identifiants** (pas des `&Location`). Cela évite les lifetimes dans tout le jeu et rend la sauvegarde triviale — la variante avec références est montrée dans `examples/05_lifetimes.rs` (voir §3.3). `GameEvent` est défini ici et ré-exporté par `game/mod.rs`.
>
> **À consulter** : la FAQ (§15) reprend ce choix en trois lignes (« Pourquoi mes quêtes n'utilisent-elles pas de lifetimes ? »), et le §12.6 en fait un remède général aux conflits d'emprunt.

---

### 4.8 Ennemis et PNJ

| Ennemi | PV | ATQ | DEF | VIT | XP | Zone | Butin (à la victoire) |
|--------|----|-----|-----|-----|----|------|-----------------------|
| Gobelin | 30 | 6 | 2 | 9 | 20 | Forêt | Herbe de lune (100 %) ; Clé de la crypte (100 % si absente du sac) ; Épée d'acier (10 %) |
| Loup | 25 | 8 | 1 | 13 | 18 | Forêt | Potion de soin (25 %) |
| Squelette | 45 | 9 | 5 | 7 | 35 | Ruines | Potion de soin (25 %) |
| Bandit | 55 | 11 | 4 | 11 | 40 | Routes | Armure de cuir (100 %) |
| Ogre | 90 | 15 | 7 | 6 | 70 | Cavernes | Cotte de mailles (100 %) |
| Dragon de cendre | 200 | 20 | 10 | 10 | 250 | Donjon (boss) | Amulette du dragon (100 %) |

**Règles de butin.** Quatre règles suffisent à tout expliquer :
1. les butins garantis sont ajoutés sans jet de dés ; seuls les butins probabilistes (taux inférieur à 100 %) consomment un jet `Dice::percent`, dans l'ordre de la ligne ;
2. pour un gobelin vaincu, la Clé de la crypte est ajoutée sans jet si `inventory.count_named(CRYPT_KEY_NAME)` vaut 0 — elle tombe donc au premier gobelin tant que le joueur ne la possède pas, et se perd comme tout autre butin si le sac est plein ;
3. un objet non ajoutable faute de place est perdu, et `Game` affiche « Inventaire plein : {nom} perdu. » ;
4. chaque objet ajouté émet `GameEvent::ItemGained(nom)`, qui alimente les objectifs `Collect`.

Enfin, le Dragon rapporte aussi sa récompense de quête via `QuestRewards`, quand la quête principale se termine.

| PNJ | Emplacement | Rôle | Dialogue |
|-----|-------------|------|----------|
| Ancien (`NpcId(1)`) | Village | Donne la quête principale et la quête secondaire | « Les ténèbres montent du Donjon… » |
| Marchand | *(extension, absent du MVP)* | boutique | « Des potions ? J'en ai ! » |
| Forgeron | *(extension, absent du MVP)* | réparation | « Ta lame est émoussée. » |

### 4.9 Sauvegarde

- Format **JSON** lisible (`save.json`).
- **Principe clé** : les trait objects (`Box<dyn Consumable>`) ne sont **pas** sérialisables. La sauvegarde stocke donc des **données** (`ItemBlueprint`), pas du comportement ; au chargement, le jeu reconstruit les objets avec `ItemBlueprint::instantiate()`.
- Les types `LocationId`, `EquipmentSlot`, `CharacterClass`, `QuestId` et `QuestState` dérivent `serde::Serialize` et `serde::Deserialize` — ce sont des énumérations simples et des newtypes ; en revanche, les objets runtime ne les dérivent jamais.

```rust
// Défini dans `traits/item.rs` (utilisé par le trait Item::blueprint).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ItemBlueprint {
    Weapon { name: String, attack: u32, speed: u32 },
    Armor { name: String, defense: u32 },
    Amulet { name: String, attack: u32, defense: u32, max_hp: u32 },
    Consumable { name: String, heal: u32 },
    Quest { name: String, description: String },
}

// Implémenté dans `items/mod.rs`.
impl ItemBlueprint {
    pub fn instantiate(&self) -> InventoryItem {
        match self {
            ItemBlueprint::Weapon { name, attack, speed } => InventoryItem::Equippable(Box::new(
                Weapon::with_bonus(name.clone(), *attack, *speed),
            )),
            ItemBlueprint::Armor { name, defense } => InventoryItem::Equippable(Box::new(
                Armor::new(name.clone(), *defense),
            )),
            ItemBlueprint::Amulet { name, attack, defense, max_hp } => {
                InventoryItem::Equippable(Box::new(Amulet::new(
                    name.clone(), *attack, *defense, *max_hp,
                )))
            }
            ItemBlueprint::Consumable { name, heal } => InventoryItem::Consumable(Box::new(
                Potion::new(name.clone(), *heal),
            )),
            ItemBlueprint::Quest { name, description } => InventoryItem::Quest(QuestItem::new(
                name.clone(),
                description.clone(),
            )),
        }
    }
}
```

Exemple de fichier de sauvegarde (forme exacte des DTO en §6.15) :

```json
{
  "version": 1,
  "player": {
    "name": "Aria",
    "class": "Warrior",
    "level": 3,
    "xp": 50,
    "hp": 116,
    "max_hp": 144,
    "attack": 18,
    "defense": 10,
    "speed": 8,
    "inventory": [
      { "Consumable": { "name": "Potion de soin", "heal": 30 } }
    ],
    "equipped": {
      "MainHand": { "Weapon": { "name": "Épée d'acier", "attack": 10, "speed": 0 } }
    }
  },
  "current_location": 2,
  "boss_defeated": false,
  "quests": [
    {
      "id": 1,
      "state": "InProgress",
      "objectives": [
        { "index": 0, "current": 0, "completed": true },
        { "index": 1, "current": 1, "completed": false },
        { "index": 2, "current": 0, "completed": false }
      ]
    },
    {
      "id": 2,
      "state": "InProgress",
      "objectives": [
        { "index": 0, "current": 2, "completed": false }
      ]
    }
  ]
}
```

> Trois choix méritent une explication :
>
> - **`boss_defeated`** mémorise la victoire contre le Dragon (voir §4.6) : sans ce drapeau, le boss réapparaîtrait à chaque entrée, ou resterait inaccessible si la quête n'était pas encore commencée.
> - **Les stats de `PlayerSave` sont les stats de base** du `Character` — celles de la classe et des montées de niveau, hors bonus d'équipement. Au chargement, les objets équipés sont reconstruits depuis `equipped`, et les bonus sont recalculés dynamiquement : aucun double comptage.
> - **`equipped` est un `BTreeMap<EquipmentSlot, ItemBlueprint>`** : l'ordre des clés est déterministe, et les clés d'énumération unité se sérialisent en chaînes JSON (`"MainHand"`).
>
> Enfin, `quests[].objectives[].index` référence l'objectif de même rang dans la définition statique de la quête (`Quest::main_quest()` ou `Quest::goblin_side_quest()`) : le jeu reconstruit la quête par son `id`, sans sauvegarder le texte.

---

### 4.10 Périmètre MVP vs extensions

Pour finir, une frontière claire : ce que le MVP couvre, et ce que tu pourrais ajouter ensuite.

**MVP (phases 0–5) :**
- 3 classes, 6 zones, 5 ennemis + 1 boss (Dragon de cendre) ;
- inventaire + équipement + consommables ;
- 2 quêtes (principale + secondaire) ;
- combat tour par tour complet (attaque, spéciale, objet, fuite) ;
- sauvegarde/chargement JSON ;
- tests unitaires + intégration ;
- 6 exemples pédagogiques.

**Extensions possibles (après le MVP) :**
- Boutique du marchand (or, achat/vente) ;
- Réparation d'équipement (durabilité) ;
- Effets de statut (poison, brûlure) — *tentant à écrire avec `Rc<RefCell>`, mais à éviter : voir §3.13* ;
- Génération procédurale de donjons ;
- Éditeur de monde via fichiers TOML ;
- Système de plugins (`dyn` chargé dynamiquement).

> **À consulter** : parmi ces extensions, les effets de statut sembleraient réclamer `Rc<RefCell>` — c'est le contre-exemple détaillé en §3.13 et le piège du §12.2, à n'employer qu'en connaissance de cause ; les plugins `dyn` renvoient à la fiche §3.9.

---

## 5. Architecture du projet

Cette section montre où vit chaque chose : l'arborescence des fichiers, les dépendances entre modules, le rôle de chaque fichier, et les dix décisions d'architecture qui tiennent le projet debout.

### 5.1 Arborescence

À la fin du projet, tes fichiers sont organisés ainsi :

```text
rust-tale/
├── Cargo.toml
├── GUIDE.md                     ← ce document
├── README.md                    ← guide de lancement (Phase 5)
├── examples/                    ← démos pédagogiques isolées
│   ├── 01_ownership.rs
│   ├── 02_structs_enums.rs
│   ├── 03_traits.rs
│   ├── 04_generics_vs_dyn.rs
│   ├── 05_lifetimes.rs
│   └── 06_errors.rs
├── tests/
│   └── game_flow.rs             ← test d'intégration bout en bout
└── src/
    ├── lib.rs                   ← racine de la bibliothèque (modules publics)
    ├── main.rs                  ← point d'entrée mince (utilise `rust_tale::…`)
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
```

### 5.2 Graphe de dépendances (conceptuel)

Voici qui dépend de qui, vu de haut :

```text
                        ┌────────────┐
                        │  main.rs   │  (binaire mince)
                        └─────┬──────┘
                              ▼
                        ┌────────────┐
                        │  lib.rs    │  déclare les modules publics
                        └─────┬──────┘
                              ▼
                   ┌────────────────────┐
                   │ prelude + game::Game│
                   └──┬──────┬──────┬───┘
         ┌────────────┘      │      └────────────┐
         ▼                   ▼                   ▼
   ┌──────────┐        ┌──────────┐        ┌──────────┐
   │  items   │◄──────►│  traits  │        │ systems  │
   └────┬─────┘        └────┬─────┘        └────┬─────┘
        │                   │                   │
        └───────────┬───────┴───────────────────┘
                    ▼
              ┌──────────┐
              │  errors  │
              └──────────┘
```

**Règle de dépendance.** `errors` ne dépend d'aucun autre module du crate — il ne référence que des entiers (pour `QuestError::Unknown(u32)`) et les erreurs elles-mêmes. Ensuite, chaque étage s'appuie sur le précédent : `traits` dépend d'`errors`, `items` dépend de `traits`, `game` et `systems` orchestrent le tout, et `main` ne fait que lancer.

> **Nuance importante — cycles de modules.** À l'intérieur d'un même crate, Rust autorise les références circulaires entre **modules**. C'est bien ce qui se passe ici : `systems/input.rs` importe `Direction` depuis `game::world`, `systems/save.rs` utilise `Game`, `game/mod.rs` appelle `systems`, et `traits/item.rs` définit `ItemBlueprint` que `items/mod.rs` instancie. Seuls les cycles entre **crates** sont interdits par Cargo. Le graphe ci-dessus montre donc les flux conceptuels : les allers-retours `game ↔ systems` et `traits ↔ items` sont normaux et n'empêchent pas la compilation. Les décisions ci-dessous (ADR) visent à éviter les cycles de **responsabilités**, pas les imports entre modules d'un même crate.

---

### 5.3 Rôle de chaque fichier

Ce tableau est ta carte de navigation dans le code : pour chaque fichier, son rôle et les concepts qu'il illustre.

| Fichier | Rôle | Concepts majeurs |
|---------|------|------------------|
| `lib.rs` | Racine de la bibliothèque : déclare `pub mod` | visibilité, modules, tests d'intégration |
| `main.rs` | Point d'entrée mince : charge la sauvegarde ou crée `Game`, I/O réelle | `Result` en `main`, `BufRead`/`Write` |
| `prelude.rs` | Ré-exports des types courants | modules, `pub use` |
| `errors.rs` | Toutes les erreurs (`GameError`, sous-erreurs, `ParseError`, `UseError`, `SaveError`) + `Result` | enums, `thiserror`, `From`, `?` |
| `traits/mod.rs` | Déclarations privées + ré-exports publics des traits | modules, `pub use` |
| `traits/entity.rs` | Contrat « entité vivante » | traits, méthodes par défaut |
| `traits/combatant.rs` | Contrat « combattant » | supertraits, object safety |
| `traits/item.rs` | Contrats objets/équipement + `ItemBlueprint` | traits, `self: Box<Self>`, `Add`, serde |
| `traits/dynamic.rs` | Alias de trait objects | `Box<dyn Trait>`, DST |
| `items/mod.rs` | Enum `InventoryItem`, noms canoniques, `ItemBlueprint::instantiate` | enums de trait objects, delegation |
| `items/weapon.rs` | Arme concrète | structs, `impl Trait for Type`, derive |
| `items/armor.rs` | Armure concrète (Chest) | idem |
| `items/amulet.rs` | Amulette concrète (Amulet) | idem |
| `items/consumable.rs` | Potion et consommables | consommation par move, `Box<Self>` |
| `items/quest_item.rs` | Objet de quête | struct simple, `impl Item` |
| `game/entity.rs` | `Character`, `Player`, `Enemy`, `Npc` | composition, délégation, enums |
| `game/inventory.rs` | Sac + slots équipés | `Vec`, `BTreeMap`, ownership |
| `game/combat.rs` | Résolution des combats | `&mut` ciblés, état, RNG |
| `game/quest.rs` | Journal et progression | enums, événements, itérateurs |
| `game/world.rs` | Zones, sorties, rencontres | `HashMap`, références retournées |
| `game/mod.rs` | `Game`, boucle, commandes | orchestration, `impl BufRead/Write` |
| `systems/mod.rs` | Déclarations des sous-modules | modules |
| `systems/dice.rs` | Dés et hasard | generics `R: Rng` |
| `systems/input.rs` | Parsing des commandes | `match`, `FromStr`, erreurs |
| `systems/save.rs` | Sauvegarde JSON | serde, DTO, conversions |
| `examples/*.rs` | Démos isolées | chaque concept, sans le bruit du jeu |
| `tests/game_flow.rs` | Test bout en bout | I/O injectée, assertions |

### 5.4 Décisions d'architecture (ADR condensés)

Un ADR (Architecture Decision Record) consigne une décision technique, sa justification et l'alternative rejetée — pour se souvenir du pourquoi, pas seulement du quoi. Voici les dix qui structurent le projet :

| # | Décision | Justification | Alternative rejetée |
|---|----------|---------------|---------------------|
| AD-1 | **Composition** (`Player { character, … }`) | pas d'héritage en Rust ; délégation explicite | trait `Character` + downcast |
| AD-2 | Quêtes par **IDs**, pas de `&Location` | pas de lifetimes envahissantes ; sérialisation simple | `Quest<'world>` (montré en exemple) |
| AD-3 | `InventoryItem` = **enum de trait objects** | dispatch clair, pas de downcast unsafe | `Box<dyn Item>` + `Any` |
| AD-4 | Combat : `&mut Player` passé par action | emprunts disjoints, zéro `RefCell` | `Rc<RefCell<Player>>` |
| AD-5 | I/O **générique** (`impl BufRead/Write`) | tests sans stdin/stdout | traits `IoDevice` maison |
| AD-6 | `thiserror` dans le cœur, `Result` maison | messages clairs, propagation `?` | `anyhow` partout |
| AD-7 | Pas d'ECS | complexité inutile pour 1 joueur / N ennemis | Bevy ECS |
| AD-8 | `serde` via **blueprints** | trait objects non sérialisables | serializers custom |
| AD-9 | **RNG injecté** (`Dice<R: Rng>`, `Game::new_seeded`) | tests déterministes sans variable globale | `rand::rng()` global |
| AD-10 | `lib.rs` + `main.rs` mince | tests d'intégration et doc tests importent `rust_tale::…` | tests dans `main.rs` uniquement |

> **À consulter** : plusieurs décisions répondent directement aux pièges du §12 (clone réflexe, `Rc<RefCell>`, abstractions prématurées) et à la FAQ (§15) : quêtes par IDs (AD-2), `thiserror` plutôt qu'`anyhow` (AD-6), `lib.rs` + `main.rs` (AD-10).

---

## 6. Spécifications des modules

> Cette section décrit l'API **publique** de chaque module et les choix d'implémentation, module par module. Les extraits de code ci-dessous sont la référence de conception ; le code final du dépôt en est la version commentée et testée. Pour chaque module, tu trouveras sa responsabilité, ses types publics, et les règles à respecter.
>
> **À consulter** : si un extrait produit une erreur de compilation ou paraît obscur, le §11 t'apprend à lire le message du compilateur, et le glossaire (§13) définit les termes employés.

### 6.1 `errors.rs`

**Responsabilité.** Ce fichier centralise toutes les erreurs du jeu : les erreurs spécifiques à chaque système (`CombatError`, `InventoryError`…), l'erreur agrégée `GameError` qui les englobe, et l'alias `Result<T>`.

```rust
//! Erreurs du jeu et alias `Result`.
use thiserror::Error;

/// Erreur agrégée du jeu — convertit automatiquement les erreurs internes.
#[derive(Debug, Error)]
pub enum GameError {
    #[error("combat : {0}")]
    Combat(#[from] CombatError),
    #[error("inventaire : {0}")]
    Inventory(#[from] InventoryError),
    #[error("quête : {0}")]
    Quest(#[from] QuestError),
    #[error("sauvegarde : {0}")]
    Save(#[from] SaveError),
    #[error("E/S : {0}")]
    Io(#[from] std::io::Error),
    #[error("json : {0}")]
    Serde(#[from] serde_json::Error),
}

/// Alias local : `Result<T>` = `Result<T, GameError>`.
/// WARNING: `Result<A, B>` (deux paramètres) ne doit pas être écrit dans un
/// module qui a importé cet alias ; utilise `std::result::Result<A, B>`.
pub type Result<T> = std::result::Result<T, GameError>;

#[derive(Debug, Error)]
pub enum CombatError {
    #[error("la cible est déjà morte")]
    TargetDead,
    #[error("l'attaquant ne peut pas agir")]
    AttackerIncapacitated,
    #[error("cible invalide")]
    InvalidTarget,
    #[error("action indisponible")]
    ActionUnavailable,
    #[error("objet inutilisable : {0}")]
    Item(#[from] InventoryError),
}

#[derive(Debug, Error)]
pub enum InventoryError {
    #[error("inventaire plein")]
    Full,
    #[error("index invalide")]
    InvalidIndex,
    #[error("cet objet n'est pas équipable")]
    NotEquippable,
    #[error("emplacement vide")]
    SlotEmpty,
    #[error("l'objet ne correspond pas à cet emplacement")]
    SlotMismatch,
    #[error("utilisation impossible : {0}")]
    Use(#[from] UseError),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum UseError {
    #[error("cet objet n'est pas consommable")]
    NotConsumable,
    #[error("effet inapplicable à cette cible")]
    InvalidTarget,
}

/// Erreur de saisie utilisateur (imprimée par la boucle, jamais fatale).
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseError {
    #[error("commande vide")]
    Empty,
    #[error("commande inconnue : {0}")]
    Unknown(String),
    #[error("argument manquant")]
    MissingArgument,
    #[error("argument invalide : {0}")]
    InvalidArgument(String),
}

#[derive(Debug, Error)]
pub enum QuestError {
    #[error("quête inconnue : id {0}")]
    Unknown(u32),
    #[error("quête déjà terminée")]
    AlreadyCompleted,
}

#[derive(Debug, Error)]
pub enum SaveError {
    #[error("version de sauvegarde non supportée : {0}")]
    UnsupportedVersion(u32),
    #[error("sauvegarde invalide : {0}")]
    InvalidData(String),
}
```

**Tests.** Trois familles de tests couvrent ce fichier : la conversion par `?` d'une erreur interne vers `GameError` (`InventoryError`, `SaveError`) et de `UseError` vers `InventoryError` ; l'exactitude des messages `Display` en français ; et le fait que `ParseError` n'appartient pas à `GameError` — la boucle de jeu l'affiche elle-même, sans la propager.

> **À consulter** : la FAQ (§15) justifie le choix de `thiserror` plutôt qu'`anyhow`, et le §12.5 rappelle pourquoi `unwrap()` reste hors du code de jeu.

### 6.2 `traits/entity.rs`

```rust
//! Contrat de base : toute entité vivante du jeu.

pub trait Entity {
    fn name(&self) -> &str;
    fn max_hp(&self) -> u32;
    fn current_hp(&self) -> u32;
    fn current_hp_mut(&mut self) -> &mut u32;

    fn is_alive(&self) -> bool {
        self.current_hp() > 0
    }

    fn take_damage(&mut self, amount: u32) {
        let hp = self.current_hp_mut();
        *hp = hp.saturating_sub(amount);
    }

    /// Soigne sans dépasser le maximum.
    ///
    /// ```
    /// # use rust_tale::traits::Entity;
    /// # struct Dummy { hp: u32, max_hp: u32 }
    /// # impl Entity for Dummy {
    /// #     fn name(&self) -> &str { "Dummy" }
    /// #     fn max_hp(&self) -> u32 { self.max_hp }
    /// #     fn current_hp(&self) -> u32 { self.hp }
    /// #     fn current_hp_mut(&mut self) -> &mut u32 { &mut self.hp }
    /// # }
    /// let mut d = Dummy { hp: 10, max_hp: 20 };
    /// d.take_damage(5);       // méthode par défaut du trait Entity
    /// assert_eq!(d.current_hp(), 5);
    /// d.heal(1_000);
    /// assert_eq!(d.current_hp(), 20);
    /// ```
    fn heal(&mut self, amount: u32) {
        let max = self.max_hp();          // emprunt partagé, terminé…
        let hp = self.current_hp_mut();   // …avant l'emprunt mutable
        *hp = hp.saturating_add(amount).min(max);
    }
}
```

**Points pédagogiques.** Ce trait illustre trois choses : les méthodes par défaut (`is_alive`, `take_damage`, `heal`), l'emprunt mutable (`&mut self`), et le séquencement des emprunts dans `heal` — l'emprunt partagé de `max_hp()` est terminé avant que l'emprunt mutable ne commence, ce que Rust appelle NLL (Non-Lexical Lifetimes : un emprunt meurt à sa dernière utilisation, pas à la fin du bloc).

### 6.3 `traits/combatant.rs`

```rust
//! Contrat des entités qui combattent.

use super::Entity;

pub trait Combatant: Entity {
    fn attack_power(&self) -> u32;
    fn defense(&self) -> u32;
    fn speed(&self) -> u32;
    fn crit_chance(&self) -> u32 { 5 }

    /// Dégâts déterministes (sans aléa) — testable unitairement.
    fn base_damage_against(&self, target: &dyn Combatant) -> u32 {
        self.attack_power()
            .saturating_sub(target.defense())
            .max(1)
    }
}

/// Résultat d'une attaque résolue (pour les logs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttackOutcome {
    pub damage: u32,
    pub crit: bool,
}
```

> **CONCEPT** : `&dyn Combatant` dans un paramètre de méthode **préserve l'object safety**. Une méthode générique `<T: Combatant>` rendrait `dyn Combatant` impossible.

### 6.4 `traits/item.rs`

```rust
//! Contrats des objets : base, consommables, équipables, + DTO de sauvegarde.

use std::fmt;
use std::ops::Add;

use super::Entity;
use crate::errors::UseError;

pub trait Item {
    fn name(&self) -> &str;
    fn description(&self) -> String;
    /// Convertit l'objet en données sérialisables (cf. §4.9).
    fn blueprint(&self) -> ItemBlueprint;
}

pub trait Consumable: Item {
    /// Consomme l'objet (ownership transféré).
    fn consume(self: Box<Self>, target: &mut dyn Entity)
        -> std::result::Result<ConsumeReport, UseError>;
}

pub trait Equippable: Item {
    fn slot(&self) -> EquipmentSlot;
    fn equip_bonus(&self) -> StatBonus;
    /// Message optionnel affiché par l'inventaire (vide = pas de message).
    fn on_equip(&self, _owner_name: &str) -> String { String::new() }
    fn on_unequip(&self, _owner_name: &str) -> String { String::new() }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum EquipmentSlot {
    MainHand,
    OffHand,
    Head,
    Chest,
    Feet,
    Amulet,
}

impl fmt::Display for EquipmentSlot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            EquipmentSlot::MainHand => "Main dominante",
            EquipmentSlot::OffHand => "Main secondaire",
            EquipmentSlot::Head => "Tête",
            EquipmentSlot::Chest => "Torse",
            EquipmentSlot::Feet => "Pieds",
            EquipmentSlot::Amulet => "Amulette",
        })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatBonus {
    pub attack: i32,
    pub defense: i32,
    pub max_hp: i32,
    pub speed: i32,
}

impl Add for StatBonus {
    type Output = StatBonus;

    fn add(self, other: StatBonus) -> StatBonus {
        StatBonus {
            attack: self.attack + other.attack,
            defense: self.defense + other.defense,
            max_hp: self.max_hp + other.max_hp,
            speed: self.speed + other.speed,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumeReport {
    pub message: String,
}

/// DTO des objets pour la sauvegarde (jamais de trait object sérialisé).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ItemBlueprint {
    Weapon { name: String, attack: u32, speed: u32 },
    Armor { name: String, defense: u32 },
    Amulet { name: String, attack: u32, defense: u32, max_hp: u32 },
    Consumable { name: String, heal: u32 },
    Quest { name: String, description: String },
}
```

**Pourquoi `on_equip(&self, owner_name: &str) -> String` et pas `&mut dyn Entity` ?** Parce que l'inventaire est **dans** le joueur : passer un `&mut player` pendant que `player.inventory` est emprunté créerait un conflit d'emprunt. Le nom en paramètre suffit pour les messages. Surtout, **les hooks ne doivent jamais imprimer eux-mêmes** : ils écriraient sur la vraie sortie standard et casseraient l'I/O injectée (décision AD-5). Ils retournent donc le texte, que `Inventory` ou `Game` affiche via `Write`. Une alternative existe — passer `&mut Character` au hook grâce à des emprunts disjoints de champs — mais elle complique l'appel pour un bénéfice limité : le nom suffit aux messages. Si le sujet t'intéresse, essaie-la en exercice (voir aussi §3.2).

**Où vit `ItemBlueprint` ?** Il est défini ici, à côté d'`EquipmentSlot` et `StatBonus` (les DTO sont des types simples), et instancié dans `items/mod.rs`, qui connaît les types concrets `Weapon`, `Armor` et autres. `traits` et `items` se référencent donc mutuellement à l'intérieur du crate : c'est légal en Rust (voir §5.2).

### 6.5 `traits/dynamic.rs`

```rust
//! Alias lisibles pour les trait objects du jeu.

pub type BoxedEquippable = Box<dyn super::Equippable>;
pub type BoxedConsumable = Box<dyn super::Consumable>;

// Exemple d'utilisation dans une collection hétérogène :
// let slots: BTreeMap<EquipmentSlot, BoxedEquippable> = BTreeMap::new();
```

> **Note** : un alias de type ne change rien à l'object safety ; `BoxedEquippable` est exactement `Box<dyn Equippable>`.

### 6.6 `items/`

```rust
// items/mod.rs
//! Objets concrets et conteneur polymorphe de l'inventaire.

mod amulet;
mod armor;
mod consumable;
mod quest_item;
mod weapon;

pub use self::amulet::Amulet;
pub use self::armor::Armor;
pub use self::consumable::Potion;
pub use self::quest_item::QuestItem;
pub use self::weapon::Weapon;

use crate::traits::{BoxedConsumable, BoxedEquippable, Item, ItemBlueprint};

/// Noms canoniques des objets comparés par le jeu (objectifs, verrou, butin).
pub const POTION_NAME: &str = "Potion de soin";
pub const MOON_HERB_NAME: &str = "Herbe de lune";
pub const CRYPT_KEY_NAME: &str = "Clé de la crypte";

/// Tout ce qui peut se trouver dans l'inventaire.
/// CONCEPT: enum de trait objects — variantes fermées, dispatch dynamique
/// à l'intérieur de chaque variante.
/// (Pas de `Clone`/`Debug` : les trait objects ne les implémentent pas ;
/// c'est la sauvegarde par `ItemBlueprint` qui fournit le DTO.)
pub enum InventoryItem {
    Equippable(BoxedEquippable),
    Consumable(BoxedConsumable),
    Quest(QuestItem),
}

impl Item for InventoryItem {
    fn name(&self) -> &str {
        match self {
            InventoryItem::Equippable(e) => e.name(),
            InventoryItem::Consumable(c) => c.name(),
            InventoryItem::Quest(q) => q.name(),
        }
    }

    fn description(&self) -> String {
        match self {
            InventoryItem::Equippable(e) => e.description(),
            InventoryItem::Consumable(c) => c.description(),
            InventoryItem::Quest(q) => q.description(),
        }
    }

    fn blueprint(&self) -> ItemBlueprint {
        match self {
            InventoryItem::Equippable(e) => e.blueprint(),
            InventoryItem::Consumable(c) => c.blueprint(),
            InventoryItem::Quest(q) => q.blueprint(),
        }
    }
}

impl ItemBlueprint {
    /// Reconstruit l'objet runtime depuis les données sauvegardées.
    pub fn instantiate(&self) -> InventoryItem {
        match self {
            ItemBlueprint::Weapon { name, attack, speed } => {
                InventoryItem::Equippable(Box::new(Weapon::with_bonus(name.clone(), *attack, *speed)))
            }
            ItemBlueprint::Armor { name, defense } => {
                InventoryItem::Equippable(Box::new(Armor::new(name.clone(), *defense)))
            }
            ItemBlueprint::Amulet { name, attack, defense, max_hp } => {
                InventoryItem::Equippable(Box::new(Amulet::new(
                    name.clone(), *attack, *defense, *max_hp,
                )))
            }
            ItemBlueprint::Consumable { name, heal } => {
                InventoryItem::Consumable(Box::new(Potion::new(name.clone(), *heal)))
            }
            ItemBlueprint::Quest { name, description } => {
                InventoryItem::Quest(QuestItem::new(name.clone(), description.clone()))
            }
        }
    }
}
```

```rust
// items/weapon.rs
//! Arme équipable (slot MainHand).

use crate::traits::{Equippable, EquipmentSlot, Item, ItemBlueprint, StatBonus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Weapon {
    name: String,
    attack: u32,
    speed: u32,
    description: String,
}

impl Weapon {
    pub fn new(name: impl Into<String>, attack: u32) -> Self {
        Self::with_bonus(name, attack, 0)
    }

    /// Construit une arme avec un bonus de vitesse (ex. Arc court : +2 VIT).
    pub fn with_bonus(name: impl Into<String>, attack: u32, speed: u32) -> Self {
        let name = name.into();
        let description = if speed > 0 {
            format!("{name} (+{attack} ATQ, +{speed} VIT)")
        } else {
            format!("{name} (+{attack} ATQ)")
        };
        Self { description, name, attack, speed }
    }
}

impl Item for Weapon {
    fn name(&self) -> &str { &self.name }
    fn description(&self) -> String { self.description.clone() }
    fn blueprint(&self) -> ItemBlueprint {
        ItemBlueprint::Weapon {
            name: self.name.clone(),
            attack: self.attack,
            speed: self.speed,
        }
    }
}

impl Equippable for Weapon {
    fn slot(&self) -> EquipmentSlot { EquipmentSlot::MainHand }

    fn equip_bonus(&self) -> StatBonus {
        StatBonus {
            attack: self.attack as i32,
            speed: self.speed as i32,
            ..Default::default()
        }
    }

    fn on_equip(&self, owner_name: &str) -> String {
        format!("⚔️ {owner_name} équipe {}.", self.name)
    }
}
```

**Autres fichiers.** `armor.rs`, `amulet.rs`, `consumable.rs` et `quest_item.rs` suivent le même patron, en-têtes `//!` et commentaires inclus. Tous les types concrets dérivent `#[derive(Debug, Clone, PartialEq, Eq)]` — c'est ce qui rend `potion.clone()` valide dans l'exemple de §3.1 :

- `armor.rs` (`//! Armure équipable (slot Chest).`) : `Armor { name, defense, description }`, `Armor::new(name, defense)`, `slot() = EquipmentSlot::Chest`, bonus `{ defense, ..Default::default() }`, blueprint `ItemBlueprint::Armor`.
- `amulet.rs` (`//! Amulette équipable (slot Amulet).`) : `Amulet { name, attack, defense, max_hp, description }`, `Amulet::new(name, attack, defense, max_hp)`, `slot() = EquipmentSlot::Amulet`, bonus `{ attack, defense, max_hp, ..Default::default() }`, blueprint `ItemBlueprint::Amulet`.
- `consumable.rs` (`//! Potions et consommables.`) : `Potion { name, heal, description }`, `Potion::new(name, heal)`, blueprint `ItemBlueprint::Consumable { name, heal }`. `impl Consumable for Potion` :
  ```rust
  fn consume(self: Box<Self>, target: &mut dyn Entity)
      -> std::result::Result<ConsumeReport, UseError> {
      let message = format!("{} rend {} PV.", self.name, self.heal);
      target.heal(self.heal);
      Ok(ConsumeReport { message })
  }
  ```
  (Un nom comme « Herbe de lune » est simplement une `Potion::new(MOON_HERB_NAME, 10)`.)
- `quest_item.rs` (`//! Objet de quête non consommable.`) : `QuestItem { name, description }`, `QuestItem::new(name, description)`, impl `Item` (nom, description, blueprint `Quest`) — pas de trait `Consumable`/`Equippable`.

**Point d'attention.** Le trait `Item` exige `blueprint(&self) -> ItemBlueprint` : chaque type concret fournit son variant, et `InventoryItem` délègue. C'est ce qui rend possible `SaveData` sans `Any` ni downcast (voir §3.9 et §4.9).

> **À consulter** : les noms canoniques (`POTION_NAME`, `MOON_HERB_NAME`, `CRYPT_KEY_NAME`) sont la réponse du projet au piège des types « stringly-typed » (§12.3), avec la nuance assumée qui y est détaillée.

### 6.7 `game/entity.rs`

```rust
//! Personnages : données partagées (`Character`) + compositions.

use std::fmt;

use crate::errors::{InventoryError, UseError};
use crate::game::inventory::{Inventory, MAX_INVENTORY_CAPACITY};
use crate::items::{InventoryItem, Potion, Weapon, POTION_NAME};
use crate::traits::{Combatant, Entity, EquipmentSlot};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Character {
    pub name: String,
    pub hp: u32,
    pub max_hp: u32,
    pub attack: u32,
    pub defense: u32,
    pub speed: u32,
}

impl Character {
    /// `hp` démarre au maximum (`max_hp`).
    pub fn new(
        name: impl Into<String>,
        max_hp: u32,
        attack: u32,
        defense: u32,
        speed: u32,
    ) -> Self {
        Self { name: name.into(), hp: max_hp, max_hp, attack, defense, speed }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CharacterClass { Warrior, Mage, Rogue }

impl CharacterClass {
    /// (PV max, attaque, défense, vitesse) de départ — table §4.2.
    pub fn base_stats(self) -> (u32, u32, u32, u32) {
        match self {
            CharacterClass::Warrior => (120, 14, 8, 8),
            CharacterClass::Mage => (80, 8, 4, 10),
            CharacterClass::Rogue => (95, 11, 6, 14),
        }
    }

    /// Gains par niveau (PV max, attaque, défense, vitesse) — table §4.3.
    pub fn level_gains(self) -> (u32, u32, u32, u32) {
        match self {
            CharacterClass::Warrior => (12, 2, 1, 0),
            CharacterClass::Mage => (6, 2, 0, 1),
            CharacterClass::Rogue => (8, 1, 0, 2),
        }
    }
}

impl fmt::Display for CharacterClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            CharacterClass::Warrior => "Guerrier",
            CharacterClass::Mage => "Mage",
            CharacterClass::Rogue => "Voleur",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnemyKind { Goblin, Wolf, Skeleton, Bandit, Ogre, Dragon }

impl fmt::Display for EnemyKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            EnemyKind::Goblin => "Gobelin",
            EnemyKind::Wolf => "Loup",
            EnemyKind::Skeleton => "Squelette",
            EnemyKind::Bandit => "Bandit",
            EnemyKind::Ogre => "Ogre",
            EnemyKind::Dragon => "Dragon de cendre",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct NpcId(pub u32);

pub struct Player {
    pub character: Character,
    pub class: CharacterClass,
    pub level: u32,
    /// Progression dans le niveau courant (toujours < xp_to_next_level()).
    pub xp: u32,
    pub inventory: Inventory,
    /// 0 = spéciale disponible ; remis à 3 après usage, décrémenté en fin de round.
    pub special_cooldown: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enemy {
    pub character: Character,
    pub kind: EnemyKind,
    pub xp_reward: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Npc {
    pub id: NpcId,
    pub name: String,
    pub dialogue: Vec<String>,
}

impl Enemy {
    /// Construit un ennemi avec les stats fixes de la table §4.8.
    pub fn new(kind: EnemyKind) -> Self {
        let (name, max_hp, attack, defense, speed, xp_reward) = match kind {
            EnemyKind::Goblin => ("Gobelin", 30, 6, 2, 9, 20),
            EnemyKind::Wolf => ("Loup", 25, 8, 1, 13, 18),
            EnemyKind::Skeleton => ("Squelette", 45, 9, 5, 7, 35),
            EnemyKind::Bandit => ("Bandit", 55, 11, 4, 11, 40),
            EnemyKind::Ogre => ("Ogre", 90, 15, 7, 6, 70),
            EnemyKind::Dragon => ("Dragon de cendre", 200, 20, 10, 10, 250),
        };
        Self {
            character: Character::new(name, max_hp, attack, defense, speed),
            kind,
            xp_reward,
        }
    }
}

impl Npc {
    pub fn new(id: NpcId, name: impl Into<String>, dialogue: Vec<String>) -> Self {
        Self { id, name: name.into(), dialogue }
    }
}

impl Player {
    /// Crée un joueur niveau 1 avec le sac de départ :
    /// Épée rouillée (non équipée) + 2 Potions de soin (cf. §4.5).
    pub fn new(name: impl Into<String>, class: CharacterClass) -> Self {
        let (max_hp, attack, defense, speed) = class.base_stats();
        let mut inventory = Inventory::new(MAX_INVENTORY_CAPACITY);
        // Invariants : sac vide et capacité 12 → ces ajouts ne peuvent échouer.
        inventory
            .add(InventoryItem::Equippable(Box::new(Weapon::new("Épée rouillée", 5))))
            .expect("invariant : inventaire initial vide");
        for _ in 0..2 {
            inventory
                .add(InventoryItem::Consumable(Box::new(Potion::new(POTION_NAME, 30))))
                .expect("invariant : capacité initiale suffisante");
        }
        Self {
            character: Character::new(name, max_hp, attack, defense, speed),
            class,
            level: 1,
            xp: 0,
            inventory,
            special_cooldown: 0,
        }
    }

    /// Équipe l'objet `index` en passant par des emprunts disjoints de champs,
    /// puis borne les PV courants aux PV max effectifs (bonus d'amulette).
    pub fn equip_item(&mut self, index: usize) -> Result<String, InventoryError> {
        let message = {
            let Player { character, inventory, .. } = self;
            inventory.equip(index, &character.name)?
        };
        self.character.hp = self.character.hp.min(self.max_hp());
        Ok(message)
    }

    /// Déséquipe un slot et borne les PV courants aux PV max effectifs.
    pub fn unequip_slot(&mut self, slot: EquipmentSlot) -> Result<String, InventoryError> {
        let message = {
            let Player { character, inventory, .. } = self;
            inventory.unequip(slot, &character.name)?
        };
        self.character.hp = self.character.hp.min(self.max_hp());
        Ok(message)
    }

    /// Utilise (consomme) un consommable du sac sur le joueur lui-même.
    /// On valide le type AVANT de retirer l'objet (pas de réordonnancement en
    /// cas d'erreur), puis l'emprunt de `inventory` est terminé avant de passer
    /// `&mut self` comme cible (`&mut dyn Entity`).
    pub fn use_item(&mut self, index: usize) -> Result<String, InventoryError> {
        match self.inventory.items().get(index) {
            Some(InventoryItem::Consumable(_)) => {}
            Some(_) => return Err(UseError::NotConsumable.into()),
            None => return Err(InventoryError::InvalidIndex),
        }
        let item = self.inventory.remove(index)?;
        match item {
            InventoryItem::Consumable(c) => {
                let report = c.consume(&mut *self)?;
                Ok(report.message)
            }
            _ => unreachable!("invariant : type consommable vérifié avant retrait"),
        }
    }

    pub fn xp_to_next_level(&self) -> u32 { 100 * self.level }

    /// Ajoute de l'XP ; retourne les niveaux gagnés (pour les messages).
    pub fn gain_xp(&mut self, amount: u32) -> u32 {
        self.xp = self.xp.saturating_add(amount);
        let mut levels = 0;
        while self.xp >= self.xp_to_next_level() {
            self.xp -= self.xp_to_next_level();
            self.level += 1;
            levels += 1;
            self.apply_level_up();
        }
        levels
    }

    fn apply_level_up(&mut self) {
        let (hp, atk, def, spd) = self.class.level_gains();
        self.character.max_hp += hp;
        self.character.attack += atk;
        self.character.defense += def;
        self.character.speed += spd;
        self.character.hp = self.max_hp(); // soins complets, bonus d'équipement inclus
    }

    /// Remet le cooldown de spéciale à zéro au début d'un combat.
    pub fn reset_special_cooldown(&mut self) {
        self.special_cooldown = 0;
    }
}

impl Entity for Player {
    fn name(&self) -> &str { &self.character.name }

    fn max_hp(&self) -> u32 {
        let bonus = self.inventory.total_bonus();
        (self.character.max_hp as i32 + bonus.max_hp).max(1) as u32
    }

    fn current_hp(&self) -> u32 { self.character.hp }
    fn current_hp_mut(&mut self) -> &mut u32 { &mut self.character.hp }
}

impl Combatant for Player {
    fn attack_power(&self) -> u32 {
        let bonus = self.inventory.total_bonus();
        (self.character.attack as i32 + bonus.attack).max(1) as u32
    }

    fn defense(&self) -> u32 {
        let bonus = self.inventory.total_bonus();
        (self.character.defense as i32 + bonus.defense).max(0) as u32
    }

    fn speed(&self) -> u32 {
        let bonus = self.inventory.total_bonus();
        (self.character.speed as i32 + bonus.speed).max(0) as u32
    }

    fn crit_chance(&self) -> u32 {
        if self.class == CharacterClass::Rogue { 20 } else { 5 }
    }
}

impl Entity for Enemy {
    fn name(&self) -> &str { &self.character.name }
    fn max_hp(&self) -> u32 { self.character.max_hp }
    fn current_hp(&self) -> u32 { self.character.hp }
    fn current_hp_mut(&mut self) -> &mut u32 { &mut self.character.hp }
}

impl Combatant for Enemy {
    fn attack_power(&self) -> u32 { self.character.attack }
    fn defense(&self) -> u32 { self.character.defense }
    fn speed(&self) -> u32 { self.character.speed }
    // crit_chance() par défaut : 5 %
}
```

**Points clés** :
- `Character::new` prend `max_hp` en second paramètre : dans le code, les valeurs de départ ne sont écrites qu'à deux endroits — `CharacterClass::base_stats` (table §4.2) et `Enemy::new` (table §4.8) — et les gains de niveau dans `CharacterClass::level_gains` (table §4.3).
- `Enemy` implémente `Entity` et `Combatant` par délégation, comme `Player` ; `Npc` n'a pas de PV et n'implémente pas `Entity`.
- Les stats **effectives** du joueur incluent `inventory.total_bonus()` : attaque, défense, **vitesse** et **PV max** (`Entity::max_hp`). Les changements d'équipement passent par `Player::equip_item` / `Player::unequip_slot` pour reborner `hp`.
- `xp` stocke le reste dans le niveau courant (voir §4.3), et `gain_xp` utilise `saturating_add` pour ne jamais déborder.
- `Player::use_item` résout le conflit d'emprunt « inventaire dans le joueur » en retirant l'objet avant d'appliquer son effet ; `Inventory` n'a donc pas besoin de méthode `consume`.

### 6.8 `game/inventory.rs`

```rust
//! Sac et emplacements d'équipement.

use std::collections::BTreeMap;

use crate::errors::InventoryError;
use crate::items::InventoryItem;
use crate::traits::{BoxedEquippable, EquipmentSlot, Equippable, Item, StatBonus};

pub const MAX_INVENTORY_CAPACITY: usize = 12;

pub struct Inventory {
    items: Vec<InventoryItem>,
    /// `BTreeMap` plutôt que `HashMap` : ordre déterministe (sauvegarde, tests, affichage).
    equipped: BTreeMap<EquipmentSlot, BoxedEquippable>,
    capacity: usize,
}

impl Inventory {
    pub fn new(capacity: usize) -> Self {
        Self { items: Vec::new(), equipped: BTreeMap::new(), capacity }
    }

    /// Reconstruit un inventaire depuis une sauvegarde, sans rejouer les hooks.
    /// Vérifie la capacité et la cohérence objet équipé / emplacement.
    pub fn restore(
        items: Vec<InventoryItem>,
        equipped: BTreeMap<EquipmentSlot, BoxedEquippable>,
    ) -> Result<Self, InventoryError> {
        if items.len() > MAX_INVENTORY_CAPACITY {
            return Err(InventoryError::Full);
        }
        for (slot, item) in &equipped {
            if item.slot() != *slot {
                return Err(InventoryError::SlotMismatch);
            }
        }
        Ok(Self { items, equipped, capacity: MAX_INVENTORY_CAPACITY })
    }

    pub fn add(&mut self, item: InventoryItem) -> Result<(), InventoryError> {
        if self.items.len() >= self.capacity {
            return Err(InventoryError::Full);
        }
        self.items.push(item);
        Ok(())
    }

    pub fn remove(&mut self, index: usize) -> Result<InventoryItem, InventoryError> {
        if index >= self.items.len() {
            return Err(InventoryError::InvalidIndex);
        }
        Ok(self.items.remove(index))
    }

    pub fn items(&self) -> &[InventoryItem] { &self.items }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    pub fn equipped(&self) -> &BTreeMap<EquipmentSlot, BoxedEquippable> { &self.equipped }

    /// Équipe l'objet `index` ; l'ancien du slot retourne au sac.
    /// `owner_name` sert aux messages des hooks.
    pub fn equip(&mut self, index: usize, owner_name: &str) -> Result<String, InventoryError> {
        match self.items.get(index) {
            None => return Err(InventoryError::InvalidIndex),
            Some(InventoryItem::Equippable(_)) => {}
            Some(_) => return Err(InventoryError::NotEquippable),
        }
        let item = self.remove(index)?;
        let new_item = match item {
            InventoryItem::Equippable(e) => e,
            _ => unreachable!("invariant : type équipable vérifié avant retrait"),
        };

        let slot = new_item.slot();
        let mut message = String::new();

        if let Some(old) = self.equipped.remove(&slot) {
            // Copier le nom AVANT le move de `old` dans InventoryItem (sinon E0382).
            let old_name = old.name().to_string();
            let hook_message = old.on_unequip(owner_name);
            if !hook_message.is_empty() {
                message.push_str(&hook_message);
                message.push(' ');
            }
            // Le retrait de `new_item` a libéré une place : l'ajout ne peut échouer.
            self.add(InventoryItem::Equippable(old))
                .expect("invariant : place libérée par le retrait");
            message.push_str(&format!("{old_name} déséquipé. "));
        }

        let hook_message = new_item.on_equip(owner_name);
        if !hook_message.is_empty() {
            message.push_str(&hook_message);
            message.push(' ');
        }
        message.push_str(&format!("{} équipé.", new_item.name()));
        self.equipped.insert(slot, new_item);
        Ok(message)
    }

    /// Déséquipe un slot ; l'objet retourne au sac.
    /// Vérifie l'existence du slot puis la capacité AVANT de retirer l'objet
    /// (sinon perte silencieuse).
    pub fn unequip(&mut self, slot: EquipmentSlot, owner_name: &str)
        -> Result<String, InventoryError>
    {
        if !self.equipped.contains_key(&slot) {
            return Err(InventoryError::SlotEmpty);
        }
        if self.items.len() >= self.capacity {
            return Err(InventoryError::Full);
        }
        let old = self
            .equipped
            .remove(&slot)
            .ok_or(InventoryError::SlotEmpty)?;
        let old_name = old.name().to_string();
        let hook_message = old.on_unequip(owner_name);
        self.items.push(InventoryItem::Equippable(old));
        let mut message = String::new();
        if !hook_message.is_empty() {
            message.push_str(&hook_message);
            message.push(' ');
        }
        message.push_str(&format!("{old_name} déséquipé."));
        Ok(message)
    }

    /// Somme des bonus de tous les objets équipés.
    pub fn total_bonus(&self) -> StatBonus {
        self.equipped
            .values()
            .map(|equippable| equippable.equip_bonus())
            .fold(StatBonus::default(), |total, bonus| total + bonus)
    }

    /// Nombre d'objets NON équipés (dans le sac) portant ce nom.
    /// Sert p. ex. à vérifier la présence de la Clé de la crypte.
    pub fn count_named(&self, name: &str) -> usize {
        self.items.iter().filter(|item| item.name() == name).count()
    }
}
```

**Notes** :
- L'équipement utilise `BTreeMap` plutôt que `HashMap` : les itérations et la sérialisation JSON sont déterministes (voir §9.6).
- `equip` et `unequip` n'appellent jamais `println!` : les hooks retournent un message, et l'affichage est fait par `Game` via `Write`.
- Il n'existe pas de méthode `Inventory::consume` : la consommation vit dans `Player::use_item` (§6.7), pour éviter d'emprunter `player.inventory` et `player` en même temps.
- Le test « inventaire plein → `InventoryError::Full` » se justifie dès la Phase 2, même s'il ne devient critique qu'avec le butin de la Phase 3.

### 6.9 `game/combat.rs`

> **Note de lecture** : dans cette section, le corps de `play_round` est volontairement laissé en squelette — son commentaire détaille les sept étapes de l'algorithme (règles §4.4), que la Phase 3 (§8) implémente. Le reste du module (`Combat::new`, `enemies_act`, `resolve_attack`, `special_damage`) est montré tel quel, et le code final du dépôt contient l'implémentation complète.

```rust
//! Combat tour par tour.

use rand::Rng;

use crate::errors::CombatError;
use crate::game::entity::{CharacterClass, Enemy, Player};
use crate::systems::dice::Dice;
use crate::traits::{AttackOutcome, Combatant, Entity};

pub struct Combat {
    enemies: Vec<Enemy>,
    /// Numéro du round courant (0 avant le premier round).
    round: u32,
    /// Vrai si le joueur a gagné l'initiative (≥ tous les ennemis).
    player_first: bool,
    state: CombatState,
    log: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombatState { Ongoing, Victory, Defeat, Fled }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombatAction { Attack(usize), Special, UseItem(usize), Flee }

impl Combat {
    /// Jet d'initiative avec le RNG injecté : d20 + vitesse pour le joueur
    /// et pour chaque ennemi. Le joueur agit en premier si son score est
    /// ≥ celui du meilleur ennemi ; sinon les ennemis agissent avant lui
    /// lors du premier round (géré par `play_round`).
    pub fn new<R: Rng>(enemies: Vec<Enemy>, player: &Player, dice: &mut Dice<R>) -> Self {
        let player_initiative = dice.d20() + player.speed();
        let best_enemy_initiative = enemies
            .iter()
            .map(|enemy| dice.d20() + enemy.speed())
            .max()
            .unwrap_or(0);
        Self {
            enemies,
            round: 0,
            player_first: player_initiative >= best_enemy_initiative,
            state: CombatState::Ongoing,
            log: Vec::new(),
        }
    }

    /// Joue un round complet : (ennemis si initiative adverse au round 1),
    /// action du joueur, puis tours des ennemis vivants, puis fin de round.
    /// Retourne les messages du round. Les erreurs de ciblage/action ne
    /// consomment pas le tour : elles sont retournées avant toute mutation.
    pub fn play_round<R: Rng>(
        &mut self,
        player: &mut Player,
        action: CombatAction,
        dice: &mut Dice<R>,
    ) -> std::result::Result<Vec<String>, CombatError> {
        // Détail d'implémentation (cf. règles §4.4) :
        // 1. état : si self.state != Ongoing → Err(ActionUnavailable) ;
        //    si !player.is_alive() → Err(AttackerIncapacitated).
        // 2. validation AVANT toute mutation :
        //    - Attack(i) : i < enemies.len() (sinon InvalidTarget) et cible vivante
        //      (sinon TargetDead) ;
        //    - Special : special_cooldown == 0 (sinon ActionUnavailable) et au moins
        //      un ennemi vivant (cible = premier vivant) ;
        //    - UseItem(i) : i valide et InventoryItem::Consumable (sinon CombatError::Item) ;
        //    - Flee : toujours valide.
        // 3. initiative au round 1 : si round == 0 && !player_first, appeler
        //    enemies_act(dice) avant l'action ; si le joueur meurt, state = Defeat,
        //    pousser le log et retourner sans exécuter l'action.
        // 4. si state == Ongoing, exécuter l'action validée :
        //    - Attack(i) : resolve_attack(dice, &*player, &mut self.enemies[i]) ;
        //    - Special : cible = premier ennemi vivant ; damage = special_damage(player, cible),
        //      cible.take_damage(damage), player.special_cooldown = 3 ;
        //    - UseItem(i) : player.use_item(i)? (InventoryError → CombatError::Item) ;
        //    - Flee : jet dice.percent(clamp(40 + player.speed() − vitesse_ennemi_max, 10, 90)),
        //      vitesse_ennemi_max = vitesse max parmi les ennemis vivants ;
        //      succès → state = Fled (aucune riposte ce round), sinon log d'échec.
        // 5. si state == Ongoing, appeler enemies_act(dice) ; si le joueur meurt,
        //    les ennemis restants n'agissent pas.
        // 6. fin de round : round += 1 ; décrémenter special_cooldown s'il est > 0 ;
        //    si state == Ongoing : tous les ennemis morts → Victory ; joueur mort → Defeat.
        // 7. ajouter les messages à self.log et les retourner.
        let _ = (player, action, dice);
        Ok(Vec::new()) // squelette : implémentation en Phase 3
    }

    /// Tours des ennemis vivants, par vitesse décroissante (ordre du Vec à égalité).
    /// Chaque ennemi vivant attaque le joueur ; on s'arrête s'il meurt.
    fn enemies_act<R: Rng>(&mut self, player: &mut Player, dice: &mut Dice<R>) -> Vec<String> {
        let mut messages = Vec::new();
        let mut order: Vec<usize> = (0..self.enemies.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(self.enemies[i].speed()));
        for index in order {
            let enemy = &mut self.enemies[index];
            if !enemy.is_alive() || !player.is_alive() {
                continue;
            }
            let outcome = resolve_attack(dice, &*enemy, player);
            messages.push(format!(
                "{} attaque : {} dégâts{}.",
                enemy.name(),
                outcome.damage,
                if outcome.crit { " (critique)" } else { "" }
            ));
        }
        messages
    }

    pub fn state(&self) -> CombatState { self.state }
    pub fn enemies(&self) -> &[Enemy] { &self.enemies }
    pub fn log(&self) -> &[String] { &self.log }

    /// XP des ennemis vaincus (à n'utiliser qu'en cas de Victory).
    pub fn total_xp(&self) -> u32 {
        self.enemies
            .iter()
            .filter(|enemy| !enemy.is_alive())
            .map(|enemy| enemy.xp_reward)
            .sum()
    }
}

/// Résout une attaque de base avec aléa (critique), hors trait `Combatant`.
fn resolve_attack<R: Rng>(
    dice: &mut Dice<R>,
    attacker: &dyn Combatant,
    defender: &mut dyn Combatant,
) -> AttackOutcome {
    let crit = dice.percent(attacker.crit_chance());
    let base = attacker.base_damage_against(defender);
    let damage = if crit { base.saturating_mul(2) } else { base };
    defender.take_damage(damage);
    AttackOutcome { damage, crit }
}

/// Dégâts de la spéciale de classe (sans jet de critique, cf. table §4.4).
/// La cible est le premier ennemi vivant (cf. `play_round`).
fn special_damage(player: &Player, target: &Enemy) -> u32 {
    match player.class {
        CharacterClass::Warrior | CharacterClass::Rogue => {
            player.base_damage_against(target).saturating_mul(2)
        }
        CharacterClass::Mage => player.attack_power().max(1), // ignore la défense
    }
}
```

**Points clés** :
- **RNG injecté** : `Dice<R>` est passé à `Combat::new`, `play_round` et `enemies_act` ; pas de `rand::rng()` global, et les tests utilisent `Dice::new(StdRng::seed_from_u64(42))`.
- **Initiatives** : `player_first` est utilisé au round 1 pour décider qui agit en premier.
- **Spéciales** : formules explicites dans `special_damage` ; cooldown initialisé à 0 par `Game::maybe_start_combat` (`Player::reset_special_cooldown`), mis à 3 à l'usage, décrémenté en fin de round.
- **Ciblage** : index 0-based dans `self.enemies`, morts compris (viser un mort donne `TargetDead`), bornes vérifiées avant toute mutation. `UseItem(i)` désigne l'index 0-based du sac.
- **Borrows** : `enemy = &mut self.enemies[index]` et `player: &mut Player` sont deux valeurs distinctes ; `resolve_attack(dice, enemy, player)` emprunte `enemy` comme `&dyn Combatant` et `player` comme `&mut dyn Combatant` sans conflit (champs/paramètres distincts).
- `play_round` est laissé en squelette dans la spec : la Phase 3 l'implémente en suivant les 7 étapes documentées.

### 6.10 `game/quest.rs`

```rust
//! Quêtes, objectifs et progression par événements.

use crate::errors::QuestError;
use crate::game::entity::{EnemyKind, NpcId};
use crate::game::world::LocationId;
use crate::items::MOON_HERB_NAME;
use crate::traits::ItemBlueprint;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct QuestId(pub u32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quest {
    pub id: QuestId,
    pub title: String,
    pub description: String,
    pub objectives: Vec<Objective>,
    pub state: QuestState,
    pub rewards: QuestRewards,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum QuestState {
    NotStarted,
    InProgress,
    Completed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestRewards {
    pub xp: u32,
    pub items: Vec<ItemBlueprint>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Objective {
    pub description: String,
    pub target: ObjectiveTarget,
    pub completed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObjectiveTarget {
    Kill { kind: EnemyKind, required: u32, current: u32 },
    Collect { item_name: String, required: u32, current: u32 },
    Visit { location: LocationId },
    TalkTo { npc: NpcId },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameEvent {
    EnemyKilled(EnemyKind),
    ItemGained(String),
    LocationVisited(LocationId),
    NpcTalked(NpcId),
}

/// Résultat d'un `notify` : messages à afficher + récompenses à appliquer
/// pour les quêtes qui viennent de passer à `Completed`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct QuestUpdate {
    pub messages: Vec<String>,
    pub rewards: Vec<QuestRewards>,
}

pub struct QuestLog { quests: Vec<Quest> }

impl QuestLog {
    pub fn new() -> Self { Self { quests: Vec::new() } }

    /// Remplace le journal par des quêtes restaurées depuis une sauvegarde
    /// (préserve `state` et les objectifs ; ne repasse pas par `start`).
    pub fn from_quests(quests: Vec<Quest>) -> Self {
        Self { quests }
    }

    pub fn all(&self) -> &[Quest] { &self.quests }

    /// Ajoute une quête (état `InProgress`). Si elle existe déjà :
    /// `Ok(())` si elle est encore active, `Err(AlreadyCompleted)` si terminée.
    pub fn start(&mut self, mut quest: Quest) -> Result<(), QuestError> {
        if let Some(existing) = self.quests.iter().find(|q| q.id == quest.id) {
            if existing.state == QuestState::Completed {
                return Err(QuestError::AlreadyCompleted);
            }
            return Ok(());
        }
        quest.state = QuestState::InProgress;
        self.quests.push(quest);
        Ok(())
    }

    pub fn find(&self, id: QuestId) -> Result<&Quest, QuestError> {
        self.quests
            .iter()
            .find(|quest| quest.id == id)
            .ok_or(QuestError::Unknown(id.0))
    }

    pub fn active(&self) -> impl Iterator<Item = &Quest> {
        self.quests.iter().filter(|q| q.state == QuestState::InProgress)
    }

    pub fn completed_count(&self) -> usize {
        self.quests.iter().filter(|q| q.state == QuestState::Completed).count()
    }

    /// Applique un événement à toutes les quêtes actives.
    pub fn notify(&mut self, event: &GameEvent) -> QuestUpdate {
        let mut update = QuestUpdate::default();
        for quest in &mut self.quests {
            if quest.state != QuestState::InProgress {
                continue;
            }
            let mut touched = false;
            for objective in &mut quest.objectives {
                if objective.apply(event) {
                    touched = true;
                    update.messages.push(format!(
                        "{} — {} (objectif {})",
                        quest.title,
                        objective.description,
                        if objective.completed { "terminé" } else { "en cours" }
                    ));
                }
            }
            let all_done = !quest.objectives.is_empty()
                && quest.objectives.iter().all(|objective| objective.completed);
            if touched && all_done {
                quest.state = QuestState::Completed;
                update.messages.push(format!("Quête terminée : {}", quest.title));
                update.rewards.push(quest.rewards.clone());
            }
        }
        update
    }
}

impl Default for QuestLog {
    fn default() -> Self { Self::new() }
}

impl Quest {
    /// « La Lame de l'Aube » (id 1).
    pub fn main_quest() -> Self {
        Self {
            id: QuestId(1),
            title: "La Lame de l'Aube".into(),
            description: "L'Ancien craint que les ténèbres du Donjon ne se répandent.".into(),
            objectives: vec![
                Objective {
                    description: "Parler à l'Ancien du village".into(),
                    target: ObjectiveTarget::TalkTo { npc: NpcId(1) },
                    completed: false,
                },
                Objective {
                    description: "Récolter 3 Herbes de lune".into(),
                    target: ObjectiveTarget::Collect {
                        item_name: MOON_HERB_NAME.into(),
                        required: 3,
                        current: 0,
                    },
                    completed: false,
                },
                Objective {
                    description: "Vaincre le Dragon de cendre".into(),
                    target: ObjectiveTarget::Kill {
                        kind: EnemyKind::Dragon,
                        required: 1,
                        current: 0,
                    },
                    completed: false,
                },
            ],
            state: QuestState::NotStarted,
            rewards: QuestRewards {
                xp: 250,
                items: vec![ItemBlueprint::Weapon {
                    name: "Lame de l'Aube".into(),
                    attack: 18,
                    speed: 0,
                }],
            },
        }
    }

    /// « Nuisance gobeline » (id 2).
    pub fn goblin_side_quest() -> Self {
        Self {
            id: QuestId(2),
            title: "Nuisance gobeline".into(),
            description: "Les gobelins de la Forêt harcèlent le village.".into(),
            objectives: vec![Objective {
                description: "Tuer 5 gobelins".into(),
                target: ObjectiveTarget::Kill {
                    kind: EnemyKind::Goblin,
                    required: 5,
                    current: 0,
                },
                completed: false,
            }],
            state: QuestState::NotStarted,
            rewards: QuestRewards {
                xp: 80,
                items: vec![ItemBlueprint::Weapon {
                    name: "Arc court".into(),
                    attack: 8,
                    speed: 2,
                }],
            },
        }
    }

    /// Reconstruction par identifiant (utilisée par la sauvegarde).
    pub fn from_id(id: QuestId) -> Option<Self> {
        match id {
            QuestId(1) => Some(Self::main_quest()),
            QuestId(2) => Some(Self::goblin_side_quest()),
            _ => None,
        }
    }

    /// Proportion d'avancement dans [0.0, 1.0] : moyenne des fractions
    /// `current / required` des objectifs (un objectif Visit/TalkTo vaut
    /// 1.0 s'il est complété, 0.0 sinon). Ex. : 3 gobelins sur 5 → 0.60.
    pub fn progress_ratio(&self) -> f64 {
        if self.objectives.is_empty() {
            return 1.0;
        }
        let total: f64 = self.objectives.iter().map(Objective::progress_fraction).sum();
        total / self.objectives.len() as f64
    }
}

impl Objective {
    /// Fraction de progression de l'objectif (cf. `Quest::progress_ratio`).
    pub fn progress_fraction(&self) -> f64 {
        match &self.target {
            ObjectiveTarget::Kill { required, current, .. }
            | ObjectiveTarget::Collect { required, current, .. } => {
                if *required == 0 {
                    1.0
                } else {
                    (*current as f64 / *required as f64).min(1.0)
                }
            }
            ObjectiveTarget::Visit { .. } | ObjectiveTarget::TalkTo { .. } => {
                if self.completed { 1.0 } else { 0.0 }
            }
        }
    }

    /// Retourne `true` si l'événement a fait progresser l'objectif.
    /// Un objectif déjà complété n'est plus mis à jour.
    fn apply(&mut self, event: &GameEvent) -> bool {
        if self.completed {
            return false;
        }
        match (&mut self.target, event) {
            (ObjectiveTarget::Kill { kind, required, current }, GameEvent::EnemyKilled(killed))
                if *kind == *killed =>
            {
                *current = (*current + 1).min(*required);
                let done = *current >= *required;
                self.completed = done;
                true
            }
            (
                ObjectiveTarget::Collect { item_name, required, current },
                GameEvent::ItemGained(name),
            ) if item_name.as_str() == name.as_str() => {
                *current = (*current + 1).min(*required);
                let done = *current >= *required;
                self.completed = done;
                true
            }
            (ObjectiveTarget::Visit { location }, GameEvent::LocationVisited(visited))
                if *location == *visited =>
            {
                self.completed = true;
                true
            }
            (ObjectiveTarget::TalkTo { npc }, GameEvent::NpcTalked(talked))
                if *npc == *talked =>
            {
                self.completed = true;
                true
            }
            _ => false,
        }
    }
}
```

**Points clés** :
- `QuestLog::notify` retourne un `QuestUpdate` avec les messages **et** les récompenses des quêtes qui viennent d'être terminées ; c'est `Game` qui applique XP/objets et détecte la fin de la quête principale. `QuestLog` ne connaît pas `Player`.
- `apply` ignore un objectif déjà complété et borne `current` à `required`, ce qui empêche tout comptage infini. `Collect` compte des **ramassages** (événements `ItemGained`), pas le contenu courant du sac : consommer l'herbe ne fait pas régresser l'objectif.
- `progress_fraction` / `progress_ratio` donnent la formule testable : 3 gobelins sur 5 → `0.60`.
- `Quest::from_id` et `QuestLog::all`/`find` préparent la sauvegarde (reconstruction par identifiant et index d'objectif).
- Il n'existe pas d'état `Failed` : aucune quête du MVP ne peut échouer ; une extension pourra le réintroduire.

### 6.11 `game/world.rs`

```rust
//! Carte du monde : lieux, sorties, PNJ, rencontres.

use std::collections::HashMap;
use std::fmt;

use crate::game::entity::{EnemyKind, Npc, NpcId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct LocationId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction { North, South, East, West }

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Direction::North => "nord",
            Direction::South => "sud",
            Direction::East => "est",
            Direction::West => "ouest",
        })
    }
}

pub struct Location {
    pub id: LocationId,
    pub name: String,
    pub description: String,
    pub exits: Vec<(Direction, LocationId)>,
    /// Pourcentage de chance de rencontre à chaque entrée (0 = zone sûre).
    pub encounter_chance: u32,
    /// Ennemis possibles pour les rencontres aléatoires (pas le boss).
    pub enemies: Vec<EnemyKind>,
    /// PNJ présents dans ce lieu.
    pub npcs: Vec<NpcId>,
}

pub struct World {
    locations: HashMap<LocationId, Location>,
    npcs: HashMap<NpcId, Npc>,
    start: LocationId,
}

impl World {
    /// Construit les 6 zones (IDs 1..=6) et l'Ancien (Village, NpcId(1))
    /// avec les sorties symétriques et les chances de rencontre du tableau §4.6.
    /// Aucun verrou ici : la Clé de la crypte est vérifiée par `Game`.
    pub fn starter() -> Self { /* ... */ }

    pub fn start(&self) -> LocationId { self.start }

    pub fn location(&self, id: LocationId) -> Option<&Location> {
        self.locations.get(&id)
    }

    pub fn exit_target(&self, from: LocationId, dir: Direction) -> Option<LocationId> {
        self.locations
            .get(&from)?
            .exits
            .iter()
            .find(|(direction, _)| *direction == dir)
            .map(|(_, target)| *target)
    }

    /// Description textuelle d'un lieu (nom, description, sorties, PNJ).
    pub fn describe(&self, id: LocationId) -> Option<String> { /* ... */ }

    pub fn npc(&self, id: NpcId) -> Option<&Npc> {
        self.npcs.get(&id)
    }

    /// Recherche un PNJ par nom (insensible à la casse ASCII).
    pub fn find_npc_by_name(&self, name: &str) -> Option<&Npc> {
        self.npcs.values().find(|npc| npc.name.eq_ignore_ascii_case(name))
    }
}
```

**Table de référence de `World::starter`** — à répercuter telle quelle dans les tests :

| `LocationId` | Nom | Sorties | `encounter_chance` | `enemies` | PNJ |
|--------------|-----|---------|--------------------|-----------|-----|
| 1 | Village | E→2, S→3 | 0 | — | Ancien (1) |
| 2 | Forêt | O→1, E→4 | 40 | Goblin, Wolf | — |
| 3 | Routes | N→1, E→5 | 35 | Bandit | — |
| 4 | Ruines | O→2, N→6 | 45 | Skeleton | — |
| 5 | Cavernes | O→3, S→6 | 50 | Ogre, Skeleton | — |
| 6 | Donjon | S→4, N→5 | 0 | — (vide : le boss est déclenché par `Game` tant que `!boss_defeated`) | — |

> **CONCEPT** : `location()` retourne `Option<&Location>` — une référence emprunte `self` (lifetime élidée). Impossible de la conserver après un `&mut World`.

### 6.12 `game/mod.rs` — `Game`

```rust
//! Orchestration : état global et boucle de jeu.

pub mod combat;
pub mod entity;
pub mod inventory;
pub mod quest;
pub mod world;

pub use self::quest::GameEvent;

use std::io::{BufRead, Write};
use std::path::Path;

use rand::rngs::StdRng;
use rand::SeedableRng;

use crate::errors::{InventoryError, Result, SaveError};
use crate::game::combat::{Combat, CombatAction, CombatState};
use crate::game::entity::{CharacterClass, Enemy, EnemyKind, NpcId, Player};
use crate::game::inventory::Inventory;
use crate::game::quest::{Quest, QuestId, QuestLog, QuestState};
use crate::game::world::{LocationId, World};
use crate::items::{InventoryItem, CRYPT_KEY_NAME};
use crate::systems::dice::Dice;
use crate::systems::input::Command;
use crate::systems::save::{self, SaveData};
use crate::traits::{Combatant, Entity, Item};

pub struct Game {
    player: Player,
    world: World,
    quests: QuestLog,
    current_location: LocationId,
    /// Vrai après la victoire contre le Dragon (persisté dans `SaveData`).
    boss_defeated: bool,
    combat: Option<Combat>,
    dice: Dice<StdRng>,
    running: bool,
}

impl Game {
    /// Partie neuve : « Aria » guerrière niveau 1 au Village, RNG du système.
    pub fn new() -> Self {
        Self::with_rng(StdRng::from_os_rng())
    }

    /// Variante déterministe pour les tests et les doc tests.
    pub fn new_seeded(seed: u64) -> Self {
        Self::with_rng(StdRng::seed_from_u64(seed))
    }

    fn with_rng(rng: StdRng) -> Self {
        let world = World::starter();
        let start = world.start();
        Self {
            player: Player::new("Aria", CharacterClass::Warrior),
            world,
            quests: QuestLog::new(),
            current_location: start,
            boss_defeated: false,
            combat: None,
            dice: Dice::new(rng),
            running: true,
        }
    }

    /// Sérialise l'état courant en DTO (utilisé par `systems::save::save`).
    /// Inclut `boss_defeated` (cf. §4.6) ; les stats de `PlayerSave` sont les
    /// stats de base, les bonus d'équipement sont recalculés au chargement.
    pub fn to_save(&self) -> SaveData { /* cf. §6.15 */ }

    /// Reconstruit une partie depuis un DTO chargé. Valide la version, le lieu,
    /// les quêtes, les objectifs et les emplacements ; restaure `boss_defeated`.
    /// Le RNG n'est pas sauvegardé (nouveau générateur OS).
    pub fn from_save(data: SaveData) -> Result<Self> { /* cf. §6.15 */ }

    /// Boucle testable : I/O injectées (`reader` = entrée, `output` = sortie).
    pub fn run_with(&mut self, mut reader: impl BufRead, mut output: impl Write) -> Result<()> {
        writeln!(output, "Bienvenue dans Rust-Tale !")?;
        while self.running {
            self.render(&mut output)?; // lieu, PV, combat éventuel
            write!(output, "\n> ")?;
            output.flush()?;

            let mut line = String::new();
            if reader.read_line(&mut line)? == 0 {
                break; // EOF → fin
            }

            match crate::systems::input::parse(line.trim()) {
                Ok(command) => self.handle(command, &mut output)?,
                Err(error) => writeln!(output, "⚠️ {error}")?,
            }
        }
        Ok(())
    }

    /// Traite une commande : `Quit` est toujours disponible ; en combat, seules
    /// Attack/Special/Use/Flee sont acceptées (mappées vers `CombatAction`) ;
    /// sinon exploration/PNJ/menu. Les erreurs de saisie ou d'action sont
    /// affichées et ne terminent pas la partie ; seules les erreurs d'E/S ou
    /// de sauvegarde remontent.
    fn handle(&mut self, command: Command, out: &mut impl Write) -> Result<()> { /* ... */ }

    /// Affiche le lieu courant (nom, description, sorties, PNJ), les PV/niveau
    /// du joueur, et en combat la liste des ennemis avec leurs index 0-based.
    fn render(&self, out: &mut impl Write) -> Result<()> { /* ... */ }

    /// Déplacement vers `id` : fixe `current_location = id`, soigne au maximum
    /// en entrant dans le Village, émet `LocationVisited(id)`, puis gère la
    /// rencontre : si Donjon et `!boss_defeated`, combat contre le Dragon ;
    /// sinon tirage `dice.percent(encounter_chance)` et choix aléatoire dans
    /// `enemies` (un seul ennemi). Le verrou Forêt → Ruines est vérifié dans
    /// `handle` avant cet appel.
    fn enter_location(&mut self, id: LocationId, out: &mut impl Write) -> Result<()> { /* ... */ }

    /// Démarre un combat : `player.reset_special_cooldown()`, `Combat::new`
    /// avec le tirage d'initiative (RNG injecté), `self.combat = Some(combat)`.
    fn maybe_start_combat(&mut self, enemies: Vec<Enemy>, out: &mut impl Write) -> Result<()> { /* ... */ }

    /// Applique la fin d'un combat. `let combat = self.combat.take()` libère
    /// `self` pour les mutations (pas d'emprunt concurrent de `self.combat` et
    /// `self.player`/`self.dice`). En Victory : XP de `total_xp()`, événements
    /// `EnemyKilled` et butin de chaque ennemi vaincu (table §4.8, `ItemGained`,
    /// objet perdu avec message si le sac est plein) ; si le Dragon est vaincu,
    /// `boss_defeated = true`. En Defeat : message et `running = false`. En Fled :
    /// simple message, aucun butin/XP et pas de riposte (déjà garanti par
    /// `play_round`). `combat` est déjà remis à `None` par `take()`.
    fn after_combat(&mut self, out: &mut impl Write) -> Result<()> { /* ... */ }

    /// Notifie les quêtes puis applique `QuestUpdate` : messages, XP
    /// (`gain_xp` + messages de niveau), objets (`inventory.add`, perdu avec
    /// message si plein ; `ItemGained` émis pour chaque objet ajouté).
    /// Si la quête principale (`QuestId(1)`) est terminée : message de victoire
    /// et `running = false`.
    fn notify_quests(&mut self, event: GameEvent, out: &mut impl Write) -> Result<()> { /* ... */ }
}

impl Default for Game {
    fn default() -> Self { Self::new() }
}
```

**Règles de `handle` :**
- `Quit` met `running = false`, y compris en combat (vérifié avant le dispatch).
- **En combat** : seules `Attack(i)`, `Special`, `Use(i)` et `Flee` sont acceptées et converties en `CombatAction` (`Attack`, `Special`, `UseItem`, `Flee`) ; toute autre commande (sauf `Quit`) affiche « Action indisponible en combat. ». Appeler `Combat::play_round(&mut self.player, action, &mut self.dice)` :
  - `Ok(messages)` : afficher chaque message ; si `combat.state() != CombatState::Ongoing`, appeler ensuite `self.after_combat(out)?`.
  - `Err(error)` (ex. `CombatError::InvalidTarget`, `TargetDead`, `ActionUnavailable`) : afficher `⚠️ {error}` ; le round n'est pas consommé (validation avant mutation) et la partie continue.
- **Hors combat** :
  - `Look` : nom, description, sorties et PNJ du lieu courant (`World::describe`).
  - `Status` : nom, classe, niveau, PV effectifs/max, ATQ/DEF/VIT effectifs, XP / `xp_to_next_level()`.
  - `Inventory` : titre « Inventaire », liste numérotée 0-based des objets du sac et section « Équipement » (slots via `Display` d'`EquipmentSlot`, objets équipés ou « — »).
  - `Quest` : journal (titre, état, objectifs, progression via `progress_ratio`) ou message si aucune quête.
  - `Go(dir)` : résoudre `world.exit_target(current_location, dir)` (sinon « Aucune sortie dans cette direction. ») ; si `current_location == LocationId(2)` et `cible == LocationId(4)` (Forêt → Ruines) et `inventory.count_named(CRYPT_KEY_NAME) == 0` : afficher « La clé de la crypte est requise. » et rester sur place (clé non consommée) ; sinon `enter_location(cible, out)`.
  - `Talk(nom)` : trouver un PNJ **présent dans le lieu courant** (`location.npcs` croisé avec `world.find_npc_by_name`) ; absent ou inconnu → simple message. Si le PNJ existe, afficher son dialogue, puis émettre `NpcTalked(npc_id)` via `notify_quests`.
  - **Cas particulier de l'Ancien (`NpcId(1)`)** : s'il n'y a pas encore de quête principale dans le journal (`quests.find(QuestId(1)).is_err()`), c'est le **premier dialogue**. Dans ce cas, appeler `quests.start(Quest::main_quest())` puis `quests.start(Quest::goblin_side_quest())` **avant** d'émettre `NpcTalked` — un `QuestError::AlreadyCompleted` éventuel est ignoré sans interrompre le dialogue. Si `boss_defeated` est déjà vrai à ce premier dialogue, émettre aussi `EnemyKilled(EnemyKind::Dragon)`, après `NpcTalked`, pour valider l'objectif « Vaincre le Dragon ». Dans tous les cas, copier les informations utiles du PNJ (`id`, dialogue) ou limiter la portée de l'emprunt sur `self.world` avant de muter `self.quests` ou `self.player` — sinon E0502.
  - `Use(i)` : `player.use_item(i)` ; `Equip(i)` : `player.equip_item(i)` ; `Unequip(slot)` : `player.unequip_slot(slot)` ; afficher le message ou `⚠️ {erreur}` sans terminer la partie.
  - `Attack` / `Special` / `Flee` hors combat : « Pas de combat en cours. ».
  - `Help` : liste des commandes ; `Save` : `save::save(self, Path::new(save::SAVE_PATH))?` puis message de confirmation (les erreurs d'E/S, serde ou sauvegarde remontent) ; `Quit` : `running = false` (déjà traité en tête).
- **`enter_location`** : si `id == LocationId(6)` et `!boss_defeated`, déclencher un combat immédiat contre `Enemy::new(EnemyKind::Dragon)`, sans tirage aléatoire. Sinon, si `encounter_chance > 0`, tirer `dice.percent(chance)` ; en cas de succès, choisir l'ennemi d'index `dice.roll(enemies.len() as u32) as usize - 1` (rien si `enemies` est vide ou si la chance est nulle). Après une victoire sur le Dragon, `after_combat` met `boss_defeated` à vrai.

> **CONCEPT** : `&mut impl Write` passé en paramètre à chaque helper — pas de stockage d'une référence dans `Game`, donc pas de lifetime à gérer. Le paramètre `reader` évite aussi de masquer le module `input` (`crate::systems::input::parse`).
>
> **À consulter** : l'I/O injectée est ce qui rend le jeu testable — la FAQ (§15) résume l'idée (« Comment tester un jeu interactif ? »), et le §9.4 montre un test complet.

### 6.13 `systems/dice.rs`

```rust
//! Dés et hasard, injectable pour les tests.

use rand::Rng;

/// Source de hasard typée : possède son générateur (`StdRng` en production
/// et dans les tests seedés). Aucun appel à `rand::rng()` global ici.
pub struct Dice<R: Rng> {
    rng: R,
}

impl<R: Rng> Dice<R> {
    pub fn new(rng: R) -> Self { Self { rng } }

    pub fn d20(&mut self) -> u32 { self.roll(20) }
    pub fn d100(&mut self) -> u32 { self.roll(100) }

    pub fn roll(&mut self, sides: u32) -> u32 {
        self.rng.random_range(1..=sides.max(1))
    }

    pub fn roll_n(&mut self, n: u32, sides: u32) -> u32 {
        (0..n).map(|_| self.roll(sides)).sum()
    }

    /// Jet de pourcentage : vrai avec `chance` % de probabilité.
    pub fn percent(&mut self, chance: u32) -> bool {
        self.roll(100) <= chance.min(100)
    }
}
```

**Exemple de test déterministe** :

```rust
use rand::{rngs::StdRng, SeedableRng};
use crate::systems::dice::Dice;

let mut dice = Dice::new(StdRng::seed_from_u64(42));
assert!((1..=20).contains(&dice.d20()));
```

> **CONCEPT** : `Dice<R: Rng>` est générique (monomorphisé) ; `Game` l'instancie avec `Dice<StdRng>` : `StdRng::from_os_rng()` en production, `StdRng::seed_from_u64(42)` dans les tests (voir §9.3). Chaque méthode prend `&mut self` car elle consomme le générateur.

### 6.14 `systems/input.rs`

Ce module transforme une ligne saisie en `Command`. Pour `Direction` et `EquipmentSlot`, il implémente `FromStr`, le trait standard de conversion depuis une chaîne : son type associé `Err` fixe l'erreur retournée et `from_str` est la méthode exigée.

```rust
//! Parsing des commandes utilisateur.

use std::str::FromStr;

use crate::errors::ParseError;
use crate::game::world::Direction;
use crate::traits::EquipmentSlot;

/// Normalise une saisie : minuscules, accents courants retirés, `œ` → `oe`.
fn normalize(input: &str) -> String {
    let lowered = input.trim().to_lowercase().replace('œ', "oe");
    lowered
        .chars()
        .map(|character| match character {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ÿ' => 'y',
            other => other,
        })
        .collect()
}

// `Command` est défini en §3.5 (variantes `Look`, `Status`, ..., `Special`,
// `Unequip(EquipmentSlot)`, `Talk(String)`, `Help`, `Save`, `Quit`).

/// Parse une ligne de commande. Espaces ignorés ; casse et accents
/// normalisés (ex. « Équiper » = « equiper »).
pub fn parse(raw: &str) -> std::result::Result<Command, ParseError> { /* ... */ }

impl FromStr for Direction {
    type Err = ParseError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match normalize(s).as_str() {
            "nord" | "n" => Ok(Direction::North),
            "sud" | "s" => Ok(Direction::South),
            "est" | "e" => Ok(Direction::East),
            "ouest" | "o" => Ok(Direction::West),
            other => Err(ParseError::InvalidArgument(other.to_string())),
        }
    }
}

impl FromStr for EquipmentSlot {
    type Err = ParseError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match normalize(s).as_str() {
            "mainhand" | "main" | "arme" => Ok(EquipmentSlot::MainHand),
            "offhand" | "off" => Ok(EquipmentSlot::OffHand),
            "head" | "tete" => Ok(EquipmentSlot::Head),
            "chest" | "torse" => Ok(EquipmentSlot::Chest),
            "feet" | "pieds" => Ok(EquipmentSlot::Feet),
            "amulet" | "amulette" => Ok(EquipmentSlot::Amulet),
            other => Err(ParseError::InvalidArgument(other.to_string())),
        }
    }
}
```

**Table de correspondance (extrait) :**

| Saisie | Commande |
|--------|----------|
| `look`, `regarder` | `Command::Look` |
| `status`, `statut` | `Command::Status` |
| `inventory`, `inventaire` | `Command::Inventory` |
| `quest`, `quêtes`, `quetes` | `Command::Quest` |
| `go nord`, `nord`, `n` | `Command::Go(Direction::North)` |
| `attack 0`, `attaque 0` | `Command::Attack(0)` |
| `special`, `spéciale`, `speciale` | `Command::Special` |
| `use 1`, `utiliser 1` | `Command::Use(1)` |
| `equip 2`, `équiper 2` | `Command::Equip(2)` |
| `unequip chest`, `déséquiper chest` | `Command::Unequip(EquipmentSlot::Chest)` |
| `talk ancien`, `parler ancien` | `Command::Talk("ancien".into())` |
| `flee`, `fuir` | `Command::Flee` |
| `help`, `aide` | `Command::Help` |
| `save`, `sauver` | `Command::Save` |
| `quit`, `quitter` | `Command::Quit` |

**Spécifications de parsing :**
- `parse("")` et `parse("   ")` produisent `Err(ParseError::Empty)` ; `parse(raw)` effectue elle-même le `trim`.
- Mots-clés et noms de PNJ : insensibles à la casse et aux accents courants (normalisation simple : minuscules + remplacement des accents usuels `é/è/ê/à/ç…`). Côté monde, `World::find_npc_by_name` compare avec `eq_ignore_ascii_case` : cela suffit aux noms du MVP (« Ancien », sans accent) ; une extension qui introduirait des noms accentués devrait normaliser aussi les noms stockés.
- **Indices 0-based** partout (`attack 0` vise le premier ennemi, `use 0` le premier objet du sac) ; l'affichage de `render`/`inventory` doit montrer ces index.
- Un argument numérique manquant produit `MissingArgument` ; un argument non numérique ou négatif produit `InvalidArgument`.
- `Command::Talk` attend un nom — le reste de la ligne, espaces éventuels autour supprimés ; un nom vide produit `MissingArgument`.
- `ParseError` vit dans `errors.rs` (§6.1) ; `parse` renvoie `std::result::Result` explicite car `errors::Result<T>` est l'alias à un paramètre de `GameError`.

> **Note** : `FromStr for Direction` implémente un trait standard pour un type défini dans `game::world` ; c'est autorisé dans le même crate (orphan rule satisfaite par le type local). Le module `systems::input` importe donc `game::world` (cycle de modules légal, voir §5.2).

### 6.15 `systems/save.rs`

```rust
//! Sauvegarde / chargement JSON.

use std::collections::BTreeMap;
use std::path::Path;

use crate::errors::{Result, SaveError};
use crate::game::entity::CharacterClass;
use crate::game::quest::{QuestId, QuestState};
use crate::game::world::LocationId;
use crate::game::Game;
use crate::traits::{EquipmentSlot, ItemBlueprint};

pub const SAVE_VERSION: u32 = 1;
pub const SAVE_PATH: &str = "save.json";

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SaveData {
    pub version: u32,
    pub player: PlayerSave,
    pub current_location: LocationId,
    pub boss_defeated: bool,
    pub quests: Vec<QuestSave>,
}

/// Stats de BASE du `Character` (hors bonus d'équipement) + objets.
/// Les bonus d'équipement sont recalculés au chargement depuis `equipped`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PlayerSave {
    pub name: String,
    pub class: CharacterClass,
    pub level: u32,
    pub xp: u32,
    pub hp: u32,
    pub max_hp: u32,
    pub attack: u32,
    pub defense: u32,
    pub speed: u32,
    pub inventory: Vec<ItemBlueprint>,
    pub equipped: BTreeMap<EquipmentSlot, ItemBlueprint>,
}

/// `objectives[index]` référence l'objectif de même index dans la quête
/// statique (`Quest::from_id(id)`), dont le texte n'est pas dupliqué.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct QuestSave {
    pub id: QuestId,
    pub state: QuestState,
    pub objectives: Vec<ObjectiveSave>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ObjectiveSave {
    pub index: usize,
    pub current: u32,
    pub completed: bool,
}

pub fn validate_version(version: u32) -> std::result::Result<(), SaveError> {
    if version > SAVE_VERSION {
        Err(SaveError::UnsupportedVersion(version))
    } else {
        Ok(())
    }
}

pub fn save(game: &Game, path: &Path) -> Result<()> {
    let data = game.to_save();
    let json = serde_json::to_string_pretty(&data)?;
    std::fs::write(path, json)?;
    Ok(())
}

/// Lit un fichier et vérifie la version du format. La cohérence complète
/// (lieu, quêtes, objectifs, inventaire) est validée par `Game::from_save`.
pub fn load(path: &Path) -> Result<SaveData> {
    let json = std::fs::read_to_string(path)?;
    let data: SaveData = serde_json::from_str(&json)?;
    validate_version(data.version)?;
    Ok(data)
}
```

**Aller-retour `Game` ↔ `SaveData` :**

- `Game::to_save` (dans `game/mod.rs`) construit le DTO :
  - `version` = `SAVE_VERSION` ;
  - `player` : `name`, `class`, `level`, `xp`, `hp` courant et **stats de base** du `Character` (`max_hp`, `attack`, `defense`, `speed`) ; `inventory` = `items().iter().map(Item::blueprint)` ; `equipped` = `equipped().iter().map(|(slot, item)| (*slot, item.blueprint()))` ;
  - `current_location`, `boss_defeated` ;
  - `quests` : pour chaque quête, `id`, `state` et une entrée `ObjectiveSave` par objectif (`index`, `current` = compteur pour `Kill`/`Collect` et `0` pour `Visit`/`TalkTo`, `completed`).
- `Game::from_save` inverse et valide :
  1. `validate_version(data.version)?` ; vérifier que `world.location(data.current_location)` existe, sinon `SaveError::InvalidData(...)` ;
  2. `Player::new(name, class)` puis restaurer les champs de base, `level` et `xp` ;
  3. instancier chaque blueprint de `inventory` en `InventoryItem` ; instancier chaque blueprint de `equipped` et refuser (`SaveError::InvalidData`) s'il ne donne pas un `InventoryItem::Equippable` (ex. objet de quête dans un slot), puis placer chaque `BoxedEquippable` dans un `BTreeMap<EquipmentSlot, _>` sous la clé sauvegardée ;
  4. appeler `Inventory::restore(items, equipped).map_err(|e| SaveError::InvalidData(e.to_string()))?` : vérifie la capacité (≤ `MAX_INVENTORY_CAPACITY`) et la cohérence `item.slot() == slot` ; assigner l'inventaire au joueur puis borner `hp` à `max_hp()` effectif (bonus d'équipement inclus) ;
  5. pour chaque `QuestSave` : `Quest::from_id(id)` (sinon `SaveError::InvalidData`), appliquer `state` ; pour chaque `ObjectiveSave`, vérifier que `index` existe dans la définition statique (sinon `SaveError::InvalidData`), écrire `current` si `Kill`/`Collect`, puis `completed` ; construire `QuestLog::from_quests(quests)` ;
  6. `combat: None`, `running: true`, `boss_defeated` restauré ; RNG neuf (`Dice::new(StdRng::from_os_rng())`), non sauvegardé.

**Points de conception** :
- `equipped` est un `BTreeMap<EquipmentSlot, ItemBlueprint>` : en JSON, les clés deviennent des chaînes (`"MainHand"`, `"Chest"`, `"Amulet"`), ordre déterministe.
- `load` valide la version via `validate_version` : `version > SAVE_VERSION` → `SaveError::UnsupportedVersion(v)`, converti en `GameError::Save` par `#[from]`.
- `SaveError::InvalidData(String)` couvre les incohérences de contenu (lieu inconnu, quête inconnue, index d'objectif hors bornes, objet non équipable dans `equipped`, inventaire trop grand, slot incohérent) ; les erreurs d'`Inventory::restore` sont converties en `InvalidData` pour rester dans `GameError::Save`.
- Les traits objects ne sont jamais sérialisés : `ItemBlueprint` (voir §6.4 et §6.6) est le seul DTO d'objet.
- **Aucun double comptage** : `PlayerSave` ne stocke que les stats de base ; l'équipement reconstruit fournit les bonus via `Inventory::total_bonus()`. Les PV courants sont re-bornés à `max_hp()` effectif au chargement.
- `Game::to_save`/`from_save` sont publics : les tests Phase 5 peuvent faire un aller-retour `Game → SaveData → Game → SaveData` et comparer (`SaveData: PartialEq`).

### 6.16 `lib.rs`, `main.rs` et `prelude.rs`

```rust
// src/lib.rs
//! Bibliothèque de Rust-Tale : modules réutilisables et testables.

pub mod errors;
pub mod game;
pub mod items;
pub mod prelude;
pub mod systems;
pub mod traits;
```

```rust
// src/main.rs
//! Point d'entrée mince : charge la sauvegarde ou démarre une partie.

use std::io;
use std::path::Path;

use rust_tale::errors::Result;
use rust_tale::game::Game;
use rust_tale::systems::save;

fn main() -> Result<()> {
    // Phase 4 : `let mut game = Game::new();`
    // Phase 5 : chargement automatique si save.json existe.
    let path = Path::new(save::SAVE_PATH);
    let mut game = if path.exists() {
        let data = save::load(path)?;
        Game::from_save(data)?
    } else {
        Game::new()
    };
    let stdin = io::stdin();
    let stdout = io::stdout();
    game.run_with(stdin.lock(), stdout.lock())
}
```

```rust
// src/prelude.rs (extrait ; définition complète en §3.10)
//! Ré-exports des types les plus utilisés.
//! Usage : `use rust_tale::prelude::*;`
pub use crate::errors::{GameError, Result};
pub use crate::game::entity::{Character, CharacterClass, Enemy, EnemyKind, Npc, NpcId, Player};
pub use crate::game::{Game, GameEvent};
pub use crate::items::{Amulet, Armor, InventoryItem, Potion, QuestItem, Weapon};
pub use crate::systems::dice::Dice;
pub use crate::traits::{
    Combatant, Consumable, Entity, Equippable, EquipmentSlot, Item, ItemBlueprint, StatBonus,
};
```

> **CONCEPT** : `main` peut retourner `Result<(), E: Debug>` — en cas d'erreur, Rust affiche `Debug` et code de sortie 1.
>
> **Pourquoi `lib.rs` ?** Un crate binaire seul n'est pas importable : `tests/game_flow.rs` (`use rust_tale::game::Game;`), les doc tests et `main.rs` lui-même ont besoin de la bibliothèque. `main.rs` reste mince et ne redéclare pas les modules : écrire `mod errors;` dans `main.rs` une fois `lib.rs` en place compilerait une seconde copie indépendante des modules, avec des types distincts malgré des noms identiques.
>
> **Nommage du crate** : le paquet s'appelle `rust-tale` ; Cargo en dérive l'identifiant de crate `rust_tale`, utilisé par les imports externes (`use rust_tale::…`) dans `main.rs`, `tests/` et les doc tests. À l'intérieur du crate, `crate::…` ne dépend pas du nom du paquet.
>
> **À consulter** : la FAQ (§15) répond aussi à « Pourquoi un `lib.rs` en plus de `main.rs` ? ».

## 7. Exemples pédagogiques

### 7.1 Pourquoi des exemples séparés ?

Le jeu mélange beaucoup de concepts. Les fichiers `examples/` isolent **un** concept à la fois, exécutables indépendamment :

```bash
cargo run --example 01_ownership
cargo run --example 04_generics_vs_dyn
```

Chaque exemple fait 60 à 120 lignes, entièrement commentées, et se termine par un `println!` récapitulatif.

### 7.2 Contenu des exemples

Chaque exemple vise un concept précis ; la colonne « À observer » dit où regarder :

| Fichier | Démontre | À observer |
|---------|----------|------------|
| `01_ownership.rs` | move, clone, borrow, `&mut` | erreurs commentées (E0382, E0502) |
| `02_structs_enums.rs` | structs, enums, `match`, `Option` | un mini-inventaire autonome |
| `03_traits.rs` | trait + impl + méthodes par défaut | `Entity`/`Combatant` minimalistes |
| `04_generics_vs_dyn.rs` | 3 versions d'une même fonction | generics, `dyn`, enum ; object safety |
| `05_lifetimes.rs` | références retournées, `Quest<'world>` | elision, `PhantomData` |
| `06_errors.rs` | `Result`, `?`, `thiserror`, `From` | une mini-sauvegarde qui échoue proprement |

> **À consulter** : les codes d'erreur commentés dans les exemples (`E0382`, `E0502`, `E0038`) sont détaillés au §11, et la table §14 relie chaque exemple au chapitre du Rust Book correspondant.

### 7.3 Exemple type — `04_generics_vs_dyn.rs`

```rust
//! Exemple pédagogique : generics, trait objects (`dyn`) et enums.
//!
//! CONCEPT: trois façons de traiter le polymorphisme — générique
//! (monomorphisation), `dyn` (vtable à l'exécution) et enum fermé.
//! WHY: le jeu utilise des enums pour les variantes fermées (`InventoryItem`)
//! et `dyn` quand les implémentations sont ouvertes (`Box<dyn Consumable>`).
//! ALTERNATIVE: générique partout ; zéro coût runtime, mais interdit les
//! collections hétérogènes et duplique le code par type.
//! WARNING: `dyn Fighter` impose l'object safety : pas de méthode générique
//! ni de `Self` par valeur dans le trait (sinon erreur E0038).
//! EXERCICE: ajoute `fn compare<T: Fighter>(&self, other: &T)` au trait et
//! constate E0038, puis remplace `T` par `&dyn Fighter`.
//! RUST BOOK: ch. 10.1 (Generics), ch. 10.2 (Traits) et ch. 18.2 (Trait Objects).

trait Fighter {
    fn name(&self) -> &str;
    fn power(&self) -> u32;
}

struct Warrior;
struct Mage;

impl Fighter for Warrior {
    fn name(&self) -> &str {
        "Guerrier"
    }
    fn power(&self) -> u32 {
        14
    }
}

impl Fighter for Mage {
    fn name(&self) -> &str {
        "Mage"
    }
    fn power(&self) -> u32 {
        8
    }
}

// 1. GENERIC : une version par type concret, résolue à la compilation.
fn strike_generic<T: Fighter>(fighter: &T) -> String {
    format!(
        "{} frappe avec {} de force",
        fighter.name(),
        fighter.power()
    )
}

// 2. DYN : un seul code, dispatch à l'exécution via la vtable.
fn strike_dyn(fighter: &dyn Fighter) -> String {
    format!(
        "{} frappe avec {} de force",
        fighter.name(),
        fighter.power()
    )
}

// 3. ENUM : variantes fermées, match exhaustif, aucune allocation.
enum Class {
    Warrior,
    Mage,
}

impl Class {
    fn name(&self) -> &'static str {
        match self {
            Class::Warrior => "Guerrier",
            Class::Mage => "Mage",
        }
    }

    fn power(&self) -> u32 {
        match self {
            Class::Warrior => 14,
            Class::Mage => 8,
        }
    }
}

fn main() {
    let warrior = Warrior;
    let mage = Mage;

    // Generic : monomorphisé pour `Warrior` puis pour `Mage`.
    println!("{}", strike_generic(&warrior));
    println!("{}", strike_generic(&mage));

    // Dyn : collection hétérogène de types différents.
    let group: Vec<Box<dyn Fighter>> = vec![Box::new(Warrior), Box::new(Mage)];
    for fighter in &group {
        println!("{}", strike_dyn(fighter.as_ref()));
    }

    // Enum : pas de Box, match exhaustif garanti par le compilateur.
    let classes = [Class::Warrior, Class::Mage];
    for class in &classes {
        println!("{} frappe avec {} de force", class.name(), class.power());
    }

    println!("Récapitulatif : generics, dyn et enums comparés.");
}
```

> **EXERCICE** : ajouter une méthode générique `fn compare<T>(&self, other: &T)` au trait, constater l'erreur E0038 (voir §11), puis corriger avec `&dyn Fighter` ou `where Self: Sized`.

---

## 8. Plan d'implémentation

Le projet se construit en six phases, chacune livrant quelque chose de compilable et de testable. Pour chaque phase, tu trouveras l'objectif, les fichiers à créer, les concepts mis en œuvre, les tests attendus et un critère d'acceptation.

> **Rituel de fin de phase** : une phase n'est terminée que si ces quatre commandes passent sans erreur — `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`. Si une commande échoue, lis l'erreur avec la méthode du §11 et vérifie la checklist du §12.7 avant de committer ; coche ensuite le journal (§17) et passe l'auto-évaluation (§16) sur les thèmes de la phase.

### Phase 0 — Mise en place (15 min)

**Objectif** : squelette compilable.

- [ ] Mettre à jour `Cargo.toml` (dépendances §1.3).
- [ ] Créer l'arborescence `src/` (§1.4) avec des modules vides, dont `src/lib.rs` et `src/prelude.rs` (fichier vide pour l'instant).
- [ ] Déclarer les modules dans `src/lib.rs` (`pub mod …`), pas dans `main.rs`.
- [ ] Laisser `main.rs` minimal (stub) ; il sera branché sur la lib en Phase 4.
- [ ] Vérifier : `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`.

**Critère d'acceptation** : le projet compile avec tous les modules vides et les quatre commandes sont vertes.

### Phase 1 — Fondations (2–3 h)

**Objectif** : erreurs, traits, dés, prelude minimal.

**Fichiers** : `errors.rs`, `traits/{mod,entity,combatant,item,dynamic}.rs`, `systems/{mod,dice}.rs`, `prelude.rs` (squelette).

**Concepts** : §3.7 (traits), §3.8 (generics), §3.11 (erreurs), §3.12 (derive).

- [ ] `errors.rs` complet (enums + `Result`).
- [ ] `Entity` + `Combatant` + `Item`/`Consumable`/`Equippable` + `StatBonus`/`EquipmentSlot`/`ItemBlueprint`.
- [ ] `Dice<R: Rng>` avec RNG générique injecté et tests déterministes.
- [ ] `prelude.rs` minimal : ne ré-exporter que ce qui existe déjà (les types `game`/`items` seront ajoutés en Phase 2/4).
- [ ] Exemples `01_ownership.rs` et `03_traits.rs`.

**Tests** :
- `Dice::new(StdRng::seed_from_u64(42))` : `roll(20)` ∈ [1, 20] sur 1000 lancers et séquence identique pour deux dés de même seed ;
- `Entity::take_damage` borné par `saturating_sub` (structure de test dans `traits/entity.rs`) ;
- conversion `?` d'une erreur interne vers `GameError` (`InventoryError`, `SaveError`) et de `UseError` vers `InventoryError`.

**Critère d'acceptation** : `cargo test` vert ; les deux exemples s'exécutent ; les quatre commandes de fin de phase sont vertes.

### Phase 2 — Entités, objets et inventaire (3–4 h)

**Objectif** : personnages concrets, objets et inventaire.

**Fichiers** : `game/inventory.rs`, `game/entity.rs`, `items/*`.

**Concepts** : §3.4 (structs), §3.5 (enums), §3.1 (ownership), §3.2 (borrowing), §3.9 (trait objects).

> **WHY** : `Player::new` construit un `Inventory` (équipement de départ, potions) ; `game/inventory.rs` doit donc exister dès cette phase, pas en Phase 3.

- [ ] `Character`, `CharacterClass`, `Player`, `Enemy`, `EnemyKind`, `Npc`, `NpcId`.
- [ ] `Weapon`, `Armor`, `Amulet`, `Potion`, `QuestItem` + impls de traits.
- [ ] `InventoryItem` (enum) + `Item` en délégation.
- [ ] `Inventory` : `new`, `add`, `remove`, `equip`, `unequip`, `total_bonus`, `count_named` (`BTreeMap` pour l'équipement).
- [ ] `Player::gain_xp` + level-up par classe ; `Player::equip_item`/`unequip_slot`/`use_item`.
- [ ] Exemples `02_structs_enums.rs`.

**Tests** :
- création de joueur par classe (stats correctes, équipement de départ) ;
- dégâts/soin bornés (`hp` jamais > `max_hp`, `take_damage` saturant) ;
- level-up (XP en reste dans le niveau, stats augmentées, PV restaurés) ;
- inventaire plein → `InventoryError::Full` ;
- équiper remplace l'ancien (l'ancien revient au sac) ; déséquiper plein → `Full` sans perte ;
- `total_bonus` = somme des slots (attaque, défense, vitesse, PV max effectifs) ;
- `Potion::consume` soigne et l'objet est consommé (`Player::use_item`).

**Critère d'acceptation** : on peut créer un joueur, lui donner une arme, simuler un level-up et un soin.

### Phase 3 — Systèmes de jeu (4–6 h)

**Objectif** : combat, quêtes et monde.

**Fichiers** : `game/combat.rs`, `game/quest.rs`, `game/world.rs`.

**Concepts** : §3.2 (borrowing), §3.3 (lifetimes), §3.6 (matching), §3.9 (dyn), §3.12 (`Add`).

- [ ] `Combat` : initiative, `play_round`, tours ennemis, spéciales, fuite, états.
- [ ] `Quest`, `QuestLog`, `Objective`, `GameEvent`, `notify`, `progress_ratio`.
- [ ] `World::starter()` : 6 zones, sorties cohérentes (aller-retour), PNJ (Ancien).
- [ ] Exemples `04_generics_vs_dyn.rs` et `05_lifetimes.rs`.

**Tests** :
- combat seedé : ordre déterministe, victoire/défaite/fuite correctes ;
- spéciale : cooldown, dégâts par classe, ciblage mort/ hors bornes ;
- quête : 3 gobelins tués sur 5 → 60 % de progression ;
- monde : chaque sortie a un retour cohérent ; IDs/table §4.6 respectés.

**Critère d'acceptation** : un combat complet, une quête et un parcours du monde se déroulent en test, sans I/O.

### Phase 4 — Boucle de jeu et I/O (2–3 h)

**Objectif** : le jeu est jouable au clavier.

**Fichiers** : `systems/input.rs`, `game/mod.rs`, `prelude.rs` (complété), `main.rs`, `tests/game_flow.rs`.

**Concepts** : §3.6 (parsing), §3.8 (`impl BufRead/Write`), §3.10 (modules).

- [ ] `Command` + `parse()` + `FromStr` pour `Direction`/`EquipmentSlot`.
- [ ] `Game` : `new`, `new_seeded`, `run_with`, `handle`, `render`, `enter_location`, `maybe_start_combat`, `after_combat`, `notify_quests`.
- [ ] `prelude.rs` complété avec les types disponibles.
- [ ] `main.rs` mince branché sur stdin/stdout via `rust_tale::…`.
- [ ] Aide (`help`) listant les commandes.
- [ ] Test d'intégration `tests/game_flow.rs` (scénario complet scripté).
- [ ] Exemple `06_errors.rs`.

**Tests** :
- `parse("go nord")` → `Ok(Command::Go(Direction::North))` ;
- `parse("")` → `Err(ParseError::Empty)` ;
- scénario scripté `look` puis `inventory` puis `quit`, avec `Game::new_seeded(42)` : la sortie contient « Village », « Inventaire », « Épée rouillée » et « Potion de soin » (voir §9.4).

**Critère d'acceptation** : partie jouable de bout en bout, gagnable.

### Phase 5 — Sauvegarde et finitions (2–3 h)

**Objectif** : persistance et qualité.

**Fichiers** : `systems/save.rs`, `game/mod.rs` (`to_save`/`from_save`), `main.rs` (chargement), `README.md`.

**Concepts** : sérialisation complète et DTO de sauvegarde, `From`/`Into`, doc tests. Les dérivations `serde` existent depuis la Phase 1 ; ici, on les assemble en un format de fichier versionné et validé.

- [ ] `SaveData`, `PlayerSave`, `QuestSave`, `ObjectiveSave` + `Game::to_save`/`from_save` (les blueprints existent déjà en Phase 1/2), incluant `boss_defeated` et la validation via `Inventory::restore`.
- [ ] `save`/`load` + commandes `save` ; chargement au démarrage si `save.json` existe (`save::SAVE_PATH`).
- [ ] Test aller-retour : sauvegarde → chargement → état identique (`SaveData: PartialEq`), y compris `boss_defeated` ; tests de rejet `SaveError::InvalidData` (lieu/quête inconnus, index hors bornes, slot incohérent, inventaire trop grand).
- [ ] `README.md` : lancement, commandes, architecture.
- [ ] `cargo clippy --all-targets -- -D warnings` propre ; `cargo doc` sans warning.

**Critère d'acceptation** : quitter puis relancer restaure la partie.

### Estimation globale

| Phase | Durée | Livrable |
|-------|-------|----------|
| 0 | 15 min | squelette compilable |
| 1 | 2–3 h | traits + erreurs + dés |
| 2 | 3–4 h | personnages + items + inventaire |
| 3 | 4–6 h | combat + quêtes + monde |
| 4 | 2–3 h | jeu jouable |
| 5 | 2–3 h | sauvegarde + polish |
| **Total** | **~14–20 h** | jeu complet + tests + doc |

---

## 9. Stratégie de tests

Cette section explique comment le projet est testé : où vivent les tests, comment le hasard reste maîtrisé, et quelles règles de discipline les gardent fiables sur la durée.

### 9.1 Pyramide

Les tests s'organisent en une pyramide à trois étages — peu de tests d'intégration, beaucoup de tests unitaires rapides, et des doc tests qui garantissent la documentation :

```text
        ┌──────────────┐
        │ Intégration  │  1 fichier : scénario complet scripté
        ├──────────────┤
        │   Unitaires  │  ~130 tests dans les modules
        ├──────────────┤
        │  Doc tests   │  exemples rustdoc (cargo test les exécute)
        └──────────────┘
```

### 9.2 Tests unitaires — emplacement

Les tests vivent dans le module testé, avec des imports explicites pour rester compilables tels quels :

```rust
// dans game/entity.rs
#[cfg(test)]
mod tests {
    use super::*;
    use crate::traits::Entity;

    #[test]
    fn damage_is_saturating() {
        let mut player = Player::new("Test", CharacterClass::Warrior);
        player.take_damage(10_000);
        assert_eq!(player.current_hp(), 0);
        assert!(!player.is_alive());

        player.heal(1_000);
        assert_eq!(player.current_hp(), player.max_hp());
    }
}
```

```rust
// dans game/inventory.rs
#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::InventoryError;
    use crate::items::{InventoryItem, Potion};

    fn potion(name: &str) -> InventoryItem {
        InventoryItem::Consumable(Box::new(Potion::new(name, 10)))
    }

    #[test]
    fn inventory_rejects_when_full() {
        let mut inventory = Inventory::new(1);
        inventory.add(potion("Soin")).unwrap();
        let result = inventory.add(potion("Soin"));
        assert!(matches!(result, Err(InventoryError::Full)));
    }
}
```

> **Note** : `take_damage`, `heal`, `current_hp`, `is_alive` et `max_hp` viennent du trait `Entity` ; il faut donc l'importer (ou l'avoir via `use super::*` s'il est déjà importé dans le module parent). Les tests unitaires accèdent aux items privés du module (`use super::*`).

### 9.3 RNG déterministe

Le hasard est injecté : deux `Dice::new(StdRng::seed_from_u64(42))` produisent la même séquence. On teste donc un combat entier de façon reproductible :

```rust
// dans game/combat.rs (module tests)
use rand::{rngs::StdRng, SeedableRng};

use crate::game::combat::{Combat, CombatAction, CombatState};
use crate::game::entity::{CharacterClass, Enemy, EnemyKind, Player};
use crate::systems::dice::Dice;

fn play_seeded(seed: u64) -> (CombatState, Vec<String>) {
    let mut dice = Dice::new(StdRng::seed_from_u64(seed));
    let mut player = Player::new("Aria", CharacterClass::Warrior);
    let mut combat = Combat::new(vec![Enemy::new(EnemyKind::Goblin)], &player, &mut dice);
    let mut log = Vec::new();
    while combat.state() == CombatState::Ongoing {
        let messages = combat
            .play_round(&mut player, CombatAction::Attack(0), &mut dice)
            .expect("Attack(0) valide tant que le combat continue");
        log.extend(messages);
    }
    (combat.state(), log)
}

#[test]
fn seeded_dice_sequence_is_reproducible() {
    let mut a = Dice::new(StdRng::seed_from_u64(42));
    let mut b = Dice::new(StdRng::seed_from_u64(42));
    for _ in 0..100 {
        assert_eq!(a.d20(), b.d20());
    }
}

#[test]
fn seeded_combat_is_reproducible() {
    assert_eq!(play_seeded(42), play_seeded(42));
    // Un autre seed peut changer le déroulé, mais pas les règles.
    let (state, _) = play_seeded(7);
    assert!(matches!(state, CombatState::Victory | CombatState::Defeat));
}
```

> **À consulter** : la FAQ (§15) résume ce choix (« Comment rendre les combats reproductibles ? »).

### 9.4 Test d'intégration — `tests/game_flow.rs`

Le fichier contient cinq scénarios. Voici le premier, en extrait :

```rust
// tests/game_flow.rs — utilise la bibliothèque `rust_tale` (src/lib.rs)
use std::io::Cursor;

use rust_tale::game::Game;

#[test]
fn full_scenario_look_inventory_quit() {
    let input = Cursor::new("look\ninventory\nquit\n");
    let mut output = Vec::new();

    let mut game = Game::new_seeded(42); // pas de combat dans ce scénario
    game.run_with(input, &mut output).unwrap();

    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("Village"));       // rendu du lieu de départ
    assert!(text.contains("Inventaire"));    // en-tête de la liste du sac
    assert!(text.contains("Épée rouillée")); // objet de départ
    assert!(text.contains("Potion de soin"));
}
```

**Sortie attendue (extraits)** : le rendu initial affiche le nom du lieu (« Village »), ses sorties (`est`, `sud`) et les PV/niveau ; la commande `inventory` affiche le titre « Inventaire », la liste numérotée 0-based du sac et l'équipement (« Épée rouillée » et les deux « Potion de soin »). `quit` termine la boucle sans erreur.

> **Prérequis d'architecture** : ce test importe `rust_tale::…`, donc il dépend de `src/lib.rs` créé en Phase 0 (AD-10). `tests/game_flow.rs` est livré en Phase 4 (§8). Aucun accès OS n'est nécessaire : l'I/O est injectée via `Cursor` et le RNG est seedé.

### 9.5 Doc tests

Tout exemple dans une doc comment `///` est compilé et exécuté par `cargo test` :

```rust
/// Soigne sans dépasser le maximum.
///
/// ```
/// # use rust_tale::traits::Entity;
/// # struct Dummy { hp: u32, max_hp: u32 }
/// # impl Entity for Dummy {
/// #     fn name(&self) -> &str { "Dummy" }
/// #     fn max_hp(&self) -> u32 { self.max_hp }
/// #     fn current_hp(&self) -> u32 { self.hp }
/// #     fn current_hp_mut(&mut self) -> &mut u32 { &mut self.hp }
/// # }
/// let mut d = Dummy { hp: 10, max_hp: 20 };
/// d.take_damage(5);       // méthode par défaut du trait Entity
/// assert_eq!(d.current_hp(), 5);
/// d.heal(1_000);
/// assert_eq!(d.current_hp(), 20);
/// ```
pub fn heal(&mut self, amount: u32) { /* ... */ }
```

L'intérêt est double : le lecteur de la documentation voit un exemple garanti juste, et un exemple devenu faux fait échouer `cargo test` — la documentation ne peut pas mentir.

### 9.6 Discipline

Cinq règles gardent la suite de tests utile dans le temps :

1. **Écris le test avant ou en même temps que la fonction** — un TDD léger, sans formalisme.
2. **Un test ne vérifie qu'une seule chose** : une assertion principale, quitte à la décomposer en plusieurs tests.
3. **Teste systématiquement les cas limites** : zéro, maximum, débordement, collection vide, index invalide.
4. **N'écris jamais un test dont le résultat dépend de l'ordre d'itération d'une `HashMap`** — utilise un `BTreeMap` ou trie explicitement.
5. **Réserve `#[should_panic]` aux invariants documentés** ; partout ailleurs, préfère une valeur de retour vérifiée.

> **À consulter** : la checklist anti-piège avant commit (§12.7) reprend cette discipline, et le journal (§17) te permet de cocher chaque phase dont les tests passent.

---

## 10. Conventions de code

Cette section fixe les règles de nommage, de commentaires, de formatage et de documentation appliquées dans tout le dépôt — les mêmes que celles que clippy et rustfmt vérifient pour toi.

### 10.1 Nommage

Les conventions de nommage de Rust, en un coup d'œil :

| Élément | Convention | Exemple |
|---------|-----------|---------|
| Types, traits, enums | `UpperCamelCase` | `CharacterClass`, `EnemyKind` |
| Fonctions, variables, champs | `snake_case` | `take_damage`, `xp_reward` |
| Constantes | `SCREAMING_SNAKE_CASE` | `MAX_INVENTORY_CAPACITY` |
| Modules, fichiers | `snake_case` | `inventory.rs`, `quest.rs` |
| Paramètres de type | une lettre majuscule | `T`, `R: Rng` |
| Lifetimes | courte, apostrophe | `'a`, `'world` |

### 10.2 Commentaires

Deux règles gouvernent tous les commentaires du projet :

- **Tout élément public** porte une documentation `///` (rustdoc), et **tout module** commence par une doc `//!`.
- Les **marqueurs pédagogiques** (`CONCEPT`, `WHY`, `ALTERNATIVE`, `WARNING`, `EXERCICE`, `RUST BOOK`, présentés en §0.3) structurent les commentaires de jeu ; la table §14 relie le marqueur `RUST BOOK` aux chapitres du livre.
- **Pas de commentaire qui paraphrase le code** (`i += 1; // incrémente i` ❌) : ce qui se lit ne se commente pas.
- On commente le **pourquoi**, jamais le quoi.

### 10.3 `rustfmt` et `clippy`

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

> **À consulter** : les lints attrapent des erreurs de forme ; les pièges de fond (clone réflexe, `unwrap()`, `Rc<RefCell>`) sont au §12, et la checklist §12.7 les résume avant chaque commit.

### 10.4 Documentation

```bash
cargo doc --open --document-private-items
```

Chaque module et type public doit avoir :

1. une phrase de résumé ;
2. une section `# Exemples` quand c'est utile ;
3. une section `# Erreurs` pour les `Result` ;
4. les références `CONCEPT`/`RUST BOOK` si pertinent.

---

## 11. Lire les erreurs du compilateur

Le compilateur Rust est un professeur. Face à une erreur, lis **le premier** message — les suivants sont souvent de simples conséquences — puis les suggestions (`help:`), puis la ligne pointée. Le tableau ci-dessous récapitule les erreurs que tu rencontreras le plus dans ce projet.

| Code | Nom | Cause typique | Correctif |
|------|-----|---------------|-----------|
| `E0382` | use of moved value | valeur utilisée après un move | emprunter (`&`), cloner, réordonner |
| `E0502` | borrow conflict (immut + mut) | lecture et écriture simultanées | réduire la portée, cloner, champs disjoints |
| `E0499` | two mutable borrows | deux `&mut` sur la même valeur | un seul à la fois, `split_at_mut`, `get_disjoint_mut` |
| `E0106` | missing lifetime specifier | retour de référence ambigu | annoter `<'a>` ou retourner une valeur possédée |
| `E0277` | trait bound not satisfied | type sans le trait requis | implémenter le trait, corriger la borne |
| `E0038` | trait not object-safe | méthode générique, `Self` en retour | rendre la méthode object-safe (`&dyn Trait` en paramètre, `where Self: Sized`) ou renoncer à `dyn` pour ce trait |
| `E0119` | conflicting implementations | deux impls incompatibles | newtype, spécialiser, retirer un impl |
| `E0308` | mismatched types | types incompatibles | lire `expected` / `found`, corriger |
| `E0599` | no method found | trait non importé, méthode absente | `use` le trait, vérifier l'impl |
| `E0507` | cannot move out of borrowed content | déplacement derrière `&` | `clone()`, `std::mem::take`, `Option::take` |
| `E0658` | unstable feature | API nightly | utiliser une alternative stable |

> **Note de version** : `get_disjoint_mut` (Rust 1.86) et l'upcasting de trait objects (`&dyn Sub` vers `&dyn Super`, 1.86) ne sont pas disponibles sur rustc 1.85. Le guide demande rustc ≥ 1.85 (édition 2024) et **recommande 1.86** pour ces deux API ; sur 1.85, remplace-les par `split_at_mut` et des méthodes de conversion explicites.

**Méthode de débogage d'emprunt.** Quand le borrow checker refuse, suis ces cinq étapes :

1. Repère la variable disputée : laquelle se fait emprunter deux fois ?
2. Dessine les portées : qui emprunte quoi, et jusqu'où chaque prêt vit-il ?
3. Réduis les portées (`{ }`, `let ... ;`) ou réordonne les instructions.
4. Si un `&mut` et un `&` coexistent, sépare en deux phases : lire d'abord, écrire ensuite.
5. En dernier recours, possède la donnée (`clone`, `to_owned`) — en comprenant le coût.

---

## 12. Pièges et anti-patterns

Chaque piège de cette section correspond à un réflexe hérité d'autres langages, ou à une facilité tentante. Pour chacun : le symptôme, pourquoi c'est un piège, et le remède appliqué dans ce projet.

### 12.1 « Je clone pour faire taire le compilateur »

```rust
// ❌ clone réflexe
let name = player.character.name.clone();
println!("{}", name);

// ✅ emprunt
let name = &player.character.name;
println!("{}", name);
```

Règle : **cloner quand on veut deux propriétaires indépendants**, pas pour contourner un emprunt mal placé.

### 12.2 `Rc<RefCell<T>>` partout

Le symptôme : un panic à l'exécution (`already borrowed`). La cause : des données partagées et mutables, là où un seul propriétaire suffirait. Les remèdes sont architecturaux : champs disjoints, identifiants, passage explicite de `&mut`, `split_at_mut`.

### 12.3 Types « stringly-typed »

```rust
// ❌ chaînes magiques
fn damage(kind: &str) -> u32 {
    match kind { "fire" => 10, "ice" => 8, _ => 0 }
}

// ✅ enum
enum Element { Fire, Ice, Poison }

fn damage(kind: Element) -> u32 {
    match kind { Element::Fire => 10, Element::Ice => 8, Element::Poison => 4 }
}
```

Le compilateur vérifie l'exhaustivité ; les fautes de frappe disparaissent.

**Nuance assumée dans ce projet** : pour rester lisible, les noms d'objets et de PNJ traversent encore certaines frontières sous forme de chaînes (`GameEvent::ItemGained(String)`, `ObjectiveTarget::Collect { item_name: String }`, `Command::Talk(String)`). C'est un compromis pédagogique, pas une recommandation générale : les constantes `POTION_NAME`, `MOON_HERB_NAME` et `CRYPT_KEY_NAME` définies dans `items/mod.rs` évitent les fautes de frappe, `Command::Talk` est résolu en `NpcId` via le monde, et une extension rigoureuse remplacerait `item_name: String` par un `ItemId` (newtype) ou un enum d'objets. Les types fermés du jeu (classes, ennemis, directions, slots, états de quête) sont bien des enums.

### 12.4 Abstractions prématurées

Ne crée pas de trait avant d'avoir **deux implémentations réelles** : un trait à une seule implémentation ajoute de l'indirection sans bénéfice. Exceptions admises : les contrats de test (mocking), et le trait public destiné à recevoir des implémentations derrière un trait object — c'est le cas de `Consumable`, qui n'a qu'une implémentation concrète (`Potion`) mais sert de contrat ouvert pour tout futur consommable (§3.9, §6.4).

### 12.5 `unwrap()` dans le code de jeu

```rust
// ❌ panic si l'inventaire est vide
let item = inventory.remove(0).unwrap();

// ✅ erreur typée propagée
let item = inventory.remove(0)?;
```

`unwrap()` reste acceptable dans les tests et pour les invariants démontrés (`expect("invariant : …")`).

### 12.6 Combattre le borrow checker par l'architecture

Quand l'emprunt bloque, se demander :
- La donnée devrait-elle être **possédée ailleurs** ?
- Peut-on **séparer** en deux structures ?
- Peut-on **copier un ID** plutôt qu'emprunter l'objet ?
- Les emprunts peuvent-ils être **séquentiels** plutôt que simultanés ?

C'est presque toujours un problème de **répartition des données**, pas de syntaxe.

### 12.7 Checklist anti-piège avant commit

- [ ] Aucun `unwrap()` hors tests.
- [ ] Aucun `clone()` sans justification.
- [ ] Aucun `RefCell` sans commentaire `WHY`.
- [ ] Erreurs typées, pas de `String` d'erreur ad hoc.
- [ ] `cargo clippy --all-targets -- -D warnings` propre.
- [ ] Tests des cas limites écrits.

---

## 13. Glossaire

Les termes techniques utilisés dans le guide, regroupés par thème :

### Ownership et mémoire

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

### Traits et génériques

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

### Organisation

| Terme | Définition |
|-------|-----------|
| **Crate** | Unité de compilation (binaire ou bibliothèque). |
| **Module** | Espace de noms et frontière de visibilité. |
| **Prelude** | Module de ré-exports courants. |
| **Visibility** | `pub`, `pub(crate)`, `pub(super)`, privé par défaut. |
| **Feature** | Option de compilation d'un crate (Cargo). |
| **DTO** | *Data Transfer Object* : structure de données pour la persistance. |
| **ADR** | *Architecture Decision Record* : décision d'architecture documentée. |

### Erreurs et tests

| Terme | Définition |
|-------|-----------|
| **Result** | Enum `Ok(T)` ou `Err(E)` pour les opérations faillibles. |
| **Option** | Enum `Some(T)` ou `None` pour l'absence de valeur. |
| **`?`** | Opérateur de propagation d'erreur (retour anticipé). |
| **Panic** | Erreur irrécupérable ; doit rester exceptionnelle. |
| **Doc test** | Exemple de documentation compilé et exécuté par `cargo test`. |
| **Seed** | Graine d'un générateur aléatoire, pour des tests déterministes. |

---

## 14. Correspondance avec le Rust Book

Chaque chapitre du Rust Book, relié à la fiche du guide qui le traite et au fichier du code qui l'illustre :

| Chapitre du Rust Book | Où dans ce guide | Où dans le code |
|-----------------------|------------------|-----------------|
| 3. Common Programming Concepts | §3.4, §3.6 | partout |
| 4. Ownership, References, Slices | §3.1, §3.2 | `inventory.rs`, `combat.rs`, `examples/01` |
| 5. Structs | §3.4 | `entity.rs`, `items/*` |
| 6. Enums & Pattern Matching | §3.5, §3.6 | `input.rs`, `quest.rs`, `combat.rs` |
| 7. Modules | §3.10 | arborescence `src/` |
| 8. Collections | §3.12, §6.8, §6.11 | `inventory.rs`, `world.rs` |
| 9. Error Handling | §3.11 | `errors.rs`, `examples/06` |
| 10.1 Generics | §3.8 | `dice.rs`, `game/mod.rs`, `examples/04` |
| 10.2 Traits | §3.7 | `traits/*`, `examples/03` |
| 10.3 Lifetimes | §3.3 | `world.rs`, `examples/05` |
| 11. Testing | §9 | `#[cfg(test)]`, `tests/game_flow.rs` |
| 12. I/O Project | §6.12 | `main.rs`, `game/mod.rs` |
| 13. Iterators & Closures | §6.8, §6.10 | `inventory.rs`, `quest.rs` |
| 15. Smart Pointers | §3.9, §3.13 | `Box<dyn Trait>`, mention `Rc<RefCell>` |
| 16. Fearless Concurrency | *(hors périmètre)* | — |
| 18. Object-Oriented Programming Features | §2, §3.9 | `traits/*`, `items/mod.rs` |
| 19. Patterns | §3.6 | `input.rs`, `combat.rs`, `quest.rs` |
| Appendix C. Derivable Traits | §3.12 | `items/*`, `entity.rs` |

> **Numérotation** : table de l'édition actuelle du Rust Book, où le chapitre 17 est consacré à l'asynchronisme. Dans les éditions plus anciennes, la POO était le chapitre 17 et les patterns le chapitre 18.

---

## 15. FAQ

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
Parce qu'elles référencent des identifiants (`LocationId`, `NpcId`) au lieu d'emprunter le monde : moins de contraintes, et une sauvegarde simple. Les lifetimes sont pratiquées ailleurs, là où elles sont naturelles (§3.3).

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

## 16. Auto-évaluation

Après chaque phase, vérifie que tu sais répondre **sans regarder le code** :

### Ownership et borrowing

1. Pourquoi `let b = a;` invalide-t-il `a` pour un `String` mais pas pour un `u32` ?
2. Combien de `&mut T` simultanés sont autorisés ? Et de `&T` ?
3. Pourquoi passer `&mut player` à une méthode appelée sur `player.inventory` échoue-t-il, et comment `Player::equip_item` résout-il le conflit ?
4. Quand une lifetime explicite est-elle nécessaire ?

### Traits et génériques

5. Quelle est la différence entre une méthode par défaut et une méthode requise ?
6. Pourquoi une méthode générique dans un trait empêche-t-elle `Box<dyn Trait>` ?
7. Que signifie `where Self: Sized` ?
8. Quand préférer un enum à `dyn Trait` ?

### Enums et matching

9. Pourquoi `Option<T>` est-il préférable à `null` ?
10. Que se passe-t-il si un `match` oublie un variant ?
11. Différence entre `if let` et `match` ?

### Erreurs

12. Quand utiliser `panic!` plutôt que `Result` ?
13. Que fait `?` exactement ? Quel trait est requis ?
14. Pourquoi `#[from]` simplifie-t-il la propagation ?

### Architecture

15. Pourquoi `Player` contient-il `Character` au lieu d'en hériter ?
16. Pourquoi l'inventaire ne contient-il pas des `&dyn Item` ?
17. Pourquoi `Game` possède-t-il toutes les données au lieu de les partager ?

**Réponses** : relire les sections §3.1 à §3.13 et §5.4.

---

## 17. Journal de progression

Coche au fur et à mesure : c'est ta trace personnelle de progression, phase par phase.

### Phase 0 — Mise en place
- [ ] `Cargo.toml` à jour
- [ ] Arborescence créée, `src/lib.rs` + modules déclarés dans la lib
- [ ] `main.rs` minimal (stub)
- [ ] `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` ✅

### Phase 1 — Fondations
- [ ] `errors.rs`
- [ ] `traits/entity.rs`
- [ ] `traits/combatant.rs`
- [ ] `traits/item.rs` (dont `ItemBlueprint`)
- [ ] `traits/dynamic.rs`
- [ ] `systems/dice.rs` + tests déterministes
- [ ] `prelude.rs` (squelette)
- [ ] `examples/01_ownership.rs`
- [ ] `examples/03_traits.rs`
- [ ] `cargo test` ✅

### Phase 2 — Entités, objets et inventaire
- [ ] `game/inventory.rs` + tests
- [ ] `game/entity.rs` (Character, Player, Enemy, Npc)
- [ ] `items/weapon.rs`
- [ ] `items/armor.rs`
- [ ] `items/amulet.rs`
- [ ] `items/consumable.rs`
- [ ] `items/quest_item.rs`
- [ ] `items/mod.rs` (InventoryItem, noms canoniques, blueprints)
- [ ] Level-up, équipement, soin + tests
- [ ] `examples/02_structs_enums.rs`
- [ ] `cargo test` ✅

### Phase 3 — Systèmes
- [ ] `game/combat.rs` + tests seedés
- [ ] `game/quest.rs` + tests
- [ ] `game/world.rs` + tests
- [ ] `examples/04_generics_vs_dyn.rs`
- [ ] `examples/05_lifetimes.rs`
- [ ] `cargo test` ✅

### Phase 4 — Boucle de jeu
- [ ] `systems/input.rs` + tests
- [ ] `game/mod.rs` (Game, boucle)
- [ ] `prelude.rs` complété
- [ ] `main.rs` branché sur la lib et l'I/O réelle
- [ ] `examples/06_errors.rs`
- [ ] `tests/game_flow.rs`
- [ ] Partie jouable ✅

### Phase 5 — Sauvegarde et polish
- [ ] `systems/save.rs` (DTO, blueprints) + `Game::to_save`/`from_save`
- [ ] Commande `save` + chargement au démarrage
- [ ] Test aller-retour sauvegarde
- [ ] `README.md`
- [ ] `cargo clippy --all-targets -- -D warnings` ✅
- [ ] `cargo doc` sans warning ✅

---

> **Fin du document.** Le programme décrit ici est entièrement implémenté dans ce dépôt : lance-le avec `cargo run`, relis ce guide au fil du code, et coche le journal au fil de tes propres relectures.
