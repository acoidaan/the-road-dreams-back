/// what there is in the squares around the eyes. Each square is asked only once, while it is near
pub struct Around<T> {
    /// how many squares to each side
    cells: i32,
    middle: (i32, i32),
    /// the square that each piece has, and what there is. They take turns, like in a ring
    known: Vec<((i32, i32), T)>,
}

impl<T: Clone> Around<T> {
    pub fn new(cells: i32, empty: T) -> Around<T> {
        let side = (cells * 2 + 1) as usize;
        // no square is there
        let nowhere = ((i32::MIN, i32::MIN), empty);
        Around {
            cells,
            middle: (0, 0),
            known: vec![nowhere; side * side],
        }
    }

    /// go where the eyes are, make says what there is in a square
    pub fn follow(&mut self, column: i32, row: i32, make: impl Fn(i32, i32) -> T) {
        self.middle = (column, row);
        for row in row - self.cells..=row + self.cells {
            for column in column - self.cells..=column + self.cells {
                let place = self.place(column, row);
                if self.known[place].0 != (column, row) {
                    self.known[place] = ((column, row), make(column, row));
                }
            }
        }
    }

    fn place(&self, column: i32, row: i32) -> usize {
        let side = self.cells * 2 + 1;
        (row.rem_euclid(side) * side + column.rem_euclid(side)) as usize
    }

    /// counted from the middle
    pub fn at(&self, right: i32, ahead: i32) -> &T {
        &self.known[self.place(self.middle.0 + right, self.middle.1 + ahead)].1
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.known.iter().map(|(_, what)| what)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_always_knows_what_is_near() {
        let mut around = Around::new(3, (0, 0));
        for (x, z) in [(0, 0), (1, 0), (1, -1), (40, -90), (38, -88), (-5, 7)] {
            around.follow(x, z, |x, z| (x, z));
            for (dx, dz) in (-3..=3).flat_map(|x| (-3..=3).map(move |z| (x, z))) {
                assert_eq!(*around.at(dx, dz), (x + dx, z + dz));
            }
            assert_eq!(around.iter().count(), 49);
        }
    }
}
