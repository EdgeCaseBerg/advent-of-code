use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {}", part1(&raw_data));
    eprintln!("p2: {}", part2(&raw_data));
}

fn part1(raw_data: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {}
}

fn part2(raw_data: &str) -> usize {
    0
}

#[cfg(test)]
mod tests2 {
    use super::*;
    #[test]
    fn examples() {}
}
