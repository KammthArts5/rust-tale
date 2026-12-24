[← Sommaire](../GUIDE.md)

# 12. Pièges et anti-patterns

Chaque piège de cette section correspond à un réflexe hérité d'autres langages, ou à une facilité tentante. Pour chacun : le symptôme, pourquoi c'est un piège, et le remède appliqué dans ce projet.

## <a id="sec-12.1"></a>12.1 « Je clone pour faire taire le compilateur »

```rust
// ❌ clone réflexe
let name = player.character.name.clone();
println!("{}", name);

// ✅ emprunt
let name = &player.character.name;
println!("{}", name);
```

Règle : **cloner quand on veut deux propriétaires indépendants**, pas pour contourner un emprunt mal placé.

## <a id="sec-12.2"></a>12.2 `Rc<RefCell<T>>` partout

Le symptôme : un panic à l'exécution (`already borrowed`). La cause : des données partagées et mutables, là où un seul propriétaire suffirait. Les remèdes sont architecturaux : champs disjoints, identifiants, passage explicite de `&mut`, `split_at_mut`.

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

Le compilateur vérifie l'exhaustivité ; les fautes de frappe disparaissent.

**Nuance assumée dans ce projet** : pour rester lisible, les noms d'objets et de PNJ traversent encore certaines frontières sous forme de chaînes (`GameEvent::ItemGained(String)`, `ObjectiveTarget::Collect { item_name: String }`, `Command::Talk(String)`). C'est un compromis pédagogique, pas une recommandation générale : les constantes `POTION_NAME`, `MOON_HERB_NAME` et `CRYPT_KEY_NAME` définies dans `items/mod.rs` évitent les fautes de frappe, `Command::Talk` est résolu en `NpcId` via le monde, et une extension rigoureuse remplacerait `item_name: String` par un `ItemId` (newtype) ou un enum d'objets. Les types fermés du jeu (classes, ennemis, directions, slots, états de quête) sont bien des enums.

## <a id="sec-12.4"></a>12.4 Abstractions prématurées

Ne crée pas de trait avant d'avoir **deux implémentations réelles** : un trait à une seule implémentation ajoute de l'indirection sans bénéfice. Exceptions admises : les contrats de test (mocking), et le trait public destiné à recevoir des implémentations derrière un trait object — c'est le cas de `Consumable`, qui n'a qu'une implémentation concrète (`Potion`) mais sert de contrat ouvert pour tout futur consommable ([§3.9](03-concepts-rust.md#sec-3.9), [§7.4](07-specifications/07.04-traits-item.md)).

## <a id="sec-12.5"></a>12.5 `unwrap()` dans le code de jeu

```rust
// ❌ panic si l'inventaire est vide
let item = inventory.remove(0).unwrap();

// ✅ erreur typée propagée
let item = inventory.remove(0)?;
```

`unwrap()` reste acceptable dans les tests et pour les invariants démontrés (`expect("invariant : …")`).

## <a id="sec-12.6"></a>12.6 Combattre le borrow checker par l'architecture

Quand l'emprunt bloque, se demander :
- La donnée devrait-elle être **possédée ailleurs** ?
- Peut-on **séparer** en deux structures ?
- Peut-on **copier un ID** plutôt qu'emprunter l'objet ?
- Les emprunts peuvent-ils être **séquentiels** plutôt que simultanés ?

C'est presque toujours un problème de **répartition des données**, pas de syntaxe.

## <a id="sec-12.7"></a>12.7 Checklist anti-piège avant commit

- [ ] Aucun `unwrap()` hors tests.
- [ ] Aucun `clone()` sans justification.
- [ ] Aucun `RefCell` sans commentaire `WHY`.
- [ ] Erreurs typées, pas de `String` d'erreur ad hoc.
- [ ] `cargo clippy --all-targets -- -D warnings` propre.
- [ ] Tests des cas limites écrits.

---

[← §11. Lire les erreurs du compilateur](11-erreurs-compilateur.md) · [§13. Glossaire →](13-glossaire.md)
