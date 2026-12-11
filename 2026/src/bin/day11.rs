use aoc2026::StrExt;
use indicatif::ProgressIterator;
use std::io::BufRead;

#[derive(Debug, Copy, Clone)]
enum Condition {
    SmallerThan(i64),
    LargerThan(i64),
}

impl Condition {
    fn eval(&self, value: i64) -> bool {
        match self {
            Condition::SmallerThan(v) if value < *v => true,
            Condition::LargerThan(v) if value > *v => true,
            _ => false,
        }
    }
}

#[derive(Debug, Copy, Clone)]
enum Instruction {
    Plus(i64, Option<Condition>),
    Minus(i64, Option<Condition>),
}

impl Instruction {
    fn execute(&self, value: i64) -> i64 {
        if let Some(cond) = self.condition()
            && !cond.eval(value)
        {
            return value;
        }

        match self {
            Instruction::Plus(v, _) => value + v,
            Instruction::Minus(v, _) => v - value,
        }
    }

    fn condition(&self) -> Option<Condition> {
        match self {
            Instruction::Plus(_, c) | Instruction::Minus(_, c) => *c,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialOrd, Ord, PartialEq, Eq)]
struct Range {
    min: i64,
    max: i64,
}

impl Range {
    fn count(&self) -> u64 {
        ((self.max - self.min) + 1) as u64
    }

    fn is_valid(&self) -> bool {
        self.min <= self.max
    }

    fn clamp_min(&self, min: i64) -> Self {
        Self {
            min: self.min.max(min),
            max: self.max,
        }
    }

    fn clamp_max(&self, max: i64) -> Self {
        Self {
            min: self.min,
            max: self.max.min(max),
        }
    }

    fn before_plus(&self, v: i64) -> Self {
        Self {
            min: self.min - v,
            max: self.max - v,
        }
    }

    fn plus(&self, v: i64) -> Self {
        Self {
            min: self.min + v,
            max: self.max + v,
        }
    }

    fn before_minus(&self, v: i64) -> Self {
        Self {
            min: v - self.max,
            max: v - self.min,
        }
    }

    fn swap(&self) -> Self {
        Self {
            min: self.max,
            max: self.min,
        }
    }

    fn next(&self, ranges: &mut Vec<Range>, inst: Instruction) {
        match inst {
            Instruction::Plus(v, None) => {
                ranges.push(self.before_plus(v));
            }
            Instruction::Minus(v, None) => {
                ranges.push(self.before_minus(v));
            }
            Instruction::Plus(v, Some(cond)) => {
                let prev = self.before_plus(v);
                // prev=[2379,2380]
                let (a, b) = match cond {
                    Condition::SmallerThan(v) => (prev.clamp_max(v - 1), self.clamp_min(v)),
                    Condition::LargerThan(v) => (prev.clamp_min(v + 1), self.clamp_max(v)),
                };
                // prev=[2381,2384]
                ranges.push(a);
                ranges.push(b);
            }
            Instruction::Minus(v, Some(cond)) => {
                // self=[2384,2385]
                // prev=[2380,2381]
                let prev = self.before_minus(v);
                let (a, b) = match cond {
                    Condition::SmallerThan(v) => (prev.clamp_max(v - 1), self.clamp_min(v)),
                    Condition::LargerThan(v) => (prev.clamp_min(v + 1), self.clamp_max(v)),
                };
                ranges.push(a);
                ranges.push(b);
            }
        }
    }
}

fn main() -> anyhow::Result<()> {
    let input = std::fs::read_to_string("input.txt")?;
    let instructions = input
        .lines()
        .map(|line| {
            let line = line.strip_prefix("acc = ").unwrap();
            let mut spaces = line.split(" ");
            let a = spaces.next().unwrap();
            let op = spaces.next().unwrap();
            let b = spaces.next().unwrap();
            let condition = if let Some(_if) = spaces.next() {
                assert_eq!(_if, "if");
                spaces.next().unwrap();
                let op = spaces.next().unwrap();
                let value = spaces.next().unwrap().to_i64();
                if op == ">" {
                    Some(Condition::LargerThan(value))
                } else if op == "<" {
                    Some(Condition::SmallerThan(value))
                } else {
                    unreachable!()
                }
            } else {
                None
            };
            let instruction = if op == "+" {
                assert_eq!(a, "acc");
                Instruction::Plus(b.to_i64(), condition)
            } else if op == "-" {
                assert_eq!(b, "acc");
                Instruction::Minus(a.to_i64(), condition)
            } else {
                unreachable!()
            };
            assert!(spaces.next().is_none());
            instruction
        })
        .collect::<Vec<_>>();

    let mut ranges = vec![Range {
        min: 2026,
        max: 2026,
    }];
    for &inst in instructions.iter().rev().progress() {
        let mut next = vec![];
        println!("Handling {inst:?}");
        for r in ranges {
            r.next(&mut next, inst);
        }
        ranges = next;

        // println!("{ranges:?}");

        ranges.retain(|r| r.is_valid());
        normalize_ranges(&mut ranges);

        // println!("{ranges:?}");
        // println!(
        //     "ranges={}, sum={}",
        //     ranges.len(),
        //     ranges.iter().map(|r| r.count()).sum::<u64>()
        // );
        // std::io::stdin().lock().lines().next().unwrap().unwrap();
    }

    println!("Range count: {}", ranges.len());

    let mut total = ranges.iter().map(|r| r.count()).sum::<u64>();
    println!("{total}");

    // let mut valid = 0;
    // let mut iterated = 0;
    // for range in &ranges {
    //     let mut v = range.min;
    //     while v <= range.max {
    //         if eval(&instructions, v) == 2026 {
    //             valid += 1;
    //         }
    //         iterated += 1;
    //         if iterated % 100000 == 0 {
    //             println!(
    //                 "Computed: {iterated}/{total} ({:.8}), valid: {valid}",
    //                 (iterated as f64 / total as f64) * 100.0
    //             );
    //         }
    //         v += 1;
    //     }
    // }
    // println!("{valid}");

    // let solver = z3::Solver::new();
    // let input = z3::ast::Int::new_const("input");
    // let mut output = input.clone();
    // for inst in instructions {
    //     output = match inst {
    //         Instruction::Plus(v, None) => output + v,
    //         Instruction::Plus(v, Some(Condition::LargerThan(v2))) => {
    //             output.gt(v2).ite(&(&output + v), &output)
    //         }
    //         Instruction::Plus(v, Some(Condition::SmallerThan(v2))) => {
    //             output.lt(v2).ite(&(&output + v), &output)
    //         }
    //         Instruction::Minus(v, None) => v - output,
    //         Instruction::Minus(v, Some(Condition::LargerThan(v2))) => {
    //             output.gt(v2).ite(&(v - &output), &output)
    //         }
    //         Instruction::Minus(v, Some(Condition::SmallerThan(v2))) => {
    //             output.lt(v2).ite(&(v - &output), &output)
    //         }
    //     };
    // }
    // solver.assert(output.eq(2026));
    //
    // let mut valid = 0;
    // while let SatResult::Sat = solver.check() {
    //     let Some(model) = solver.get_model() else {
    //         break;
    //     };
    //     let valid_input = model.eval(&input, true).unwrap().as_i64().unwrap();
    //     println!("Found input: {valid_input}");
    //     break;
    //     valid += 1;
    //     solver.assert(input.ne(valid_input));
    // }
    // println!("{valid}");

    Ok(())
}

fn normalize_ranges(ranges: &mut Vec<Range>) {
    ranges.sort();
    let mut next: Vec<Range> = vec![];
    for &r in ranges.iter() {
        if let Some(last) = next.last_mut() {
            if last.max < r.min {
                if last.max == r.min - 1 {
                    last.max = r.max;
                } else {
                    next.push(r);
                }
            } else if last.max < r.max {
                last.max = r.max;
            } else {
                // skip r
            }
        } else {
            next.push(r);
        }
    }

    *ranges = next;
}

fn eval(program: &[Instruction], mut input: i64) -> i64 {
    for inst in program {
        input = inst.execute(input);
    }
    input
}

// 100000 - too low
// 1000000000 - too low
// 192370300999365 - too high
