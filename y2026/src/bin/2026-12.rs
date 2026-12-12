use aoc_shared::{Dijkstra, FlatVec2D, HeapState, Neighbor, pad_to_flat2d, read_input_to_string};
use std::{
    collections::{HashMap, VecDeque},
    io,
};

type Point = (usize, usize);
type Output = Vec<(char, (FlatVec2D<char>, Vec<(Point, Vec<(Point, usize)>)>))>;
const PADDING: char = '\0';
const PADDING_B: u8 = b'\0';

fn find_exit(start: Point, floorplan: &FlatVec2D<u8>) -> Vec<(Point, usize)> {
    let mut ret = vec![];
    let mut visited = FlatVec2D::new(floorplan.1, floorplan.2);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some(((x, y), cost)) = queue.pop_front() {
        if visited[(x, y)] {
            continue;
        }
        if (x, y) != start && (x == 1 || x == floorplan.1 - 2 || y == 1 || y == floorplan.2 - 2) {
            ret.push(((x, y), cost));
        } else {
            visited[(x, y)] = true;
            floorplan
                .get_neigh_card_iter((x, y))
                .filter(|Neighbor(chr, _, _)| **chr == b'.')
                .for_each(|Neighbor(_, x, y)| {
                    queue.push_back(((x, y), cost + 1));
                });
        }
    }
    ret
}

fn parse_input(input: &str) -> Output {
    // ffs
    input
        .trim()
        .split("\n\n\n")
        .map(|room| {
            let [room, expand, mundane] = room.split("\n\n").collect::<Vec<_>>()[..] else {
                panic!("invalid input");
            };
            let roomcode = &room.strip_prefix("Room \"").unwrap()[..1];
            let expand = pad_to_flat2d(expand.as_bytes(), PADDING);

            // compress floorplans to entries and exits
            // we pad even though we don't need to because it makes the coords line up.
            let floorplan = pad_to_flat2d(mundane.as_bytes(), PADDING_B);
            let mut compressed = vec![];
            for x in floorplan.pad_xrange() {
                for y in [1, floorplan.2 - 2] {
                    let xy = (x, y);
                    if floorplan[xy] == b'.' {
                        compressed.push((xy, find_exit(xy, &floorplan)));
                    }
                }
            }
            for y in floorplan.pad_yrange() {
                for x in [1, floorplan.1 - 2] {
                    let xy = (x, y);
                    if floorplan[xy] == b'.' {
                        compressed.push((xy, find_exit(xy, &floorplan)));
                    }
                }
            }

            (roomcode.chars().next().unwrap(), (expand, compressed))
        })
        .collect()
}

fn part1_sol(input: &Output) -> usize {
    let len = input[0].1.0.1;
    // can only enter or exit at halfway points. (4 per room)
    let [top, bottom, left, right] = [
        (len / 2, 1),
        (len / 2, len - 2),
        (1, len / 2),
        (len - 2, len / 2),
    ];
    // note we're going off by one here...
    let exit_pos = [
        (len / 2, 0),
        (len / 2, len - 1),
        (0, len / 2),
        (len - 1, len / 2),
    ];
    // take compressed map and make initial path map.
    let mut distmap: HashMap<(char, Point, Point), usize> = input
        .iter()
        .flat_map(|(room, (_, dist))| {
            dist.iter().flat_map(|(entry, exits)| {
                exits
                    .iter()
                    .map(|(exit, cost)| ((*room, *entry, *exit), *cost))
            })
        })
        .collect();
    // by simply recreating the dist path map in a loop, we serve the "recursive expansion" property.
    for _ in 0..9 {
        let mut next_distmap = HashMap::new();
        input.iter().for_each(|(roomid, (grid, _))| {
            // double up. the second tuple is the "entrypoint" for the map
            [(top, top), (bottom, bottom), (left, left), (right, right)]
                .iter()
                .for_each(|(xy, entrypoint)| {
                    // dijkstra
                    let mut dij = Dijkstra::new();
                    dij.push((*xy, *entrypoint), 0usize);
                    // get shortest path from start for every point reachable.
                    while let Some(HeapState {
                        key: ((x, y), entry),
                        cost,
                    }) = dij.pop()
                    {
                        let curr = grid[(x, y)];
                        if curr == PADDING {
                            continue;
                        }

                        [
                            ((x, y - 1), top, bottom),
                            ((x, y + 1), bottom, top),
                            ((x - 1, y), left, right),
                            ((x + 1, y), right, left),
                        ]
                        .into_iter()
                        .for_each(|(nxy, exit, next_entry)| {
                            if let Some(dist) = distmap.get(&(curr, entry, exit)) {
                                dij.push((nxy, next_entry), dist + 1 + cost);
                            }
                        });
                    }
                    let (_, dists) = dij.into_inner();
                    exit_pos
                        .iter()
                        .zip([(bottom, top), (top, bottom), (right, left), (left, right)])
                        .for_each(|(xy, (ent2, exit))| {
                            if let Some(dist) = dists.get(&(*xy, ent2)) {
                                next_distmap.insert((*roomid, *entrypoint, exit), *dist - 1);
                            }
                        });
                });
        });
        std::mem::swap(&mut next_distmap, &mut distmap);
    }
    distmap[&('T', left, right)]
}

fn main() -> io::Result<()> {
    let input = read_input_to_string()?;
    let parsed_input = parse_input(&input);
    let part1 = part1_sol(&parsed_input);
    println!("Part1: {part1}");
    Ok(())
}
