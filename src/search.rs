use super::Game;
use crate::evaluation::{bare_material, evaluate, MATE};
use cozy_chess::{Board, Move};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

mod order;

use crate::infrastructure::{
    hash::position_key,
    transposition::{score_from_table, score_to_table, Bound, TableEntry, MAX_PLY},
};
const TT_SIZE: usize = 1 << 18;

#[derive(Default, Clone, Copy)]
pub struct Limits {
    pub depth: Option<u8>,
    pub nodes: Option<u64>,
    pub time: Option<Duration>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Score {
    Cp(i32),
    Mate(i32),
}

pub struct Analysis {
    pub best_move: Option<Move>,
    pub score: Option<Score>,
    pub pv: Vec<Move>,
    pub depth: u8,
    pub nodes: u64,
}

pub struct Engine;

fn should_reduce_lmr(
    depth: u8,
    move_index: usize,
    in_check: bool,
    quiet: bool,
    child_depth: u8,
) -> bool {
    !in_check && quiet && depth >= 3 && move_index >= 4 && child_depth >= 2
}

fn legal(board: &Board) -> Vec<Move> {
    let mut list = Vec::with_capacity(48);
    board.generate_moves(|moves| {
        list.extend(moves);
        false
    });
    list
}

struct Search<'a> {
    limits: Limits,
    start: Instant,
    stop: &'a AtomicBool,
    nodes: u64,
    root_hint: Option<Move>,
    table: Vec<Option<TableEntry>>,
    table_hits: u64,
    killers: Vec<[Option<Move>; 2]>,
    history: [[i16; 64]; 64],
}

impl Search<'_> {
    fn visit(
        &mut self,
        game: &mut Game,
        depth: u8,
        ply: usize,
        mut alpha: i32,
        beta: i32,
        pv: &mut Vec<Move>,
    ) -> Option<i32> {
        if self.stop.load(Ordering::Relaxed)
            || self.limits.nodes.is_some_and(|cap| self.nodes >= cap)
            || self
                .limits
                .time
                .is_some_and(|cap| self.start.elapsed() >= cap)
        {
            return None;
        }
        self.nodes += 1;
        let board = game.board().clone();
        let key = position_key(&board);
        let in_check = !board.checkers().is_empty();
        let mut moves = legal(&board);
        if moves.is_empty() {
            return Some(if in_check { -MATE + ply as i32 } else { 0 });
        }
        if game.repetitions() >= 3 || board.halfmove_clock() >= 100 || bare_material(&board) {
            return Some(0);
        }
        if ply >= MAX_PLY {
            return Some(evaluate(&board));
        }
        let alpha_start = alpha;
        let table_index = key as usize % self.table.len();
        let entry = self.table[table_index].filter(|entry| entry.key == key);
        if let Some(entry) = entry {
            if depth > 0 {
                self.table_hits += 1;
                let score = score_from_table(entry.score, ply);
                if ply > 0 && entry.depth >= depth {
                    match entry.bound {
                        Bound::Exact => return Some(score),
                        Bound::Lower if score >= beta => return Some(score),
                        Bound::Upper if score <= alpha => return Some(score),
                        _ => {}
                    }
                }
            }
        }
        if depth == 0 && !in_check {
            alpha = alpha.max(evaluate(&board));
            if alpha >= beta {
                return Some(alpha);
            }
            moves.retain(|&candidate| {
                candidate.promotion.is_some() || order::capture(&board, candidate).is_some()
            });
        }
        let hash_move = entry.map(|entry| entry.best_move);
        let ply_killers = self.killers.get(ply).copied().unwrap_or([None, None]);
        moves.sort_by_cached_key(|&candidate| {
            order::score(&board, candidate, hash_move, &ply_killers, &self.history)
        });
        if ply == 0 {
            if let Some(index) = moves
                .iter()
                .position(|candidate| Some(*candidate) == self.root_hint)
            {
                moves[..=index].rotate_right(1);
            }
        }
        let mut line = Vec::new();
        let mut best_move = None;
        let mut first_move = true;
        let mut move_index = 0;
        for candidate in moves {
            let quiet =
                candidate.promotion.is_none() && order::capture(&board, candidate).is_none();
            game.push(candidate);
            line.clear();
            let child_depth = if depth > 0 && !game.board().checkers().is_empty() && depth <= 6 {
                depth
            } else {
                depth.saturating_sub(1)
            };
            let child = if first_move {
                self.visit(game, child_depth, ply + 1, -beta, -alpha, &mut line)
            } else {
                let reduced = should_reduce_lmr(depth, move_index, in_check, quiet, child_depth);
                let probe_depth = if reduced {
                    child_depth - 1
                } else {
                    child_depth
                };
                let mut probe =
                    self.visit(game, probe_depth, ply + 1, -alpha - 1, -alpha, &mut line);
                if let Some(probe_score) = probe {
                    if -probe_score > alpha {
                        if reduced {
                            probe = self.visit(
                                game,
                                child_depth,
                                ply + 1,
                                -alpha - 1,
                                -alpha,
                                &mut line,
                            );
                        }
                        if let Some(researched) = probe {
                            if -researched > alpha && -researched < beta {
                                probe = self.visit(
                                    game,
                                    child_depth,
                                    ply + 1,
                                    -beta,
                                    -alpha,
                                    &mut line,
                                );
                            }
                        }
                    }
                }
                probe
            };
            game.pop();
            let score = -child?;
            first_move = false;
            move_index += 1;
            if score > alpha {
                alpha = score;
                best_move = Some(candidate);
                pv.clear();
                pv.push(candidate);
                pv.extend_from_slice(&line);
                if alpha >= beta {
                    if quiet {
                        let slot = self
                            .killers
                            .get_mut(ply)
                            .unwrap_or_else(|| panic!("ply exceeds search limit"));
                        if slot[0] != Some(candidate) {
                            slot[1] = slot[0];
                            slot[0] = Some(candidate);
                        }
                        let history =
                            &mut self.history[candidate.from as usize][candidate.to as usize];
                        let bonus = (depth as i16).saturating_mul(depth as i16).min(800);
                        *history = history.saturating_add(bonus);
                    }
                    break;
                }
            }
        }
        if depth > 0 {
            if let Some(best_move) = best_move {
                let bound = if alpha <= alpha_start {
                    Bound::Upper
                } else if alpha >= beta {
                    Bound::Lower
                } else {
                    Bound::Exact
                };
                let replace = self.table[table_index]
                    .map_or(true, |old| old.key != key || depth >= old.depth);
                if replace {
                    self.table[table_index] = Some(TableEntry {
                        key,
                        depth,
                        score: score_to_table(alpha, ply),
                        bound,
                        best_move,
                    });
                }
            }
        }
        Some(alpha)
    }
}

impl Engine {
    pub fn analyze(game: &Game, limits: Limits, stop: &AtomicBool) -> Analysis {
        let mut search = Search {
            limits,
            start: Instant::now(),
            stop,
            nodes: 0,
            root_hint: None,
            table: vec![None; TT_SIZE],
            table_hits: 0,
            killers: vec![[None, None]; MAX_PLY + 1],
            history: [[0; 64]; 64],
        };
        let fallback = legal(game.board()).first().copied();
        let mut result = Analysis {
            best_move: fallback,
            score: None,
            pv: vec![],
            depth: 0,
            nodes: 0,
        };
        if fallback.is_none() {
            result.score = Some(if game.board().checkers().is_empty() {
                Score::Cp(0)
            } else {
                Score::Mate(0)
            });
            return result;
        }
        let mut position = game.clone();
        for depth in 1..=limits.depth.unwrap_or(MAX_PLY as u8).min(MAX_PLY as u8) {
            let mut pv = Vec::new();
            let Some(score) = search.visit(&mut position, depth, 0, -MATE - 1, MATE + 1, &mut pv)
            else {
                break;
            };
            result.depth = depth;
            search.root_hint = pv.first().copied();
            result.best_move = search.root_hint.or(fallback);
            let solved = score.abs() >= MATE - MAX_PLY as i32;
            result.score = Some(if solved {
                Score::Mate(score.signum() * ((MATE - score.abs() + 1) / 2))
            } else {
                Score::Cp(score)
            });
            result.pv = pv;
            if solved || result.pv.is_empty() {
                break;
            }
        }
        result.nodes = search.nodes;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lmr_only_reduces_late_quiet_moves() {
        assert!(should_reduce_lmr(4, 4, false, true, 3));
        assert!(!should_reduce_lmr(2, 4, false, true, 1));
        assert!(!should_reduce_lmr(4, 4, true, true, 3));
        assert!(!should_reduce_lmr(4, 4, false, false, 3));
        assert!(!should_reduce_lmr(4, 3, false, true, 3));
    }
    fn analyze(fen: &str) -> Analysis {
        Engine::analyze(
            &Game::from_fen(fen).unwrap(),
            Limits {
                depth: Some(2),
                ..Default::default()
            },
            &AtomicBool::new(false),
        )
    }
    #[test]
    fn mate_and_stalemate() {
        assert_eq!(
            analyze("7k/5Q2/6K1/8/8/8/8/8 w - - 0 1").score,
            Some(Score::Mate(1))
        );
        let stale = analyze("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
        assert_eq!(stale.best_move, None);
        assert_eq!(stale.score, Some(Score::Cp(0)));
        assert_eq!(
            analyze("7k/6Q1/6K1/8/8/8/8/8 b - - 100 1").score,
            Some(Score::Mate(0))
        );
    }
    #[test]
    fn shallow_score_matches_exhaustive_search() {
        let game = Game::default();
        let expected = legal(game.board())
            .into_iter()
            .map(|candidate| {
                let mut board = game.board().clone();
                board.play(candidate);
                -evaluate(&board)
            })
            .max()
            .unwrap();
        let result = Engine::analyze(
            &game,
            Limits {
                depth: Some(1),
                ..Default::default()
            },
            &AtomicBool::new(false),
        );
        assert_eq!(result.score, Some(Score::Cp(expected)));
    }

    #[test]
    fn does_not_trade_queen_for_defended_pawn_at_horizon() {
        let game = Game::from_fen("3r2k1/3p4/8/8/3Q4/8/8/6K1 w - - 0 1").unwrap();
        let result = Engine::analyze(
            &game,
            Limits {
                depth: Some(1),
                ..Default::default()
            },
            &AtomicBool::new(false),
        );
        assert_ne!(result.best_move.unwrap().to_string(), "d4d7");
    }

    #[test]
    fn root_hint_breaks_ties_without_changing_score() {
        let mut game = Game::default();
        let stop = AtomicBool::new(false);
        let mut search = Search {
            limits: Limits::default(),
            start: Instant::now(),
            stop: &stop,
            nodes: 0,
            root_hint: None,
            table: vec![None; TT_SIZE],
            table_hits: 0,
            killers: vec![[None, None]; MAX_PLY + 1],
            history: [[0; 64]; 64],
        };
        let mut line = Vec::new();
        let score = search
            .visit(&mut game, 1, 0, -MATE - 1, MATE + 1, &mut line)
            .unwrap();
        let preferred: Move = if line[0].to_string() == "b1c3" {
            "g1f3"
        } else {
            "b1c3"
        }
        .parse()
        .unwrap();
        search.root_hint = Some(preferred);
        line.clear();
        assert_eq!(
            search.visit(&mut game, 1, 0, -MATE - 1, MATE + 1, &mut line),
            Some(score)
        );
        assert_eq!(line[0], preferred);
    }

    #[test]
    fn node_cap_preserves_last_complete_iteration() {
        let game = Game::default();
        for cap in [0, 30] {
            let result = Engine::analyze(
                &game,
                Limits {
                    nodes: Some(cap),
                    ..Default::default()
                },
                &AtomicBool::new(false),
            );
            assert!(game.board().is_legal(result.best_move.unwrap()));
            assert_eq!(result.nodes, cap);
            assert_eq!(result.depth, if cap == 0 { 0 } else { 1 });
        }
    }

    #[test]
    fn check_extension_preserves_forced_mate_search() {
        let game = Game::from_fen("7k/8/5KQ1/8/8/8/8/8 w - - 0 1").unwrap();
        let result = Engine::analyze(
            &game,
            Limits {
                depth: Some(4),
                ..Default::default()
            },
            &AtomicBool::new(false),
        );
        assert!(matches!(result.score, Some(Score::Mate(_))));
        assert!(result.best_move.is_some());
    }

    #[test]
    fn transposition_table_reuses_positions() {
        let mut game = Game::default();
        let stop = AtomicBool::new(false);
        let mut search = Search {
            limits: Limits::default(),
            start: Instant::now(),
            stop: &stop,
            nodes: 0,
            root_hint: None,
            table: vec![None; TT_SIZE],
            table_hits: 0,
            killers: vec![[None, None]; MAX_PLY + 1],
            history: [[0; 64]; 64],
        };
        let mut line = Vec::new();
        search
            .visit(&mut game, 4, 0, -MATE - 1, MATE + 1, &mut line)
            .unwrap();
        assert!(search.table_hits > 0);
    }
}
