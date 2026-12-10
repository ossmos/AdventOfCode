#[derive(Debug, Eq, PartialEq)]
enum Operation {
    AppendNumber(u32),
    MultiplyNumber(u32),
    DivideNumber(u32),
    ReplaceNumber(u32, u32),
    OctalRepresentation,
    BackSpace,
}

impl TryFrom<&str> for Operation {
    type Error = &'static str;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        const BASE: u32 = 10;
        match s.chars().collect::<Vec<char>>().as_slice() {
            ['[', a, ']'] => Ok(Operation::AppendNumber(
                a.to_digit(BASE).ok_or(Err("Invalid number")?)?,
            )),
            ['[', '*', a, ']'] => Ok(Operation::MultiplyNumber(
                a.to_digit(BASE).ok_or(Err("Invalid number")?)?,
            )),
            ['[', '/', a, ']'] => Ok(Operation::DivideNumber(
                a.to_digit(BASE).ok_or(Err("Invalid number")?)?,
            )),
            ['[', a, '_', '>', b, ']'] => Ok(Operation::ReplaceNumber(
                a.to_digit(BASE).ok_or(Err("Invalid number")?)?,
                b.to_digit(BASE).ok_or(Err("Invalid number")?)?,
            )),
            ['[', 'o', 'c', 't', ']'] => Ok(Operation::OctalRepresentation),
            ['[', 'b', 'k', 's', 'p', ']'] => Ok(Operation::BackSpace),
            _ => Err("Invalid pattern."),
        }
    }
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod test {
    use crate::Operation;

    #[test]
    fn test_valid_operation_conversion() {
        let inputs = ["[2]", "[*2]"];
        let outputs = [Operation::AppendNumber(2), Operation::MultiplyNumber(2)];
        for (s, r) in inputs.iter().zip(outputs) {
            assert_eq!(Operation::try_from(*s).expect("Invalid input"), r);
        }
    }
}
