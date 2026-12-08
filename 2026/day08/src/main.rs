use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {}", part1(&raw_data));
    eprintln!("p2: {}", part2(&raw_data));
}
fn part1(input: &str) -> usize {
    0
}
fn part2(input: &str) -> usize {
    0
}

fn find_password(seed: &str, pass_start: usize, pass_length: usize) -> String {
    String::new()
}

#[cfg(test)]
mod tests_enums {
    use super::*;
    #[test]
    fn example1() {
        let p = find_password("abcde", 60, 8);
        assert_eq!("dceacbed", p);
    }
}
