use aoc2025::{read_input, lines};
use anyhow::Result;

fn main() -> Result<()> {
    let input = read_input(1)?;
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    Ok(())
}

fn part1(input: &str) -> i64 {
    let iter = lines(input);
    let current_position = 50;
    iter.fold((current_position, 0_i64), |(pos, res), item| {
            let trimmed = item.trim();
            if trimmed.is_empty() {
                return (pos, res);
            }

            let (dir, value) = trimmed.split_at(1);
            let dial = value
                .parse::<i64>()
                .expect("direction magnitude must be an integer");

            let next_pos = match dir {
                "L" => pos - dial,
                "R" => pos + dial,
                _ => pos,
            } % 100;

            let next_res = if next_pos == 0 { res + 1 } else { res };
            (next_pos, next_res)
        })
        .1

}

fn part2(input: &str) -> i64 {
    let iter = lines(input);
    let current_position = 50;
    iter.fold((current_position, 0_i64), |(pos, res), item| {
            let trimmed = item.trim();
            if trimmed.is_empty() {
                return (pos, res);
            }

            let (dir, value) = trimmed.split_at(1);
            let dial = value
                .parse::<i64>()
                .expect("direction magnitude must be an integer");
            
            let full_rotations = dial / 100;
            let remainder = dial % 100;

            let (next_pos, crosses_during) = match dir {
                "L" => {
                    let crosses = if remainder > pos { 1 } else { 0 };
                    ((pos - dial).rem_euclid(100), crosses)
                },
                "R" => {
                    let crosses = if pos + remainder > 99 { 1 } else { 0 };
                    ((pos + dial) % 100, crosses)
                },
                _ => (pos, 0),
            };
            
            let crossings = full_rotations + crosses_during;
            (next_pos, res + crossings)
        })
        .1
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn test_part1_basic() {
       
        const EXAMPLE: &str = "\
L50
";
       

        assert_eq!(part1(EXAMPLE), 1);
    }

            const EXAMPLE: &str = "\
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82
";
    #[test]
    fn test_part1_example() {

        assert_eq!(part1(EXAMPLE), 3);
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(part2(EXAMPLE), 6);
    }
}
