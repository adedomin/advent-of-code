use aoc_shared::{Dijkstra, FlatVec2D, HeapState, parse_to_flat2d, read_input_to_string};
use std::{collections::VecDeque, fmt::Debug, io};

#[derive(Default, Copy, Clone, PartialEq, Eq)]
enum X {
    Path,
    #[default]
    Wall,
    Bot,
    Shelter,
}

impl Debug for X {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Path => write!(f, "."),
            Self::Wall => write!(f, "#"),
            Self::Bot => write!(f, "@"),
            Self::Shelter => write!(f, "S"),
        }
    }
}

use X::*;

impl From<u8> for X {
    fn from(value: u8) -> Self {
        match value {
            b'.' => X::Path,
            b'@' => X::Bot,
            b'S' => X::Shelter,
            _ => X::Wall,
        }
    }
}

type Output = FlatVec2D<X>;
type Key = Vec<(usize, usize)>;

fn find_nodes(a: &Output, node: X) -> Key {
    let mut bots = vec![];
    for y in a.yrange() {
        for x in a.xrange() {
            if a[(x, y)] == node {
                bots.push((x, y));
            }
        }
    }
    bots
}

fn est_cost(bots: &[(usize, usize)], ecost: &FlatVec2D<usize>) -> usize {
    bots.iter().map(|&xy| ecost[xy]).max().unwrap()
}

fn get_est_cost_map(map: &Output) -> FlatVec2D<usize> {
    let mut out = FlatVec2D::new(map.1, map.2);
    out.0.fill(usize::MAX);
    find_nodes(map, Shelter).into_iter().for_each(|(x, y)| {
        let mut queue = VecDeque::from([((x, y), 0)]);
        while let Some(((x, y), cost)) = queue.pop_front() {
            if out[(x, y)] != usize::MAX || matches!(map[(x, y)], Wall) {
                continue;
            }
            out[(x, y)] = cost;
            queue.extend(
                [(x, y - 1), (x + 1, y), (x, y + 1), (x - 1, y)]
                    .map(|xy| (xy, cost + 1))
                    .iter(),
            );
        }
    });
    out
}

fn solve(map: &[Output]) -> (usize, usize) {
    map.iter()
        .map(|maze| {
            let bots = find_nodes(maze, Bot);
            let mut dij = Dijkstra::new();
            let ecost_map = get_est_cost_map(maze);
            let ecost = est_cost(&bots, &ecost_map);
            let p1 = bots.iter().map(|&xy| ecost_map[xy]).sum::<usize>();
            dij.push((bots, 0), ecost);
            while let Some(HeapState {
                key: (key, realcost),
                cost: _,
            }) = dij.pop()
            {
                if key.iter().all(|&xy| matches!(maze[xy], Shelter)) {
                    return (p1, realcost);
                }

                [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().for_each(
                    |(dx, dy): (isize, isize)| {
                        let nextkey = key
                            .clone()
                            .into_iter()
                            .map(|(x, y)| {
                                let nx = (x as isize + dx) as usize;
                                let ny = (y as isize + dy) as usize;
                                if matches!(maze[(nx, ny)], Wall) {
                                    (x, y)
                                } else {
                                    (nx, ny)
                                }
                            })
                            .collect::<Vec<_>>();
                        let nextecost = est_cost(&nextkey, &ecost_map);
                        dij.push((nextkey, realcost + 1), nextecost + realcost + 1);
                    },
                );
            }
            panic!("no sln!");
        })
        .fold((1, 1), |(p1, p2), (p1p, p2p)| (p1 * p1p, p2 * p2p))
}

fn main() -> io::Result<()> {
    let input = read_input_to_string()?;
    let inputs = input
        .trim()
        .split("\n\n")
        .map(|maze| parse_to_flat2d(maze.as_bytes()))
        .collect::<Vec<_>>();
    let (part1, part2) = solve(&inputs);
    println!("Part1: {part1}, Part2: {part2}");
    Ok(())
}
