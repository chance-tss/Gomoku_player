/*
** EPITECH PROJECT, 2025
** G-AIA-500-COT-5-1-gomoku-4
** File description:
** move_gen.rs
*/


use crate::board::bitboard::{Bitboard, Move, Player};

pub struct MoveList {
    pub moves: [Move; 400], 
    pub count: usize,
}

impl Copy for MoveList {}
impl Clone for MoveList {
    fn clone(&self) -> Self {
        *self
    }
}

impl MoveList {
    pub fn new() -> Self {
        MoveList {
            moves: [Move { x: 0, y: 0 }; 400], 
            count: 0,
        }
    }

    #[inline(always)]
    pub fn push(&mut self, x: u8, y: u8) {
        if self.count < 400 {
            self.moves[self.count] = Move { x, y };
            self.count += 1;
        }
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Move> {
        self.moves[0..self.count].iter()
    }
}

pub fn generate_moves(board: &Bitboard) -> MoveList {
    let mut list = MoveList::new();

    if board.is_empty() {
        list.push(10, 10);
        return list;
    }

    for y in 0..20 {
        for x in 0..20 {
            let m = Move { x, y };
            
            if board.get_player_at_raw(m) == Player::None {

                if board.has_neighbor(x, y, 2) {
                    list.push(x, y);
                }
            }
        }
    }

    if list.count == 0 {
        for y in 0..20 {
            for x in 0..20 {
                if board.get_player_at_raw(Move{x, y}) == Player::None {
                    list.push(x, y);
                }
            }
        }
    }

    list
}