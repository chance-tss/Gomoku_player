pub mod search_engine;
pub mod search_result;
pub mod negamax;


pub(crate) use search_result::SearchResult;
pub(crate) use search_result::DepthSearchResult;
pub(crate) use search_result::MoveEvaluation;
pub(crate) use crate::board::bitboard::{Bitboard, Move};
pub(crate) use std::sync::atomic::{AtomicBool, Ordering};
pub(crate) use std::time::Instant;
pub(crate) use negamax::negamax;
pub(crate) use crate::board::transposition_table::TranspositionTable;


pub const MAX_DEPTH: u8 = 20;
pub const INFINITY: i32 = 1_000_000;
pub const WIN_SCORE: i32 = 900_000;