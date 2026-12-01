/// All integers in `s`, including negative ones.
///
/// A `-` counts as a sign only if it is directly followed by a digit and not
/// preceded by an alphanumeric char, so `x=-3` → `[-3]`, but `3-5` → `[3, 5]`
/// and `a-1` → `[1]`.
pub fn ints(s: &str) -> Vec<i64> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let neg = b[i] == b'-'
            && b.get(i + 1).is_some_and(u8::is_ascii_digit)
            && (i == 0 || !b[i - 1].is_ascii_alphanumeric());
        if neg || b[i].is_ascii_digit() {
            let start = i;
            i += 1;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            out.push(s[start..i].parse().expect("integer overflow"));
        } else {
            i += 1;
        }
    }
    out
}

/// All unsigned integers in `s`; every `-` is treated as a separator.
pub fn uints(s: &str) -> Vec<u64> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter(|t| !t.is_empty())
        .map(|t| t.parse().expect("integer overflow"))
        .collect()
}

/// Single decimal digits of `s` (non-digits are skipped).
pub fn digits(s: &str) -> Vec<u32> {
    s.chars().filter_map(|c| c.to_digit(10)).collect()
}

/// Blocks separated by blank lines (tolerates `\r\n`).
pub fn paragraphs(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut pos = 0;
    let mut prev_blank = false;
    let mut block_end = 0;
    for line in s.split_inclusive('\n') {
        let blank = line.trim().is_empty();
        if blank && !prev_blank {
            block_end = pos;
        }
        if !blank && prev_blank {
            let block = s[start..block_end].trim_end_matches(['\n', '\r']);
            if !block.is_empty() {
                out.push(block);
            }
            start = pos;
        }
        prev_blank = blank;
        pos += line.len();
    }
    let end = if prev_blank { block_end } else { s.len() };
    let block = s[start..end].trim_end_matches(['\n', '\r']);
    if !block.is_empty() {
        out.push(block);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints_handles_signs_and_ranges() {
        assert_eq!(ints("p=0,4 v=3,-3"), vec![0, 4, 3, -3]);
        assert_eq!(ints("3-5,10-12"), vec![3, 5, 10, 12]);
        assert_eq!(ints("-7 at start, x--2"), vec![-7, -2]);
        assert_eq!(ints("Game 12: abc-1"), vec![12, 1]);
        assert_eq!(ints("no numbers"), Vec::<i64>::new());
    }

    #[test]
    fn uints_ignores_minus() {
        assert_eq!(uints("x=-3, 10-12"), vec![3, 10, 12]);
    }

    #[test]
    fn paragraphs_split_on_blank_lines() {
        assert_eq!(paragraphs("a\nb\n\nc\n"), vec!["a\nb", "c"]);
        assert_eq!(paragraphs("a\r\n\r\nb"), vec!["a", "b"]);
        assert_eq!(paragraphs("a\n\n\n\nb\n\n"), vec!["a", "b"]);
    }
}
