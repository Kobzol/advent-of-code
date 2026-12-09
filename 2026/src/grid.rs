use std::fmt::{Display, Formatter};

use crate::vector::Position2D;

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct Grid {
    rows: Vec<Vec<u8>>,
}

impl Grid {
    pub fn from_str(input: &str) -> Grid {
        Grid {
            rows: input.lines().map(|line| line.as_bytes().to_vec()).collect(),
        }
    }

    pub fn from_rows(rows: Vec<Vec<u8>>) -> Self {
        Self { rows }
    }

    pub fn width(&self) -> usize {
        self.rows[0].len()
    }
    pub fn height(&self) -> usize {
        self.rows.len()
    }

    pub fn into_rows(self) -> Vec<Vec<u8>> {
        self.rows
    }

    pub fn row(&self, index: usize) -> &[u8] {
        self.rows[index].as_slice()
    }

    pub fn col(&self, index: usize) -> Vec<u8> {
        let mut items = vec![];
        for row in 0..self.height() {
            items.push(self.rows[row][index]);
        }
        items
    }

    pub fn top_left(&self) -> Position2D {
        Position2D::new(0, 0)
    }

    pub fn top_right(&self) -> Position2D {
        Position2D::new(0, self.last_col() as isize)
    }

    pub fn bottom_left(&self) -> Position2D {
        Position2D::new(self.last_row() as isize, 0)
    }

    pub fn bottom_right(&self) -> Position2D {
        Position2D::new(self.last_row() as isize, self.last_col() as isize)
    }

    pub fn last_col(&self) -> usize {
        self.width().checked_sub(1).unwrap()
    }

    pub fn last_row(&self) -> usize {
        self.height().checked_sub(1).unwrap()
    }

    pub fn transpose(self) -> Self {
        let mut rows = vec![vec![b' '; self.height()]; self.width()];
        for (pos, item) in self.items() {
            rows[pos.col as usize][pos.row as usize] = item;
        }
        Self { rows }
    }

    pub fn get<P: Into<Position2D>>(&self, pos: P) -> Option<u8> {
        let Position2D { row, col } = pos.into();
        if row < 0 || col < 0 {
            return None;
        }

        self.rows
            .get(row as usize)
            .and_then(|row| row.get(col as usize).copied())
    }
    pub fn get_force<P: Into<Position2D>>(&self, pos: P) -> u8 {
        self.get(pos).unwrap()
    }

    pub fn set<P: Into<Position2D>>(&mut self, pos: P, c: u8) {
        let Position2D { row, col } = pos.into();
        if let Some(row) = self.rows.get_mut(row as usize) {
            row[col as usize] = c;
        }
    }

    pub fn swap<P1: Into<Position2D>, P2: Into<Position2D>>(&mut self, p1: P1, p2: P2) {
        let p1 = p1.into();
        let p2 = p2.into();
        let a = self.get_force(p1);
        self.set(p1, self.get_force(p2));
        self.set(p2, a);
    }

    pub fn neighbours_9<P: Into<Position2D>>(&self, pos: P) -> Vec<u8> {
        self.neighbour_positions_9(pos)
            .into_iter()
            .map(|pos| self.get_force(pos))
            .collect()
    }

    pub fn neighbour_positions_9<P: Into<Position2D>>(&self, pos: P) -> Vec<Position2D> {
        let pos = pos.into();
        let mut positions = vec![];
        for rx in -1..2 {
            for cx in -1..2 {
                if rx == 0 && cx == 0 {
                    continue;
                }

                let r = pos.row + rx;
                let c = pos.col + cx;
                if self.get((r, c)).is_some() {
                    positions.push(Position2D { row: r, col: c });
                }
            }
        }
        positions
    }

    pub fn neighbour_positions_4<P: Into<Position2D>>(
        &self,
        pos: P,
    ) -> impl Iterator<Item = Position2D> {
        const DIRS: [Position2D; 4] = [
            Position2D::new(0, 1),
            Position2D::new(1, 0),
            Position2D::new(0, -1),
            Position2D::new(-1, 0),
        ];
        let pos = pos.into();
        DIRS.into_iter().filter_map(move |dir| {
            let new_pos = pos + dir;
            if self.get(new_pos).is_some() {
                Some(new_pos)
            } else {
                None
            }
        })
    }

    pub fn for_each<F: FnMut(Position2D, u8)>(&self, mut f: F) {
        for row in 0..self.height() as isize {
            for col in 0..self.width() as isize {
                let pos = Position2D { row, col };
                f(pos, self.get_force(pos))
            }
        }
    }

    pub fn items(&self) -> Vec<(Position2D, u8)> {
        let mut items = vec![];
        self.for_each(|position, ch| {
            items.push((position, ch));
        });
        items
    }

    pub fn items_iter(&self) -> impl Iterator<Item = (Position2D, u8)> {
        let mut row = 0;
        let mut col = 0;
        std::iter::from_fn(move || {
            if row >= self.height() as isize {
                return None;
            }
            let pos = Position2D { row, col };
            let ret = (pos, self.get_force(pos));
            col += 1;
            if col == self.width() as isize {
                col = 0;
                row += 1;
            }

            Some(ret)
        })
    }

    pub fn positions(&self) -> Vec<Position2D> {
        let mut positions = vec![];
        self.for_each(|position, _| {
            positions.push(position);
        });
        positions
    }

    pub fn find_pos(&self, c: u8) -> Option<Position2D> {
        self.items()
            .iter()
            .filter(|(_, item)| *item == c)
            .map(|(pos, _)| *pos)
            .next()
    }

    pub fn contains_pos<P: Into<Position2D>>(&self, pos: P) -> bool {
        self.get(pos).is_some()
    }

    pub fn flatten(&self) -> Vec<u8> {
        let mut items = vec![];
        for (_, item) in self.items() {
            items.push(item);
        }
        items
    }
}

impl Display for Grid {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for row in &self.rows {
            writeln!(f, "{}", std::str::from_utf8(row).unwrap())?;
        }
        Ok(())
    }
}
