[← Sommaire](../GUIDE.md)

# 15. FAQ

Les questions que tu te poses en lisant le code ou en étendant le jeu, regroupées par thème. Les réponses sont volontairement courtes et renvoient aux fiches détaillées ; si une question t'ouvre un nouveau chantier, commence par le [§8](08-plan-implementation.md) et la checklist du [§12.7](12-pieges-et-anti-patterns.md#sec-12.7).

## <a id="sec-15.1"></a>15.1 Conception et POO

### Pourquoi pas de classes ?

Une classe mélange données, comportement et héritage. Rust sépare : `struct` (données), `impl` (comportement), `trait` (contrat), composition (réutilisation). Résultat : pas de hiérarchies fragiles, pas de « diamond problem ». Voir le [§2](02-rust-et-la-poo.md) et les ADR du [§6.4](06-architecture.md#sec-6.4).

### Comment Rust-Tale fait-il de la POO sans héritage ?

Par **composition + délégation** : `Player` et `Enemy` contiennent un `Character` (les données) et implémentent `Entity` / `Combatant` en déléguant explicitement. Les comportements communs vivent dans les méthodes par défaut des traits (`take_damage`, `heal`, `crit_chance`), pas dans une super-classe. Détails : [§3.7](03-concepts-rust.md#sec-3.7), [§6.4](06-architecture.md#sec-6.4), [§7.7](07-specifications/07.07-game-entity.md).

### Pourquoi `Box<dyn Trait>` et pas `dyn Trait` tout seul ?

`dyn Trait` est un DST — un type de taille inconnue à la compilation : on ne peut pas le poser sur la pile ni le retourner par valeur. `Box` fournit un pointeur possédé, et `&` un simple emprunt. C'est pourquoi l'inventaire stocke `Box<dyn Equippable>` et `Box<dyn Consumable>` ([§3.9](03-concepts-rust.md#sec-3.9), [§7.6](07-specifications/07.06-items.md)).

### Quelle différence entre `impl Trait` et `dyn Trait` dans un argument ?

`fn f(x: impl Trait)` est générique : le compilateur monomorphise, donc zéro coût à l'exécution. `fn f(x: &dyn Trait)` fait un dispatch dynamique : un seul code compilé, avec un léger coût d'indirection. Seule la seconde permet une collection hétérogène. Le projet combine les deux : `run_with` est générique sur l'I/O (`impl BufRead`/`impl Write`), tandis que le changement de comportement métier passe par `Box<dyn …>` ([§3.8](03-concepts-rust.md#sec-3.8), [§3.9](03-concepts-rust.md#sec-3.9), [§4.3](04-exemples-pedagogiques.md#sec-4.3)).

### Pourquoi `self: Box<Self>` pour consommer un objet ?

Pour prendre possession de la valeur cachée derrière le pointeur. Un `self` nu est interdit sur un trait object, car sa taille est inconnue ; `Box<Self>` est le receiver compatible `dyn` adapté à ce cas. Après l'appel, le consommable est libéré : `Consumable::consume` l'exploite dans [`items/consumable.rs`](../src/items/consumable.rs) et [§7.4](07-specifications/07.04-traits-item.md).

### Pourquoi éviter `Rc<RefCell<…>>` dans le cœur du jeu ?

Parce que le jeu a un propriétaire naturel (`Game`) et que les besoins de partage se résolvent par l'architecture : découpage de champs, `&mut` passé par action, identifiants au lieu de références. `RefCell` déplace la vérification à l'exécution (risque de panic) et `Rc` introduit des cycles potentiels. Les rares cas légitimes sont discutés au [§3.13](03-concepts-rust.md#sec-3.13) et au [§12.2](12-pieges-et-anti-patterns.md#sec-12.2).

### Pourquoi les quêtes n'utilisent-elles pas de lifetimes ?

Parce qu'elles référencent des identifiants (`LocationId`, `NpcId`) au lieu d'emprunter le monde : moins de contraintes, et une sauvegarde simple. Les lifetimes sont pratiquées ailleurs, là où elles sont naturelles ([§3.3](03-concepts-rust.md#sec-3.3), [§5.7](05-conception-du-jeu.md#sec-5.7), [§7.10](07-specifications/07.10-game-quest.md)).

### Pourquoi les états sont-ils des enums plutôt que des objets « State » ?

Un enum rend les états exhaustifs et faciles à sérialiser (`CombatState`, `QuestState`) ; un pattern State à trait objects disperserait la logique dans plusieurs types et compliquerait la sauvegarde. Le projet suit en cela les conseils du Rust Book (ch. 18.3), comme résumé au [§14](14-correspondance-rust-book.md).

## <a id="sec-15.2"></a>15.2 Ownership, emprunts et types

### `String` ou `&str` ?

`&str` est un emprunt : lecture seule, pas de propriété. `String` est une chaîne possédée, donc modifiable. En pratique : les paramètres acceptent `impl Into<String>` ou `&str`, les accesseurs renvoient `&str`, et les retours construits renvoient `String`. Exemple : `Character::new(name: impl Into<String>, ...)` ([§3.1](03-concepts-rust.md#sec-3.1), [§7.7](07-specifications/07.07-game-entity.md)).

### Pourquoi `impl Into<String>` dans les constructeurs ?

Parce que l'appelant peut passer soit un `&str` (copié en `String`), soit déjà une `String` (déplacée), sans que le constructeur ait à écrire deux versions. C'est un paramètre générique résolu à la compilation, et le corps fait simplement `name.into()` ([§3.8](03-concepts-rust.md#sec-3.8)).

### Quand `clone()` est-il acceptable ?

Quand deux propriétaires indépendants sont réellement nécessaires (construire un DTO de sauvegarde, renvoyer une `String` neuve comme `Item::description`, comparer deux états dans un test), ou pour simplifier un prototype. Jamais pour « faire taire » le borrow checker sans comprendre pourquoi il se plaint ([§12.1](12-pieges-et-anti-patterns.md#sec-12.1)).

### Comment `Player::equip_item` évite-t-il le conflit d'emprunt ?

En découpant les champs de `Player` : `let Player { character, inventory, .. } = self;` donne deux emprunts disjoints (`&character.name` et `&mut inventory`). Le borrow checker voit deux champs différents au lieu d'un `&mut self` global. Détails : [§11.2](11-erreurs-compilateur.md#sec-11.2), [§12.6](12-pieges-et-anti-patterns.md#sec-12.6), [§7.7](07-specifications/07.07-game-entity.md).

### Pourquoi des newtypes `LocationId`, `NpcId` et `QuestId` ?

Pour que le compilateur distingue les identifiants : impossible de passer un `LocationId` là où un `NpcId` est attendu, ou un index de sac à la place d'un `QuestId`. Ça documente aussi les signatures (`World::location(&self, id: LocationId)`). Voir [§7.10](07-specifications/07.10-game-quest.md), [§7.11](07-specifications/07.11-game-world.md) et la fiche [§3.4](03-concepts-rust.md#sec-3.4).

### Pourquoi `EquipmentSlot` dérive-t-il `Ord` ?

Parce que l'équipement est stocké dans un `BTreeMap<EquipmentSlot, _>` : l'ordre d'itération est alors stable (affichage, sauvegarde JSON, tests), contrairement à `HashMap`. Le dérivé `Ord` suit l'ordre de déclaration des variantes ([§7.4](07-specifications/07.04-traits-item.md), [§7.8](07-specifications/07.08-game-inventory.md)).

### Pourquoi borner les PV après un changement d'équipement ?

Parce que `max_hp()` dépend des bonus de l'amulette. Retirer l'amulette peut faire baisser le maximum sous les PV courants ; `equip_item` et `unequip_slot` ramènent donc `hp` à `max_hp()` avec `.min(...)`. Le level-up, lui, remplit les PV au maximum effectif ([§5.2](05-conception-du-jeu.md#sec-5.2), [§7.7](07-specifications/07.07-game-entity.md)).

### Pourquoi tous les index de commande sont-ils à base 0 ?

Parce que c'est l'index Rust naturel (`Vec::get`, `remove`), sans conversion mentale entre l'affichage et le code. L'interface affiche donc les objets à partir de `0` et les tests vérifient ce contrat ([§5.1](05-conception-du-jeu.md#sec-5.1), [§7.14](07-specifications/07.14-systems-input.md)).

## <a id="sec-15.3"></a>15.3 Erreurs et robustesse

### Pourquoi `thiserror` et pas `anyhow` ?

`thiserror` définit des **types d'erreur** précis dans le cœur du jeu (récupérables, matchables) : `InventoryError::Full`, `SaveError::InvalidData`, etc. `anyhow` est pratique pour les applications jetables, mais efface les types. On peut l'utiliser plus tard pour les binaires, pas pour la logique testable ([§3.11](03-concepts-rust.md#sec-3.11), [§7.1](07-specifications/07.01-errors.md)).

### Pourquoi un alias `Result<T>` local, et quel est le piège ?

`errors::Result<T>` abrège `std::result::Result<T, GameError>`, ce qui allège les signatures de la couche orchestration. Le piège : dans un module qui importe cet alias, écrire `Result<A, B>` à deux paramètres échoue ; il faut alors qualifier `std::result::Result<A, B>` (c'est le cas dans `systems/input.rs` et `systems/save.rs`). Voir [§7.1](07-specifications/07.01-errors.md).

### Pourquoi `ParseError` n'est-elle jamais fatale ?

Parce qu'une faute de frappe du joueur n'est pas un bug : la boucle affiche le message français, redemande une commande et continue. Seules les erreurs de sauvegarde ou d'E/S remontent jusqu'à `Result<()>` et interrompent la boucle. Voir [§5.1](05-conception-du-jeu.md#sec-5.1) et [§7.14](07-specifications/07.14-systems-input.md).

### Pourquoi `SaveError` ne contient-elle que deux variantes ?

Parce que les autres échecs sont déjà représentés par les types qui les produisent : `std::io::Error` pour le fichier, `serde_json::Error` pour le JSON, et `InvalidData(String)` pour une incohérence métier après chargement. `GameError` agrège le tout avec `#[from]` ([§7.1](07-specifications/07.01-errors.md), [§7.15](07-specifications/07.15-systems-save.md)).

### Quelle est la politique `unwrap()` / `expect()` / `panic!` ?

Aucun `unwrap()` dans le code de jeu ; chaque échec attendu remonte par `?` ou `match`. `expect("invariant : …")` est toléré après une preuve locale que l'échec est impossible (sac initial vide, index validé juste avant). `unreachable!` ne doit apparaître qu'après une validation équivalente. Dans les tests, `unwrap()` et `expect()` sont normaux : un test doit échouer bruyamment si son montage est faux ([§12.5](12-pieges-et-anti-patterns.md#sec-12.5)).

### Pourquoi les messages d'erreur sont-ils en français dans le code ?

Parce que `Display` est destiné au joueur : `#[error("inventaire plein")]` s'affiche tel quel dans la boucle. Les variantes restent en anglais (`InventoryError::Full`) pour coller aux identifiants du code ([§10.1](10-conventions-de-code.md#sec-10.1)).

## <a id="sec-15.4"></a>15.4 Données, collections et sauvegarde

### Pourquoi `Vec` pour le sac et `BTreeMap` pour l'équipement ?

Le sac est ordonné et indexé (`use 0`, `equip 1`) : `Vec<InventoryItem>` convient parfaitement et conserve l'ordre d'affichage. L'équipement est un ensemble de slots à clé stable ; `BTreeMap<EquipmentSlot, BoxedEquippable>` garantit un ordre déterministe et l'absence de doublon par slot ([§7.8](07-specifications/07.08-game-inventory.md)).

### Pourquoi `HashMap` dans `World` alors que le projet fuit le non-déterminisme ?

Parce que `World` n'itère jamais sur ses tables pour produire un affichage : il fait des recherches par `LocationId` ou `NpcId`, et l'ordre des sorties est porté par la liste `exits` de chaque `Location`. La contrainte de déterminisme s'applique à ce qui est affiché, sérialisé ou comparé dans les tests ([§7.11](07-specifications/07.11-game-world.md)).

### Pourquoi des DTO (`SaveData`, `ItemBlueprint`) plutôt que sérialiser directement les traits objects ?

Parce que `serde` ne sait pas sérialiser `Box<dyn Equippable>` : il n'existe pas de type concret à écrire, et le trait n'est pas `Serialize`. Les DTO sont des enums plats et versionnés, faciles à relire et à valider ; `Inventory::restore` et `ItemBlueprint::instantiate` reconstruisent ensuite les objets ([§5.9](05-conception-du-jeu.md#sec-5.9), [§7.15](07-specifications/07.15-systems-save.md)).

### Que sauvegarde-t-on exactement, et que recalcule-t-on ?

On sauvegarde les **stats de base** de `Character`, l'XP, le niveau, le lieu courant, `boss_defeated`, les quêtes (état + compteurs d'objectifs) et les objets (sac + équipement). On ne sauvegarde **pas** les bonus d'équipement ni les PV max effectifs : ils sont recalculés depuis `equipped` au chargement. Le combat en cours n'est pas sauvegardé non plus ([§5.9](05-conception-du-jeu.md#sec-5.9)).

### Comment `Game::from_save` valide-t-il un fichier ?

Dans l'ordre : `load` lit le JSON et vérifie la version ; `Game::from_save` valide le lieu, les quêtes et leurs objectifs, les objets de l'inventaire et de l'équipement (capacité comprise), puis reconstruit le joueur. Un fichier modifié à la main qui référence un lieu inconnu ou un slot incohérent échoue avec `SaveError::InvalidData` ([§7.12](07-specifications/07.12-game-mod.md), [§7.15](07-specifications/07.15-systems-save.md)).

### Pourquoi ne peut-on pas sauvegarder en combat ?

Parce que l'état du combat (round, log, ennemis vivants) n'est pas dans `SaveData` : sauvegarder en plein combat produirait un fichier qui recharge en exploration et permettrait de fuir artificiellement. La commande `save` répond donc « Action indisponible en combat. » ([§5.9](05-conception-du-jeu.md#sec-5.9)).

### Pourquoi les noms d'objets sont-ils encore des chaînes ?

C'est un compromis pédagogique : `ItemBlueprint::Consumable { name: String, .. }` et `ObjectiveTarget::Collect { item_name: String }` restent lisibles et faciles à sauvegarder. Les constantes `POTION_NAME`, `MOON_HERB_NAME` et `CRYPT_KEY_NAME` limitent les fautes de frappe ; une évolution rigoureuse introduirait un `ItemId` ([§12.3](12-pieges-et-anti-patterns.md#sec-12.3)).

## <a id="sec-15.5"></a>15.5 Tests, I/O et hasard

### Comment tester un jeu interactif ?

En injectant l'I/O : `Game::run_with(input: impl BufRead, output: impl Write)`. Les tests passent un `Cursor<&str>` en entrée et un `Vec<u8>` en sortie, puis lisent la String produite. Aucun test n'utilise `stdin`/`stdout` réels ([§9.4](09-strategie-de-tests.md#sec-9.4)).

### Comment rendre les combats reproductibles ?

En injectant aussi le hasard : `Game` possède un `Dice<StdRng>` ; `Game::new_seeded(42)` et `Dice::new(StdRng::seed_from_u64(42))` donnent des séquences identiques. Aucun appel à `rand::rng()` global dans le cœur du jeu ([§3.8](03-concepts-rust.md#sec-3.8), [§9.3](09-strategie-de-tests.md#sec-9.3)).

### Combien de tests compte le projet, et où sont-ils ?

131 tests unitaires dans les `#[cfg(test)] mod tests` des modules, 5 scénarios d'intégration dans [`tests/game_flow.rs`](../tests/game_flow.rs), 1 test de cohérence du guide dans [`tests/guide_links.rs`](../tests/guide_links.rs) et 2 doctests (`Entity::heal` et `Dice`). Le détail est dans [§9.1](09-strategie-de-tests.md#sec-9.1) et [§9.4](09-strategie-de-tests.md#sec-9.4).

### Pourquoi un `lib.rs` en plus de `main.rs` ?

Pour que les tests d'intégration (`tests/`) et les exemples puissent importer le crate, et pour activer les doc tests. `main.rs` devient un mince point d'entrée qui charge la sauvegarde et appelle `Game::run_with` ([§7.16](07-specifications/07.16-lib-main-prelude.md)).

### Pourquoi `Dice<R: Rng>` est-il générique plutôt qu'un trait `Rng` ?

Parce que le type concret (`StdRng`) est connu chez l'appelant, qui choisit la seed ; `Dice` n'a qu'à posséder un générateur et le muter. Le générique évite un `Box<dyn Rng>` et son indirection, tout en restant testable avec n'importe quel générateur ([§3.8](03-concepts-rust.md#sec-3.8), [§7.13](07-specifications/07.13-systems-dice.md)).

### Comment tester la sauvegarde sans écraser `save.json` ?

En testant d'abord les conversions pures (`Game::to_save` / `Game::from_save`), puis en écrivant dans un fichier temporaire unique (`std::env::temp_dir()` + identifiant de processus) pour les tests d'E/S réels de `save` et `load`. Les tests de sauvegarde ne touchent jamais au `save.json` du joueur ([§9.2](09-strategie-de-tests.md#sec-9.2), [§9.6](09-strategie-de-tests.md#sec-9.6)).

### Pourquoi `tests/guide_links.rs` fait-il partie de la suite ?

Parce que le guide est découpé en une trentaine de fichiers : une édition peut casser un lien relatif, une ancre `sec-x.y` ou un renvoi « §X.Y » sans que `cargo check` ne le voie. Le test transforme ces régressions en échec de `cargo test` ([§9.4](09-strategie-de-tests.md#sec-9.4)).

## <a id="sec-15.6"></a>15.6 Étendre le jeu et faire évoluer le guide

### Comment ajouter une commande ?

Dans cet ordre : ajoute la variante à `Command`, gère-la dans `parse`, complète le texte d'aide `HELP_TEXT`, traite-la dans `Game::handle` (validation avant mutation), ajoute les tests unitaires de parsing et un scénario si le flux traverse plusieurs modules. La méthode complète est au [§5.1](05-conception-du-jeu.md#sec-5.1) et au [§7.14](07-specifications/07.14-systems-input.md).

### Comment ajouter un objet ?

Crée un type dans `items/` qui implémente `Item` (et `Equippable` ou `Consumable` selon son usage), ajoute sa variante à `ItemBlueprint`, gère la conversion dans `ItemBlueprint::instantiate` et `Item::blueprint`, puis ajoute-le au butin ou au PNJ qui l'offre et teste le round-trip de sauvegarde. Voir [§7.4](07-specifications/07.04-traits-item.md) et [§7.6](07-specifications/07.06-items.md).

### Comment ajouter une quête ou un lieu ?

Une quête se construit avec des `Objective` et des `ObjectiveTarget` puis s'ajoute via `QuestLog::start` ; les événements `GameEvent` émis par `Game` font avancer les objectifs. Un lieu s'ajoute dans `World::starter` avec ses sorties réciproques et ses PNJ, puis se référence par `LocationId`. Penses-tu à mettre à jour les tests de cohérence du monde et la sauvegarde ? Voir [§7.10](07-specifications/07.10-game-quest.md), [§7.11](07-specifications/07.11-game-world.md) et [§5.10](05-conception-du-jeu.md#sec-5.10).

### Comment faire évoluer le format de sauvegarde ?

Si un champ devient obligatoire ou change de sens, incrémente `SAVE_VERSION` et adapte `validate_version` : `load` refuse les versions futures (`> SAVE_VERSION`). Si tu acceptes encore d'anciens fichiers, ajoute la conversion ou des valeurs par défaut `serde`, et surtout un test de chargement d'un JSON de chaque version supportée. Voir [§5.9](05-conception-du-jeu.md#sec-5.9) et [§7.15](07-specifications/07.15-systems-save.md).

### Pourquoi les identifiants sont-ils en anglais et les textes en français ?

C'est la convention du dépôt : les identifiants suivent l'idiome Rust et restent compréhensibles dans les extraits de code ; les commentaires, la documentation, les tests lisibles et l'interface s'adressent au lecteur ou au joueur francophone. Le détail est au [§10.1](10-conventions-de-code.md#sec-10.1) et dans les conventions du [§0.3](../GUIDE.md#sec-0.3).

### Quelles commandes lancer avant un commit ?

`cargo fmt`, puis `cargo clippy --all-targets -- -D warnings`, `cargo test` et enfin `cargo fmt --check`. Pour la documentation : `cargo doc --no-deps` sans avertissement, et `cargo test --doc` si tu as touché aux exemples rustdoc. Le rituel complet est au [§8](08-plan-implementation.md) et la checklist au [§12.7](12-pieges-et-anti-patterns.md#sec-12.7).

### Comment modifier le guide sans casser les liens ?

Garde les ancres `<a id="sec-x.y"></a>` existantes, transforme chaque renvoi « §X.Y » en lien Markdown, et vérifie avec `cargo test --test guide_links`. Le test signale les liens de fichiers ou de dossiers cassés, les ancres manquantes et les renvois non liés ; il ne vérifie pas la justesse du contenu ([§9.4](09-strategie-de-tests.md#sec-9.4)).

### Pourquoi le guide utilise-t-il des numéros `§X.Y` stables ?

Parce que ces numéros servent d'identifiants de référence dans le texte, les commentaires du code et les fiches de spécification. On ajoute des sections ou on enrichit leur contenu, mais on ne renumérote pas une section existante sans restructuration documentée ([§6.2](06-architecture.md#sec-6.2), [§8](08-plan-implementation.md)).

---

[← §14. Correspondance avec le Rust Book](14-correspondance-rust-book.md) · [§16. Auto-évaluation →](16-auto-evaluation.md)
