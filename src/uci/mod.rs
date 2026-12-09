use crate::{Game, Limits};
use cozy_chess::Color;
use std::time::Duration;

pub fn position(args: &[&str]) -> Result<Game, String> {
    let split = args
        .iter()
        .position(|&word| word == "moves")
        .unwrap_or(args.len());
    let mut game = match &args[..split] {
        ["startpos"] => Game::default(),
        ["fen", fields @ ..] => Game::from_fen(&fields.join(" "))?,
        _ => return Err("expected startpos or fen".into()),
    };
    for text in args.get(split + 1..).unwrap_or_default() {
        game.play_uci(text)?;
    }
    Ok(game)
}

pub fn limits(args: &[&str], side: Color) -> Limits {
    let number = |name| {
        args.windows(2)
            .find(|pair| pair[0] == name)
            .and_then(|pair| pair[1].parse::<u64>().ok())
    };
    let (clock, increment) = if side == Color::White {
        ("wtime", "winc")
    } else {
        ("btime", "binc")
    };
    let budget = number("movetime")
        .map(|ms| ms.saturating_sub(2))
        .or_else(|| {
            number(clock).map(|ms| {
                let available = ms.saturating_sub(20);
                (available / number("movestogo").unwrap_or(32).max(1))
                    .saturating_add(number(increment).unwrap_or(0) / 2)
                    .min(available / 2)
            })
        });
    Limits {
        depth: number("depth").map(|value| value.clamp(1, 96) as u8),
        nodes: number("nodes"),
        time: budget.map(Duration::from_millis),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_start_position_and_moves() {
        let game = position(&["startpos", "moves", "e2e4", "e7e5"]).unwrap();
        assert_eq!(game.repetitions(), 1);
    }

    #[test]
    fn parses_depth_limit() {
        let limit = limits(&["depth", "12"], Color::White);
        assert_eq!(limit.depth, Some(12));
    }
}
