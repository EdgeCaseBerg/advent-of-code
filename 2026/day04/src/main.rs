use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {}", part1(&raw_data));
    eprintln!("p2: {}", part2(&raw_data));
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Codes {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

struct Barcode {
    codes: Vec<Codes>,
}

impl Barcode {
    fn is_all_q(&self) -> bool {
        !self.codes.is_empty() && self.codes.iter().all(|c| *c == Codes::Unknown)
    }
}

fn read_barcodes(raw_data: &str) -> Vec<Barcode> {
    raw_data
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| Barcode {
            codes: line
                .chars()
                .filter_map(|c| match c {
                    'r' => Some(Codes::Red),
                    'o' => Some(Codes::Orange),
                    'y' => Some(Codes::Yellow),
                    'g' => Some(Codes::Green),
                    'b' => Some(Codes::Blue),
                    'v' => Some(Codes::Violet),
                    '?' => Some(Codes::Unknown),
                    _ => None,
                })
                .collect(),
        })
        .collect()
}

fn required_instructions(barcode: Barcode) -> usize {
    if barcode.is_all_q() { 1 } else { 0 }
}

fn part1(raw_data: &str) -> usize {
    let barcodes = read_barcodes(raw_data);
    barcodes.into_iter().map(|b| required_instructions(b)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example1() {
        assert_eq!(3, part1("rgbrgbrgbr"));
    }
    #[test]
    fn example2() {
        assert_eq!(2, part1("?rv"));
    }
    #[test]
    fn example3() {
        assert_eq!(5, part1("o??v???y"));
    }
    #[test]
    fn example4() {
        assert_eq!(4, part1("??bg?v??"));
    }
    #[test]
    fn example5() {
        assert_eq!(1, part1("??b?????"));
    }
    #[test]
    fn example6() {
        assert_eq!(1, part1("???"));
    }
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
