use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {}", part1(&raw_data));
    eprintln!("p2: {}", part2(&raw_data));
}
fn part1(input: &str) -> usize {
    // I'm pretty sure what we need to do is compute properties of the mundane
    // maps and then use that at each layer above to influence and inform searches
    // above us.
    // For example, in the given example code T is open from all 4 directions and
    // can be traverse from each entrance to exit in [t,d,l,r] steps. Then, room
    // t is only able to allow left to down paths, and up to right paths. that
    // means you can't enter it from certain directions if you're wanting to
    // move across it from left to right, you'd have to pass through it. For 9,
    // you can enter it, but there is no open path to follow so effectively, it's
    // a dead end and a wall in the layer above it. Room 2 allows traversals of
    // down to right, left to up. So, for each mundane grid we can compute the
    // path count from direction to direction (r, id->od, steps) and I suppose
    // have a none or some sort of blocked status to report. Then, in recursive
    // mode, we can tell which moves are available to walk, and the steps are
    // precomputed so we can sum those up. Since each map is expande from itself,
    // then if we solve and cache it once, then when we expand it and want to travel
    // through it from direction d1 out through d2, we should be able to tell how
    // many steps that would take / if its possible to do so.
    // given that even recursive rooms expand to larger portions of themselves and
    // other maps. solving this dynamic programing style where we only compute
    // the shortest paths through the mundance once, then shortested path throw
    // the recursive structure, should give us a cached baseline for then counting
    // the total number of steps. Though I think the hardest thing here is trying to
    // figure out what the right representation and function calls are to do this.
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
#[derive(Debug, Clone)]
struct Schematic {
    definitions: Vec<RoomDefinition>,
}
impl Schematic {
    fn deploy_mundane(&self, name: char) -> &Grid<Tile> {
        let def = self
            .definitions
            .iter()
            .find(|&def| def.name == name)
            .expect(&format!("schematic missing name {}", name));
        &def.mundane
    }
}
fn parse(input: &str) -> Schematic {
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
    Schematic { definitions: rooms }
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
        let defs = parse(&EXAMPLE_INPUT).definitions;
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
