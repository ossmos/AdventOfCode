use crate::grid::{Cell, Grid};
use std::fs;

mod grid;

struct Coordinate {
    i: usize,
    j: usize,
}

struct Square {
    top_left: Coordinate,
    top_right: Coordinate,
    bottom_left: Coordinate,
    bottom_right: Coordinate,
}

fn read_input(filepath: &str) -> Result<Grid, Box<dyn std::error::Error>> {
    let grid_str = fs::read_to_string(filepath)?;
    Ok(Grid::try_from(grid_str.as_str())?)
}

fn get_squares(grid: &Grid) -> Vec<Square> {
    let mut squares = vec![];
    for i in 0..grid.rows {
        for j in 0..grid.columns {
            if grid.get(i, j) != Some(&Cell::Tree) {
                continue;
            }
            for k in j + 1..grid.columns {
                // get the candidates to the right
                if grid.get(i, k) != Some(&Cell::Tree) {
                    continue;
                }
                // for each candidate check the column direction
                if grid.get(i + k - j, j) != Some(&Cell::Tree) {
                    continue;
                }
                // for each remaining candidate check bottom right
                if grid.get(i + k - j, k) != Some(&Cell::Tree) {
                    continue;
                }
                squares.push(Square {
                    top_left: Coordinate { i, j },
                    top_right: Coordinate { i, j: k },
                    bottom_left: Coordinate { i: i + k - j, j },
                    bottom_right: Coordinate { i: i + k - j, j: k },
                })
            }
        }
    }
    squares
}

fn main() {
    let grid = read_input("input.txt").unwrap();
    let squares = get_squares(&grid);
    println!("Found {:?} squares.", squares.len());
}

#[cfg(test)]
mod test {
    use crate::get_squares;
    use crate::grid::Grid;

    #[test]
    fn test_grid_1() {
        let grid_str = "#...#\n.....\n.....\n.....\n#...#";
        let grid = Grid::try_from(grid_str).expect("Invalid input grid");
        let squares = get_squares(&grid);
        assert_eq!(squares.len(), 1);
    }

    #[test]
    fn test_grid_2() {
        let grid_str = ".#..#\n.....\n.....\n.#..#\n.....";
        let grid = Grid::try_from(grid_str).expect("Invalid input grid");
        let squares = get_squares(&grid);
        assert_eq!(squares.len(), 1);
    }

    #[test]
    fn test_grid_3() {
        let grid_str = ".....\n.....\n.##..\n.##..\n.....";
        let grid = Grid::try_from(grid_str).expect("Invalid input grid");
        let squares = get_squares(&grid);
        assert_eq!(squares.len(), 1);
    }

    #[test]
    fn test_grid_4() {
        let grid_str = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
        let grid = Grid::try_from(grid_str).expect("Invalid input grid");
        let squares = get_squares(&grid);
        assert_eq!(squares.len(), 1);
    }

    #[test]
    fn test_grid_5() {
        let grid_str = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        let grid = Grid::try_from(grid_str).expect("Invalid input grid");
        let squares = get_squares(&grid);
        assert_eq!(squares.len(), 5);
    }

    #[test]
    fn test_grid_6() {
        let grid_str = "#####\n#####\n#####\n#####\n#####";
        let grid = Grid::try_from(grid_str).expect("Invalid input grid");
        let squares = get_squares(&grid);
        assert_eq!(squares.len(), 30);
    }
}
