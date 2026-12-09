use crate::core::position::Position;
use cozy_chess::{util, Board, Move};

#[derive(Clone, Default)]
pub struct Game {
    position: Position,
    history: Vec<Board>,
}

impl Game {
    pub fn from_fen(fen: &str) -> Result<Self, String> {
        Ok(Self {
            position: Position::from_fen(fen)?,
            history: Vec::new(),
        })
    }

    pub fn board(&self) -> &Board {
        self.position.board()
    }

    pub fn fen(&self) -> String {
        self.position.fen()
    }

    pub fn play_uci(&mut self, text: &str) -> Result<(), String> {
        let candidate =
            util::parse_uci_move(self.position.board(), text).map_err(|_| "invalid move")?;
        if !self.position.board().is_legal(candidate) {
            return Err(format!("illegal move {text}"));
        }
        self.push(candidate);
        Ok(())
    }

    pub(crate) fn push(&mut self, candidate: Move) {
        self.history.push(self.position.board().clone());
        self.position.board_mut().play_unchecked(candidate);
    }

    pub(crate) fn pop(&mut self) {
        *self.position.board_mut() = self.history.pop().expect("balanced search moves");
    }

    pub fn repetitions(&self) -> usize {
        1 + self
            .history
            .iter()
            .rev()
            .take(self.position.board().halfmove_clock() as usize)
            .filter(|prior| prior.same_position(self.position.board()))
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn perft(game: &mut Game, depth: u8) -> u64 {
        if depth == 0 {
            return 1;
        }
        let mut count = 0;
        game.board().clone().generate_moves(|moves| {
            for candidate in moves {
                game.push(candidate);
                count += perft(game, depth - 1);
                game.pop();
            }
            false
        });
        count
    }

    #[test]
    fn standard_counts() {
        assert_eq!(perft(&mut Game::default(), 4), 197281);
        let mut game =
            Game::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1")
                .unwrap();
        assert_eq!(perft(&mut game, 3), 97862);
        game.play_uci("e1g1").unwrap();
    }

    #[test]
    fn special_move_legality() {
        let mut pinned = Game::from_fen("4r2k/8/8/3pP3/8/8/8/4K3 w - d6 0 2").unwrap();
        assert!(pinned.play_uci("e5d6").is_err());
        let mut castle = Game::from_fen("k4r2/8/8/8/8/8/8/4K2R w K - 0 1").unwrap();
        assert!(castle.play_uci("e1g1").is_err());
        let mut promotion = Game::from_fen("7k/P7/8/8/8/8/8/7K w - - 0 1").unwrap();
        promotion.play_uci("a7a8n").unwrap();
        assert_eq!(
            promotion.board().piece_on(cozy_chess::Square::A8),
            Some(cozy_chess::Piece::Knight)
        );
    }

    #[test]
    fn repetition_requires_history() {
        let mut game = Game::default();
        for text in ["g1f3", "g8f6", "f3g1", "f6g8"].repeat(2) {
            game.play_uci(text).unwrap();
        }
        assert_eq!(game.repetitions(), 3);
        assert_eq!(Game::from_fen(&game.fen()).unwrap().repetitions(), 1);
    }
}
