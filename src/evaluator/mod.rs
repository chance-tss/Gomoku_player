// src/evaluator/mod.rs

pub mod patterns;
pub mod weights;
mod evaluator;

pub use weights::{Weights, PatternType};
pub use evaluator::Evaluator;