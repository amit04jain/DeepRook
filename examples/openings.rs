use chess_engine::Game;

fn main() {
    for white in [
        "e2e4", "d2d4", "c2c4", "g1f3", "g2g3", "b2b3", "f2f4", "b1c3", "e2e3", "c2c3",
    ] {
        for black in [
            "e7e5", "d7d5", "c7c5", "g8f6", "g7g6", "b7b6", "f7f5", "b8c6", "e7e6", "c7c6",
        ] {
            let mut game = Game::default();
            game.play_uci(white).unwrap();
            game.play_uci(black).unwrap();
            println!(
                "{}",
                game.board()
                    .to_string()
                    .split_whitespace()
                    .take(4)
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
    }
}
