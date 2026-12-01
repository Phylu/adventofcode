#![allow(unused)]
use aoc::prelude::*;

aoc::main!();

fn part_one(input: &str) -> Option<i64> {
    let nums: Vec<i64> = input.lines().map(|l| l.parse().unwrap()).collect();
    let mut counts: Vec<(i64, usize)> = nums.iter().copied().counts().into_iter().collect();
    counts.sort_by_key(|&(n, c)| (std::cmp::Reverse(c), n));
    return Some(counts[0].0 * counts[1].0 * counts[2].0);
}

fn part_two(input: &str) -> Option<i64> {
    let nums: Vec<i64> = input.lines().map(|l| l.parse().unwrap()).collect();
    let mut counts: Vec<(i64, usize)> = nums.iter().copied().counts().into_iter().collect();
    counts.sort_by_key(|&(n, c)| (c, n));
    return Some(counts[0].0 * counts[1].0 * counts[2].0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&aoc::example!()), Some(186276));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(&aoc::example!()), Some(193050));
    }
}
