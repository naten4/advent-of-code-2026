use std::fs;
use std::collections::HashMap;

fn build_input_map(input: &str) -> HashMap<u16, u16> {
    let mut freqs: HashMap<u16, u16> = HashMap::new();
    for line in input.lines() {
        let num = line.parse::<u16>().unwrap();
       let new_count: u16 = freqs.get(&num).map(|x| x + 1).unwrap_or(1);
        freqs.insert(num, new_count);
    }

    return freqs;
}

fn part1(input: &str) -> i64 {

    let freqs = build_input_map(input);

    let mut top1: (u16, u16) = (0,0);
    let mut top2: (u16, u16) = (0,0);
    let mut top3: (u16, u16) =  (0,0);

    for (num,count) in &freqs {
        if count > &top1.1 {
            top3 = top2;
            top2 = top1;
            top1 = (*num, *count);
        } else if count > &top2.1 {
            top3 = top2;
            top2 =  (*num, *count);
        } else if count > &top3.1 {
            top3 =  (*num, *count);
        }
    }

    return top1.0 as i64 * top2.0 as i64 * top3.0 as i64;
}

fn part2(input: &str) -> i64 {
    let freqs = build_input_map(input);

    let mut bottom1: (u16, u16) = (0,65535);
    let mut bottom2: (u16, u16) = (0,65535);
    let mut bottom3: (u16, u16) =  (0,65535);

    for (num,count) in &freqs {
        if count < &bottom1.1 {
            bottom3 = bottom2;
            bottom2 = bottom1;
            bottom1 = (*num, *count);
        } else if count < &bottom2.1 {
            bottom3 = bottom2;
            bottom2 =  (*num, *count);
        } else if count < &bottom3.1 {
            bottom3 =  (*num, *count);
        }
    }

    return bottom1.0 as i64 * bottom2.0 as i64 * bottom3.0 as i64;
}

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").expect("put your puzzle input in inputs/day01.txt");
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
