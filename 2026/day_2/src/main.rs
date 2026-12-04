use std::collections::HashMap;
use std::fs;

#[derive(Debug, Eq, PartialEq, Hash)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = ();
    fn try_from(input: char) -> Result<Self, Self::Error> {
        match input {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(()),
        }
    }
}

//const PATTERN: [Waypoint; 6] = [
//    Waypoint::Red,
//    Waypoint::Orange,
//    Waypoint::Yellow,
//    Waypoint::Green,
//    Waypoint::Blue,
//    Waypoint::Violet,
//];

fn build_pattern_map() -> HashMap<Waypoint, i32> {
    HashMap::from([
        (Waypoint::Red, 0),
        (Waypoint::Orange, 1),
        (Waypoint::Yellow, 2),
        (Waypoint::Green, 3),
        (Waypoint::Blue, 4),
        (Waypoint::Violet, 5),
    ])
}

fn calculate_step_distance(
    pos: &Waypoint,
    target: &Waypoint,
    pattern_map: &HashMap<Waypoint, i32>,
) -> Result<i32, &'static str> {
    if pos == target {
        return Ok(pattern_map.len() as i32);
    }
    let a = pattern_map.get(pos).ok_or("Unable to get position")?;
    let b = pattern_map.get(target).ok_or("Unable to get target")?;
    Ok((b - a).rem_euclid(pattern_map.len() as i32))
}

fn calculate_path_length(
    start: &Waypoint,
    steps: &[Waypoint],
    pattern_map: &HashMap<Waypoint, i32>,
) -> Result<i32, &'static str> {
    let mut pos = start;
    let mut distance = 0;
    for step in steps {
        distance += calculate_step_distance(pos, step, pattern_map)?;
        pos = step;
    }
    Ok(distance)
}

fn read_input(filepath: &str) -> std::io::Result<Vec<Waypoint>> {
    Ok(fs::read_to_string(filepath)?
        .chars()
        .filter_map(|c| Waypoint::try_from(c).ok())
        .collect())
}

fn maximize_path_length(
    start: &Waypoint,
    program: &[Waypoint],
    pattern_map: &HashMap<Waypoint, i32>,
) -> Vec<Waypoint> {
    todo!()
}

fn main() {
    let pattern_map = build_pattern_map();
    let program = read_input("input.txt").expect("Unable to open file.");
    let start = Waypoint::Red;
    let path_length =
        calculate_path_length(&start, &program, &pattern_map).expect("Invalid program input");
    println!("Distance Travelled: {}", path_length);
}

#[cfg(test)]
mod test {
    use super::{build_pattern_map, calculate_path_length, Waypoint};

    #[test]
    fn test_try_from() {
        let input = "roycr";
        let conversion: Vec<Waypoint> = input
            .chars()
            .filter_map(|c| Waypoint::try_from(c).ok())
            .collect();
        assert_eq!(conversion.len(), 4);
        assert!(conversion[0] == Waypoint::Red);
        assert!(conversion[1] == Waypoint::Orange);
        assert!(conversion[2] == Waypoint::Yellow);
        assert!(conversion[3] == Waypoint::Red);
    }

    #[test]
    fn test_program_one() {
        let pattern_map = build_pattern_map();
        let program: Vec<Waypoint> = "roygbv"
            .chars()
            .filter_map(|c| Waypoint::try_from(c).ok())
            .collect();
        let start = Waypoint::Red;
        let distance =
            calculate_path_length(start, &program, &pattern_map).expect("Invalid path input");
        assert_eq!(distance, 11);
    }

    #[test]
    fn test_program_two() {
        let pattern_map = build_pattern_map();
        let program: Vec<Waypoint> = "vbgyor"
            .chars()
            .filter_map(|c| Waypoint::try_from(c).ok())
            .collect();
        let start = Waypoint::Red;
        let distance =
            calculate_path_length(start, &program, &pattern_map).expect("Invalid path input");
        assert_eq!(distance, 30);
    }

    #[test]
    fn test_program_three() {
        let pattern_map = build_pattern_map();
        let program: Vec<Waypoint> = "vvvvvv"
            .chars()
            .filter_map(|c| Waypoint::try_from(c).ok())
            .collect();
        let start = Waypoint::Red;
        let distance =
            calculate_path_length(start, &program, &pattern_map).expect("Invalid path input");
        assert_eq!(distance, 35);
    }
}
