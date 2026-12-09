use crate::evaluation::MATE;
use cozy_chess::Move;

pub(crate) const MAX_PLY: usize = 96;

#[derive(Clone, Copy)]
pub(crate) enum Bound {
    Exact,
    Lower,
    Upper,
}

#[derive(Clone, Copy)]
pub(crate) struct TableEntry {
    pub(crate) key: u64,
    pub(crate) depth: u8,
    pub(crate) score: i32,
    pub(crate) bound: Bound,
    pub(crate) best_move: Move,
}

pub(crate) fn score_to_table(score: i32, ply: usize) -> i32 {
    if score >= MATE - MAX_PLY as i32 {
        score + ply as i32
    } else if score <= -MATE + MAX_PLY as i32 {
        score - ply as i32
    } else {
        score
    }
}

pub(crate) fn score_from_table(score: i32, ply: usize) -> i32 {
    if score >= MATE - MAX_PLY as i32 {
        score - ply as i32
    } else if score <= -MATE + MAX_PLY as i32 {
        score + ply as i32
    } else {
        score
    }
}
