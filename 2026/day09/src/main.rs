use std::collections::HashSet;
use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {}", part1(&raw_data));
    eprintln!("p2: {}", part2(&raw_data));
}
fn part1(input: &str) -> usize {
    let initial_board = parse_input(input);
    fix_board_and_print(initial_board)
}
fn part2(input: &str) -> usize {
    0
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
}
#[derive(PartialEq, Debug, Copy, Clone)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}
impl Trace {
    // Given a damaged node in the middle of these two
    fn connects_in_direction(&self) -> Vec<Direction> {
        match &self {
            Trace::Obstructed => vec![],
            Trace::Vertical => vec![Direction::Up, Direction::Down],
            Trace::Horizontal => vec![Direction::Left, Direction::Right],
            Trace::Damaged => vec![], //TODO: find out if this is ok
            Trace::BelowAndRight => vec![Direction::Down, Direction::Right],
            Trace::BelowAndLeft => vec![Direction::Down, Direction::Left],
            Trace::AboveAndRight => vec![Direction::Up, Direction::Right],
            Trace::AboveAndLeft => vec![Direction::Up, Direction::Left],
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
    if 0 <= up.0 && up.0 < board.len() as isize {
        // row is in bounds
        if 0 <= up.1 && up.1 < board.len() as isize {
            // column is in bounds
            let acceptable_directions = board[up.0 as usize][up.1 as usize].connects_in_direction();
            if acceptable_directions.contains(&Direction::Down) {
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::BelowAndLeft);
                potential.remove(&Trace::BelowAndRight);
            } else {
                potential.remove(&Trace::Vertical);
            }
        }
        // we dont consider column out of bounds because p.1 is always in bounds.
    } else {
        // Row is out of bounds, therefore we're on top or bottom edge
        potential.remove(&Trace::Vertical);
        if p.0 == 0 {
            potential.remove(&Trace::AboveAndLeft);
            potential.remove(&Trace::AboveAndRight);
        }
        if p.0 == board.len() as isize - 1 {
            potential.remove(&Trace::BelowAndLeft);
            potential.remove(&Trace::BelowAndRight);
        }
    }
    let down = (p.0 + 1, p.1);
    if 0 <= down.0 && down.0 < board.len() as isize {
        if 0 <= down.1 && down.1 < board.len() as isize {
            let acceptable_directions =
                board[down.0 as usize][down.1 as usize].connects_in_direction();
            if acceptable_directions.contains(&Direction::Up) {
                potential.remove(&Trace::Horizontal);
                potential.remove(&Trace::AboveAndLeft);
                potential.remove(&Trace::AboveAndRight);
            } else {
                potential.remove(&Trace::Vertical);
            }
        }
        // we dont consider column out of bounds because p.1 is always in bounds.
    } else {
        // Row is out of bounds, therefore we're on top or bottom edge
        potential.remove(&Trace::Vertical);
        if p.0 == 0 {
            potential.remove(&Trace::AboveAndLeft);
            potential.remove(&Trace::AboveAndRight);
        }
        if p.0 == board.len() as isize - 1 {
            potential.remove(&Trace::BelowAndLeft);
            potential.remove(&Trace::BelowAndRight);
        }
    }
    let right = (p.0, p.1 + 1);
    if 0 <= right.1 && right.1 < board.len() as isize {
        if 0 <= right.0 && right.0 < board.len() as isize {
            let acceptable_directions =
                board[right.0 as usize][right.1 as usize].connects_in_direction();
            if acceptable_directions.contains(&Direction::Left) {
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::BelowAndLeft);
                potential.remove(&Trace::AboveAndLeft);
            } else {
                potential.remove(&Trace::Horizontal);
            }
        }
    } else {
        // Col is out of bounds, therefore we're on left or right edge
        potential.remove(&Trace::Horizontal);
        if p.1 == 0 {
            potential.remove(&Trace::BelowAndLeft);
            potential.remove(&Trace::AboveAndLeft);
        }
        if p.1 == board.len() as isize - 1 {
            potential.remove(&Trace::AboveAndRight);
            potential.remove(&Trace::BelowAndRight);
        }
    }
    let left = (p.0, p.1 - 1);
    if 0 <= left.1 && left.1 < board.len() as isize {
        if 0 <= left.0 && left.0 < board.len() as isize {
            let acceptable_directions =
                board[left.0 as usize][left.1 as usize].connects_in_direction();
            if acceptable_directions.contains(&Direction::Right) {
                potential.remove(&Trace::Vertical);
                potential.remove(&Trace::BelowAndRight);
                potential.remove(&Trace::AboveAndRight);
            } else {
                potential.remove(&Trace::Horizontal);
            }
        }
    } else {
        // Col is out of bounds, therefore we're on left or right edge
        potential.remove(&Trace::Horizontal);
        if p.1 == 0 {
            potential.remove(&Trace::BelowAndLeft);
            potential.remove(&Trace::AboveAndLeft);
        }
        if p.1 == board.len() as isize - 1 {
            potential.remove(&Trace::AboveAndRight);
            potential.remove(&Trace::BelowAndRight);
        }
    }

    if potential.len() == 1 {
        let deduced = potential.iter().next().unwrap();
        board[p.0 as usize][p.1 as usize] = *deduced;
        return 1;
    }
    0
}
fn fix_board_and_print(mut board: Board) -> usize {
    let size = board[0].len(); // input is square I checked
    loop {
        let mut deductions = 0;
        for row in 0..size {
            for col in 0..size {
                deductions += deduce_board_update_at(&mut board, (row as isize, col as isize));
            }
        }
        eprintln!("deductions so far: {}", deductions);
        // keep deducing til we can't deduce no more.
        if deductions == 0 {
            break;
        }
    }
    board.iter().for_each(|row| {
        eprintln!("{:?}", row);
    });
    // then we need to time the printing of the board itself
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
LJLJL----J
"
            ),
            1853455
        );
    }
}
