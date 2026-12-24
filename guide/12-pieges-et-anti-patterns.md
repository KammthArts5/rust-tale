[← Sommaire](../GUIDE.md)

# 12. Pièges et anti-patterns

Chaque piège de cette section correspond à un réflexe hérité d'autres langages, ou à une facilité tentante. Pour chacun : le symptôme, pourquoi c'est un piège, le remède appliqué dans ce projet, et où le retrouver dans le code. Les pièges de compilation (codes E…) sont détaillés au [§11](11-erreurs-compilateur.md) ; ici, on parle surtout de choix de conception qui compilent mais se paient plus tard.

## <a id="sec-12.1"></a>12.1 « Je clone pour faire taire le compilateur »

```rust
// ❌ clone réflexe : pourquoi posséder une deuxième String ?
let name = player.character.name.clone();
println!("{}", name);
// ✅ emprunt : aucune allocation, aucune copie
let name = &player.character.name;
println!("{}", name);
```

**Symptôme.** Tu obtiens une erreur d'emprunt (E0502, E0505, E0382) et ton premier réflexe est d'ajouter `.clone()` jusqu'à ce que ça compile. Le code passe, mais tu as dupliqué une donnée sans vraie raison — et parfois masqué un conflit d'emprunt qui révélait un problème de conception.

**Pourquoi c'est un piège.** Un clone coûte du temps et de la mémoire (pour une `String`, une allocation et une copie), mais surtout il brouille la propriété : deux valeurs indépendantes existent désormais, et une modification de l'une n'affecte plus l'autre. Dans un jeu, cela peut créer des désynchronisations silencieuses entre un objet et sa copie.

**Règle.** **Cloner quand on veut deux propriétaires indépendants**, pas pour contourner un emprunt mal placé. Les cas légitimes dans le projet sont rares et explicites : construire un DTO de sauvegarde (`ItemBlueprint` copie les noms pour les posséder), renvoyer une `String` nouvellement construite (`description()`), ou dans un test comparer deux états (`SaveData: Clone + PartialEq`). Avant de cloner, demande-toi si un emprunt (`&`), une valeur possédée par déplacement, ou un `to_owned()` limité à la frontière suffit.

Voir [§3.1](03-concepts-rust.md#sec-3.1), la question « Quand `clone()` est-il acceptable ? » dans la FAQ ([§15](15-faq.md)) et l'utilisation du découpage de champs en [§12.6](#sec-12.6).

## <a id="sec-12.2"></a>12.2 `Rc<RefCell<T>>` partout

**Symptôme.** Un panic à l'exécution (`already mutably borrowed: BorrowError`) ou, avant cela, une prolifération de `Rc<RefCell<…>>` dans les signatures et les structures. La cause : des données partagées et mutables, là où un seul propriétaire suffirait.

**Pourquoi c'est un piège.** `Rc<RefCell<T>>` contourne le borrow checker : les emprunts sont vérifiés à l'exécution et un mauvais enchaînement provoque un panic ; `Rc` ne permet pas le partage entre threads et introduit des cycles potentiels ([§3.13](03-concepts-rust.md#sec-3.13)). Le plus souvent, le besoin de partage vient d'une architecture qui n'a pas séparé les responsabilités.

**Les remèdes sont architecturaux**, et le projet les applique :

| Besoin apparent | Remède utilisé ici | Où le voir |
|-----------------|--------------------|------------|
| Le joueur doit prêter son nom à l'inventaire **et** muter son sac | Découpage de champs (`let Player { character, inventory, .. } = self`) | `Player::equip_item` ([§7.7](07-specifications/07.07-game-entity.md)) |
| Combat et inventaire accèdent au même joueur | Passer explicite `&mut Player` par action, sans stocker de référence croisée | `Combat::play_round`, `Game::handle` |
| Une quête doit référencer un lieu ou un PNJ | Stocker un identifiant (`LocationId`, `NpcId`) plutôt qu'un `Rc<Location>` | [§7.10](07-specifications/07.10-game-quest.md) |
| Deux emprunts mutables sur une slice | `split_at_mut` ou `get_disjoint_mut` (Rust 1.86) | [§11.2](11-erreurs-compilateur.md#sec-11.2) |
| Modifier un élément via un index | Emprunter la collection entière une fois, puis agir séquentiellement | `Inventory::equip`, `World::exit_target` |

**Exception assumée.** `Rc<RefCell<T>>` peut avoir sa place dans des cas bien délimités (graphe partagé, arbre d'interface, cache), à condition de pouvoir écrire un commentaire `WHY:` solide et de connaître les risques de cycle et de panic. Dans le cœur de Rust-Tale, il n'y en a aucun.

## <a id="sec-12.3"></a>12.3 Types « stringly-typed »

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

**Symptôme.** Un paramètre `&str` ou `String` qui ne peut prendre qu'un petit ensemble de valeurs, des comparaisons `kind == "feu"` éparpillées dans le code, et des fautes de frappe découvertes seulement à l'exécution (`"Fire"` au lieu de `"fire"`).

**Pourquoi c'est un piège.** Le compilateur ne peut pas vérifier les valeurs d'une chaîne. Avec un `enum`, il vérifie l'exhaustivité du `match` (E0004), les fautes de frappe deviennent des erreurs de compilation, et l'EDI peut proposer les variantes. C'est aussi plus efficace : pas d'allocation pour représenter une variante.

**Nuance assumée dans ce projet** : pour rester lisible, les noms d'objets et de PNJ traversent encore certaines frontières sous forme de chaînes (`GameEvent::ItemGained(String)`, `ObjectiveTarget::Collect { item_name: String }`, `Command::Talk(String)`). C'est un compromis pédagogique, pas une recommandation générale :

- les constantes `POTION_NAME`, `MOON_HERB_NAME` et `CRYPT_KEY_NAME` définies dans [`items/mod.rs`](../src/items/mod.rs) évitent les fautes de frappe dans le code du jeu ;
- `Command::Talk` est résolu en `NpcId` via le monde (`World::find_npc_by_name`) dès qu'il est traité ;
- les types fermés du jeu (classes, ennemis, directions, slots, états de quête) sont bien des enums ;
- une extension rigoureuse remplacerait `item_name: String` par un `ItemId` (newtype) ou un enum d'objets.

Voir [§3.5](03-concepts-rust.md#sec-3.5), [§3.6](03-concepts-rust.md#sec-3.6) et [§7.6](07-specifications/07.06-items.md).

## <a id="sec-12.4"></a>12.4 Abstractions prématurées

**Symptôme.** Un trait créé « au cas où », avec une seule implémentation et aucune autre prévue ; une couche d'indirection (`Manager`, `Service`, `Factory`) qui ne fait que déléguer ; des génériques partout alors qu'un type concret suffirait.

**Pourquoi c'est un piège.** Chaque trait ou générique ajoute une contrainte à lire et à maintenir. Un trait à une seule implémentation ajoute de l'indirection sans bénéfice tant qu'une deuxième implémentation n'existe pas. En Rust, le coût est visible dans les signatures : bornes génériques, `Box<dyn …>`, imports de traits.

**Règle.** Ne crée pas de trait avant d'avoir **deux implémentations réelles** (ou une raison de test explicite). Les exceptions admises :

- les contrats de test (mocking) ;
- le trait public destiné à recevoir des implémentations derrière un trait object — c'est le cas de `Consumable`, qui n'a qu'une implémentation concrète (`Potion`) mais sert de contrat ouvert pour tout futur consommable ([§3.9](03-concepts-rust.md#sec-3.9), [§7.4](07-specifications/07.04-traits-item.md)).

Dans Rust-Tale, regarde quels traits ont réellement plusieurs implémentations avant de les imiter : `Entity` (`Player`, `Enemy`, plus le `Dummy` des tests), `Combatant` (`Player`, `Enemy`), `Item` (`Weapon`, `Armor`, `Amulet`, `Potion`, `QuestItem`, `InventoryItem`), `Equippable` (plusieurs objets). À l'inverse, ne rajoute pas un trait `Damageable` pour un seul type sans besoin concret. Les extensions possibles et leur coût sont listés en [§5.10](05-conception-du-jeu.md#sec-5.10).

## <a id="sec-12.5"></a>12.5 `unwrap()` dans le code de jeu

```rust
// ❌ panic si l'inventaire est vide
let item = inventory.remove(0).unwrap();

// ✅ erreur typée propagée
let mut item = inventory.remove(0)?;
```

**Symptôme.** Un `unwrap()` sur un `Result` ou un `Option` dans une fonction appelée par le joueur : si l'erreur arrive, le jeu plante avec un message de panic au lieu d'afficher une erreur propre ou de continuer la boucle.

**Pourquoi c'est un piège.** `unwrap()` dit « je suis sûr que c'est `Ok`/`Some` ». Si cette certitude repose sur une entrée utilisateur, un fichier modifié ou une évolution du code, le panic est différé jusqu'au jour où l'invariant tombe. Or ici, la plupart des échecs sont **attendus** : sac plein, index invalide, sauvegarde corrompue, commande inconnue. Ils doivent devenir des `Result` typés ([§3.11](03-concepts-rust.md#sec-3.8)).

**Politique du projet.**

- **Aucun `unwrap()` dans le code de jeu** ; les erreurs remontent par `?` ou `match` et sont affichées proprement.
- **`expect("invariant : …")` est toléré uniquement après une preuve locale** que l'échec est impossible : par exemple `Player::new` ajoute son équipement de départ à un sac vide de capacité 12, `Inventory::unequip` vérifie la place avant de retirer l'objet, `Game::handle` vient de vérifier que `combat` est présent. Le message d'`expect` documente l'invariant pour le futur lecteur.
- **`unwrap()` et `expect()` sont normaux dans les tests** : un test doit échouer bruyamment si son montage ne tient pas. Voir [§9.2](09-strategie-de-tests.md#sec-9.2).
- Pour un cas « valeur par défaut acceptable », préfère `unwrap_or`, `unwrap_or_else` ou `unwrap_or_default` plutôt qu'un `unwrap()` — seulement si le repli a un sens métier.

Voir [§3.11](03-concepts-rust.md#sec-3.11), [§7.1](07-specifications/07.01-errors.md) et l'exercice de [`examples/06_errors.rs`](../examples/06_errors.rs).

## <a id="sec-12.6"></a>12.6 Combattre le borrow checker par l'architecture

**Symptôme.** Pour faire plaisir au borrow checker, tu ajoutes des clones, des `RefCell` ou des fonctions de plus en plus longues. Le compilateur a raison, mais le remède est local alors que le problème est structurel.

Quand l'emprunt bloque, pose-toi ces questions, dans cet ordre :

- **La donnée devrait-elle être possédée ailleurs ?** Si deux structures se réclament la même valeur, peut-être que l'une doit la posséder et l'autre recevoir `&mut` le temps d'une action, ou stocker un identifiant plutôt qu'une référence.
- **Peut-on séparer en deux structures ?** `Player` contient `Character` (données) et `Inventory` (objets) : deux champs distincts s'empruntent disjointement, ce que `Player::equip_item` exploite.
- **Peut-on copier un ID plutôt qu'emprunter l'objet ?** Les quêtes stockent `LocationId` et `NpcId` au lieu de références vers `World` : pas de lifetime dans `QuestLog`, sauvegarde triviale.
- **Les emprunts peuvent-ils être séquentiels plutôt que simultanés ?** Lis ce dont tu as besoin (`let name = &player.character.name;` ou une copie), laisse l'emprunt se terminer, puis mute. C'est la règle NLL ([§3.2](03-concepts-rust.md#sec-3.2)).
- **Peut-on découper la collection ?** `split_at_mut` (stable partout) ou `get_disjoint_mut` (Rust 1.86) pour deux éléments mutables d'une même slice/tableau ; `std::mem::take` ou `Option::take` pour sortir une valeur d'un `&mut` sans la cloner.

C'est presque toujours un problème de **répartition des données**, pas de syntaxe. Le cas emblématique du projet est le découpage de champs de `Player::equip_item` ([§11.2](11-erreurs-compilateur.md#sec-11.2)) ; les identifiants plutôt que références sont expliqués en [§5.7](05-conception-du-jeu.md#sec-5.7) et [§7.10](07-specifications/07.10-game-quest.md).

## <a id="sec-12.7"></a>12.7 Checklist anti-piège avant commit

- [ ] Aucun `unwrap()` hors tests ; chaque `expect` restant documente un invariant local.
- [ ] Aucun `clone()` sans justification (deux propriétaires indépendants, DTO, test).
- [ ] Aucun `RefCell`/`Rc` sans commentaire `WHY:` et sans nécessité réelle.
- [ ] Erreurs typées, pas de `String` d'erreur ad hoc ; `ParseError` n'est jamais fatale.
- [ ] Toute sortie de la bibliothèque passe par l'I/O injectée (`out: &mut impl Write`) — pas de `println!` dans `src/`.
- [ ] Aucun appel à `rand::rng()` global dans le cœur : le hasard passe par `Dice<R>`.
- [ ] La validation précède toute mutation (actions de combat, équipement, déséquipement, chargement).
- [ ] Les tests des cas limites sont écrits (zéro, maximum, sac plein, index invalide, sauvegarde incohérente).
- [ ] `cargo fmt --check` propre.
- [ ] `cargo clippy --all-targets -- -D warnings` propre.
- [ ] `cargo test` vert (unitaires, intégration, doctests, `guide_links`).
- [ ] `cargo doc --no-deps` sans avertissement si tu as touché à la documentation.
- [ ] Les nouveaux éléments publics ont leur rustdoc `///`, les modules leur `//!`, et les textes affichés sont en français.

## <a id="sec-12.8"></a>12.8 Autres pièges transverses du projet

Ces pièges ne tiennent pas à un seul fichier : ils reviennent dès qu'on étend le jeu. Garde ce tableau sous les yeux pendant les phases 2 à 5.

| Piège | Symptôme | Remède appliqué | Fiche |
|-------|----------|-----------------|-------|
| Index 1-based par habitude | `attack 0` ne fait rien ou `equip 1` équipe la potion | Tout est **0-based** : `attack <index>`, `use <index>`, `equip <index>` ; les tests le vérifient | [§5.1](05-conception-du-jeu.md#sec-5.1), [§7.14](07-specifications/07.14-systems-input.md) |
| Valider après avoir muté | Une action invalide consomme un tour, un cooldown ou un consommable | `Combat::play_round` valide l'action entière avant toute mutation ; un test dédié le garantit | [§7.9](07-specifications/07.09-game-combat.md) |
| Imprimer dans la bibliothèque | `Game::run_with` avec `Vec<u8>` ne capture plus la sortie | `render`, `handle` et les hooks retournent des `String` ou écrivent dans `out` | [§7.12](07-specifications/07.12-game-mod.md), [§7.4](07-specifications/07.04-traits-item.md) |
| Itérer sur `HashMap` pour l'équipement | L'ordre d'affichage change d'une exécution à l'autre, les tests deviennent instables | `BTreeMap<EquipmentSlot, …>` avec `EquipmentSlot: Ord` | [§7.8](07-specifications/07.08-game-inventory.md), [§9.6](09-strategie-de-tests.md#sec-9.6) |
| Sauvegarder les stats effectives | Un bonus d'amulette est compté deux fois au chargement | `PlayerSave` ne stocke que les stats de base ; les bonus sont recalculés depuis `equipped` | [§5.9](05-conception-du-jeu.md#sec-5.9), [§7.15](07-specifications/07.15-systems-save.md) |
| Faire confiance au JSON | Un fichier modifié à la main charge un lieu ou un slot impossible | `load` valide JSON + version, `Game::from_save` valide lieu, quêtes, objectifs, objets et capacité | [§5.9](05-conception-du-jeu.md#sec-5.9), [§7.12](07-specifications/07.12-game-mod.md) |
| Déplacer un objet puis lire son nom | Erreur E0382 : `old.name()` après le move dans `add(...)` | Copier ou conserver le nom avant le déplacement ; `Inventory::equip` le fait | [§3.1](03-concepts-rust.md#sec-3.1), [§7.8](07-specifications/07.08-game-inventory.md) |
| Oublier de reborner les PV | Après retrait d'une amulette, `hp` dépasse `max_hp()` | Comparer `hp = hp.min(self.max_hp())` après tout changement d'équipement ou level-up | [§7.7](07-specifications/07.07-game-entity.md) |
| Croire que `save` marche en combat | « Action indisponible en combat. » et la partie n'est pas sauvée | La sauvegarde n'est disponible qu'en exploration ; `from_save` repart avec `combat = None` | [§5.9](05-conception-du-jeu.md#sec-5.9) |
| Consommer la clé des Ruines | La porte se rouvre puis la clé a disparu | `Game::handle` vérifie `count_named(CRYPT_KEY_NAME)` sans la retirer ; le butin ne la redonne que si elle est absente | [§5.6](05-conception-du-jeu.md#sec-5.6), [§7.12](07-specifications/07.12-game-mod.md) |
| Tester le terminal réel | Tests lents, fragiles, dépendants de `save.json` et de la machine | I/O injectée (`Cursor`, `Vec<u8>`) et RNG seedé ; `main.rs` reste mince | [§9.4](09-strategie-de-tests.md#sec-9.4), [§7.16](07-specifications/07.16-lib-main-prelude.md) |

## <a id="sec-12.9"></a>12.9 Relire un correctif

Avant de considérer un correctif terminé, relis ton `git diff` avec un œil neuf et pose-toi trois questions :

1. **Est-ce que je corrige la cause ou seulement le symptôme ?** Un `.clone()` de plus corrige la compilation, pas nécessairement le conflit d'emprunt ; un `_` dans un `match` fait taire E0004 mais masque peut-être un cas métier oublié.
2. **Ai-je ajouté ou modifié un test qui échouerait sans mon correctif ?** Sinon, le correctif n'est pas protégé contre une régression ; ajoute le cas limite correspondant dans le module ([§9](09-strategie-de-tests.md)).
3. **Ai-je touché quelque chose hors du périmètre ?** Un fichier de guide, une sauvegarde ou un exemple modifié par inadvertance se repère au diff ; garde les commits ciblés.

> **À consulter** : les étapes de lecture d'une erreur de compilation sont au [§11](11-erreurs-compilateur.md) ; les questions d'auto-évaluation correspondantes sont en [§16](16-auto-evaluation.md).

---

[← §11. Lire les erreurs du compilateur](11-erreurs-compilateur.md) · [§13. Glossaire →](13-glossaire.md)
