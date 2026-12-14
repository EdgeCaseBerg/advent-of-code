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

type Grid<T> = Vec<Vec<T>>;
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Tile {
    Wall,
    Path,
}
#[derive(Debug, Clone)]
struct RoomDefinition {
    name: char,
    recursive: Grid<char>,
    mundane: Grid<Tile>,
}
fn parse(input: &str) -> Vec<RoomDefinition> {
    use std::iter::Peekable;
    use std::str::Lines;
    let mut iter = input.lines().peekable();
    let mut rooms = vec![];
    fn chomp(lines: &mut Peekable<Lines>) {
        while let Some(next) = lines.peek() {
            if next.is_empty() {
                lines.next();
                continue;
            }
            break;
        }
    }
    fn room_name(lines: &mut Peekable<Lines>) -> char {
        let l = lines.next().expect("expected line for room name");
        assert!(l.ends_with(":"));
        let words: Vec<_> = l.split(" ").collect();
        match words.as_slice() {
            ["Room", name] => {
                assert_eq!('"', name.chars().nth(0).expect("no quote in name? 0"));
                assert_eq!('"', name.chars().nth(2).expect("no quote in name? 2"));
                name.chars().nth(1).expect("no room name")
            }
            _ => {
                panic!("unexpected words for room name {:?}", words);
            }
        }
    }
    fn recursive(lines: &mut Peekable<Lines>) -> Grid<char> {
        let mut rows = vec![];
        while let Some(line) = lines.next() {
            if line.is_empty() {
                break;
            }
            let room_row: Vec<char> = line.chars().collect();
            rows.push(room_row);
        }
        rows
    }
    fn mundane(lines: &mut Peekable<Lines>) -> Grid<Tile> {
        let mut rows = vec![];
        while let Some(line) = lines.next() {
            if line.is_empty() {
                break;
            }
            let room_row: Vec<Tile> = line
                .chars()
                .filter(|c| !c.is_whitespace())
                .map(|c| match c {
                    '.' => Tile::Path,
                    '#' => Tile::Wall,
                    _ => panic!("unexpected tile in mundane room {:?}", c),
                })
                .collect();
            rows.push(room_row);
        }
        rows
    }
    while let Some(next) = iter.peek() {
        chomp(&mut iter);
        let name = room_name(&mut iter);
        chomp(&mut iter);
        let recursive = recursive(&mut iter);
        chomp(&mut iter);
        let mundane = mundane(&mut iter);
        rooms.push(RoomDefinition {
            name,
            recursive,
            mundane,
        });
    }
    rooms
}

#[cfg(test)]
mod tests {
    const EXAMPLE_INPUT: &str = r#"
Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
    "#;
    use super::*;
    #[test]
    fn parse_test() {
        let defs = parse(&EXAMPLE_INPUT);
        assert_eq!(4, defs.len(), "{:?}", defs);
        assert_eq!('T', defs[0].name, "{:?}", defs);
        assert_eq!('t', defs[1].name, "{:?}", defs);
        assert_eq!('9', defs[2].name, "{:?}", defs);
        assert_eq!('2', defs[3].name, "{:?}", defs);
        use Tile::*;
        assert_eq!(vec!['t', '2', 't', 't', 't'], defs[2].recursive[2]);
        assert_eq!(vec![Path, Path, Wall, Path, Path], defs[2].mundane[2]);
    }
}
