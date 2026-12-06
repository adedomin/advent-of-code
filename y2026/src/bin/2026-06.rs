use aoc_shared::{Dijkstra, HeapState, read_input_to_string};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    io,
};

type Output<'a> = HashMap<&'a str, HashSet<&'a str>>;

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

fn dijfn(g: &Output, curr: &str, target: &str) -> usize {
    let mut dij = Dijkstra::new();
    dij.push(curr, 0);
    while let Some(HeapState { key, cost }) = dij.pop() {
        if key == target {
            return cost;
        }
        let conns = g.get(key).expect("node has no connections?");
        conns.iter().for_each(|c| dij.push(c, cost + 1));
    }
    panic!("cannot reach target {target} from {curr}");
}

fn part1_sol<'a>(input: &Output<'a>, corners: &[&'a str; 4]) -> &'a str {
    input
        .keys()
        .find(|node| {
            let mapped = corners.map(|c| dijfn(input, node, c));
            let mut itr = mapped.iter();
            let start = itr.next().unwrap();
            itr.all(|v| v == start)
        })
        .expect("at least one center node")
}

#[rustfmt::skip]
const CARD: [(isize, isize); 4] = [
            (0, -1),
    (-1, 0),        (1, 0),
            (0,  1),
];

fn manhattan_like_circle_perim((cx, cy): (isize, isize), r: isize) -> Vec<(isize, isize)> {
    let mut perim = vec![];
    let mut visited = HashSet::new();
    let mut queue = VecDeque::from([((cx, cy), 0)]);
    while let Some((coord, cost)) = queue.pop_front() {
        if visited.insert(coord) {
            if cost == r {
                perim.push(coord);
            } else {
                queue.extend(CARD.map(|(dx, dy)| ((coord.0 + dx, coord.1 + dy), cost + 1)))
            }
        }
    }
    perim
}

const ONE: (&str, (isize, isize)) = ("1", (47, 30));
const TWO: (&str, (isize, isize)) = ("2", (29, 59));
const THREE: (&str, (isize, isize)) = ("3", (56, 35));

fn part2_sol(g: &Output) -> (isize, isize) {
    let mut overlap: HashMap<(isize, isize), i32> = HashMap::new();
    for (label, coord) in [ONE, TWO, THREE] {
        let r = dijfn(g, label, "2026");
        manhattan_like_circle_perim(coord, r as isize)
            .into_iter()
            .for_each(|xy| {
                *overlap.entry(xy).or_insert(0) += 1;
            });
    }
    *overlap.iter().find(|(_, o)| **o == 3).unwrap().0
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
    let part1 = part1_sol(&graph, &corners);
    let part2 = part2_sol(&graph);
    println!("Part1: {part1}, Part2: {},{}", part2.0, part2.1);
    Ok(())
}
