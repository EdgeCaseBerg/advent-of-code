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

fn is_rotated_square(map: &Map, p: (usize, usize), size: usize) -> usize {
    let Some(tl) = map.get(p.0).and_then(|v| v.get(p.1)) else {
        return 0;
    };
    if *tl == Tile::Ground {
        return 0;
    }
    let mut squares = 0;
    let max_size = size;
    for size in 1..max_size {
        for width in 1..size {
            let height = size - width;
            if height == 0 {
                continue;
            }
            let tr_r = p.0 + height;
            let tr_c = p.1 + width;
            // eprintln!("check 1 {:?}", (size, tr_r, tr_c));
            let Some(Tile::Square) = map.get(tr_r).and_then(|v| v.get(tr_c)) else {
                continue;
            };
            let br_r = tr_r + width;
            let br_c = tr_c as isize - height as isize;
            if br_c < 0 {
                continue;
            }
            let br_c = br_c as usize;
            let Some(Tile::Square) = map.get(br_r).and_then(|v| v.get(br_c)) else {
                continue;
            };
            let bl_r = br_r as isize - height as isize;
            let bl_c = br_c as isize - width as isize;
            if bl_c < 0 || bl_r < 0 {
                continue;
            }
            let bl_r = bl_r as usize;
            let bl_c = bl_c as usize;
            let Some(Tile::Square) = map.get(bl_r).and_then(|v| v.get(bl_c)) else {
                continue;
            };
            squares += 1
        }
    }
    squares
}

fn part2(raw_data: &str) -> usize {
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
            let max_size = total_rows + total_cols.saturating_sub(c);
            squares += is_rotated_square(&map, (r, c), max_size);
        }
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
// too high 17907
// too high 7334
