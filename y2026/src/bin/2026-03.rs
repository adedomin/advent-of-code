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

fn solve(map: &Output) -> (i32, i32) {
    let xlen = map.1;
    let ylen = map.2;
    map.xyrange()
        .filter(|&(x, y)| map[(x, y)] == TREE)
        .flat_map(|(x, y)| {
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
                .then_some(if slope.1 == 0 { 1 } else { 0 })
        })
        .fold((0, 0), |(p1, p2), not_skew| (p1 + not_skew, p2 + 1))
}

fn main() -> io::Result<()> {
    let input = read_input()?;
    let parsed_input = parse_to_flat2d(&input);
    let (part1, part2) = solve(&parsed_input);
    println!("Part1: {part1}, Part2: {part2}");
    Ok(())
}
