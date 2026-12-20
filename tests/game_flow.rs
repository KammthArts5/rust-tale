// tests/game_flow.rs — utilise la bibliothèque `rust_tale` (src/lib.rs)
use std::io::Cursor;

use rust_tale::game::Game;
use rust_tale::game::world::LocationId;
use rust_tale::systems::save::SaveData;

#[test]
fn full_scenario_look_inventory_quit() {
    let input = Cursor::new("look\ninventory\nquit\n");
    let mut output = Vec::new();

    let mut game = Game::new_seeded(42); // pas de combat dans ce scénario
    game.run_with(input, &mut output).unwrap();

    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("Village")); // rendu du lieu de départ
    assert!(text.contains("Inventaire")); // en-tête de la liste du sac
    assert!(text.contains("Épée rouillée")); // objet de départ
    assert!(text.contains("Potion de soin"));
}

#[test]
fn talking_to_ancient_opens_both_quests() {
    let input = Cursor::new("talk ancien\nquest\nquit\n");
    let mut output = Vec::new();

    let mut game = Game::new_seeded(42);
    game.run_with(input, &mut output).unwrap();

    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("Les ténèbres montent du Donjon…"));
    assert!(text.contains("La Lame de l'Aube"));
    assert!(text.contains("Nuisance gobeline"));
    assert!(text.contains("Parler à l'Ancien du village"));
}

#[test]
fn help_and_unknown_command_do_not_stop_the_game() {
    let input = Cursor::new("help\ndanser\nstatus\nquit\n");
    let mut output = Vec::new();

    let mut game = Game::new_seeded(42);
    game.run_with(input, &mut output).unwrap();

    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("Commandes disponibles"));
    assert!(text.contains("commande inconnue : danser"));
    assert!(text.contains("PV : 120/120"));
    assert!(text.contains("ATQ : 14"));
}

#[test]
fn equip_then_inventory_shows_equipped_weapon_and_updated_stats() {
    let input = Cursor::new("equip 0\nstatus\ninventory\nquit\n");
    let mut output = Vec::new();

    let mut game = Game::new_seeded(42);
    game.run_with(input, &mut output).unwrap();

    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("Épée rouillée équipé."));
    assert!(text.contains("ATQ : 19"));
    assert!(text.contains("Main dominante : Épée rouillée"));
}

#[test]
fn save_data_round_trip_restores_location_and_resumes_game() {
    let game = Game::new_seeded(42);
    let mut data: SaveData = game.to_save();
    data.current_location = LocationId(2); // Forêt, sans combat au chargement
    data.boss_defeated = true;

    let restored = Game::from_save(data.clone()).expect("sauvegarde valide");
    assert_eq!(restored.to_save(), data);

    let mut output = Vec::new();
    let mut restored = restored;
    restored
        .run_with(Cursor::new("look\nquit\n"), &mut output)
        .unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("Forêt"));
    assert!(text.contains("Sorties : ouest → Village, est → Ruines"));
}
