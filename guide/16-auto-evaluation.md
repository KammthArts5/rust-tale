[← Sommaire](../GUIDE.md)

# 16. Auto-évaluation

Après chaque phase, vérifie que tu sais répondre **sans regarder le code**. Cherche d'abord ta réponse, puis déplie le corrigé : chaque réponse tient en deux ou trois phrases et renvoie à la fiche qui la détaille. Les 53 questions sont regroupées en dix thèmes ; le tableau de bord du [§8](08-plan-implementation.md) associe chaque phase à ses thèmes, et le journal du [§17](17-journal-de-progression.md) permet de noter ce qui est acquis.

**Comment s'en servir.** Réponds à voix haute ou par écrit, sans ouvrir le dépôt ; ne déplie le corrigé qu'ensuite. Si une réponse est fausse ou hésitante, relis la fiche indiquée puis reprends la question. Une notion est acquise quand tu peux l'expliquer à quelqu'un d'autre, pas seulement la reconnaître.

**Sommaire des thèmes**

- [16.1 Ownership et borrowing](#sec-16.1) — move, `Copy`/`Clone`, emprunts, NLL, lifetimes (6 questions).
- [16.2 Traits et génériques](#sec-16.2) — méthodes par défaut, `impl Trait`, object safety, enum ou `dyn` (5 questions).
- [16.3 Enums et matching](#sec-16.3) — `Option`, exhaustivité, `if let` et `match` (3 questions).
- [16.4 Erreurs](#sec-16.4) — `panic!` ou `Result`, propagation par `?`, conversion par `From` (3 questions).
- [16.5 Architecture](#sec-16.5) — composition, propriété de l'inventaire, rôle de `Game` (3 questions).
- [16.6 Types, collections et modules](#sec-16.6) — newtypes, `BTreeMap`, itérateurs, modules et prelude (7 questions).
- [16.7 Tests, I/O et déterminisme](#sec-16.7) — pyramide, I/O injectée, RNG seedé, doctests, `guide_links` (7 questions).
- [16.8 Données et sauvegarde](#sec-16.8) — DTO, `ItemBlueprint`, validation, stats recalculées, sac plein (6 questions).
- [16.9 Boucle de jeu et systèmes](#sec-16.9) — validation avant mutation, initiative, quêtes, verrou des Ruines, ordre ennemi (5 questions).
- [16.10 Conventions et qualité](#sec-16.10) — langue, marqueurs de commentaire, outillage, `unwrap()`, `Rc<RefCell>`, fin de phase (8 questions).

## <a id="sec-16.1"></a>16.1 Ownership et borrowing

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

    Quand le compilateur ne peut pas la déduire : typiquement quand **plusieurs** paramètres passés par référence rendent ambigu le choix pour la valeur de retour, ou quand une struct porte une référence. Avec un seul `&` en entrée, l'élision suffit. Voir [§3.3](03-concepts-rust.md#sec-3.3).

    </details>

## <a id="sec-16.2"></a>16.2 Traits et génériques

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

## <a id="sec-16.3"></a>16.3 Enums et matching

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

## <a id="sec-16.4"></a>16.4 Erreurs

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

## <a id="sec-16.5"></a>16.5 Architecture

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

## <a id="sec-16.6"></a>16.6 Types, collections et modules

21. Pourquoi `LocationId`, `NpcId` et `QuestId` sont-ils des newtypes plutôt que de simples `u32` ?

    <details>
    <summary>Réponse</summary>

    Pour que le compilateur distingue les identifiants entre eux : un `LocationId` ne peut pas servir là où un `NpcId` est attendu, et une confusion de `u32` est détectée à la compilation. Les signatures deviennent aussi plus lisibles (`World::location(&self, id: LocationId)`). Voir [§3.4](03-concepts-rust.md#sec-3.4), [§7.10](07-specifications/07.10-game-quest.md) et [§7.11](07-specifications/07.11-game-world.md).

    </details>

22. Pourquoi `EquipmentSlot` dérive-t-il `Ord` et pourquoi l'équipement utilise-t-il un `BTreeMap` plutôt qu'un `HashMap` ?

    <details>
    <summary>Réponse</summary>

    `Ord` permet à `BTreeMap` de trier les clés par emplacement. On obtient un ordre d'itération stable pour l'affichage, la sauvegarde JSON et les tests, alors que l'ordre d'une `HashMap` varie d'une exécution à l'autre. Voir [§3.12](03-concepts-rust.md#sec-3.12), [§7.4](07-specifications/07.04-traits-item.md) et [§7.8](07-specifications/07.08-game-inventory.md).

    </details>

23. Pourquoi `World` peut-il utiliser des `HashMap` alors que l'équipement utilise un `BTreeMap` ?

    <details>
    <summary>Réponse</summary>

    `World` ne parcourt ses tables que pour retrouver un lieu ou un PNJ par identifiant ; l'ordre d'affichage des sorties vient de la liste `exits` de chaque `Location`, pas de la table. L'équipement, lui, est itéré pour l'affichage et la sérialisation : il a donc besoin d'un ordre déterministe. Voir [§7.8](07-specifications/07.08-game-inventory.md) et [§7.11](07-specifications/07.11-game-world.md).

    </details>

24. Comment `Inventory::total_bonus` combine-t-il itérateur et fermeture ?

    <details>
    <summary>Réponse</summary>

    `total_bonus` enchaîne `values()` (tous les objets équipés), `map(|equippable| equippable.equip_bonus())` (extrait chaque bonus) puis `fold(StatBonus::default(), |total, bonus| total + bonus)` (accumule). La chaîne est paresseuse : aucun `Vec` intermédiaire n'est alloué. Voir [`game/inventory.rs`](../src/game/inventory.rs) et la correspondance du chapitre 13 du Rust Book au [§14](14-correspondance-rust-book.md).

    </details>

25. Pourquoi les modules sont-ils déclarés dans `lib.rs` et pas dans `main.rs` ?

    <details>
    <summary>Réponse</summary>

    Parce que le jeu est une bibliothèque (`rust_tale`) consommée par les tests, les exemples et les doctests : les modules doivent être déclarés une seule fois dans `lib.rs`. Les redéclarer dans `main.rs` créerait une seconde copie des types ; `main.rs` importe simplement `rust_tale::…`. Voir [§3.10](03-concepts-rust.md#sec-3.10), [§6.4](06-architecture.md#sec-6.4) (AD-10) et [§7.16](07-specifications/07.16-lib-main-prelude.md).

    </details>

26. Quelle différence entre `crate::`, `super::` et `self::` ? Pourquoi un `use` de trait est-il parfois nécessaire ?

    <details>
    <summary>Réponse</summary>

    `crate::` part de la racine du crate, `super::` du module parent et `self::` du module courant. En plus du chemin, les méthodes d'un trait ne sont appelables que si le trait est en portée (`use`) — sinon E0599 — ce que le prelude facilite pour les traits usuels. Voir [§3.10](03-concepts-rust.md#sec-3.10), [§3.7](03-concepts-rust.md#sec-3.7), [§7.16](07-specifications/07.16-lib-main-prelude.md) et [§11.1](11-erreurs-compilateur.md#sec-11.1).

    </details>

27. Pourquoi le prelude est-il restreint, et pourquoi l'alias `Result<T>` peut-il surprendre ?

    <details>
    <summary>Réponse</summary>

    Le prelude ne ré-exporte que les types et traits les plus utilisés pour éviter les collisions et garder les imports explicites. Attention : `errors::Result<T>` est un alias à **un** paramètre (`Result<T, GameError>`) ; l'importer puis écrire `Result<A, B>` échoue, il faut alors qualifier `std::result::Result<A, B>`. Voir [§7.1](07-specifications/07.01-errors.md) et [§7.16](07-specifications/07.16-lib-main-prelude.md).

    </details>

## <a id="sec-16.7"></a>16.7 Tests, I/O et déterminisme

28. Quelle différence entre un test unitaire et un test d'intégration dans ce projet ?

    <details>
    <summary>Réponse</summary>

    Un test unitaire vit dans `#[cfg(test)] mod tests` du module, accède aux items privés et vérifie une brique isolée (il y en a 131). Un test d'intégration vit dans `tests/`, importe seulement l'API publique comme un utilisateur externe et enchaîne des scénarios complets (`game_flow.rs`) ; `guide_links.rs` est un test d'intégration particulier, dédié au guide. Voir [§9.1](09-strategie-de-tests.md#sec-9.1), [§9.2](09-strategie-de-tests.md#sec-9.2) et [§9.4](09-strategie-de-tests.md#sec-9.4).

    </details>

29. Pourquoi injecter l'I/O plutôt que lire `stdin` et écrire `stdout` ?

    <details>
    <summary>Réponse</summary>

    Pour que la logique soit testable sans terminal : `Game::run_with` accepte `input: impl BufRead` et `output: impl Write`, donc les tests passent un `Cursor` et un `Vec<u8>` puis relisent la sortie. La bibliothèque n'écrit jamais avec `println!` ; seul `main.rs` branche `stdin`/`stdout`. Voir [§3.8](03-concepts-rust.md#sec-3.8), [§7.12](07-specifications/07.12-game-mod.md) et [§7.16](07-specifications/07.16-lib-main-prelude.md).

    </details>

30. Comment obtenir des combats reproductibles ?

    <details>
    <summary>Réponse</summary>

    Le hasard est injecté : `Game` possède un `Dice<StdRng>`, et `Game::new_seeded(42)` crée un générateur à graine fixe. Deux générateurs de même graine produisent la même séquence, donc les combats et les butins sont rejouables ; le cœur n'appelle jamais `rand::rng()`. Voir [§9.3](09-strategie-de-tests.md#sec-9.3), [§7.13](07-specifications/07.13-systems-dice.md) et [§5.4](05-conception-du-jeu.md#sec-5.4).

    </details>

31. Qu'est-ce qu'un doctest et quels exemples le projet exécute-t-il ?

    <details>
    <summary>Réponse</summary>

    Un doctest est un bloc de code placé dans une documentation `///` (ou `//!`), compilé et exécuté par `cargo test` ou `cargo test --doc`. Le projet en compte deux : `Entity::heal` et `Dice` ; une ligne commençant par `#` dans un bloc est masquée à l'affichage mais compilée. Voir [§9.5](09-strategie-de-tests.md#sec-9.5) et [§10.4](10-conventions-de-code.md#sec-10.4).

    </details>

32. Que vérifie `tests/guide_links.rs`, et que ne vérifie-t-il pas ?

    <details>
    <summary>Réponse</summary>

    Il protège la documentation contre les régressions mécaniques : liens relatifs cassés (fichiers et dossiers), ancres `<a id="sec-x.y">` introuvables, renvois `§X.Y` restés en texte hors code. Il ne juge ni la justesse ni la clarté du contenu : cette relecture reste humaine. Voir [§9.4](09-strategie-de-tests.md#sec-9.4) et [§9.6](09-strategie-de-tests.md#sec-9.6).

    </details>

33. Pourquoi aucun test ne dépend-il de `save.json`, du terminal ou de l'ordre d'une `HashMap` ?

    <details>
    <summary>Réponse</summary>

    Parce que les tests doivent être reproductibles et isolés : la sauvegarde utilise les conversions pures `to_save`/`from_save` ou des fichiers temporaires uniques, et les collections itérées dans les tests sont ordonnées (`BTreeMap`, `Vec`). Aucun test ne touche au `save.json` du joueur ni à un terminal réel. Voir [§9.3](09-strategie-de-tests.md#sec-9.3), [§9.6](09-strategie-de-tests.md#sec-9.6) et [§7.15](07-specifications/07.15-systems-save.md).

    </details>

34. Que se passe-t-il si l'entrée se termine (EOF) pendant `Game::run_with` ?

    <details>
    <summary>Réponse</summary>

    Quand `read_line` renvoie `0`, la boucle s'arrête proprement et `run_with` retourne `Ok(())`, sans panique ni erreur. C'est ce qui permet aux scénarios scriptés sur un `Cursor` de se terminer d'eux-mêmes. Voir [§7.12](07-specifications/07.12-game-mod.md).

    </details>

## <a id="sec-16.8"></a>16.8 Données et sauvegarde

35. Pourquoi la sauvegarde passe-t-elle par des DTO et `ItemBlueprint` plutôt que de sérialiser directement les objets ?

    <details>
    <summary>Réponse</summary>

    Parce que `serde` ne peut pas sérialiser un trait object (`Box<dyn Equippable>`) : il n'y a pas de type concret unique à décrire dans le JSON. `ItemBlueprint` est un enum de données plates et versionnées, produit par `Item::blueprint()` et reconstruit par `ItemBlueprint::instantiate()` ; `save.json` reste lisible et validable. Voir [§5.9](05-conception-du-jeu.md#sec-5.9), [§7.4](07-specifications/07.04-traits-item.md) et [§7.15](07-specifications/07.15-systems-save.md).

    </details>

36. Qu'est-ce qui est sauvegardé, et qu'est-ce qui est recalculé au chargement ?

    <details>
    <summary>Réponse</summary>

    On sauvegarde la version, le lieu courant, `boss_defeated`, les quêtes avec leurs compteurs, les stats de base et les PV courants du joueur, ainsi que les blueprints du sac et de l'équipement. Au chargement, les bonus d'équipement, les stats effectives et les PV max effectifs sont recalculés depuis `equipped`, et `hp` est borné ; le combat en cours et le RNG ne sont pas sauvegardés. Voir [§5.9](05-conception-du-jeu.md#sec-5.9) et [§7.15](07-specifications/07.15-systems-save.md).

    </details>

37. Comment `Game::from_save` se protège-t-il d'un fichier `save.json` modifié à la main ?

    <details>
    <summary>Réponse</summary>

    `load` vérifie d'abord le JSON et la version, puis `Game::from_save` contrôle que le lieu et chaque quête existent, que les index d'objectifs sont dans les bornes, que les objets équipés sont équipables et placés dans le bon slot, et que le sac ne dépasse pas sa capacité via `Inventory::restore`. Toute incohérence devient `SaveError::InvalidData` ; les PV sont bornés au maximum effectif à la fin. Voir [§7.12](07-specifications/07.12-game-mod.md) et [§7.15](07-specifications/07.15-systems-save.md).

    </details>

38. Quelle différence entre les statistiques de base et les statistiques effectives, et pourquoi ne pas sauvegarder les secondes ?

    <details>
    <summary>Réponse</summary>

    `Character` ne stocke que les statistiques de base ; `Player::attack_power()`, `defense()`, `speed()` et `max_hp()` ajoutent à la volée `inventory.total_bonus()`. Si l'on sauvegardait les valeurs effectives, les bonus d'équipement seraient comptés une seconde fois au chargement ; on ne persiste donc que les bases et les blueprints équipés. Voir [§5.2](05-conception-du-jeu.md#sec-5.2), [§7.7](07-specifications/07.07-game-entity.md) et [§7.15](07-specifications/07.15-systems-save.md).

    </details>

39. Pourquoi la sauvegarde est-elle indisponible en combat, et que se passe-t-il au chargement ?

    <details>
    <summary>Réponse</summary>

    Le combat en cours n'a pas de représentation dans `SaveData` (round, log, ennemis) : autoriser `save` en combat créerait un fichier incohérent ou permettrait de contourner une défaite. La commande n'est donc acceptée qu'en exploration, et `from_save` repart toujours avec `combat = None` et un nouveau RNG. Voir [§5.1](05-conception-du-jeu.md#sec-5.1), [§5.9](05-conception-du-jeu.md#sec-5.9) et [§7.12](07-specifications/07.12-game-mod.md).

    </details>

40. Que se passe-t-il si le sac est plein au moment de recevoir un butin ou de déséquiper un objet ?

    <details>
    <summary>Réponse</summary>

    Un butin ne peut pas être ajouté si le sac est plein : `Inventory::add` renvoie `InventoryError::Full` et `Game` affiche « Inventaire plein : … perdu. ». Pour un déséquipement, `Inventory::unequip` vérifie la capacité **avant** de retirer l'objet du slot : en cas de sac plein, l'objet reste équipé. Voir [§7.8](07-specifications/07.08-game-inventory.md) et [§12.8](12-pieges-et-anti-patterns.md#sec-12.8).

    </details>

## <a id="sec-16.9"></a>16.9 Boucle de jeu et systèmes

41. Pourquoi `Combat::play_round` valide-t-il l'action avant toute mutation ?

    <details>
    <summary>Réponse</summary>

    Pour qu'une action refusée (cible morte, index invalide, spéciale en cooldown, objet non consommable) ne coûte ni tour, ni cooldown, ni consommable. Toutes les vérifications précèdent les modifications de PV, de cooldown ou d'inventaire, et un test dédié garantit qu'une action invalide ne change rien. Voir [§5.4](05-conception-du-jeu.md#sec-5.4), [§7.9](07-specifications/07.09-game-combat.md) et [§12.8](12-pieges-et-anti-patterns.md#sec-12.8).

    </details>

42. Pourquoi le joueur ne joue-t-il pas forcément en premier au premier round ?

    <details>
    <summary>Réponse</summary>

    Au début du combat, chaque camp lance `d20 + vitesse` ; le joueur agit en premier au round 1 seulement si son total atteint celui du meilleur ennemi (l'égalité lui profite). Sinon les ennemis frappent avant lui, puis ripostent après son action : deux salves ennemies sont possibles au round 1 ; les rounds suivants commencent toujours par le joueur. Voir [§5.4](05-conception-du-jeu.md#sec-5.4) et [§7.9](07-specifications/07.09-game-combat.md).

    </details>

43. Comment les quêtes avancent-elles sans que `QuestLog` connaisse `Player` ?

    <details>
    <summary>Réponse</summary>

    `Game` traduit les faits du jeu en `GameEvent` (lieu visité, ennemi tué, objet ramassé, PNJ abordé) et les passe à `QuestLog::notify`. Le journal met à jour ses objectifs et retourne un `QuestUpdate` (messages et récompenses) ; `Game` applique ensuite XP et objets et détecte la fin de la partie, ce qui évite une dépendance de `QuestLog` vers `Player`. Voir [§5.7](05-conception-du-jeu.md#sec-5.7) et [§7.10](07-specifications/07.10-game-quest.md).

    </details>

44. Pourquoi le verrou des Ruines est-il vérifié dans `Game`, et pourquoi la clé n'est-elle pas consommée ?

    <details>
    <summary>Réponse</summary>

    La topologie du monde reste symétrique (Forêt ↔ Ruines existent dans les deux sens) : le verrou est une **règle de jeu**, pas une sortie manquante, et il est donc vérifié dans `Game` au moment du déplacement. La clé est contrôlée par `count_named` sans être retirée, et un gobelin ne la redonne que si elle est absente du sac : la porte peut ainsi être franchie plusieurs fois sans perdre l'objet. Voir [§5.6](05-conception-du-jeu.md#sec-5.6), [§7.11](07-specifications/07.11-game-world.md) et [§7.12](07-specifications/07.12-game-mod.md).

    </details>

45. Comment les ennemis choisissent-ils leur ordre d'action ?

    <details>
    <summary>Réponse</summary>

    `Combat::enemies_act` trie les index des ennemis vivants par vitesse décroissante (`sort_by_key(Reverse(speed))`). Le tri de Rust étant stable, deux ennemis de même vitesse conservent l'ordre de `Combat::enemies()`, ce que vérifie un test dédié ; le joueur cible toujours par index 0-based, ennemis morts compris. Voir [§5.4](05-conception-du-jeu.md#sec-5.4) et [§7.9](07-specifications/07.09-game-combat.md).

    </details>

## <a id="sec-16.10"></a>16.10 Conventions et qualité

46. Pourquoi les identifiants sont-ils en anglais et les commentaires/messages en français ?

    <details>
    <summary>Réponse</summary>

    Les identifiants suivent les conventions Rust (`Player`, `take_damage`, `SaveData`) et restent en anglais ; les commentaires, la documentation et les messages affichés s'adressent au lecteur ou au joueur francophone. Cette séparation s'applique partout, y compris dans les implémentations de `Display` pour les slots et les directions. Voir [§0.3](../GUIDE.md#sec-0.3) et [§10.1](10-conventions-de-code.md#sec-10.1).

    </details>

47. À quoi servent les marqueurs `CONCEPT`, `WHY`, `ALTERNATIVE`, `WARNING`, `EXERCICE` et `RUST BOOK` ?

    <details>
    <summary>Réponse</summary>

    `CONCEPT` nomme la notion Rust illustrée, `WHY` justifie un choix, `ALTERNATIVE` décrit la voie écartée, `WARNING` signale un piège, `EXERCICE` propose une variation et `RUST BOOK` renvoie au chapitre du livre. Ils peuvent apparaître en `//`, `//!` ou `///` ; leurs annotations sont récapitulées en [§4.4](04-exemples-pedagogiques.md#sec-4.4), [§10.2](10-conventions-de-code.md#sec-10.2) et [§14](14-correspondance-rust-book.md).

    </details>

48. Quelle différence entre `rustc`, `clippy` et `rustfmt` ?

    <details>
    <summary>Réponse</summary>

    `rustc` vérifie les types, les emprunts et les durées de vie (erreurs `E…`) ; `clippy` ajoute des lints de style et de correction, et `-D warnings` les transforme en erreurs ; `rustfmt` ne s'occupe que de l'indentation et des retours à la ligne. Une compilation peut donc réussir alors que clippy ou `cargo fmt --check` échoue. Voir [§10.3](10-conventions-de-code.md#sec-10.3) et [§11](11-erreurs-compilateur.md).

    </details>

49. Pourquoi un `unwrap()` dans le code de jeu est-il suspect, et qu'est-ce qui le remplace ?

    <details>
    <summary>Réponse</summary>

    `unwrap()` dit « cet appel ne peut pas échouer » : dans le code de jeu, la plupart des échecs sont au contraire attendus (saisie invalide, sac plein, sauvegarde incohérente) et doivent devenir des erreurs typées remontées par `?` ou `match`. `expect("invariant : …")` n'est toléré qu'après une preuve locale d'impossibilité, tandis que les tests peuvent utiliser `unwrap()` pour échouer bruyamment. Voir [§3.11](03-concepts-rust.md#sec-3.11), [§7.1](07-specifications/07.01-errors.md) et [§12.5](12-pieges-et-anti-patterns.md#sec-12.5).

    </details>

50. Pourquoi éviter `Rc<RefCell<T>>` pour résoudre un conflit d'emprunt ?

    <details>
    <summary>Réponse</summary>

    `Rc<RefCell<T>>` déplace la vérification des emprunts à l'exécution (panic possible si deux emprunts incompatibles coexistent), introduit des cycles possibles et masque souvent un problème de conception. Ici, on préfère un propriétaire unique, des emprunts de champs disjoints, `&mut` passé le temps d'une action et des identifiants plutôt que des références partagées. Voir [§3.13](03-concepts-rust.md#sec-3.13), [§12.2](12-pieges-et-anti-patterns.md#sec-12.2) et [§12.6](12-pieges-et-anti-patterns.md#sec-12.6).

    </details>

51. Pourquoi le `.clone()` réflexe est-il un anti-pattern ?

    <details>
    <summary>Réponse</summary>

    Un `.clone()` réflexe fait compiler le code sans résoudre le conflit d'emprunt : il duplique la donnée, coûte une allocation pour `String` ou `Vec` et crée deux états qui peuvent diverger. Le clone est légitime quand deux propriétaires indépendants sont voulus (DTO de sauvegarde, `Item::description` qui retourne une `String`, tests) ; sinon, emprunte ou réorganise les portées. Voir [§3.1](03-concepts-rust.md#sec-3.1), [§12.1](12-pieges-et-anti-patterns.md#sec-12.1) et [§15](15-faq.md#sec-15.2).

    </details>

52. Quelles vérifications marquent la fin d'une phase, et où noter sa progression ?

    <details>
    <summary>Réponse</summary>

    Une phase est terminée quand `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings` et `cargo fmt --check` sont verts ; `cargo doc --no-deps` doit rester sans avertissement si la documentation a changé. S'y ajoutent la checklist du [§12.7](12-pieges-et-anti-patterns.md#sec-12.7), le journal de la phase courante ([§17](17-journal-de-progression.md)) et l'auto-évaluation des thèmes associés ([§16](16-auto-evaluation.md)). Voir [§8](08-plan-implementation.md) et [§10.3](10-conventions-de-code.md#sec-10.3).

    </details>

53. Comment modifier le guide sans casser ses liens et ses ancres ?

    <details>
    <summary>Réponse</summary>

    Conserve les ancres `<a id="sec-x.y"></a>` existantes, transforme chaque renvoi `§X.Y` en lien Markdown (hors code inline et blocs de code) et vérifie les liens vers les fichiers ou les dossiers. `cargo test --test guide_links` échoue si un lien, une ancre ou un renvoi est cassé ; il ne remplace pas la relecture du contenu. Voir [§9.4](09-strategie-de-tests.md#sec-9.4).

    </details>

---

[← §15. FAQ](15-faq.md) · [§17. Journal de progression →](17-journal-de-progression.md)
