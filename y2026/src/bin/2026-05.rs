use aoc_shared::read_input_to_string;
use itertools::Itertools;
use std::{assert_matches, collections::HashSet, fmt::NumBuffer, io, iter::repeat_n};

type Int = i32;

#[derive(Clone, Debug)]
enum Btn<'a> {
    Ident(&'a str),
    Op(fn(Int, Int) -> Int, Int),
    Replace(&'a str, &'a str),
    Octal,
    Bksp,
}

impl<'a> Btn<'a> {
    fn run_op(&self, mut cur: String) -> String {
        match &self {
            Btn::Ident(ident) => {
                if cur != "0" {
                    cur.push_str(ident);
                    cur
                } else {
                    ident.to_string()
                }
            }
            Btn::Op(opfn, oper) => {
                let cur = cur.parse::<Int>().unwrap();
                let mut nbuf = NumBuffer::new();
                opfn(cur, *oper).format_into(&mut nbuf).to_owned()
            }
            Btn::Replace(replace, with) => cur.replace(replace, with),
            Btn::Octal => {
                let cur = cur.parse::<Int>().unwrap();
                format!("{cur:o}")
            }
            Btn::Bksp => {
                cur.pop();
                if cur.is_empty() { "0".to_owned() } else { cur }
            }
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
                assert_matches!(btn.parse::<Int>(), Ok(_));
                Btn::Ident(btn)
            }
        })
        .collect::<Vec<_>>()
}

fn part1_sol(input: &Output) -> Int {
    let mut reachable_3 = HashSet::new();
    repeat_n(input, 3).multi_cartesian_product().for_each(|v| {
        let res = v.iter().fold("0".to_owned(), |acc, b| b.run_op(acc));
        reachable_3.insert(res.parse::<Int>().unwrap());
    });
    reachable_3.iter().sum()
}

fn part2_sol(input: &Output) -> Int {
    let mut reachable_3 = HashSet::new();
    let mut stack = Vec::from_iter(input.iter().map(|btn| (btn, "0".to_owned())));
    while let Some((btn, cur)) = stack.pop() {
        let next = btn.run_op(cur);
        if next != "0" && next.len() < 5 && reachable_3.insert(next.parse::<i32>().unwrap()) {
            stack.extend(input.iter().map(|btn| (btn, next.clone())));
        }
    }
    reachable_3.iter().sum()
}

fn main() -> io::Result<()> {
    let input = read_input_to_string()?;
    let parsed_input = parse_input(&input);
    let part1 = part1_sol(&parsed_input);
    let part2 = part2_sol(&parsed_input);
    println!("Part1: {part1}, Part2: {part2}");
    Ok(())
}
