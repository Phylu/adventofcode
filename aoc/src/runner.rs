use std::fmt::Display;
use std::path::PathBuf;
use std::time::Instant;

fn year_of(pkg: &str) -> &str {
    pkg.strip_prefix('y').unwrap_or(pkg)
}

fn data_path(manifest_dir: &str, kind: &str, pkg: &str, file: &str) -> PathBuf {
    PathBuf::from(manifest_dir)
        .join("..")
        .join(kind)
        .join(year_of(pkg))
        .join(file)
}

fn read(path: PathBuf, hint: &str) -> String {
    match std::fs::read_to_string(&path) {
        // Strip only the trailing newline; leading/inner whitespace can be significant.
        Ok(s) => s.trim_end_matches(['\n', '\r']).to_string(),
        Err(_) => panic!("{} not found. {hint}", path.display()),
    }
}

pub fn read_input(manifest_dir: &str, pkg: &str, day: &str) -> String {
    let hint = format!("Run: cargo aoc download {} -y {}", day, year_of(pkg));
    read(data_path(manifest_dir, "inputs", pkg, &format!("{day}.txt")), &hint)
}

pub fn read_example(manifest_dir: &str, pkg: &str, day: &str, n: Option<u32>) -> String {
    let file = match n {
        None => format!("{day}.txt"),
        Some(n) => format!("{day}-{n}.txt"),
    };
    let hint = "Download it with `cargo aoc download` or paste it from the puzzle page.";
    read(data_path(manifest_dir, "examples", pkg, &file), hint)
}

pub fn run<T: Display>(part: u8, f: impl Fn(&str) -> Option<T>, input: &str) {
    let start = Instant::now();
    let result = f(input);
    let elapsed = start.elapsed();
    match result {
        Some(answer) => println!("Part {part}: {answer}  ({elapsed:.2?})"),
        None => println!("Part {part}: -"),
    }
}
