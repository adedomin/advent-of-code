use aoc_shared::{Dijkstra, FlatVec2D, HeapState, Neighbor, pad_to_flat2d, read_input_to_string};
use std::{
    collections::{HashMap, VecDeque},
    io,
};

type Point = (usize, usize);

struct ExitDist {
    entry: Point,
    exits: Vec<(Point, usize)>,
}

struct Output {
    room_id: char,
    expand: FlatVec2D<char>,
    exit_dists: [ExitDist; 4],
}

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
    assert!(
        ret.len() < 4,
        "Only a maximum of three exits should be reachable!"
    );
    ret
}

fn gen_entrances(len: usize) -> [Point; 4] {
    [
        (len / 2, 1),
        (len / 2, len - 2),
        (1, len / 2),
        (len - 2, len / 2),
    ]
}

fn parse_input(input: &str) -> Vec<Output> {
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
            assert_eq!(floorplan.1, floorplan.2, "rooms must be square!");
            let exit_dists = gen_entrances(floorplan.1).map(|xy| {
                assert_eq!(
                    floorplan[xy], b'.',
                    "Entrances MUST BE on EXACT (len / 2) midpoint on each side"
                );
                ExitDist {
                    entry: xy,
                    exits: find_exit(xy, &floorplan),
                }
            });

            Output {
                room_id: roomcode.chars().next().unwrap(),
                expand,
                exit_dists,
            }
        })
        .collect()
}

fn part1_sol(input: &[Output]) -> usize {
    // all the rooms should be the same size and they are square shaped.
    let len = input[0].expand.1;
    // can only enter or exit at halfway points. (4 per room)
    let [top, bottom, left, right] = gen_entrances(len);
    // NOTE: we're going off by one with these coordinates because exiting is a part of the distance.
    let exit_pos = [
        (top.0, 0),
        (bottom.0, len - 1),
        (0, left.1),
        (len - 1, right.1),
    ];
    // take compressed map and make initial path map.
    let mut distmap: HashMap<(char, Point, Point), usize> = input
        .iter()
        .flat_map(
            |Output {
                 room_id,
                 exit_dists,
                 ..
             }| {
                exit_dists.iter().flat_map(|ExitDist { entry, exits }| {
                    exits
                        .iter()
                        .map(|(exit, cost)| ((*room_id, *entry, *exit), *cost))
                })
            },
        )
        .collect();
    // by simply recreating the dist path map in a loop, we serve the "recursive expansion" property.
    for _ in 0..9 {
        let mut next_distmap = HashMap::new();
        input.iter().for_each(
            |Output {
                 room_id, expand, ..
             }| {
                // The second element in the tuple is the starting "direction" entering into this map.
                // This is effectively the starting position times 2.
                [(top, top), (bottom, bottom), (left, left), (right, right)]
                    .iter()
                    .for_each(|(xy, entrypoint)| {
                        // Dijkstra's. NOTE: This is a "weighted" graph so BFS is not sufficient.
                        let mut dij = Dijkstra::new();
                        dij.push((*xy, *entrypoint), 0usize);
                        // We get the distance from start to ALL nodes, even though we only need the cardinal exits.
                        while let Some(HeapState {
                            key: ((x, y), entry),
                            cost,
                        }) = dij.pop()
                        {
                            let curr = expand[(x, y)];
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
                        // Consume the distance map, needed to build next iteration.
                        let (_, dists) = dij.into_inner();
                        exit_pos
                            .iter()
                            .zip([(bottom, top), (top, bottom), (right, left), (left, right)])
                            .for_each(|(xy, (ent2, exit))| {
                                if let Some(dist) = dists.get(&(*xy, ent2)) {
                                    next_distmap.insert((*room_id, *entrypoint, exit), *dist - 1);
                                }
                            });
                    });
            },
        );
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
