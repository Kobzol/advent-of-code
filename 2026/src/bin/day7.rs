use aoc2026::grid::Grid;
use aoc2026::vector::Position2D;
use aoc2026::{Map, Set};
// use image::Rgb;
use std::assert_matches;
use z3::SatResult;
use z3::ast::Real;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Position {
    At(Position2D),
    RelativeTo { point: String, offset: Position2D },
    Between(String, String),
}

fn main() -> anyhow::Result<()> {
    let input = std::fs::read_to_string("input.txt")?;
    let mut points: Map<String, Vec<Position>> = Map::default();
    for line in input.lines() {
        let mut it = line.split(" ");
        let name = it.next().unwrap().to_string();
        it.next().unwrap(); // is

        fn parse_position(text: &str) -> Position2D {
            let (x, y) = text.split_once(",").unwrap();
            Position2D::new(x.parse().unwrap(), y.parse().unwrap())
        }

        let data = it.next().unwrap();
        let point = match data {
            "at" => Position::At(parse_position(it.next().unwrap())),
            "between" => {
                let a = it.next().unwrap();
                let b = it.skip(1).next().unwrap();
                Position::Between(a.to_string(), b.to_string())
            }
            pos => {
                let offset = parse_position(pos);
                it.next().unwrap();
                Position::RelativeTo {
                    point: it.next().unwrap().to_string(),
                    offset,
                }
            }
        };
        points.entry(name).or_default().push(point);
        // let mut old = points.remove(&name);
        // let new = match (old.as_ref().map(|v| v.as_slice()), point.clone()) {
        //     (None, pos) => vec![pos],
        //     (Some(&[Position::At(pos)]), _) => vec![Position::At(pos)],
        //     (Some(_), Position::At(pos)) => vec![Position::At(pos)],
        //     (Some(_), b) => {
        //         old.as_mut().unwrap().push(b);
        //         old.unwrap()
        //     }
        // };
        // points.insert(name, new);
    }
    // points
    //     .values_mut()
    //     .for_each(|points| points.sort_unstable());

    let keys = points.keys().cloned().collect::<Vec<_>>();
    // for key in &keys {
    //     eval(&mut points, &key);
    // }

    let solver = z3::Solver::new();
    // let solver = z3::Optimize::new();
    let mut exprs = Map::default();

    let get_expr = |exprs: &mut Map<String, (z3::ast::Real, z3::ast::Real)>, name: &str| {
        exprs
            .entry(name.to_string())
            .or_insert_with(|| {
                (
                    z3::ast::Real::new_const(format!("{name}_row")),
                    z3::ast::Real::new_const(format!("{name}_col")),
                )
            })
            .clone()
    };

    let mut encode = |name: &str, pos: &Position| {
        let (row, col) = get_expr(&mut exprs, name);
        match pos {
            Position::At(pos) => {
                solver.assert(row.eq(Real::from_int(&(pos.row() as i64).into())));
                solver.assert(col.eq(Real::from_int(&(pos.col() as i64).into())));
            }
            Position::RelativeTo { point, offset } => {
                let (row2, col2) = get_expr(&mut exprs, &point);
                solver.assert(row.eq(row2 + Real::from_int(&(offset.row() as i64).into())));
                solver.assert(col.eq(col2 + Real::from_int(&(offset.col() as i64).into())));
            }
            Position::Between(a, b) => {
                let (row_a, col_a) = get_expr(&mut exprs, &a);
                let (row_b, col_b) = get_expr(&mut exprs, &b);
                let row_sum = row_a + row_b;
                let col_sum = col_a + col_b;
                solver.assert(row.eq(row_sum / Real::from_int(&2.into())));
                solver.assert(col.eq(col_sum / Real::from_int(&2.into())));
            }
        }
    };

    let mut interesting = Set::default();
    interesting.insert("X");

    loop {
        let len = interesting.len();
        for name in interesting.clone().iter() {
            let Some(positions) = points.get(*name) else {
                continue;
            };
            for pos in positions {
                match pos {
                    Position::At(_) => {}
                    Position::RelativeTo { point, .. } => {
                        interesting.insert(point.as_str());
                    }
                    Position::Between(a, b) => {
                        interesting.insert(a.as_str());
                        interesting.insert(b.as_str());
                    }
                }
            }
        }
        for (name, positions) in &points {
            for pos in positions {
                match pos {
                    Position::At(_) => {}
                    Position::RelativeTo { point, .. } => {
                        if interesting.contains(point.as_str()) {
                            interesting.insert(name);
                        }
                    }
                    Position::Between(a, b) => {
                        if interesting.contains(a.as_str()) {
                            interesting.insert(name);
                        }
                        if interesting.contains(b.as_str()) {
                            interesting.insert(name);
                        }
                    }
                }
            }
        }

        if interesting.len() == len {
            break;
        }
    }
    println!("interesting: {}", interesting.len());
    let interesting = interesting
        .into_iter()
        .map(|v| v.to_string())
        .collect::<Set<_>>();

    for (name, positions) in &points {
        for pos in positions {
            encode(&name, pos);
        }
    }
    let (row_x, col_x) = get_expr(&mut exprs, "X");

    let points_2d = points
        .clone()
        .into_iter()
        .filter_map(|(k, v)| {
            v.iter()
                .find_map(|p| match p {
                    Position::At(pos) => Some(*pos),
                    _ => None,
                })
                .map(|v| (k, v))
        })
        .collect::<Map<_, _>>();

    let min_row = points_2d.values().map(|v| v.urow()).min().unwrap();
    let max_row = points_2d.values().map(|v| v.urow()).max().unwrap();
    let min_col = points_2d.values().map(|v| v.ucol()).min().unwrap();
    let max_col = points_2d.values().map(|v| v.ucol()).max().unwrap();
    let width = (max_col - min_col) + 1;
    let height = (max_row - min_row) + 1;

    println!("width={width} height={height}");

    let points_normalized = points_2d
        .into_iter()
        .map(|(k, v)| {
            (
                k,
                Position2D::new((v.urow() - min_row) as isize, (v.ucol() - min_col) as isize),
            )
        })
        .collect::<Map<_, _>>();

    let mut grid = Grid::from_rows(vec![vec![b' '; width]; height]);
    /*let mut img = image::RgbImage::from_fn(width as u32, height as u32, |_, _| Rgb([0, 0, 0]));
    for pos in points_normalized.values() {
        for x in grid.neighbour_positions_4(*pos) {
            img.put_pixel(x.ucol() as u32, x.urow() as u32, Rgb([255, 255, 255]));
            for y in grid.neighbour_positions_4(x) {
                img.put_pixel(y.ucol() as u32, y.urow() as u32, Rgb([255, 255, 255]));
            }
        }
        img.put_pixel(pos.ucol() as u32, pos.urow() as u32, Rgb([255, 255, 255]));
    }*/

    // solver.minimize(&row_x);
    // solver.minimize(&col_x);
    loop {
        let res = solver.check();
        assert_matches!(res, SatResult::Sat);
        let model = solver.get_model().unwrap();
        let row = model.eval(&row_x, true).unwrap().as_rational().unwrap().0;
        let col = model.eval(&col_x, true).unwrap().as_rational().unwrap().0;
        solver.assert(row_x.ne(Real::from_int(&row.into())));
        solver.assert(col_x.ne(Real::from_int(&col.into())));

        let row_norm = row - min_row as i64;
        let col_norm = col - min_col as i64;

        // let mut img2 = img.clone();
        // for r in -10..10i32 {
        //     for c in -10..10i32 {
        //         img2.put_pixel(
        //             ((col as i32 - min_col as i32) + c) as u32,
        //             ((row as i32 - min_row as i32) + r) as u32,
        //             Rgb([255, 0, 0]),
        //         );
        //     }
        // }

        // std::fs::create_dir_all("imgs")?;
        // img2.save(format!("imgs/out-{row}-{col}.png"))?;

        if check_solution(points.clone(), Position2D::new(row as isize, col as isize)) {
            println!("FOUND SOLUTION");
            println!("{row},{col}");
        }
    }

    // let points = points
    //     .into_iter()
    //     .filter_map(|(k, v)| match v.as_slice() {
    //         &[Position::At(pos)] => Some((k, pos)),
    //         _ => None,
    //     })
    //     .collect::<Map<_, _>>();

    // let min_row = points.values().map(|v| v.urow()).min().unwrap();
    // let max_row = points.values().map(|v| v.urow()).max().unwrap();
    // let min_col = points.values().map(|v| v.ucol()).min().unwrap();
    // let max_col = points.values().map(|v| v.ucol()).max().unwrap();
    // let width = (max_col - min_col) + 1;
    // let height = (max_row - min_row) + 1;
    // println!("width={width} height={height}");

    // let points = points
    //     .into_iter()
    //     .map(|(k, v)| {
    //         (
    //             k,
    //             Position2D::new((v.urow() - min_row) as isize, (v.ucol() - min_col) as isize),
    //         )
    //     })
    //     .collect::<Map<_, _>>();

    // let mut grid = Grid::from_rows(vec![vec![b' '; width]; height]);
    // for pos in points.values() {
    //     grid.set(*pos, b'x');
    // }
    //
    // let mut img = image::RgbImage::from_fn(width as u32, height as u32, |_, _| Rgb([0, 0, 0]));
    // for pos in points.values() {
    //     for x in grid.neighbour_positions_4(*pos) {
    //         img.put_pixel(x.ucol() as u32, x.urow() as u32, Rgb([255, 255, 255]));
    //         for y in grid.neighbour_positions_4(x) {
    //             img.put_pixel(y.ucol() as u32, y.urow() as u32, Rgb([255, 255, 255]));
    //         }
    //     }
    //     img.put_pixel(pos.ucol() as u32, pos.urow() as u32, Rgb([255, 255, 255]));
    // }
    // img.save("out.png")?;

    // println!("{grid}");

    Ok(())
}

fn check_solution(mut points: Map<String, Vec<Position>>, x: Position2D) -> bool {
    println!("Checking X=({x})");
    points.insert("X".to_string(), vec![Position::At(x)]);

    let mut interesting = Set::default();
    interesting.insert("X");

    loop {
        let len = interesting.len();
        for name in interesting.clone().iter() {
            let Some(positions) = points.get(*name) else {
                continue;
            };
            for pos in positions {
                match pos {
                    Position::At(_) => {}
                    Position::RelativeTo { point, .. } => {
                        interesting.insert(point.as_str());
                    }
                    Position::Between(a, b) => {
                        interesting.insert(a.as_str());
                        interesting.insert(b.as_str());
                    }
                }
            }
        }
        for (name, positions) in &points {
            for pos in positions {
                match pos {
                    Position::At(_) => {}
                    Position::RelativeTo { point, .. } => {
                        if interesting.contains(point.as_str()) {
                            interesting.insert(name);
                        }
                    }
                    Position::Between(a, b) => {
                        if interesting.contains(a.as_str()) {
                            interesting.insert(name);
                        }
                        if interesting.contains(b.as_str()) {
                            interesting.insert(name);
                        }
                    }
                }
            }
        }

        if interesting.len() == len {
            break;
        }
    }
    println!("interesting: {}", interesting.len());
    let interesting = interesting
        .into_iter()
        .map(|v| v.to_string())
        .collect::<Set<_>>();

    let mut matched = 0;
    for key in &interesting {
        if points.get(key).is_none() {
            continue;
        }
        if eval(&mut points, &key).is_some() {
            matched += 1;
        }
    }
    println!("matched {matched}");
    assert!(matched == 95);
    matched == interesting.len()
}

fn eval(points: &mut Map<String, Vec<Position>>, name: &str) -> Option<Position2D> {
    let Some(positions) = points.get(name).cloned() else {
        return None;
    };
    let mut ret = None;
    for position in &positions {
        match position {
            Position::At(pos) => return Some(*pos),
            Position::RelativeTo { point, offset } => {
                let Some(other) = eval(points, &point) else {
                    continue;
                };
                let other = other + *offset;
                if !positions.iter().any(|p| matches!(p, Position::At(_))) {
                    // println!("found {name}");
                    points.get_mut(name).unwrap().push(Position::At(other));
                }
                if let Some(x) = ret {
                    assert_eq!(x, other);
                }
                ret = Some(other);
            }
            Position::Between(a, b) => {
                let Some(a) = eval(points, &a) else {
                    continue;
                };
                let Some(b) = eval(points, &b) else {
                    continue;
                };
                let row = a.urow() + b.urow();
                assert_eq!(row % 2, 0);
                let col = a.ucol() + b.ucol();
                assert_eq!(col % 2, 0);
                let position = Position2D::new((row / 2) as isize, (col / 2) as isize);

                if !positions.iter().any(|p| matches!(p, Position::At(_))) {
                    points.get_mut(name).unwrap().push(Position::At(position));
                    // println!("found {name}");
                }
                ret = Some(position);
                if let Some(x) = ret {
                    assert_eq!(x, position);
                }
            }
        }
    }
    ret
}

// 6052,8912 -> wrong
// 12074,15884 -> wrong
// 12069,15908 -> wrong
// 12057,15902 -> wrong
// 12039,15881 -> wrong
// 12117,15959 -> wrong
/*
Checking X=((12051, 15883))
Checking X=((12052, 15882))
Checking X=((12053, 15881))
Checking X=((12068, 15885))
Checking X=((12067, 15886))
Checking X=((12069, 15887))
Checking X=((12070, 15888))
Checking X=((12071, 15889))
Checking X=((12072, 15890))
Checking X=((12073, 15891))
Checking X=((12066, 15892))
Checking X=((12065, 15893))
Checking X=((12064, 15894))
Checking X=((12063, 15895))
Checking X=((12062, 15910))
Checking X=((12061, 15911))
Checking X=((12060, 15909))
Checking X=((12059, 15908))
Checking X=((12058, 15907))
Checking X=((12057, 15906))
Checking X=((12056, 15905))
Checking X=((12055, 15904))
Checking X=((12054, 15903))
Checking X=((12050, 15896))
Checking X=((12049, 15897))
Checking X=((12048, 15898))
Checking X=((12047, 15899))
Checking X=((12046, 15900))
Checking X=((12045, 15902))
Checking X=((12044, 15901))
Checking X=((12043, 15912))
Checking X=((12042, 15913))
Checking X=((12041, 15914))
Checking X=((12040, 15915))
Checking X=((12039, 15916))
Checking X=((12075, 15917))
Checking X=((12076, 15918))
Checking X=((12077, 15919))
Checking X=((12078, 15920))
Checking X=((12079, 15921))
Checking X=((12080, 15922))
Checking X=((12081, 15923))
Checking X=((12082, 15924))
Checking X=((12083, 15925))
Checking X=((12084, 15926))
Checking X=((12085, 15927))
Checking X=((12086, 15928))
Checking X=((12087, 15929))
Checking X=((12088, 15930))
Checking X=((12089, 15931))
Checking X=((12090, 15932))
Checking X=((12091, 15933))
Checking X=((12092, 15934))
Checking X=((12093, 15935))
Checking X=((12094, 15936))
Checking X=((12095, 15937))
Checking X=((12096, 15938))
Checking X=((12097, 15939))
Checking X=((12098, 15940))
Checking X=((12099, 15941))
Checking X=((12100, 15942))
Checking X=((12101, 15943))
Checking X=((12102, 15944))
Checking X=((12103, 15945))
Checking X=((12104, 15946))
Checking X=((12105, 15947))
Checking X=((12106, 15948))
Checking X=((12107, 15949))
Checking X=((12108, 15950))
Checking X=((12109, 15951))
Checking X=((12110, 15952))
Checking X=((12111, 15953))
Checking X=((12112, 15954))
Checking X=((12113, 15955))
Checking X=((12114, 15956))
Checking X=((12115, 15957))
Checking X=((12116, 15958))
Checking X=((12117, 15959))
 */
