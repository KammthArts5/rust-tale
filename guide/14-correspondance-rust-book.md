[← Sommaire](../GUIDE.md)

# 14. Correspondance avec le Rust Book

Chaque chapitre du Rust Book, relié à la fiche du guide qui le traite et au fichier du code qui l'illustre :

| Chapitre du Rust Book | Où dans ce guide | Où dans le code |
|-----------------------|------------------|-----------------|
| 3. Common Programming Concepts | [§3.4](03-concepts-rust.md#sec-3.4), [§3.6](03-concepts-rust.md#sec-3.6) | partout |
| 4. Ownership, References, Slices | [§3.1](03-concepts-rust.md#sec-3.1), [§3.2](03-concepts-rust.md#sec-3.2) | `inventory.rs`, `combat.rs`, `examples/01` |
| 5. Structs | [§3.4](03-concepts-rust.md#sec-3.4) | `entity.rs`, `items/*` |
| 6. Enums & Pattern Matching | [§3.5](03-concepts-rust.md#sec-3.5), [§3.6](03-concepts-rust.md#sec-3.6) | `input.rs`, `quest.rs`, `combat.rs` |
| 7. Modules | [§3.10](03-concepts-rust.md#sec-3.10) | arborescence `src/` |
| 8. Collections | [§3.12](03-concepts-rust.md#sec-3.12), [§7.8](07-specifications/07.08-game-inventory.md), [§7.11](07-specifications/07.11-game-world.md) | `inventory.rs`, `world.rs` |
| 9. Error Handling | [§3.11](03-concepts-rust.md#sec-3.11) | `errors.rs`, `examples/06` |
| 10.1 Generics | [§3.8](03-concepts-rust.md#sec-3.8) | `dice.rs`, `game/mod.rs`, `examples/04` |
| 10.2 Traits | [§3.7](03-concepts-rust.md#sec-3.7) | `traits/*`, `examples/03` |
| 10.3 Lifetimes | [§3.3](03-concepts-rust.md#sec-3.3) | `world.rs`, `examples/05` |
| 11. Testing | [§9](09-strategie-de-tests.md) | `#[cfg(test)]`, `tests/game_flow.rs` |
| 12. I/O Project | [§7.12](07-specifications/07.12-game-mod.md) | `main.rs`, `game/mod.rs` |
| 13. Iterators & Closures | [§7.8](07-specifications/07.08-game-inventory.md), [§7.10](07-specifications/07.10-game-quest.md) | `inventory.rs`, `quest.rs` |
| 15. Smart Pointers | [§3.9](03-concepts-rust.md#sec-3.9), [§3.13](03-concepts-rust.md#sec-3.13) | `Box<dyn Trait>`, mention `Rc<RefCell>` |
| 16. Fearless Concurrency | *(hors périmètre)* | — |
| 18. Object-Oriented Programming Features | [§2](02-rust-et-la-poo.md), [§3.9](03-concepts-rust.md#sec-3.9) | `traits/*`, `items/mod.rs` |
| 19. Patterns | [§3.6](03-concepts-rust.md#sec-3.6) | `input.rs`, `combat.rs`, `quest.rs` |
| Appendix C. Derivable Traits | [§3.12](03-concepts-rust.md#sec-3.12) | `items/*`, `entity.rs` |

> **Numérotation** : table de l'édition actuelle du Rust Book, où le chapitre 17 est consacré à l'asynchronisme. Dans les éditions plus anciennes, la POO était le chapitre 17 et les patterns le chapitre 18.

---

[← §13. Glossaire](13-glossaire.md) · [§15. FAQ →](15-faq.md)
