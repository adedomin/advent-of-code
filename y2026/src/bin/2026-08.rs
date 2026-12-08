use aoc_shared::read_input_to_string;
use std::io;

#[derive(Clone)]
struct Input<'a> {
    seed: &'a str,
    off: usize,
    len: usize,
}

fn parse_input<'a>(input: &'a str) -> Input<'a> {
    let [seed, off, len]: [&str; 3] = input
        .lines()
        .flat_map(|line| {
            (!line.is_empty()).then(|| line.split_once(": ").expect("not delimited correctly").1)
        })
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    Input {
        seed,
        off: off.parse::<usize>().unwrap() - 1, // zero index
        len: len.parse().unwrap(),
    }
}

fn triangle_root(len: usize) -> usize {
    ((len * 8 + 1).isqrt() - 1) / 2
}

fn triangle(len: usize) -> usize {
    (len * (len + 1)) / 2
}

fn part1_sol(Input { seed, off, len }: Input, p2: usize) -> String {
    (off + p2..off + p2 + len)
        .map(|mut i| {
            while seed.len() - 1 < i {
                i -= seed.len(); // not a part of the pattern.
                let triroot = triangle_root(i);
                i = 2 * triroot - (i - triangle(triroot));
            }
            &seed[i..i + 1]
        })
        .collect::<String>()
}

// fn part2_sol(input: &Output) -> Int {}

fn main() -> io::Result<()> {
    let input = read_input_to_string()?;
    let parsed_input = parse_input(&input);
    let part1 = part1_sol(parsed_input.clone(), 0);
    let part2 = part1_sol(parsed_input, 100_000_000_000_000);
    println!("Part1: {part1}");
    println!("Part2: {part2}");
    Ok(())
}
