use std::fs;

// bitmask my beloved
fn color_bitmask(c: char) -> u8 {
    match c {
        'r' => 0b000001,
        'o' => 0b000010,
        'y' => 0b000100,
        'g' => 0b001000,
        'b' => 0b010000,
        'v' => 0b100000,
        '?' => 0b111111,
        _ => unreachable!(),
    }
}

fn minimal(line: &str) -> usize {
    let colors: Vec<_> = line.chars().map(color_bitmask).collect();
    (1..=colors.len())
        .find(|&chunk_size| {
            // all ?'s for the pattern
            let mut acc = vec![0b111111; chunk_size];
            // to understand this consider both a valid and invalid pattern.
            // o??v???y
            //
            // invalid 4
            // acc:  [ 0b111111 0b111111 0b111111 0b111111 ]
            // chunk:[ 0b000010 0b111111 0b111111 0b100000 ] [ 0b111111 0b111111 0b111111 0b000100 ]
            //
            //   [ 0b000010 0b111111 0b111111 0b100000 ]
            // & [ 0b111111 0b111111 0b111111 0b000100 ]
            //   ---------------------------------------
            //     0b000010 0b111111 0b111111 0b000000
            //                                      ^
            //                                      |__ we get a 0 here because the colors contradict don't line up
            //  because we accumulate into a MUTABLE thing per chunk
            //  we check all periods of that length in the input line which makes things go quick and easy
            //  and to disqualify something all we need to know is if ANY of the chunks we just made are 0 because they
            //  didn't match. We'll never have a 0 normally becasue all the colors/wildcard are mapped to a 1 somewhere.
            //
            // valid
            // chunksize 5: such as ovyvo
            // acc:  [ 0b111111 0b111111 0b111111 0b111111 0b111111 ]
            // chunk:[ 0b000010 0b111111 0b111111 0b100000 0b111111 ] [ 0b111111 0b111111 0b000100 _ zip empty here _]
            //
            //   [ 0b111111 0b111111 0b111111 0b111111 0b111111 ]
            // & [ 0b000010 0b111111 0b111111 0b100000 0b111111 ]
            //   ---------------------------------------
            //   [ 0b000010 0b111111 0b111111 0b100000 0b111111 ]
            // & [ 0b111111 0b111111 0b000100 _ zip empty here _]
            //   ---------------------------------------
            //     0b000010 0b111111 0b000100 0b100000 0b111111  (last two remain the same from previous round but don't matter.)
            //
            // And no 0's so no contradictions. The sort of oddball thing of course is that the chunks run out
            // but since when the zip runs out we get Nones and don't pull from the other iterator, we just don't
            // consider the last accumulated 0b100000 0b111111, which is fine since the "printer" cuts off
            // automatically at the length of the bar code so the pattern doesn't HAVE to match there.
            //
            //
            colors.chunks(chunk_size).all(|chunk| {
                acc.iter_mut().zip(chunk).for_each(|(a, b)| *a &= b);
                acc.iter().all(|&v| v != 0)
            })
        })
        .unwrap()
}

fn part1(input: &str) -> usize {
    input.lines().map(minimal).sum()
}
fn part2(input: &str) -> usize {
    minimal(&input.replace('\n', ""))
}
fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {}", part1(&raw_data));
    eprintln!("p2: {}", part2(&raw_data));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example1() {
        assert_eq!(3, part1("rgbrgbrgbr"));
    }
    #[test]
    fn example2() {
        assert_eq!(2, part1("?rv"));
    }
    #[test]
    fn example3() {
        assert_eq!(5, part1("o??v???y"));
    }
    #[test]
    fn example4() {
        assert_eq!(4, part1("??bg?v??"));
    }
    #[test]
    fn example5() {
        assert_eq!(1, part1("??b?????"));
    }
    #[test]
    fn example6() {
        assert_eq!(1, part1("???"));
    }
}
