use aoc2025::{read_input, lines};
use anyhow::Result;

fn main() -> Result<()> {
    let input = read_input(1)?;
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    Ok(())
}

fn part1(input: &str) -> i64 {
    let _iter = lines(input);
    // implement logic
    0
}

fn part2(input: &str) -> i64 {
    let _iter = lines(input);
    // implement logic
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
1
2
3
";

    #[test]
    fn test_part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
