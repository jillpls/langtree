#![warn(clippy::all, rust_2018_idioms)]

mod app;
mod sound_change;
pub(crate) mod utils;
mod parse;

pub use app::NodeGraphExampleSimple;
