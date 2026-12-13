use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {}", part1(&raw_data));
    eprintln!("p2: {}", part2(&raw_data));
}
fn part1(input: &str) -> AccValue {
    let instructions = parse(input);
    run_program(2026, &instructions)
}
fn part2(input: &str) -> AccValue {
    let instructions = parse(input);
    let item_number = 2026;
    // I think I see how to do this, but it's too late in the eve... early in the morning...
    // to work on this right now. But basically, we'll need to build a tree.
    // Starting with the LAST instruction, we can erase it by noting
    // acc = acc + -359 can really only become 2026 by having the acc be
    // 2026 = ? + -358 = 2384
    // and then moving back an instruction to our first branch point
    // acc = 4769 - acc if acc < 2385
    // where we want this to be:
    // 2384 = 4769 - ? if ? < 2385
    // as one branch point where if the ? is less than 2385 then we need ? to
    // be 2385 to get the right number but that would run afoul of < 2385 so
    // this instruction could probably be discarded and not considered a branch point
    // we still need 2385
    // so the next one is: 2385 = 2386 + -1 if acc < 2384
    // which is garbage again and so leaves us with asking what acc is still
    // and we'll need to keep repeating this until we find a real branch point
    // that actually lets us have more than one path to pursue. But how to do this
    // programmatically is perhaps a little tricky... this almost feels like solving
    // the quadratic equation for roots except we dont know how many roots we need
    // to solve for, or rather that is the answer to the puzzle but still...
    let ranges = find_inputs_ranges_for_program(item_number, &instructions);
    ranges
        .into_iter()
        .map(|(start, finish)| finish - start + 1)
        .sum()
}

type AccValue = i128;
#[derive(Debug)]
enum Cmp {
    Gt,
    Lt,
}
#[derive(Debug)]
enum Instruction {
    AddValue(AccValue),
    SubValue(AccValue),
    AddIfValue(AccValue, AccValue, Cmp),
    SubIfValue(AccValue, AccValue, Cmp),
}
impl Instruction {
    fn apply(&self, acc: AccValue) -> AccValue {
        use Instruction::*;
        match &self {
            AddValue(add) => acc + add,
            SubValue(sub) => sub - acc,
            AddIfValue(value, if_value, Cmp::Lt) => {
                if acc < *if_value {
                    acc + value
                } else {
                    acc
                }
            }
            AddIfValue(value, if_value, Cmp::Gt) => {
                if acc > *if_value {
                    acc + value
                } else {
                    acc
                }
            }
            SubIfValue(value, if_value, Cmp::Lt) => {
                if acc < *if_value {
                    value - acc
                } else {
                    acc
                }
            }
            SubIfValue(value, if_value, Cmp::Gt) => {
                if acc > *if_value {
                    value - acc
                } else {
                    acc
                }
            }
        }
    }
    fn inverted(&self, acc: AccValue, conditional: bool) -> AccValue {
        use Instruction::*;
        match &self {
            AddValue(add) => acc - add,
            SubValue(sub) => sub - acc,
            AddIfValue(value, if_value, Cmp::Lt) => {
                if conditional {
                    acc - value
                } else {
                    acc
                }
            }
            AddIfValue(value, if_value, Cmp::Gt) => {
                if conditional {
                    acc - value
                } else {
                    acc
                }
            }
            SubIfValue(value, if_value, Cmp::Lt) => {
                if conditional {
                    value - acc
                } else {
                    acc
                }
            }
            SubIfValue(value, if_value, Cmp::Gt) => {
                if conditional {
                    value - acc
                } else {
                    acc
                }
            }
        }
    }
}
fn parse(input: &str) -> Vec<Instruction> {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            let words: Vec<_> = line.split(" ").collect();
            match words.as_slice() {
                ["acc", "=", "acc", "+", value] => Instruction::AddValue(value.parse().unwrap()),
                ["acc", "=", value, "-", "acc"] => Instruction::SubValue(value.parse().unwrap()),
                ["acc", "=", "acc", "+", value, "if", "acc", ">", cond] => {
                    Instruction::AddIfValue(value.parse().unwrap(), cond.parse().unwrap(), Cmp::Gt)
                }
                ["acc", "=", "acc", "+", value, "if", "acc", "<", cond] => {
                    Instruction::AddIfValue(value.parse().unwrap(), cond.parse().unwrap(), Cmp::Lt)
                }
                ["acc", "=", value, "-", "acc", "if", "acc", ">", cond] => {
                    Instruction::SubIfValue(value.parse().unwrap(), cond.parse().unwrap(), Cmp::Gt)
                }
                ["acc", "=", value, "-", "acc", "if", "acc", "<", cond] => {
                    Instruction::SubIfValue(value.parse().unwrap(), cond.parse().unwrap(), Cmp::Lt)
                }
                _ => unreachable!("hm? {}", line),
            }
        })
        .collect()
}
fn run_program(initial: AccValue, instructions: &[Instruction]) -> AccValue {
    instructions
        .into_iter()
        .fold(initial, |acc, instruction| instruction.apply(acc))
}

fn find_inputs_ranges_for_program(
    desired_end: AccValue,
    instructions: &[Instruction],
) -> Vec<(AccValue, AccValue)> {
    instructions
        .iter()
        .rev()
        .fold(vec![(desired_end, desired_end)], range_from)
        .into_iter()
        .collect()
}
// For each given instruction, we can compute the neccesary ranges to get there
// and then return all of those ranges back for how this can lead to the desired output
fn range_from(
    interval: Vec<(AccValue, AccValue)>,
    instruction: &Instruction,
) -> Vec<(AccValue, AccValue)> {
    let mut ranges: Vec<_> = interval
        .into_iter()
        .flat_map(|i| invert_instruction_for_range(i, instruction))
        .filter(|&(a, b)| a <= b) // remove any invalid ranges!
        .collect();
    // We now have a bunch of ranges which may or may not contain
    // each other, so cut down the total things we care about by
    // combining them as possible
    ranges.sort();
    let mut ranges = ranges.iter();
    let first = ranges.next().expect("no ranges?");
    let mut combined = vec![];
    combined.push(*first);
    while let Some(next_range) = ranges.next() {
        let current_largest = combined.pop().expect("not possible combined is empty");
        match combine_range(current_largest, *next_range)[..] {
            [merged] => {
                combined.push(merged);
            }
            [old, winner] => {
                combined.push(old);
                combined.push(winner)
            }
            [] | [..] => panic!("this cant happen"),
        }
    }
    combined
}

fn combine_range(
    interval1: (AccValue, AccValue),
    interval2: (AccValue, AccValue),
) -> Vec<(AccValue, AccValue)> {
    if interval2.0 <= interval1.1.saturating_add(1) {
        vec![(interval1.0, interval1.1.max(interval2.1))]
    } else {
        vec![interval1, interval2]
    }
}
// 2 things can happen for an instruction:
// 1. The range does't change so the interval stays the same
// 2. We hit a conditional and the range splits on whether or not we took it or not.
fn invert_instruction_for_range(
    interval: (AccValue, AccValue),
    instruction: &Instruction,
) -> Vec<(AccValue, AccValue)> {
    let (s, e) = interval;
    use Instruction::*;
    let r = match &instruction {
        // These are both simple, and the true doesn't influence anything:
        AddValue(add) => {
            vec![(instruction.inverted(s, true), instruction.inverted(e, true))]
        }
        SubValue(sub) => {
            // subtraction reverses the interval ordering so e comes first:
            vec![(instruction.inverted(e, true), instruction.inverted(s, true))]
        }
        // However when there is a conditional, the path splits on the cases
        // where it applies and where it does not for the previous input. So
        // we need to compute both. But we SHOULD also be able to narrow the
        // range somewhat because if the acc must be is < or > than the conditional
        // value, this allows for a new boundary to be defined and potentially
        // cut off "infinity" from the edges (maybe).
        AddIfValue(add, if_value, Cmp::Lt) => {
            let prev_s = instruction.inverted(s, true);
            let prev_e = instruction.inverted(e, true).min(*if_value - 1);
            vec![
                (prev_s, prev_e),
                // where condition is false the accumulator does not
                // change but it implies that the beginning of the range
                // had to at least be if_value big to dodge it
                (s.max(*if_value), e),
            ]
        }
        AddIfValue(add, if_value, Cmp::Gt) => {
            let prev_s = instruction.inverted(s, true).max(*if_value - 1);
            let prev_e = instruction.inverted(e, true);
            vec![
                // where condition is true we must be greater
                // than if_value
                (prev_s.max(*if_value + 1), prev_e),
                // where condition is false, the largest we can be
                // is if_value since acc <= if_value
                (s, e.min(*if_value)),
            ]
        }
        SubIfValue(sub, if_value, Cmp::Lt) => {
            let prev_s = instruction.inverted(s, true).min(*if_value - 1);
            let prev_e = instruction.inverted(e, true);
            vec![(s.max(*if_value), e), (prev_e, prev_s)]
        }
        SubIfValue(sub, if_value, Cmp::Gt) => {
            let prev_s = instruction.inverted(s, true);
            let prev_e = instruction.inverted(e, true).max(*if_value + 1);
            vec![(s, e.min(*if_value)), (prev_e, prev_s)]
        }
    };
    // eprintln!("instruction: {:?}, ranges: {:?}", instruction, &r);
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn part1_example() {
        let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";
        assert_eq!(3545, part1(&input));
    }
    #[test]
    fn part2_example() {
        let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";
        assert_eq!(40, part2(&input));
    }
    #[test]
    fn debugging_from_range_simple() {
        let i = Instruction::AddValue(1);
        let r = range_from(vec![(2026, 2026)], &i);
        assert_eq!(r.len(), 1, "{:?}", r);
        assert_eq!((2025, 2025), r[0], "{:?}", r);
    }
    #[test]
    fn debugging_from_range_simple2() {
        let i = Instruction::SubValue(1);
        let r = range_from(vec![(2026, 2026)], &i);
        assert_eq!(r.len(), 1, "{:?}", r);
        assert_eq!((-2025, -2025), r[0], "{:?}", r);
    }
    #[test]
    fn debugging_invert_instruction_for_range() {
        let i = Instruction::AddIfValue(4, 5, Cmp::Lt);
        // We are arriving at 3,6 by applying this operation
        // working backwards then,
        let r = invert_instruction_for_range((3, 6), &i);
        // when the Lt is true is [0]:
        assert_eq!((-1, 2), r[0], "{:?}", r);
        assert_eq!((5, 6), r[1], "{:?}", r);
        // what if we're given a range that can't possibly be
        // satisfied though? Because it's already too big?
        // we'd have an invalid range because the end must be
        // less than if_value
        let r = invert_instruction_for_range((2026, 2026), &i);
        eprintln!("{i:?} {r:?}");
        assert_eq!((2026 - 4, 4), r[0], "{:?}", r);
        assert_eq!((2026, 2026), r[1], "{:?}", r);
    }
    #[test]
    fn invert_sub_value_reverses_range_endpoints() {
        let instruction = Instruction::SubValue(10);
        let ranges = invert_instruction_for_range((3, 6), &instruction);
        assert_eq!(vec![(4, 7)], ranges);
    }
    #[test]
    fn invert_add_value() {
        let instruction = Instruction::AddValue(4);
        let ranges = invert_instruction_for_range((10, 15), &instruction);
        assert_eq!(vec![(6, 11)], ranges);
    }

    #[test]
    fn invert_add_value_single_value() {
        let instruction = Instruction::AddValue(4);
        let ranges = invert_instruction_for_range((10, 10), &instruction);
        assert_eq!(vec![(6, 6)], ranges);
    }

    #[test]
    fn invert_add_if_lt() {
        let instruction = Instruction::AddIfValue(4, 5, Cmp::Lt);
        let ranges = invert_instruction_for_range((3, 6), &instruction);
        assert_eq!(vec![(-1, 2), (5, 6)], ranges);
    }

    #[test]
    fn invert_add_if_lt_entirely_above_condition() {
        let instruction = Instruction::AddIfValue(4, 5, Cmp::Lt);
        let ranges = invert_instruction_for_range((20, 30), &instruction);
        assert_eq!(vec![(16, 4), (20, 30)], ranges);
    }

    #[test]
    fn invert_add_if_lt_entirely_below_condition() {
        let instruction = Instruction::AddIfValue(4, 5, Cmp::Lt);
        let ranges = invert_instruction_for_range((0, 2), &instruction);
        assert_eq!(vec![(-4, -2), (5, 2)], ranges);
    }

    #[test]
    fn invert_add_if_gt() {
        let instruction = Instruction::AddIfValue(4, 5, Cmp::Gt);
        let ranges = invert_instruction_for_range((3, 6), &instruction);
        assert_eq!(vec![(6, 2), (3, 5)], ranges);
    }

    #[test]
    fn invert_add_if_gt_entirely_above_condition() {
        let instruction = Instruction::AddIfValue(4, 5, Cmp::Gt);
        let ranges = invert_instruction_for_range((20, 30), &instruction);
        assert_eq!(vec![(16, 26), (20, 5)], ranges);
    }

    #[test]
    fn invert_add_if_gt_entirely_below_condition() {
        let instruction = Instruction::AddIfValue(4, 5, Cmp::Gt);
        let ranges = invert_instruction_for_range((0, 2), &instruction);
        assert_eq!(vec![(6, -2), (0, 2)], ranges);
    }

    #[test]
    fn invert_sub_if_lt() {
        let i = Instruction::SubIfValue(10, 5, Cmp::Lt);
        let r = invert_instruction_for_range((3, 6), &i);
        assert_eq!(vec![(5, 6), (4, 4)], r);
    }
    #[test]
    fn invert_sub_if_lt_above_condition() {
        let i = Instruction::SubIfValue(10, 5, Cmp::Lt);
        let r = invert_instruction_for_range((20, 30), &i);
        assert_eq!(vec![(20, 30), (-20, -10)], r);
    }

    #[test]
    fn invert_sub_if_lt_below_condition() {
        let i = Instruction::SubIfValue(10, 5, Cmp::Lt);
        let r = invert_instruction_for_range((0, 2), &i);
        assert_eq!(vec![(5, 2), (8, 4)], r);
    }

    #[test]
    fn invert_sub_if_gt() {
        let i = Instruction::SubIfValue(10, 5, Cmp::Gt);
        let r = invert_instruction_for_range((3, 6), &i);
        assert_eq!(vec![(3, 5), (6, 7)], r);
    }

    #[test]
    fn invert_sub_if_gt_below_condition() {
        let i = Instruction::SubIfValue(10, 5, Cmp::Gt);
        let r = invert_instruction_for_range((0, 2), &i);
        assert_eq!(vec![(0, 2), (8, 10)], r);
    }

    #[test]
    fn invert_sub_if_gt_above_condition() {
        let i = Instruction::SubIfValue(10, 5, Cmp::Gt);
        let r = invert_instruction_for_range((20, 30), &i);
        assert_eq!(vec![(20, 5), (6, -10)], r);
    }

    // BRUTE TESTS OF FUN AND JOY
    #[test]
    fn add_if_lt_inverse_matches_forward_operation() {
        let instruction = Instruction::AddIfValue(4, 5, Cmp::Lt);
        for desired_start in -10..=10 {
            for desired_end in desired_start..=10 {
                let desired = (desired_start, desired_end);
                let ranges = invert_instruction_for_range(desired, &instruction);
                for input in -20..=20 {
                    let output = instruction.apply(input);
                    let expected = (desired.0..=desired.1).contains(&output);
                    let actual = ranges
                        .iter()
                        .any(|&(start, end)| start <= end && (start..=end).contains(&input));
                    assert_eq!(
                        expected, actual,
                        "desired={desired:?}, input={input}, output={output}, ranges={ranges:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn sub_if_inverse_matches_forward_operation() {
        let instructions = [
            Instruction::SubIfValue(10, 5, Cmp::Lt),
            Instruction::SubIfValue(10, 5, Cmp::Gt),
        ];
        for instruction in &instructions {
            for desired_start in -10..=10 {
                for desired_end in desired_start..=10 {
                    let desired = (desired_start, desired_end);
                    let ranges = invert_instruction_for_range(desired, instruction);
                    for input in -20..=20 {
                        let output = instruction.apply(input);
                        let expected = (desired.0..=desired.1).contains(&output);
                        let actual = ranges
                            .iter()
                            .any(|&(start, end)| start <= end && (start..=end).contains(&input));
                        assert_eq!(
                            expected, actual,
                            "instruction={instruction:?},  desired={desired:?},  input={input},  output={output},  ranges={ranges:?}"
                        );
                    }
                }
            }
        }
    }
}
