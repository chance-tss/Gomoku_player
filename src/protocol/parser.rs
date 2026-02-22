/*
** EPITECH PROJECT, 2025
** G-AIA-500-COT-5-1-gomoku-4
** File description:
** parser.rs
*/

// Parse les commandes du gestionnaire de tournoi (Pbrain protocol)

use super::Event; // Event est maintenant défini dans src/protocol/mod.rs
use crate::board::bitboard::Move; // Player n'est plus nécessaire ici

/// Parse une ligne de commande et retourne un Event
pub fn parse_command(input: &str) -> Event {
    let command = input.trim();

    if command.is_empty() {
        return Event::Unknown("Empty command".to_string());
    }

    let parts: Vec<&str> = command.split_whitespace().collect();

    match parts[0].to_uppercase().as_str() {
        "START" => parse_start(&parts),
        "TURN" => parse_turn(&parts),
        "BEGIN" => Event::Begin,
        
        "BOARD" => Event::Board, 
        
        "END" => Event::End,
        _ => Event::Unknown(format!("Unknown command: {}", parts[0])),
    }
}

fn parse_start(parts: &[&str]) -> Event {
    if parts.len() < 2 {
        return Event::Unknown("START command requires size parameter".to_string());
    }

    match parts[1].parse::<u8>() {
        Ok(size) => {
            // Gomoku standard est souvent 15 ou 20, on accepte une plage large
            if size == 20 {
                Event::Start(size)
            } else {
                Event::Unknown(format!("ERROR message - unsupported size or other error", size))
            }
        }
        Err(_) => Event::Unknown(format!("Invalid size parameter: {}", parts[1])),
    }
}

fn parse_turn(parts: &[&str]) -> Event {
    if parts.len() < 2 {
        return Event::Unknown("TURN command requires coordinates".to_string());
    }

    let coords: Vec<&str> = parts[1].split(',').collect();

    if coords.len() != 2 {
        return Event::Unknown(format!("Invalid coordinates format: {}", parts[1]));
    }

    match (coords[0].parse::<u8>(), coords[1].parse::<u8>()) {
        (Ok(x), Ok(y)) => Event::OpponentMoved(Move::new(x, y)),
        _ => Event::Unknown(format!("Invalid coordinates: {}", parts[1])),
    }
}

/// Parse les lignes de données envoyées après la commande BOARD
/// Retourne une liste de couples (Coup, Joueur)
// pub fn parse_board_state(lines: &[String]) -> Vec<(Move, Player)> {
//     let mut moves = Vec::new();
//
//     for line in lines {
//         let parts: Vec<&str> = line.trim().split(',').collect();
//
//         // Format attendu : "x,y,player"
//         if parts.len() != 3 {
//             continue;
//         }
//
//         if let (Ok(x), Ok(y), Ok(player_code)) = (
//             parts[0].parse::<u8>(),
//             parts[1].parse::<u8>(),
//             parts[2].parse::<u8>(),
//         ) {
//             // Conversion code Pbrain -> Player du Bitboard
//             // 1 = AI (Nous), 2 = Human (Opponent), 3 = Empty (rare)
//             let player = match player_code {
//                 1 => Player::Me,
//                 2 => Player::Opponent,
//                 _ => continue, // On ignore Empty ou codes invalides
//             };
//
//             moves.push((Move::new(x, y), player));
//         }
//     }
//
//     moves
// }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::bitboard::{Move};

    #[test]
    fn test_parse_start_valid() {
        let event = parse_command("START 20");
        assert_eq!(event, Event::Start(20));
    }

    #[test]
    fn test_parse_start_invalid_size() {
        let event = parse_command("START 100");
        match event {
            Event::Unknown(_) => assert!(true),
            _ => panic!("Should return Unknown for invalid size"),
        }
    }

    #[test]
    fn test_parse_turn_valid() {
        let event = parse_command("TURN 10,5");
        // Move vient de board::bitboard
        assert_eq!(event, Event::OpponentMoved(Move::new(10, 5)));
    }

    #[test]
    fn test_parse_turn_invalid() {
        let event = parse_command("TURN 10");
        match event {
            Event::Unknown(_) => assert!(true),
            _ => panic!("Should return Unknown for invalid TURN"),
        }
    }

    #[test]
    fn test_parse_begin() {
        let event = parse_command("BEGIN");
        assert_eq!(event, Event::Begin);
    }

    #[test]
    fn test_parse_end() {
        let event = parse_command("END");
        assert_eq!(event, Event::End);
    }

    #[test]
    fn test_parse_unknown() {
        let event = parse_command("INVALID_COMMAND");
        match event {
            Event::Unknown(_) => assert!(true),
            _ => panic!("Should return Unknown for invalid command"),
        }
    }

    #[test]
    fn test_parse_empty() {
        let event = parse_command("");
        match event {
            Event::Unknown(_) => assert!(true),
            _ => panic!("Should return Unknown for empty command"),
        }
    }

    #[test]
    fn test_parse_case_insensitive() {
        let event1 = parse_command("start 20");
        let event2 = parse_command("START 20");
        assert_eq!(event1, event2);
    }

    // === NOUVEAU TEST CORRECT ===
    #[test]
    fn test_parse_board_signal() {
        let event = parse_command("BOARD");
        assert_eq!(event, Event::Board);
    }

    /* 
    // ANCIEN TEST COMMENTÉ (car parse_board_state n'existe plus)
    #[test]
    fn test_parse_board_state() {
        let lines = vec![
            "10,10,1".to_string(),
            "10,11,2".to_string()
        ];
        let moves = parse_board_state(&lines);

        assert_eq!(moves.len(), 2);
        assert_eq!(moves[0].0, Move::new(10, 10));
        assert_eq!(moves[0].1, Player::Me);
        assert_eq!(moves[1].0, Move::new(10, 11));
        assert_eq!(moves[1].1, Player::Opponent);
    }
    */
}