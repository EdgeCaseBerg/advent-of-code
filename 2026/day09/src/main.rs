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
#[derive(Debug)]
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
fn fix_board_and_print(board: Board) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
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
}
