use std::fs;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

fn collect_input(input: &str) -> Vec<Vec<bool>> {
    input.lines().map(|l|  l.chars().into_iter().map(|c| c == '#').collect::<Vec<bool>>()).collect()
}

fn part1(input: &str) -> i64 {
    let grid = collect_input(input);

    // put all true values in map of sets to skip over all the empty spots on lookaheads
    let mut hashes: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();

    let rows: usize = grid.len();
    let cols: usize = grid[0].len();   
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] {
                hashes.entry(r).or_default().insert(c);
            }
        }
    }


    let mut total = 0;

    for (&r, cols) in &hashes {
        for &left_corner in cols {
            // Is this top left corner, look forward to all other # in the row
            for &right_corner in cols.range((left_corner+1)..) {
                // look for bottom 2 corners
                let dist: usize = left_corner - right_corner;

                if hashes.get(&(r+dist)).map(|row| row.contains(&left_corner) && row.contains(&right_corner)).unwrap_or(false) {
                    total += 1;
                }
            }
        }
    }

    total
}

fn part2(input: &str) -> i64 {
    let grid = collect_input(input);

    // put all true values in map of sets to skip over all the empty spots on lookaheads
    let mut hashes: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();

    let rows: usize = grid.len();
    let cols: usize = grid[0].len();   
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] {
                hashes.entry(r).or_default().insert(c);
            }
        }
    }


    let mut total = 0;

    for (&left_corner_y, cols) in &hashes {
        for &left_corner_x in cols {
            // is this the top corner or top left corner of a square? Look ahead to all squares on this row or higher, and strictly to the right
            // I hope strictly to the right prevents us from double counting squares?
            for (&right_corner_y, rows_on_or_below) in hashes.range((left_corner_y)..) {
                for &right_corner_x in rows_on_or_below.range((left_corner_x + 1)..) {
                    let row_distance =  right_corner_y - left_corner_y;
                    let col_distance = right_corner_x - left_corner_x;

                    // println!("left_corner_y {} left_corner_x {} right_corner_y {} right_corner_x {} row_distance {} col_distance {}", left_corner_y, left_corner_x, right_corner_y, right_corner_x, row_distance, col_distance);

                    //the other two corners would be col_distance below this corner,  row_distance to the left
                    // and col_distance below original corner, row_distance to the left
                    if hashes.get(&(left_corner_y+col_distance)).map(|row| row.contains(&(left_corner_x - row_distance))).unwrap_or(false)
                    && hashes.get(&(right_corner_y+col_distance)).map(|row| row.contains(&(right_corner_x - row_distance))).unwrap_or(false){
                        total += 1;
                    }
                }
            }
        }
    }



    total

}

fn main() {
    let input = fs::read_to_string("inputs/day03.txt").expect("put your puzzle input in inputs/day03.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
