use durak_core::{deck::DeckSize::TwentyFour, game::{Game, GameState::Playing}};

fn main() {
    println!("Durak CLI");
    println!("Creating the game");
    let mut game = Game::new(2, TwentyFour);
    let players_count = game.get_players_count();
    println!("Checking the Game");
    println!("Deck: {:?}.", game.get_cards());
    println!("Players Count: {}", game.get_players_count());
    game.deal();
    game.turn_init();
    println!("Deck length: {}", game.get_deck_len());
    println!("Deck after init: {:?}", game.get_cards());
    for i in 0..players_count {
        println!("Player {i} hand: {:b}", game.get_hand(i));
    }
    println!("Trump is: {}", game.get_trump_card() % 4);
    println!("attacker: {}", game.get_attacker());
    println!("defender: {}", game.get_defender());
    println!("defender hand: {}", game.get_hand(game.get_defender()).trailing_zeros());


    while game.get_state() == Playing {
        let table = game.get_table();
        let mut uncovered_slot: Option<u8> = None;        
        for i in 0..6 {
            if table.attack_cards[i].is_some() && table.defense_cards[i].is_none() {uncovered_slot = Some(i as u8); break;}}
                if let Some(slot) = uncovered_slot {
                    let mut defended = false;
                    for i in 0..52{
                        if game.defend(slot as u8, i).is_ok() {println!("Defended"); defended=true; break;};
                    }
                    if !defended{game.take().unwrap()}
                } else {
                    let mut attacked = false;
                    for i in 0..52{
                        if game.attack(i).is_ok() {println!("Attacked"); attacked=true; break; };
                    }
                    if !attacked {game.pass().unwrap()}
            };

        for i in 0..players_count {
            println!("Player {i} hand: {:b}", game.get_hand(i));
        }
        println!("GameState: {:?}", game.get_state())
    }
}
