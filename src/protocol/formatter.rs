// src/protocol/formatter.rs
// Formate les réponses à envoyer au gestionnaire de tournoi

use crate::board::bitboard::Move;

pub fn format_move(position: Move) -> String {
    format!("{},{}", position.x, position.y)
}

pub fn format_message(message: &str) -> String {
    format!("MESSAGE {}", message)
}


pub fn format_error(error: &str) -> String {
    format!("ERROR {}", error)
}


pub fn format_ok() -> String {
    "OK".to_string()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_move() {
        let pos = Move::new(10, 5);
        assert_eq!(format_move(pos), "10,5");
    }

    #[test]
    fn test_format_move_zero() {
        let pos = Move::new(0, 0);
        assert_eq!(format_move(pos), "0,0");
    }

    #[test]
    fn test_format_message() {
        assert_eq!(format_message("Thinking..."), "MESSAGE Thinking...");
    }

    #[test]
    fn test_format_error() {
        assert_eq!(format_error("Invalid move"), "ERROR Invalid move");
    }

    #[test]
    fn test_format_ok() {
        assert_eq!(format_ok(), "OK");
    }
}