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

use crate::board::bitboard::Move;
use std::fmt;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct SearchResult {
    pub best_move: Option<Move>,
    pub score: i32,
    pub nodes_visited: u64,
    pub depth_reached: u8,
    pub time_elapsed: Duration,
    pub is_timeout: bool,
}

impl SearchResult {
    pub fn new(
        best_move: Option<Move>,
        score: i32,
        nodes_visited: u64,
        depth_reached: u8,
        time_elapsed: Duration,
        is_timeout: bool,
    ) -> Self {
        Self {
            best_move,
            score,
            nodes_visited,
            depth_reached,
            time_elapsed,
            is_timeout,
        }
    }

    pub fn empty() -> Self {
        Self {
            best_move: None,
            score: 0,
            nodes_visited: 0,
            depth_reached: 0,
            time_elapsed: Duration::from_secs(0),
            is_timeout: false,
        }
    }

    pub fn best_move(&self) -> Option<Move> {
        self.best_move
    }

    pub fn score(&self) -> i32 {
        self.score
    }

    pub fn nodes_visited(&self) -> u64 {
        self.nodes_visited
    }

    pub fn depth_reached(&self) -> u8 {
        self.depth_reached
    }

    pub fn time_elapsed(&self) -> Duration {
        self.time_elapsed
    }

    pub fn nodes_per_second(&self) -> u64 {
        let secs = self.time_elapsed.as_secs_f64();
        if secs > 0.0 {
            (self.nodes_visited as f64 / secs) as u64
        } else {
            0
        }
    }
}

impl fmt::Display for SearchResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Search Result:")?;
        match self.best_move {
            Some(m) => writeln!(f, "  Best move: ({}, {})", m.x, m.y)?,
            None => writeln!(f, "  Best move: None")?,
        }
        writeln!(f, "  Score: {}", self.score)?;
        writeln!(f, "  Nodes visited: {}", self.nodes_visited)?;
        writeln!(f, "  Depth reached: {}", self.depth_reached)?;
        writeln!(f, "  Time elapsed: {:.3}s", self.time_elapsed.as_secs_f64())?;
        writeln!(f, "  Nodes/second: {}", self.nodes_per_second())?;
        writeln!(f, "  Timeout: {}", self.is_timeout)?;
        Ok(())
    }
}

pub enum DepthSearchResult {
    Completed { best_move: Option<Move>, best_score: i32 },
    Timeout,
}

pub enum MoveEvaluation {
    Scored(i32),
    Timeout,
}