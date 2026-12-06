use argh::FromArgs;
use std::collections::HashSet;
use std::error::Error;
use std::fs;

#[derive(FromArgs)]
/// Solve day 5 of Advent of Code 2026.
struct Day5Opts {
    /// the file to use as input
    #[argh(option)]
    filename: String,
}

#[derive(Debug, PartialEq)]
enum Button {
    Number(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Octal,
    Backspace,
}

impl Button {
    fn try_from_string(input: &str) -> Result<Button, Box<dyn Error>> {
        let bytes = input.as_bytes();
        if bytes[0] != b'[' || bytes[bytes.len()-1] != b']' {
            return Err(format!("Unexpected button description '{input}'").into());
        }
        let input = &input[1..input.len()-1];
        match bytes[1] {
            b'*' => Ok(Button::Multiply(input[1..input.len()].parse::<i64>()?)),
            b'/' => Ok(Button::Divide(input[1..input.len()].parse::<i64>()?)),
            b'o' => Ok(Button::Octal),
            b'b' => Ok(Button::Backspace),
            b'0'..=b'9' if input.contains("->") => {
                let parts = input.split("->").collect::<Vec<_>>();
                Ok(Button::Replace(parts[0].parse::<i64>()?, parts[1].parse::<i64>()?))
            },
            b'0'..=b'9' => {
                Ok(Button::Number(input.parse::<i64>()?))
            },
            _ => Err(format!("Unsupported button '{input}'").into())
        }
    }
}

#[derive(Debug, PartialEq)]
struct Microwave {
    buttons: Vec<Button>,
}

impl Microwave {
    fn try_from_string(input: &str) -> Result<Microwave, Box<dyn Error>> {
        Ok(Microwave {
            buttons: input.trim().split(' ').map(|b| Button::try_from_string(b)).collect::<Result<Vec<_>, _>>()?,
        })
    }

    fn simulate(&self, max_presses: usize, max_num: i64) -> i64 {
        let mut possible = HashSet::new();
        possible.insert(0);
        for _ in 0..max_presses {
            let mut new_possibilities = HashSet::new();
            for value in possible.iter() {
                let value = *value;
                for b in &self.buttons {
                    let candidate = match b {
                        Button::Number(n) => {
                            assert!(*n < 10);
                            value * 10 + n
                        },
                        Button::Multiply(n) => value * n,
                        Button::Divide(n) => value / n,
                        Button::Replace(a, b) => {
                            let astr = format!("{a}");
                            let bstr = format!("{b}");
                            format!("{value}").replace(&astr, &bstr).parse::<i64>().unwrap()
                        },
                        Button::Octal => format!("{value:o}").parse::<i64>().unwrap(),
                        Button::Backspace => value / 10,
                    };
                    if candidate <= max_num {
                        new_possibilities.insert(candidate);
                    }
                }
            }
            let previous_size = possible.len();
            possible.extend(new_possibilities);
            if previous_size == possible.len() {
                break;
            }
        }
        return possible.into_iter().sum();
    }

    fn part1(&self) -> i64 {
        self.simulate(3, i64::MAX)
    }

    fn part2(&self) -> i64 {
        self.simulate(usize::MAX, 9999)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let opts : Day5Opts = argh::from_env();

    let input = fs::read_to_string(opts.filename)?;
    let microwave = Microwave::try_from_string(&input)?;
    let result1 = microwave.part1();
    println!("Part 1: {:?}", result1);

    let result2 = microwave.part2();
    println!("Part 2: {:?}", result2);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_button() {
        assert_eq!(Button::Number(0), Button::try_from_string("[0]").unwrap());
        assert_eq!(Button::Number(42), Button::try_from_string("[42]").unwrap());
        assert_eq!(Button::Multiply(8), Button::try_from_string("[*8]").unwrap());
        assert_eq!(Button::Divide(7), Button::try_from_string("[/7]").unwrap());
        assert_eq!(Button::Replace(3, 2), Button::try_from_string("[3->2]").unwrap());
        assert_eq!(Button::Octal, Button::try_from_string("[oct]").unwrap());
        assert_eq!(Button::Backspace, Button::try_from_string("[bksp]").unwrap());
        assert!(Button::try_from_string("[invalid]").is_err());
    }

    #[test]
    fn test_parse_machine() {
        let expected = Microwave {
            buttons: vec!(Button::Number(9), Button::Multiply(9), Button::Divide(2), Button::Replace(1, 9), Button::Octal, Button::Backspace),
        };
        assert_eq!(expected, Microwave::try_from_string("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap());
    }

    #[test]
    fn test_examples_part1() {
        let microwave = Microwave::try_from_string("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();
        assert_eq!(4268, microwave.part1())
    }

    #[test]
    fn test_examples_part2() {
        let microwave = Microwave::try_from_string("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();
        assert_eq!(35332647, microwave.part2())
    }
}
