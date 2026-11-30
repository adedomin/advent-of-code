use std::io;

use aoc_shared::{flat_coord, pad_to_flat2d, read_input, FlatVec2D};
use bitvec::{bitvec, vec::BitVec};

const BORDER: u8 = 255;

fn parse(input: Vec<u8>) -> Octopi {
    let mut octopi = pad_to_flat2d(&input, BORDER);
    octopi.0.iter_mut().for_each(|c| {
        if *c == BORDER {
            return;
        }
        *c -= b'0';
        assert!(
            *c < 10u8,
            "octopus is greater than 10, must be between 0 - 9: {c}"
        );
    });
    Octopi(octopi)
}

struct Octopi(FlatVec2D<u8>);

fn irridate_neighbors(
    octopi: &mut Octopi,
    flashset: &mut BitVec,
    width: usize,
    x: usize,
    y: usize,
) {
    let mut stack = vec![(x, y)];

    while let Some((x, y)) = stack.pop() {
        let octopus = &mut octopi.0[(x, y)];
        if *octopus == BORDER || flashset[flat_coord(x - 1, y - 1, width)] {
            continue;
        }

        *octopus += 1;
        if *octopus == 10 {
            *octopus = 0;
            flashset.set(flat_coord(x - 1, y - 1, width), true);
            stack.push((x, y - 1)); // north
            stack.push((x + 1, y - 1)); // north-east
            stack.push((x + 1, y)); // east
            stack.push((x + 1, y + 1)); // south-east
            stack.push((x, y + 1)); // south
            stack.push((x - 1, y + 1)); // south-west
            stack.push((x - 1, y)); // west
            stack.push((x - 1, y - 1)); // north-west
        }
    }
}

fn solve(mut octopi: Octopi) -> (usize, usize) {
    let mut synced = None;
    let mut flashes = 0usize;

    let w = octopi.0 .1 - 2;
    let h = octopi.0 .2 - 2;
    let mut flashset = bitvec![0u8; w * h];

    for run in 1usize.. {
        for y in octopi.0.pad_yrange() {
            for x in octopi.0.pad_xrange() {
                let octopus = &mut octopi.0[(x, y)];
                if *octopus == 9 {
                    irridate_neighbors(&mut octopi, &mut flashset, w, x, y);
                } else if !flashset[flat_coord(x - 1, y - 1, w)] {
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
