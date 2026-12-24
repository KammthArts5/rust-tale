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

Le guide est découpé en **un fichier par chapitre** sous [`guide/`](guide/) ; cette page reste le point d'entrée. Les renvois `§X.Y` du texte pointent vers le fichier et la section concernés.

- [§0. Comment utiliser ce guide](#sec-0) — cette page
- [§1. Mise en place](guide/01-mise-en-place.md)
- [§2. Rust et la POO](guide/02-rust-et-la-poo.md)
- [§3. Concepts Rust illustrés](guide/03-concepts-rust.md)
  - [3.1 Ownership — le socle](guide/03-concepts-rust.md#sec-3.1)
  - [3.2 Borrowing — prêter sans donner](guide/03-concepts-rust.md#sec-3.2)
  - [3.3 Lifetimes — des références qui restent valides](guide/03-concepts-rust.md#sec-3.3)
  - [3.4 Structs et `impl`](guide/03-concepts-rust.md#sec-3.4)
  - [3.5 Enums — des types somme](guide/03-concepts-rust.md#sec-3.5)
  - [3.6 Pattern matching](guide/03-concepts-rust.md#sec-3.6)
  - [3.7 Traits — les contrats](guide/03-concepts-rust.md#sec-3.7)
  - [3.8 Generics — le polymorphisme à coût nul](guide/03-concepts-rust.md#sec-3.8)
  - [3.9 Trait objects — le polymorphisme dynamique](guide/03-concepts-rust.md#sec-3.9)
  - [3.10 Modules et visibilité](guide/03-concepts-rust.md#sec-3.10)
  - [3.11 Gestion d'erreurs](guide/03-concepts-rust.md#sec-3.11)
  - [3.12 Derive et traits standards](guide/03-concepts-rust.md#sec-3.12)
  - [3.13 Interior mutability — et pourquoi on l'évite ici](guide/03-concepts-rust.md#sec-3.13)
  - [3.14 Récapitulatif : concept → fichier → exemple](guide/03-concepts-rust.md#sec-3.14)
- [§4. Exemples pédagogiques](guide/04-exemples-pedagogiques.md)
  - [4.1 Pourquoi des exemples séparés ?](guide/04-exemples-pedagogiques.md#sec-4.1)
  - [4.2 Contenu des exemples](guide/04-exemples-pedagogiques.md#sec-4.2)
  - [4.3 Exemple type — `04_generics_vs_dyn.rs`](guide/04-exemples-pedagogiques.md#sec-4.3)
  - [4.4 Les exercices disséminés dans le code](guide/04-exemples-pedagogiques.md#sec-4.4)
- [§5. Conception du jeu](guide/05-conception-du-jeu.md)
  - [5.1 Boucle de gameplay](guide/05-conception-du-jeu.md#sec-5.1)
  - [5.2 Classes et statistiques](guide/05-conception-du-jeu.md#sec-5.2)
  - [5.3 Progression](guide/05-conception-du-jeu.md#sec-5.3)
  - [5.4 Combat](guide/05-conception-du-jeu.md#sec-5.4)
  - [5.5 Objets et équipement](guide/05-conception-du-jeu.md#sec-5.5)
  - [5.6 Monde et exploration](guide/05-conception-du-jeu.md#sec-5.6)
  - [5.7 Quêtes](guide/05-conception-du-jeu.md#sec-5.7)
  - [5.8 Ennemis et PNJ](guide/05-conception-du-jeu.md#sec-5.8)
  - [5.9 Sauvegarde](guide/05-conception-du-jeu.md#sec-5.9)
  - [5.10 Périmètre MVP vs extensions](guide/05-conception-du-jeu.md#sec-5.10)
- [§6. Architecture du projet](guide/06-architecture.md)
  - [6.1 Arborescence](guide/06-architecture.md#sec-6.1)
  - [6.2 Graphe de dépendances (conceptuel)](guide/06-architecture.md#sec-6.2)
  - [6.3 Rôle de chaque fichier](guide/06-architecture.md#sec-6.3)
  - [6.4 Décisions d'architecture (ADR condensés)](guide/06-architecture.md#sec-6.4)
- [§7. Spécifications des modules](guide/07-specifications/README.md)
  - [7.1 `errors.rs`](guide/07-specifications/07.01-errors.md)
  - [7.2 `traits/entity.rs`](guide/07-specifications/07.02-traits-entity.md)
  - [7.3 `traits/combatant.rs`](guide/07-specifications/07.03-traits-combatant.md)
  - [7.4 `traits/item.rs`](guide/07-specifications/07.04-traits-item.md)
  - [7.5 `traits/dynamic.rs`](guide/07-specifications/07.05-traits-dynamic.md)
  - [7.6 `items/`](guide/07-specifications/07.06-items.md)
  - [7.7 `game/entity.rs`](guide/07-specifications/07.07-game-entity.md)
  - [7.8 `game/inventory.rs`](guide/07-specifications/07.08-game-inventory.md)
  - [7.9 `game/combat.rs`](guide/07-specifications/07.09-game-combat.md)
  - [7.10 `game/quest.rs`](guide/07-specifications/07.10-game-quest.md)
  - [7.11 `game/world.rs`](guide/07-specifications/07.11-game-world.md)
  - [7.12 `game/mod.rs` — `Game`](guide/07-specifications/07.12-game-mod.md)
  - [7.13 `systems/dice.rs`](guide/07-specifications/07.13-systems-dice.md)
  - [7.14 `systems/input.rs`](guide/07-specifications/07.14-systems-input.md)
  - [7.15 `systems/save.rs`](guide/07-specifications/07.15-systems-save.md)
  - [7.16 `lib.rs`, `main.rs` et `prelude.rs`](guide/07-specifications/07.16-lib-main-prelude.md)
- [§8. Plan d'implémentation](guide/08-plan-implementation.md)
- [§9. Stratégie de tests](guide/09-strategie-de-tests.md)
- [§10. Conventions de code](guide/10-conventions-de-code.md)
- [§11. Lire les erreurs du compilateur](guide/11-erreurs-compilateur.md)
- [§12. Pièges et anti-patterns](guide/12-pieges-et-anti-patterns.md)
- [§13. Glossaire](guide/13-glossaire.md)
- [§14. Correspondance avec le Rust Book](guide/14-correspondance-rust-book.md)
- [§15. FAQ](guide/15-faq.md)
- [§16. Auto-évaluation](guide/16-auto-evaluation.md)
- [§17. Journal de progression](guide/17-journal-de-progression.md)

---

**Le projet en deux mots.** Ce dépôt contient un **RPG en ligne de commande** : tu joues Aria, une guerrière qui explore six zones (Village, Forêt, Routes, Ruines, Cavernes, Donjon), combat gobelins, loups et autres créatures au tour par tour, équipe son inventaire, accomplit deux quêtes, et finit par affronter le Dragon de cendre — le tout au clavier, avec des commandes texte (`look`, `go nord`, `attack 0`…).

Mais ce RPG est avant tout un **prétexte pédagogique** : il sert de support concret pour apprendre Rust, et en particulier « faire de la POO en Rust » — composition plutôt qu'héritage, traits plutôt qu'interfaces, ownership et borrowing, génériques et trait objects. Chaque règle du jeu illustre un concept du langage, et le code est abondamment commenté pour lier les deux. Le guide que tu lis décrit ce programme pas à pas ; le code, entièrement implémenté, vit dans ce dépôt.

---

**La structure du guide, et pourquoi.** Au-delà de la table des matières, voici comment les dix-huit sections s'organisent et pourquoi elles se suivent dans cet ordre.

- **Poser le cadre ([§0](#sec-0) à [§2](guide/02-rust-et-la-poo.md)).** [§0](#sec-0) te donne le mode d'emploi — les six phases, deux parcours de lecture, les conventions de commentaires et les commandes Cargo utiles —, [§1](guide/01-mise-en-place.md) vérifie tes outils et fixe la structure de dossiers visée, et [§2](guide/02-rust-et-la-poo.md) déplace le regard : la POO en Rust ne passe pas par l'héritage, mais par la composition, les traits et le polymorphisme assuré par les génériques ou `dyn Trait`.
- **Apprendre les concepts ([§3](guide/03-concepts-rust.md) et [§4](guide/04-exemples-pedagogiques.md)).** [§3](guide/03-concepts-rust.md) réunit treize fiches courtes, chacune illustrée par un extrait du projet et reliée au fichier réel où le concept vit, puis un récapitulatif ([§3.14](guide/03-concepts-rust.md#sec-3.14)) qui relie chaque concept à ses fichiers et à l'exemple qui le démontre ; [§4](guide/04-exemples-pedagogiques.md) isole les mêmes notions dans des exemples autonomes exécutables (`cargo run --example …`), dont l'exemple type est reproduit en [§4.3](guide/04-exemples-pedagogiques.md#sec-4.3).
- **Concevoir le jeu ([§5](guide/05-conception-du-jeu.md) à [§7](guide/07-specifications/README.md)).** [§5](guide/05-conception-du-jeu.md) fixe les règles — boucle de jeu, classes, progression, combat, objets, monde, quêtes, sauvegarde — et délimite le périmètre du MVP ; [§6](guide/06-architecture.md) en tire l'architecture (arborescence, dépendances entre modules, décisions d'architecture) ; [§7](guide/07-specifications/README.md) détaille l'API publique et les choix d'implémentation module par module. C'est le cœur conceptuel du guide : les règles du jeu expliquent pourquoi le code est découpé ainsi.
- **Construire ([§8](guide/08-plan-implementation.md) à [§10](guide/10-conventions-de-code.md)).** [§8](guide/08-plan-implementation.md) découpe la réalisation en six phases compilables et testables, avec pour chacune les fichiers, les concepts et le critère d'acceptation ; [§9](guide/09-strategie-de-tests.md) explique comment les tests sont organisés (pyramide, RNG déterministe, test d'intégration, doc tests) ; [§10](guide/10-conventions-de-code.md) fixe les conventions de nommage, de commentaire, de formatage et de documentation que clippy et rustfmt vérifient.
- **Consulter ([§11](guide/11-erreurs-compilateur.md) à [§17](guide/17-journal-de-progression.md)).** [§11](guide/11-erreurs-compilateur.md) apprend à lire les erreurs du compilateur, [§12](guide/12-pieges-et-anti-patterns.md) recense les pièges classiques et leurs remèdes, [§13](guide/13-glossaire.md) définit le vocabulaire technique, [§14](guide/14-correspondance-rust-book.md) relie chaque chapitre du Rust Book à une fiche et à un fichier, [§15](guide/15-faq.md) répond aux questions fréquentes, [§16](guide/16-auto-evaluation.md) propose une auto-évaluation par thème et [§17](guide/17-journal-de-progression.md) un journal de progression à cocher. Ces chapitres sont faits pour être feuilletés régulièrement, pas seulement à la fin.

L'ordre est délibéré. Les concepts ([§3](guide/03-concepts-rust.md)) précèdent les exemples autonomes ([§4](guide/04-exemples-pedagogiques.md)) : chaque notion Rust s'apprend sur un extrait court, puis se met en pratique dans un exemple exécutable. Viennent ensuite les règles du jeu ([§5](guide/05-conception-du-jeu.md)), l'architecture ([§6](guide/06-architecture.md)) et les spécifications ([§7](guide/07-specifications/README.md)), qui montrent comment ces règles se traduisent en modules ; chaque phase du plan de construction ([§8](guide/08-plan-implementation.md)) s'appuie ensuite sur les tests ([§9](guide/09-strategie-de-tests.md)) et les conventions ([§10](guide/10-conventions-de-code.md)).

Enfin, ne garde pas les sections 11 à 17 pour la fin et n'hésite pas à y sauter régulièrement, même en cours de lecture ou de code : elles sont faites pour être consultées par petits bouts. Quand une erreur pointe, qu'un terme échappe ou qu'une question se pose, le glossaire ([§13](guide/13-glossaire.md)), la correspondance avec le Rust Book ([§14](guide/14-correspondance-rust-book.md)), les pièges ([§12](guide/12-pieges-et-anti-patterns.md)) ou la FAQ ([§15](guide/15-faq.md)) répondent souvent en quelques lignes. Les deux parcours de [§0.2](#sec-0.2) déclinent cette carte selon que tu préfères comprendre avant de coder ou apprendre au fil du code.

---

## <a id="sec-0"></a>0. Comment utiliser ce guide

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

### <a id="sec-0.2"></a>0.2 Deux façons de lire ce document

Tu peux lire ce guide de deux façons ; choisis celle qui te ressemble, et n'hésite pas à mélanger.

**Parcours A — lire le guide avant de coder (recommandé).** Lis d'abord les sections 1 à 6 : tu auras une carte mentale complète du projet, concepts et exemples compris. Ensuite, survole les sections 7 et 8. Quand tu passes à l'implémentation, garde le guide ouvert et relis les fiches de la section 3 en même temps que le fichier de code correspondant.

**Parcours B — apprendre au fil du code.** Commence par la Phase 0 (mise en place : `Cargo.toml` et arborescence, [§8](guide/08-plan-implementation.md)), puis enchaîne directement sur la Phase 1 ; lis ensuite les fiches de la section 3 au fur et à mesure des concepts que tu rencontres ([§3.1](guide/03-concepts-rust.md#sec-3.1), [§3.4](guide/03-concepts-rust.md#sec-3.4), [§3.7](guide/03-concepts-rust.md#sec-3.7), [§3.11](guide/03-concepts-rust.md#sec-3.11)…). Chaque module de la section 7 indique quels concepts il illustre : tu sauras donc toujours quelle fiche ouvrir. À chaque phase, le tableau de bord du [§8](guide/08-plan-implementation.md) indique aussi quel exemple exécutable du [§4](guide/04-exemples-pedagogiques.md) lancer pour mettre la notion en pratique.

### <a id="sec-0.3"></a>0.3 Conventions de commentaires dans le code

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

Voici un extrait du trait `Entity` commenté selon ces conventions — la définition canonique complète est en [§7.2](guide/07-specifications/07.02-traits-entity.md), et sa syntaxe (`trait`, méthode par défaut, `&self`) est expliquée en [§3.7](guide/03-concepts-rust.md#sec-3.7).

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

### <a id="sec-0.4"></a>0.4 Commandes utiles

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
cargo doc --no-deps --open            # documentation HTML du crate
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

> **À consulter** : les codes d'erreur de ce tableau (`E0382`, `E0502`…) sont détaillés au [§11](guide/11-erreurs-compilateur.md), et les pièges qu'ils illustrent sont regroupés par thème au [§12](guide/12-pieges-et-anti-patterns.md).

---

**Pour commencer** : [§1. Mise en place](guide/01-mise-en-place.md) →
