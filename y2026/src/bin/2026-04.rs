use aoc_shared::read_input_to_string;
use std::io;

type Int = usize;

const VALID: &[u8] = b"roygbv?";

fn get_shortest_intel(barcode: &str) -> Int {
    'out: for i in 1..barcode.len() {
        let mut barcode = barcode;
        while let Some((pat, rest)) = barcode.split_at_checked(i) {
            barcode = rest;
            if !pat
                .bytes()
                .cycle()
                .zip(barcode.bytes())
                .all(|(c, b)| c == b || c == b'?' || b == b'?')
            {
                continue 'out;
            }
        }
        return i;
    }
    barcode.len()
}

fn part1_sol(input: &[&str]) -> Int {
    input.iter().map(|b| get_shortest_intel(b)).sum()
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
