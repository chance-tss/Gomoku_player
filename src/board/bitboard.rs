/*
** EPITECH PROJECT, 2025
** G-AIA-500-COT-5-1-gomoku-4
** File description:
** bitboard.rs
*/


use crate::board::zobrist;
use std::fmt;
use std::fmt::Formatter;

const BOARD_SIZE: usize = 20;
const BITBOARD_ARRAY_SIZE: usize = (BOARD_SIZE * BOARD_SIZE + 63) / 64 ;

#[derive(Clone, Debug, Copy, PartialEq, Eq)]
pub enum  Player {
    None,
    Me,
    Opponent
}

#[derive(Debug,Copy,Clone, PartialEq, Eq, Hash)]
pub struct Move  {
    pub x: u8,
    pub y: u8
}

impl Move {
    pub fn new(x: u8, y: u8) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy)]
pub struct Bitboard {
    _my_board: [u64; BITBOARD_ARRAY_SIZE],
    _op_board: [u64; BITBOARD_ARRAY_SIZE],
    _hash: u64,
    pub side_to_move: Player,
    pub moves_count: u16,
}

impl Bitboard {
    pub fn new(starting_player: Player) -> Self {
        let mut board = Self {
            _my_board: [0; BITBOARD_ARRAY_SIZE],
            _op_board: [0; BITBOARD_ARRAY_SIZE],
            _hash: 0,
            side_to_move: starting_player,
            moves_count: 0,
        };
        if starting_player == Player::Opponent {
            board._hash ^= zobrist::side_to_move();
        }
        board
    }

    pub fn is_empty(&self) -> bool {
        self.moves_count == 0
    }

    #[inline(always)]
    fn idx(x: u8, y: u8) -> usize {
        (y as usize * BOARD_SIZE + x as usize) / 64
    }
    #[inline(always)]
    fn bit(x: u8, y: u8) -> u64 {
        1u64 << ((y as usize * BOARD_SIZE + x as usize)) % 64
    }

    pub fn hash(&self) -> u64 {
        self._hash
    }

    pub fn get_player_at(&self, m: Move) -> Player {
        if m.x as usize >= BOARD_SIZE || m.y as usize >= BOARD_SIZE {
            return Player::None;
        }

        if (self._my_board[Self::idx(m.x, m.y)] & Self::bit(m.x, m.y)) != 0 {
            return Player::Me
        }
        if (self._op_board[Self::idx(m.x, m.y)] & Self::bit(m.x, m.y)) != 0 {
            return Player::Opponent
        }
        Player::None
    }

    #[inline(always)]
    fn square_index(x: u8, y: u8) -> usize {
        y as usize * BOARD_SIZE + x as usize
    }

    pub fn get_player_at_raw(&self, m: Move) -> Player {
        if (self._my_board[Self::idx(m.x, m.y)] & Self::bit(m.x, m.y)) != 0 { return Player::Me }
        if (self._op_board[Self::idx(m.x, m.y)] & Self::bit(m.x, m.y)) != 0 { return Player::Opponent }
        Player::None
    }

    pub fn zobrist_key(idx: usize, player: Player) -> u64 {
        let p = match player {
            Player::Me => 0,
            Player::Opponent => 1,
            Player::None => unreachable!(),
        };
        zobrist::zobrist(idx, p)
    }

    pub fn is_draw(&self) -> bool {
        self.moves_count >= (BOARD_SIZE * BOARD_SIZE) as u16
    }

    pub fn has_neighbor(&self, cx: u8, cy: u8, range: i8) -> bool {
        let min_x = (cx as i8 - range).max(0);
        let max_x = (cx as i8 + range).min((BOARD_SIZE - 1) as i8);
        let min_y = (cy as i8 - range).max(0);
        let max_y = (cy as i8 + range).min((BOARD_SIZE - 1) as i8);

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if x == cx as i8 && y == cy as i8 { continue; }
                
                if self.get_player_at_raw(Move::new(x as u8, y as u8)) != Player::None {
                    return true;
                }
            }
        }
        false
    }

    pub fn apply_move(&mut self, m: Move) -> bool {
        let p = self.side_to_move;
        if m.x as usize >= BOARD_SIZE || m.y as usize >= BOARD_SIZE || p == Player::None {
            return false;
        }

        if self.get_player_at(m) != Player::None { return false; }

        let index = Self::idx(m.x, m.y);
        let bit = Self::bit(m.x, m.y);
        let sq_index = Self::square_index(m.x, m.y);

        match p {
            Player::Me => { self._my_board[index] |= bit; },
            Player::Opponent => { self._op_board[index] |= bit; },
            Player::None => unreachable!(),
        }
        self._hash ^= Self::zobrist_key(sq_index, p);
        self._hash ^= zobrist::side_to_move();
        self.side_to_move = match self.side_to_move {
            Player::Me => Player::Opponent,
            Player::Opponent => Player::Me,
            Player::None => unreachable!(),
        };
        
        self.moves_count += 1;
        true
    }

    pub fn undo_move(&mut self, m: Move) {
        if m.x as usize >= BOARD_SIZE || m.y as usize >= BOARD_SIZE { return; }

        self.side_to_move = match self.side_to_move {
            Player::Me => Player::Opponent,
            Player::Opponent => Player::Me,
            Player::None => unreachable!(),
        };
        let p = self.side_to_move;
        let index = Self::idx(m.x, m.y);
        let bit = Self::bit(m.x, m.y);
        let sq_index = Self::square_index(m.x, m.y);
        
        match p {
            Player::Me => { self._my_board[index] &= !bit; },
            Player::Opponent => { self._op_board[index] &= !bit; },
            Player::None => {},
        }
        self._hash ^= Self::zobrist_key(sq_index, p);
        self._hash ^= zobrist::side_to_move();

        self.moves_count -= 1;
    }

    pub fn is_winning_move(&self, m: Move, p: Player) -> bool {
        let ix = m.x as isize;
        let iy = m.y as isize;

        if self.count_consecutive(ix, iy, 0, 1, p) >= 5 { return true; }
        if self.count_consecutive(ix, iy, 1, 0, p) >= 5 { return true; }
        if self.count_consecutive(ix, iy, 1, 1, p) >= 5 { return true; }
        if self.count_consecutive(ix, iy, 1, -1, p) >= 5 { return true; }

        false
    }

    fn count_consecutive(&self, x: isize, y: isize, dx: isize, dy: isize, p: Player) -> i32{
        let mut count = 1;
        let limit = BOARD_SIZE as isize;

        for i in 1..5 {
            let nx = x + dx * i;
            let ny = y + dy * i;

            if nx < 0 || nx >= limit || ny < 0 || ny >= limit { break; }
            if self.get_player_at_raw(Move{x:nx as u8, y:ny as u8}) != p { break; }
            count+=1;
        }
        for i in 1..5 {
            let nx = x - dx * i;
            let ny = y - dy * i;

            if nx < 0 || nx >= limit || ny < 0 || ny >= limit { break; }
            if self.get_player_at_raw(Move{x:nx as u8, y:ny as u8}) != p { break; }
            count+=1;
        }
        count
    }
}

impl fmt::Display for Bitboard {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for y in 0..BOARD_SIZE {
            for x in 0..BOARD_SIZE {
                let symbol = match self.get_player_at(Move{x:x as u8, y:y as u8}) {
                    Player::Me =>" X",
                    Player::Opponent => " 0",
                    Player::None => " .",
                };
                write!(f, "{}", symbol)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}