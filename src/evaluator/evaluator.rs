// src/evaluator/evaluator.rs

use crate::board::bitboard::Board;
use super::patterns::{Cell, detect_pattern};
use super::weights::{Weights, PatternType};

pub struct Evaluator {
    weights: Weights,
    board_size: usize,
}

impl Evaluator {
    pub fn new(board_size: usize) -> Self {
        Evaluator {
            weights: Weights::default(),
            board_size,
        }
    }

    pub fn with_weights(board_size: usize, weights: Weights) -> Self {
        Evaluator {
            weights,
            board_size,
        }
    }

    pub fn evaluate(&self, board: &Board) -> i32 {
        let mut score = 0;

        score += self.evaluate_for_player(board, true);

        score -= self.evaluate_for_player(board, false);

        score
    }
    fn evaluate_for_player(&self, board: &Board, is_me: bool) -> i32 {
        let mut score = 0;

        score += self.scan_horizontal(board, is_me);
        score += self.scan_vertical(board, is_me);
        score += self.scan_diagonal_down(board, is_me);
        score += self.scan_diagonal_up(board, is_me);

        score += self.evaluate_center_control(board, is_me);

        score
    }

    fn scan_horizontal(&self, board: &Board, is_me: bool) -> i32 {
        let mut score = 0;

        for y in 0..self.board_size {
            for x in 0..=self.board_size.saturating_sub(6) {
                let sequence = self.extract_sequence_horizontal(board, x, y, 6, is_me);
                let pattern = detect_pattern(&sequence);
                score += self.weights.get_score(pattern);
            }
        }

        score
    }

    fn scan_vertical(&self, board: &Board, is_me: bool) -> i32 {
        let mut score = 0;

        for x in 0..self.board_size {
            for y in 0..=self.board_size.saturating_sub(6) {
                let sequence = self.extract_sequence_vertical(board, x, y, 6, is_me);
                let pattern = detect_pattern(&sequence);
                score += self.weights.get_score(pattern);
            }
        }

        score
    }

    fn scan_diagonal_down(&self, board: &Board, is_me: bool) -> i32 {
        let mut score = 0;

        for y in 0..self.board_size {
            for x in 0..self.board_size {
                if x + 6 <= self.board_size && y + 6 <= self.board_size {
                    let sequence = self.extract_sequence_diagonal_down(board, x, y, 6, is_me);
                    let pattern = detect_pattern(&sequence);
                    score += self.weights.get_score(pattern);
                }
            }
        }

        score
    }

    fn scan_diagonal_up(&self, board: &Board, is_me: bool) -> i32 {
        let mut score = 0;

        for y in 0..self.board_size {
            for x in 0..self.board_size {
                if x + 6 <= self.board_size && y >= 5 {
                    let sequence = self.extract_sequence_diagonal_up(board, x, y, 6, is_me);
                    let pattern = detect_pattern(&sequence);
                    score += self.weights.get_score(pattern);
                }
            }
        }

        score
    }

    fn evaluate_center_control(&self, board: &Board, is_me: bool) -> i32 {
        let center = self.board_size / 2;
        let radius = 3;
        let mut score = 0;

        for dy in 0..=radius {
            for dx in 0..=radius {
                if let Some(x) = center.checked_add(dx) {
                    if let Some(y) = center.checked_add(dy) {
                        if x < self.board_size && y < self.board_size {
                            if self.has_stone_at(board, x, y, is_me) {
                                let distance = dx.max(dy);
                                let bonus = self.weights.center_bonus / (distance + 1) as i32;
                                score += bonus;
                            }
                        }
                    }
                }
            }
        }

        score
    }

    /// Extrait une séquence horizontale
    fn extract_sequence_horizontal(
        &self,
        board: &Board,
        start_x: usize,
        y: usize,
        length: usize,
        is_me: bool,
    ) -> Vec<Player> {
        let mut sequence = Vec::with_capacity(length);

        for x in start_x..start_x + length {
            if x >= self.board_size {
                break;
            }
            sequence.push(self.get_cell(board, x, y, is_me));
        }

        sequence
    }

    /// Extrait une séquence verticale
    fn extract_sequence_vertical(
        &self,
        board: &Board,
        x: usize,
        start_y: usize,
        length: usize,
        is_me: bool,
    ) -> Vec<Player> {
        let mut sequence = Vec::with_capacity(length);

        for y in start_y..start_y + length {
            if y >= self.board_size {
                break;
            }
            sequence.push(self.get_cell(board, x, y, is_me));
        }

        sequence
    }

    fn extract_sequence_diagonal_down(
        &self,
        board: &Board,
        start_x: usize,
        start_y: usize,
        length: usize,
        is_me: bool,
    ) -> Vec<Player> {
        let mut sequence = Vec::with_capacity(length);

        for i in 0..length {
            let x = start_x + i;
            let y = start_y + i;
            if x >= self.board_size || y >= self.board_size {
                break;
            }
            sequence.push(self.get_cell(board, x, y, is_me));
        }

        sequence
    }

    fn extract_sequence_diagonal_up(
        &self,
        board: &Board,
        start_x: usize,
        start_y: usize,
        length: usize,
        is_me: bool,
    ) -> Vec<Player> {
        let mut sequence = Vec::with_capacity(length);

        for i in 0..length {
            let x = start_x + i;
            if start_y < i {
                break;
            }
            let y = start_y - i;
            if x >= self.board_size {
                break;
            }
            sequence.push(self.get_cell(board, x, y, is_me));
        }

        sequence
    }

    fn get_cell(&self, board: &Board, x: usize, y: usize, is_me: bool) -> Player {
        let player = board.get_player_at(x, y);

        let player = match player {
            Player::None => Player::Empty,  // Conversion
            p => p,
        };

        if is_me {
            player
        } else {
            match player {
                Player::Me => Player::Opponent,
                Player::Opponent => Player::Me,
                Player::Empty => Player::Empty,
            }
        }
    }
    fn has_stone_at(&self, board: &Board, x: usize, y: usize, is_me: bool) -> bool {
        let player = board.get_player_at(x, y);

        if is_me {
            player == Player::Me
        } else {
            player == Player::Opponent
        }
    }
}

impl Default for Evaluator {
    fn default() -> Self {
        Self::new(20)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluator_creation() {
        let evaluator = Evaluator::new(20);
        assert_eq!(evaluator.board_size, 20);
    }

    #[test]
    fn test_evaluator_with_custom_weights() {
        let weights = Weights::default();
        let evaluator = Evaluator::with_weights(20, weights);
        assert_eq!(evaluator.board_size, 20);
    }

}