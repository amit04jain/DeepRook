# Rust Chess Engine

A lightweight, single-threaded UCI chess engine written in Rust. The project uses
`cozy-chess` for board representation and move generation, and is organized around
Chess Core, Search Engine, Evaluation, and Engine Infrastructure features.

This repository is a work in progress. It is not yet calibrated against a public
Elo list, and NNUE and multithreaded search are planned rather than implemented.

## Features

- UCI protocol support
- FEN and `startpos` positions
- Negamax alpha-beta search
- Iterative deepening
- Quiescence search
- Principal variation search
- Late move reductions with full-depth re-search
- Check extensions
- Transposition table with exact/lower/upper bounds
- Mate-score ply normalization
- TT, capture, killer, history, check, and root-move ordering
- Handcrafted material, piece-square, and mobility evaluation
- Threefold repetition and halfmove draw handling
- Perft, search, evaluation, and UCI integration tests
- FastChess benchmark script for Windows

The evaluator rewards knights, bishops, and rooks for squares they can reach
that are neither occupied by friendly pieces nor attacked by enemy pawns.
For example, opening a bishop's diagonal can improve the score even when the
bishop stays on its original square. This estimates activity; the search still
checks legality and tactics.

## Architecture

```text
src/
├── core/                  # Game state, position adapter, FEN, repetition
├── search/                # Move ordering, quiescence, search helpers
├── search.rs              # Negamax, PVS, iterative deepening, check extensions
├── evaluation/            # Handcrafted evaluation and endgame rules
├── infrastructure/        # Zobrist hashing and transposition table
├── uci/                   # UCI position and time-limit parsing
└── main.rs                # UCI command loop and search worker

tests/                     # UCI integration tests
benchmarks/                # FastChess tournament script
examples/openings.rs       # Deterministic benchmark opening generator
```

The public Rust API remains:

```rust
use deep_rook::{Analysis, Engine, Game, Limits, Score};
```

## Run on Windows

With a stable Rust toolchain and a working native linker:

```powershell
cargo test --release --locked
cargo build --release --locked
.\target\release\deep_rook.exe
```

Enter these UCI commands, then wait for `bestmove` before sending `quit`:

```text
uci
isready
position startpos moves e2e4 e7e5
go movetime 500
```

Alternatively select the release executable as a UCI engine in a chess GUI.
Supported search limits: `depth`, `nodes`, `movetime`, side clocks and increments,
`movestogo`, and `infinite` / `stop`. No pondering or configurable hash/threads.

## Call from Rust

```rust
use deep_rook::{Engine, Game, Limits};
use std::{sync::atomic::AtomicBool, time::Duration};

let mut game = Game::default();
game.play_uci("e2e4")?;
let stop = AtomicBool::new(false);
let result = Engine::analyze(&game, Limits {
    time: Some(Duration::from_millis(250)), ..Limits::default()
}, &stop);
if let Some(best) = result.best_move {
    println!("{}", cozy_chess::util::display_uci_move(game.board(), best));
}
# Ok::<(), String>(())
```

`analyze` is synchronous and takes no ownership of the game. Use a worker
thread when the caller must remain responsive. Set `stop` from another thread
to cancel. `pv` contains the expected continuation; scores are in centipawns
or signed mate-in-moves from the root player's perspective. If stopped before
depth one completes, the result has a legal fallback and no fabricated score.
Checkmate and stalemate have no best move. The search treats claimable draws
as zero; when there are legal moves at a drawn root, it supplies a legal move
for UCI. Game adjudication belongs to the caller. A standalone FEN supplies no
prior repetition history: replay known moves from the original position.

## Benchmarks

The repository includes a paired FastChess benchmark script. It generates 100
openings, reverses engine colors, runs 200 games, and stores the executable,
hashes, opening suite, PGNs, manifest, and log under `target/match-*`.

```powershell
.\benchmarks\match.ps1 `
  -Fastchess C:\tools\fastchess.exe `
  -Opponent C:\tools\reference.exe `
  -Clock '1+0.02' `
  -Concurrency 4
```

The benchmark suite is not a calibrated public Elo list. Elo figures should be
reported with the opponent identity, opening suite, clock, CPU, game count, and
confidence interval.

## Roadmap

- Additional pruning techniques and aspiration windows
- Separate PVS, LMR, and quiescence modules
- Improved pawn, king-safety, passed-pawn, and endgame evaluation
- Internal bitboard move generation
- Incremental Zobrist hashing and make/unmake state
- NNUE network loading and incremental accumulators
- Lazy SMP and thread-safe shared transposition storage
- Tablebase integration and stronger time management

## Contributing

Contributions should include focused tests. For search or evaluation changes,
run the release suite and provide benchmark configuration and PGN artifacts.
