// use std::collections::HashMap;
use std::collections::HashSet;
use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("{}", part1(&raw_data));
    eprintln!("{}", part2(&raw_data));
}
type Region = Vec<Vec<Tile>>;
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Instruction {
    Up,
    Down,
    Left,
    Right,
}
type Point = (isize, isize);
impl Instruction {
    fn dxdy(&self) -> Point {
        match self {
            Instruction::Up => (-1, 0),
            Instruction::Down => (1, 0),
            Instruction::Left => (0, -1),
            Instruction::Right => (0, 1),
        }
    }
    fn all() -> [Instruction; 4] {
        [
            Instruction::Up,
            Instruction::Down,
            Instruction::Left,
            Instruction::Right,
        ]
    }
}
fn robot_may_move_to(p: Point, in_region: &Region) -> bool {
    let Some(tile) = in_region
        .get(p.0 as usize)
        .and_then(|r| r.get(p.1 as usize))
    else {
        return false;
    };
    match tile {
        Tile::Path | Tile::Shelter => true,
        _ => false,
    }
}
fn path_length_to_goal_from(board: &Region, from: Point, to: Point) -> Option<usize> {
    let mut q = vec![];
    let mut seen = HashSet::new();
    q.push((from, 0));
    let mut potential_shelter_steps = vec![];
    while let Some((p, steps)) = q.pop() {
        if seen.contains(&p) {
            continue;
        }
        seen.insert(p);
        for direction in Instruction::all() {
            let (dx, dy) = direction.dxdy();
            let target = (p.0 + dy, p.1 + dx);
            let Some(tile) = board
                .get(target.0 as usize)
                .and_then(|r| r.get(target.1 as usize))
            else {
                continue;
            };
            if robot_may_move_to(target, &board) {
                if target == to {
                    potential_shelter_steps.push(steps + 1);
                    seen.insert(target);
                } else {
                    q.push((target, steps + 1));
                }
            }
        }
    }
    // eprintln!("steps: {:?}", (from, to, &potential_shelter_steps));
    potential_shelter_steps.iter().min().map(|s| *s as usize)
}
fn locations_of(region: &Region, ttype: Tile) -> Vec<Point> {
    region
        .iter()
        .enumerate()
        .map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter_map(|(c, &tile)| {
                    if tile == ttype {
                        Some((r as isize, c as isize))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        })
        .flatten()
        .collect()
}

fn part1(raw_data: &str) -> usize {
    // it looks to me like , for each region, we need to compute the
    // shortest path for each Robot -> Shelter, then sort those paths
    // so that we can select the smallest set of Robot + Shelter combinations
    // to get the minimal set of steps for each robot to take. Should be simple
    // with djkistra
    let regions = parse(raw_data);
    let mut total_mult = 1;
    for region in regions {
        let robot_positions = locations_of(&region, Tile::Robot);
        let mut shelter_positions = locations_of(&region, Tile::Shelter);
        let mut min_steps = 0;
        for robot in robot_positions {
            let closest_shelter = shelter_positions
                .iter()
                .map(|&shelter| {
                    // min steps to this shelter
                    (
                        path_length_to_goal_from(&region, robot, shelter).unwrap_or(usize::MAX),
                        shelter,
                    )
                })
                .min_by_key(|t| t.0)
                .expect("no shelters remain?");
            min_steps += closest_shelter.0;
            shelter_positions = shelter_positions
                .into_iter()
                .filter(|t| *t != closest_shelter.1)
                .collect();
        }
        total_mult *= min_steps;
    }
    total_mult
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Search {
    robot: Point,
    shelter: Point,
    lowest_score: isize,
    current_score: isize,
}
fn min_broadcast_instructions(region: &Region, state: &[Search]) -> usize {
    1
}
fn part2(raw_data: &str) -> usize {
    // this feels like an A* type situation, but also we now
    // need to keep track of the actual changes to the board itself
    // which probably means we need to clone the board each time we move
    // so that when we're walking the path we have the correct placement.
    // that, or we need to lift the robots out of the grid into a separate
    // list to track their positions... probably that. Anyway, inspecting
    // the input shows that there's walls between each robot and the others
    // so each one should line up with only exactly one shelter and they don't
    // share as far as I can tell.
    let regions = parse(raw_data);
    let mut total_mult = 1;
    for region in regions {
        let robot_positions = locations_of(&region, Tile::Robot);
        let search_state: Vec<_> = robot_positions
            .into_iter()
            .map(|robot| {
                // As far as I can tell each robot has a wall of crystal between
                // each, so we should be okay to filter_map and min_by_key.
                let (steps, shelter) = locations_of(&region, Tile::Shelter)
                    .into_iter()
                    .filter_map(|shelter| {
                        path_length_to_goal_from(&region, robot, shelter)
                            .map(|steps| (steps, shelter))
                    })
                    .min_by_key(|t| t.0)
                    .expect("no shelter found for robot");
                Search {
                    robot,
                    shelter,
                    lowest_score: steps as isize,
                    current_score: isize::MAX,
                }
            })
            .collect();
        total_mult *= min_broadcast_instructions(&region, &search_state);
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    fn test_region_1_parsed() -> Region {
        let raw_data = test_region_1();
        let regions = parse(raw_data);
        regions[0].clone()
    }
    fn test_region_1() -> &'static str {
        "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
"
    }
    fn test_region_2() -> &'static str {
        "#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################"
    }
    fn test_region_3() -> &'static str {
        "#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"
    }
    #[test]
    fn example_1_left() {
        let robot_pos = (1, 1);
        let shelter_pos = (5, 5);
        let region = test_region_1_parsed();
        assert_eq!(
            Some(8),
            path_length_to_goal_from(&region, robot_pos, shelter_pos)
        );
    }
    #[test]
    fn example_2_middle() {
        let robot_pos = (1, 7);
        let shelter_pos = (5, 11);
        let region = test_region_1_parsed();
        assert_eq!(
            Some(8),
            path_length_to_goal_from(&region, robot_pos, shelter_pos)
        );
    }
    #[test]
    fn example_3_left() {
        let robot_pos = (1, 13);
        let shelter_pos = (5, 17);
        let region = test_region_1_parsed();
        assert_eq!(
            Some(12),
            path_length_to_goal_from(&region, robot_pos, shelter_pos)
        );
    }
    #[test]
    fn example_middle_fewest() {
        assert_eq!(36, part1(test_region_2()));
    }
    #[test]
    fn example_bottom_fewest() {
        assert_eq!(48, part1(test_region_3()));
    }
    #[test]
    fn example_p2_walk() {
        assert_eq!(21, part2(test_region_1()));
        assert_eq!(16, part2(test_region_2()));
        assert_eq!(34, part2(test_region_3()));
    }
}
