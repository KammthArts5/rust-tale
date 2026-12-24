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

> Deux précisions sur ce schéma : les `GameEvent` ne circulent pas dans un « bus » asynchrone — c'est une simple valeur d'enum que `Game` passe à `QuestLog::notify`, qui met à jour les quêtes et retourne les messages à afficher ([§7.10](07-specifications/07.10-game-quest.md)) ; et la boucle ne s'arrête qu'à la commande `quit`, à la fin de l'entrée (EOF), à la défaite ou à la fin de la quête principale, alors qu'après une victoire ou une fuite elle reprend à l'exploration.

Concrètement, chaque tour de jeu se déroule ainsi :

1. Afficher le lieu, sa description, les sorties et l'état du joueur (PV, niveau).
2. Lire une commande (`look`, `go nord`, `inventory`, `attack 0`, `use 1`…).
3. Si un combat est en cours : exécuter l'action, puis les tours des ennemis.
4. Sinon : exécuter la commande d'exploration (déplacement, discussion, examen).
5. Émettre les `GameEvent` correspondants (lieu visité, objet ramassé, ennemi tué, PNJ abordé…).
6. Mettre à jour les quêtes (`QuestLog::notify`) ; afficher les messages de progression et appliquer les récompenses des quêtes terminées.
7. Vérifier les conditions de fin : la défaite ou la quête principale terminée met fin à la partie ; le joueur sauvegarde quand il en fait la demande (il n'y a pas de sauvegarde automatique).

**Les commandes du joueur.** Le parsing (minuscules, accents courants retirés, espaces ignorés) est détaillé dans la fiche [§7.14](07-specifications/07.14-systems-input.md) ; les index sont toujours **0-based**. En combat, `Game::handle` n'accepte que les actions de combat (`attack`, `special`, `use`, `flee`) et `quit` : toute autre commande affiche « Action indisponible en combat. » sans consommer le tour ([§7.12](07-specifications/07.12-game-mod.md)).

| Commande | Alias | Effet | Disponible en combat ? |
|----------|-------|-------|------------------------|
| `look` | `regarder` | Décrit le lieu courant (nom, description, sorties, PNJ). | Non |
| `status` | `statut` | Affiche la fiche du personnage : niveau, PV, ATQ/DEF/VIT effectifs, XP `x/y`. | Non |
| `inventory` | `inventaire` | Liste le sac avec ses index et les six emplacements d'équipement. | Non |
| `quest` | `quetes`, `quêtes` | Affiche le journal de quêtes et la progression de chaque objectif. | Non |
| `go <direction>` | `aller <direction>`, ou directement `nord`/`n`, `sud`/`s`, `est`/`e`, `ouest`/`o` | Se déplace si une sortie existe (verrou des Ruines compris). | Non |
| `talk <nom>` | `parler <nom>` | Parle au PNJ présent dans le lieu courant ; le reste de la ligne est le nom. | Non |
| `use <index>` | `utiliser <index>` | Consomme le consommable d'index `index` du sac. | Oui |
| `equip <index>` | `equiper <index>` | Équipe l'objet d'index `index` ; l'ancien du même slot retourne au sac. | Non |
| `unequip <slot>` | `desequiper <slot>` | Déséquipe un slot (`main`/`mainhand`/`arme`, `off`/`offhand`, `tete`/`head`, `torse`/`chest`, `pieds`/`feet`, `amulette`/`amulet`). | Non |
| `attack <index>` | `attaque <index>`, `attaquer <index>` | En combat uniquement : attaque l'ennemi d'index `index`. | Oui |
| `special` | `speciale`, `spéciale` | En combat uniquement : lance l'attaque spéciale de la classe. | Oui |
| `flee` | `fuir` | En combat uniquement : tente de fuir. | Oui |
| `help` | `aide`, `?` | Affiche la liste des commandes. | Non |
| `save` | `sauver`, `sauvegarder` | Écrit la partie dans `save.json`. | Non |
| `quit` | `quitter` | Termine la boucle de jeu. | Oui (toujours accepté) |

Quelques compléments de comportement :

- Une erreur de **syntaxe** (`commande inconnue : danser`, argument manquant ou invalide) est affichée avec `⚠️` et la boucle continue : elle ne termine jamais la partie.
- Hors combat, `attack`, `special` et `flee` affichent simplement « Pas de combat en cours. » ; `use` y fonctionne comme en exploration.
- Pendant un combat, `save`, `help`, `inventory`, `status`, etc. ne sont pas des actions de combat : elles affichent « Action indisponible en combat. » sans faire jouer les ennemis. La partie ne peut donc être sauvegardée qu'en exploration.

**Exemple de session commentée.** Les lignes précédées de `#` sont des explications, pas des saisies :

```text
> talk ancien          # au Village : démarre les deux quêtes, valide « Parler à l'Ancien »
> equip 0              # équipe l'Épée rouillée : ATQ 14 → 19
> go est               # Village → Forêt ; une rencontre peut démarrer
> attack 0             # en combat : attaque le gobelin d'index 0
> go est               # Forêt → Ruines : accepté si la Clé de la crypte est dans le sac
> quest                # La Lame de l'Aube : 3 Herbes de lune puis le Dragon de cendre
> go nord              # Ruines → Donjon : le Dragon de cendre est déclenché tant qu'il vit
> save                 # sauvegarde en exploration uniquement
```

Le détail des rencontres et des récompenses est en [§5.6](#sec-5.6), [§5.7](#sec-5.7) et [§5.8](#sec-5.8).

## <a id="sec-5.2"></a>5.2 Classes et statistiques

Dans le MVP (le périmètre minimal du jeu, défini en [§5.10](#sec-5.10)), une partie neuve incarne Aria, guerrière. Les trois classes restent disponibles via `Player::new` (tests et extensions) ; chacune détermine les statistiques de départ, la chance de coup critique et l'attaque spéciale :

| Classe | PV | Attaque | Défense | Vitesse | Critique | Spéciale (tous les 3 tours) |
|--------|----|---------|---------|---------|----------|------------------------------|
| **Guerrier** | 120 | 14 | 8 | 8 | 5 % | *Frappe puissante* : dégâts ×2 |
| **Mage** | 80 | 8 | 4 | 10 | 5 % | *Boule de feu* : ignore la défense |
| **Voleur** | 95 | 11 | 6 | 14 | 20 % | *Attaque sournoise* : dégâts ×2, sans jet de critique |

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

**Exemple chiffré.** Un guerrier niveau 1 commence avec 120 PV et 0 XP ; le seuil du niveau 2 est `100 × 1 = 100` XP. S'il tue cinq gobelins (20 XP chacun), il gagne 100 XP : `gain_xp` passe au niveau 2 et stocke le reste, soit 0 XP ; ses stats deviennent 132 PV max, 16 ATQ, 9 DEF et 8 VIT, et ses PV sont restaurés à 132/132. S'il termine au même moment la quête secondaire « Nuisance gobeline » (80 XP), il encaisse 180 XP au total : niveau 2 avec 80 XP de reste, et le seuil du niveau 3 est désormais 200 XP. Le reste de la règle est testé dans [§7.7](07-specifications/07.07-game-entity.md).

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
| Voleur | *Attaque sournoise* | `2 × base_damage_against(cible)` (dégâts doublés, sans jet de critique ni mention « critique ») |

La spéciale cible le **premier ennemi vivant** (plus petit index de `Combat::enemies()`).

**Exemple chiffré.** Un guerrier équipé de l'Épée rouillée a 19 ATQ effectifs (14 de base + 5) et 8 VIT. Face à un gobelin (30 PV, 2 DEF, 9 VIT) :

- attaque de base : `max(1, 19 − 2) = 17` dégâts ; sur un coup critique (jet de pourcentage ≤ 5), `17 × 2 = 34` dégâts ;
- *Frappe puissante* : `2 × 17 = 34` dégâts, sans jet de critique ; elle tue le gobelin en un seul coup. Le compteur est remis à 3 à l'usage puis décrémenté en fin de chaque round : utilisée au round 1, il vaut 3 juste après l'action, puis 2 à la fin du round 1, 1 à la fin du round 2 et 0 à la fin du round 3 ; la spéciale est donc de nouveau disponible au round 4 (une spéciale toutes les quatre actions contre un ennemi qui survit) ;
- initiative : `d20 + 8` contre `d20 + 9` ; si le joueur obtient 10 (total 18) et le gobelin 9 (total 18), le joueur agit en premier car l'égalité lui profite ; si le gobelin obtient 10 (total 19), il frappe d'abord, puis le joueur agit, puis le gobelin riposte : deux salves ennemies au round 1 ;
- fuite : `clamp(40 + 8 − 9, 10, 90) = 39 %` contre un gobelin ; 35 % contre un loup (13 VIT) et 42 % contre un ogre (6 VIT).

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

**Cas limites et erreurs.** Une action invalide est rejetée **avant toute mutation** : elle ne consomme ni le tour, ni le cooldown, ni un consommable. Les cas explicites sont :

- cibler un index hors bornes (`Attack` ou `Special` sans ennemi vivant) → `CombatError::InvalidTarget` ; viser un ennemi mort → `CombatError::TargetDead` ;
- lancer la spéciale pendant son cooldown, agir dans un combat terminé → `CombatError::ActionUnavailable` ; agir avec un joueur déjà mort → `CombatError::AttackerIncapacitated` ;
- utiliser un index d'objet hors bornes ou un objet non consommable → `CombatError::Item(...)` ;
- si le joueur meurt pendant la salve d'initiative adverse du round 1, son action n'est pas exécutée et l'état passe à `Defeat` ;
- une fuite réussie passe à `Fled` et **saute la riposte** des ennemis ; une fuite ratée affiche « Fuite échouée. », subit la riposte et laisse le combat continuer ; dans les deux cas, aucun butin ni XP n'est accordé pour une fuite ;
- à la victoire, l'XP et le butin sont distribués par `Game::after_combat`, puis les événements `EnemyKilled` alimentent les quêtes ; à la défaite, le jeu affiche le message de mort et s'arrête (sans sauvegarde automatique).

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

**Cas limites d'inventaire et d'équipement.** Le sac du joueur commence avec 3 objets sur 12 (Épée rouillée et deux Potions de soin). Les situations de bord sont volontairement traitées sans perte silencieuse :

| Situation | Comportement |
|-----------|--------------|
| Sac plein (12/12) et nouvel objet | `InventoryError::Full` ; pour un butin ou une récompense, `Game` affiche « Inventaire plein : {nom} perdu. » et l'objet n'est pas ajouté. |
| Équiper un objet alors qu'un objet occupe déjà le slot | L'objet choisi quitte d'abord le sac, libérant une place ; l'ancien est déséquipé (hook `on_unequip`), remis dans le sac, puis le nouveau est équipé. `Inventory::equip` retourne un seul message, qui concatène les deux étapes (déséquipement de l'ancien, puis équipement du nouveau). |
| Déséquiper alors que le sac est plein | `InventoryError::Full` et l'objet **reste équipé** : la capacité est vérifiée avant le retrait pour éviter une perte silencieuse. |
| Déséquiper un slot vide | `InventoryError::SlotEmpty`. |
| Équiper un index invalide ou un objet non équipable | `InventoryError::InvalidIndex` ou `InventoryError::NotEquippable` ; le sac n'est pas modifié. |
| Utiliser un consommable avec des PV déjà pleins | L'objet est tout de même consommé et le message annonce « rend X PV » ; le soin est simplement plafonné à `max_hp()` par `Entity::heal`. C'est un choix de simplicité du MVP. |
| Utiliser un index invalide ou un objet non consommable | `InventoryError::InvalidIndex` ou `UseError::NotConsumable` ; l'objet n'est pas retiré. |
| Amulette équipée puis retirée | Les PV courants sont re-bornés à `max_hp()` effectif après chaque changement d'équipement (`Player::equip_item`/`unequip_slot`). |

> **À consulter** : les règles de `Inventory` sont détaillées dans [§7.8](07-specifications/07.08-game-inventory.md), les hooks et `ItemBlueprint` dans [§7.4](07-specifications/07.04-traits-item.md), et les tests de bord correspondants dans [§9](09-strategie-de-tests.md).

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

**Parcours conseillé.** Le monde forme une boucle, mais l'ordre le plus naturel pour une première partie est le suivant :

1. **Village** : parler à l'Ancien (`talk ancien`) **avant** de partir, puis équiper l'Épée rouillée (`equip 0`). Parler d'abord active les objectifs `Collect` : les herbes ramassées avant le dialogue ne seraient pas comptées.
2. **Forêt** : enchaîner les gobelins jusqu'à obtenir 3 Herbes de lune (butin garanti de chaque gobelin) et la Clé de la crypte (garantie au premier gobelin tant qu'elle est absente du sac). Cinq gobelins terminent en plus la quête secondaire ; les loups donnent parfois une potion.
3. **Ruines** : la porte est à l'est de la Forêt avec la clé (non consommée). Les squelettes rapportent 35 XP et parfois une potion ; au nord, le Donjon déclenche le boss.
4. **Routes et Cavernes (optionnel)** : le chemin Village → Routes → Cavernes → Donjon évite la clé et permet de récupérer l'Armure de cuir (bandit) et la Cotte de mailles (ogre), ainsi que de l'XP avant le Dragon.
5. **Donjon** : le Dragon de cendre (200 PV, 250 XP, Amulette du dragon) se déclenche tant que `boss_defeated` est faux. S'il est vaincu après que les trois objectifs de la quête principale sont complets, la partie se termine immédiatement ; s'il est vaincu avant d'avoir parlé à l'Ancien ou récolté les herbes, le drapeau `boss_defeated` est conservé et il faudra finir les objectifs manquants (le premier dialogue avec l'Ancien émet aussi `EnemyKilled(Dragon)`).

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
- En parlant à l'Ancien (Village, `NpcId(1)`) pour la première fois, `Game` ajoute la quête principale et la quête secondaire au journal `QuestLog`, dans l'état `InProgress`, puis émet `GameEvent::NpcTalked(NpcId(1))`. L'objectif `TalkTo` de la quête principale est donc validé immédiatement après l'ajout, et les dialogues suivants se contentent de réafficher les mêmes répliques du PNJ — l'objectif courant se consulte avec la commande `quest` — sans redémarrer les quêtes.
- La quête secondaire est donc active dès le premier dialogue avec l'Ancien (elle n'a qu'un seul objectif).
- Les objectifs `Collect` comptent les **ramassages** (événements `ItemGained`) ; utiliser une Herbe de lune après l'avoir ramassée ne fait pas régresser la progression. Un objectif déjà complété n'est plus mis à jour.
- Terminer la quête principale (tous ses objectifs complétés) déclenche la victoire : récompenses appliquées, message de félicitations, puis `Game::running = false`.

**Cycle de vie et propagation des événements.**

```text
NotStarted ──QuestLog::start()──► InProgress ──tous les objectifs complétés──► Completed
                                  (les événements sont reçus)                 (les événements sont ignorés)
```

`QuestLog::notify` ne parcourt que les quêtes `InProgress`. Pour chaque objectif non complété, la correspondance événement → objectif est :

| Événement | Objectif concerné | Effet |
|-----------|-------------------|-------|
| `NpcTalked(npc)` | `TalkTo { npc }` | L'objectif devient complété en un seul événement si l'identifiant correspond. |
| `LocationVisited(lieu)` | `Visit { location }` | L'objectif devient complété si le lieu correspond. |
| `EnemyKilled(kind)` | `Kill { kind, required, current }` | `current` augmente de 1 (plafonné à `required`) ; l'objectif est complété quand `current >= required`. |
| `ItemGained(nom)` | `Collect { item_name, required, current }` | `current` augmente de 1 si le nom correspond exactement ; compter les ramassages, pas le contenu du sac. |
| Tout autre événement | — | Ignoré (`apply` retourne `false`) : aucun message n'est émis. |

Deux conséquences pratiques : un objectif déjà complété n'est plus mis à jour, et un événement survenu **avant** l'activation de la quête n'est pas rejoué (d'où le conseil de parler à l'Ancien tôt). La progression affichée par la commande `quest` est la moyenne des fractions `current / required` (ou 1/0 selon l'état pour `Visit`/`TalkTo`) ; 3 gobelins sur 5 donnent donc 60 %. Les récompenses ne sont appliquées qu'une seule fois, au passage à `Completed`, par `Game::notify_quests` : `QuestLog` ne connaît pas `Player` et retourne un `QuestUpdate` ([§7.10](07-specifications/07.10-game-quest.md)).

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

**Quand et comment la sauvegarde a lieu.**

- La commande `save` n'est acceptée qu'en **exploration** : en combat, `Game::handle` répond « Action indisponible en combat. » (voir [§5.1](#sec-5.1)).
- `save` écrit un instantané complet dans `save.json` (répertoire courant) via `systems::save::save` ; `quit` ne sauvegarde pas implicitement, et aucune sauvegarde automatique n'a lieu après une victoire ou une défaite.
- Au lancement, `main.rs` charge `save.json` s'il existe (`save::load` puis `Game::from_save`) ; sinon il crée une partie neuve. Il n'existe pas de commande `load` en cours de partie.
- `SaveData` sérialise le joueur, le lieu, `boss_defeated` et les quêtes ; le **RNG et le combat en cours ne sont pas sauvegardés**. Au chargement, `combat` vaut `None`, `running` vaut `true` et un nouveau générateur `StdRng::from_os_rng()` est créé : les rencontres et jets futurs diffèrent donc d'un rechargement à l'autre.
- `save::load` lit le JSON et vérifie la version ; `Game::from_save` valide ensuite la cohérence complète. Les erreurs de fichier ou de JSON remontent en `GameError::Io` / `GameError::Serde` ; les rejets de format ou de contenu sont enveloppés dans `GameError::Save`.

| Cas au chargement | Résultat |
|-------------------|----------|
| JSON illisible ou mal formé | `GameError::Io` ou `GameError::Serde` |
| `version > SAVE_VERSION` (`1`) | `SaveError::UnsupportedVersion(version)` via `GameError::Save` |
| Lieu inconnu (`LocationId` hors 1–6) | `SaveError::InvalidData("lieu inconnu : id …")` |
| Quête inconnue (`QuestId` hors 1–2) | `SaveError::InvalidData("quête inconnue : id …")` |
| Index d'objectif hors bornes | `SaveError::InvalidData("index d'objectif hors bornes : …")` |
| Objet non équipable placé dans `equipped` | `SaveError::InvalidData("objet non équipable dans l'emplacement …")` |
| Objet équipé dont le slot ne correspond pas à la clé | `Inventory::restore` renvoie `InventoryError::SlotMismatch`, converti en `SaveError::InvalidData` |
| Sac de plus de 12 objets | `Inventory::restore` renvoie `InventoryError::Full`, converti en `SaveError::InvalidData` |
| `hp` supérieur aux PV max effectifs (bonus d'amulette compris) | Pas une erreur : `hp` est borné à `max_hp()` effectif |
| `boss_defeated` | Restauré tel quel |
| Combat en cours | Non sauvegardé ; `combat = None` au chargement |

> **Détail d'implémentation** : `validate_version` accepte toute version `<= SAVE_VERSION` (y compris `0`) et refuse seulement les versions futures ; il n'existe pas encore de migration de format. Le test d'aller-retour (`Game::to_save` → `Game::from_save`) compare les DTO et vérifie que `boss_defeated` et le lieu sont conservés ([§7.15](07-specifications/07.15-systems-save.md), [§9.4](09-strategie-de-tests.md#sec-9.4)).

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

**Comment aborder une extension.** Pour ajouter une fonctionnalité sans casser le MVP, suis toujours le même chemin :

1. **Écrire la règle** dans cette section (ou noter pourquoi elle reste hors MVP) : comportement attendu, cas limites, effet sur la sauvegarde.
2. **Choisir le point d'extension** dans le tableau « Où ajouter quoi ? » de [§6.3](06-architecture.md#sec-6.3) et mettre à jour la fiche [§7](07-specifications/README.md) du module concerné.
3. **Implémenter au plus petit endroit** : un nouveau variant d'enum force le compilateur à lister tous les `match` à compléter ; préfère cela à un `bool` dispersé.
4. **Préserver la sauvegarde** si l'extension ajoute un état persistant : nouveau champ dans le DTO (`SaveData`/`PlayerSave`/…), variante de `ItemBlueprint` ou nouvelle valeur d'énumération sérialisable, puis validation dans `Game::from_save`.
5. **Ajouter les tests au bon étage** : test unitaire du module, test d'intégration `tests/game_flow.rs` si le parcours change, et doc test si l'API publique gagne un exemple ([§9](09-strategie-de-tests.md)).
6. **Mettre à jour la documentation** : fiche [§7](07-specifications/README.md), `README.md` pour les commandes visibles, et journal de progression ([§17](17-journal-de-progression.md)) si tu suis le plan.
7. **Vérifier** avec le rituel de fin de phase (`cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`) et commiter l'extension séparément.

---

[← §4. Exemples pédagogiques](04-exemples-pedagogiques.md) · [§6. Architecture du projet →](06-architecture.md)
