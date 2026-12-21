[← Sommaire](../GUIDE.md)

# 11. Lire les erreurs du compilateur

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

[← §10. Conventions de code](10-conventions-de-code.md) · [§12. Pièges et anti-patterns →](12-pieges-et-anti-patterns.md)
