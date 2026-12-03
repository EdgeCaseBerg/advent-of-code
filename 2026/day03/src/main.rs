use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1 squares: {}", part1(&raw_data));
    eprintln!("p2 squares: {}", part2(&raw_data));
}

#[derive(Copy, Clone, PartialEq, Debug)]
enum Tile {
    Ground,
    Square,
}
type Map = Vec<Vec<Tile>>;
fn get_map(raw_data: &str) -> Map {
    raw_data
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Tile::Square,
                    '.' => Tile::Ground,
                    _ => {
                        unreachable!()
                    }
                })
                .collect()
        })
        .collect()
}

fn is_square(map: &Map, p: (usize, usize), size: usize) -> bool {
    let tl = map.get(p.0).and_then(|v| v.get(p.1));
    let bl = map.get(p.0 + size).and_then(|v| v.get(p.1));
    let tr = map.get(p.0).and_then(|v| v.get(p.1 + size));
    let br = map.get(p.0 + size).and_then(|v| v.get(p.1 + size));
    match (tl, tr, bl, br) {
        (Some(Tile::Square), Some(Tile::Square), Some(Tile::Square), Some(Tile::Square)) => true,
        _ => false,
    }
}

fn part1(raw_data: &str) -> usize {
    let map = get_map(raw_data);
    let total_rows = map.len();
    let mut squares = 0;
    for (r, row) in map.iter().enumerate() {
        let total_cols = row.len();
        for (c, tile) in row.iter().enumerate() {
            if *tile == Tile::Ground {
                continue;
            }
            let max_size = total_cols.saturating_sub(c);
            for s in 1..max_size {
                if is_square(&map, (r, c), s) {
                    squares += 1;
                }
            }
        }
    }
    squares
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(
            1,
            part1(
                "#...#
.....
.....
.....
#...#
"
            )
        );
        assert_eq!(
            1,
            part1(
                ".#..#
.....
.....
.#..#
.....
"
            )
        );
        assert_eq!(
            2,
            part1(
                "#..#
.##.
.##.
#..#
"
            )
        );
    }
}
fn part2(raw_data: &str) -> usize {
    todo!();
}

#[cfg(test)]
mod tests2 {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(
            1,
            part2(
                ".#...
....#
.....
#....
...#.
"
            )
        );
        assert_eq!(
            1,
            part2(
                "..#..
.....
#...#
.....
..#..
"
            )
        );
        assert_eq!(
            1,
            part2(
                "....#..
.......
#......
.......
......#
.......
..#....
"
            )
        );
        assert_eq!(
            5,
            part2(
                "#.###
.##.#
##.##
.#.#.
.##.#
"
            )
        );
        assert_eq!(
            6,
            part2(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"
            )
        );
        assert_eq!(
            6,
            part2(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"
            )
        );
    }
}
