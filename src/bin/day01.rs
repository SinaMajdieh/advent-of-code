use std::collections::HashMap;

use advent_of_code_2026::input;
use anyhow::Result;

fn main() -> Result<()> {
    let input = input(1)?;
    let answer_part_1 = solve_part_1(&input);
    let answer_part_2 = solve_part_2(&input);

    println!("part 1: {answer_part_1}");
    println!("part 2: {answer_part_2}");

    Ok(())
}

fn solve_part_1(input: &str) -> u32 {
    let mut frequencies: HashMap<u32, usize> = HashMap::new();

    for line in input.lines() {
        if let Ok(id) = line.trim().parse::<u32>() {
            *frequencies.entry(id).or_insert(0) += 1;
        }
    }

    let mut top = [(0u32, 0usize); 3];

    for (id, frequency) in frequencies {
        if frequency > top[0].1 {
            top[2] = top[1];
            top[1] = top[0];
            top[0] = (id, frequency);
        } else if frequency > top[1].1 {
            top[2] = top[1];
            top[1] = (id, frequency);
        } else if frequency > top[2].1 {
            top[2] = (id, frequency);
        }
    }
    top.iter().map(|&(id, _)| id).product()
}

fn solve_part_2(input: &str) -> u32 {
    let mut frequencies: HashMap<u32, usize> = HashMap::new();

    for line in input.lines() {
        if let Ok(id) = line.trim().parse::<u32>() {
            *frequencies.entry(id).or_insert(0) += 1;
        }
    }

    let mut top = [(0u32, usize::MAX); 3];

    for (id, frequency) in frequencies {
        if frequency < top[0].1 {
            top[2] = top[1];
            top[1] = top[0];
            top[0] = (id, frequency);
        } else if frequency < top[1].1 {
            top[2] = top[1];
            top[1] = (id, frequency);
        } else if frequency < top[2].1 {
            top[2] = (id, frequency);
        }
    }
    top.iter().map(|&(id, _)| id).product()
}
