use std::collections::HashMap;
use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {:?}", part1(&raw_data));
    eprintln!("p2: {:?}", part2(&raw_data));
}
fn part1(input: &str) -> (isize, isize) {
    (0, 0)
}
type Point = (isize, isize);
type Delta = (isize, isize);
#[derive(Debug, Clone, PartialEq)]
enum Fact {
    At(Point),
    IsFrom(Delta, String),
    Between(String, String),
}
fn parse_facts(input: &str) -> HashMap<String, Fact> {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            let mut words = line.split(" ").map(|w| w.trim()).filter(|w| *w != "is");
            let variable = words.next().expect("no variable name?").to_owned();
            let sentinel = words.next().expect("line not long enough");
            let fact = match sentinel.chars().nth(0).expect("invalid input") {
                '+' | '-' => {
                    let [x, y] = sentinel.split(",").collect::<Vec<_>>()[..] else {
                        panic!("couldn't parse at tuple for {}", sentinel);
                    };
                    let delta = (
                        x.parse().expect("could not parse x"),
                        y.parse().expect("could not parse y"),
                    );
                    words.next(); // skip "from"
                    let from = words
                        .next()
                        .expect(&format!("no variable in from clause? {line}"))
                        .to_string();
                    Fact::IsFrom(delta, from)
                }
                'a' => {
                    let [x, y] = words
                        .next()
                        .expect("no tuple to parse")
                        .split(",")
                        .collect::<Vec<_>>()[..]
                    else {
                        panic!("couldn't parse at tuple for {}", sentinel);
                    };
                    let location = (
                        x.parse().expect("could not parse x"),
                        y.parse().expect("could not parse y"),
                    );
                    Fact::At(location)
                }
                'b' => {
                    let variable1 = words
                        .next()
                        .expect("first variable missing in between statement");
                    words.next(); // skip "and"
                    let variable2 = words
                        .next()
                        .expect("second variable missing in between statement");
                    Fact::Between(variable1.to_owned(), variable2.to_owned())
                }
                _ => unreachable!("bad input"),
            };

            (variable, fact)
        })
        .collect()
}

fn part2(input: &str) -> usize {
    0
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example1() {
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
    #[test]
    fn parse_at() {
        let parsed = parse_facts("A is at 10606,13707");
        assert_eq!(Fact::At((10606, 13707)), *parsed.get("A").unwrap());
    }
    #[test]
    fn parse_from() {
        let parsed = parse_facts("B is +17,-161 from A");
        assert_eq!(
            Fact::IsFrom((17, -161), "A".to_owned()),
            *parsed.get("B").unwrap()
        );
    }
    #[test]
    fn parse_between() {
        let parsed = parse_facts("SHOVEL is between F and C");
        assert_eq!(
            Fact::Between("F".to_owned(), "C".to_owned()),
            *parsed.get("SHOVEL").unwrap()
        );
    }
}
