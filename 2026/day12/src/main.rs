use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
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
    let schematic = parse(input);
    let initial_room = 'T';
    // each room at each level will have a different cost, therefore a different
    // isomap. This should be fine, there are 36 rooms, 8 levels where the lowest
    // one is the mundane path
    let mut cache: HashMap<(char, Level), Vec<IsoMap>> = schematic
        .definitions
        .iter()
        .map(|definition| ((definition.name, 0), schematic.isomorph(definition.name)))
        .collect();
    // We now have the base layer, so we "just" need to recursively expand each room
    // and solve them into the appropriate isomap which can then be solved and counted
    // in such a way that we can walk from left to right without failing and whatnot.
    /* MAJOR IMPORTANT THING THAT MOMOI NEEDS TO TELL YOU.
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣤⣴⣿⣿⣿⣷⣤⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣰⣾⠿⡋⠕⠶⣆⢿⣿⣿⣧⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢠⣾⢟⡥⠊⣡⣤⡤⠿⠼⠿⠿⣿⣧⣤⣀⡀⠀⣀⣤⣶⣶⡾⠟⠛⢿⣿⣿⣶⣄⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣤⣿⠵⠛⠋⠉⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠉⠙⠛⠯⣤⡖⠚⠛⠛⡇⢻⣿⣿⣿⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣠⠶⠉⣀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠰⠶⣍⠳⣆⠀⡆⣸⣿⣿⣿⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢠⠞⢁⡴⠋⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠙⡄⠘⢣⣱⣿⣿⣿⣿⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣸⠃⡰⠋⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⡤⣻⠀⠀⠀⢻⠀⠈⢻⣿⣿⣿⡟⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣇⣼⠁⠀⠀⠀⣀⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣀⡠⠴⠊⠉⠀⣿⠀⠀⠀⠈⡇⠀⠈⢻⣿⣿⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⡜⠉⣧⣤⣤⠤⠖⠹⢥⣤⡤⠤⠴⠢⢤⣤⠴⠒⠊⠉⠀⠀⠀⠀⠀⡏⠀⠀⠀⠀⡁⠀⠀⠘⣿⣿⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣸⠁⠀⢀⡜⠀⠀⠀⠀⠀⠘⠇⠀⠀⠀⠀⠀⠀⢀⣀⠤⠄⠀⠀⠀⠀⢷⠀⠀⠀⢀⠇⠀⠀⠀⣿⣿⣧⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣇⡠⠤⠼⢡⣿⣶⣤⣤⣄⣀⡀⠀⠀⠀⠀⠀⠐⠉⡁⠀⠀⠀⠀⠀⠀⠀⠙⠦⣀⠞⠀⠀⠀⢰⣿⣿⣿⡀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⡞⠉⠀⠀⠀⠀⠉⠉⠉⠉⠉⢉⡁⠀⢀⡀⠀⠀⠀⠰⣿⣤⣤⡀⠀⠀⠀⠀⠀⣤⠋⠀⠀⠀⠀⢸⣿⣿⣿⣧⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⣀⣈⣇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⢻⠟⠁⠘⢤⡤⠀⠀⠀⠙⠛⠻⠿⠦⢤⣠⠞⠀⠀⠀⠀⠀⠀⢸⣿⣿⣿⣿⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⣠⠞⠉⣩⠏⠳⠦⣀⡀⠀⠀⠀⠀⠀⠀⠀⢸⡀⢀⣠⠞⠀⠀⠀⠀⠀⠀⠀⠀⠀⢸⢁⣀⠀⣀⠶⠚⠙⠒⠚⢿⣿⣿⢿⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⡏⣶⠚⠉⠀⠀⢀⡼⠉⠑⠒⠤⣤⣀⡀⠀⠈⠉⠉⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣸⣿⣿⣶⠉⠀⠀⠀⠀⠀⢠⠟⠋⢸⡆⠀⠀
    ⠀⠀⠀⠀⠀⠀⠻⣄⣻⣟⠛⠋⠁⢀⣀⣀⠤⢚⡽⠁⡏⣙⡻⢿⡒⠒⠒⢤⣤⣤⡤⢤⡤⠴⠚⠛⠉⠀⣿⠙⢤⣀⣀⣀⣀⡠⠞⠀⠀⢸⠃⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠈⠉⠻⡀⣠⠞⠉⠉⠙⣦⡾⠀⠀⠉⡹⠇⠈⣱⠲⠚⠉⠁⡾⣴⠉⠀⠀⠀⠀⠀⠀⠈⠶⠤⠭⢭⠽⠏⣁⣠⠀⣀⠾⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢳⡝⢒⡦⣤⣄⡀⢻⣿⣿⣿⣀⣤⣤⣼⣧⠒⠛⠛⠋⣿⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣤⠗⠛⠋⠁⠸⠛⠁⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⡨⢏⡹⠓⠢⠬⣿⣿⣿⣿⣿⣿⣿⣿⣿⠤⠤⠤⠤⠽⢤⣄⣀⣀⣀⣀⢀⣀⡤⠛⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⣀⠞⣡⠎⠁⠀⠀⣠⣿⡿⡿⠟⠹⣿⣿⣿⡏⠉⠁⠒⠒⢶⠒⠒⠛⢻⡏⠙⠛⠛⠋⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⣠⣾⣧⣼⠇⠀⠀⠀⣼⣿⠟⠀⠀⠀⠀⠀⢻⣿⣧⠀⠀⠀⠀⠈⡄⠀⠀⠸⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠛⢿⣿⣿⣦⣄⣠⣼⣿⣋⣀⠀⠀⠀⠀⠀⠸⣿⣿⡀⠀⠀⠀⠀⡇⠀⠀⠀⠸⡄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠙⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣶⣶⣶⣶⣿⣿⣷⠀⠀⠀⣀⣿⣦⣴⣶⣶⣷⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠙⣻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠟⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣼⣿⣿⣿⣷⣍⣩⠟⠛⠛⠛⠛⠛⢻⣟⣿⣿⣿⡛⢋⠏⠉⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣾⣿⣿⣿⣿⡿⠛⠁⠀⠀⠀⠀⠀⠀⠸⣿⣿⣿⣿⣿⣿⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠘⠛⠛⠛⠛⠋⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠘⢿⣿⣿⣿⣿⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    As noted in the puzzle text:
     "To get the final map, after all recursive expansions have been performed,
      you will still need to perform the final step of deploying all rooms shown
      in your map in mundane mode." 

      aka I needed to request my program to solve depth NINE not eight to get the
      real number because my solde_depth is looking at all the levels of the recusive
      map where depth 0 is just the mundane one. But we need that final expansion at the
      end as well, so here to get depth "8" we really ask for depth 9
     */
    solve_depth(&schematic, &mut cache, 9);
    let costs = &cache[&(initial_room, 9)];
    dbg!(costs);
    for depth in 0..=9 {
        let iso = &cache[&(initial_room, depth)];

        let left_to_right = iso
            .iter()
            .find(|iso| iso.enter == Direction::Left && iso.exit == Direction::Right);

        eprintln!("Depth {}: {:?}", depth, left_to_right);
    }
    if let Some(isomap) = costs
        .iter()
        .find(|iso| iso.enter == Direction::Left && iso.exit == Direction::Right)
    {
        isomap.steps
    } else {
        panic!("no entrance on the left or exit on the right for T, which is wrong!");
    }
}
fn solve_depth(
    schematic: &Schematic,
    cache: &mut HashMap<(char, Level), Vec<IsoMap>>,
    depth: usize,
) {
    let rooms: HashMap<char, _> = if depth == 0 {
        // at depth 0 we just need to traverse the mundane rooms which is easy.
        // because we already precomputed them in part1's setup
        // cache
        //     .iter()
        //     .filter(|(k, _)| k.1 == 0)
        //     .map(|(k, v)| (k.0, v))
        //     .collect()
        return;
    } else {
        // at depth n, we need the layer underneath us to be solved first
        solve_depth(&schematic, cache, depth - 1);
        // then, with that solved, we can pull out the room isomorphs for traversal:
        cache
            .iter()
            .filter(|(k, _)| k.1 == depth - 1)
            .map(|(k, v)| (k.0, v))
            .collect()
    };
    // Now that we have the room isomorphs, the layer needs to be traverse.
    // so that we can resolve THIS layer (which potentialy is fed to the one above us)
    let solved: Vec<(char, Vec<IsoMap>)> = schematic
        .definitions
        .iter()
        .map(|def| (def.name, recursive_isomorph(&def.recursive, &rooms)))
        .collect();
    // And now that it's been solved, insert it into the cache for the previous call
    for (name, isomaps) in solved {
        cache.insert((name, depth), isomaps);
    }
}

fn recursive_isomorph(grid: &Grid<char>, isomaps: &HashMap<char, &Vec<IsoMap>>) -> Vec<IsoMap> {
    Direction::all()
        .into_iter()
        .flat_map(move |enter| {
            Direction::all()
                .into_iter()
                .filter(move |d| *d != enter)
                .filter_map(move |exit| {
                    match shortest_path_through_recursive(&grid, &isomaps, enter, exit) {
                        Some(steps) => Some(IsoMap { enter, exit, steps }),
                        None => None,
                    }
                })
        })
        .collect()
}
fn shortest_path_through_recursive(
    maze: &Grid<char>,
    isomaps: &HashMap<char, &Vec<IsoMap>>,
    enter_from: Direction,
    exit_to: Direction,
) -> Option<usize> {
    let midpoint = maze.len() / 2;
    let start = match enter_from {
        Direction::Up => (0, midpoint),
        Direction::Down => (maze.len() - 1, midpoint),
        Direction::Left => (midpoint, 0),
        Direction::Right => (midpoint, maze.len() - 1),
    };
    let goal = match exit_to {
        Direction::Up => (0, midpoint),
        Direction::Down => (maze.len() - 1, midpoint),
        Direction::Left => (midpoint, 0),
        Direction::Right => (midpoint, (maze.len() - 1)),
    };
    let Some(final_tile) = maze.get(goal.0).and_then(|v| v.get(goal.1)) else {
        panic!("The goal was not found in the maze??? {:?}", (goal, maze));
    };
    let goal_costs = isomaps[&final_tile];
    let mut weighted_q = BinaryHeap::from([Reverse((0, start, enter_from))]);
    let mut best_distances = HashMap::from([((start, enter_from), 0)]);
    while let Some(Reverse((total_steps, position, came_from))) = weighted_q.pop() {
        if best_distances
            .get(&(position, came_from))
            .is_some_and(|best| *best < total_steps)
        {
            continue;
        }

        let Some(name) = maze.get(position.0).and_then(|v| v.get(position.1)) else {
            continue;
        };
        for IsoMap { exit, steps, .. } in isomaps[&name].iter().filter(|iso| iso.enter == came_from)
        {
            let (dy, dx) = exit.dydx();
            let next_position = (position.0 as isize + dy, position.1 as isize + dx);
            if maze
                .get(next_position.0 as usize)
                .and_then(|v| v.get(next_position.1 as usize))
                .is_none()
                && position != goal
            {
                // however! if we are at the goal, we are at the edge of the maze and therefore
                // this MIGHT be the door out, so we need to record its position as well.
                // so we dont fall into this continue if that's the case. that way we can record
                // the cost of going _through_ the door out the other side.
                continue;
            }
            let next_position = (next_position.0 as usize, next_position.1 as usize);
            let final_traversal_cost = if next_position == goal {
                let Some(c) = goal_costs
                    .iter()
                    .find(|iso| iso.enter == exit.flip() && iso.exit == exit_to)
                    .map(|i| i.steps)
                else {
                    continue;
                };
                c
            } else {
                0
            };
            let steps = total_steps + steps + final_traversal_cost + 1;
            if best_distances
                .get(&(next_position, exit.flip()))
                .is_none_or(|&best_so_far| best_so_far > steps)
            {
                best_distances.insert((next_position, exit.flip()), steps);
                weighted_q.push(Reverse((steps, next_position, exit.flip())));
            }
        }
    }
    // I do compute the "off grid" tile, which technically should take the 
    // traversal step at the end into account but while doing this does allow
    // for a depth of 1 to solve, it's off by millions at depth 8 so somethings
    // not right with the idea using this. 
    // let (dy, dx) = exit_to.dydx();
    // let final_d = (
    //     (goal.0 as isize + dy) as usize,
    //     (goal.1 as isize + dx) as usize,
    // );
    // dbg!(&best_distances);
    // eprintln!("{:?}", final_d);
    // Direction::all()
    //     .iter()
    //     .filter_map(|d| best_distances.get(&(final_d, *d)).copied())
    //     .min()
    Direction::all()
        .iter()
        .filter_map(|d| best_distances.get(&(goal, *d)).copied())
        .min()
}
fn shortest_path_through_mundane(
    maze: &Grid<Tile>,
    enter_from: Direction,
    exit_to: Direction,
) -> Option<usize> {
    let midpoint = maze.len() / 2;
    assert_eq!(Tile::Path, maze[0][midpoint], "{:?}", (&maze, midpoint));
    assert_eq!(Tile::Path, maze[midpoint][0]);
    let start = match enter_from {
        Direction::Up => (0, midpoint),
        Direction::Down => (maze.len() - 1, midpoint),
        Direction::Left => (midpoint, 0),
        Direction::Right => (midpoint, maze.len() - 1),
    };
    let goal = match exit_to {
        Direction::Up => (0, midpoint),
        Direction::Down => (maze.len() - 1, midpoint),
        Direction::Left => (midpoint, 0),
        Direction::Right => (midpoint, (maze.len() - 1)),
    };
    let mut seen = HashSet::new();
    let mut q = VecDeque::new();
    q.push_front((start, 0));
    while let Some((tile, steps)) = q.pop_front() {
        if tile == goal {
            return Some(steps);
        }
        if seen.contains(&tile) {
            continue;
        }
        for direction in Direction::all() {
            let (dy, dx) = direction.dydx();
            let target = (tile.0 as isize + dy, tile.1 as isize + dx);
            if let Some(Tile::Path) = maze
                .get(target.0 as usize)
                .and_then(|v| v.get(target.1 as usize))
            {
                q.push_back(((target.0 as usize, target.1 as usize), steps + 1));
            }
        }
        seen.insert(tile);
    }
    None
}

fn part2(_input: &str) -> usize {
    0
}

type Grid<T> = Vec<Vec<T>>;
type Point = (isize, isize);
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}
impl Direction {
    fn all() -> [Direction; 4] {
        use Direction::*;
        [Up, Right, Down, Left]
    }
    fn dydx(&self) -> Point {
        use Direction::*;
        match &self {
            Up => (-1, 0),
            Right => (0, 1),
            Down => (1, 0),
            Left => (0, -1),
        }
    }
    fn flip(&self) -> Direction {
        use Direction::*;
        match self {
            Up => Down,
            Down => Up,
            Left => Right,
            Right => Left,
        }
    }
}
// A mundane map and every tile in a layer above can be reduced to the cost it takes
// to travel through the tile.
#[derive(Debug, Clone)]
struct IsoMap {
    enter: Direction,
    exit: Direction,
    steps: usize,
}
type Level = usize;
// ═ ║ ╔ ╗  ╚ ╝ ╠ ╣ ╦ ╩ ╬ <-- could we reduce each to this?
// fn is_iso_map_open(isomaps: &Vec<IsoMap>, in_direction: Direction) -> bool {
//     // isomaps.filter(|i| i.enter == in_direction)
//     false
// }
impl Schematic {
    fn deploy_mundane(&self, name: char) -> &Grid<Tile> {
        let def = self
            .definitions
            .iter()
            .find(|&def| def.name == name)
            .expect(&format!("schematic missing name {}", name));
        &def.mundane
    }
    fn isomorph(&self, name: char) -> Vec<IsoMap> {
        let def = self
            .definitions
            .iter()
            .find(|&def| def.name == name)
            .expect(&format!("schematic missing name {}", name));

        Direction::all()
            .into_iter()
            .flat_map(move |enter| {
                Direction::all()
                    .into_iter()
                    .filter(move |d| *d != enter)
                    .filter_map(move |exit| {
                        let maze = self.deploy_mundane(name);
                        match shortest_path_through_mundane(maze, enter, exit) {
                            Some(steps) => Some(IsoMap { enter, exit, steps }),
                            None => None,
                        }
                    })
            })
            .collect()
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
            if line.trim().is_empty() {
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
    #[test]
    fn single_maze_traversal() {
        /*    |
              v
            ##.##
            ##..#
         -> ..#.. <-
            #...#
            ##.##
              ^
              |
        Off by one errors will be potentials here since we'll need
        to count the step INTO the maze or maybe out of it? Not sure
        yet because that will be a function of the meta-grid itself being
        traverse I suppose.
        */
        let schematic = parse(&EXAMPLE_INPUT);
        let paths = [
            (Direction::Down, Direction::Right, Some(4)),
            (Direction::Down, Direction::Up, Some(6)),
            (Direction::Left, Direction::Right, Some(6)),
            (Direction::Left, Direction::Up, Some(8)),
            (Direction::Right, Direction::Left, Some(6)),
            (Direction::Right, Direction::Down, Some(4)),
            (Direction::Up, Direction::Left, Some(8)),
            (Direction::Up, Direction::Down, Some(6)),
            (Direction::Left, Direction::Down, Some(4)),
            (Direction::Up, Direction::Right, Some(4)),
        ];
        for (dir_in, dir_out, steps) in paths.into_iter() {
            let maze = schematic.deploy_mundane('T');
            let maybe_steps = shortest_path_through_mundane(&maze, dir_in, dir_out);
            assert_eq!(
                steps,
                maybe_steps,
                "failed for {:?} with {:?}",
                (dir_in, dir_out),
                maybe_steps
            );
        }
        let paths = [
            (Direction::Down, Direction::Right, None),
            (Direction::Down, Direction::Up, None),
            (Direction::Left, Direction::Right, None),
            (Direction::Left, Direction::Up, None),
            (Direction::Right, Direction::Left, None),
            (Direction::Right, Direction::Down, None),
            (Direction::Up, Direction::Left, None),
            (Direction::Up, Direction::Down, None),
            (Direction::Left, Direction::Down, Some(4)),
            (Direction::Up, Direction::Right, Some(4)),
        ];
        for (dir_in, dir_out, steps) in paths.into_iter() {
            let maze = schematic.deploy_mundane('t');
            let maybe_steps = shortest_path_through_mundane(&maze, dir_in, dir_out);
            assert_eq!(
                steps,
                maybe_steps,
                "failed for {:?} with {:?}",
                (dir_in, dir_out),
                maybe_steps
            );
        }
        let paths = [
            (Direction::Down, Direction::Left, None),
            (Direction::Down, Direction::Right, Some(4)),
            (Direction::Down, Direction::Up, None),
            (Direction::Right, Direction::Left, None),
            (Direction::Right, Direction::Down, Some(4)),
            (Direction::Right, Direction::Up, None),
            (Direction::Left, Direction::Right, None),
            (Direction::Left, Direction::Down, None),
            (Direction::Left, Direction::Up, Some(4)),
            (Direction::Up, Direction::Down, None),
            (Direction::Up, Direction::Right, None),
            (Direction::Up, Direction::Left, Some(4)),
        ];
        for (dir_in, dir_out, steps) in paths.into_iter() {
            let maze = schematic.deploy_mundane('2');
            let maybe_steps = shortest_path_through_mundane(&maze, dir_in, dir_out);
            assert_eq!(
                steps,
                maybe_steps,
                "failed for {:?} with {:?}",
                (dir_in, dir_out),
                maybe_steps
            );
        }
    }
    const DEPLOYED_T: &str = r#"
##.####.####.####.####.##
###.##..####..###..####.#
..#....#....#....#....#..
#.#####..##..###..###.###
##.####.####.####.####.##
##.####.####.####.####.##
#..#####.##..#####.###..#
..#....#....#....#....#..
##..##.#####..##.####..##
##.####.####.####.####.##
##.####.####.####.####.##
##..###..###..##..####..#
..#....#....#....#....#..
#...##...##..####..##...#
##.####.####.####.####.##   
##.####.####.####.####.##
##..###..###..##..#####.#
..#....#....#....#....#..
#..###..###..####..##.###
##.####.####.####.####.##
##.####.####.####.####.##
###.####.###..####.###..#
..#....#....#....#....#..
#.####.####..###.####..##
##.####.####.####.####.##"#;
    #[test]
    fn properly_traverses_expanded_mundane() {
        let maze = DEPLOYED_T
            .lines()
            .filter(|l| !l.is_empty())
            .map(|row| {
                row.chars()
                    .filter(|c| !c.is_whitespace())
                    .map(|c| match c {
                        '#' => Tile::Wall,
                        '.' => Tile::Path,
                        _ => unreachable!(),
                    })
                    .collect()
            })
            .collect();
        let schematic = parse(&EXAMPLE_INPUT);
        let steps = shortest_path_through_mundane(&maze, Direction::Left, Direction::Right);
        assert_eq!(40, steps.expect("no solution given"));
    }
    #[test]
    fn isomorph_mundance_conversion() {
        let schematic = parse(&EXAMPLE_INPUT);
        let constraints_of_T = schematic.isomorph('T');
        for d in Direction::all() {
            assert!(constraints_of_T.iter().find(|c| c.enter == d).is_some());
            assert!(constraints_of_T.iter().find(|c| c.exit == d).is_some());
        }
        let constraints_of_t = schematic.isomorph('t');
        assert!(
            constraints_of_t
                .iter()
                .find(|c| c.enter == Direction::Left && c.exit == Direction::Right)
                .is_none()
        );
    }
    #[test]
    fn example() {
        assert_eq!(19472200, part1(&EXAMPLE_INPUT));
    }
    #[test]
    fn example_depth1() {
        let schematic = parse(&EXAMPLE_INPUT);
        let initial_room = 'T';
        let mut cache: HashMap<(char, Level), Vec<IsoMap>> = schematic
            .definitions
            .iter()
            .map(|definition| ((definition.name, 0), schematic.isomorph(definition.name)))
            .collect();
        dbg!(&cache);
        solve_depth(&schematic, &mut cache, 1);
        let costs = &cache[&(initial_room, 1)];
        let cost = if let Some(isomap) = costs
            .iter()
            .find(|iso| iso.enter == Direction::Left && iso.exit == Direction::Right)
        {
            isomap.steps
        } else {
            dbg!(&cache);
            dbg!(&costs);
            panic!("no entrance on the left or exit on the right for T, which is wrong!");
        };
        assert_eq!(40, cost);
    }
    #[test]
    fn test_shortest_path_through_recursive() {
        let schematic = parse(&EXAMPLE_INPUT);
        // dbg!(&schematic.definitions.iter().find(|r| r.name == '2'));
        let maze = schematic
            .definitions
            .iter()
            .find(|r| r.name == 'T')
            .expect("no T?");
        let mut cache: HashMap<char, Vec<IsoMap>> = schematic
            .definitions
            .clone()
            .into_iter()
            .map(|definition| (definition.name, schematic.isomorph(definition.name)))
            .collect();
        // dbg!(&cache);
        let mut cache: HashMap<char, &Vec<IsoMap>> = cache.iter().map(|(k, v)| (*k, v)).collect();
        let maybe = shortest_path_through_recursive(
            &maze.recursive,
            &cache,
            Direction::Left,
            Direction::Right,
        );
        assert_eq!(40, maybe.expect("no cost calculation?"));
    }
}
