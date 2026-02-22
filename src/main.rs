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

mod board;
mod engine;
mod protocol;

use std::io::{self, BufRead};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use board::bitboard::{Bitboard, Player, Move}; // Ajout de Move
use board::transposition_table::TranspositionTable;
use engine::search_engine;
use protocol::{parse_command, format_ok, Event};
use crate::board::zobrist;

fn main() {
    zobrist::init_zobrist();
    let mut tt = TranspositionTable::new(64);
    let mut board = Bitboard::new(Player::Me);
    let stop_signal = Arc::new(AtomicBool::new(false));

    let stdin = io::stdin();
    let mut handle = stdin.lock();

    loop {
        let mut line = String::new();
        // On lit la ligne principale
        if handle.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }

        let event = parse_command(&line);

        match event {
            Event::Start(_size) => {
                board = Bitboard::new(Player::Me);
                println!("{}", format_ok());
            }

            Event::Begin => {
                board = Bitboard::new(Player::Me);
                play_turn(&mut board, &mut tt, &stop_signal);
            }

            Event::OpponentMoved(pos) => {
                if board.is_empty() {
                    board = Bitboard::new(Player::Opponent);
                }

                if !board.apply_move(pos) {
                    eprintln!("ERROR: Coup invalide reçu de l'adversaire ({}, {})", pos.x, pos.y);
                }

                play_turn(&mut board, &mut tt, &stop_signal);
            }

            // === C'EST ICI QUE TU DOIS COPIER ===
            Event::Board => {
                // 1. On reset le plateau
                board = Bitboard::new(Player::Me); 

                // 2. On entre dans une boucle secondaire pour lire les pierres
                loop {
                    let mut sub_line = String::new();
                    if handle.read_line(&mut sub_line).unwrap_or(0) == 0 {
                        break;
                    }
                    let clean = sub_line.trim();
                    
                    if clean == "DONE" {
                        break; // Fin de la liste
                    }

                    // Parsing manuel simple : "x,y,player"
                    let parts: Vec<&str> = clean.split(',').collect();
                    if parts.len() >= 2 {
                        if let (Ok(x), Ok(y)) = (parts[0].parse::<u8>(), parts[1].parse::<u8>()) {
                            // On applique le coup sur le bitboard.
                            // Comme Bitboard alterne les tours auto, si la liste est chrono, ça marche.
                            board.apply_move(Move::new(x, y));
                        }
                    }
                }

                // 3. Une fois fini, si c'est à nous de jouer, on lance l'IA
                if board.side_to_move == Player::Me {
                    play_turn(&mut board, &mut tt, &stop_signal);
                }
            }
            // ====================================

            Event::End => {
                break;
            }

            Event::Unknown(_msg) => {
            }
        }
    }
}

/// Gère la réflexion et la réponse de l'IA
fn play_turn(board: &mut Bitboard, tt: &mut TranspositionTable, stop_signal: &Arc<AtomicBool>) {
    stop_signal.store(false, Ordering::Relaxed);
    let signal_clone = stop_signal.clone();

    thread::spawn(move || {
        thread::sleep(Duration::from_millis(4700));
        signal_clone.store(true, Ordering::Relaxed);
    });

    let result = search_engine::search(board, stop_signal, tt);

    if let Some(best) = result.best_move {
        board.apply_move(best);
        eprintln!("DEBUG: Depth {} | Score {} | Nodes {}",
            result.depth_reached, result.score, result.nodes_visited);
        println!("{},{}", best.x, best.y);
    } else {
        println!("ERROR No move found");
    }
}