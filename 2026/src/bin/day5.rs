use aoc2026::Set;

#[derive(Copy, Clone)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace { a: u8, b: u8 },
    Octalize,
    Backspace,
}

#[derive(PartialEq, Eq, Hash, Clone)]
struct State(Vec<u8>);

impl Default for State {
    fn default() -> Self {
        Self(vec![0])
    }
}

impl State {
    fn next(mut self, button: Button) -> Self {
        match button {
            Button::Append(c) => {
                self.0.push(c);
            }
            Button::Multiply(v) => {
                let num = self.as_num();
                let num = num * v as u128;
                self.0 = digits(&num.to_string()).collect();
            }
            Button::Divide(v) => {
                let num = self.as_num();
                let num = num / v as u128;
                self.0 = digits(&num.to_string()).collect();
            }
            Button::Replace { a, b } => {
                self.0 = self
                    .0
                    .into_iter()
                    .map(|c| if c == a { b } else { c })
                    .collect();
            }
            Button::Octalize => {
                let s = self.as_num();
                let v = format!("{:o}", s);
                self.0 = digits(&v).collect();
            }
            Button::Backspace => {
                if self.0.as_slice() != &[0] {
                    self.0.pop();
                }
            }
        }
        self
    }

    fn as_num(&self) -> u128 {
        let mut v: u128 = 0;
        for c in &self.0 {
            v = v * 10 + *c as u128;
        }
        v
    }

    fn digit_count(&self) -> usize {
        self.0.len()
    }
}

fn digits(s: &str) -> impl Iterator<Item = u8> {
    s.bytes().map(|c| c - b'0')
}

fn main() -> anyhow::Result<()> {
    let input = vec![
        Button::Backspace,
        Button::Append(9),
        Button::Octalize,
        Button::Multiply(6),
        Button::Append(8),
        Button::Divide(2),
        Button::Multiply(7),
        Button::Replace { a: 1, b: 9 },
        Button::Replace { a: 0, b: 5 },
    ];
    // let input = vec![
    //     Button::Append(9),
    //     Button::Multiply(9),
    //     Button::Divide(2),
    //     Button::Replace { a: 1, b: 9 },
    //     Button::Octalize,
    //     Button::Backspace,
    // ];
    let state = State::default();
    let mut visited = Set::default();
    find(state, &input, &mut visited);
    let sum: u128 = visited.iter().sum();
    println!("{sum}");

    Ok(())
}

fn part1(input: &[Button], state: State) {
    let mut visited = Set::default();
    let _ = pathfinding::prelude::dijkstra_all(&(state, 0u32), |(state, nums)| {
        visited.insert(state.as_num());

        let mut next = vec![];
        for inst in input {
            let s = state.clone().next(*inst);
            if s.digit_count() < 5 {
                next.push(((s, *nums + 1), *nums));
            }
        }
        next
    });
}

fn find(state: State, program: &[Button], visited: &mut Set<u128>) {
    if !visited.insert(state.as_num()) {
        return;
    }

    for inst in program {
        let s = state.clone().next(*inst);
        if s.digit_count() < 5 {
            find(s, program, visited);
        }
    }
}
