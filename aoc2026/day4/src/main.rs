use argh::FromArgs;
use std::error::Error;
use std::fs;

#[derive(FromArgs)]
/// Solve day 4 of Advent of Code 2026.
struct Day4Opts {
    /// the file to use as input
    #[argh(option)]
    filename: String,
}

fn instructions(input: &str) -> Result<usize, Box<dyn Error>> {
    let mut length = 0;
    loop {
        length += 1;
        let mut instr = (0..length).map(|_| '?').collect::<Vec<_>>();
        let mut i = 0;
        let mut works = true;
        for c in input.chars() {
            match (instr[i], c) {
                ('?', '?') => {},
                ('?', letter) => instr[i] = letter,
                (_, '?') => {},
                (l1, l2) if l1 == l2 => {},
                _ => {
                    works = false;
                    break;
                },
            }
            i += 1;
            if i == instr.len() {
                i = 0;
            }
        }
        if works {
            break;
        }
    }
    Ok(length)
}

fn part1(input: &str) -> Result<usize, Box<dyn Error>> {
    Ok(input.split('\n')
        .filter(|line| {
            !line.is_empty()
        })
        .map(|line| {
            instructions(line)
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .sum())
}

fn part2(input: &str) -> Result<usize, Box<dyn Error>> {
    instructions(&input.chars()
            .filter(|c| *c != '\n')
            .collect::<String>())
}

fn main() -> Result<(), Box<dyn Error>> {
    let opts : Day4Opts = argh::from_env();

    let input = fs::read_to_string(opts.filename)?;
    let result1 = part1(&input)?;
    println!("Part 1: {:?}", result1);

    let result2 = part2(&input)?;
    println!("Part 2: {:?}", result2);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_examples_part1() {
        assert_eq!(3, instructions("rgbrgbrgbr").unwrap());
        assert_eq!(2, instructions("?rv").unwrap());
        assert_eq!(5, instructions("o??v???y").unwrap());
        assert_eq!(4, instructions("??bg?v??").unwrap());
        assert_eq!(1, instructions("??b?????").unwrap());
        assert_eq!(1, instructions("???").unwrap());

        assert_eq!(16, part1("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n").unwrap())
    }

    #[test]
    fn test_example_part2() {
        assert_eq!(16, part2("rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n").unwrap())
    }
}
