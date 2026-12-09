use crate::evaluation::VALUE;
use cozy_chess::{Board, Move, Piece};

pub(crate) fn capture(board: &Board, candidate: Move) -> Option<Piece> {
    if board.color_on(candidate.to) == Some(!board.side_to_move()) {
        board.piece_on(candidate.to)
    } else if board.piece_on(candidate.from) == Some(Piece::Pawn)
        && candidate.from.file() != candidate.to.file()
    {
        Some(Piece::Pawn)
    } else {
        None
    }
}

pub(crate) fn is_check(board: &Board, candidate: Move) -> bool {
    let mut next = board.clone();
    next.play_unchecked(candidate);
    !next.checkers().is_empty()
}

pub(crate) fn score(
    board: &Board,
    candidate: Move,
    hash_move: Option<Move>,
    killers: &[Option<Move>; 2],
    history: &[[i16; 64]; 64],
) -> i32 {
    if Some(candidate) == hash_move {
        return i32::MIN;
    }
    if let Some(victim) = capture(board, candidate) {
        let gain = 16 * VALUE[victim as usize]
            - VALUE[board.piece_on(candidate.from).unwrap() as usize]
            + candidate.promotion.map_or(0, |piece| VALUE[piece as usize]);
        return -(gain + 30000);
    }
    if candidate.promotion.is_some() {
        return -(candidate
            .promotion
            .map_or(0, |piece| 3000 + VALUE[piece as usize]));
    }
    if is_check(board, candidate) {
        return -20000;
    }
    if killers.iter().flatten().any(|&killer| killer == candidate) {
        return -10000;
    }
    -(history[candidate.from as usize][candidate.to as usize] as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cozy_chess::util::parse_uci_move;

    #[test]
    fn hash_move_has_highest_priority() {
        let board = Board::default();
        let candidate = parse_uci_move(&board, "g1f3").unwrap();
        let mut history = [[0; 64]; 64];
        history[candidate.from as usize][candidate.to as usize] = 800;
        let score = super::score(&board, candidate, Some(candidate), &[None, None], &history);
        assert_eq!(score, i32::MIN);
    }

    #[test]
    fn killers_precede_unseen_quiet_moves() {
        let board = Board::default();
        let killer = parse_uci_move(&board, "g1f3").unwrap();
        let quiet = parse_uci_move(&board, "g1h3").unwrap();
        let history = [[0; 64]; 64];
        let killer_score = super::score(&board, killer, None, &[Some(killer), None], &history);
        let quiet_score = super::score(&board, quiet, None, &[None, None], &history);
        assert!(killer_score < quiet_score);
    }

    #[test]
    fn detecting_check_is_tactical_priority() {
        let board: Board = "7k/5Q2/6K1/8/8/8/8/8 w - - 0 1".parse().unwrap();
        let checking = parse_uci_move(&board, "f7f8").unwrap();
        assert!(is_check(&board, checking));
    }
}
