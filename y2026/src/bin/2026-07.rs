use aoc_shared::read_input_to_string;
use std::{collections::HashMap, io};
use z3::ast::Real;

type Tup = (i64, i64);
type ParseMap<'a> = Vec<(&'a str, Parse<'a>)>;

#[derive(Debug)]
enum Parse<'a> {
    Exact(Tup),
    Off(&'a str, Tup),
    Between(&'a str, &'a str),
}

fn parse_tup(tup: &str) -> Tup {
    let (x, y) = tup.split_once(',').expect("not a tuple");
    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse_input<'a>(input: &'a str) -> ParseMap<'a> {
    let mut out = Vec::new();
    input.lines().for_each(|line| {
        let mut itr = line.split_ascii_whitespace();
        let Some(loc) = itr.next() else {
            // empty line
            return;
        };
        itr.next().expect("no is");
        let command = itr.next().expect("no cmd");
        if command == "at" {
            let tup = itr.next().expect("no directions");
            out.push((loc, Parse::Exact(parse_tup(tup))));
        } else if command == "between" {
            let loc1 = itr.next().expect("no start between loc");
            itr.next().expect("no and");
            let loc2 = itr.next().expect("no end between loc");
            out.push((loc, Parse::Between(loc1, loc2)));
        } else if command.starts_with('+') || command.starts_with('-') {
            itr.next().expect("no from");
            let off = itr.next().expect("no location offset");
            out.push((loc, Parse::Off(off, parse_tup(command))));
        } else {
            panic!("invalid command {command}");
        }
    });
    // recurse resolve SHOVEL
    out
}

fn get_or_insert<'a>(syms: &mut HashMap<&'a str, (Real, Real)>, sym: &'a str) -> (Real, Real) {
    let (x, y) = syms.entry(sym).or_insert_with(|| {
        let x = Real::fresh_const(format!("{sym}_X").as_str());
        let y = Real::fresh_const(format!("{sym}_Y").as_str());
        (x, y)
    });
    (x.clone(), y.clone())
}

// sigh
fn solve(instructions: ParseMap) -> [Tup; 2] {
    let solver = z3::Optimize::new();
    let mut syms = HashMap::new();
    instructions.into_iter().for_each(|(sym, p)| {
        let (x, y) = get_or_insert(&mut syms, sym);
        match p {
            Parse::Exact((xx, yy)) => {
                let xx = Real::from_rational(xx, 1);
                let yy = Real::from_rational(yy, 1);
                solver.assert(x.eq(xx));
                solver.assert(y.eq(yy));
            }
            Parse::Off(sym, (dx, dy)) => {
                let dx = Real::from_rational(dx, 1);
                let dy = Real::from_rational(dy, 1);
                let (sx, sy) = get_or_insert(&mut syms, sym);
                solver.assert(x.eq(sx + dx));
                solver.assert(y.eq(sy + dy));
            }
            Parse::Between(lhs, rhs) => {
                let mul = Real::from_rational(2, 1);
                let (lx, ly) = get_or_insert(&mut syms, lhs);
                let (rx, ry) = get_or_insert(&mut syms, rhs);
                solver.assert((x * mul.clone()).eq(lx + rx));
                solver.assert((y * mul).eq(ly + ry));
            }
        };
    });

    #[cfg(debug_assertions)]
    {
        println!("{solver}");
    }
    let z3::SatResult::Sat = solver.check(&[]) else {
        panic!("UNSAT")
    };

    let model = solver.get_model().unwrap();
    let (shovx, shovy) = get_or_insert(&mut syms, "SHOVEL");
    let shovx = model.eval(&shovx, true).unwrap().approx_f64();
    let shovy = model.eval(&shovy, true).unwrap().approx_f64();
    let (ans_x, ans_y) = get_or_insert(&mut syms, "X");
    let ans_x = model.eval(&ans_x, true).unwrap().approx_f64();
    let ans_y = model.eval(&ans_y, true).unwrap().approx_f64();
    [(shovx as i64, shovy as i64), (ans_x as i64, ans_y as i64)]
}

fn main() -> io::Result<()> {
    let input = read_input_to_string()?;
    let map = parse_input(&input);
    let [(p1x, p1y), (p2x, p2y)] = solve(map);
    println!("Part1: {p1x},{p1y}");
    println!("Part2: {p2x},{p2y}");
    Ok(())
}
