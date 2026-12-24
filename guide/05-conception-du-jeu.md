[← Sommaire](../GUIDE.md)

# 5. Conception du jeu

Cette section définit les règles du jeu lui-même : ce que le joueur peut faire, ce qu'il rencontre, et comment la partie se sauvegarde. Chaque règle correspond à du code réel ; les renvois pointent vers les spécifications détaillées de la section 7.

**Sommaire du chapitre**

- [5.1 Boucle de gameplay](#sec-5.1)
- [5.2 Classes et statistiques](#sec-5.2)
- [5.3 Progression](#sec-5.3)
- [5.4 Combat](#sec-5.4)
- [5.5 Objets et équipement](#sec-5.5)
- [5.6 Monde et exploration](#sec-5.6)
- [5.7 Quêtes](#sec-5.7)
- [5.8 Ennemis et PNJ](#sec-5.8)
- [5.9 Sauvegarde](#sec-5.9)
- [5.10 Périmètre MVP vs extensions](#sec-5.10)

## <a id="sec-5.1"></a>5.1 Boucle de gameplay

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

> Deux précisions sur ce schéma : les `GameEvent` ne circulent pas dans un « bus » asynchrone — c'est une simple valeur d'enum que `Game` passe à `QuestLog::notify`, qui met à jour les quêtes et retourne les messages à afficher ([§7.10](07-specifications/07.10-game-quest.md)) ; et la boucle ne s'arrête qu'à la défaite ou à la fin de la quête principale, alors qu'après une victoire ou une fuite elle reprend à l'exploration.

Concrètement, chaque tour de jeu se déroule ainsi :

1. Afficher le lieu, sa description, les sorties et l'état du joueur (PV, niveau).
2. Lire une commande (`look`, `go nord`, `inventory`, `attack 0`, `use 1`…).
3. Si un combat est en cours : exécuter l'action, puis les tours des ennemis.
4. Sinon : exécuter la commande d'exploration (déplacement, discussion, examen).
5. Émettre les `GameEvent` correspondants (lieu visité, objet ramassé, ennemi tué, PNJ abordé…).
6. Mettre à jour les quêtes (`QuestLog::notify`) ; afficher les messages de progression et appliquer les récompenses des quêtes terminées.
7. Vérifier les conditions de fin : la défaite ou la quête principale terminée met fin à la partie, et la partie se sauvegarde si le joueur l'a demandé.

## <a id="sec-5.2"></a>5.2 Classes et statistiques

Dans le MVP (le périmètre minimal du jeu, défini en [§5.10](#sec-5.10)), une partie neuve incarne Aria, guerrière. Les trois classes restent disponibles via `Player::new` (tests et extensions) ; chacune détermine les statistiques de départ, la chance de coup critique et l'attaque spéciale :

| Classe | PV | Attaque | Défense | Vitesse | Critique | Spéciale (tous les 3 tours) |
|--------|----|---------|---------|---------|----------|------------------------------|
| **Guerrier** | 120 | 14 | 8 | 8 | 5 % | *Frappe puissante* : dégâts ×2 |
| **Mage** | 80 | 8 | 4 | 10 | 5 % | *Boule de feu* : ignore la défense |
| **Voleur** | 95 | 11 | 6 | 14 | 20 % | *Attaque sournoise* : coup critique garanti |

- La **spéciale** ne consomme pas de mana, pour rester simple : un compteur de temps de recharge, `special_cooldown`, fait le travail. À 0, la spéciale est disponible. L'utiliser remet le compteur à 3 ; à la fin de chaque round, s'il est positif, il diminue de 1 ; au début de chaque combat, `Game::maybe_start_combat` le remet à 0. Concrètement, une spéciale utilisée au tour 1 redevient disponible au tour 4. Si tu veux aller plus loin, des points de mana sont une extension possible.
- La **fuite** est une action de combat résolue par un jet de dé — sa formule est en [§5.4](#sec-5.4).

## <a id="sec-5.3"></a>5.3 Progression

Le joueur gagne de l'XP en vainquant des ennemis ; voici comment elle se convertit en niveaux.

- Il faut `100 × L` XP pour passer du niveau `L` au niveau `L+1` : 100 pour passer au niveau 2, puis 200, puis 300… Le champ `player.xp` stocke uniquement la **progression dans le niveau courant** (toujours inférieure à `xp_to_next_level()`) : à chaque montée de niveau, le seuil atteint est soustrait. L'XP totale de toute la partie n'est donc pas stockée, mais tu peux la reconstruire en additionnant les seuils.
- Gains par niveau :

| Classe | PV max | Attaque | Défense | Vitesse |
|--------|--------|---------|---------|---------|
| Guerrier | +12 | +2 | +1 | +0 |
| Mage | +6 | +2 | +0 | +1 |
| Voleur | +8 | +1 | +0 | +2 |

- À chaque montée de niveau, les PV sont restaurés au maximum — un choix classique, qui garde le jeu lisible.

## <a id="sec-5.4"></a>5.4 Combat

**Formules de combat** (toutes documentées dans le code) :

```text
initiative      = d20 + vitesse             (jet par participant, au début du combat)
dégâts de base  = max(1, attaque − défense_cible)
critique        = d100 ≤ chance_critique    → dégâts de base × 2 (attaque de base uniquement)
spéciale        = effet de classe (voir ci-dessous), sans jet de critique
fuite           = d100 ≤ clamp(40 + vitesse_joueur − vitesse_ennemi_max, 10, 90)
                  où vitesse_ennemi_max = vitesse du plus rapide des ennemis vivants
```

**Effet des spéciales (cooldown de 3 tours, voir [§5.2](#sec-5.2)) :**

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
6. **Butin et XP** : gérés par `Game::after_combat`, uniquement en cas de `Victory` — l'XP vaut la somme des `xp_reward` des ennemis vaincus, et le butin suit la table [§5.8](#sec-5.8). Une fois le combat terminé, `Game` remet `combat` à `None`.

**Note d'architecture** : le combat n'emprunte jamais le joueur en même temps que les ennemis. `Combat` possède le `Vec<Enemy>`, et reçoit à chaque action un `&mut Player` et un `&mut Dice<R>`. Aucun `RefCell` n'est nécessaire (voir [§3.13](03-concepts-rust.md#sec-3.13)).

## <a id="sec-5.5"></a>5.5 Objets et équipement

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

## <a id="sec-5.6"></a>5.6 Monde et exploration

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
3. les ennemis utilisent les statistiques fixes de la table [§5.8](#sec-5.8) — aucun ajustement selon le niveau du joueur dans le MVP ; un tel ajustement est une extension possible.

Le Donjon fait exception : aucune rencontre aléatoire (`encounter_chance = 0`, `enemies = []`). Entrer dans le Donjon alors que `boss_defeated` est faux déclenche directement le combat contre le Dragon de cendre. Après la victoire, `boss_defeated` passe à vrai et est sauvegardé : le Donjon reste vide aux entrées suivantes. Enfin, si le Dragon a été vaincu avant de parler à l'Ancien, le premier dialogue avec l'Ancien émet aussi `EnemyKilled(Dragon)`, pour que l'objectif de la quête principale ne reste pas bloqué.

**Soins gratuits** : entrer dans le Village soigne automatiquement le joueur au maximum (`Entity::heal` jusqu'à `max_hp()`), avec un message.

---

## <a id="sec-5.7"></a>5.7 Quêtes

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

> **Choix assumé** : les objectifs référencent des **identifiants** (pas des `&Location`). Cela évite les lifetimes dans tout le jeu et rend la sauvegarde triviale — la variante avec références est montrée dans `examples/05_lifetimes.rs` (voir [§3.3](03-concepts-rust.md#sec-3.3)). `GameEvent` est défini ici et ré-exporté par `game/mod.rs`.
>
> **À consulter** : la FAQ ([§15](15-faq.md)) reprend ce choix en trois lignes (« Pourquoi mes quêtes n'utilisent-elles pas de lifetimes ? »), et le [§12.6](12-pieges-et-anti-patterns.md#sec-12.6) en fait un remède général aux conflits d'emprunt.

---

## <a id="sec-5.8"></a>5.8 Ennemis et PNJ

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

## <a id="sec-5.9"></a>5.9 Sauvegarde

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

Exemple de fichier de sauvegarde (forme exacte des DTO en [§7.15](07-specifications/07.15-systems-save.md)) :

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
> - **`boss_defeated`** mémorise la victoire contre le Dragon (voir [§5.6](#sec-5.6)) : sans ce drapeau, le boss réapparaîtrait à chaque entrée, ou resterait inaccessible si la quête n'était pas encore commencée.
> - **Les stats de `PlayerSave` sont les stats de base** du `Character` — celles de la classe et des montées de niveau, hors bonus d'équipement. Au chargement, les objets équipés sont reconstruits depuis `equipped`, et les bonus sont recalculés dynamiquement : aucun double comptage.
> - **`equipped` est un `BTreeMap<EquipmentSlot, ItemBlueprint>`** : l'ordre des clés est déterministe, et les clés d'énumération unité se sérialisent en chaînes JSON (`"MainHand"`).
>
> Enfin, `quests[].objectives[].index` référence l'objectif de même rang dans la définition statique de la quête (`Quest::main_quest()` ou `Quest::goblin_side_quest()`) : le jeu reconstruit la quête par son `id`, sans sauvegarder le texte.

---

## <a id="sec-5.10"></a>5.10 Périmètre MVP vs extensions

Pour finir, une frontière claire : ce que le MVP couvre, et ce que tu pourrais ajouter ensuite.

**MVP** signifie *Minimum Viable Product*, ou **produit minimum viable** : la plus petite version du jeu qui se joue de bout en bout — créer un personnage, explorer, combattre, accomplir une quête, sauvegarder puis reprendre. Le principe est de livrer d'abord cette boucle complète, avec un dépôt compilable et testé à la fin de chaque phase ([§8](08-plan-implementation.md)), et de ne penser aux fonctionnalités supplémentaires qu'ensuite. Dans ce projet, le périmètre du MVP coïncide donc exactement avec les phases 0 à 5.

**MVP (phases 0–5) :**
- 3 classes, 6 zones, 5 ennemis + 1 boss (Dragon de cendre) ;
- inventaire + équipement + consommables ;
- 2 quêtes (principale + secondaire) ;
- combat tour par tour complet (attaque, spéciale, objet, fuite) ;
- sauvegarde/chargement JSON ;
- tests unitaires + intégration ;
- 6 exemples pédagogiques ([§4](04-exemples-pedagogiques.md)).

**Extensions possibles (après le MVP) :**
- Boutique du marchand (or, achat/vente) ;
- Réparation d'équipement (durabilité) ;
- Effets de statut (poison, brûlure) — *tentant à écrire avec `Rc<RefCell>`, mais à éviter : voir [§3.13](03-concepts-rust.md#sec-3.13)* ;
- Génération procédurale de donjons ;
- Éditeur de monde via fichiers TOML ;
- Système de plugins (`dyn` chargé dynamiquement).

> **À consulter** : parmi ces extensions, les effets de statut sembleraient réclamer `Rc<RefCell>` — c'est le contre-exemple détaillé en [§3.13](03-concepts-rust.md#sec-3.13) et le piège du [§12.2](12-pieges-et-anti-patterns.md#sec-12.2), à n'employer qu'en connaissance de cause ; les plugins `dyn` renvoient à la fiche [§3.9](03-concepts-rust.md#sec-3.9).

---

[← §4. Exemples pédagogiques](04-exemples-pedagogiques.md) · [§6. Architecture du projet →](06-architecture.md)
