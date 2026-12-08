use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {}", part1(&raw_data));
    eprintln!("p2: {}", part2(&raw_data));
}
fn part1(input: &str) -> impl std::fmt::Display {
    let (seed, start, length) = parse_input(input);
    find_password(&seed, start, length)
}
fn part2(input: &str) -> impl std::fmt::Display {
    let (seed, start, length) = parse_input(input);
    find_password(&seed, start + 100000000000000, length)
}

fn letter_at(seed: &str, p: isize) -> char {
    let l = seed.len() as isize;
    let mut p = p;
    loop {
        if p < l {
            break;
        }
        let q = p - l;
        let k = ((8 * q + 1).isqrt() - 1) / 2;
        p = 2 * k - (q - k * (k + 1) / 2);
    }
    return seed.chars().nth(p as usize).unwrap();
}

fn find_password(seed: &str, pass_start: usize, pass_length: usize) -> String {
    let mut s = String::new();
    for i in 0..pass_length {
        let c = letter_at(seed, (pass_start - 1 + i) as isize);
        s.push(c);
    }
    s
}

fn parse_input(input: &str) -> (String, usize, usize) {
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
    (seed.to_string(), start, length)
}

#[cfg(test)]
mod tests_enums {
    use super::*;
    #[test]
    fn example1() {
        let p = find_password("abcde", 60, 8);
        assert_eq!("dceacbed", p);
    }
    fn example2() {
        let c = letter_at("abcde", 60);
        assert_eq!('d', c);
        // edebcaac
    }
}
