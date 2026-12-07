use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {:?}", part1(&raw_data));
    eprintln!("p2: {:?}", part2(&raw_data));
}
fn part1(input: &str) -> (isize, isize) {
    (0, 0)
}
fn part2(input: &str) -> usize {
    0
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn append() {
        assert_eq!(true, false);
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";
        let location = part1(&input);
        assert_eq!((10185, 13797), location);
    }
}
