use std::assert_matches;
use z3::SatResult;

fn main() -> anyhow::Result<()> {
    // let seed = "abcde";
    // let start = 60;
    // let length = 8;

    let seed = "bckpswvt";
    let start = 1227;
    let length = 16;

    let bigstart = start + 100000000000000;

    let sum = |n: usize| (n * (n + 1)) / 2;

    let mut password = seed.to_string();
    let mut step = 1;
    while step <= 7 {
        // println!(
        //     "S: {step}, index: {}, sum: {}",
        //     password.len() - seed.len(),
        //     sum(step)
        // );
        let index = step - 1;
        let chars = &password[index..index + step].to_string();
        // println!("{step}: {}", chars.chars().next().unwrap());
        password.extend(chars.chars().rev());
        step += 1;
    }
    // println!("{password}");
    // for (index, c) in password.chars().enumerate().skip(seed.len()) {
    //     let x = range_and_step(index, seed);
    //     let c2 = solve(index, seed);
    //     assert_eq!(c, c2);
    //     eprintln!("{index}: {c} == {c2}, {x:?}");
    // }

    let mut ret = String::new();
    for i in bigstart..bigstart + length {
        let c = solve(i - 1, seed);
        println!("{i}: {c}");
        ret.push(c);
    }
    println!("{ret}");

    /// ~100000000 steps
    // let mut last = None;
    // for (i, c) in password.chars().enumerate() {
    //     if c == 'a' {
    //         // println!("{i} ({})", last.map(|j| i - j).unwrap_or(0));
    //         last = Some(i);
    //     }
    // }

    // let ret = &password[start..start + length];
    // println!("{ret}");
    Ok(())
}

fn solve(index: usize, seed: &str) -> char {
    if index < seed.len() {
        return seed.chars().nth(index).unwrap();
    }

    let ((start, _end), step) = range_and_step(index, seed);
    let offset = index as u64 - start;
    let prev_start = step - 1;
    let prev_end = (prev_start + (step - 1)) - offset;
    solve(prev_end as usize, seed)
}

fn range_and_step(index: usize, seed: &str) -> ((u64, u64), u64) {
    let solver = z3::Solver::new();
    let one = z3::ast::Int::from_u64(1);
    let two = z3::ast::Int::from_u64(2);

    let step = z3::ast::Int::fresh_const("step");
    solver.assert(step.ge(&one));

    let seed_length = seed.len() as u64;
    let index = z3::ast::Int::from_u64((index as u64 - seed_length));
    let step2 = &step - &one;
    let start = (&step2 * (&step2 + &one)) / two;
    let end = &start + &step;

    solver.assert(start.le(&index));
    solver.assert(end.gt(&index));
    let ret = solver.check();
    assert_matches!(ret, SatResult::Sat);
    let model = solver.get_model().unwrap();
    let step = model.eval(&step, true);
    let step = step.unwrap().as_u64().unwrap();
    let start = model.eval(&start, true).unwrap().as_u64().unwrap();
    let end = model.eval(&end, true).unwrap().as_u64().unwrap();
    ((start + seed_length, end + seed_length), step)
}
