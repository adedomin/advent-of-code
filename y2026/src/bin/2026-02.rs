use aoc_shared::read_input_to_string;
use std::io;

const ROYGBV: &[u8] = b"roygbv";

fn cost_fn(from: usize, to: u8) -> usize {
    let start = from % ROYGBV.len();
    ROYGBV
        .iter()
        .cycle()
        .skip(start + 1)
        .position(|&wd| wd == to)
        .unwrap()
        + 1
}

fn part1_sol(input: &str) -> usize {
    input
        .bytes()
        .fold(0, |cur_pos, waypoint| cur_pos + cost_fn(cur_pos, waypoint))
}

fn part2_sol(input: &str) -> usize {
    let mut input = input.bytes().collect::<Vec<u8>>();
    let mut cur_pos = 0;
    while !input.is_empty() {
        let (pos, max_cost) = input
            .iter()
            .enumerate()
            .max_by_key(|(_, to)| cost_fn(cur_pos, **to))
            .unwrap();
        cur_pos += cost_fn(cur_pos, *max_cost);
        input.swap_remove(pos);
    }
    cur_pos
}

fn main() -> io::Result<()> {
    let input = read_input_to_string()?;
    let input = input.trim();
    assert!(input.bytes().all(|byte| ROYGBV.contains(&byte)));
    let part1 = part1_sol(input);
    let part2 = part2_sol(input);
    println!("Part1: {part1}, Part2: {part2}");
    Ok(())
}
