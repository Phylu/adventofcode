//! Shared helpers for Advent of Code. Tooling only — no puzzle logic lives here.

pub mod grid;
pub mod parse;
pub mod point;
mod runner;

pub use runner::{read_example, read_input, run};

/// Everything a day typically needs: `use aoc::prelude::*;`
pub mod prelude {
    pub use crate::grid::Grid;
    pub use crate::parse::{digits, ints, paragraphs, uints};
    pub use crate::point::{Point, DIRS4, DIRS8, DOWN, LEFT, RIGHT, UP};
    pub use itertools::Itertools;
    pub use rustc_hash::{FxHashMap, FxHashSet};
    pub use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};
}

/// Generates `fn main()` for a day binary: reads `inputs/<year>/<day>.txt`,
/// runs `part_one` and `part_two` (both `fn(&str) -> Option<impl Display>`)
/// and prints the answers with timings.
#[macro_export]
macro_rules! main {
    () => {
        fn main() {
            let input = $crate::read_input(
                env!("CARGO_MANIFEST_DIR"),
                env!("CARGO_PKG_NAME"),
                env!("CARGO_BIN_NAME"),
            );
            $crate::run(1, part_one, &input);
            $crate::run(2, part_two, &input);
        }
    };
}

/// Reads the example for the current day: `example!()` → `examples/<year>/<day>.txt`,
/// `example!(2)` → `examples/<year>/<day>-2.txt` (for puzzles with several examples).
#[macro_export]
macro_rules! example {
    () => {
        $crate::read_example(
            env!("CARGO_MANIFEST_DIR"),
            env!("CARGO_PKG_NAME"),
            env!("CARGO_BIN_NAME"),
            None,
        )
    };
    ($n:expr) => {
        $crate::read_example(
            env!("CARGO_MANIFEST_DIR"),
            env!("CARGO_PKG_NAME"),
            env!("CARGO_BIN_NAME"),
            Some($n),
        )
    };
}
