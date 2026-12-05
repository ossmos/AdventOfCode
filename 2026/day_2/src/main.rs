use std::collections::HashMap;
use std::fs;

#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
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

fn greedy_path_length(
    start: &Waypoint,
    program: &[Waypoint],
    pattern_map: &HashMap<Waypoint, i32>,
) -> Result<Vec<Waypoint>, &'static str> {
    // iterate over all points, calculate the maximum distance
    // to a possible next waypoint and put it in the new program order
    let mut greedy_program: Vec<Waypoint> = vec![];
    let mut waypoint_cts: HashMap<Waypoint, i32> = HashMap::new();
    for wp in program {
        let wp_ct = waypoint_cts.entry(*wp).or_insert(0);
        *wp_ct += 1;
    }
    let mut pos = *start;
    loop {
        // TODO: check if the hashmap is empty
        if waypoint_cts.is_empty() {
            break;
        }
        // check distances over available waypoints
        let available_wps: Vec<Waypoint> = waypoint_cts.keys().cloned().collect();
        let distances: Vec<i32> = available_wps
            .clone()
            .into_iter()
            .map(|e| calculate_step_distance(&pos, &e, pattern_map))
            .collect::<Result<_, _>>()?; // This collects into a Result<Vec<i32>> and then unwraps it
                                         // choose maximum distance
        let argmax = distances
            .iter()
            .enumerate()
            .max_by_key(|&(_, v)| v)
            .map(|(index, _)| index)
            .unwrap();
        // remove one from the counter of that waypoint
        let furthest_wp = available_wps[argmax];
        let ct: &mut i32 = waypoint_cts.get_mut(&furthest_wp).unwrap();
        *ct -= 1;
        // remove keys in hashmap that are zero
        if *ct == 0 {
            waypoint_cts.remove(&furthest_wp);
        }
        // add waypoint to the program
        greedy_program.push(furthest_wp);
        pos = furthest_wp;
    }
    Ok(greedy_program)
}

fn main() {
    let pattern_map = build_pattern_map();
    let program = read_input("input.txt").expect("Unable to open file.");
    let start = Waypoint::Red;
    let path_length =
        calculate_path_length(&start, &program, &pattern_map).expect("Invalid program input");
    println!("Distance Travelled: {}", path_length);
    let greedy_program = greedy_path_length(&start, &program, &pattern_map).unwrap();
    let path_length = calculate_path_length(&start, &greedy_program, &pattern_map)
        .expect("Invalid program input");
    println!("Greedy Maximized Path Distance Travelled: {}", path_length);
}

#[cfg(test)]
mod test {
    use crate::greedy_path_length;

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
            calculate_path_length(&start, &program, &pattern_map).expect("Invalid path input");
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
            calculate_path_length(&start, &program, &pattern_map).expect("Invalid path input");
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
            calculate_path_length(&start, &program, &pattern_map).expect("Invalid path input");
        assert_eq!(distance, 35);
    }

    #[test]
    fn test_greedy_program_rewrite() {
        let pattern_map = build_pattern_map();
        let program: Vec<Waypoint> = "vrvbvg"
            .chars()
            .filter_map(|c| Waypoint::try_from(c).ok())
            .collect();
        let start = Waypoint::Red;
        let greedy_program = greedy_path_length(&start, &program, &pattern_map).unwrap();
        assert_eq!(greedy_program[0], Waypoint::Red);
        assert_eq!(greedy_program[1], Waypoint::Violet);
        assert_eq!(greedy_program[2], Waypoint::Violet);
        assert_eq!(greedy_program[3], Waypoint::Violet);
        assert_eq!(greedy_program[4], Waypoint::Blue);
        assert_eq!(greedy_program[5], Waypoint::Green);
    }
}
