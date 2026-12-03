use aoc2026::Set;
use aoc2026::grid::Grid;
use aoc2026::vector::Position2D;

fn main() -> anyhow::Result<()> {
    let input = std::fs::read_to_string("input.txt")?;
    let grid = Grid::from_str(&input);

    let mut squares = Set::default();
    for (pos, c) in grid.items() {
        if c == b'#' {
            count_rotated_square(&grid, pos, &mut squares);
        }
    }
    println!("{}", squares.len());

    Ok(())
}

fn part1(grid: &Grid) {
    let mut squares = 0;
    for (pos, c) in grid.items() {
        if c == b'#' {
            let remaining = grid.width().saturating_sub(pos.ucol());
            for n in 1..remaining {
                if grid.get_force(pos.right_n(n as isize)) == b'#' && has_square(&grid, pos, n) {
                    squares += 1;
                }
            }
        }
    }
    println!("{squares}");
}

fn count_rotated_square(grid: &Grid, pos: Position2D, squares: &mut Set<Vec<Position2D>>) {
    for row in pos.row()..grid.height() as isize {
        for col in pos.col()..grid.width() as isize {
            let pos2 = Position2D::new(row, col);
            if pos2 == pos {
                continue;
            }
            let diff_col = pos2.col().saturating_sub(pos.col());
            let diff_row = pos2.row().saturating_sub(pos.row());

            if grid.get_force(pos2) == b'#' {
                let pos3 = pos2.down_n(diff_col).left_n(diff_row);
                if grid.get(pos3) == Some(b'#') {
                    let pos4 = pos3.left_n(diff_col).up_n(diff_row);
                    if grid.get(pos4) == Some(b'#') {
                        assert_ne!(pos, pos2);
                        assert_ne!(pos2, pos3);
                        assert_ne!(pos3, pos4);

                        let mut input = vec![pos, pos2, pos3, pos4];
                        input.sort();
                        squares.insert(input);
                    }
                }
            }
        }
    }
}

fn has_square(grid: &Grid, pos: Position2D, n: usize) -> bool {
    assert!(n > 0);
    if grid.get(pos) != Some(b'#') {
        return false;
    }

    let right = pos.with_col((pos.ucol() + n) as isize);
    if grid.get(right) != Some(b'#') {
        return false;
    }

    let down = pos.with_row((pos.urow() + n) as isize);
    if grid.get(down) != Some(b'#') {
        return false;
    }
    if grid.get(Position2D::new(down.row, right.col)) != Some(b'#') {
        return false;
    }
    true
}

// 3738 too high
