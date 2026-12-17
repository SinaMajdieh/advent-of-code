use anyhow::Result;
fn main() -> Result<()> {
    let input = advent_of_code_2026::input(4)?;
    let part_1_cost = solve_part_1(&input);
    let part_2_cost = solve_part_2(&input);

    println!("Part 1 cost: {part_1_cost}");
    println!("Part 2 cost: {part_2_cost}");

    Ok(())
}

fn solve_part_1(input: &str) -> usize {
    input.lines().map(min_instructions).sum()
}

fn solve_part_2(input: &str) -> usize {
    min_instructions(&input.lines().collect::<String>())
}

fn min_instructions(barcode: &str) -> usize {
    let len = barcode.len();
    let mut masks = vec![None; len];

    for period in 1..=len {
        masks[..period].fill(None);
        let mut valid = true;
        for (index, &color) in barcode.as_bytes().iter().enumerate() {
            if color == b'?' {
                continue;
            }

            let slot = &mut masks[index % period];

            match slot {
                Some(mask) if *mask != color => {
                    valid = false;
                    break;
                }
                Some(_) => {}
                None => *slot = Some(color),
            }
        }

        if valid {
            return period;
        }
    }

    unreachable!()
}
