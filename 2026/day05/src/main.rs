use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {}", part1(&raw_data));
    eprintln!("p2: {}", part2(&raw_data));
}
fn part1(input: &str) -> usize {
    0
}
fn part2(input: &str) -> usize {
    0
}

enum Button {
    Append(char),
    Mult(usize),
    Divide(usize),
    Replace(char, char),
    Octal,
    Bksp,
}

struct Microwave {
    display: String,
}

impl Default for Microwave {
    fn default() -> Self {
        Microwave {
            display: "0".to_owned(),
        }
    }
}

impl Microwave {
    fn press(&mut self, b: Button) {
        match b {
            Button::Append(digit) => {
                if self.display == "0" {
                    self.display = String::from(digit);
                } else {
                    self.display.push(digit);
                }
            }
            Button::Mult(number) => {}
            Button::Divide(number) => {}
            Button::Replace(this, that) => {}
            Button::Octal => {}
            Button::Bksp => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example1() {
        let mut m = Microwave::default();
        m.press(Button::Append('1'));
        assert_eq!("1", m.display);
    }
}
