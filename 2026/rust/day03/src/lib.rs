use std::collections::HashMap;

struct Matrix {
    grid: HashMap<isize, Vec<char>>,
    row: isize,
    col: usize,
}

impl Matrix {
    fn new(grid: HashMap<isize, Vec<char>>) -> Self {
        assert!(!grid.is_empty());
        Self {
            grid,
            row: 0,
            col: 0,
        }
    }

    fn move_to_coords(&mut self, row: isize, col: usize) {
        self.row = row;
        self.col = col;
    }

    fn peek_at_coords(&self, row: isize, col: usize) -> Option<&char> {
        self.grid.get(&row).and_then(|r| r.get(col))
    }

    fn find_next_corner(&self, col: usize) -> Option<isize> {
        // using the current position,
        // walk forward and look for the next '#'
        // return that col position
        todo!()
    }
}

fn part1(input: HashMap<isize, Vec<char>>) {
    let mut matrix = Matrix::new(input);
    let mut distance = 0;

    // Iterate over every key in the Matrix
    for (row, cols) in &matrix.grid {
        // Get row and iterate
        for (i, col) in cols.iter().enumerate() {
            match col {
                '.' => matrix.move_to_coords(*row, i + 1),
                '#' => {
                    let next_corner = matrix.find_next_corner(i);
                    // if we have a next_corner
                    // get distance travelled
                    // peek_at_coords down (unless we walk off matrix)
                }
                _ => matrix.move_to_coords(*row + 1, 0),
            }
        }
        // Set position of row
        matrix.row = *row
        // Reset position of column
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_returns_value_at_existing_coordinates() {
        let mut input = HashMap::new();
        input.insert(4, vec!['#', '.']);
        let grid = Matrix::new(input);

        let actual = *grid.peek_at_coords(4, 1).unwrap();

        assert_eq!(actual, '.');
    }

    #[test]
    fn it_returns_none_for_non_existing_coordinates() {
        let mut input = HashMap::new();
        input.insert(4, vec!['#', '.']);
        let grid = Matrix::new(input);

        let actual = grid.peek_at_coords(4, 3);

        assert_eq!(actual, None);
    }
}
