use crate::grid::{Cell, Grid};
use std::fs;

mod grid;

struct Coordinate {
    i: usize,
    j: usize,
}

struct Vector {
    x: i32,
    y: i32,
}

impl Vector {
    pub fn rotate_90(&self) -> Vector {
        Self {
            x: self.y,
            y: -self.x,
        }
    }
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

fn get_squares_rotated(grid: &Grid) -> Vec<Square> {
    let mut squares = vec![];
    for i in 0..grid.rows {
        for j in 0..grid.columns {
            if grid.get(i, j) != Some(&Cell::Tree) {
                continue;
            }
            // look for the next tree to the right and below to form an edge
            for k in i + 1..grid.rows {
                for h in j + 1..grid.columns {
                    if grid.get(k, h) != Some(&Cell::Tree) {
                        continue;
                    }
                    // We found an edge A -> B
                    // Finding the second edge C means adding the orthogonal vector A -> B to B
                    let a_b = Vector {
                        x: k as i32 - i as i32,
                        y: h as i32 - j as i32,
                    };
                    let a_b_perp = a_b.rotate_90();
                    if grid.get_signed(
                        k as isize + a_b_perp.x as isize,
                        h as isize + a_b_perp.y as isize,
                    ) != Some(&Cell::Tree)
                    {
                        continue;
                    }
                    // Finding the third edge D means adding the orthogonal vector A -> B to A
                    if grid.get_signed(
                        i as isize + a_b_perp.x as isize,
                        j as isize + a_b_perp.y as isize,
                    ) != Some(&Cell::Tree)
                    {
                        continue;
                    }
                    squares.push(Square {
                        top_left: Coordinate { i, j },
                        top_right: Coordinate { i: k, j: h },
                        bottom_left: Coordinate {
                            i: (i as i32 + a_b_perp.x) as usize,
                            j: (j as i32 + a_b_perp.y) as usize,
                        },
                        bottom_right: Coordinate {
                            i: (k as i32 + a_b_perp.x) as usize,
                            j: (h as i32 + a_b_perp.y) as usize,
                        },
                    })
                }
            }
        }
    }
    squares
}

fn main() {
    let grid = read_input("input.txt").unwrap();
    let squares = get_squares(&grid);
    println!("Found {:?} squares.", squares.len());
    let rotated_squares = get_squares_rotated(&grid);
    println!(
        "Found {:?} squares (incl. rotated).",
        rotated_squares.len() + squares.len()
    );
}

#[cfg(test)]
mod test {
    use crate::grid::Grid;
    use crate::{get_squares, get_squares_rotated, Vector};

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

    #[test]
    fn test_grid_rotated_1() {
        let grid_str = "..#..\n.....\n#...#\n.....\n..#..";
        let grid = Grid::try_from(grid_str).expect("Invalid input grid");
        let squares = get_squares_rotated(&grid);
        assert_eq!(squares.len(), 1);
    }

    #[test]
    fn test_grid_rotated_2() {
        let grid_str = ".#...\n....#\n.....\n.....\n...#.";
        let grid = Grid::try_from(grid_str).expect("Invalid input grid");
        let squares = get_squares_rotated(&grid);
        assert_eq!(squares.len(), 0);
    }

    #[test]
    fn test_grid_rotated_3() {
        let grid_str = ".#...\n....#\n.....\n#....\n...#.";
        let grid = Grid::try_from(grid_str).expect("Invalid input grid");
        let squares = get_squares_rotated(&grid);
        assert_eq!(squares.len(), 1);
    }

    #[test]
    fn test_grid_rotated_4() {
        let grid_str = "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..";
        let grid = Grid::try_from(grid_str).expect("Invalid input grid");
        let squares = get_squares_rotated(&grid);
        assert_eq!(squares.len(), 6);
    }

    #[test]
    fn test_grid_rotated_on_non_rotated() {
        let grid_str = "#...#\n.....\n.....\n.....\n#...#";
        let grid = Grid::try_from(grid_str).expect("Invalid input grid");
        let squares = get_squares_rotated(&grid);
        assert_eq!(squares.len(), 0);
    }

    #[test]
    fn rotate_vector() {
        let v = Vector { x: 2, y: 1 };
        let v_perp = v.rotate_90();
        assert_eq!(v_perp.x, 1);
        assert_eq!(v_perp.y, -2);
    }
}
