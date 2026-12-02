use std::fs;
use std::collections::HashMap;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    part1(&raw_data);
    part2(&raw_data);
}

fn part1(raw_data: &str) -> usize {
    let mut program = raw_data.chars().into_iter();
    let mut distance = 0;
    // start at a red
    let mut goto = 'r';
    let pattern: Vec<char> = "roygbv".chars().collect();
    while let Some(p) = program.next() {
        // you must move forward
        if pattern[distance % 6] == p {
            distance += 1;
        }
        loop {
            if !pattern.contains(&p) {
                break;
            }
            if pattern[distance % 6] == p {
                break;
            }
            distance += 1;
        }
        eprintln!("moved {distance} for program {p}");
    }
    
    eprintln!("Answer 1: {}", distance);
    distance
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(16, part1("obbvb"));
        assert_eq!(11, part1("roygbv"));
        assert_eq!(30, part1("vbgyor"));
        assert_eq!(35, part1("vvvvvv"));
    }
}

fn part2(raw_data: &str) {
    todo!();
}