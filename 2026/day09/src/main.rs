use std::collections::HashSet;
use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {}", part1(&raw_data));
    eprintln!("p2: {}", part2(&raw_data));
}
fn part1(input: &str) -> usize {
    let initial_board = parse_input(input);
    // 7377206806 too low
    fix_board_and_print(initial_board)
}
fn part2(input: &str) -> usize {
    let initial_board = parse_input(input);
    let mut board = fix_board_via_deductions(initial_board);
    let num_damaged: usize = board
        .iter()
        .map(|r| r.iter().filter(|t| t.is_damaged()).count())
        .sum();
    eprintln!("damaged traces to fix {num_damaged}");
    let mut board = fix_board_via_deducations_and_backtracking(board);
    // let board = fix_board_via_trialnerror(board);
    // then we need to time the printing of the board itself
    // debug_print_board(&board);
    time_to_print(&board)
}
#[derive(Debug, Copy, Clone, PartialEq, Hash, Eq)]
enum Trace {
    Obstructed,
    Damaged,
    Vertical,
    Horizontal,
    BelowAndRight,
    BelowAndLeft,
    AboveAndRight,
    AboveAndLeft,
}
impl Trace {
    fn connectables() -> HashSet<Trace> {
        HashSet::from([
            Trace::Vertical,
            Trace::Horizontal,
            Trace::BelowAndRight,
            Trace::BelowAndLeft,
            Trace::AboveAndRight,
            Trace::AboveAndLeft,
        ])
    }
    fn base_print_time(&self) -> usize {
        match self {
            Trace::Obstructed => 0,
            Trace::Damaged => 0,
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::BelowAndRight => 5,
            Trace::BelowAndLeft => 7,
            Trace::AboveAndRight => 11,
            Trace::AboveAndLeft => 13,
        }
    }
    fn print(&self) -> char {
        match self {
            Trace::Obstructed => '#',
            Trace::Damaged => '.',
            Trace::Vertical => '|',
            Trace::Horizontal => '-',
            Trace::BelowAndRight => 'F',
            Trace::BelowAndLeft => '7',
            Trace::AboveAndRight => 'L',
            Trace::AboveAndLeft => 'J',
        }
    }
}
#[derive(PartialEq, Debug, Copy, Clone, Hash, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}
impl Direction {
    // when you want to move in direction <self>, what can you enter into?
    fn can_enter_into(&self) -> Vec<Trace> {
        match self {
            Direction::Up => vec![Trace::Vertical, Trace::BelowAndLeft, Trace::BelowAndRight],
            Direction::Down => vec![Trace::Vertical, Trace::AboveAndLeft, Trace::AboveAndRight],
            Direction::Right => vec![Trace::Horizontal, Trace::AboveAndLeft, Trace::BelowAndLeft],
            Direction::Left => vec![
                Trace::Horizontal,
                Trace::AboveAndRight,
                Trace::BelowAndRight,
            ],
        }
    }
    fn delta(&self) -> (isize, isize) {
        match self {
            Direction::Up => (-1, 0),
            Direction::Down => (1, 0),
            Direction::Left => (0, -1),
            Direction::Right => (0, 1),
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
impl Trace {
    // THIS trace can be connected to in the following directions
    fn connects_in_direction(&self) -> Vec<Direction> {
        match &self {
            Trace::Obstructed => vec![],
            Trace::Vertical => vec![Direction::Up, Direction::Down],
            Trace::Horizontal => vec![Direction::Left, Direction::Right],
            Trace::Damaged => vec![
                Direction::Up,
                Direction::Left,
                Direction::Right,
                Direction::Down,
            ],
            Trace::BelowAndRight => vec![Direction::Down, Direction::Right],
            Trace::BelowAndLeft => vec![Direction::Down, Direction::Left],
            Trace::AboveAndRight => vec![Direction::Up, Direction::Right],
            Trace::AboveAndLeft => vec![Direction::Up, Direction::Left],
        }
    }
    fn is_damaged(&self) -> bool {
        match self {
            Trace::Damaged => true,
            _ => false,
        }
    }
}
type Board = Vec<Vec<Trace>>;
fn parse_input(input: &str) -> Board {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Trace::Obstructed,
                    '.' => Trace::Damaged,
                    '|' => Trace::Vertical,
                    '-' => Trace::Horizontal,
                    'F' => Trace::BelowAndRight,
                    '7' => Trace::BelowAndLeft,
                    'L' => Trace::AboveAndRight,
                    'J' => Trace::AboveAndLeft,
                    _ => unreachable!(),
                })
                .collect()
        })
        .collect()
}
type Point = (isize, isize);
fn deduce_board_update_at(board: &mut Board, p: Point) -> usize {
    let Some(Trace::Damaged) = board.get(p.0 as usize).and_then(|v| v.get(p.1 as usize)) else {
        return 0;
    };
    let mut potential = Trace::connectables();
    let up = (p.0 - 1, p.1);
    if let Some(trace) = board
        .get(up.0 as usize)
        .and_then(|row| row.get(up.1 as usize))
    {
        match trace {
            Trace::Obstructed => {
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::AboveAndLeft);
                potential.remove(&Trace::AboveAndRight);
            }
            Trace::Damaged => {
                // unburdened and free and full of potentials
            }
            Trace::Vertical => {
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::BelowAndLeft);
                potential.remove(&Trace::BelowAndRight);
            }
            Trace::Horizontal => {
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::AboveAndLeft);
                potential.remove(&Trace::AboveAndRight);
            }
            Trace::BelowAndRight => {
                // F
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::BelowAndLeft);
                potential.remove(&Trace::BelowAndRight);
            }
            Trace::BelowAndLeft => {
                // 7
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::BelowAndLeft);
                potential.remove(&Trace::BelowAndRight);
            }
            Trace::AboveAndRight => {
                // L
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::AboveAndLeft);
                potential.remove(&Trace::AboveAndRight);
            }
            Trace::AboveAndLeft => {
                // J
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::AboveAndLeft);
                potential.remove(&Trace::AboveAndRight);
            }
        }
    } else {
        // does not connect vertically upwards.
        potential.remove(&Trace::Vertical);
        potential.remove(&Trace::AboveAndLeft);
        potential.remove(&Trace::AboveAndRight);
    }
    let down = (p.0 + 1, p.1);
    if let Some(trace) = board
        .get(down.0 as usize)
        .and_then(|row| row.get(down.1 as usize))
    {
        match trace {
            Trace::Obstructed => {
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::BelowAndRight);
                potential.remove(&Trace::BelowAndLeft);
            }
            Trace::Damaged => {
                // unburdened and free and full of potentials
            }
            Trace::Vertical => {
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::AboveAndLeft);
                potential.remove(&Trace::AboveAndRight);
            }
            Trace::Horizontal => {
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::BelowAndRight);
                potential.remove(&Trace::BelowAndLeft);
            }
            Trace::BelowAndRight => {
                // F
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::BelowAndLeft);
                potential.remove(&Trace::BelowAndRight);
            }
            Trace::BelowAndLeft => {
                // 7
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::BelowAndLeft);
                potential.remove(&Trace::BelowAndRight);
            }
            Trace::AboveAndRight => {
                // L
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::AboveAndRight);
                potential.remove(&Trace::AboveAndLeft);
            }
            Trace::AboveAndLeft => {
                // J
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::AboveAndLeft);
                potential.remove(&Trace::AboveAndRight);
            }
        }
    } else {
        // does not connect vertically upwards.
        potential.remove(&Trace::Vertical);
        potential.remove(&Trace::BelowAndRight);
        potential.remove(&Trace::BelowAndLeft);
    }

    let right = (p.0, p.1 + 1);
    if let Some(trace) = board
        .get(right.0 as usize)
        .and_then(|row| row.get(right.1 as usize))
    {
        match trace {
            Trace::Obstructed => {
                potential.remove(&Trace::BelowAndRight);
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::AboveAndRight);
            }
            Trace::Damaged => {
                // unburdened and free and full of potentials
            }
            Trace::Vertical => {
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::AboveAndRight);
                potential.remove(&Trace::BelowAndRight);
            }
            Trace::Horizontal => {
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::BelowAndLeft);
                potential.remove(&Trace::AboveAndLeft);
            }
            Trace::BelowAndRight => {
                // F
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::BelowAndRight);
                potential.remove(&Trace::AboveAndRight);
            }
            Trace::BelowAndLeft => {
                // 7
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::BelowAndLeft);
                potential.remove(&Trace::AboveAndLeft);
            }
            Trace::AboveAndRight => {
                // L
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::BelowAndRight);
                potential.remove(&Trace::AboveAndRight);
            }
            Trace::AboveAndLeft => {
                // J
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::BelowAndLeft);
                potential.remove(&Trace::AboveAndLeft);
            }
        }
    } else {
        // does not connect horizontally rightwards.
        potential.remove(&Trace::Horizontal);
        potential.remove(&Trace::BelowAndRight);
        potential.remove(&Trace::AboveAndRight);
    }
    let left = (p.0, p.1 - 1);
    if let Some(trace) = board
        .get(left.0 as usize)
        .and_then(|row| row.get(left.1 as usize))
    {
        match trace {
            Trace::Obstructed => {
                potential.remove(&Trace::BelowAndLeft);
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::AboveAndLeft);
            }
            Trace::Damaged => {
                // unburdened and free and full of potentials
            }
            Trace::Vertical => {
                potential.remove(&Trace::BelowAndLeft);
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::AboveAndLeft);
            }
            Trace::Horizontal => {
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::BelowAndRight);
                potential.remove(&Trace::AboveAndRight);
            }
            Trace::BelowAndRight => {
                // F
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::BelowAndRight);
                potential.remove(&Trace::AboveAndRight);
            }
            Trace::BelowAndLeft => {
                // 7
                potential.remove(&Trace::BelowAndLeft);
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::AboveAndLeft);
            }
            Trace::AboveAndRight => {
                // L
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::BelowAndRight);
                potential.remove(&Trace::AboveAndRight);
            }
            Trace::AboveAndLeft => {
                // J
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::BelowAndLeft);
                potential.remove(&Trace::AboveAndLeft);
            }
        }
    } else {
        // does not connect horizontally leftwards.
        potential.remove(&Trace::Horizontal);
        potential.remove(&Trace::BelowAndLeft);
        potential.remove(&Trace::AboveAndLeft);
    }
    // if (2, 6) == p {
    //     eprintln!("{:?}", potential);
    // }
    // eprintln!("AAAAAAAAAAAAAAAAA");
    // debug_print_board(&board);
    // Some specific pairs need a little more than a single thing to think about:
    if let Some(Trace::Horizontal) = board
        .get(right.0 as usize)
        .and_then(|row| row.get(right.1 as usize))
        && let Some(Trace::Horizontal) = board
            .get(left.0 as usize)
            .and_then(|row| row.get(left.1 as usize))
    {
        board[p.0 as usize][p.1 as usize] = Trace::Horizontal;
        return 1;
    }
    if let Some(Trace::Vertical) = board
        .get(up.0 as usize)
        .and_then(|row| row.get(up.1 as usize))
        && let Some(Trace::Vertical) = board
            .get(down.0 as usize)
            .and_then(|row| row.get(down.1 as usize))
    {
        board[p.0 as usize][p.1 as usize] = Trace::Vertical;
        return 1;
    }

    if potential.len() == 1 {
        let deduced = potential.iter().next().unwrap();
        board[p.0 as usize][p.1 as usize] = *deduced;
        return 1;
    }
    0
}
fn fix_board_via_deductions(mut board: Board) -> Board {
    let size = board[0].len(); // input is square I checked
    loop {
        let mut deductions = 0;
        for row in 0..size {
            for col in 0..size {
                deductions += deduce_board_update_at(&mut board, (row as isize, col as isize));
            }
        }
        // eprintln!("deductions so far: {}", deductions);
        // keep deducing til we can't deduce no more.
        if deductions == 0 {
            break;
        }
    }
    board
}
fn fix_board_and_print(mut board: Board) -> usize {
    let board = fix_board_via_deductions(board);
    // then we need to time the printing of the board itself
    debug_print_board(&board);
    time_to_print(&board)
}
fn time_to_print(board: &Board) -> usize {
    let mut time = 0;
    for r in 0..board.len() {
        for c in 0..board.len() {
            let position_factor = 1 + r + c * 1000;
            time += board[r][c].base_print_time() * position_factor;
        }
    }
    time
}
fn debug_print_board(board: &Board) {
    eprintln!("DEBUGDEBUGDEBUG");
    board.iter().for_each(|row| {
        row.iter().for_each(|cell| {
            eprint!("{}", cell.print());
        });
        eprintln!("");
    });
    eprintln!("DEBUGDEBUGDEBUG");
}
fn fix_board_via_trialnerror(mut initial_board: Board) -> Board {
    let num_damaged: usize = initial_board
        .iter()
        .map(|r| r.iter().filter(|t| t.is_damaged()).count())
        .sum();
    // eprintln!("damaged traces to fix {num_damaged}");
    let mut q = vec![(
        (0, 0),
        initial_board.clone(),
        num_damaged,
        Direction::Up,
        HashSet::new(),
    )];
    while let Some((position, board, num_damaged, came_from, mut seen)) = q.pop() {
        if num_damaged == 0 {
            // we need to do the final solve?
            eprintln!("dmg");
            return board;
        }
        if position.0 < 0
            || position.0 > board.len() - 1
            || position.1 < 0
            || position.1 > board.len() - 1
        {
            continue;
        }
        // no cycles or loops.
        if seen.contains(&(position, came_from)) {
            continue;
        }
        // eprintln!("processing {position:?} damaged: {num_damaged}");
        seen.insert((position, came_from));

        assert!(board[position.0][position.1] != Trace::Damaged);

        // from our current position what directions can we go?
        let directions_to_expore: Vec<_> = board[position.0][position.1]
            .connects_in_direction()
            .into_iter()
            .collect();
        // eprintln!("directions_to_expore: {:?}", directions_to_expore);
        // debug_print_board(&board);
        for direction in directions_to_expore {
            let (dx, dy) = direction.delta();
            let new_r = position.0 as isize + dx;
            let new_c = position.1 as isize + dy;
            // if we're trying to move off the board, dont do that :)
            if !board
                .get(new_r as usize)
                .is_some_and(|v| v.get(new_c as usize).is_some())
            {
                continue;
            }
            let new_r = new_r as usize;
            let new_c = new_c as usize;
            // is the tile we're about to move to damaged?
            if board[new_r][new_c].is_damaged() {
                // we are about to move in direction d, which shapes can we move into?
                let potential_traces = direction.can_enter_into();

                // if the trace is not damaged and is already set. we should just follow it.
                // if the trace is unknown, then we need to just visit all the potentials to see which work
                // eprintln!("from {position:?} to ({new_r},{new_c})");
                for trace in potential_traces {
                    if !valid_placement_trialnerror(&board, trace, (new_r, new_c)) {
                        continue;
                    }
                    let mut new_board_state = board.clone();
                    new_board_state[new_r][new_c] = trace;
                    q.push((
                        (new_r, new_c),
                        new_board_state,
                        num_damaged - 1,
                        direction,
                        seen.clone(),
                    ));
                }
            } else {
                // visit the tile so we can walk along the path
                let mut new_board_state = board.clone();
                q.push((
                    (new_r, new_c),
                    new_board_state,
                    num_damaged,
                    direction,
                    seen.clone(),
                ));
            }
        }
    }
    initial_board
}
fn valid_placement_trialnerror(board: &Board, trace: Trace, center: (usize, usize)) -> bool {
    // a placement is valid if the trace to place has no bad connections from
    // anything surrounded it
    for d in [
        Direction::Up,
        Direction::Down,
        Direction::Right,
        Direction::Left,
    ] {
        let (dx, dy) = d.delta();
        let other_r = center.0 as isize + dx;
        let other_c = center.1 as isize + dy;
        // if we're trying to move off the board, dont do that :)
        if !board
            .get(other_r as usize)
            .is_some_and(|v| v.get(other_c as usize).is_some())
        {
            continue;
        }
        let other_r = other_r as usize;
        let other_c = other_c as usize;
        let other = board[other_r][other_c];
        if other.is_damaged() {
            continue;
        }
        let to_place = trace;
        let can_connect_in_this_direction = d.can_enter_into().contains(&other);
        let wants_to_connect_in_this_direction = d.flip().can_enter_into().contains(&to_place);

        if can_connect_in_this_direction != wants_to_connect_in_this_direction {
            // eprintln!(
            //     "cant place {trace:?} at {center:?} in direction {d:?} because {other:?} (c,w) = ({can_connect_in_this_direction},{wants_to_connect_in_this_direction})"
            // );
            return false;
        }
    }
    // eprintln!("can place {trace:?} at {center:?}");
    true
}

// trial and error WILL WORK eventually but not for A LONG time, so
// do some backtracking instead
fn fix_board_via_deducations_and_backtracking(mut board: Board) -> Board {
    let size = board[0].len(); // input is square I checked
    loop {
        let mut deductions = 0;
        for row in 0..size {
            for col in 0..size {
                deductions += deduce_backtracking(&mut board, (row as isize, col as isize));
                deductions += deduce_board_update_at(&mut board, (row as isize, col as isize));
            }
        }
        // eprintln!("deductions so far: {}", deductions);
        // keep deducing til we can't deduce no more.
        if deductions == 0 {
            break;
        }
    }
    board
}
fn deduce_backtracking(board: &mut Board, p: Point) -> usize {
    let Some(Trace::Damaged) = board.get(p.0 as usize).and_then(|v| v.get(p.1 as usize)) else {
        return 0;
    };
    // We primarily care about determining what is blocked to us in each direction:
    let up = (p.0 - 1, p.1);
    let mut up_status = board
        .get(up.0 as usize)
        .and_then(|row| row.get(up.1 as usize))
        .map(|&trace| status_for_trace_and_position(trace, Direction::Up))
        .unwrap_or(ConnectionStatus::Blocked);
    let down = (p.0 + 1, p.1);
    let mut down_status = board
        .get(down.0 as usize)
        .and_then(|row| row.get(down.1 as usize))
        .map(|&trace| status_for_trace_and_position(trace, Direction::Down))
        .unwrap_or(ConnectionStatus::Blocked);
    let right = (p.0, p.1 + 1);
    let mut right_status = board
        .get(right.0 as usize)
        .and_then(|row| row.get(right.1 as usize))
        .map(|&trace| status_for_trace_and_position(trace, Direction::Right))
        .unwrap_or(ConnectionStatus::Blocked);
    let left = (p.0, p.1 - 1);
    let mut left_status = board
        .get(left.0 as usize)
        .and_then(|row| row.get(left.1 as usize))
        .map(|&trace| status_for_trace_and_position(trace, Direction::Left))
        .unwrap_or(ConnectionStatus::Blocked);
    let valid = vec![up_status, down_status, right_status, left_status]
        .into_iter()
        .filter(|&s| s == ConnectionStatus::Valid)
        .count();
    let open = vec![up_status, down_status, right_status, left_status]
        .into_iter()
        .filter(|&s| s == ConnectionStatus::Open)
        .count();
    let closed = vec![up_status, down_status, right_status, left_status]
        .into_iter()
        .filter(|&s| s == ConnectionStatus::Blocked)
        .count();
    // But also, there's a special case that triggers backtracking:
    if let (1, 2, 1) = (valid, open, closed) {
        // If 1 direction is already set, but 2 are open and one's closed
        // then we know that ONE of those two must be the one we should take
        // and in order to figure out which one, we need to follow our trace
        // connections backwards. Since the ENTIRE trace grid is one loop,
        // eventually we'll land back on a damaged tile, and if that matches
        // one of the directions away from our currently considered tile, then
        // we've successfully looped through the circuit back to ourselves
        // and so we mark THAT direction we just came back in through as blocked
        // because there can't be a closed loop and us still have that 2nd open
        // connection to fill in. Thus, we eliminate 1 of the 2 open paths and
        // when we do our regular deductions below, we can sort out which shape
        // we should put in so that we can avoid an early close to the overall
        // loop we're in.
        let first_step_to_trek = vec![
            (up_status, up),
            (down_status, down),
            (left_status, left),
            (right_status, right),
        ]
        .into_iter()
        .find(|t| t.0 == ConnectionStatus::Valid)
        .map(|t| t.1)
        .unwrap();
        let q = backtrack(&board, first_step_to_trek, p);
        let direction_to_backtrack = vec![
            (up == q, Direction::Up),
            (down == q, Direction::Down),
            (left == q, Direction::Left),
            (right == q, Direction::Right),
        ]
        .into_iter()
        .find(|t| t.0)
        .map(|t| t.1);
        // Mark what was once open, as closed, as proven by backtracking,
        // thus causing 2 open and 2 closed, therefore solvable in our
        // usual deduction pass.
        match direction_to_backtrack {
            Some(Direction::Up) => {
                up_status = ConnectionStatus::Blocked;
            }
            Some(Direction::Down) => {
                down_status = ConnectionStatus::Blocked;
            }
            Some(Direction::Right) => {
                right_status = ConnectionStatus::Blocked;
            }
            Some(Direction::Left) => {
                left_status = ConnectionStatus::Blocked;
            }
            _ => {}
        }
    }
    // Now lets use those statuses to select the potential
    // traces that could exist. Doing it by negatives was confusing
    // in part 1, so let's flip it instead;
    let mut potential = HashSet::new();
    if up_status.is_valid()
        && right_status.is_valid()
        && !left_status.is_valid()
        && !down_status.is_valid()
    {
        potential.insert(Trace::AboveAndRight);
    }
    if !up_status.is_blocked()
        && !right_status.is_blocked()
        && left_status.is_blocked()
        && down_status.is_blocked()
    {
        potential.insert(Trace::AboveAndRight);
    }
    if up_status.is_valid()
        && left_status.is_valid()
        && !right_status.is_valid()
        && !down_status.is_valid()
    {
        potential.insert(Trace::AboveAndLeft);
    }
    if !up_status.is_blocked()
        && !left_status.is_blocked()
        && right_status.is_blocked()
        && down_status.is_blocked()
    {
        potential.insert(Trace::AboveAndLeft);
    }
    if down_status.is_valid()
        && right_status.is_valid()
        && !left_status.is_valid()
        && !up_status.is_valid()
    {
        potential.insert(Trace::BelowAndRight);
    }
    if !down_status.is_blocked()
        && !right_status.is_blocked()
        && left_status.is_blocked()
        && up_status.is_blocked()
    {
        potential.insert(Trace::BelowAndRight);
    }
    if down_status.is_valid()
        && left_status.is_valid()
        && !right_status.is_valid()
        && !up_status.is_valid()
    {
        potential.insert(Trace::BelowAndLeft);
    }
    if !down_status.is_blocked()
        && !left_status.is_blocked()
        && right_status.is_blocked()
        && up_status.is_blocked()
    {
        potential.insert(Trace::BelowAndLeft);
    }
    if down_status.is_valid()
        && up_status.is_valid()
        && !right_status.is_valid()
        && !left_status.is_valid()
    {
        potential.insert(Trace::Vertical);
    }
    if !down_status.is_blocked()
        && !up_status.is_blocked()
        && right_status.is_blocked()
        && left_status.is_blocked()
    {
        potential.insert(Trace::Vertical);
    }
    if left_status.is_valid()
        && right_status.is_valid()
        && !down_status.is_valid()
        && !up_status.is_valid()
    {
        potential.insert(Trace::Horizontal);
    }
    if !left_status.is_blocked()
        && !right_status.is_blocked()
        && down_status.is_blocked()
        && up_status.is_blocked()
    {
        potential.insert(Trace::Horizontal);
    }
    if potential.len() == 1 {
        let trace_to_place = potential.iter().next().unwrap();
        board[p.0 as usize][p.1 as usize] = *trace_to_place;
        1
    } else {
        0
    }
}
#[derive(Copy, Debug, Clone, Eq, PartialEq)]
enum ConnectionStatus {
    Valid,
    Open,
    Blocked,
}
impl ConnectionStatus {
    fn is_valid(&self) -> bool {
        match self {
            ConnectionStatus::Valid => true,
            _ => false,
        }
    }
    fn is_blocked(&self) -> bool {
        match self {
            ConnectionStatus::Blocked => true,
            _ => false,
        }
    }
}
// trace t that is in the direction d from whatever point we're visiting
fn status_for_trace_and_position(t: Trace, d: Direction) -> ConnectionStatus {
    match (t, d) {
        (Trace::Damaged, _) => ConnectionStatus::Open,
        (Trace::Obstructed, _) => ConnectionStatus::Blocked,
        (Trace::Vertical | Trace::BelowAndLeft | Trace::BelowAndRight, Direction::Up) => {
            ConnectionStatus::Valid
        }
        (_, Direction::Up) => ConnectionStatus::Blocked,
        (Trace::Horizontal | Trace::BelowAndLeft | Trace::AboveAndLeft, Direction::Right) => {
            ConnectionStatus::Valid
        }
        (_, Direction::Right) => ConnectionStatus::Blocked,
        (Trace::Vertical | Trace::AboveAndLeft | Trace::AboveAndRight, Direction::Down) => {
            ConnectionStatus::Valid
        }
        (_, Direction::Down) => ConnectionStatus::Blocked,
        (Trace::Horizontal | Trace::AboveAndRight | Trace::BelowAndRight, Direction::Left) => {
            ConnectionStatus::Valid
        }
        (_, Direction::Left) => ConnectionStatus::Blocked,
    }
}
fn backtrack(board: &Board, head_to: Point, from: Point) -> Point {
    let mut q = vec![];
    q.push(head_to);
    let mut seen = HashSet::new();
    seen.insert(from);
    while let Some(p) = q.pop() {
        seen.insert(p);
        let mut q_if_not_seen = |p: Point| {
            if seen.contains(&p) {
                return;
            }
            if !board
                .get(p.0 as usize)
                .is_some_and(|v: &Vec<_>| v.get(p.1 as usize).is_some())
            {
                return;
            }
            q.push(p);
        };
        match board[p.0 as usize][p.1 as usize] {
            Trace::Vertical => {
                q_if_not_seen((p.0 - 1, p.1));
                q_if_not_seen((p.0 + 1, p.1));
            }
            Trace::Horizontal => {
                q_if_not_seen((p.0, p.1 - 1));
                q_if_not_seen((p.0, p.1 + 1));
            }
            Trace::AboveAndRight => {
                q_if_not_seen((p.0 - 1, p.1));
                q_if_not_seen((p.0, p.1 + 1));
            }
            Trace::AboveAndLeft => {
                q_if_not_seen((p.0 - 1, p.1));
                q_if_not_seen((p.0, p.1 - 1));
            }
            Trace::BelowAndRight => {
                q_if_not_seen((p.0 + 1, p.1));
                q_if_not_seen((p.0, p.1 + 1));
            }
            Trace::BelowAndLeft => {
                q_if_not_seen((p.0 + 1, p.1));
                q_if_not_seen((p.0, p.1 - 1));
            }
            Trace::Damaged => {
                return p;
            }
            _ => {}
        }
    }
    // I'm not really sure if we'll ever hit this point
    head_to
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example0() {
        assert_eq!(
            part1(
                "...#..
......
F...F.
L..7..
......
...#..
"
            ),
            290521
        );
    }
    #[test]
    fn example1() {
        assert_eq!(
            part1(
                "F-7
|#|
L-J
"
            ),
            50104
        );
    }
    #[test]
    fn example2() {
        assert_eq!(
            part1(
                "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"
            ),
            1853455
        );
    }
    #[test]
    fn example3() {
        assert_eq!(
            part1(
                "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J"
            ),
            1853455
        );
    }
    #[test]
    fn test_horizontal_fill_in() {
        assert_eq!(
            part1(
                "F..#
...#
"
            ),
            6036
        );
    }
    #[test]
    fn test_vertical_fill_in() {
        assert_eq!(
            part1(
                "
F..#
...#
L..#
"
            ),
            48101
        );
    }
    #[test]
    fn test_fills_middle_obstruction() {
        assert_eq!(
            part1(
                "...
.#.
...
"
            ),
            50104
        );
    }
    #[test]
    fn funnel() {
        assert_eq!(
            part1(
                "F..7
....
#..#
"
            ),
            63129
        );
    }
    #[test]
    fn uber_test() {
        let cases = [
            (
                "reverse funnel",
                "#..#
....
L..J",
                63121,
            ),
            (
                "example from page",
                "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
",
                290521,
            ),
            (
                "frog",
                "...#..
......
F...F.
L..7..
......
...#..",
                290521,
            ),
            (
                "staircase",
                "F..7
....
.#..
L.-J",
                144239,
            ),
        ];
        cases.into_iter().for_each(|(name, input, expected)| {
            eprintln!("trying {name}");
            let out = part1(&input);
            assert_eq!(out, expected);
            eprintln!("{name} success");
        })
    }
    #[test]
    fn part2_example() {
        let broken = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
";
        let fixed = "F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ
";
        let time = part2(&broken);
        assert_eq!(time, 662985);
        let time2 = part2(&fixed);
        assert_eq!(time, time2);
    }
    #[test]
    fn part2_example_large() {
        let broken = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";
        let fixed = "F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J
";
        let time = part2(&broken);
        assert_eq!(time, 2663193);
        let time2 = part2(&fixed);
        assert_eq!(time, time2);
    }
}
