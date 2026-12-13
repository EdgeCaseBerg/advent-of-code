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
    fn example() {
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
}
