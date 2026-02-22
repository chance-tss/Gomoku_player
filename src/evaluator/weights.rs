// src/evaluator/weights.rs
// Définit les poids (scores) de chaque pattern détecté

#[derive(Debug, Clone)]
pub struct Weights {
    pub five: i32,

    pub open_four: i32,
    pub closed_four: i32,
    pub open_three: i32,
    pub closed_three: i32,
    pub open_two: i32,
    pub closed_two: i32,
    pub center_bonus: i32,
}

impl Default for Weights {
    fn default() -> Self {
        Weights {
            five: 1_000_000,
            open_four: 100_000,
            closed_four: 10_000,
            open_three: 5_000,
            closed_three: 500,
            open_two: 100,
            closed_two: 10,
            center_bonus: 20,
        }
    }
}

impl Weights {
    /// Crée un nouvel ensemble de poids avec des valeurs personnalisées
    pub fn new(
        five: i32,
        open_four: i32,
        closed_four: i32,
        open_three: i32,
        closed_three: i32,
        open_two: i32,
        closed_two: i32,
        center_bonus: i32,
    ) -> Self {
        Weights {
            five,
            open_four,
            closed_four,
            open_three,
            closed_three,
            open_two,
            closed_two,
            center_bonus,
        }
    }


    pub fn get_score(&self, pattern: PatternType) -> i32 {
        match pattern {
            PatternType::Five => self.five,
            PatternType::OpenFour => self.open_four,
            PatternType::ClosedFour => self.closed_four,
            PatternType::OpenThree => self.open_three,
            PatternType::ClosedThree => self.closed_three,
            PatternType::OpenTwo => self.open_two,
            PatternType::ClosedTwo => self.closed_two,
            PatternType::None => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatternType {
    Five,
    OpenFour,
    ClosedFour,
    OpenThree,
    ClosedThree,
    OpenTwo,
    ClosedTwo,
    None,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_weights() {
        let weights = Weights::default();
        assert_eq!(weights.five, 1_000_000);
        assert_eq!(weights.open_four, 100_000);
    }

    #[test]
    fn test_get_score() {
        let weights = Weights::default();
        assert_eq!(weights.get_score(PatternType::Five), 1_000_000);
        assert_eq!(weights.get_score(PatternType::OpenFour), 100_000);
        assert_eq!(weights.get_score(PatternType::None), 0);
    }

    #[test]
    fn test_custom_weights() {
        let weights = Weights::new(
            2_000_000, 200_000, 20_000, 10_000, 1_000, 200, 20, 50
        );
        assert_eq!(weights.five, 2_000_000);
        assert_eq!(weights.center_bonus, 50);
    }
}