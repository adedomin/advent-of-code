use aoc_shared::read_input_to_string;
use std::io;

const ROYGBV: &[u8] = b"roygbv";

fn to_idx(to: u8) -> usize {
    match to {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("Invalid waypoint."),
    }
}

fn cost(from: usize, to: u8) -> usize {
    let start = from % ROYGBV.len();
    let end = to_idx(to);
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
    input.sort_unstable_by(|&t1, &t2| {
        // Put r in front, rest in reverse order.
        // Our starting point is always r (0),
        // so it's the optimal waypoints to traverse through first.
        // v is the next optimal to traverse to from r (cost 5 -> 6 for every v)
        // and so on, in reverse. v -> b, b -> g, ...etc.
        let t1 = to_idx(t1);
        let t2 = to_idx(t2);
        let t1 = if t1 == 0 { ROYGBV.len() } else { t1 };
        let t2 = if t2 == 0 { ROYGBV.len() } else { t2 };
        // reverse
        t2.cmp(&t1)
    });
    part1_sol(&input)
}

fn main() -> io::Result<()> {
    let input = read_input_to_string()?.trim().bytes().collect::<Vec<u8>>();
    assert!(input.iter().all(|byte| ROYGBV.contains(byte)));
    let part1 = part1_sol(&input);
    let part2 = part2_sol(input);
    println!("Part1: {part1}, Part2: {part2}");
    Ok(())
}
