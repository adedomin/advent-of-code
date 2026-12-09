use aoc_shared::{FlatVec2D, pad_to_flat2d, read_input};
use std::{fmt::Debug, io};

type Cost = usize;

#[derive(Default, Copy, Clone)]
enum Wire {
    #[default]
    Dmg,
    Obstr,
    Vert,
    Hori,
    NW,
    NE,
    SW,
    SE,
}

impl Debug for Wire {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Dmg => write!(f, "."),
            Self::Obstr => write!(f, "#"),
            Self::Vert => write!(f, "|"),
            Self::Hori => write!(f, "-"),
            Self::NW => write!(f, "F"),
            Self::NE => write!(f, "7"),
            Self::SW => write!(f, "L"),
            Self::SE => write!(f, "J"),
        }
    }
}

impl From<u8> for Wire {
    fn from(value: u8) -> Self {
        match value {
            b'#' => Self::Obstr,
            b'|' => Self::Vert,
            b'-' => Self::Hori,
            b'F' => Self::NW,
            b'7' => Self::NE,
            b'L' => Self::SW,
            b'J' => Self::SE,
            _ => Self::Dmg,
        }
    }
}

impl From<Wire> for Cost {
    fn from(value: Wire) -> Self {
        match value {
            Wire::Vert => 2,
            Wire::Hori => 3,
            Wire::NW => 5,
            Wire::NE => 7,
            Wire::SW => 11,
            Wire::SE => 13,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Card {
    N,
    E,
    S,
    W,
}

impl Card {
    fn next(self, (x, y): (usize, usize)) -> (usize, usize) {
        match self {
            Card::N => (x, y - 1),
            Card::E => (x + 1, y),
            Card::S => (x, y + 1),
            Card::W => (x - 1, y),
        }
    }
    fn invert(self) -> Card {
        match self {
            Card::N => Card::S,
            Card::E => Card::W,
            Card::S => Card::N,
            Card::W => Card::E,
        }
    }
}

impl Wire {
    fn to_cards(self) -> Option<(Card, Card)> {
        Some(match self {
            Wire::Vert => (Card::N, Card::S),
            Wire::Hori => (Card::W, Card::E),
            Wire::NW => (Card::N, Card::W),
            Wire::NE => (Card::N, Card::E),
            Wire::SW => (Card::S, Card::W),
            Wire::SE => (Card::S, Card::E),
            _ => return None,
        })
    }

    fn connect_from(self, card: Card, exact: bool) -> Option<Card> {
        if matches!(self, Self::Dmg) {
            return (!exact).then_some(card.invert());
        }

        if let Some((v, h)) = self.to_cards() {
            if card == v {
                Some(h.invert())
            } else if card == h {
                Some(v.invert())
            } else {
                None
            }
        } else {
            None
        }
    }
}

// 0 - N
// 1 - E
// 2 - S
// 3 - W
fn repair(conns: [bool; 4]) -> Option<Wire> {
    Some(match conns {
        [true, false, true, false] => Wire::Vert,
        [false, true, false, true] => Wire::Hori,
        [false, true, true, false] => Wire::NW,
        [false, false, true, true] => Wire::NE,
        [true, true, false, false] => Wire::SW,
        [true, false, false, true] => Wire::SE,
        _ => return None,
    })
}

type Output = FlatVec2D<Wire>;

fn cost(map: &Output) -> Cost {
    map.pad_xyrange()
        .map(|(x, y)| {
            let cx = (x - 1) * 1000;
            let cy = y - 1;
            let c = Cost::from(map[(x, y)]);
            c * (1 + cx + cy)
        })
        .sum()
}

fn part1_sol(map: &mut Output) -> Cost {
    loop {
        let mut changed = 0;
        for y in map.pad_yrange() {
            for x in map.pad_xrange() {
                // try and repair
                if let Wire::Dmg = map[(x, y)] {
                    let neigh = [
                        (Card::N, map[(x, y - 1)]),
                        (Card::E, map[(x + 1, y)]),
                        (Card::S, map[(x, y + 1)]),
                        (Card::W, map[(x - 1, y)]),
                    ];
                    let corner =
                        repair(neigh.map(|(card, w)| w.connect_from(card, false).is_some()));
                    let exact = repair(neigh.map(|(card, w)| w.connect_from(card, true).is_some()));
                    if let Some(wire) = corner {
                        changed += 1;
                        map[(x, y)] = wire;
                    } else if let Some(wire) = exact {
                        changed += 1;
                        map[(x, y)] = wire;
                    }
                }
            }
        }
        if changed == 0 {
            break;
        }
    }
    cost(map)
}

fn rec(
    tcxy: (usize, usize),
    target: usize,
    cnt: usize,
    map: &mut Output,
    from: Card,
    curr: (usize, usize),
) -> bool {
    if curr == tcxy {
        return target == cnt;
    }
    let restorew = map[curr];
    if matches!(restorew, Wire::Obstr) {
        return false;
    }

    if matches!(restorew, Wire::Dmg) {
        for (next, w) in [
            Wire::Vert,
            Wire::Hori,
            Wire::NW,
            Wire::NE,
            Wire::SW,
            Wire::SE,
        ]
        .into_iter()
        .filter_map(|w| w.connect_from(from, true).map(|c| (c, w)))
        {
            map[curr] = w;
            if rec(tcxy, target, cnt + 1, map, next, next.next(curr)) {
                return true;
            } else {
                map[curr] = restorew;
            }
        }
        false
    } else if let Some(next) = restorew.connect_from(from, true) {
        rec(tcxy, target, cnt + 1, map, next, next.next(curr))
    } else {
        false
    }
}

fn part2_sol(mut map: Output) -> Cost {
    let tots = map.0.iter().filter(|w| !matches!(w, Wire::Obstr)).count();
    let mut start = None;
    // REALLY?
    'out: for y in map.pad_yrange() {
        for x in map.pad_xrange() {
            if matches!(map[(x, y)], Wire::NW) {
                start = Some((x, y));
                break 'out;
            }
        }
    }
    let (sx, sy) = start.expect("no start corner");

    if !rec((sx, sy), tots, 1, &mut map, Card::S, (sx, sy + 1)) {
        panic!("NO SLN!\n{map:?}");
    }
    // println!("{map:?}");
    cost(&map)
}

fn main() -> io::Result<()> {
    let input = read_input()?;
    let mut parsed_input = pad_to_flat2d(&input, Wire::Obstr);
    let part1 = part1_sol(&mut parsed_input);
    let part2 = part2_sol(parsed_input);
    println!("Part1: {part1}, Part2 {part2}");
    Ok(())
}
