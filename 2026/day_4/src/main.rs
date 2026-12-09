use std::fs;

#[derive(Debug)]
struct Barcode {
    colors: Vec<Option<Color>>,
}

impl TryFrom<&str> for Barcode {
    type Error = &'static str;
    fn try_from(s: &str) -> Result<Self, Self::Error> {
        let colors: Vec<Option<Color>> = s
            .chars()
            .map(|c| match c {
                '?' => Ok(None),
                _ => Ok(Some(Color::try_from(c)?)),
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { colors })
    }
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Color {
    type Error = &'static str;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        let color = match c {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => {
                return Err("Invalid character for color conversion");
            }
        };
        Ok(color)
    }
}

fn try_instruction_seq_length(barcode: &Barcode, p: usize) -> bool {
    let mut columns: Vec<Option<Color>> = barcode.colors.iter().take(p).copied().collect();
    for (i, c) in barcode.colors.iter().enumerate().skip(p) {
        let j = i.rem_euclid(p);
        match (columns[j], c) {
            (None, _) => columns[j] = *c,
            (Some(_), None) => {}
            (Some(column_c), Some(barcode_c)) => {
                if column_c != *barcode_c {
                    return false;
                }
            }
        }
    }
    true
}

fn get_shortest_instruction_seq(barcode: &Barcode) -> usize {
    for p in 1..=barcode.colors.len() {
        if try_instruction_seq_length(barcode, p) {
            return p;
        }
    }
    1
}

fn read_input(filepath: &str) -> Result<Vec<Barcode>, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(filepath)?
        .lines()
        .map(Barcode::try_from)
        .collect::<Result<_, _>>()?)
}

fn read_input_single(filepath: &str) -> Result<Barcode, Box<dyn std::error::Error>> {
    Ok(Barcode::try_from(
        fs::read_to_string(filepath)?
            .lines()
            .collect::<String>()
            .as_str(),
    )?)
}

fn main() {
    let instr: usize = read_input("input.txt")
        .expect("Unable to parse input file")
        .into_iter()
        .map(|b| get_shortest_instruction_seq(&b))
        .sum();
    println!("Needed instructions: {}", instr);
    let large_barcode = read_input_single("input.txt").expect("Unable to parse input file");
    let large_instr = get_shortest_instruction_seq(&large_barcode);
    println!("Large Barcode needed instructions: {}", large_instr);
}

#[cfg(test)]
mod test {
    use crate::get_shortest_instruction_seq;

    use super::{Barcode, Color};

    #[test]
    fn test_color_conversion() {
        for c in "roygbv".chars() {
            assert!(Color::try_from(c).is_ok());
        }
    }

    #[test]
    fn test_invalid_color_conversion() {
        assert!(Color::try_from('?').is_err());
        assert!(Color::try_from('x').is_err());
        assert!("roy?gbv".chars().map(Color::try_from).any(|c| c.is_err()));
    }

    #[test]
    fn test_barcode_creation() {
        let input = "?rv";
        let barcode = Barcode::try_from(input).unwrap();
        assert_eq!(
            barcode.colors,
            vec![None, Some(Color::Red), Some(Color::Violet)]
        );
    }

    #[test]
    fn test_invalid_barcode_creation() {
        let input = "?rxv";
        assert!(Barcode::try_from(input).is_err());
    }

    #[test]
    fn barcode_test_1() {
        let input = "?rv";
        let barcode = Barcode::try_from(input).unwrap();
        let instructions = get_shortest_instruction_seq(&barcode);
        assert_eq!(instructions, 2);
    }

    #[test]
    fn barcode_test_2() {
        let input = "o??v???y";
        let barcode = Barcode::try_from(input).unwrap();
        let instructions = get_shortest_instruction_seq(&barcode);
        assert_eq!(instructions, 5);
    }

    #[test]
    fn barcode_test_3() {
        let input = "?????";
        let barcode = Barcode::try_from(input).unwrap();
        let instructions = get_shortest_instruction_seq(&barcode);
        assert_eq!(instructions, 1);
    }

    #[test]
    fn barcode_test_4() {
        let input = "oov";
        let barcode = Barcode::try_from(input).unwrap();
        let instructions = get_shortest_instruction_seq(&barcode);
        assert_eq!(instructions, 3);
    }

    #[test]
    fn barcode_test_5() {
        let input = "rgbrgbrgb";
        let barcode = Barcode::try_from(input).unwrap();
        let instructions = get_shortest_instruction_seq(&barcode);
        assert_eq!(instructions, 3);
    }
}
