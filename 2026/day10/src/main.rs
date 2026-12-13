use std::cmp::Ordering;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::fs;
use std::hash::Hash;
use std::hash::Hasher;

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
    let mut q = VecDeque::new();
    let mut seen = HashSet::new();
    q.push_back((from, 0));
    let mut potential_shelter_steps = vec![];
    while let Some((p, steps)) = q.pop_front() {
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
                    q.push_back((target, steps + 1));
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

#[derive(Debug, Clone, Eq, PartialOrd)]
struct Search {
    robot: Point,
    shelter: Point,
    current_score: isize,
}
impl Ord for Search {
    fn cmp(&self, other: &Search) -> Ordering {
        self.current_score.cmp(&other.current_score)
    }
}
impl Hash for Search {
    // implement hash ourselves so that steps doesnt get taken into account
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.robot.hash(state);
    }
}
impl PartialEq for Search {
    fn eq(&self, other: &Self) -> bool {
        self.robot == other.robot
    }
}
#[derive(Debug, Clone, Eq, PartialOrd)]
struct Group {
    states: Vec<Search>,
    steps: usize,
}
impl Group {
    fn score(&self) -> isize {
        self.states
            .iter()
            .fold(0, |acc, s| acc.max(s.current_score))
            + self.steps as isize
    }
    fn is_goal_state(&self) -> bool {
        self.states
            .iter()
            .fold(true, |acc, state| acc && state.robot == state.shelter)
    }
    fn broadcast(
        &self,
        instruction: Instruction,
        region: &Region,
        shortest_paths: &HashMap<Point, Vec<Vec<usize>>>,
    ) -> Group {
        let mut new_group_state = self.clone();
        for state in new_group_state.states.iter_mut() {
            let (dy, dx) = instruction.dxdy();
            let mut p = state.robot.clone();
            p.0 += dy;
            p.1 += dx;
            if robot_may_move_to(p, &region) {
                // TODO: all robots are in their own lanes so we don't
                // consider the case of them hitting each other here.
                state.robot = p;
            }
        }
        new_group_state.steps += 1;
        new_group_state.compute_score(&region, &shortest_paths);
        new_group_state
    }
    fn compute_score(&mut self, region: &Region, shortest_paths: &HashMap<Point, Vec<Vec<usize>>>) {
        // fn d(p: Point, q: Point, _r: &Region) -> isize {
        //     (p.0 - q.0).abs() + (p.1 - q.1).abs()
        // }
        // fn path(p: Point, q: Point, r: &Region) -> isize {
        //     path_length_to_goal_from(&r, p, q).expect("?") as isize // unwrap_or(usize::MAX) as isize
        // }
        for state in self.states.iter_mut() {
            // eprintln!("robot at {:?}", state.robot);
            // state.shortest_paths.iter().for_each(|r| {
            //     r.iter().for_each(|c| {
            //         if *c == usize::MAX {
            //             eprint!(" x ");
            //         } else {
            //             eprint!(" {:?} ", c);
            //         }
            //     });
            //     eprintln!("");
            // });
            state.current_score = *shortest_paths
                .get(&state.shelter)
                .expect("no shortest_paths for this shelter")
                .get(state.robot.0 as usize)
                .and_then(|v| v.get(state.robot.1 as usize))
                .unwrap() as isize;
            // state.current_score = d(state.robot, state.shelter, &region) as isize;
            // d(state.robot, state.shelter)
            // + path(state.robot, state.shelter, &region)
        }
    }
    fn has_changed(&self, new_state: &Group) -> bool {
        let mut changed = false;
        for (state, new_state) in self.states.iter().zip(&new_state.states) {
            changed = changed || (state.robot != new_state.robot);
        }
        changed
    }
}
impl Ord for Group {
    fn cmp(&self, other: &Group) -> Ordering {
        self.score().cmp(&other.score())
    }
}
impl Hash for Group {
    // implement hash ourselves so that steps doesnt get taken into account
    fn hash<H: Hasher>(&self, state: &mut H) {
        for s in &self.states {
            s.robot.hash(state);
        }
    }
}
impl PartialEq for Group {
    fn eq(&self, other: &Self) -> bool {
        self.states == other.states
    }
}
fn min_broadcast_instructions(region: &Region, states: Vec<(Search, Vec<Vec<usize>>)>) -> usize {
    let tmp_states: Vec<_> = states.iter().map(|t| t.0.clone()).collect();
    let shortest_paths: HashMap<_, _> = states
        .into_iter()
        .map(|(s, shortest_paths)| (s.shelter.clone(), shortest_paths))
        .collect();
    let states = tmp_states;
    eprintln!(
        "beginning search of region with size: {},{}",
        region.len(),
        region[0].len()
    );
    let mut q = BinaryHeap::new();
    let mut g = Group {
        states: states.clone(),
        steps: 0,
    };
    let mut best_score = HashMap::new();
    g.compute_score(&region, &shortest_paths);
    q.push(Reverse(g));
    while let Some(Reverse(group)) = q.pop() {
        // eprintln!("{:?}", &new_group_state);
        if group.is_goal_state() {
            return group.steps;
        }
        if best_score
            .get(&group)
            .is_some_and(|steps| group.steps > *steps)
        {
            continue;
        }
        for instruction in Instruction::all() {
            let new_group_state = group.broadcast(instruction, &region, &shortest_paths);
            if group.has_changed(&new_group_state) {
                // eprintln!("explore {instruction:?}");
                // eprintln!(
                //     "robots0: {:?}",
                //     group.states.iter().map(|s| s.robot).collect::<Vec<_>>()
                // );
                // eprintln!(
                //     "robots1: {:?}",
                //     new_group_state
                //         .states
                //         .iter()
                //         .map(|s| s.robot)
                //         .collect::<Vec<_>>()
                // );
                match best_score.get(&new_group_state) {
                    None => {
                        best_score.insert(new_group_state.clone(), new_group_state.steps);
                        q.push(Reverse(new_group_state));
                    }
                    Some(previous_score) => {
                        if *previous_score > new_group_state.steps {
                            best_score.insert(new_group_state.clone(), new_group_state.steps);
                            q.push(Reverse(new_group_state));
                        }
                    }
                }
            }
        }
    }
    1
}
fn distances_from_shelter(shelter: Point, region: &Region) -> Vec<Vec<usize>> {
    let mut d = vec![];
    for r in 0..region.len() {
        let mut row = vec![];
        for c in 0..region[r].len() {
            if let Tile::Path = region[r][c] {
                if let Some(distance) =
                    path_length_to_goal_from(&region, shelter, (r as isize, c as isize))
                {
                    row.push(distance);
                } else {
                    row.push(usize::MAX);
                }
            } else if let Tile::Shelter = region[r][c] {
                row.push(0);
            } else if let Tile::Robot = region[r][c] {
                let mut tmp = region.clone();
                tmp[r][c] = Tile::Path;
                if let Some(distance) =
                    path_length_to_goal_from(&tmp, shelter, (r as isize, c as isize))
                {
                    row.push(distance);
                } else {
                    row.push(usize::MAX);
                }
            } else {
                row.push(usize::MAX);
            }
        }
        d.push(row);
    }
    eprintln!("path precomputation complete");
    d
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
                let path_cache = distances_from_shelter(shelter, &region);
                // eprintln!("wtf? {shelter:?}");
                // path_cache.iter().for_each(|r| {
                //     r.iter().for_each(|c| {
                //         if *c == usize::MAX {
                //             eprint!(" x ");
                //         } else {
                //             eprint!(" {:?} ", c);
                //         }
                //     });
                //     eprintln!("");
                // });
                // eprintln!("wtf?");
                (
                    Search {
                        robot,
                        shelter,
                        current_score: isize::MAX,
                    },
                    path_cache,
                )
            })
            .collect();
        // remove the robots from the region so that we can 'move' them
        // more easily and compare things without having to clone the entire
        // region each time within the broadcast
        let mut region = region.clone();
        locations_of(&region, Tile::Robot)
            .into_iter()
            .for_each(|robot| {
                region[robot.0 as usize][robot.1 as usize] = Tile::Path;
            });
        total_mult *= min_broadcast_instructions(&region, search_state);
    }
    total_mult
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
    fn trivial_p2_walk() {
        let trivial = "
###################
#@#...#@#...#@#...#
#.#.#.#.###.#.#####
#.#.#.#.#.#.#.#...#
#.#####.#####.#####
#....S#....S#....S#
###################";
        assert_eq!(8, part2(trivial));
    }
    #[test]
    fn trivial_p2_walk2() {
        let trivial = "
###################
#@#...#@#...#@#...#
#.#.#.#.###.#.#####
#.#.#.#.#.#.#.#...#
#.#####.#####.#.#.#
#....S#....S#...#S#
###################";
        assert_eq!(12, part2(trivial));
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
    fn example_p2_region_1_walk() {
        assert_eq!(21, part2(test_region_1()));
    }
    #[test]
    fn example_p2_region_2_walk() {
        assert_eq!(16, part2(test_region_2()));
    }
    #[test]
    fn example_p2_region_3_walk() {
        assert_eq!(34, part2(test_region_3()));
    }
}
