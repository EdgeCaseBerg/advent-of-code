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

type Point = (isize, isize);
fn sq_distance(p1: Point, p2: Point) -> isize {
    p1.0.saturating_sub(p2.0) * p1.0.saturating_sub(p2.0)
        + p1.1.saturating_sub(p2.1) * p1.1.saturating_sub(p2.1)
}

fn dot(a: Point, b: Point) -> isize {
    a.0 * b.0 + a.1 * b.1
}

struct Partners {
    tl_corner: Point,
    partners: Vec<Point>,
    squares: usize,
}

use std::collections::HashMap;

impl Partners {
    fn count_squares(&self) -> usize {
        //
        self.squares / 4
    }
    // this is going to overcount by at least x4? Since we're checking each point against each other point
    // so even though we walk along the top left corner, so if you get 71630 then drop it to 17907... but thats still too high by far.
    fn constrain(&mut self) {
        let mut h: HashMap<_, Vec<_>> = HashMap::new();
        // Compute distance from tl corner to every other point
        for p in self.partners.iter() {
            let d = sq_distance(self.tl_corner, *p);
            h.entry(d).or_default().push(p);
        }
        // retain only points with same distance from corner, this gets us 2 points that should be perpindicular to each other
        // note: I don't think is quite right. the idea is, but does our grid really work this way...
        // using isqrt would round down which might be wrong. but is it possible  and probably that squared distance results in dups?
        let mut potential = h.clone();
        potential.retain(|k, values| values.len() == 2);

        for (_, v) in potential {
            let (or, oc) = self.tl_corner;
            let a = (v[0].0 - or, v[0].1 - oc);
            let b = (v[1].0 - or, v[1].1 - oc);
            if dot(a, b) == 0 {
                // if these are perpindicular then the only question is if there's a third point to connect them all.
                let fourth_point = (or + v[0].0 + v[1].0, oc + v[0].1 + v[1].1);
                let fd = sq_distance(self.tl_corner, fourth_point);
                if h.entry(fd)
                    .or_default()
                    .iter()
                    .find(|p| ***p == fourth_point)
                    .is_some()
                {
                    // we have found a square.
                    self.squares += 1;
                }
            }
        }
    }
}

// idea for tomorrow:
// bend them and make Ls of different sizes.
// 2 -> .. and .
//             .
// but 3 -> ... and .. and .  and .
//                   .     ..     .
//                                .
// I suppose? all the sides of a square should be the same size/shape when rotated to on at least two ways.
// there's also the obseration here
//
// ....#..
// .......
// #......
// .......
// ......#
// .......
// ..#....
//
// if you travel from one to the next you go 2 over, 4 down, then 2 down, 4 over then 2 over and 4 up, then 2 up and 4 over.
// could following this sort of clockwise motion from one place to the next be a way to sort of walk the square? We'd still have
// a hell of a lot of combos to try with doing each corner then walking out and then folding to see if hit a ground to continue

fn is_rotated_square(map: &Map, p: (usize, usize), size: usize) -> bool {
    let tl = map.get(p.0).and_then(|v| v.get(p.1));
    let bl = map.get(p.0 + size).and_then(|v| v.get(p.1));
    let tr = map.get(p.0).and_then(|v| v.get(p.1 + size));
    let br = map.get(p.0 + size).and_then(|v| v.get(p.1 + size));
    match (tl, tr, bl, br) {
        (Some(Tile::Square), Some(Tile::Square), Some(Tile::Square), Some(Tile::Square)) => true,
        _ => false,
    }
}

fn part2(raw_data: &str) -> usize {
    let map = get_map(raw_data);
    let points: Vec<Point> = map
        .into_iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.into_iter()
                .enumerate()
                .filter_map(move |(c, tile)| match tile {
                    Tile::Ground => Some((r as isize, c as isize)),
                    _ => None,
                })
        })
        .collect();
    let mut potentials: Vec<_> = (0..points.len())
        .map(|i| Partners {
            tl_corner: points[i].clone(),
            partners: points.clone(),
            squares: 0,
        })
        .collect();
    let mut squares = 0;
    for possible_square in potentials.iter_mut() {
        possible_square.constrain();
        squares += possible_square.count_squares();
    }
    squares
}

#[cfg(test)]
mod tests2 {
    use super::*;
    #[test]
    fn examples() {
        let one_square = [
            "#...#
.....
.....
.....
#...#
",
            ".#...
....#
.....
#....
...#.
",
            "..#..
.....
#...#
.....
..#..
",
            "....#..
.......
#......
.......
......#
.......
..#....
",
        ];
        for input in one_square {
            assert_eq!(1, part2(input));
        }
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
        assert_eq!(
            196,
            part2(
                "#######
#######
#######
#######
#######
#######
#######
"
            )
        );
    }
}
