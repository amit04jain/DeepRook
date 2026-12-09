use cozy_chess::{Board, Color, Piece};

pub(crate) const MATE: i32 = 30000;
pub(crate) const VALUE: [i32; 6] = [100, 320, 330, 500, 900, 0];

pub(crate) fn evaluate(board: &Board) -> i32 {
    let mut score = 0;
    let phase = (board.pieces(Piece::Queen).len() * 4
        + board.pieces(Piece::Rook).len() * 2
        + board.pieces(Piece::Knight).len()
        + board.pieces(Piece::Bishop).len())
    .min(24) as i32;
    for color in Color::ALL {
        for piece in Piece::ALL {
            for square in board.colored_pieces(color, piece) {
                let rank = square.rank().relative_to(color) as i32;
                let center = 14 - (2 * square.file() as i32 - 7).abs() - (2 * rank - 7).abs();
                let bonus = match piece {
                    Piece::Pawn => rank * (120 - 3 * phase) / 24 + center,
                    Piece::Knight => 4 * center,
                    Piece::Bishop => 3 * center,
                    Piece::Rook => 2 * rank,
                    Piece::Queen => center,
                    Piece::King => (24 - 2 * phase) * center / 8,
                };
                let points = VALUE[piece as usize] + bonus;
                score += if color == board.side_to_move() {
                    points
                } else {
                    -points
                };
            }
        }
    }
    score
}

pub(crate) fn bare_material(board: &Board) -> bool {
    if !(board.pieces(Piece::Pawn) | board.pieces(Piece::Queen) | board.pieces(Piece::Rook))
        .is_empty()
    {
        return false;
    }
    let bishops = board.pieces(Piece::Bishop);
    if board.pieces(Piece::Knight).is_empty() {
        let mut colors = 0;
        for square in bishops {
            colors |= 1 << ((square.file() as usize + square.rank() as usize) % 2);
        }
        return colors != 3;
    }
    (bishops | board.pieces(Piece::Knight)).len() <= 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_position_is_neutral() {
        assert_eq!(evaluate(&Board::default()), 0);
    }

    #[test]
    fn bare_king_draw_detection() {
        let king_only: Board = "7k/8/8/8/8/8/8/K7 w - - 0 1".parse().unwrap();
        assert!(bare_material(&king_only));
    }
}
