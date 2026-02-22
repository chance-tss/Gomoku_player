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
use crate::board::move_gen; // Import nécessaire

pub fn search(board: &mut Bitboard, stop_signal: &AtomicBool, tt: &mut TranspositionTable) -> SearchResult
{
    let start_time = Instant::now();
    let mut root_moves = initialize_root_moves(board);
    let mut best_result = SearchResult::empty();
    let mut total_nodes = 0;

    // Si aucun coup n'est possible (plateau plein), on arrête
    if root_moves.is_empty() { return best_result; }

    for depth in 1..=MAX_DEPTH {
        // Check arrêt d'urgence entre chaque profondeur
        if stop_signal.load(Ordering::Relaxed) { break; }

        match search_depth (board, depth, &mut root_moves, stop_signal, &mut total_nodes, tt)
        {
            DepthSearchResult::Completed { best_move, best_score } => {
                best_result = SearchResult::new (
                    best_move, best_score, total_nodes, depth, start_time.elapsed(),
                    false,
                );

                // Move Ordering dynamique : Les meilleurs coups remontent pour la prochaine itération
                root_moves.sort_by(|a, b| b.1.cmp(&a.1));

                // Si on a trouvé une victoire forcée, inutile d'aller plus profond
                if best_score > WIN_SCORE { break; }
            }
            DepthSearchResult::Timeout => {
                best_result.is_timeout = true;
                best_result.time_elapsed = start_time.elapsed();
                break;
            }
        }
    }
    best_result
}

fn initialize_root_moves(board: &mut Bitboard) -> Vec<(Move, i32)> {
    // Appel au Rôle 2 : Génération optimisée
    let move_list = move_gen::generate_moves(board);

    // Conversion MoveList (Stack) -> Vec (Heap) pour le tri racine
    let mut root_moves = Vec::with_capacity(move_list.count);

    for m in move_list.iter() {
        root_moves.push((*m, 0)); // Score initial à 0
    }

    root_moves
}

fn search_depth( board: &mut Bitboard, depth: u8, root_moves: &mut [(Move, i32)],
                 stop_signal: &AtomicBool, total_nodes: &mut u64, tt: &mut TranspositionTable) -> DepthSearchResult
{
    let mut best_move: Option<Move> = None;
    let mut best_score = -INFINITY;
    let mut alpha = -INFINITY;
    let beta = INFINITY;

    for i in 0..root_moves.len() {

        let (mv, _) = root_moves[i];

        match evaluate_move(board, mv, depth, alpha, beta, stop_signal, total_nodes, tt) {
            MoveEvaluation::Scored(score) => {
                // On met à jour le score du coup pour le tri futur
                root_moves[i] = (mv, score);

                if score > best_score {
                    best_score = score;
                    best_move = Some(mv);
                }
                alpha = std::cmp::max(alpha, score);

                // Optimisation : Si on trouve une victoire immédiate à la racine, on coupe tout
                if score > WIN_SCORE { break; }
            }
            MoveEvaluation::Timeout => {
                return DepthSearchResult::Timeout;
            }
        }
    }
    DepthSearchResult::Completed { best_move, best_score }
}

/// Évalue un coup
fn evaluate_move(board: &mut Bitboard, mv: Move, depth: u8, alpha: i32, beta: i32,
                 stop_signal: &AtomicBool, total_nodes: &mut u64, tt: &mut TranspositionTable) -> MoveEvaluation
{
    board.apply_move(mv);
    let score_opt = negamax(board, depth - 1, -beta, -alpha, stop_signal, total_nodes, tt);
    board.undo_move(mv);

    match score_opt {
        Some(s) => MoveEvaluation::Scored(-s),
        None => MoveEvaluation::Timeout,
    }
}