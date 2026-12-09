use std::{
    io::Write,
    process::{Command, Stdio},
};

#[test]
fn responds_during_search_and_restarts() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_chess_engine"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"uci\nposition startpos moves e2e4\ngo infinite\nisready\nstop\nposition fen 7k/6Q1/6K1/8/8/8/8/8 b - - 0 1\ngo depth 2\nquit\n").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("uciok"));
    assert!(text.find("readyok").unwrap() < text.find("bestmove").unwrap());
    let best: Vec<_> = text
        .lines()
        .filter_map(|line| line.strip_prefix("bestmove "))
        .collect();
    assert_eq!(best.len(), 2);
    let mut game = chess_engine::Game::default();
    game.play_uci("e2e4").unwrap();
    game.play_uci(best[0]).unwrap();
    assert_eq!(best[1], "0000");
}
