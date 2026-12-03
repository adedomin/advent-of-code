use aoc_shared::{
    FlatVec2D, parse_to_flat2d, read_input,
    rot::{rot_180, rot_right},
};
use std::io;

const TREE: u8 = b'#';

type Output = FlatVec2D<u8>;

fn manhattan_slope(lhs: (usize, usize), rhs: (usize, usize)) -> (isize, isize) {
    (
        rhs.0 as isize - lhs.0 as isize,
        rhs.1 as isize - lhs.1 as isize,
    )
}

fn solve(map: &Output, part2: bool) -> usize {
    let xlen = map.1;
    map.xyrange()
        .filter(|&(x, y)| map[(x, y)] == TREE)
        .flat_map(|(x, y)| {
            // in part1, we only scan straight lines.
            let ylen = if part2 { map.2 } else { y + 1 };
            // square to the right of the node, descending down.
            (y..ylen).flat_map(move |ny| {
                (x + 1..xlen).filter_map(move |nx| {
                    (map[(nx, ny)] == TREE).then_some(((nx, ny), manhattan_slope((x, y), (nx, ny))))
                })
            })
        })
        .filter_map(move |((nx, ny), slope)| {
            // now check that 2 other corners exist.
            [rot_right(slope), rot_180(slope)]
                .iter()
                .scan((nx as isize, ny as isize), |(x, y), (sx, sy)| {
                    *x += sx;
                    *y += sy;
                    Some((*x, *y))
                })
                .all(|xy| map.get_isize(xy).is_some_and(|&cell| cell == TREE))
                .then_some(())
        })
        .count()
}

fn main() -> io::Result<()> {
    let input = read_input()?;
    let parsed_input = parse_to_flat2d(&input);
    let part1 = solve(&parsed_input, false);
    let part2 = solve(&parsed_input, true);
    println!("Part1: {part1}, Part2: {part2}");
    Ok(())
}
