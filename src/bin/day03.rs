use std::fs;

fn collect_input(input: &str) -> Vec<Vec<bool>> {
    input.lines().map(|l|  l.chars().into_iter().map(|c| c == '#').collect::<Vec<bool>>()).collect()
}

fn part1(input: &str) -> i64 {
    let grid = collect_input(input);

    // put all true values in map of sets to skip over all the empty spots on lookaheads
    let mut hashes: Vec<Vec<usize>> = Vec::new();

    let rows: usize = grid.len();
    let cols: usize = grid[0].len();   
    for r in 0..rows {

        let mut row_vec: Vec<usize> = Vec::new();
        for c in 0..cols {
            if grid[r][c] {
                row_vec.push(c);
            }
        }
        hashes.push(row_vec);
    }



    let mut total = 0;

    for (r, cols) in hashes.iter().enumerate() { 
        for (i, &left_corner) in cols.iter().enumerate() {
            // look to the right
            for &right_corner in &cols[i + 1..] {
                // look for bottom 2 corners
                let dist: usize = left_corner - right_corner;
                
                if r + dist < rows && grid[r + dist][left_corner] && grid[r + dist][right_corner] {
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
    let mut hashes: Vec<Vec<usize>> = Vec::new();

    let rows: usize = grid.len();
    let cols: usize = grid[0].len();   
    for r in 0..rows {

        let mut row_vec: Vec<usize> = Vec::new();
        for c in 0..cols {
            if grid[r][c] {
                row_vec.push(c);
            }
        }
        hashes.push(row_vec);
    }


    let mut total = 0;

    for (left_corner_y, cols) in hashes.iter().enumerate() {
        for &left_corner_x in cols {
            // is this the top corner or top left corner of a square? Look ahead to all squares on this row or higher, and strictly to the right
            // I hope strictly to the right prevents us from double counting squares?
            for (dy, rows_on_or_below) in hashes[left_corner_y..].iter().enumerate() {
                let right_corner_y = left_corner_y + dy;
                let start = rows_on_or_below.partition_point(|&x| x <= left_corner_x);
                for &right_corner_x in &rows_on_or_below[start..] {

                    let row_distance =  right_corner_y - left_corner_y;
                    let col_distance = right_corner_x - left_corner_x;

                    // println!("left_corner_y {} left_corner_x {} right_corner_y {} right_corner_x {} row_distance {} col_distance {}", left_corner_y, left_corner_x, right_corner_y, right_corner_x, row_distance, col_distance);

                    //the other two corners would be col_distance below this corner,  row_distance to the left
                    // and col_distance below original corner, row_distance to the left
                    if let (Some(x1), Some(x2)) = (
                        left_corner_x.checked_sub(row_distance),
                        right_corner_x.checked_sub(row_distance),
                    ) {
                        if grid.get(left_corner_y + col_distance).and_then(|r| r.get(x1)) == Some(&true)
                            && grid.get(right_corner_y + col_distance).and_then(|r| r.get(x2)) == Some(&true)
                        {
                            total += 1;
                        }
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
