# adventofcode

My solutions for [Advent of Code](https://adventofcode.com/) in Rust — all years in one Cargo workspace.

| Year | Crate   | Layout                                              |
|------|---------|-----------------------------------------------------|
| 2022 | `y2022` | legacy: `src/main.rs` + `src/days/dayNN.rs`         |
| 2023 | `y2023` | legacy                                              |
| 2024 | `y2024` | legacy                                              |
| 2026 | `y2026` | one binary per day: `src/bin/NN.rs`                 |

Shared tooling lives in `aoc/` (parsing, `Point`, `Grid`, runner macros) and `cli/` (`cargo aoc`).
No puzzle logic in either.

## Setup

Put your session cookie (browser dev tools → cookie `session` on adventofcode.com) into **one** of:

- `AOC_SESSION` environment variable
- `.aoc-session` in the repo root (gitignored)
- `~/.config/aoc/session`

## Daily workflow

```sh
cargo aoc new 3            # creates y2026/src/bin/03.rs, downloads input + example
cargo aoc test 3           # runs the example tests
cargo aoc run 3            # runs both parts on the real input (release build)
```

The year defaults to the current one (from December on); use `-y 2022` for older years.
`cargo aoc test -y 2022` without a day runs the whole year.

`download` never re-fetches existing files (use `--force`) and refuses to fetch before the
puzzle unlocks (06:00 CET). The example is the first `<pre><code>` block of the puzzle page —
that is right most of the time, but check it. Additional examples go into
`examples/<year>/NN-2.txt` and are read with `aoc::example!(2)`.

## Writing a day

```rust
use aoc::prelude::*;   // Grid, Point, DIRS4/DIRS8, ints, uints, paragraphs, Itertools, FxHashMap, …

aoc::main!();          // generates main(): reads the input, runs both parts, prints timings

fn part_one(input: &str) -> Option<u64> { … }   // any `Option<impl Display>`; None = not solved yet
```

## Inputs

Inputs and examples are **not** committed ([AoC asks not to](https://adventofcode.com/about)).
They live in the gitignored `inputs/<year>/NN.txt` and `examples/<year>/NN.txt`.
To bring back the files of the old per-year repos:

```sh
scripts/import-legacy-inputs.sh ../adventofcode2024 2024
```

or re-download them with `cargo aoc download <day> -y <year>`.
