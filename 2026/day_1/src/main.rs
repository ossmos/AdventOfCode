use std::collections::HashMap;
use std::fs;

fn count_unique(nums: Vec<i32>) -> HashMap<i32, i32> {
    let mut unique_map = HashMap::new();
    for n in nums {
        let entry = unique_map.entry(n).or_insert(0);
        *entry += 1;
    }
    unique_map
}

fn most_frequent(counts: &HashMap<i32, i32>, n: usize) -> Vec<i32> {
    let keys: Vec<&i32> = counts.keys().collect();
    let values: Vec<&i32> = counts.values().collect();
    let mut indices: Vec<usize> = (0..values.len()).collect();
    indices.sort_by_key(|&i| values[i]);
    indices.iter().rev().take(n).map(|i| *keys[*i]).collect()
}

fn least_frequent(counts: &HashMap<i32, i32>, n: usize) -> Vec<i32> {
    let keys: Vec<&i32> = counts.keys().collect();
    let values: Vec<&i32> = counts.values().collect();
    let mut indices: Vec<usize> = (0..values.len()).collect();
    indices.sort_by_key(|&i| values[i]);
    indices.iter().take(n).map(|i| *keys[*i]).collect()
}

fn calculate_app_id(ids: Vec<i32>) -> i32 {
    ids.iter().product()
}

fn read_input(filepath: &str) -> std::io::Result<Vec<i32>> {
    Ok(fs::read_to_string(filepath)?
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .collect())
}

fn main() {
    const N: usize = 3;
    let input = read_input("input.txt").expect("Error opening file");
    let counts = count_unique(input);
    let top_three = most_frequent(&counts, N);
    let result = calculate_app_id(top_three);
    println!("Required ID part 1 is: {}", result);

    let bottom_three = least_frequent(&counts, N);
    let result = calculate_app_id(bottom_three);
    println!("Required ID part 2 is: {}", result);
}

#[cfg(test)]
mod test {
    use super::{calculate_app_id, count_unique, least_frequent, most_frequent};

    #[test]
    fn test_example_part_1() {
        let input = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let unique_map = count_unique(input);
        let top_three = most_frequent(&unique_map, 3);
        assert_eq!(calculate_app_id(top_three), 186276);
    }

    #[test]
    fn test_example_part_2() {
        let input = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let unique_map = count_unique(input);
        let top_three = least_frequent(&unique_map, 3);
        assert_eq!(calculate_app_id(top_three), 193050);
    }
}
