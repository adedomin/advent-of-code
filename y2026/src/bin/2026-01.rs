use aoc_shared::read_input_to_string;
use std::io;

type Int = i32;
type Output = Vec<Int>;

fn parse_input(input: &str) -> Output {
    input
        .split_ascii_whitespace()
        .map(|line| line.parse().expect("valid number"))
        .collect()
}

fn part1_2_sol(mut input: Output) -> (Int, Int) {
    input.sort_unstable();
    let mut hist = input
        .chunk_by(|a, b| a == b)
        .map(|chunks| (chunks[0], chunks.len()))
        .collect::<Vec<_>>();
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
    let (part1, part2) = part1_2_sol(parsed_input);
    println!("Part1: {part1}, Part2: {part2}");
    Ok(())
}
