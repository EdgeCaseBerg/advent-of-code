use std::fs;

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

fn part2(raw_data: &str) -> usize {
    let rearranged = rearrange(raw_data);
    eprintln!("rearranged: {}", rearranged);
    let distance = part1(&rearranged);
    eprintln!("Answer 2: {}", distance);
    distance
}


fn rearrange(raw_data: &str) -> String {
    let pattern = "rvbgyo";
    let mut program: Vec<char> = raw_data.chars().collect();
    program.sort_by_key(|char| pattern.chars().position(|p| *char == p));
    program.into_iter().collect()
}

#[cfg(test)]
mod tests2 {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!("rrbbyy".to_owned(), rearrange("rybryb"));
        assert_eq!("rvvvbg".to_owned(), rearrange("vrvbvg"));
        assert_eq!(33, part2("vrvbvg"));
        assert_eq!(55, part2("groovyyoyo"));
        assert_eq!(103, part2("roygbvroygbvroygbv"));
    }
}
