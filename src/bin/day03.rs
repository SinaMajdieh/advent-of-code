use std::collections::HashSet;

use anyhow::Result;

fn main() -> Result<()> {
    let input = advent_of_code_2026::input(3)?;
    let answer_1 = solve_for_squares(input.trim());
    let answer_2 = solve_for_rotated_squares(input.trim());

    println!("{answer_1}");
    println!("{answer_2}");

    Ok(())
}

fn solve_for_squares(input: &str) -> usize {
    let lines: Vec<&str> = input.lines().collect();

    if lines.is_empty() {
        return 0;
    }

    let rows = lines.len();
    let cols = lines[0].len();
    let word_count = cols.div_ceil(64);

    let mut grid = vec![vec![0_u64; word_count + 1]; rows];

    for (r, line) in lines.iter().enumerate() {
        assert_eq!(line.len(), cols, "Grid must be rectangular");

        for (c, byte) in line.bytes().enumerate() {
            if byte == b'#' {
                grid[r][c / 64] |= 1_u64 << (c % 64);
            }
        }
    }

    let mut count = 0_usize;

    for top in 0..rows {
        let max_distance = (rows - top - 1).min(cols.saturating_div(1));

        for distance in 1..=max_distance {
            let word_shift = distance / 64;
            let bit_shift = distance % 64;

            let top_row = &grid[top];
            let bottom_row = &grid[top + distance];

            if word_shift > word_count {
                continue;
            }

            for word in 0..(word_count - word_shift) {
                let source = word + word_shift;

                let top_shifted = if bit_shift == 0 {
                    top_row[source]
                } else {
                    (top_row[source] >> bit_shift) | (top_row[source + 1] << (64 - bit_shift))
                };

                let bottom_shifted = if bit_shift == 0 {
                    bottom_row[source]
                } else {
                    (bottom_row[source] >> bit_shift) | (bottom_row[source + 1] << (64 - bit_shift))
                };

                let valid = top_row[word] & bottom_row[word] & top_shifted & bottom_shifted;

                count += valid.count_ones() as usize;
            }
        }
    }
    count
}

fn solve_for_rotated_squares(input: &str) -> usize {
    let trees: Vec<(i32, i32)> = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.bytes()
                .enumerate()
                .filter(|&(_, cell)| cell == b'#')
                .map(move |(x, _)| (x as i32, y as i32))
        })
        .collect();

    let positions: HashSet<(i32, i32)> = trees.iter().copied().collect();

    let mut count = 0;

    for i in 0..trees.len() {
        for j in i + 1..trees.len() {
            let (x1, y1) = trees[i];
            let (x2, y2) = trees[j];

            let dx = x2 - x1;
            let dy = y2 - y1;

            let sum_x = x1 + x2;
            let sum_y = y1 + y2;

            // Rotate the diagonal vector by 90 degrees.
            let bx = sum_x - dy;
            let by = sum_y + dx;

            let cx = sum_x + dy;
            let cy = sum_y - dx;

            // The other corners must have integer coordinates.
            if bx % 2 != 0 || by % 2 != 0 {
                continue;
            }

            let b = (bx / 2, by / 2);
            let c = (cx / 2, cy / 2);

            if positions.contains(&b) && positions.contains(&c) {
                count += 1
            }
        }
    }

    count / 2
}
