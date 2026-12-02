use std::fs;

fn part1(input: &str) -> i64 {
    let mut total = 0;
    for line in input.lines() {
        // TODO: solve
        let _ = line;
        total += 0;
    }
    total
}

fn part2(input: &str) -> i64 {
    let _ = input;
    0
}

fn main() {
    let input = fs::read_to_string("inputs/DAY.txt").expect("put your puzzle input in inputs/DAY.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle description here
    const EXAMPLE: &str = "\
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
