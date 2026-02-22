/*
**  _                                              _      ___    ___
** | |                                            | |    |__ \  / _ \
** | |_Created _       _ __   _ __    ___    __ _ | |__     ) || (_) |
** | '_ \ | | | |     | '_ \ | '_ \  / _ \  / _` || '_ \   / /  \__, |
** | |_) || |_| |     | | | || | | || (_) || (_| || | | | / /_    / /
** |_.__/  \__, |     |_| |_||_| |_| \___/  \__,_||_| |_||____|  /_/
**          __/ |     on 12/11/2025.
**         |___/
*/

use super::*;
use crate::board::transposition_table::{TranspositionTable, Flag};
use crate::board::move_gen;

pub fn negamax(
    board: &mut Bitboard,
    depth: u8,
    mut alpha: i32,
    beta: i32,
    stop_signal: &AtomicBool,
    nodes: &mut u64,
    tt: &mut TranspositionTable
) -> Option<i32> {

    let alpha_orig = alpha;

    *nodes += 1;
    if (*nodes & 0xFFF) == 0 {
        if stop_signal.load(Ordering::Relaxed) { return None; }
    }

    let hash = board.hash();
    let mut tt_move: Option<Move> = None;

    let entry = tt.get(hash);
    if let Some(entry) = entry {
        tt_move = Some(TranspositionTable::decode_move(entry.best_move));
        if entry.depth >= depth  {
            match entry.flag {
                Flag::Exact => {return Some(entry.score);},
                Flag::LowerBound => {
                    if entry.score >= beta { return Some(entry.score); }
                }
                Flag::UpperBound => {
                    if entry.score <= alpha { return Some(entry.score); }
                }
                Flag::None => { }
            }
        }
    }

    // TODO (Rôle 2): if board.is_game_over() ...

    if depth == 0 {
        // TODO (Rôle 3) En attendant on utilise une heuristique de distance
        return Some(evaluate_basic(board));
    }

    let mut move_list = move_gen::generate_moves(board);

    if move_list.count == 0 { return Some(0); }

    if let Some(tm) = tt_move {
        for i in 0..move_list.count {
            if move_list.moves[i] == tm {
                move_list.moves.swap(0, i);
                break;
            }
        }
    }

    let mut best_score = -INFINITY;
    let mut best_move_found: Option<Move> = None;

    for m in move_list.iter() {
        let mv = *m;

        if board.is_winning_move(mv, board.side_to_move) {
            // TODO: on peut sauvegarder dans la TT ici si on veut, mais c'est une coupure terminale.
            // Pas besoin de 'apply_move' ni de récursion.
            best_score = WIN_SCORE + depth as i32;
            best_move_found = Some(mv);
            break;
        }

        board.apply_move(mv);

        let val_opt = negamax(board, depth - 1, -beta, -alpha, stop_signal, nodes, tt);

        board.undo_move(mv);

        match val_opt {
            Some(val) => {
                let score = -val;
                if score > best_score {
                    best_score = score;
                    best_move_found = Some(mv);
                }
                if score > alpha { alpha = score; }
                if alpha >= beta { break; }
            },
            None => return None,
        }
    }

    let flag =
        if best_score <= alpha_orig { Flag::UpperBound }
        else if best_score >= beta { Flag::LowerBound }
        else { Flag::Exact };

    if let Some(bm) = best_move_found {
         tt.store(hash, best_score, depth, flag, bm.x, bm.y);
    }

    Some(best_score)
}

fn evaluate_basic(board: &Bitboard) -> i32 {
    let mut score = 0;
    for y in 0..20 {
        for x in 0..20 {
            let m = Move::new(x, y);
            match board.get_player_at(m) {
                crate::board::bitboard::Player::Me => {
                    let dist = (2 * x as i32 - 19).abs() + (2 * y as i32 - 19).abs();
                    score += 40 - dist;
                },
                crate::board::bitboard::Player::Opponent => {
                    let dist = (2 * x as i32 - 19).abs() + (2 * y as i32 - 19).abs();
                    score -= 40 - dist;
                },
                _ => {}
            }
        }
    }
    score
}