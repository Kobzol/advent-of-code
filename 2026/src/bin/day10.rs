use aoc2026::grid::Grid;
use aoc2026::vector::Position2D;
use indicatif::ProgressIterator;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Robot {
    pos: Position2D,
}

impl Robot {
    fn is_done(&self, grid: &Grid) -> bool {
        grid.get_force(self.pos) == b'S'
    }

    fn next(&self, grid: &Grid, offset: Position2D) -> Self {
        let next = self.pos + offset;
        let Some(next_c) = grid.get(next) else {
            return *self;
        };
        if next_c == b'#' {
            return *self;
        };
        Self { pos: next }
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct State {
    robots: Vec<Robot>,
}

impl State {
    fn make_move(&self, grid: &Grid, offset: Position2D) -> Self {
        Self {
            robots: self.robots.iter().map(|r| r.next(grid, offset)).collect(),
        }
    }
}

fn main() -> anyhow::Result<()> {
    let mut input = std::fs::read_to_string("input.txt")?;
    input.push('\n');
    input.push('\n');

    let mut grids = vec![];
    let mut grid = String::new();
    for line in input.lines() {
        if line.is_empty() && !grid.is_empty() {
            grids.push(Grid::from_str(&grid));
            grid = String::new();
        } else {
            grid.push_str(line);
            grid.push('\n');
        }
    }

    let mut ret = 1;
    for grid in grids.iter().progress() {
        // for grid in grids.iter().rev().progress() {
        let mut robots = vec![];
        for robot in grid.items().into_iter().filter(|(_, c)| *c == b'@') {
            robots.push(Robot { pos: robot.0 });
        }
        let state = State { robots };
        // let value = pathfinding::prelude::bfs(
        //     &state,
        //     |s| {
        //         let mut next = vec![];
        //         for pos in [
        //             Position2D::new(0, 1),
        //             Position2D::new(1, 0),
        //             Position2D::new(0, -1),
        //             Position2D::new(-1, 0),
        //         ] {
        //             next.push(s.make_move(grid, pos));
        //         }
        //         next.sort_by_key(|ns| {
        //             Reverse(ns.robots.iter().filter(|r| r.is_done(grid)).count())
        //         });
        //         // next.shuffle(&mut ThreadRng::default());
        //         next
        //     },
        //     |s| s.robots.iter().all(|s| s.is_done(grid)),
        // )
        // .unwrap()
        // .len()
        //     - 1;
        let value = pathfinding::prelude::astar(
            &state,
            |s| {
                let mut next = vec![];
                for pos in [
                    Position2D::new(1, 0),
                    Position2D::new(0, 1),
                    Position2D::new(0, -1),
                    Position2D::new(-1, 0),
                ] {
                    next.push((s.make_move(grid, pos), 1));
                }
                // next.sort_by_key(|ns| {
                //     Reverse(
                //         ns.0.robots
                //             .iter()
                //             .zip(s.robots.iter())
                //             .filter(|(a, b)| a == b)
                //             .count(),
                //     )
                // });
                // next.sort_by_key(|ns| {
                //     Reverse(ns.0.robots.iter().filter(|r| r.is_done(grid)).count())
                // });
                // next.shuffle(&mut ThreadRng::default());
                next
            },
            |s| {
                s.robots
                    .iter()
                    .map(|r| shortest_path(grid, r.pos, b'S'))
                    .max()
                    .unwrap()
            },
            |s| s.robots.iter().all(|s| s.is_done(grid)),
        )
        .unwrap()
        .1;
        ret *= dbg!(value);
        // 425, 74, 31, 29, 26
    }
    println!("{ret}");

    Ok(())
}

fn part1(grids: Vec<Grid>) {
    let mut ret = 1;
    for grid in grids {
        let robots = grid
            .items()
            .into_iter()
            .filter(|(_, c)| *c == b'@')
            .collect::<Vec<_>>();
        let sum: u64 = robots
            .iter()
            .map(|(pos, _)| dbg!(shortest_path(&grid, *pos, b'S')))
            .sum();
        ret *= sum;
    }
    println!("{ret}");
}

fn shortest_path(grid: &Grid, start: Position2D, target: u8) -> u64 {
    // println!("Shortest path from {start}");
    pathfinding::prelude::bfs(
        &start,
        |&p| {
            grid.neighbour_positions_4(p)
                .filter(|&p| grid.get_force(p) != b'#')
        },
        |&p| grid.get_force(p) == target,
    )
    .unwrap()
    .len() as u64
        - 1
}
// 28273550 = min
// second = under 232
// 6569786880 too high
