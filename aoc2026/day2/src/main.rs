use argh::FromArgs;
use std::error::Error;
use std::fs;

#[derive(FromArgs)]
/// Solve day 2 of Advent of Code 2026.
struct Day2Opts {
    /// the file to use as input
    #[argh(option)]
    filename: String,
}

fn letter_to_num(c: char) -> Result<i64, Box<dyn Error>> {
    match c {
        'r' => Ok(6),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => Err(format!("Unsupported letter {c}").into()),
    }
}

fn part1(input: &str) -> Result<i64, Box<dyn Error>> {
    let (_, total) = input.chars().filter(|c| *c != '\n')
        .try_fold(('r', 0), |(current, distance), next| {
            let mut step = (letter_to_num(next)? - letter_to_num(current)? + 6) % 6;
            if step == 0 {
                step = 6;
            }
            Ok::<_, Box<dyn Error>>((next, distance + step))
        })?;
    Ok(total)
}

fn part2(input: &str) -> Result<i64, Box<dyn Error>> {
    let mut sorted = input.chars().filter(|c| *c != '\n').collect::<Vec<_>>();
    sorted.sort_by_key(|v| 6-letter_to_num(*v).unwrap());
    let sorted = sorted.into_iter().collect::<String>();
    part1(&sorted)
}

fn main() -> Result<(), Box<dyn Error>> {
    let opts : Day2Opts = argh::from_env();

    let input = fs::read_to_string(opts.filename)?;
    let result1 = part1(&input);
    println!("Part 1: {:?}", result1);

    let result2 = part2(&input);
    println!("Part 2: {:?}", result2);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_examples_part1() {
        assert_eq!(16, part1("obbvb").unwrap());
        assert_eq!(11, part1("roygbv").unwrap());
        assert_eq!(30, part1("vbgyor").unwrap());
        assert_eq!(35, part1("vvvvvv\n").unwrap());
    }

    #[test]
    fn test_examples_part2() {
        assert_eq!(32, part2("rybryb").unwrap());
        assert_eq!(33, part2("vrvbvg").unwrap());
        assert_eq!(55, part2("groovyyoyo").unwrap());
        assert_eq!(103, part2("roygbvroygbvroygbv\n").unwrap());
    }
}
