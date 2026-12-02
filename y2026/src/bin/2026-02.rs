use aoc_shared::read_input_to_string;
use std::io;

const ROYGBV: &[u8] = b"roygbv";

fn cost(from: usize, to: u8) -> usize {
    let start = from % ROYGBV.len();
    let end = match to {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("Invalid waypoint."),
    };
    if start < end {
        end - start
    } else {
        ROYGBV.len() - (start - end)
    }
}

fn part1_sol(input: &[u8]) -> usize {
    input.iter().fold(0, |pos, &way| pos + cost(pos, way))
}

fn part2_sol(mut input: Vec<u8>) -> usize {
    let mut pos = 0;
    while !input.is_empty() {
        let (idx, max_way) = input
            .iter()
            .enumerate()
            .max_by_key(|(_, to)| cost(pos, **to))
            .unwrap();
        pos += cost(pos, *max_way);
        input.swap_remove(idx);
    }
    pos
}

fn main() -> io::Result<()> {
    let input = read_input_to_string()?.trim().bytes().collect::<Vec<u8>>();
    assert!(input.iter().all(|byte| ROYGBV.contains(byte)));
    let part1 = part1_sol(&input);
    let part2 = part2_sol(input);
    println!("Part1: {part1}, Part2: {part2}");
    Ok(())
}
