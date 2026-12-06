use std::collections::HashSet;
use std::collections::VecDeque;
use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {}", part1(&raw_data));
    eprintln!("p2: {}", part2(&raw_data));
}
// notable:
// large, SQUARE grid of lights
// each light is connected ORTHOGONALLY

fn part1(input: &str) -> usize {
    0
}
fn part2(input: &str) -> usize {
    0
}

#[derive(Copy, Clone, PartialEq, Eq, Default, Hash)]
struct Id(usize);

fn parse(raw_data: &str) -> Vec<(Id, Vec<Id>)> {
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        let example = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
        assert_eq!(6, part1(&example));
    }
}
