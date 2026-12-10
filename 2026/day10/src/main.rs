use std::collections::HashMap;
use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("{}", part1(&raw_data));
    eprintln!("{}", part2(&raw_data));
}

fn part1(raw_data: &str) -> impl std::fmt::Display {
    0
}

fn part2(raw_data: &str) -> impl std::fmt::Display {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example0() {
        assert!(false);
    }
}
