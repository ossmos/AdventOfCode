// TODO: Refactor recursion into VecDeque.
use std::collections::HashSet;
use std::fs;

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
enum Operation {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    OctalRepresentation,
    BackSpace,
}

fn char_to_digit(c: char, base: u32) -> Result<u32, &'static str> {
    c.to_digit(base)
        .ok_or("Invalid character for numeric conversion")
}

impl TryFrom<&str> for Operation {
    type Error = &'static str;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        const RADIX: u32 = 10;
        match s.chars().collect::<Vec<char>>().as_slice() {
            ['[', a, ']'] => Ok(Operation::Append(char_to_digit(*a, RADIX)?)),
            ['[', '*', a, ']'] => Ok(Operation::Multiply(char_to_digit(*a, RADIX)?)),
            ['[', '/', a, ']'] => Ok(Operation::Divide(char_to_digit(*a, RADIX)?)),
            ['[', a, '-', '>', b, ']'] => Ok(Operation::Replace(
                char_to_digit(*a, RADIX)?,
                char_to_digit(*b, RADIX)?,
            )),
            ['[', 'o', 'c', 't', ']'] => Ok(Operation::OctalRepresentation),
            ['[', 'b', 'k', 's', 'p', ']'] => Ok(Operation::BackSpace),
            _ => Err("Invalid pattern."),
        }
    }
}

fn exec_op(num: u32, operation: Operation) -> u32 {
    match operation {
        Operation::Append(x) => {
            if num == 0 && x == 0 {
                0
            } else {
                let mut num_str = num.to_string();
                num_str.push(char::from_digit(x, 10).expect("Invalid conversion from u32 to char"));
                num_str
                    .parse()
                    .expect("Invalid number string after AppendNumber")
            }
        }
        Operation::Multiply(x) => num * x,
        Operation::Divide(x) => num / x,
        Operation::Replace(a, b) => {
            let num_str = num.to_string();
            num_str
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .expect("Invalid number string after ReplaceNumber")
        }
        Operation::OctalRepresentation => {
            let num_str = format!("{num:o}");
            num_str
                .parse()
                .expect("Unable to convert to octal representation")
        }
        Operation::BackSpace => num / 10, // remove last digit
    }
}

fn try_combinations(num: u32, i: u32, operations: &[Operation], unique_nums: &mut HashSet<u32>) {
    if i == 0 {
        return;
    }
    for op in operations.iter() {
        let new_num = exec_op(num, *op);
        unique_nums.insert(new_num);
        try_combinations(new_num, i - 1, operations, unique_nums);
    }
}

fn try_all_combinations(num: u32, operations: &[Operation], unique_nums: &mut HashSet<u32>) {
    for op in operations.iter() {
        let new_num = exec_op(num, *op);
        if new_num >= 10_000 {
            // this operation revisits an already used number
            // we could also reset it to `num` and have the recursion
            // stop in the next iteration but this is more visible
            continue;
        }
        if unique_nums.insert(new_num) {
            try_all_combinations(new_num, operations, unique_nums);
        }
    }
}

fn read_input(filepath: &str) -> Result<Vec<Operation>, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(filepath)?
        .trim()
        .split(" ")
        .map(Operation::try_from)
        .collect::<Result<_, _>>()?)
}

fn main() {
    let ops = read_input("input.txt").expect("Unable to read input file");
    let mut nums: HashSet<u32> = HashSet::new();
    let max_combinations = 3;
    try_combinations(0, max_combinations, &ops, &mut nums);
    println!(
        "After trying all {:?} combinations the sum is: {:?}",
        max_combinations,
        nums.clone().into_iter().map(u64::from).sum::<u64>()
    );

    nums.clear();
    try_all_combinations(0, &ops, &mut nums);
    println!(
        "After trying all combinations with result < 10_000: {:?}",
        nums.into_iter().map(u64::from).sum::<u64>()
    );
}

#[cfg(test)]
mod test {
    use crate::{try_all_combinations, try_combinations};

    use super::{exec_op, Operation};
    use std::collections::HashSet;

    #[test]
    fn test_valid_operation_conversion() {
        let inputs = ["[2]", "[*2]", "[/7]", "[1->3]", "[oct]", "[bksp]"];
        let outputs = [
            Operation::Append(2),
            Operation::Multiply(2),
            Operation::Divide(7),
            Operation::Replace(1, 3),
            Operation::OctalRepresentation,
            Operation::BackSpace,
        ];
        for (s, r) in inputs.iter().zip(outputs) {
            assert_eq!(Operation::try_from(*s).expect("Invalid input"), r);
        }
    }

    #[test]
    fn test_invalid_operation_conversion() {
        let inputs = ["[x]", "[*23]"];
        for s in inputs {
            assert!(Operation::try_from(s).is_err());
        }
    }

    #[test]
    fn test_exec_op() {
        assert_eq!(exec_op(1, Operation::Append(0)), 10);
        assert_eq!(exec_op(1, Operation::Multiply(2)), 2);
        assert_eq!(exec_op(0, Operation::Multiply(2)), 0);
        assert_eq!(exec_op(0, Operation::Divide(2)), 0);
        assert_eq!(exec_op(11, Operation::Divide(2)), 5);
        assert_eq!(exec_op(121, Operation::Replace(2, 3)), 131);
        assert_eq!(exec_op(121, Operation::Replace(1, 3)), 323);
        assert_eq!(exec_op(11, Operation::OctalRepresentation), 13);
        assert_eq!(exec_op(123, Operation::OctalRepresentation), 173);
        assert_eq!(exec_op(173, Operation::OctalRepresentation), 255);
        assert_eq!(exec_op(173, Operation::BackSpace), 17);
        assert_eq!(exec_op(1, Operation::BackSpace), 0);
    }

    #[test]
    fn test_example_1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let operations: Vec<Operation> = input
            .split(" ")
            .map(Operation::try_from)
            .collect::<Result<_, _>>()
            .expect("Unable to parse input");
        let mut nums: HashSet<u32> = HashSet::new();
        try_combinations(0, 3, &operations, &mut nums);
        assert_eq!(nums.into_iter().sum::<u32>(), 4268);
    }

    #[test]
    fn test_example_1_part_2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let operations: Vec<Operation> = input
            .split(" ")
            .map(Operation::try_from)
            .collect::<Result<_, _>>()
            .expect("Unable to parse input");
        let mut nums: HashSet<u32> = HashSet::new();
        try_all_combinations(0, &operations, &mut nums);
        assert_eq!(nums.into_iter().sum::<u32>(), 35332647);
    }
}
