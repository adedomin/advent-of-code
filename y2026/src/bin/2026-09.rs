use std::io;

use aoc_shared::{FlatVec2D, pad_to_flat2d, read_input};

type Output = FlatVec2D<u8>;

const WALL: u8 = 1 << 6;
const DMG: u8 = WALL - 1; // all possible non-wall

const fn tob(chr: u8) -> u8 {
    if chr == b'|' {
        1 << 0
    } else if chr == b'-' {
        1 << 1
    } else if chr == b'F' {
        1 << 2
    } else if chr == b'7' {
        1 << 3
    } else if chr == b'L' {
        1 << 4
    } else if chr == b'J' {
        1 << 5
    } else if chr == b'.' {
        DMG
    } else if chr == b'#' {
        WALL
    } else {
        panic!("invalid input");
    }
}

const N: usize = 0;
const W: usize = 1;
const E: usize = 2;
const S: usize = 3;
const CARDS: [usize; 4] = [N, W, E, S];

// would be cool to have iterators in const rust...
const SUM_LINKS: [u8; 4] = [
    tob(b'|') + tob(b'L') + tob(b'J'),
    tob(b'-') + tob(b'7') + tob(b'J'),
    tob(b'-') + tob(b'F') + tob(b'L'),
    tob(b'|') + tob(b'F') + tob(b'7'),
];
const SUM_FLIP: [u8; 4] = [
    tob(b'|') + tob(b'F') + tob(b'7'),
    tob(b'-') + tob(b'F') + tob(b'L'),
    tob(b'-') + tob(b'7') + tob(b'J'),
    tob(b'|') + tob(b'L') + tob(b'J'),
];

type Point = (usize, usize);
type Dir = usize;

fn next_pos((x, y): Point, dir: Dir) -> Point {
    #[rustfmt::skip]
    let move_mat = [
                   (x, y - 1),
        (x - 1, y),           (x + 1, y),
                   (x, y + 1),
    ];
    move_mat[dir]
}

fn compat_conn(map: &Output, xy: Point) -> Vec<Dir> {
    CARDS
        .into_iter()
        .filter(move |&dir| map[xy] & !SUM_LINKS[dir] == 0)
        .collect()
}

fn get_repair_mask(map: &Output, xy: Point) -> u8 {
    let ori = map[xy];
    CARDS.into_iter().fold(ori, |acc, dir| {
        let nxy = next_pos(xy, dir);
        let nxt = map[nxy];
        let prev = SUM_FLIP[dir];
        acc & match (nxt & prev != 0, nxt & !prev != 0) {
            (true, true) => u8::MAX,                   // ambiguous
            (true, false) => SUM_LINKS[dir],           // neigh connects back.
            (false, true) => !SUM_LINKS[dir],          // neigh does not connect back.
            (false, false) => panic!("NO SOLUTION?!"), // no connection possible (impossible).
        }
    })
}

// returns bool if needs more work for part2.
fn repair_pass(map: &mut Output) -> bool {
    let mut repair_sect = vec![];
    for y in map.pad_xrange() {
        for x in map.pad_yrange() {
            let xy = (x, y);
            let mut compat_conns = compat_conn(map, xy);
            if compat_conns.len() != 1 {
                continue;
            }

            let mut prev = xy;
            let mut curr = xy;
            let end = loop {
                let next = compat_conns
                    .into_iter()
                    .map(|dir| next_pos(curr, dir))
                    .find(|&i| i != prev)
                    .expect("Could not find compat neighbor?!");

                compat_conns = compat_conn(map, next);
                if compat_conns.len() == 1 {
                    break next;
                }
                prev = curr;
                curr = next;
            };

            if let Some((xy, dir)) = CARDS
                .into_iter()
                .find(|&dir| next_pos(xy, dir) == end)
                .map(|dir| (xy, dir))
            {
                repair_sect.push((xy, dir));
            }
        }
    }

    let needs_repair = !repair_sect.is_empty();
    repair_sect
        .iter()
        .for_each(|(xy, dir)| map[*xy] &= !SUM_LINKS[*dir]);

    let mut queue = Vec::from_iter(map.pad_xyrange());
    let mut queued = FlatVec2D::new(map.1, map.2);
    // we never check the padded boundary, so say it is in queue.
    queued.0.fill(true);

    while let Some(xy) = queue.pop() {
        queued[xy] = false;
        let new_mask = get_repair_mask(map, xy);
        if map[xy] != new_mask {
            map[xy] = new_mask;
            // only check neighbors if something changes.
            queue.extend(CARDS.into_iter().filter_map(|dir| {
                let nxy = next_pos(xy, dir);
                (!queued[nxy]).then_some(nxy)
            }));
        }
    }

    needs_repair
}

fn ccost(chr: u8) -> usize {
    if chr == 1 << 0 {
        2
    } else if chr == 1 << 1 {
        3
    } else if chr == 1 << 2 {
        5
    } else if chr == 1 << 3 {
        7
    } else if chr == 1 << 4 {
        11
    } else if chr == 1 << 5 {
        13
    } else {
        0 // indet, WALL or partial fix DMG
    }
}

fn cost(map: &Output) -> usize {
    map.pad_xyrange()
        .map(|(x, y)| {
            let cx = (x - 1) * 1000;
            let cy = y - 1;
            let c = ccost(map[(x, y)]);
            c * (1 + cx + cy)
        })
        .sum()
}

fn solve(mut map: Output) -> (usize, usize) {
    map.0 = map.0.drain(..).map(tob).collect();

    let _ = repair_pass(&mut map);
    let p1 = cost(&map);

    while repair_pass(&mut map) {}
    let p2 = cost(&map);

    (p1, p2)
}

fn main() -> io::Result<()> {
    let input = read_input()?;
    let input = pad_to_flat2d(&input, b'#');
    let (part1, part2) = solve(input);
    println!("Part1: {part1}, Part2: {part2}");
    Ok(())
}
