use std::io;

use aoc_shared::{flat_coord, parse_to_flat2d, read_input, FlatVec2D, Neighbor};
use bitvec::{bitvec, vec::BitVec};

type Octopi = FlatVec2D<u8>;

fn parse(input: Vec<u8>) -> Octopi {
    let mut octopi = parse_to_flat2d(&input);
    octopi.0.iter_mut().for_each(|c| {
        *c -= b'0';
        assert!(
            *c < 10u8,
            "octopus is greater than 10, must be between 0 - 9: {c}"
        );
    });
    octopi
}

fn irridate_neighbors(octopi: &mut Octopi, flashset: &mut BitVec, x: usize, y: usize) {
    let mut stack = vec![(x, y)];
    let width = octopi.1;

    while let Some((x, y)) = stack.pop() {
        let octopus = &mut octopi[(x, y)];
        if flashset[flat_coord(x, y, width)] {
            continue;
        }

        *octopus += 1;
        if *octopus == 10 {
            *octopus = 0;
            flashset.set(flat_coord(x, y, width), true);
            octopi
                .get_neigh_iter((x, y))
                .for_each(|Neighbor(_, x, y)| stack.push((x, y)));
        }
    }
}

fn solve(mut octopi: Octopi) -> (usize, usize) {
    let mut synced = None;
    let mut flashes = 0usize;

    let w = octopi.1;
    let h = octopi.2;
    let mut flashset = bitvec![0u8; w * h];

    for run in 1usize.. {
        for y in octopi.yrange() {
            for x in octopi.xrange() {
                let octopus = &mut octopi[(x, y)];
                if *octopus == 9 {
                    irridate_neighbors(&mut octopi, &mut flashset, x, y);
                } else if !flashset[flat_coord(x, y, w)] {
                    *octopus += 1;
                }
            }
        }

        // count flashes and clear flash bitmap
        let total_flash = flashset.count_ones();
        flashset.fill(false);

        if run <= 100 {
            flashes += total_flash;
        }
        if synced.is_none() && total_flash == flashset.len() {
            synced = Some(run);
        }
        if run >= 100 && synced.is_some() {
            break;
        }
    }
    (flashes, synced.expect("to be synced."))
}

pub fn main() -> io::Result<()> {
    let input = read_input()?;
    let parsed = parse(input);
    let (p1, p2) = solve(parsed);
    println!("Part1 {}, Part2 {}", p1, p2);
    Ok(())
}
