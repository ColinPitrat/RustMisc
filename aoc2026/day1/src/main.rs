use argh::FromArgs;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::error::Error;
use std::fs;

#[derive(FromArgs)]
/// Solve day 1 of Advent of Code 2026.
struct Day1Opts {
    /// the file to use as input
    #[argh(option)]
    filename: String,
}

fn solve(filename: &str) -> Result<(u64, u64), Box<dyn Error>> {
    let mut counts = fs::read_to_string(filename)?.split("\n")
        .filter(|line| !line.is_empty())
        .map(|line| line.parse::<u64>().unwrap())
        .fold(HashMap::new(), |mut counts, item| {
                *counts.entry(item).or_insert(0) += 1;
                counts
        })
        .into_iter()
        .collect::<Vec<(_, _)>>();
    counts.sort_by_key(|&(_, count)| Reverse(count));
    let last = counts.len() - 1;
    Ok((
                counts[0].0 * counts[1].0 * counts[2].0,
                counts[last].0 * counts[last-1].0 * counts[last-2].0,
    ))
}

fn main() -> Result<(), Box<dyn Error>> {
    let opts : Day1Opts = argh::from_env();

    let result = solve(opts.filename.as_str())?;
    println!("Part 1: {:?}", result.0);
    println!("Part 2: {:?}", result.1);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!((186276, 193050), solve("sample.txt").unwrap());
    }
}
