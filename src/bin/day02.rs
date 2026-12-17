use anyhow::Result;

const PATTERN: &[u8] = b"roygbv";

fn main() -> Result<()> {
    let input = advent_of_code_2026::input(2)?;
    let part_1 = calc_dist(input.trim());
    let part_2 = calc_dist(&rearrange_sequence(input.trim()));

    println!("Total distance travelled: {part_1}");

    println!("Maximum Possible Distance to travel: {part_2}");

    Ok(())
}

fn calc_dist(input: &str) -> i64 {
    let len = PATTERN.len() as i64;

    let mut previous_pos = 0_i64;
    let mut total_distance = 0_i64;

    for current in input.bytes() {
        let current_pos = pattern_position(current) as i64;

        // Shift the range from 0..len to 1..=len,
        // treating zero movement as a full circle
        let distance = (current_pos - previous_pos - 1).rem_euclid(len) + 1;

        total_distance += distance;
        previous_pos = current_pos;
    }

    total_distance
}

fn rearrange_sequence(input: &str) -> String {
    let mut moves = [0_usize; PATTERN.len()];

    for m in input.bytes() {
        moves[pattern_position(m)] += 1;
    }

    let mut current_pos = 0;
    let mut result = String::with_capacity(input.len());

    while let Some(next) = next_move(&mut moves, current_pos) {
        result.push(PATTERN[next] as char);
        current_pos = next
    }

    result
}

fn next_move(moves: &mut [usize], current_pos: usize) -> Option<usize> {
    let len = PATTERN.len();

    for i in 0..len {
        let next_pos = (current_pos + len - i) % len;

        if moves[next_pos] > 0 {
            moves[next_pos] -= 1;
            return Some(next_pos);
        }
    }

    None
}

fn pattern_position(c: u8) -> usize {
    PATTERN.iter().position(|&p| p == c).unwrap()
}
