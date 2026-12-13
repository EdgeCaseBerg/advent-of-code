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
        AddValue(add) => {
            vec![(s - add, e - add)]
        }
        AddIfValue(add, if_value, Cmp::Lt) => {
            vec![
                // where condition is true:
                (s.max(*if_value), e),
                // where condition is false:
                (s - add, (e - add).min(*if_value - 1)),
            ]
        }
        AddIfValue(add, if_value, Cmp::Gt) => {
            vec![
                // where condition is true:
                (s, e.min(*if_value)),
                // where condition is false:
                ((s - add).max(*if_value + 1), (e - add)),
            ]
        }
        SubValue(sub) => {
            vec![(sub - s, sub - e)]
        }
        SubIfValue(sub, if_value, Cmp::Lt) => {
            vec![
                (s.max(*if_value), e),
                (sub - e, (sub - s).min(*if_value - 1)),
            ]
        }
        SubIfValue(sub, if_value, Cmp::Gt) => {
            vec![
                (s, e.min(*if_value)),
                ((sub - e).max(*if_value + 1), (sub - s)),
            ]
        }
    };
    eprintln!("instruction: {:?}, ranges: {:?}", instruction, &r);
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
}
