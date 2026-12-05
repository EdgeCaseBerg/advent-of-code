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
            Button::Mult(number) => {
                let v: usize = self.display.parse().expect("mult broke");
                self.display = format!("{}", v * number);
            }
            Button::Divide(number) => {
                let v: usize = self.display.parse().expect("mult broke");
                self.display = format!("{}", v / number);
            }
            Button::Replace(this, that) => {
                self.display = self
                    .display
                    .replace(&String::from(this), &String::from(that));
            }
            Button::Octal => {
                let v: usize = self.display.parse().expect("octal broke");
                self.display = format!("{:o}", v);
            }
            Button::Bksp => {
                if self.display.len() == 1 {
                    self.display = "0".to_owned();
                } else {
                    self.display.pop();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn append() {
        let mut m = Microwave::default();
        m.press(Button::Append('1'));
        assert_eq!("1", m.display);
    }
    #[test]
    fn multiply() {
        let mut m = Microwave::default();
        m.press(Button::Mult(11));
        assert_eq!("0", m.display);
        m.display = "123".to_owned();
        m.press(Button::Mult(11));
        assert_eq!("1353", m.display);
    }
    #[test]
    fn divide() {
        let mut m = Microwave::default();
        m.display = "118".to_owned();
        m.press(Button::Divide(7));
        assert_eq!("16", m.display);
        m.press(Button::Divide(7));
        assert_eq!("2", m.display);
    }
    #[test]
    fn replace() {
        let mut m = Microwave::default();
        m.display = "101".to_owned();
        m.press(Button::Replace('1', '8'));
        assert_eq!("808", m.display);
        m.display = "0".to_owned();
        m.press(Button::Replace('0', '8'));
        assert_eq!("8", m.display);
    }
    #[test]
    fn backspace() {
        let mut m = Microwave::default();
        m.display = "26".to_owned();
        m.press(Button::Bksp);
        assert_eq!("2", m.display);
        m.press(Button::Bksp);
        assert_eq!("0", m.display);
    }
    #[test]
    fn octal() {
        let mut m = Microwave::default();
        m.display = "123".to_owned();
        m.press(Button::Octal);
        assert_eq!("173", m.display);
        m.press(Button::Octal);
        assert_eq!("255", m.display);
    }
}
