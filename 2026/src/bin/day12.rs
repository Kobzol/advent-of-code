use aoc2026::grid::Grid;
use aoc2026::vector::Position2D;
use aoc2026::{Map, to_char};
use itertools::Itertools;
use std::cmp::Reverse;

struct Room {
    recursive: Grid,
    mundane: Grid,
}

struct Rooms {
    rooms: Map<u8, Room>,
    dimension: usize,
}

impl Rooms {
    fn up(&self) -> Position2D {
        Position2D::new(0, (self.dimension / 2) as isize)
    }

    fn left(&self) -> Position2D {
        Position2D::new((self.dimension / 2) as isize, 0)
    }

    fn right(&self) -> Position2D {
        Position2D::new((self.dimension / 2) as isize, (self.dimension - 1) as isize)
    }

    fn down(&self) -> Position2D {
        Position2D::new((self.dimension - 1) as isize, (self.dimension / 2) as isize)
    }
}

fn main() -> anyhow::Result<()> {
    let input = std::fs::read_to_string("input.txt")?;
    let mut rooms = Map::default();
    let mut room_name = None;
    let mut recursive = String::new();
    let mut mundane = String::new();
    let mut dimension = None;

    #[derive(PartialEq, Eq, Debug)]
    enum State {
        ParsingName,
        ParsingRecursive,
        ParsingMundane,
    }

    let mut state = State::ParsingName;

    for line in input.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix("Room \"") {
            assert_eq!(state, State::ParsingName);
            if let Some(room) = room_name {
                assert_eq!(recursive.len(), mundane.len());
                rooms.insert(
                    room,
                    Room {
                        recursive: Grid::from_str(&recursive),
                        mundane: Grid::from_str(&mundane),
                    },
                );
                recursive.clear();
                mundane.clear();
            }
            room_name = Some(name.bytes().next().unwrap());
            state = State::ParsingRecursive;
        } else if line.is_empty() {
            if state == State::ParsingRecursive && !recursive.is_empty() {
                state = State::ParsingMundane;
            } else if state == State::ParsingMundane && !mundane.is_empty() {
                state = State::ParsingName;
            }
        } else {
            let grid = if state == State::ParsingRecursive {
                &mut recursive
            } else if state == State::ParsingMundane {
                &mut mundane
            } else {
                continue;
            };
            grid.push_str(&line);
            if let Some(d) = dimension {
                assert_eq!(d, line.len());
            } else {
                dimension = Some(line.len());
            }
            grid.push('\n');
        }
    }
    rooms.insert(
        room_name.unwrap(),
        Room {
            recursive: Grid::from_str(&recursive),
            mundane: Grid::from_str(&mundane),
        },
    );
    for g in rooms.values() {
        for pos in [
            Position2D::new(0, (g.mundane.width() / 2) as isize),
            Position2D::new(
                g.mundane.last_row() as isize,
                (g.mundane.width() / 2) as isize,
            ),
            Position2D::new((g.mundane.height() / 2) as isize, 0),
            Position2D::new(
                (g.mundane.height() / 2) as isize,
                g.mundane.last_col() as isize,
            ),
        ] {
            assert_eq!(g.mundane.get_force(pos), b'.');
        }
    }

    let rooms = Rooms {
        rooms,
        dimension: dimension.unwrap(),
    };

    let grid = &rooms.rooms[&b'T'].recursive;
    let grid = expand(grid, &rooms.rooms, true);
    let grid = expand(&grid, &rooms.rooms, false);
    // println!("{grid}");
    let cost = shortest_path_to_edges(&grid, Position2D::new((grid.height() / 2) as isize, 0))
        .into_iter()
        .next()
        .unwrap()
        .1;
    println!("{cost}");

    // return Ok(());

    let mut cache = Map::default();
    let start_level = 9;
    let paths = find_path(b'T', &rooms, rooms.left(), start_level, &mut cache);
    // let mut paths = paths
    //     .into_iter()
    //     .flat_map(|(p, p2, c)| {
    //         shortest_paths(&rooms.rooms[&t_baseline.get_force(p)].mundane, p2)
    //             .into_iter()
    //             .filter(|(p, _)| p.ucol() == rooms.dimension - 1)
    //             .map(move |(p, c2)| (p, c + c2))
    //     })
    //     .collect::<Vec<_>>();
    let mut paths = paths
        .into_iter()
        .filter(|(p, _)| p.ucol() == rooms.dimension - 1)
        .collect::<Vec<_>>();
    eprintln!("Paths={paths:?}");
    assert_eq!(paths.len(), 1);
    let path = &paths[0];
    println!("{}: {}", path.0, path.1);

    Ok(())
}

fn find_path(
    room: u8,
    rooms: &Rooms,
    start: Position2D,
    level: u32,
    cache: &mut Map<(u8, u32, Position2D), Vec<(Position2D, u64)>>,
) -> Vec<(Position2D, u64)> {
    assert!(
        start == rooms.left()
            || start == rooms.up()
            || start == rooms.down()
            || start == rooms.right(),
        "Found {start} at an unexpected location"
    );

    if let Some(paths) = cache.get(&(room, level, start)) {
        return paths.clone();
    }

    // eprintln!("c={}, p={start}, level={level}", to_char(room));

    if level == 0 {
        let paths = shortest_path_to_edges(&rooms.rooms[&room].mundane, start);
        // assert!(paths.len() > 0 && paths.len() <= 3);
        cache.insert((room, level, start), paths.clone());
        // eprintln!("{paths:?}");
        return paths;
    }
    let recursive = &rooms.rooms[&room].recursive;
    let paths = pathfinding::prelude::dijkstra_all(&(start, start), |&(pos, relative_pos)| {
        let Some(c) = recursive.get(pos) else {
            // Final position, or left
            return vec![];
        };
        let paths = find_path(c, rooms, relative_pos, level - 1, cache);
        paths
            .into_iter()
            .map(move |(inner_pos, c)| {
                let next_pos = if inner_pos.urow() == 0 {
                    (pos.up(), rooms.down())
                } else if inner_pos.ucol() == recursive.last_col() {
                    (pos.right(), rooms.left())
                } else if inner_pos.urow() == recursive.last_row() {
                    (pos.down(), rooms.up())
                } else if inner_pos.ucol() == 0 {
                    (pos.left(), rooms.right())
                } else {
                    eprintln!("{}: {pos}, {inner_pos}, {c}", to_char(room));
                    unreachable!()
                };
                (next_pos, c + 1)
            })
            .collect()
    });
    let paths = paths
        .into_iter()
        .filter_map(|((pos, _inner_pos), (_, cost))| {
            if pos == rooms.up().up() {
                Some((rooms.up(), cost - 1))
            } else if pos == rooms.right().right() {
                Some((rooms.right(), cost - 1))
            } else if pos == rooms.down().down() {
                Some((rooms.down(), cost - 1))
            } else if pos == rooms.left().left() {
                Some((rooms.left(), cost - 1))
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    cache.insert((room, level, start), paths.clone());
    // eprintln!("{paths:?}");
    paths
}

fn expand(grid: &Grid, rooms: &Map<u8, Room>, recursive: bool) -> Grid {
    assert!(!rooms.contains_key(&b'_'));

    let template = rooms.values().next().unwrap();
    let width = template.mundane.width();
    let height = template.mundane.height();
    let mut rows = vec![vec![b'_'; width * grid.width()]; height * grid.height()];
    for (pos, c) in grid.items_iter() {
        let row = pos.urow();
        let col = pos.ucol();
        let grid = if recursive {
            &rooms[&c].recursive
        } else {
            &rooms[&c].mundane
        };
        for r in 0..height {
            for c in 0..width {
                rows[row * height + r][col * width + c] =
                    grid.get_force(Position2D::new(r as isize, c as isize));
            }
        }
    }

    Grid::from_rows(rows)
}

fn shortest_path_to_edges(grid: &Grid, start: Position2D) -> Vec<(Position2D, u64)> {
    assert_eq!(grid.get_force(start), b'.');
    let paths = pathfinding::prelude::dijkstra_all(&start, |&s| {
        grid.neighbour_positions_4(s)
            .filter(|&p| grid.get_force(p) == b'.')
            .map(|p| (p, 1u64))
            .collect::<Vec<_>>()
    });
    let mut paths = paths
        .into_iter()
        .filter(|(p, _)| {
            return p.urow() == 0
                || p.ucol() == 0
                || p.urow() == grid.last_row()
                || p.ucol() == grid.last_col();

            if p.urow() == 0 && p.ucol() > 0 {
                return true;
            }
            if p.urow() == grid.last_row() && p.ucol() > 0 {
                return true;
            }
            p.ucol() == grid.last_col() || p.ucol() == 0
        })
        .map(|(p, (_, c))| (p, c))
        .collect::<Vec<_>>();
    paths.sort_by_key(|(p, c)| (*c, Reverse(p.ucol())));
    paths
}
