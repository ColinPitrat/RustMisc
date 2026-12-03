use argh::FromArgs;
use std::error::Error;
use std::fs;

#[derive(FromArgs)]
/// Solve day 3 of Advent of Code 2026.
struct Day3Opts {
    /// the file to use as input
    #[argh(option)]
    filename: String,
}

#[derive(Debug,PartialEq)]
enum Cell {
    Empty,
    Tree,
}

fn parse_map(input: &str) -> Result<Vec<Vec<Cell>>, Box<dyn Error>> {
    input.split('\n')
        .filter(|line| !line.is_empty())
        .map(|line| {
                line.chars().map(
                        |c| {
                        match c {
                        '.' => Ok(Cell::Empty),
                        '#' => Ok(Cell::Tree),
                        _ => Err(format!("Unsupported cell content {c}").into()),
                        }
                        }
                        )
                .collect::<Result<Vec<_>, Box<dyn Error>>>()
                })
    .collect::<Result<Vec<Vec<_>>, Box<dyn Error>>>()
}

fn part1(input: &str) -> Result<usize, Box<dyn Error>> {
    let map = parse_map(input)?;
    // In a (M, N) map, we're trying every top left corner from (0, 0) to 
    // (M-2, N-2) as the minimum square size is 1.
    let mut count = 0;
    let max_i = map.len()-1;
    let max_j = map[0].len()-1;
    for i in 0..max_i {
        for j in 0..max_j {
            if map[i][j] != Cell::Tree {
                continue;
            }
            // Try all square size fitting in the map from this top-left corner.
            let max_d = std::cmp::min(map.len()-i, map[0].len()-j);
            for d in 1..max_d {
                if map[i+d][j] == Cell::Tree && map[i][j+d] == Cell::Tree && map[i+d][j+d] == Cell::Tree {
                    count += 1;
                }
            }
        }
    }
    Ok(count)
}

fn part2(input: &str) -> Result<usize, Box<dyn Error>> {
    let map = parse_map(input)?;
    // In a (M, N) map, we're trying every top left corner from (0, 0) to 
    // (M-2, N-2) as the minimum square size is 1.
    let mut count = 0;
    let max_i = map.len()-1;
    let max_j = map[0].len()-1;
    for i in 0..max_i {
        for j in 0..max_j {
            // Try all square size fitting in the map from this top-left corner.
            let max_d = std::cmp::min(map.len()-i, map[0].len()-j);
            for d in 1..max_d {
                // Check all squares inscribed in this square.
                for e in 0..d {
                    if map[i+e][j] == Cell::Tree &&
                       map[i][j+d-e] == Cell::Tree &&
                       map[i+d-e][j+d] == Cell::Tree &&
                       map[i+d][j+e] == Cell::Tree {
                        //println!("Square at {i}, {j} of size {d} tilted {e} (corners: ({},{}), ({},{}), ({},{}), ({},{})", i+e, j, i, j+d-e, i+d-e, j+d, i+d, j+e);
                        count += 1;
                    }
                }
            }
        }
    }
    Ok(count)
}

fn main() -> Result<(), Box<dyn Error>> {
    let opts : Day3Opts = argh::from_env();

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
        // Examples with one square
        assert_eq!(1, part1("#...#\n.....\n.....\n.....\n#...#\n").unwrap());
        assert_eq!(1, part1(".#..#\n.....\n.....\n.#..#\n.....").unwrap());
        assert_eq!(1, part1(".....\n.....\n.##..\n.##..\n.....").unwrap());
        assert_eq!(1, part1("#.###\n.##.#\n##.##\n.#.#.\n.##.#").unwrap());

        // Examples with two squares
        assert_eq!(2, part1("#..#\n.##.\n.##.\n#..#").unwrap());
        assert_eq!(2, part1("#...#\n.....\n..#.#\n.....\n#.#.#").unwrap());
        assert_eq!(2, part1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#").unwrap());
        assert_eq!(2, part1(".##..\n.##.#\n.....\n#.##.\n..##.").unwrap());

        // Bigger examples
        assert_eq!(5, part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#").unwrap());
        assert_eq!(30, part1("#####\n#####\n#####\n#####\n#####").unwrap());
    }

    #[test]
    fn test_examples_part2() {
        assert_eq!(1, part2("#...#\n.....\n.....\n.....\n#...#\n").unwrap());
        assert_eq!(1, part2(".#...\n....#\n....\n#....\n...#.").unwrap());
        assert_eq!(1, part2("..#..\n.....\n#...#\n....\n..#..").unwrap());
        assert_eq!(1, part2("....#..\n.......\n#......\n.......\n......#\n......\n..#....").unwrap());

        assert_eq!(6, part2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#").unwrap());
        assert_eq!(6, part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..").unwrap());

        assert_eq!(5, part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#").unwrap());
        assert_eq!(196, part2("#######\n#######\n#######\n#######\n#######\n#######\n#######").unwrap());
    }
}
