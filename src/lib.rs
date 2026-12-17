use std::{fs, io};

pub fn input(day: u8) -> io::Result<String> {
    fs::read_to_string(format!("data/inputs/day{day:02}.txt"))
}

pub fn example(day: u8) -> io::Result<String> {
    fs::read_to_string(format!("data/examples/day{day:02}.txt"))
}
