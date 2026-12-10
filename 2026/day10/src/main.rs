use std::collections::HashMap;
use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("{}", part1(&raw_data));
    eprintln!("{}", part2(&raw_data));
}

fn part1(raw_data: &str) -> impl std::fmt::Display {
    // it looks to me like , for each region, we need to compute the
    // shortest path for each Robot -> Shelter, then sort those paths
    // so that we can select the smallest set of Robot + Shelter combinations
    // to get the minimal set of steps for each robot to take. Should be simple
    // with djkistra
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
