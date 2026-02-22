/*
** EPITECH PROJECT, 2025
** G-AIA-500-COT-5-1-gomoku-4
** File description:
** transposition_table.rs
*/

use crate::board::bitboard::Move;

#[derive(Clone, Copy, PartialEq)]
pub enum Flag {
    None,
    Exact,
    LowerBound,
    UpperBound,
}

#[derive(Clone, Copy)]
pub struct TTEntry {
    pub key: u64,
    pub score: i32,
    pub best_move: u16,
    pub depth: u8,
    pub flag: Flag,
}

impl TTEntry {
    pub fn default() -> Self {
        TTEntry {
            key: 0,
            score: 0,
            best_move: 0,
            depth: 0,
            flag: Flag::None,
        }
    }
}

pub struct TranspositionTable {
    entries: Vec<TTEntry>,
    size: usize,
}

impl TranspositionTable {
    pub fn new(size_in_mb: usize) -> Self {
        let entry_size = std::mem::size_of::<TTEntry>();
        let num_entries = (size_in_mb * 1024 * 1024) / entry_size;

        eprintln!("--- INFO MÉMOIRE ---");
        eprintln!("Taille d'une entrée : {} octets", entry_size);
        eprintln!("Allocation de {} entrées (~{} MB)", num_entries, size_in_mb);

        let entries = vec![TTEntry::default(); num_entries];

        TranspositionTable {
            entries,
            size: num_entries,
        }
    }

    pub fn store(&mut self, key: u64, score: i32, depth: u8, flag: Flag, best_move_x: u8, best_move_y: u8) {
        let index = (key as usize) % self.size;
        let existing = &self.entries[index];
        
        if existing.flag == Flag::None || depth >= existing.depth {
            let move_packed = (best_move_y as u16) * 20 + (best_move_x as u16);
            
            self.entries[index] = TTEntry {
                key,
                score,
                depth,
                flag,
                best_move: move_packed,
            };
        }
    }

    pub fn get(&self, key: u64) -> Option<TTEntry> {
        let index = (key as usize) % self.size;
        let entry = self.entries[index];

        if entry.key == key && entry.flag != Flag::None {
            return Some(entry);
        }
        None
    }
    
    pub fn decode_move(packed: u16) -> Move {
        let y = (packed / 20) as u8;
        let x = (packed % 20) as u8;
        Move { x, y }
    }
}

  

