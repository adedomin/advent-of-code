use aoc_shared::{FlatVec2D, parse_to_flat2d, read_input, rot::rot_right};
use std::io;

#[derive(Default, Copy, Clone, PartialEq, Eq)]
enum X {
    #[default]
    Dot,
    Tree,
}

impl From<u8> for X {
    fn from(value: u8) -> Self {
        match value {
            b'#' => Self::Tree,
            _ => Self::Dot,
        }
    }
}

type Output = FlatVec2D<X>;
type Solved = i64;

fn manhattan_slope(lhs: (usize, usize), rhs: (usize, usize)) -> (isize, isize) {
    (
        rhs.0 as isize - lhs.0 as isize,
        rhs.1 as isize - lhs.1 as isize,
    )
}

fn solve(map: &Output, part2: bool) -> Solved {
    let xlen = map.1;
    map.xyrange()
        .filter(|&(x, y)| matches!(map[(x, y)], X::Tree))
        .flat_map(|(x, y)| {
            // in part1, we only scan straight lines.
            let ylen = if part2 { map.2 } else { y + 1 };
            // square to the right of the node, descending down.
            (y..ylen)
                .flat_map(move |y| (x + 1..xlen).map(move |x| (x, y)))
                .filter(|&(x, y)| matches!(map[(x, y)], X::Tree))
                .map(move |(nx, ny)| {
                    let (mut sx, mut sy) = manhattan_slope((x, y), (nx, ny));
                    let (mut x, mut y) = (x as isize + sx, y as isize + sy);
                    (sx, sy) = rot_right((sx, sy));
                    // check rest
                    Solved::from((0..3).all(move |_| {
                        (x, y) = (x + sx, y + sy);
                        let Some(cell) = map.get_isize((x, y)) else {
                            return false;
                        };
                        (sx, sy) = rot_right((sx, sy));
                        matches!(cell, X::Tree)
                    }))
                })
        })
        .sum()
}

fn main() -> io::Result<()> {
    let input = read_input()?;
    let parsed_input = parse_to_flat2d(&input);
    let part1 = solve(&parsed_input, false);
    let part2 = solve(&parsed_input, true);
    println!("Part1: {part1}, Part2: {part2}");
    Ok(())
}
