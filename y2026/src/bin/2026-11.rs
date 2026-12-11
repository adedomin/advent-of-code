use aoc_shared::read_input_to_string;
use std::{cmp::Ordering, io};

#[derive(Debug)]
struct Op(i64, i64, Ordering, i64);

impl Op {
    fn exec(&self, acc: i64) -> i64 {
        match self {
            Op(_, _, Ordering::Less, cond) if acc >= *cond => acc,
            Op(_, _, Ordering::Greater, cond) if acc <= *cond => acc,
            Op(sign, oper, _, _) => sign * acc + oper,
        }
    }

    // ignores condition
    fn erev(&self, (start, end): (i64, i64)) -> (i64, i64) {
        match self {
            Op(-1, oper, _, _) => (-end + oper, -start + oper),
            Op(1, oper, _, _) => (start + -oper, end + -oper),
            _ => unreachable!(),
        }
    }
}

fn parse(input: &str) -> Vec<Op> {
    input
        .split_terminator('\n')
        .flat_map(|line| {
            let parsed = line.split_ascii_whitespace().collect::<Vec<_>>();
            Some(match parsed[..] {
                [] => return None,
                ["acc", "=", "acc", "+", oper] => {
                    let oper = oper.parse::<i64>().expect("number");
                    Op(1, oper, Ordering::Equal, 0)
                }
                ["acc", "=", "acc", "+", oper, "if", "acc", "<", cond] => {
                    let oper = oper.parse::<i64>().expect("number");
                    let cond = cond.parse::<i64>().expect("number");
                    Op(1, oper, Ordering::Less, cond)
                }
                ["acc", "=", "acc", "+", oper, "if", "acc", ">", cond] => {
                    let oper = oper.parse::<i64>().expect("number");
                    let cond = cond.parse::<i64>().expect("number");
                    Op(1, oper, Ordering::Greater, cond)
                }
                ["acc", "=", oper, "-", "acc"] => {
                    let oper = oper.parse::<i64>().expect("number");
                    Op(-1, oper, Ordering::Equal, 0)
                }
                ["acc", "=", oper, "-", "acc", "if", "acc", "<", cond] => {
                    let oper = oper.parse::<i64>().expect("number");
                    let cond = cond.parse::<i64>().expect("number");
                    Op(-1, oper, Ordering::Less, cond)
                }
                ["acc", "=", oper, "-", "acc", "if", "acc", ">", cond] => {
                    let oper = oper.parse::<i64>().expect("number");
                    let cond = cond.parse::<i64>().expect("number");
                    Op(-1, oper, Ordering::Greater, cond)
                }
                _ => panic!("invalid line"),
            })
        })
        .collect()
}

fn solve(i: &[Op], start: i64) -> i64 {
    i.iter().fold(start, |acc, o| o.exec(acc))
}

fn solve2(i: &[Op], target: i64) -> i64 {
    let mut interv = vec![(target, target)];
    i.iter().rev().for_each(|op| {
        interv = interv
            .drain(..)
            .flat_map(|(start, end)| {
                let (ls, le) = op.erev((start, end));
                let (cmp, cond) = (op.2, op.3);
                match cmp {
                    Ordering::Less => {
                        vec![(ls, (cond - 1).min(le)), (cond.max(start), end)]
                    }
                    Ordering::Equal => vec![(ls, le)],
                    Ordering::Greater => {
                        vec![(start, cond.min(end)), ((cond + 1).max(ls), le)]
                    }
                }
            })
            .filter(|(start, end)| start <= end)
            .collect();
        interv.sort_unstable_by(|(s1, e1), (s2, e2)| s1.cmp(s2).then(e1.cmp(e2)));
        interv.dedup_by(|(s2, e2), (_, e1)| {
            if *s2 - 1 <= *e1 {
                *e1 = *e1.max(e2);
                true
            } else {
                false
            }
        });
    });
    interv.into_iter().map(|(start, end)| end - start + 1).sum()
}

fn main() -> io::Result<()> {
    let input = read_input_to_string()?;
    let pinput = parse(&input);
    let part1 = solve(&pinput, 2026);
    let part2 = solve2(&pinput, 2026);
    println!("Part1: {part1}, Part2: {part2}");
    Ok(())
}
