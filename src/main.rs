//! Point d'entrée mince : charge la sauvegarde ou démarre une partie.
//!
//! // CONCEPT: `main` reste mince et délègue toute la logique à la
//! bibliothèque `rust_tale` ; il ne redéclare aucun module.
//! // WHY: garder la boucle dans `Game` permet les tests d'intégration avec
//! une entrée/sortie injectée (`Cursor`, `Vec<u8>`) sans toucher au terminal.
//! // ALTERNATIVE: tout écrire dans `main.rs` ; plus court à démarrer, mais
//! rend le jeu intestable et empêche `tests/` d'importer la bibliothèque.
//! // WARNING: ne pas ajouter `mod errors;` ici : les modules vivent déjà dans
//! `src/lib.rs`, les redéclarer créerait des types dupliqués.
//! // EXERCICE: ajouter une option `--nouvelle-partie` qui ignore `save.json`
//! et comparer le démarrage avec et sans fichier existant.
//! // RUST BOOK: ch. 7.1 (Packages and Crates) et ch. 12.3 (Refactoring).

use std::io;
use std::path::Path;

use rust_tale::errors::Result;
use rust_tale::game::Game;
use rust_tale::systems::save;

fn main() -> Result<()> {
    // Si `save.json` existe, on reprend la partie ; sinon on en crée une neuve.
    let path = Path::new(save::SAVE_PATH);
    let mut game = if path.exists() {
        let data = save::load(path)?;
        Game::from_save(data)?
    } else {
        Game::new()
    };
    let stdin = io::stdin();
    let stdout = io::stdout();
    game.run_with(stdin.lock(), stdout.lock())
}
