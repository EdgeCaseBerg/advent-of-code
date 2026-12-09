use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {}", part1(&raw_data));
    eprintln!("p2: {}", part2(&raw_data));
}
fn part1(input: &str) -> impl std::fmt::Display {
    let (seed, start, length) = parse_input(input);
    find_password(&seed, start, length)
}
fn part2(input: &str) -> impl std::fmt::Display {
    let (seed, start, length) = parse_input(input);
    find_password(&seed, start + 100000000000000, length)
}

/** One must prevent the WHOLE string from being made since no one, not even Scam Saltman has 100TB of ram for 1 aoc problem.
 *  That said, How big is the size of the string overall you ask?
 *  Gauss's formula can tell us how big something is for 1 + 2 + 3 + ... is N(N+1)/2 and so then the total length of the string is
 *  that plus the size of the seed. So, if seed is size S, the total number of characters for step N is: S + N(N+1)/2
 *  that's useful because the way the seed expands is one "n" at a time, so consider the example at step 2:
 *
 * abcdea
 *  ^^   vv
 * abcdeacb
 * 01234567
 *
 * we know that 'a' was added in step 1, then 'cb' was added in step 2 (because we just did it).
 * Since each append copies data from a previous iteration, and we could follow that all the way to
 * the seed to eventually find 'oh you must have been added from step i that pulled character c from the seed'
 * and then that would tell you "oh, its seed character c that got replicated all the way out there". But since
 * each step copies letters a different block of characters, we want to know the step to work backwards from so
 * we can reverse the copy operation we did.
 *
 * For step 1 where we make: abcdea the length of our seed is 5 and full length is 6 so the total number of characters added are: a = 6 - 5 = 1
 * For step 2 where we make: abcdeacb the full length s is 8 and so the added characters are 8 - 5 = 3, which is from two steps: 2 + 1
 * For step 3, we'd add 3 more for 6 added characters in 3 steps...
 *
 * The reason why we give a shit is that we already know what 1 + 2 + 3's formula is for step n: N(N+1)/2 so we should be able to solve
 * an equation based on what N currently is to figure out which step it was added in. So, as long as the number we compute is LESS than step n,
 * then we know the character came from the previous (n-1) iteration. So for position q: (because in the function below we're using p as the initial
 * position and q is p flipped and we're flipping stuff here  :3 )
 *
 *  (n-1)(n -1 + 1)/2 <=  position q is in here <  n(n + 1)/2
 *
 * and within that iteration, we want to know what the offset into that step i is, which is position q minus the length of the step since trivially:
 *
 * i(i+1)/2 + offset = q     and thus:
 * offset = q - i(i +1 )/2
 *
 * For each step, we add in (i+1) characters. (step 0 we add 1, step 1 we add 2, etc)
 * Say we're at step 2 so this string becomes:
 *  abcdea  -> abcdeacb
 *  012345  -> 012345
 * Say we're trying to figure out where b came from, then the indices are like this:
 *  abcdea  -> abcdeacb
 *  012345  -> 01234567  <- new index
 *  012345  -> 01234021  <- original index
 *                       note that the 2nd a - seed length = 0, the index of the original a.
 *                                     2nd c - seed length = 1 off by the offset since it got reversed.
 *  If you stop thinking about the seed values for a second then step 1's a is 0,
 *  c and b both came from step 2, and step 3 would give you
 *  abcdeacbedc
 *  sssss011222 <- step it came from
 *  sssss021436 <- index from previous step
 * So then, we're trying to figure out how to convert index 10 (the 2nd c) into index 6.
 * Well, it's only index 10 because of the seed. -5 for the seed and it's down to 5 (which is position 6)
 * and we're on step 3.... pattern wise we can see for step i, the last character in that appended range's original
 * index is 2*i since you start at i, then grab i letters, so i + i = 2i.
 * So then we can use 2i - offset to find out where a character in the appended string came from in the previous step's string.
 * Which eventually will be the seed.
 * So anyway. We need to figure out how many steps have hapened, which means solving a quadratic equation and taking
 * the positive root because the step equation is: n(n +1)/2 = i and solving for n gives us:
 * n(n+1) <= 2q
 * k^2 + k-2q <= 0
 * and we take the positive solution since what the hell would a negative step even mean.
 * Anyway, with that in place, we can compute the offsets and solve the step. Do that over
 * and over and over and eventually we'll land inside of the seed itself and can return the
 * character all without every having computed the actual string itself, we just shrink an index
 * from a later step backwards:
 */
fn letter_at(seed: &str, p: isize) -> char {
    let S = seed.len() as isize;
    let mut p = p;
    loop {
        if p < S {
            break;
        }
        let q = p - S;
        let i = ((8 * q + 1).isqrt() - 1) / 2;
        p = 2 * i - (q - i * (i + 1) / 2);
    }
    return seed.chars().nth(p as usize).unwrap();
}

fn find_password(seed: &str, pass_start: usize, pass_length: usize) -> String {
    let mut s = String::new();
    for i in 0..pass_length {
        let c = letter_at(seed, (pass_start - 1 + i) as isize);
        s.push(c);
    }
    s
}

fn parse_input(input: &str) -> (String, usize, usize) {
    let mut data = input.lines();
    let line = data.next().unwrap();
    let words: Vec<_> = line.split_whitespace().collect();
    let seed = match words.as_slice() {
        ["Seed:", seed] => seed,
        _ => unreachable!("bad input"),
    };
    let line = data.next().unwrap();
    let words: Vec<_> = line.split_whitespace().collect();
    let start = match words.as_slice() {
        ["Password", "start:", start] => start.parse().unwrap(),
        _ => unreachable!("bad input"),
    };
    let line = data.next().unwrap();
    let words: Vec<_> = line.split_whitespace().collect();
    let length = match words.as_slice() {
        ["Password", "length:", length] => length.parse().unwrap(),
        _ => unreachable!("bad input"),
    };
    (seed.to_string(), start, length)
}

#[cfg(test)]
mod tests_enums {
    use super::*;
    #[test]
    fn example1() {
        let p = find_password("abcde", 60, 8);
        assert_eq!("dceacbed", p);
    }
    fn example2() {
        let c = letter_at("abcde", 60);
        assert_eq!('d', c);
        // edebcaac
    }
}
