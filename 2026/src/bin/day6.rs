use aoc2026::{Map, Set, StrExt};
use z3::SatResult;

#[derive(Default)]
struct Graph {
    edges: Map<u32, Set<u32>>,
}

impl Graph {
    fn insert(&mut self, a: u32, b: u32) {
        assert_ne!(a, b);
        let set_a = self.edges.entry(a).or_default();
        set_a.insert(b);
        assert!(set_a.len() <= 4);

        let set_b = self.edges.entry(b).or_default();
        set_b.insert(a);
        assert!(set_b.len() <= 4);
    }

    fn remove(&mut self, a: u32) {
        let neighbours = self.edges.remove(&a).unwrap();
        for n in neighbours {
            assert!(self.edges.get_mut(&n).unwrap().remove(&a));
        }
    }

    fn shortest_path(&self, a: u32, b: u32) -> Vec<u32> {
        let path = pathfinding::prelude::bfs(
            &a,
            |v| {
                self.edges
                    .get(v)
                    .unwrap()
                    .iter()
                    .copied()
                    .collect::<Vec<_>>()
            },
            |&v| v == b,
        )
        .unwrap();
        path
    }
}

fn main() -> anyhow::Result<()> {
    let input = std::fs::read_to_string("input.txt")?;
    let mut graph = Graph::default();
    for line in input.lines() {
        let (id, edges) = line.split_once("-").unwrap();
        let id = id.to_u32();
        for edge in edges.split(",").map(|v| v.to_u32()) {
            graph.insert(id, edge);
        }
    }

    let solver = z3::Solver::new();
    let r1 = z3::ast::Int::new_const("r1");
    let c1 = z3::ast::Int::new_const("c1");
    let r2 = z3::ast::Int::new_const("r2");
    let c2 = z3::ast::Int::new_const("c2");
    let r3 = z3::ast::Int::new_const("r3");
    let c3 = z3::ast::Int::new_const("c3");

    solver.assert(r1.eq(47));
    solver.assert(c1.eq(30));
    solver.assert(r2.eq(29));
    solver.assert(c2.eq(59));
    solver.assert(r3.eq(56));
    solver.assert(c3.eq(35));
    // solver.assert(r1.eq(11));
    // solver.assert(c1.eq(20));
    // solver.assert(r2.eq(10));
    // solver.assert(c2.eq(22));
    // solver.assert(r3.eq(12));
    // solver.assert(c3.eq(20));

    let target = 2026;

    let mut positions = Map::default();
    positions.insert(1, (r1, c1));
    positions.insert(2, (r2, c2));
    positions.insert(3, (r3, c3));
    positions.insert(
        target,
        (
            z3::ast::Int::new_const(format!("r{target}")),
            z3::ast::Int::new_const(format!("c{target}")),
        ),
    );

    let mut visited = Set::default();
    let mut mark_visited = |mut a, mut b| {
        assert_ne!(a, b);
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        visited.insert((a, b))
    };

    for start in [1, 2, 3, target] {
        for &dest in graph.edges.keys() {
            if dest == start {
                continue;
            }
            if !mark_visited(start, dest) {
                continue;
            }

            let path = graph.shortest_path(start, dest);

            for (length, dest) in path.iter().enumerate().skip(1) {
                let length = length as u64;
                // println!("{start} -> {dest}: {length}");
                positions.entry(*dest).or_insert_with(|| {
                    (
                        z3::ast::Int::new_const(format!("r{dest}")),
                        z3::ast::Int::new_const(format!("c{dest}")),
                    )
                });
                let dest = &positions[dest];
                let expr_row = &dest.0 - &positions[&start].0;
                let expr_row = expr_row.ge(0).ite(&expr_row, &expr_row.unary_minus());
                let expr_col = &dest.1 - &positions[&start].1;
                let expr_col = expr_col.ge(0).ite(&expr_col, &expr_col.unary_minus());

                let expr = (expr_row + expr_col).eq(length);
                solver.assert(expr);
            }
        }
    }

    println!("Encoded");

    let res = solver.check();
    assert!(matches!(res, SatResult::Sat));
    let model = solver.get_model().unwrap();

    let row = model
        .eval(&positions[&target].0, true)
        .unwrap()
        .as_u64()
        .unwrap();
    let col = model
        .eval(&positions[&target].1, true)
        .unwrap()
        .as_u64()
        .unwrap();
    println!("{row},{col}");

    Ok(())
}

fn part1(mut graph: Graph) {
    while graph.edges.len() > 1 {
        let to_remove = graph
            .edges
            .iter()
            .filter_map(|(k, v)| if v.len() == 4 { None } else { Some(*k) })
            .collect::<Vec<_>>();
        for n in to_remove {
            graph.remove(n);
        }
    }
    println!("{}", graph.edges.keys().next().unwrap());
}

// 46,54 -> no
