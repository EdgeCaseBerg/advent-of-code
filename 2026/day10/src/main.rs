use std::collections::HashMap;
use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("{}", part1(&raw_data));
    eprintln!("{}", part2(&raw_data));
}
type Region = Vec<Vec<Tile>>;
#[derive(Debug, Copy, Clone)]
enum Tile {
    Crystal,
    Path,
    Robot,
    Shelter,
}
fn parse(raw_data: &str) -> Vec<Region> {
    raw_data
        .split("\n\n")
        .filter(|r| !r.is_empty())
        .collect::<Vec<&str>>()
        .into_iter()
        .map(|region_lines| {
            region_lines
                .lines()
                .map(|line| {
                    line.chars()
                        .map(|c| match c {
                            '#' => Tile::Crystal,
                            '.' => Tile::Path,
                            '@' => Tile::Robot,
                            'S' => Tile::Shelter,
                            _ => unreachable!(),
                        })
                        .collect()
                })
                .collect()
        })
        .collect()
}
fn print_region(r: &Region) {
    r.iter().for_each(|row| {
        row.iter().for_each(|c| {
            eprint!(
                "{}",
                match c {
                    Tile::Crystal => '#',
                    Tile::Path => '.',
                    Tile::Robot => '@',
                    Tile::Shelter => 'S',
                }
            );
        });
        eprintln!("");
    })
}

fn part1(raw_data: &str) -> impl std::fmt::Display {
    // it looks to me like , for each region, we need to compute the
    // shortest path for each Robot -> Shelter, then sort those paths
    // so that we can select the smallest set of Robot + Shelter combinations
    // to get the minimal set of steps for each robot to take. Should be simple
    // with djkistra
    let regions = parse(raw_data);
    print_region(&regions[0]);
    0
}

fn part2(raw_data: &str) -> impl std::fmt::Display {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example0() {
        assert!(false);
    }
}
