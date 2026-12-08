use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {}", part1(&raw_data));
    eprintln!("p2: {}", part2(&raw_data));
}
fn part1(input: &str) -> impl std::fmt::Display {
    let mut data = input.lines();
    let line = data.next().unwrap();
    let words: Vec<_> = line.split_whitespace().collect();
    let seed = match words.as_slice() {
        ["Seed:", seed] => seed,
        _ => unreachable!("bad input"),
    };
    let line = data.next().unwrap();
    let words: Vec<_> = line.split_whitespace().collect();
    let start = match words.as_slice() {
        ["Password", "start:", start] => start.parse().unwrap(),
        _ => unreachable!("bad input"),
    };
    let line = data.next().unwrap();
    let words: Vec<_> = line.split_whitespace().collect();
    let length = match words.as_slice() {
        ["Password", "length:", length] => length.parse().unwrap(),
        _ => unreachable!("bad input"),
    };
    find_password(seed, start, length)
}
fn part2(input: &str) -> usize {
    0
}

fn find_password(seed: &str, pass_start: usize, pass_length: usize) -> String {
    let mut s = seed.clone().to_string();
    for n in 0..pass_start {
        let to_append: String = s.chars().skip(n).take(n + 1).collect();
        let to_append: String = to_append.chars().rev().collect();
        // eprintln!("og: {} append: {}", s, to_append);
        s.push_str(&to_append);
        if s.len() > pass_start + pass_length {
            break;
        }
    }
    s[(pass_start - 1)..(pass_start - 1 + pass_length)].to_string()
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
