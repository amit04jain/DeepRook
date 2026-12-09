#![doc = include_str!("../README.md")]

mod core;
mod evaluation;
mod infrastructure;
mod search;
pub mod uci;

pub use core::Game;
pub use search::{Analysis, Engine, Limits, Score};
