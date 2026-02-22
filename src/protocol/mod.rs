pub mod parser;
pub mod formatter;

use crate::board::bitboard::{Move, Player};

#[derive(Debug, PartialEq)]
pub enum Event {
    Start(u8),
    OpponentMoved(Move),
    Begin,
    Board,
    End,
    Unknown(String),
}

pub use parser::parse_command;
pub use formatter::{format_ok};