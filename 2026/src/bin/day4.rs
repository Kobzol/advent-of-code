use itertools::Itertools;
use rayon::iter::IntoParallelIterator;
use rayon::iter::ParallelIterator;
use std::sync::atomic::{AtomicUsize, Ordering};

const COLORS: &str = "roygbv";
const CUTOFF: usize = 17;

fn main() -> anyhow::Result<()> {
    let input = std::fs::read_to_string("input.txt")?;
    let input = input.lines().collect::<String>();
    let input = input.as_bytes();
    println!("Total length: {}", input.len());

    for i in 1..input.len() {
        let program = &input[..i];
        let ret = eval_maybe(input, program);
        match ret {
            EvalResult::Impossible => {}
            EvalResult::NeedsMore => {}
            EvalResult::Correct => {
                println!("{i}");
            }
        }
    }

    let minimum = AtomicUsize::new(input.len());
    COLORS
        .bytes()
        .collect::<Vec<_>>()
        .into_par_iter()
        .for_each(|c| {
            let mut program = vec![c];
            let char = char::from_u32(c as u32).unwrap();
            // let ret = pathfinding::prelude::bfs(
            //     &program,
            //     |state| {
            //         if state.len() > input.len() || state.len() >= minimum.get() || state.len() > CUTOFF
            //         {
            //             return vec![];
            //         }
            //         let ret = eval(input.as_bytes(), state);
            //         match ret {
            //             EvalResult::Impossible => {
            //                 return vec![];
            //             }
            //             EvalResult::NeedsMore => {
            //                 let mut next = vec![];
            //                 let mut state = state.clone();
            //                 for c in COLORS.bytes() {
            //                     state.push(c);
            //                     next.push(state.clone());
            //                     state.pop();
            //                 }
            //                 next
            //             }
            //             EvalResult::Correct => {
            //                 minimum.set(state.len());
            //                 return vec![];
            //             }
            //         }
            //     },
            //     |state| {
            //         let ret = eval(input.as_bytes(), state);
            //         if ret == EvalResult::Correct {
            //             minimum.set(state.len());
            //             println!("Found minimum {}", minimum.get());
            //             true
            //         } else {
            //             false
            //         }
            //     },
            // );
            // if ret.is_some() {
            //     println!("{char}: {}", minimum.get());
            // } else {
            //     println!("{char}: not  found");
            // }
            solve(input, &mut program, &minimum);
            println!("{} finished", char);
        });
    println!("{}", minimum.load(Ordering::Relaxed));

    Ok(())
}

fn solve(input: &[u8], program: &mut Vec<u8>, minimum: &AtomicUsize) -> bool {
    if program.len() >= minimum.load(Ordering::Relaxed) || program.len() > CUTOFF {
        return false;
    }
    match eval(input, &program) {
        EvalResult::Impossible => {
            return false;
        }
        EvalResult::NeedsMore => {}
        EvalResult::Correct => {
            println!("Found minimum {}", program.len());
            minimum.store(program.len(), Ordering::Relaxed);
            return true;
        }
    }

    let item = input[program.len()];
    if item == b'?' {
        for c in COLORS.bytes() {
            program.push(c);
            solve(input, program, minimum);
            program.pop();
        }
        false
    } else {
        program.push(item);
        solve(input, program, minimum);
        program.pop();
        false
    }
}

fn part1(input: &str) {
    let max_length = input.lines().map(|l| l.len()).max().unwrap();
    println!("Max length: {max_length}");
    let all_permutations = (1..=max_length)
        .flat_map(|length| {
            itertools::repeat_n(COLORS.chars(), length)
                .multi_cartesian_product()
                .map(|perm| perm.iter().collect::<String>())
        })
        .collect::<Vec<_>>();
    println!("Permutation count: {}", all_permutations.len());

    let res: u64 = input
        .lines()
        .map(|line| {
            let result = all_permutations
                .iter()
                .filter(|perm| {
                    eval(
                        &line.bytes().collect::<Vec<u8>>(),
                        &perm.bytes().collect::<Vec<u8>>(),
                    ) == EvalResult::Correct
                })
                .map(|perm| perm.len() as u64)
                .min()
                .unwrap();
            result
        })
        .sum();
    println!("{res}");
}

#[derive(PartialEq, Eq)]
enum EvalResult {
    Impossible,
    NeedsMore,
    Correct,
}

fn eval(barcode: &[u8], instructions: &[u8]) -> EvalResult {
    for (a, b) in instructions.iter().zip(barcode) {
        if *b != b'?' && a != b {
            return EvalResult::Impossible;
        }
    }

    let insts = instructions.into_iter().cycle();
    let ret = barcode
        .into_iter()
        .skip(instructions.len())
        .zip(insts)
        .all(|(target, inst)| *target == b'?' || target == inst);
    if ret {
        EvalResult::Correct
    } else {
        EvalResult::NeedsMore
    }
}

fn eval_maybe(barcode: &[u8], instructions: &[u8]) -> EvalResult {
    for (a, b) in instructions.iter().zip(barcode) {
        if *b != b'?' && *a != b'?' && a != b {
            return EvalResult::Impossible;
        }
    }

    let insts = instructions.into_iter().cycle();
    let ret = barcode
        .into_iter()
        .skip(instructions.len())
        .zip(insts)
        .all(|(target, inst)| *target == b'?' || *inst == b'?' || target == inst);
    if ret {
        EvalResult::Correct
    } else {
        EvalResult::NeedsMore
    }
}

// 19997 too high
