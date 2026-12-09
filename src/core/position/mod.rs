use cozy_chess::Board;

#[derive(Clone, Default)]
pub(crate) struct Position {
    board: Board,
}

impl Position {
    pub(crate) fn from_fen(fen: &str) -> Result<Self, String> {
        let board = fen.parse().map_err(|_| "invalid FEN")?;
        Ok(Self { board })
    }

    pub(crate) fn board(&self) -> &Board {
        &self.board
    }

    pub(crate) fn board_mut(&mut self) -> &mut Board {
        &mut self.board
    }

    pub(crate) fn fen(&self) -> String {
        self.board.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fen_round_trip_preserves_board_state() {
        let fen = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 7 12";
        let position = Position::from_fen(fen).unwrap();
        assert_eq!(position.fen(), fen);
    }

    #[test]
    fn fen_round_trip_preserves_en_passant() {
        let fen = "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 2";
        let position = Position::from_fen(fen).unwrap();
        assert_eq!(position.fen(), fen);
    }
}
