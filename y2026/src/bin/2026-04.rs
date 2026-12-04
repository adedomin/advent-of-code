use aoc_shared::read_input_to_string;
use std::{io, iter::successors};

type Int = usize;

const VALID: &[u8] = b"roygbv?";

fn get_shortest(barcode: &str) -> Int {
    (1..barcode.len())
        .find(|&i| {
            successors(barcode.split_at_checked(i), move |(_, rest)| {
                rest.split_at_checked(i)
            })
            .all(|(pat, _)| {
                pat.bytes()
                    .cycle()
                    .zip(barcode.bytes())
                    .all(|(c, b)| c == b || c == b'?' || b == b'?')
            })
        })
        .unwrap_or(barcode.len())
}

fn part1_sol(barcodes: &[&str]) -> Int {
    barcodes.iter().map(|b| get_shortest(b)).sum()
}

fn main() -> io::Result<()> {
    let input = read_input_to_string()?;
    let p1 = input.split_ascii_whitespace().collect::<Vec<&str>>();
    let p2 = input.split_ascii_whitespace().collect::<String>();
    assert!(p2.bytes().all(|b| VALID.contains(&b)), "invalid input");
    let part1 = part1_sol(&p1);
    let part2 = part1_sol(&[&p2]);
    println!("Part1: {part1}, Part2: {part2}");
    Ok(())
}
