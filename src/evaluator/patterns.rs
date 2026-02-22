// src/evaluator/patterns.rs

use crate::evaluator::weights::PatternType;
use crate::board::bitboard::Player;


pub fn detect_pattern(sequence: &[Player]) -> PatternType {
    if sequence.len() < 5 {
        return PatternType::None;
    }

    let my_count = sequence.iter().filter(|&&c| c == Player::Me).count();
    let empty_count = sequence.iter().filter(|&&c| c == Player::Empty).count();
    let opp_count = sequence.iter().filter(|&&c| c == Player::Opponent).count();

    if opp_count > 0 {
        return PatternType::None;
    }

    // Détection des patterns
    match my_count {
        5 => PatternType::Five,
        4 => detect_four_pattern(sequence),
        3 => detect_three_pattern(sequence),
        2 => detect_two_pattern(sequence),
        _ => PatternType::None,
    }
}

/// Détecte un pattern avec 4 pierres
fn detect_four_pattern(sequence: &[Player]) -> PatternType {
    if sequence.len() >= 6 {
        if is_pattern(sequence, &[Player::Empty, Player::Me, Player::Me, Player::Me, Player::Me, Player::Empty]) {
            return PatternType::OpenFour;
        }
    }

    if has_n_consecutive(sequence, Player::Me, 4) {
        if is_one_end_open(sequence) {
            return PatternType::ClosedFour;
        }
    }

    PatternType::None
}

fn detect_three_pattern(sequence: &[Player]) -> PatternType {
    if sequence.len() < 5 {
        return PatternType::None;
    }

    // Open Three : _ X X X _ (avec au moins une case vide de chaque côté)
    // Pattern : [_, X, X, X, _]
    if has_n_consecutive(sequence, Player::Me, 3) {
        if are_both_ends_open(sequence, 3) {
            return PatternType::OpenThree;
        } else if is_one_end_open(sequence) {
            return PatternType::ClosedThree;
        }
    }

    PatternType::None
}

fn detect_two_pattern(sequence: &[Player]) -> PatternType {
    if sequence.len() < 4 {
        return PatternType::None;
    }

    // Open Two : _ X X _
    if has_n_consecutive(sequence, Player::Me, 2) {
        if are_both_ends_open(sequence, 2) {
            return PatternType::OpenTwo;
        } else if is_one_end_open(sequence) {
            return PatternType::ClosedTwo;
        }
    }

    PatternType::None
}

fn is_pattern(sequence: &[Player], pattern: &[Player]) -> bool {
    if sequence.len() < pattern.len() {
        return false;
    }

    // Cherche le pattern dans la séquence
    for i in 0..=(sequence.len() - pattern.len()) {
        let sub_seq = &sequence[i..i + pattern.len()];
        if sub_seq == pattern {
            return true;
        }
    }

    false
}

fn has_n_consecutive(sequence: &[Player], cell_type: Player, n: usize) -> bool {
    let mut count = 0;

    for &cell in sequence {
        if cell == cell_type {
            count += 1;
            if count >= n {
                return true;
            }
        } else {
            count = 0;
        }
    }

    false
}

/// Vérifie si les deux extrémités de N pierres consécutives sont libres
fn are_both_ends_open(sequence: &[Player], n: usize) -> bool {
    // Cherche N pierres consécutives
    let mut start_idx = None;
    let mut count = 0;

    for (i, &cell) in sequence.iter().enumerate() {
        if cell == Player::Me {
            if count == 0 {
                start_idx = Some(i);
            }
            count += 1;

            if count == n {
                // On a trouvé N pierres consécutives
                let end_idx = i;

                // Vérifier les extrémités
                let left_open = start_idx.unwrap() > 0
                    && sequence[start_idx.unwrap() - 1] == Player::Empty;
                let right_open = end_idx < sequence.len() - 1
                    && sequence[end_idx + 1] == Player::Empty;

                return left_open && right_open;
            }
        } else if cell == Player::Opponent {
            count = 0;
            start_idx = None;
        }
    }

    false
}

fn is_one_end_open(sequence: &[Player]) -> bool {
    let mut start_idx = None;
    let mut end_idx = None;
    let mut in_sequence = false;

    for (i, &cell) in sequence.iter().enumerate() {
        if cell == Player::Me {
            if !in_sequence {
                start_idx = Some(i);
                in_sequence = true;
            }
            end_idx = Some(i);
        } else if cell == Player::Opponent && in_sequence {
            break;
        }
    }

    if let (Some(start), Some(end)) = (start_idx, end_idx) {
        let left_open = start > 0 && sequence[start - 1] == Player::Empty;
        let right_open = end < sequence.len() - 1 && sequence[end + 1] == Player::Empty;

        return left_open || right_open;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_five() {
        let seq = vec![Player::Me, Player::Me, Player::Me, Player::Me, Player::Me];
        assert_eq!(detect_pattern(&seq), PatternType::Five);
    }

    #[test]
    fn test_detect_open_four() {
        let seq = vec![
            Player::Empty,
            Player::Me,
            Player::Me,
            Player::Me,
            Player::Me,
            Player::Empty,
        ];
        assert_eq!(detect_pattern(&seq), PatternType::OpenFour);
    }

    #[test]
    fn test_detect_closed_four() {
        let seq = vec![
            Player::Opponent,
            Player::Me,
            Player::Me,
            Player::Me,
            Player::Me,
            Player::Empty,
        ];
        assert_eq!(detect_pattern(&seq), PatternType::None);
    }

    #[test]
    fn test_detect_open_three() {
        let seq = vec![
            Player::Empty,
            Player::Me,
            Player::Me,
            Player::Me,
            Player::Empty,
        ];
        assert_eq!(detect_pattern(&seq), PatternType::OpenThree);
    }

    #[test]
    fn test_no_pattern_with_opponent() {
        let seq = vec![
            Player::Me,
            Player::Opponent,
            Player::Me,
            Player::Me,
        ];
        assert_eq!(detect_pattern(&seq), PatternType::None);
    }

    #[test]
    fn test_has_n_consecutive() {
        let seq = vec![Player::Empty, Player::Me, Player::Me, Player::Me, Player::Empty];
        assert!(has_n_consecutive(&seq, Player::Me, 3));
        assert!(!has_n_consecutive(&seq, Player::Me, 4));
    }
}