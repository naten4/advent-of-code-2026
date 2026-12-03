use std::fs;


const AR_LENGTH: i64 = 6;

const fn char_to_position(c: char) -> Option<i64> {
    match c {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn distanct_for_map(line: &str) -> i64 {
    let mut total: i64 = 0;
    let mut curr_num: i64 = 0;
    let chars = line.chars();
    for c in chars {
        let next_num: i64 =  char_to_position(c).expect("unmmapped char"); 
        let dist = (next_num - curr_num).rem_euclid(AR_LENGTH);
        curr_num = next_num;

        // rem_euclid will give 0 if it's the same char but we should move to next one
        total += (if dist == 0 { AR_LENGTH} else {dist});
    }
    total
}

fn part1(input: &str) -> i64 {

    let line = input.lines().next().expect("no line found");
    distanct_for_map(line)
}

fn part2(input: &str) -> i64 {
    let line = input.lines().next().expect("no line found");

    let custom_order = ['r', 'v', 'b', 'g', 'y', 'o'];

    let mut rearranged_line_chars = line.chars().collect::<Vec<char>>();

    rearranged_line_chars.sort_by_key(|c| {
        custom_order.iter().position(|&x| x == *c).unwrap_or(usize::MAX)
    });

    let rearranged_line = rearranged_line_chars.iter().collect::<String>();

    distanct_for_map(&rearranged_line.into_boxed_str())
}

fn main() {
    let input = fs::read_to_string("inputs/day02.txt").expect("put your puzzle input in inputs/day02.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
