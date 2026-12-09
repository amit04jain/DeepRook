use cozy_chess::Board;

pub(crate) fn position_key(board: &Board) -> u64 {
    board.hash() ^ (board.halfmove_clock() as u64).wrapping_mul(0x9E3779B97F4A7C15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_position_key_is_stable() {
        let board = Board::default();
        assert_eq!(position_key(&board), position_key(&board));
    }
}
