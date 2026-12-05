use aoc_shared::read_input_to_string;
use std::{collections::HashSet, fmt::NumBuffer, io};

type Int = u32;

#[derive(Clone, Debug)]
enum Btn<'a> {
    Ident(Int),
    Op(fn(Int, Int) -> Int, Int),
    Replace(&'a str, &'a str),
    Octal,
    Bksp,
}

fn dig_cnt(i: Int) -> Int {
    if i == 0 { 1 } else { i.ilog10() + 1 }
}

fn to_base_as_dec<const BASE: Int>(mut i: Int) -> Int {
    let mut next = 0;
    let mut ten_pow = 0;
    while i > 0 {
        next += (i % BASE) * 10u32.pow(ten_pow);
        i /= BASE;
        ten_pow += 1;
    }
    next
}

impl<'a> Btn<'a> {
    fn run_op(&self, cur: Int) -> Int {
        match &self {
            Btn::Ident(ident) => cur * (10 * dig_cnt(*ident)) + ident,
            Btn::Op(opfn, oper) => opfn(cur, *oper),
            Btn::Replace(replace, with) => {
                let mut buf = NumBuffer::new();
                cur.format_into(&mut buf)
                    .replace(replace, with)
                    .parse()
                    .unwrap()
            }
            Btn::Octal => to_base_as_dec::<8>(cur),
            Btn::Bksp => cur / 10,
        }
    }
}

type Output<'a> = Vec<Btn<'a>>;

fn parse_input<'a>(input: &'a str) -> Output<'a> {
    input
        .split_ascii_whitespace()
        .map(|btn| {
            let btn = btn.strip_circumfix('[', ']').expect("not a button");
            if let Some(btn) = btn.strip_prefix('*') {
                Btn::Op(std::ops::Mul::mul, btn.parse().expect("valid num"))
            } else if let Some(btn) = btn.strip_prefix('/') {
                Btn::Op(std::ops::Div::div, btn.parse().expect("valid num"))
            } else if let Some((replace, with)) = btn.split_once("->") {
                Btn::Replace(replace, with)
            } else if btn == "oct" {
                Btn::Octal
            } else if btn == "bksp" {
                Btn::Bksp
            } else {
                Btn::Ident(btn.parse().expect("valid num"))
            }
        })
        .collect::<Vec<_>>()
}

fn solve(input: &Output) -> (Int, Int) {
    let mut three_press = HashSet::new();
    let mut four_digit = HashSet::from([0]);
    let mut stack = Vec::from_iter(input.iter().map(|btn| (btn, 0, 0, true)));
    while let Some((btn, cur, pressed, p2cont)) = stack.pop() {
        let next = btn.run_op(cur);
        let p1cont = (pressed < 3).then(|| three_press.insert(next)).is_some();
        let p2cont = dig_cnt(next) < 5 && p2cont && four_digit.insert(next);
        if p1cont || p2cont {
            stack.extend(input.iter().map(|btn| (btn, next, pressed + 1, p2cont)));
        }
    }
    (three_press.iter().sum(), four_digit.iter().sum())
}

fn main() -> io::Result<()> {
    let input = read_input_to_string()?;
    let parsed_input = parse_input(&input);
    let (part1, part2) = solve(&parsed_input);
    println!("Part1: {part1}, Part2: {part2}");
    Ok(())
}
