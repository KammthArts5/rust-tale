//! Exemple pédagogique : lifetimes, élision et PhantomData.
//!
//! CONCEPT: `'world` relie une référence aux données qu'elle emprunte ; le compilateur interdit de la dépasser.
//! WHY: `World::location` rend `Option<&Location>` : l'élision le lie à `&self` ; le vrai jeu préfère des IDs.
//! ALTERNATIVE: `&'world Location` dans `Quest<'world>` évite les recherches, mais impose `'world` partout.
//! WARNING: retourner une référence vers une variable locale ne compile pas (E0515).
//! EXERCICE: essayez de garder `quest` après `drop(world)` : le borrow checker refuse (E0505).
//! RUST BOOK: ch. 4.2 (References), ch. 10.3 (Lifetimes) et ch. 15.1 (PhantomData).

use std::collections::HashMap;
use std::marker::PhantomData;

struct World {
    locations: HashMap<u32, Location>,
}
struct Location {
    name: String,
}
enum EnemyKind {
    Goblin,
}
struct Quest<'world> {
    title: String,
    objectives: Vec<Objective<'world>>,
    // PhantomData dit « ce type utilise 'world » sans donnée runtime.
    _world: PhantomData<&'world World>,
}
struct Objective<'world> {
    description: String,
    target: ObjectiveTarget<'world>,
    completed: bool,
}
enum ObjectiveTarget<'world> {
    Visit { location: &'world Location },
    Kill { kind: EnemyKind, required: u32 },
}

impl World {
    fn add_location(&mut self, id: u32, name: &str) {
        self.locations.insert(id, Location { name: name.into() });
    }
    // Signature élidée équivalente à :
    //   fn location<'a>(&'a self, id: u32) -> Option<&'a Location>
    fn location(&self, id: u32) -> Option<&Location> {
        self.locations.get(&id)
    }
}

impl<'world> Quest<'world> {
    fn new(title: &str, _world: &'world World) -> Self {
        Self {
            title: title.into(),
            objectives: Vec::new(),
            _world: PhantomData,
        }
    }
    fn visit_objective(&mut self, location: &'world Location) {
        self.objectives.push(Objective {
            description: "Explorer la région".into(),
            target: ObjectiveTarget::Visit { location },
            completed: false,
        });
    }
    fn kill_objective(&mut self, required: u32) {
        self.objectives.push(Objective {
            description: "Nettoyer la forêt".into(),
            target: ObjectiveTarget::Kill {
                kind: EnemyKind::Goblin,
                required,
            },
            completed: false,
        });
    }
    fn summary(&self) -> String {
        let mut details = Vec::new();
        for objective in &self.objectives {
            let target = match &objective.target {
                ObjectiveTarget::Visit { location } => format!("visiter {}", location.name),
                ObjectiveTarget::Kill { kind, required } => {
                    let kind = match kind {
                        EnemyKind::Goblin => "Gobelin",
                    };
                    format!("tuer {required} {kind}")
                }
            };
            let state = if objective.completed {
                "fait"
            } else {
                "en cours"
            };
            details.push(format!("{} ({target}) [{state}]", objective.description));
        }
        format!("{} : {}", self.title, details.join(" ; "))
    }
}

fn main() {
    let mut world = World {
        locations: HashMap::new(),
    };
    world.add_location(1, "Village");
    world.add_location(2, "Forêt");
    // Emprunt éphémère : `&Location` vit aussi longtemps que `world` est immobile.
    if let Some(location) = world.location(1) {
        println!("Lieu épinglé par ID : {}", location.name);
    }
    // `quest` emprunte `world` : le compilateur les lie pour toute la portée.
    let mut quest = Quest::new("La Lame de l'Aube", &world);
    if let Some(forest) = world.location(2) {
        println!("Visite liée à 'world : {}", forest.name);
        quest.visit_objective(forest);
    }
    quest.kill_objective(5);
    println!("{}", quest.summary());
    println!("Récapitulatif : élision, références et PhantomData maîtrisés.");
}
