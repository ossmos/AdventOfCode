#[derive(Debug, Eq, PartialEq)]
pub enum Cell {
    Tree,
    Ground,
}

impl TryFrom<char> for Cell {
    type Error = &'static str;

    fn try_from(c: char) -> Result<Cell, Self::Error> {
        match c {
            '#' => Ok(Cell::Tree),
            '.' => Ok(Cell::Ground),
            _ => Err("Invalid character for CellContent"),
        }
    }
}

pub struct Grid {
    cells: Vec<Cell>,
    pub rows: usize,
    pub columns: usize,
}

impl Grid {
    fn new(cells: Vec<Cell>, rows: usize, columns: usize) -> Self {
        Grid {
            cells,
            rows,
            columns,
        }
    }

    pub fn get(&self, row: usize, col: usize) -> Option<&Cell> {
        if row >= self.rows {
            return None;
        }
        if col >= self.columns {
            return None;
        }
        let idx = row * self.columns + col;
        self.cells.get(idx)
    }

    pub fn get_signed(&self, row: isize, col: isize) -> Option<&Cell> {
        if row < 0 || col < 0 {
            None
        } else {
            self.get(row as usize, col as usize)
        }
    }
}

impl TryFrom<&str> for Grid {
    type Error = &'static str;

    fn try_from(grid: &str) -> Result<Grid, Self::Error> {
        let row_length = grid.lines().next().map_or(0, |line| line.len());
        if !grid.lines().all(|line| line.len() == row_length) {
            return Err("Inhomogenuous grid shape, found rows with differing length");
        }

        let cells: Vec<Cell> = grid
            .lines()
            .flat_map(|line| line.chars())
            .map(Cell::try_from)
            .collect::<Result<_, _>>()?;
        Ok(Self {
            cells,
            rows: grid.lines().count(),
            columns: row_length,
        })
    }
}

#[cfg(test)]
mod test {
    use super::{Cell, Grid};

    #[test]
    fn parse_input() {
        let grid_str = "#..\n..#\n.#.";
        let grid = Grid::try_from(grid_str).expect("Invalid grid content string");
        assert_eq!(
            grid.cells,
            vec![
                Cell::Tree,
                Cell::Ground,
                Cell::Ground,
                Cell::Ground,
                Cell::Ground,
                Cell::Tree,
                Cell::Ground,
                Cell::Tree,
                Cell::Ground
            ]
        );
        assert_eq!(grid.rows, 3);
        assert_eq!(grid.columns, 3);
    }

    #[test]
    fn parse_empty_input() {
        let grid_str = "";
        let grid = Grid::try_from(grid_str).expect("Invalid grid content string");
        assert_eq!(grid.cells, vec![]);
        assert_eq!(grid.rows, 0);
        assert_eq!(grid.columns, 0);
    }

    #[test]
    fn parse_assymmetric_input() {
        let grid_str = "#..\n..#";
        let grid = Grid::try_from(grid_str).expect("Invalid grid content string");
        assert_eq!(
            grid.cells,
            vec![
                Cell::Tree,
                Cell::Ground,
                Cell::Ground,
                Cell::Ground,
                Cell::Ground,
                Cell::Tree
            ]
        );
        assert_eq!(grid.rows, 2);
        assert_eq!(grid.columns, 3);
    }

    #[test]
    fn parse_invalid_grid_shape() {
        let grid_str = "#..\n.#";
        let grid = Grid::try_from(grid_str);
        assert!(grid.is_err());
    }

    #[test]
    fn parse_invalid_grid_char() {
        let grid_str = "#r\n.#";
        let grid = Grid::try_from(grid_str);
        assert!(grid.is_err());
    }

    #[test]
    fn test_get_in_bounds() {
        let grid_str = "#..\n.#.\n..#";
        let grid = Grid::try_from(grid_str).expect("Invalid grid content string");
        assert_eq!(grid.get(0, 1), Some(&Cell::Ground));
        assert_eq!(grid.get(1, 1), Some(&Cell::Tree));
        assert_eq!(grid.get(2, 1), Some(&Cell::Ground));
        assert_eq!(grid.get(2, 2), Some(&Cell::Tree));
    }

    #[test]
    fn test_get_out_bounds() {
        let grid_str = "#..\n.#.\n..#";
        let grid = Grid::try_from(grid_str).expect("Invalid grid content string");
        assert_eq!(grid.get(3, 0), None);
        assert_eq!(grid.get(1, 3), None);
    }

    #[test]
    fn get_signed() {
        let grid_str = "#..\n.#.\n..#";
        let grid = Grid::try_from(grid_str).expect("Invalid grid content string");
        assert_eq!(grid.get_signed(0, 0), Some(&Cell::Tree));
        assert_eq!(grid.get_signed(-1, 0), None);
        assert_eq!(grid.get_signed(0, -1), None);
        assert_eq!(grid.get_signed(-1, -1), None);
        assert_eq!(grid.get_signed(1, 0), Some(&Cell::Ground));
        assert_eq!(grid.get_signed(3, 3), None);
    }
}
