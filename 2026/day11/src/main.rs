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
fn part2(input: &str) -> usize {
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
    0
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
