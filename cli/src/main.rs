//! `cargo aoc` — scaffolding, downloading and running. See README.md.

use clap::{Parser, Subcommand};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{exit, Command};
use std::time::{SystemTime, UNIX_EPOCH};

const USER_AGENT: &str = "github.com/Phylu/adventofcode (cargo aoc)";

#[derive(Parser)]
#[command(name = "cargo aoc", about = "Advent of Code helper")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Create the day file from the template and download input + example
    New(DayArgs),
    /// Download input and example (skips files that already exist)
    Download {
        #[command(flatten)]
        day: DayArgs,
        /// Overwrite existing files
        #[arg(long)]
        force: bool,
    },
    /// Run both parts against the real input (release build)
    Run {
        #[command(flatten)]
        day: DayArgs,
        /// Debug build (faster compile, overflow checks)
        #[arg(long)]
        debug: bool,
    },
    /// Run the tests of a day (or of the whole year if no day is given)
    Test {
        day: Option<u32>,
        #[arg(short, long)]
        year: Option<i32>,
    },
}

#[derive(clap::Args)]
struct DayArgs {
    day: u32,
    /// Defaults to the current year
    #[arg(short, long)]
    year: Option<i32>,
}

impl DayArgs {
    fn resolve(&self) -> (i32, u32) {
        let year = self.year.unwrap_or_else(current_year);
        let max = if year >= 2025 { 12 } else { 25 };
        if !(1..=max).contains(&self.day) || year < 2015 {
            die(&format!("{year} has days 1..={max}"));
        }
        (year, self.day)
    }
}

fn main() {
    let cli = Cli::parse();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    match cli.cmd {
        Cmd::New(d) => {
            let (y, day) = d.resolve();
            scaffold(&root, y, day);
            download(&root, y, day, false);
        }
        Cmd::Download { day, force } => {
            let (y, d) = day.resolve();
            download(&root, y, d, force);
        }
        Cmd::Run { day, debug } => {
            let (y, d) = day.resolve();
            let mut args = vec!["run".to_string(), "-q".into(), "-p".into(), format!("y{y}")];
            if !debug {
                args.push("--release".into());
            }
            if is_legacy(&root, y) {
                args.extend(["--".into(), d.to_string()]);
            } else {
                args.extend(["--bin".into(), format!("{d:02}")]);
            }
            cargo(&root, &args);
        }
        Cmd::Test { day, year } => {
            let y = year.unwrap_or_else(current_year);
            let mut args = vec!["test".to_string(), "-q".into(), "-p".into(), format!("y{y}")];
            match (day, is_legacy(&root, y)) {
                (Some(d), false) => args.extend(["--bin".into(), format!("{d:02}")]),
                (Some(d), true) => args.push(format!("days::day{d:02}::")),
                (None, _) => {}
            }
            cargo(&root, &args);
        }
    }
}

/// 2022–2024 use the old `main.rs` + `days/dayNN.rs` layout.
fn is_legacy(root: &Path, year: i32) -> bool {
    root.join(format!("y{year}/src/days")).is_dir()
}

fn scaffold(root: &Path, year: i32, day: u32) {
    let krate = root.join(format!("y{year}"));
    if !krate.join("Cargo.toml").exists() {
        fs::create_dir_all(krate.join("src/bin")).unwrap();
        fs::write(krate.join("Cargo.toml"), CRATE_TEMPLATE.replace("{YEAR}", &year.to_string()))
            .unwrap();
        println!("Created crate y{year}");
    }
    if is_legacy(root, year) {
        die("refusing to scaffold into a legacy year");
    }
    let file = krate.join(format!("src/bin/{day:02}.rs"));
    if file.exists() {
        println!("{} already exists, leaving it alone", rel(root, &file));
    } else {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, DAY_TEMPLATE).unwrap();
        println!("Created {}", rel(root, &file));
    }
}

fn download(root: &Path, year: i32, day: u32, force: bool) {
    let unlock = unlock_time(year, day);
    if now() < unlock {
        die(&format!("Day {day} unlocks in {} min — be patient.", (unlock - now()) / 60 + 1));
    }
    let input = root.join(format!("inputs/{year}/{day:02}.txt"));
    let example = root.join(format!("examples/{year}/{day:02}.txt"));
    let base = format!("https://adventofcode.com/{year}/day/{day}");

    if force || !input.exists() {
        let body = get(&format!("{base}/input"), true);
        write(&input, &body);
        println!("Saved {}", rel(root, &input));
    } else {
        println!("{} exists", rel(root, &input));
    }

    if force || !example.exists() {
        let html = get(&base, false);
        match first_code_block(&html) {
            Some(ex) => {
                write(&example, &ex);
                println!("Saved {} — first <pre><code> block, check it matches!", rel(root, &example));
            }
            None => println!("No example found, paste it into {}", rel(root, &example)),
        }
    } else {
        println!("{} exists", rel(root, &example));
    }
}

fn get(url: &str, needs_auth: bool) -> String {
    let mut req = ureq::get(url).header("User-Agent", USER_AGENT);
    let session = session();
    if let Some(s) = &session {
        req = req.header("Cookie", &format!("session={s}"));
    } else if needs_auth {
        die("No session cookie. Set AOC_SESSION or put it into .aoc-session (gitignored).");
    }
    match req.call() {
        Ok(mut r) => r.body_mut().read_to_string().unwrap_or_else(|e| die(&e.to_string())),
        Err(e) => die(&format!("GET {url}: {e} (session expired?)")),
    }
}

fn session() -> Option<String> {
    if let Ok(s) = std::env::var("AOC_SESSION") {
        return Some(s.trim().to_string());
    }
    let local = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.aoc-session");
    let home = std::env::var("HOME").map(|h| PathBuf::from(h).join(".config/aoc/session"));
    [Some(local), home.ok()]
        .into_iter()
        .flatten()
        .find_map(|p| fs::read_to_string(p).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn first_code_block(html: &str) -> Option<String> {
    let start = html.find("<pre><code>")? + "<pre><code>".len();
    let end = start + html[start..].find("</code></pre>")?;
    let mut text = String::new();
    let mut in_tag = false;
    for c in html[start..end].chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    let text = text
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
    Some(text.trim_end_matches('\n').to_string() + "\n")
}

fn write(path: &Path, content: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

fn cargo(root: &Path, args: &[String]) {
    let status = Command::new(std::env::var("CARGO").unwrap_or("cargo".into()))
        .args(args)
        .current_dir(root)
        .status()
        .expect("failed to run cargo");
    exit(status.code().unwrap_or(1));
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).display().to_string()
}

fn die(msg: &str) -> ! {
    eprintln!("{msg}");
    exit(1)
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64
}

/// Puzzles unlock at midnight EST = 05:00 UTC.
fn unlock_time(year: i32, day: u32) -> i64 {
    days_from_civil(year, 12, day) * 86_400 + 5 * 3600
}

fn current_year() -> i32 {
    // Before December, "current" means last year's event.
    let mut y = 1970 + (now() / 31_556_952) as i32 + 1;
    while days_from_civil(y, 1, 1) * 86_400 > now() {
        y -= 1;
    }
    if now() < days_from_civil(y, 12, 1) * 86_400 { y - 1 } else { y }
}

/// Days since 1970-01-01 (Howard Hinnant's algorithm).
fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = m as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

const CRATE_TEMPLATE: &str = r#"[package]
name = "y{YEAR}"
version = "0.1.0"
edition.workspace = true

[dependencies]
aoc.workspace = true
itertools.workspace = true
pathfinding.workspace = true
regex.workspace = true
"#;

const DAY_TEMPLATE: &str = r#"#![allow(unused)]
use aoc::prelude::*;

aoc::main!();

fn part_one(input: &str) -> Option<u64> {
    None
}

fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&aoc::example!()), None);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(&aoc::example!()), None);
    }
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        // 2026-12-01T05:00:00Z
        assert_eq!(unlock_time(2026, 1), 1_796_101_200);
    }

    #[test]
    fn example_extraction() {
        let html = "<p>x</p><pre><code>a &lt; b\n<em>42</em>\n</code></pre><pre><code>no</code></pre>";
        assert_eq!(first_code_block(html).unwrap(), "a < b\n42\n");
    }
}
