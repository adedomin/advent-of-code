use std::io;

use aoc_shared::read_input;

// fish are only [0, 8]
fn parse(input: Vec<u8>) -> Vec<u8> {
    let mut fish = vec![];
    input.iter().for_each(|&digit| match digit {
        b'0'..=b'8' => {
            fish.push(digit - b'0');
        }
        b',' | b'\n' => (),
        _ => panic!("invalid input."),
    });
    fish
}

const PART_1_CNT: u32 = 80;
const PART_2_CNT: u32 = 256;

type Int = u64;

fn rotate_cnt(fishcnt: &mut [Int], cnt: u32) -> Int {
    for _ in 0..cnt {
        // fish timer 0 -> spwan more 6 fish.
        fishcnt[7] += fishcnt[0];
        // 7 gets moved to 6 here.
        // Remaining 0 become 8.
        fishcnt.rotate_left(1);
    }
    fishcnt.iter().sum()
}

fn solve(fish: Vec<u8>) -> (Int, Int) {
    let mut fishcnt = [0; 9];
    fish.iter().for_each(|&f| {
        fishcnt[f as usize] += 1;
    });

    let part1 = rotate_cnt(&mut fishcnt, PART_1_CNT);
    let part2 = rotate_cnt(&mut fishcnt, PART_2_CNT - PART_1_CNT);
    (part1, part2)
}

pub fn main() -> io::Result<()> {
    let input = read_input()?;
    let fish = parse(input);
    let (p1, p2) = solve(fish);
    println!("Part1 {}, Part2 {}", p1, p2);
    Ok(())
}
