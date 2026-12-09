use aoc2026::Set;
use aoc2026::grid::Grid;
use aoc2026::vector::Position2D;
use itertools::Itertools;
use smallvec::{SmallVec, smallvec};
use std::collections::{BTreeSet, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};

fn main() -> anyhow::Result<()> {
    let input = std::fs::read_to_string("input.txt")?;
    // let input = std::fs::read_to_string("grid.txt")?;

    let mut grid = Grid::from_str(&input);

    let mut steps = 1;
    println!("{grid}");
    while fill(&mut grid) {
        steps += 1;
    }
    println!("{grid}");
    let dots = grid.items().iter().filter(|(_, c)| *c == b'.').count();
    println!("Dots: {dots}");
    println!("Steps: {steps}");
    println!("{grid}");
    // std::fs::write("grid-orig.txt", format!("{grid}")).unwrap();

    let components = get_components(&grid);
    for c in &components {
        println!("{}: {} edges", c.len(), get_component_connections(&grid, c));
    }

    println!("Target components: {}", components.len());

    // for set in components {
    //     fill_subgrids(&mut grid, &set);
    //     assert!(is_valid(&grid));
    //     for c in set {
    //         assert_ne!(grid.get_force(c), b'.');
    //     }
    // }

    // let prev = grid.top_left();
    // let start = Position2D::new(0, 1);
    let prev = grid.top_left();
    let start = Position2D::new(1, 0);
    // let prev = Position2D::new(119, 57);
    // let start = Position2D::new(119, 58);
    // let prev = grid.top_right();
    // let start = Position2D::new(1, grid.last_col() as isize);
    // let prev = grid.bottom_right();
    // let start = Position2D::new(grid.last_row() as isize, grid.last_col() as isize - 1);
    // let prev = Position2D::new(22, 60);
    // let start = Position2D::new(23, 60);

    let remaining = grid.items().iter().filter(|(_, c)| *c != b'#').count();

    assert!(is_valid(&mut grid.clone(), true));
    // let mut visited = Set::default();
    // miraculous_fill(&mut grid);
    // walk_scan(&mut grid);
    assert!(walk_scan2(&mut grid));
    // walk2(grid, start, prev);
    // walk(grid, prev, start, prev, remaining - 1);

    // assert!(grid.find_pos(b'.').is_none());
    // println!("{grid}");

    // let ret = score(&grid);
    // println!("{ret}");

    Ok(())
}

fn miraculous_fill(grid: &mut Grid) -> bool {
    let mut components = get_components(grid);
    components.retain(|c| c.len() < 10);

    let mut changed = false;
    for c in components {
        let items = c.into_iter().collect::<Vec<_>>();
        for &pos in &items {
            if grid.get(pos) == Some(b'.') {
                let mut valid = "-|JL7F".bytes().filter_map(|c| {
                    grid.set(pos, c);
                    let v = !find_cycle(grid, pos, pos, None, &mut Set::default());
                    if v { Some(c) } else { None }
                });
                if let Some(c) = valid.next()
                    && valid.next().is_none()
                {
                    println!("Miraculuos fill");
                    changed = true;
                    grid.set(pos, c);
                } else {
                    grid.set(pos, b'.');
                }
            }
        }
    }
    changed
}

static MIN_REMAINING: AtomicUsize = AtomicUsize::new(100000);

fn walk(
    mut grid: Grid,
    start: Position2D,
    mut pos: Position2D,
    mut last_pos: Position2D,
    mut remaining: usize,
) {
    loop {
        if MIN_REMAINING.fetch_min(remaining, Ordering::Relaxed) > remaining {
            let remaining_dots = grid.items().iter().filter(|(_, c)| *c == b'.').count();
            let components = get_components(&grid);
            if remaining < 30000 {
                println!(
                    "New remaining: {remaining} (remaining dots: {remaining_dots}, remaining components: {})",
                    components.len()
                );
                // for c in components {
                //     println!(
                //         "{} items, {} connections",
                //         c.len(),
                //         get_component_connections(grid, &c)
                //     );
                // }
                std::fs::write("grid.txt", format!("{grid}")).unwrap();
            }

            // if remaining < 370 {
            //     // while walk_scan(&mut grid.clone()) {}
            //     // let start = Position2D::new(1, 0);
            //     // let prev = grid.top_left();
            //     let start = Position2D::new(1, grid.last_col() as isize);
            //     let prev = grid.top_right();
            //     let remaining = grid.items().iter().filter(|(_, c)| *c != b'#').count();
            //     println!("Trying from the other side");
            //     walk(grid.clone(), pos, start, prev, remaining - 1);
            //     // walk(grid.clone(), prev, start, prev, remaining - 1);
            // }
        }

        if pos == start {
            if remaining == 0 {
                println!("END!");
                assert!(grid.find_pos(b'.').is_none());
                println!("{grid}");

                let ret = score(&grid);
                println!("{ret}");
                std::process::exit(0);
            } else {
                // println!("False end");
                return;
            }
        }

        let c = grid.get_force(pos);
        if c == b'.' {
            let left = get_edge(&grid, pos.left(), SourceDir::Right);
            let right = get_edge(&grid, pos.right(), SourceDir::Left);
            let top = get_edge(&grid, pos.up(), SourceDir::Down);
            let bottom = get_edge(&grid, pos.down(), SourceDir::Up);

            let mut edges = [
                (pos.left(), left),
                (pos.right(), right),
                (pos.up(), top),
                (pos.down(), bottom),
            ]
            .into_iter()
            .filter(|(pos, e)| !e.blocked() && *pos != last_pos);
            if let Some(next) = edges.next()
                && edges.next().is_none()
            {
                let c = get_connect_piece(last_pos, pos, next.0);
                grid.set(pos, c);
                while fill(&mut grid) {}
                walk(grid, start, next.0, pos, remaining - 1);
                return;
            }

            let mut candidates: SmallVec<[_; 3]> = smallvec![];
            if pos.left() == last_pos {
                candidates.push((right, pos.right(), b'-'));
                candidates.push((bottom, pos.down(), b'7'));
                candidates.push((top, pos.up(), b'J'));
            } else if pos.right() == last_pos {
                candidates.push((bottom, pos.down(), b'F'));
                candidates.push((left, pos.left(), b'-'));
                candidates.push((top, pos.up(), b'L'));
            } else if pos.up() == last_pos {
                candidates.push((right, pos.right(), b'L'));
                candidates.push((bottom, pos.down(), b'|'));
                candidates.push((left, pos.left(), b'J'));
            } else {
                assert_eq!(pos.down(), last_pos);
                candidates.push((right, pos.right(), b'F'));
                candidates.push((left, pos.left(), b'7'));
                candidates.push((top, pos.up(), b'|'));
            }
            candidates.retain(|(e, _, _)| e.possible());
            if let Some(first_dot) = find_dot(&grid, last_pos, pos) {
                candidates.retain(|(_, p, _)| *p != first_dot);
            }

            candidates.sort_by_key(|(e, next_pos, _)| {
                (
                    grid.neighbour_positions_4(*next_pos)
                        .filter(|&p| p != pos)
                        .map(|p| grid.get_force(p))
                        .filter(|&c| c == b'.')
                        .count(),
                    *e,
                )
            });

            // candidates.shuffle(&mut rand::prelude::ThreadRng::default());
            for (_edge, next_pos, candidate) in candidates {
                if is_valid_at(&grid, pos, candidate) {
                    let mut grid2 = grid.clone();
                    grid2.set(pos, candidate);
                    if grid2.neighbour_positions_4(pos).all(|pos| {
                        let c = grid2.get_force(pos);
                        c != b'.'
                            || "|-JL7F".bytes().any(|c| {
                                if !is_valid_at(&grid2, pos, c) {
                                    return false;
                                }
                                let mut grid3 = grid2.clone();
                                grid3.set(pos, c);
                                fill(&mut grid3);
                                is_valid(&mut grid3, false)
                            })
                    })
                    /* && grid2.neighbour_positions_4(next_pos).all(|pos| {
                        let c = grid2.get_force(pos);
                        c != b'.' || "|-JL7F".bytes().any(|c| is_valid_at(&grid2, pos, c))
                    }) && grid2.neighbour_positions_4(last_pos).all(|pos| {
                        let c = grid2.get_force(pos);
                        c != b'.' || "|-JL7F".bytes().any(|c| is_valid_at(&grid2, pos, c))
                    }) */
                    {
                        while fill(&mut grid2) {}
                        // miraculous_fill(&mut grid2);
                        if is_valid(&mut grid2, false) {
                            //remaining < 1000) {
                            //remaining < 1200) {
                            walk(grid2, start, next_pos, pos, remaining - 1);
                        }
                    }
                }
            }
            return;
        } else {
            let next = match c {
                b'-' => [pos.left(), pos.right()],
                b'|' => [pos.up(), pos.down()],
                b'F' => [pos.right(), pos.down()],
                b'7' => [pos.left(), pos.down()],
                b'J' => [pos.left(), pos.up()],
                b'L' => [pos.right(), pos.up()],
                _ => unreachable!(),
            };
            let mut it = next.into_iter().filter(|&p| p != last_pos);
            let next = it.next().unwrap();
            assert!(it.next().is_none());
            // walk(grid, start, next, pos, remaining - 1);
            last_pos = pos;
            remaining = remaining - 1;
            pos = next;
        }
    }
}

fn find_dot(grid: &Grid, pos: Position2D, last_pos: Position2D) -> Option<Position2D> {
    let c = grid.get_force(pos);
    if c == b'.' {
        return Some(pos);
    }
    let next = match c {
        b'-' => [pos.left(), pos.right()],
        b'|' => [pos.up(), pos.down()],
        b'F' => [pos.right(), pos.down()],
        b'7' => [pos.left(), pos.down()],
        b'J' => [pos.left(), pos.up()],
        b'L' => [pos.right(), pos.up()],
        _ => unreachable!(),
    };
    let mut it = next.into_iter().filter(|&p| p != last_pos);
    let next = it.next().unwrap();
    assert!(it.next().is_none());
    find_dot(grid, next, pos)
}

fn walk2(mut grid: Grid, mut pos: Position2D, mut last_pos: Position2D) {
    loop {
        let remaining = grid.items_iter().filter(|(_, c)| *c == b'.').count();
        if MIN_REMAINING.fetch_min(remaining, Ordering::Relaxed) > remaining {
            let remaining_dots = grid.items().iter().filter(|(_, c)| *c == b'.').count();
            let components = get_components(&grid);
            if remaining < 30000 {
                println!(
                    "New remaining: {remaining} (remaining dots: {remaining_dots}, remaining components: {})",
                    components.len()
                );
                // for c in components {
                //     println!(
                //         "{} items, {} connections",
                //         c.len(),
                //         get_component_connections(grid, &c)
                //     );
                // }
                std::fs::write("grid.txt", format!("{grid}")).unwrap();
            }

            // if remaining < 370 {
            //     // while walk_scan(&mut grid.clone()) {}
            //     // let start = Position2D::new(1, 0);
            //     // let prev = grid.top_left();
            //     let start = Position2D::new(1, grid.last_col() as isize);
            //     let prev = grid.top_right();
            //     let remaining = grid.items().iter().filter(|(_, c)| *c != b'#').count();
            //     println!("Trying from the other side");
            //     walk(grid.clone(), pos, start, prev, remaining - 1);
            //     // walk(grid.clone(), prev, start, prev, remaining - 1);
            // }
        }

        if remaining == 0 {
            if is_valid(&mut grid, false) {
                println!("END!");
                assert!(grid.find_pos(b'.').is_none());
                println!("{grid}");

                let ret = score(&grid);
                println!("{ret}");
                std::process::exit(0);
            } else {
                eprintln!("Fail");
                return;
            }
        }

        let c = grid.get_force(pos);
        if c == b'.' {
            let left = get_edge(&grid, pos.left(), SourceDir::Right);
            let right = get_edge(&grid, pos.right(), SourceDir::Left);
            let top = get_edge(&grid, pos.up(), SourceDir::Down);
            let bottom = get_edge(&grid, pos.down(), SourceDir::Up);

            let mut edges = [
                (pos.left(), left),
                (pos.right(), right),
                (pos.up(), top),
                (pos.down(), bottom),
            ]
            .into_iter()
            .filter(|(pos, e)| !e.blocked() && *pos != last_pos);
            if let Some(next) = edges.next()
                && edges.next().is_none()
            {
                let c = get_connect_piece(last_pos, pos, next.0);
                grid.set(pos, c);
                // assert!(is_valid_at(grid, pos, c));
                // visited.insert(pos);
                while fill(&mut grid) {}
                walk2(grid, next.0, pos);
                // visited.remove(&pos);
                return;
            }

            let mut candidates: SmallVec<[_; 3]> = smallvec![];
            if pos.left() == last_pos {
                candidates.push((right, pos.right(), b'-'));
                candidates.push((bottom, pos.down(), b'7'));
                candidates.push((top, pos.up(), b'J'));
            } else if pos.right() == last_pos {
                candidates.push((bottom, pos.down(), b'F'));
                candidates.push((left, pos.left(), b'-'));
                candidates.push((top, pos.up(), b'L'));
            } else if pos.up() == last_pos {
                candidates.push((right, pos.right(), b'L'));
                candidates.push((bottom, pos.down(), b'|'));
                candidates.push((left, pos.left(), b'J'));
            } else {
                assert_eq!(pos.down(), last_pos);
                candidates.push((right, pos.right(), b'F'));
                candidates.push((left, pos.left(), b'7'));
                candidates.push((top, pos.up(), b'|'));
            }
            candidates.retain(|(e, _, _)| e.possible());
            candidates.sort_by_key(|(e, next_pos, _)| {
                (
                    grid.neighbour_positions_4(*next_pos)
                        .filter(|&p| p != pos)
                        .map(|p| grid.get_force(p))
                        .filter(|&c| c == b'.')
                        .count(),
                    *e,
                )
            });

            // candidates.shuffle(&mut rand::prelude::ThreadRng::default());
            for (_edge, next_pos, candidate) in candidates {
                if is_valid_at(&grid, pos, candidate) {
                    let mut grid2 = grid.clone();
                    grid2.set(pos, candidate);
                    if grid2.neighbour_positions_4(pos).all(|pos| {
                        let c = grid2.get_force(pos);
                        c != b'.' || "|-JL7F".bytes().any(|c| is_valid_at(&grid2, pos, c))
                    }) && grid2.neighbour_positions_4(next_pos).all(|pos| {
                        let c = grid2.get_force(pos);
                        c != b'.' || "|-JL7F".bytes().any(|c| is_valid_at(&grid2, pos, c))
                    }) && grid2.neighbour_positions_4(last_pos).all(|pos| {
                        let c = grid2.get_force(pos);
                        c != b'.' || "|-JL7F".bytes().any(|c| is_valid_at(&grid2, pos, c))
                    }) {
                        while fill(&mut grid2) {}
                        // miraculous_fill(&mut grid2);
                        if is_valid(&mut grid2, true) {
                            //remaining < 1000) {
                            //remaining < 1200) {
                            walk2(grid2, next_pos, pos);
                        }
                    }
                }
            }
            return;
        } else {
            let next = match c {
                b'-' => [pos.left(), pos.right()],
                b'|' => [pos.up(), pos.down()],
                b'F' => [pos.right(), pos.down()],
                b'7' => [pos.left(), pos.down()],
                b'J' => [pos.left(), pos.up()],
                b'L' => [pos.right(), pos.up()],
                _ => unreachable!(),
            };
            let mut it = next.into_iter().filter(|&p| p != last_pos);
            let next = it.next().unwrap();
            assert!(it.next().is_none());
            // walk(grid, start, next, pos, remaining - 1);
            last_pos = pos;
            pos = next;
        }
    }
}

fn walk_bfs(
    grid: &mut Grid,
    visited: &mut Set<Position2D>,
    start: Position2D,
    pos: Position2D,
    last_pos: Position2D,
    remaining: usize,
) {
    let mut queue = VecDeque::new();
    queue.push_back((grid.clone(), pos, last_pos, remaining));
    let mut min_remaining = 100000;

    while let Some((mut grid, pos, last_pos, remaining)) = queue.pop_front() {
        if remaining < min_remaining {
            println!("New remaining: {remaining}");
            min_remaining = remaining;
        }

        if pos == start {
            if remaining == 0 {
                println!("END!");
                assert!(grid.find_pos(b'.').is_none());
                println!("{grid}");

                let ret = score(&grid);
                println!("{ret}");
                std::process::exit(0);
            } else {
                // println!("False end");
                continue;
            }
        }

        let c = grid.get_force(pos);
        if c == b'.' {
            let left = get_edge(&grid, pos.left(), SourceDir::Right);
            let right = get_edge(&grid, pos.right(), SourceDir::Left);
            let top = get_edge(&grid, pos.up(), SourceDir::Down);
            let bottom = get_edge(&grid, pos.down(), SourceDir::Up);

            let mut edges = [
                (pos.left(), left),
                (pos.right(), right),
                (pos.up(), top),
                (pos.down(), bottom),
            ]
            .into_iter()
            .filter(|(pos, e)| !e.blocked() && *pos != last_pos);
            if let Some(next) = edges.next()
                && edges.next().is_none()
            {
                let c = get_connect_piece(last_pos, pos, next.0);
                grid.set(pos, c);
                queue.push_back((grid, next.0, pos, remaining - 1));
                continue;
            }

            let mut candidates: SmallVec<[_; 3]> = smallvec![];
            if pos.left() == last_pos {
                if top.possible() {
                    candidates.push((pos.up(), b'J'));
                }
                if bottom.possible() {
                    candidates.push((pos.down(), b'7'));
                }
                if right.possible() {
                    candidates.push((pos.right(), b'-'));
                }
            } else if pos.right() == last_pos {
                if top.possible() {
                    candidates.push((pos.up(), b'L'));
                }
                if bottom.possible() {
                    candidates.push((pos.down(), b'F'));
                }
                if left.possible() {
                    candidates.push((pos.left(), b'-'));
                }
            } else if pos.up() == last_pos {
                if bottom.possible() {
                    candidates.push((pos.down(), b'|'));
                }
                if left.possible() {
                    candidates.push((pos.left(), b'J'));
                }
                if right.possible() {
                    candidates.push((pos.right(), b'L'));
                }
            } else {
                assert_eq!(pos.down(), last_pos);
                if top.possible() {
                    candidates.push((pos.up(), b'|'));
                }
                if left.possible() {
                    candidates.push((pos.left(), b'7'));
                }
                if right.possible() {
                    candidates.push((pos.right(), b'F'));
                }
            }
            // candidates.shuffle(&mut rand::prelude::ThreadRng::default());
            for (next_pos, candidate) in candidates {
                if is_valid_at(&grid, pos, candidate) {
                    let mut g = grid.clone();
                    g.set(pos, candidate);
                    if g.neighbour_positions_4(pos).all(|pos| {
                        let c = g.get_force(pos);
                        c != b'.' || "|-JL7F".bytes().any(|c| is_valid_at(&g, pos, c))
                    }) {
                        queue.push_back((g, next_pos, pos, remaining - 1));
                    }
                }
            }
        } else {
            let next = match c {
                b'-' => [pos.left(), pos.right()],
                b'|' => [pos.up(), pos.down()],
                b'F' => [pos.right(), pos.down()],
                b'7' => [pos.left(), pos.down()],
                b'J' => [pos.left(), pos.up()],
                b'L' => [pos.right(), pos.up()],
                _ => unreachable!(),
            };
            let mut it = next.into_iter().filter(|&p| p != last_pos);
            let next = it.next().unwrap();
            assert!(it.next().is_none());
            queue.push_back((grid, next, pos, remaining - 1));
        }
    }
}

fn walk_scan(grid: &mut Grid) -> bool {
    let mut remaining = grid.items_iter().filter(|(_, c)| *c == b'.').count();

    let mut changed = false;
    for pos in grid.positions() {
        let c = grid.get_force(pos);
        if c != b'.' {
            continue;
        }

        let candidates = "-|JL7F"
            .bytes()
            .filter(|&c| {
                if is_valid_at(grid, pos, c) {
                    let mut grid2 = grid.clone();
                    grid2.set(pos, c);
                    while fill(&mut grid2) {}
                    is_valid(&mut grid2, false)
                } else {
                    false
                }
            })
            .filter(|&c| {
                grid.neighbour_positions_4(pos).all(|p| {
                    grid.get_force(p) != b'.'
                        || "-|JL7F".bytes().any(|nc| {
                            let mut grid2 = grid.clone();
                            grid2.set(pos, c);
                            if is_valid_at(&grid2, p, nc) {
                                grid2.set(p, c);
                                while fill(&mut grid2) {}
                                is_valid(&mut grid2, false)
                            } else {
                                false
                            }
                        })
                })
            })
            .collect::<Vec<_>>();
        if let [c] = &candidates[..] {
            grid.set(pos, *c);
            while fill(grid) {}
            assert!(is_valid(grid, false));
            changed = true;
            remaining -= 1;
            println!("{remaining}");
        }
    }

    let remaining = grid.items_iter().filter(|(_, c)| *c == b'.').count();
    eprintln!("{remaining}");
    if remaining == 0 && is_valid(grid, true) {
        println!("END!");
        assert!(grid.find_pos(b'.').is_none());
        println!("{grid}");

        let ret = score(&grid);
        println!("{ret}");
        std::process::exit(0);
    }
    changed
}

// https://github.com/cayhorstmann/adventofcode2026/blob/main/Day9.java
fn walk_scan2(grid: &mut Grid) -> bool {
    let Some(dot) = grid.find_pos(b'.') else {
        return false;
    };
    let target_count =
        (grid.width() * grid.height()) - grid.items_iter().filter(|(_, c)| *c == b'#').count();
    let target_count = target_count as u64;

    for c in "-|JL7F".bytes() {
        if is_valid_at(grid, dot, c) {
            grid.set(dot, c);
            match loop_length(grid, dot) {
                Some(l) => {
                    if l == target_count {
                        println!("END!");
                        assert!(grid.find_pos(b'.').is_none());
                        println!("{grid}");

                        let ret = score(&grid);
                        println!("{ret}");
                        std::process::exit(0);
                    }
                }
                None => {
                    if walk_scan2(grid) {
                        return true;
                    }
                }
            }

            grid.set(dot, b'.');
        }
    }
    false
}

fn to_char(c: u8) -> char {
    char::from_u32(c as u32).unwrap()
}

fn get_connect_piece(a: Position2D, b: Position2D, c: Position2D) -> u8 {
    if a.right() == b && b.right() == c {
        return b'-';
    }
    if c.right() == b && b.right() == a {
        return b'-';
    }

    if a.down() == b && b.down() == c {
        return b'|';
    }
    if c.down() == b && b.down() == a {
        return b'|';
    }

    if a.up() == b && b.right() == c {
        return b'F';
    }
    if c.up() == b && b.right() == a {
        return b'F';
    }

    if a.right() == b && b.down() == c {
        return b'7';
    }
    if c.right() == b && b.down() == a {
        return b'7';
    }

    if a.right() == b && b.up() == c {
        return b'J';
    }
    if c.right() == b && b.up() == a {
        return b'J';
    }

    if a.down() == b && b.right() == c {
        return b'L';
    }
    if c.down() == b && b.right() == a {
        return b'L';
    }
    unreachable!()
}

fn get_components(grid: &Grid) -> Vec<BTreeSet<Position2D>> {
    let mut components = vec![];
    let mut visited = Set::default();
    for (pos, c) in grid.items() {
        fn fill(
            grid: &Grid,
            visited: &mut Set<Position2D>,
            set: &mut BTreeSet<Position2D>,
            pos: Position2D,
        ) {
            if grid.get(pos) != Some(b'.') {
                return;
            };
            visited.insert(pos);
            if !set.insert(pos) {
                return;
            }
            for n in grid.neighbour_positions_4(pos) {
                fill(grid, visited, set, n);
            }
        }

        if c == b'.' && visited.insert(pos) {
            let mut set = BTreeSet::default();
            fill(&grid, &mut visited, &mut set, pos);
            components.push(set);
        }
    }
    // components.sort_by_key(|set| set.len());
    components
}

fn get_component_connections(grid: &Grid, component: &BTreeSet<Position2D>) -> usize {
    let connections = component
        .iter()
        .map(|pos| {
            [
                get_edge(grid, pos.left(), SourceDir::Right),
                get_edge(grid, pos.right(), SourceDir::Left),
                get_edge(grid, pos.up(), SourceDir::Down),
                get_edge(grid, pos.down(), SourceDir::Up),
            ]
            .iter()
            .filter(|edge| matches!(edge, Edge::Connect))
            .count()
        })
        .sum();
    assert_eq!(connections % 2, 0);
    connections
}

fn fill_subgrids(grid: &mut Grid, component: &BTreeSet<Position2D>) {
    println!("Solving component with size {}", component.len());

    let positions = component.iter().copied().collect::<Vec<_>>();

    fn permute(grid: &mut Grid, positions: &[Position2D], index: usize) -> bool {
        let Some(&pos) = positions.get(index) else {
            return true;
        };
        assert_eq!(grid.get_force(pos), b'.');

        for b in [b'|', b'-', b'J', b'L', b'F', b'7'] {
            grid.set(pos, b);
            if is_valid(grid, true) {
                if permute(grid, positions, index + 1) {
                    return true;
                }
            }
        }
        grid.set(pos, b'.');
        false
    }

    assert!(permute(grid, &positions, 0));
}

enum SourceDir {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Edge {
    Connect,
    Block,
    None,
}

impl Edge {
    fn blocked(&self) -> bool {
        matches!(self, Edge::Block)
    }
    fn connected(&self) -> bool {
        matches!(self, Edge::Connect)
    }
    fn possible(&self) -> bool {
        match self {
            Edge::Connect | Edge::None => true,
            Edge::Block => false,
        }
    }
}

fn get_edge(grid: &Grid, pos: Position2D, source_dir: SourceDir) -> Edge {
    let Some(c) = grid.get(pos) else {
        return Edge::Block;
    };
    match (c, source_dir) {
        (b'.', _) => Edge::None,
        (b'#', _) => Edge::Block,
        (b'-' | b'F' | b'L', SourceDir::Right)
        | (b'-' | b'7' | b'J', SourceDir::Left)
        | (b'|' | b'F' | b'7', SourceDir::Down)
        | (b'|' | b'J' | b'L', SourceDir::Up) => Edge::Connect,
        (_, _) => Edge::Block,
    }
}

fn fill(grid: &mut Grid) -> bool {
    let mut changed = false;
    for (pos, c) in grid.items() {
        if c != b'.' {
            continue;
        }

        let left = get_edge(grid, pos.left(), SourceDir::Right);
        let right = get_edge(grid, pos.right(), SourceDir::Left);
        let top = get_edge(grid, pos.up(), SourceDir::Down);
        let bottom = get_edge(grid, pos.down(), SourceDir::Up);

        // println!(
        //     "{pos} ({}): l={left:?}, r={right:?}, top={top:?}, bottom={bottom:?}",
        //     char::from_u32(c as u32).unwrap()
        // );

        let next = match (left, top, right, bottom) {
            (_, Edge::Connect, _, Edge::Connect) | (Edge::Block, _, Edge::Block, _) => b'|',
            (Edge::Connect, _, Edge::Connect, _) | (_, Edge::Block, _, Edge::Block) => b'-',
            (Edge::Connect, Edge::Connect, _, _) | (_, _, Edge::Block, Edge::Block) => b'J',
            (_, _, Edge::Connect, Edge::Connect) | (Edge::Block, Edge::Block, _, _) => b'F',
            (Edge::Connect, _, _, Edge::Connect) | (_, Edge::Block, Edge::Block, _) => b'7',
            (_, Edge::Connect, Edge::Connect, _) | (Edge::Block, _, _, Edge::Block) => b'L',
            _ => continue,
        };
        grid.set(pos, next);
        // std::io::stdin().lock().lines().next().unwrap().unwrap();
        // println!("{grid}");

        changed = true;
    }
    changed
}

fn is_valid(grid: &mut Grid, test_small_components: bool) -> bool {
    let mut has_dot = false;
    for (pos, c) in grid.items() {
        if c == b'.' || c == b'#' {
            has_dot |= c == b'.';
            continue;
        }

        let left = get_edge(grid, pos.left(), SourceDir::Right);
        let right = get_edge(grid, pos.right(), SourceDir::Left);
        let top = get_edge(grid, pos.up(), SourceDir::Down);
        let bottom = get_edge(grid, pos.down(), SourceDir::Up);

        if c == b'|' && (top.blocked() || bottom.blocked()) {
            return false;
        }
        if c == b'-' && (left.blocked() || right.blocked()) {
            return false;
        }
        if c == b'F' && (bottom.blocked() || right.blocked()) {
            return false;
        }
        if c == b'7' && (left.blocked() || bottom.blocked()) {
            return false;
        }
        if c == b'J' && (top.blocked() || left.blocked()) {
            return false;
        }
        if c == b'L' && (top.blocked() || right.blocked()) {
            return false;
        }
    }
    if !has_dot {
        return true;
    }

    let mut visited = Set::default();
    let count = grid.width() * grid.height();
    for (pos, _) in grid.items() {
        if !visited.contains(&pos) {
            if find_cycle(grid, pos, pos, None, &mut visited) {
                return false;
            }
        }
    }
    assert_eq!(visited.len(), count);
    visited.clear();

    let mut small_components = vec![];
    for (pos, c) in grid.items() {
        fn fill(
            grid: &Grid,
            visited: &mut Set<Position2D>,
            set: &mut BTreeSet<Position2D>,
            pos: Position2D,
        ) {
            if grid.get(pos) != Some(b'.') {
                return;
            };
            visited.insert(pos);
            if !set.insert(pos) {
                return;
            }
            for n in grid.neighbour_positions_4(pos) {
                fill(grid, visited, set, n);
            }
        }

        if c == b'.' && visited.insert(pos) {
            let mut set = BTreeSet::default();
            fill(&grid, &mut visited, &mut set, pos);

            let connections = set
                .iter()
                .flat_map(|pos| {
                    [
                        (pos.left(), get_edge(grid, pos.left(), SourceDir::Right)),
                        (pos.right(), get_edge(grid, pos.right(), SourceDir::Left)),
                        (pos.up(), get_edge(grid, pos.up(), SourceDir::Down)),
                        (pos.down(), get_edge(grid, pos.down(), SourceDir::Up)),
                    ]
                    .into_iter()
                    .filter(|(_, edge)| matches!(edge, Edge::Connect))
                })
                .collect::<Vec<_>>();
            if connections.len() % 2 != 0 {
                return false;
            }

            fn fill_directly_reachable(
                grid: &Grid,
                pos: Position2D,
                visited: &mut Set<Position2D>,
            ) {
                let Some(c) = grid.get(pos) else {
                    return;
                };
                if !visited.insert(pos) {
                    return;
                }
                let next = match c {
                    b'-' => [pos.left(), pos.right()],
                    b'|' => [pos.up(), pos.down()],
                    b'F' => [pos.right(), pos.down()],
                    b'7' => [pos.left(), pos.down()],
                    b'J' => [pos.left(), pos.up()],
                    b'L' => [pos.right(), pos.up()],
                    _ => return,
                };
                for next_pos in next {
                    fill_directly_reachable(grid, next_pos, visited);
                }
            }

            if !test_small_components {
                let mut visited2 = Set::default();
                let mut started = 0;
                for (pos, _) in &connections {
                    if !visited2.contains(pos) {
                        fill_directly_reachable(grid, *pos, &mut visited2);
                        started += 1;
                    }
                }
                if started == connections.len() / 2 {
                    return false;
                }
            } else {
                if connections.len() == 2 {
                    if find_direct_path(grid, connections[0].0, connections[1].0) {
                        return false;
                    }
                } else if let [a, b, c, d] = &connections[..] {
                    if find_direct_path(grid, a.0, b.0) && find_direct_path(grid, c.0, d.0) {
                        return false;
                    }
                    if find_direct_path(grid, a.0, c.0) && find_direct_path(grid, b.0, d.0) {
                        return false;
                    }
                    if find_direct_path(grid, a.0, d.0) && find_direct_path(grid, b.0, c.0) {
                        return false;
                    }
                } else if let [a, b, c, d, e, f] = &connections[..] {
                    if find_direct_path(grid, a.0, b.0)
                        && find_direct_path(grid, c.0, d.0)
                        && find_direct_path(grid, e.0, f.0)
                    {
                        return false;
                    }
                    if find_direct_path(grid, a.0, c.0)
                        && find_direct_path(grid, b.0, d.0)
                        && find_direct_path(grid, e.0, f.0)
                    {
                        return false;
                    }
                    if find_direct_path(grid, a.0, c.0)
                        && find_direct_path(grid, b.0, d.0)
                        && find_direct_path(grid, e.0, f.0)
                    {
                        return false;
                    }
                } else if let [a, b, c, d, e, f, g, h] = &connections[..] {
                    if find_direct_path(grid, a.0, b.0)
                        && find_direct_path(grid, c.0, d.0)
                        && find_direct_path(grid, e.0, f.0)
                        && find_direct_path(grid, g.0, h.0)
                    {
                        return false;
                    }
                    if find_direct_path(grid, a.0, c.0)
                        && find_direct_path(grid, b.0, d.0)
                        && find_direct_path(grid, e.0, f.0)
                        && find_direct_path(grid, g.0, h.0)
                    {
                        return false;
                    }
                    if find_direct_path(grid, a.0, d.0)
                        && find_direct_path(grid, b.0, c.0)
                        && find_direct_path(grid, e.0, f.0)
                        && find_direct_path(grid, g.0, h.0)
                    {
                        return false;
                    }
                    if find_direct_path(grid, a.0, e.0)
                        && find_direct_path(grid, b.0, d.0)
                        && find_direct_path(grid, e.0, f.0)
                        && find_direct_path(grid, g.0, h.0)
                    {
                        return false;
                    }
                }
            }
            if set.len() < 5 {
                if test_small_components && !test_component(&grid, &set) {
                    return false;
                }
            }

            if set.len() == 2 {
                small_components.push(set.into_iter().next().unwrap());
            }
        }
    }
    return true;

    if small_components.is_empty() {
        return true;
    }

    fn fill_small(grid: &mut Grid, pos: Position2D) {
        assert_eq!(grid.get_force(pos), b'.');
        let edges = [
            (pos.left(), get_edge(grid, pos.left(), SourceDir::Right)),
            (pos.right(), get_edge(grid, pos.right(), SourceDir::Left)),
            (pos.up(), get_edge(grid, pos.up(), SourceDir::Down)),
            (pos.down(), get_edge(grid, pos.down(), SourceDir::Up)),
        ];

        let mut it = edges.iter().filter(|(_, e)| e.connected());
        let (src, _) = it.next().unwrap();
        if let Some((dst, _)) = it.next() {
            // second piece
            grid.set(pos, get_connect_piece(*src, pos, *dst));
        } else {
            // first piece
            let mut it = edges.iter().filter(|(_, e)| matches!(e, Edge::None));
            let (dst, _) = it.next().unwrap();
            assert!(it.next().is_none());
            grid.set(pos, get_connect_piece(*src, pos, *dst));
            fill_small(grid, *dst);
        }
    }

    // let mut g2 = grid.clone();
    // println!("Filling {} small components", small_components.len());
    for c in small_components {
        // fill_small(&mut g2, c);
        fill_small(grid, c);
    }

    // is_valid(&mut g2, true)
    is_valid(grid, true)
}

fn test_component(grid: &Grid, component: &BTreeSet<Position2D>) -> bool {
    fn has_any_valid(grid: &mut Grid, component: &[Position2D], index: usize) -> bool {
        let Some(pos) = component.get(index) else {
            return true;
        };
        let c = grid.get_force(*pos);
        if c != b'.' {
            return has_any_valid(grid, component, index + 1);
        }

        for c in "-|JL7F"
            .bytes()
            .filter(|c| is_valid_at(&grid, *pos, *c))
            .collect::<Vec<_>>()
        {
            grid.set(*pos, c);
            let mut grid2 = grid.clone();
            while fill(&mut grid2) {}
            if is_valid(&mut grid2, false) {
                if has_any_valid(&mut grid2, component, index + 1) {
                    return true;
                }
            }
        }
        grid.set(*pos, b'.');
        false
    }

    let component = component.iter().copied().collect::<Vec<_>>();
    has_any_valid(&mut grid.clone(), &component, 0)
}

fn find_cycle(
    grid: &Grid,
    start: Position2D,
    pos: Position2D,
    last_pos: Option<Position2D>,
    visited: &mut Set<Position2D>,
) -> bool {
    if start == pos && visited.contains(&pos) {
        return true;
    }
    visited.insert(pos);
    let Some(c) = grid.get(pos) else {
        return false;
    };
    let next = match c {
        b'-' => [pos.left(), pos.right()],
        b'|' => [pos.up(), pos.down()],
        b'F' => [pos.right(), pos.down()],
        b'7' => [pos.left(), pos.down()],
        b'J' => [pos.left(), pos.up()],
        b'L' => [pos.right(), pos.up()],
        _ => return false,
    };
    let mut next = next
        .into_iter()
        .filter(|&p| last_pos.is_none() || p != last_pos.unwrap());
    find_cycle(grid, start, next.next().unwrap(), Some(pos), visited)
}

fn loop_length(grid: &Grid, mut pos: Position2D) -> Option<u64> {
    let mut length = 0;
    let start = pos;
    let mut last_pos = None;
    loop {
        let next = match grid.get_force(pos) {
            b'-' => [pos.left(), pos.right()],
            b'|' => [pos.up(), pos.down()],
            b'F' => [pos.right(), pos.down()],
            b'7' => [pos.left(), pos.down()],
            b'J' => [pos.left(), pos.up()],
            b'L' => [pos.right(), pos.up()],
            _ => return None,
        };
        let mut next = next
            .into_iter()
            .filter(|&p| last_pos.is_none() || p != last_pos.unwrap())
            .next()
            .unwrap();
        length += 1;
        if next == start {
            return Some(length);
        }
        last_pos = Some(pos);
        pos = next;
    }
}

fn find_direct_path(grid: &Grid, a: Position2D, b: Position2D) -> bool {
    fn find(
        grid: &Grid,
        target: Position2D,
        pos: Position2D,
        last_pos: Option<Position2D>,
    ) -> bool {
        if pos == target {
            return true;
        }

        let c = grid.get_force(pos);
        if c == b'.' || c == b'#' {
            return false;
        }

        let next = match c {
            b'-' => [pos.left(), pos.right()],
            b'|' => [pos.up(), pos.down()],
            b'F' => [pos.right(), pos.down()],
            b'7' => [pos.left(), pos.down()],
            b'J' => [pos.left(), pos.up()],
            b'L' => [pos.right(), pos.up()],
            _ => unreachable!(),
        };
        for next in next
            .into_iter()
            .filter(|&p| last_pos.is_none() || p != last_pos.unwrap())
        {
            if find(grid, target, next, Some(pos)) {
                return true;
            }
        }
        false
    }

    find(grid, b, a, None)
}

fn is_valid_at(grid: &Grid, pos: Position2D, c: u8) -> bool {
    let left = get_edge(grid, pos.left(), SourceDir::Right);
    let right = get_edge(grid, pos.right(), SourceDir::Left);
    let top = get_edge(grid, pos.up(), SourceDir::Down);
    let bottom = get_edge(grid, pos.down(), SourceDir::Up);

    if c == b'|' {
        if top.blocked() || bottom.blocked() {
            return false;
        }
        if left.connected() || right.connected() {
            return false;
        }
    } else if c == b'-' {
        if left.blocked() || right.blocked() {
            return false;
        }
        if top.connected() || bottom.connected() {
            return false;
        }
    } else if c == b'F' {
        if bottom.blocked() || right.blocked() {
            return false;
        }
        if left.connected() || top.connected() {
            return false;
        }
    } else if c == b'7' {
        if left.blocked() || bottom.blocked() {
            return false;
        }
        if top.connected() || right.connected() {
            return false;
        }
    } else if c == b'J' {
        if top.blocked() || left.blocked() {
            return false;
        }
        if bottom.connected() || right.connected() {
            return false;
        }
    } else if c == b'L' {
        if top.blocked() || right.blocked() {
            return false;
        }
        if left.connected() || bottom.connected() {
            return false;
        }
    }
    true
}

fn score(grid: &Grid) -> u128 {
    grid.items()
        .iter()
        .map(|(pos, c)| {
            let base: u128 = match c {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                b'.' | b'#' => return 0,
                _ => unreachable!(),
            };
            let factor = 1u128 + pos.urow() as u128 + pos.ucol() as u128 * 1000u128;
            base * factor
        })
        .sum::<u128>()
}

// 8733821035 - too low
