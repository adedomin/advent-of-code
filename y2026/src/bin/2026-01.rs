use aoc_shared::read_input_to_string;
use std::{collections::HashMap, io};

type Int = i32;
type Output = Vec<Int>;

fn parse_input(input: &str) -> Output {
    input
        .split_ascii_whitespace()
        .flat_map(|line| line.parse().ok())
        .collect()
}

fn part1_2_sol(input: &Output) -> (Int, Int) {
    let mut hist = HashMap::new();
    input.iter().for_each(|id| {
        hist.entry(*id).and_modify(|e| *e += 1).or_insert(1);
    });
    let mut hist = hist.into_iter().collect::<Vec<(i32, i32)>>();
    hist.sort_unstable_by_key(|(_, cnt)| *cnt);
    let hlen = hist.len();
    assert!(hlen >= 3, "too few IDs");
    let p1 = hist[hlen - 3..hlen].iter().map(|(id, _)| id).product();
    let p2 = hist[0..3].iter().map(|(id, _)| id).product();
    (p1, p2)
}

fn main() -> io::Result<()> {
    let input = read_input_to_string()?;
    let parsed_input = parse_input(&input);
    let (part1, part2) = part1_2_sol(&parsed_input);
    println!("Part1: {part1}, Part2: {part2}");
    Ok(())
}
