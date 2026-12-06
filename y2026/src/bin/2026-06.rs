use aoc_shared::{Rot2D, read_input_to_string};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    io,
};

type Output<'a> = HashMap<&'a str, HashSet<&'a str>>;
type DistMap<'a> = HashMap<(usize, usize), &'a str>;

fn parse_input<'a>(input: &'a str) -> Output<'a> {
    let mut graph = HashMap::new();
    input
        .split_ascii_whitespace()
        .map(|line| line.split_once('-').expect("not a node list"))
        .for_each(|(node, conn)| {
            let itr = conn.split_terminator(',');
            let itr2 = conn.split_terminator(',');
            let itr3 = conn.split_terminator(',');
            graph
                .entry(node)
                .and_modify(move |c: &mut HashSet<&str>| c.extend(itr))
                .or_insert_with(move || HashSet::from_iter(itr2));
            // just in case they do not show up on the left side
            itr3.for_each(|conn| {
                graph
                    .entry(conn)
                    .and_modify(move |c: &mut HashSet<&str>| {
                        c.insert(node);
                    })
                    .or_insert_with(move || HashSet::from([node]));
            });
        });
    graph
}

fn manhattan_slope(lhs: (isize, isize), rhs: (isize, isize)) -> (isize, isize) {
    (rhs.0 - lhs.0, rhs.1 - lhs.1)
}

const ONE: (&str, (isize, isize)) = ("1", (47, 30));
const TWO: (&str, (isize, isize)) = ("2", (29, 59));
const THREE: (&str, (isize, isize)) = ("3", (56, 35));
const TARGET: &str = "2026";
// const ONE: (&str, (isize, isize)) = ("1", (11, 20));
// const TWO: (&str, (isize, isize)) = ("2", (10, 22));
// const THREE: (&str, (isize, isize)) = ("3", (12, 20));
// const TARGET: &str = "7";

fn part1n_sol<'a>(graph: &Output<'a>, corners: &[&'a str; 4]) -> (&'a str, DistMap<'a>, usize) {
    let mut iter = corners.iter();
    let first_c = iter.next().unwrap();
    let mut c1 = HashMap::from([(first_c, 0)]);
    {
        let mut queue = VecDeque::from([(first_c, 0)]);
        let mut visited = HashSet::from([first_c]);
        while let Some((node, cost)) = queue.pop_front() {
            graph[node].iter().for_each(|next| {
                if visited.insert(next) {
                    c1.insert(next, cost + 1);
                    queue.push_back((next, cost + 1));
                }
            });
        }
    }
    let next_c = iter.min_by_key(|c| c1[c]).unwrap();
    let len = c1[next_c];
    let mut c2 = HashMap::from([(next_c, 0)]);
    {
        let mut queue = VecDeque::from([(next_c, 0)]);
        let mut visited = HashSet::from([next_c]);
        while let Some((node, cost)) = queue.pop_front() {
            graph[node].iter().for_each(|next| {
                if visited.insert(next) {
                    c2.insert(next, cost + 1);
                    queue.push_back((next, cost + 1));
                }
            });
        }
    }
    let mut c3 = HashMap::new();
    c1.keys().for_each(|n| {
        let key = (c1[n], c2[n]);
        c3.insert(key, **n);
    });
    (c3[&(len, len)], c3, len)
}

fn rot_around((x, y): (isize, isize), len: isize, rot: &Rot2D) -> (isize, isize) {
    match rot {
        Rot2D::None => (x, y),
        Rot2D::Clock90 => (len - y, x),
        Rot2D::Clock180 => (len - x, len - y),
        Rot2D::Clock270 => (y, len - x),
    }
}

fn part2n_sol<'a>(dist: &DistMap<'a>, len: usize) -> (isize, isize) {
    // remap to real coord space
    let mut untangled = HashMap::new();
    let mut untangled_mir = HashMap::new();
    for y in 0..=len {
        for (x1, x2) in (y..=y + len).zip((y..=y + len).rev()) {
            let nval = (x1 as isize - y as isize, y as isize);
            // untangled.insert(nval, dist[&(x1, x2)]);
            // untangled_mir.insert(nval, dist[&(x2, x1)]);
            untangled.insert(dist[&(x1, x2)], nval);
            untangled_mir.insert(dist[&(x2, x1)], nval);
        }
    }
    let len = len as isize;
    [untangled, untangled_mir]
        .iter()
        .find_map(|map| {
            [
                Rot2D::None,
                Rot2D::Clock90,
                Rot2D::Clock180,
                Rot2D::Clock270,
            ]
            .iter()
            .find_map(|rot| {
                let rots = [
                    (map[&ONE.0], ONE.1),
                    (map[&TWO.0], TWO.1),
                    (map[&THREE.0], THREE.1),
                ]
                .map(|(xy, z)| (rot_around(xy, len, rot), z, rot))
                .map(|(rot, z, _rot)| (manhattan_slope(rot, z), _rot));
                let mut itr = rots.iter();
                let &(first_dxy, rot) = itr.next().unwrap();
                itr.all(|(dxy, _)| first_dxy == *dxy).then_some({
                    let t = map[TARGET];
                    let (tx, ty) = rot_around(t, len, rot);
                    let (dx, dy) = first_dxy;
                    (tx + dx, ty + dy)
                })
            })
        })
        .unwrap()
}

fn main() -> io::Result<()> {
    let input = read_input_to_string()?;
    let graph = parse_input(&input);
    let corners: [&str; 4] = graph
        .iter()
        .fold(vec![], |mut acc, (node, conn)| {
            if conn.len() == 2 {
                acc.push(*node);
            }
            acc
        })
        .try_into()
        .expect("no four corners?");
    let (part1, dist, len) = part1n_sol(&graph, &corners);
    let (p2x, p2y) = part2n_sol(&dist, len);
    println!("Part1: {part1}, Part2: {p2x},{p2y}");
    Ok(())
}
