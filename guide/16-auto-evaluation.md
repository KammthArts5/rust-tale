[← Sommaire](../GUIDE.md)

# 16. Auto-évaluation

Après chaque phase, vérifie que tu sais répondre **sans regarder le code** :

## Ownership et borrowing

1. Pourquoi `let b = a;` invalide-t-il `a` pour un `String` mais pas pour un `u32` ?
2. Quelle différence entre `Copy` et `Clone` ? Donner un type `Clone` mais pas `Copy`.
3. Combien de `&mut T` simultanés sont autorisés ? Et de `&T` ?
4. Un emprunt vit-il toujours jusqu'à la fin du bloc ?
5. Pourquoi passer `&mut player` à une méthode appelée sur `player.inventory` échoue-t-il, et comment `Player::equip_item` résout-il le conflit ?
6. Quand une lifetime explicite est-elle nécessaire ?

## Traits et génériques

7. Quelle est la différence entre une méthode par défaut et une méthode requise ?
8. Que promet exactement `-> impl Trait` et en quoi diffère-t-il d'un paramètre générique ?
9. Pourquoi une méthode générique dans un trait empêche-t-elle `Box<dyn Trait>` ?
10. Que signifie `where Self: Sized` ?
11. Quand préférer un enum à `dyn Trait` ?

## Enums et matching

12. Pourquoi `Option<T>` est-il préférable à `null` ?
13. Que se passe-t-il si un `match` oublie un variant ?
14. Différence entre `if let` et `match` ?

## Erreurs

15. Quand utiliser `panic!` plutôt que `Result` ?
16. Que fait `?` exactement ? Quel trait est requis ?
17. Pourquoi `#[from]` simplifie-t-il la propagation ?

## Architecture

18. Pourquoi `Player` contient-il `Character` au lieu d'en hériter ?
19. Pourquoi l'inventaire ne contient-il pas des `&dyn Item` ?
20. Pourquoi `Game` possède-t-il toutes les données au lieu de les partager ?

**Réponses** : relire les sections [§3.1](03-concepts-rust.md#sec-3.1) à [§3.13](03-concepts-rust.md#sec-3.13) et [§5.4](05-architecture.md#sec-5.4).

---

[← §15. FAQ](15-faq.md) · [§17. Journal de progression →](17-journal-de-progression.md)
