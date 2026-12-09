use chess_engine::{uci, Engine, Game, Score};
use cozy_chess::util;
use std::{
    io::{self, BufRead},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
};

type Worker = (Arc<AtomicBool>, thread::JoinHandle<()>);

fn finish(worker: &mut Option<Worker>) {
    if let Some((stop, handle)) = worker.take() {
        stop.store(true, Ordering::Relaxed);
        handle.thread().unpark();
        handle.join().expect("search worker failed");
    }
}

fn main() {
    let mut game = Game::default();
    let mut worker = None;
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let words: Vec<_> = line.split_whitespace().collect();
        match words.as_slice() {
            ["uci"] => println!(
                "id name Rust Chess Engine {}\nid author Rust Chess Engine contributors\nuciok",
                env!("CARGO_PKG_VERSION")
            ),
            ["isready"] => println!("readyok"),
            ["ucinewgame"] => {
                finish(&mut worker);
                game = Game::default();
            }
            ["position", args @ ..] => {
                finish(&mut worker);
                match uci::position(args) {
                    Ok(next) => game = next,
                    Err(message) => println!("info string {message}"),
                }
            }
            ["go", args @ ..] => {
                finish(&mut worker);
                let position = game.clone();
                let infinite = args.contains(&"infinite");
                let limits = uci::limits(args, position.board().side_to_move());
                let stop = Arc::new(AtomicBool::new(false));
                let flag = Arc::clone(&stop);
                worker = Some((
                    stop,
                    thread::spawn(move || {
                        let result = Engine::analyze(&position, limits, &flag);
                        if let Some(score) = result.score {
                            let score = match score {
                                Score::Cp(points) => format!("cp {points}"),
                                Score::Mate(moves) => format!("mate {moves}"),
                            };
                            let mut board = position.board().clone();
                            let mut pv = Vec::new();
                            for candidate in result.pv {
                                pv.push(util::display_uci_move(&board, candidate).to_string());
                                board.play_unchecked(candidate);
                            }
                            println!(
                                "info depth {} nodes {} score {} pv {}",
                                result.depth,
                                result.nodes,
                                score,
                                pv.join(" ")
                            );
                        }
                        while infinite && !flag.load(Ordering::Relaxed) {
                            thread::park();
                        }
                        let best = result
                            .best_move
                            .map(|candidate| {
                                util::display_uci_move(position.board(), candidate).to_string()
                            })
                            .unwrap_or_else(|| "0000".into());
                        println!("bestmove {best}");
                    }),
                ));
            }
            ["stop"] => finish(&mut worker),
            ["quit"] => break,
            _ => {}
        }
    }
    finish(&mut worker);
}
