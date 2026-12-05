use std::collections::HashSet;
use std::collections::VecDeque;
use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {}", part1(&raw_data));
    eprintln!("p2: {}", part2(&raw_data));
}
fn part1(input: &str) -> usize {
    let buttons = parse_buttons(input);
    let mut distinct_values = HashSet::new();
    for i in 0..buttons.len() {
        let mut m = Microwave::default();
        m.press(buttons[i]);
        for j in 0..buttons.len() {
            let mut n = m.clone();
            n.press(buttons[j]);
            for k in 0..buttons.len() {
                let mut o = n.clone();
                o.press(buttons[k]);
                distinct_values.insert(o.value());
            }
        }
    }
    distinct_values.iter().sum()
}
fn part2(input: &str) -> usize {
    // let trie = GenericTrie::<Button>::new();
    // Rough idea in my head right now is:
    // BFS button presses, if the button doesnt cause a change the path is dead so you can stop searching it.
    // store the paths into the Trie for future retrieval once we've dead-ended everywhere. If you reach a display that's
    // already in the seen set, then its also a dead end. So two conditions for stopping a search. This feels like a dynamic
    // programming problem to avoid combinatorial explosions and the lenght of the universe type issues
    let buttons = parse_buttons(input);
    let mut paths: VecDeque<_> = buttons
        .clone()
        .into_iter()
        .map(|b| (Microwave::default(), vec![b]))
        .collect();
    let mut seen_displays = HashSet::new();
    while let Some((m, path)) = paths.pop_front() {
        let button = path[path.len() - 1];
        match causes_change(&m, button) {
            (true, new_state) if !seen_displays.contains(&new_state.value()) => {
                seen_displays.insert(new_state.value());
                for new_btn in &buttons {
                    let mut new_path = path.clone();
                    new_path.push(new_btn.clone());
                    paths.push_back((new_state.clone(), new_path));
                }
            }
            _ => {
                // terminal state.
            }
        }
    }
    seen_displays.iter().sum()
}

fn causes_change(m: &Microwave, b: Button) -> (bool, Microwave) {
    let mut n = m.clone();
    n.press(b);
    (n.display != m.display, n)
}

fn parse_buttons(raw_data: &str) -> Vec<Button> {
    // [9] [*9] [/2] [1->9] [oct] [bksp]
    raw_data
        .split(" ")
        .map(|inside| {
            let cmd = inside.replace("[", "").replace("]", "");
            if cmd.contains("->") {
                let this_and_that: Vec<_> = cmd.split("->").collect();
                let first = this_and_that[0]
                    .chars()
                    .next()
                    .expect("first replace missing a char");
                let second = this_and_that[1]
                    .chars()
                    .next()
                    .expect("first replace missing a char");
                Button::Replace(first, second)
            } else {
                match cmd.chars().nth(0).expect("empty cmd") {
                    '/' => Button::Divide(cmd[1..].parse().expect("cant parse number for divide")),
                    '*' => Button::Mult(cmd[1..].parse().expect("cant parse number for mult")),
                    '0'..='9' => Button::Append(cmd.parse().expect("cant parse number for append")),
                    'b' => Button::Bksp,
                    'o' => Button::Octal,
                    _ => {
                        todo!()
                    }
                }
            }
        })
        .collect()
}

#[derive(Debug, Copy, Clone, Eq, Hash, PartialEq)]
enum Button {
    Append(char),
    Mult(usize),
    Divide(usize),
    Replace(char, char),
    Octal,
    Bksp,
}

#[derive(Debug, Clone)]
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
    fn value(&self) -> usize {
        self.display.parse().expect("bad display value")
    }
    fn press(&mut self, b: Button) {
        match b {
            Button::Append(digit) => {
                if self.display == "0" {
                    self.display = String::from(digit);
                } else if self.display.len() < 4 {
                    self.display.push(digit);
                }
            }
            Button::Mult(number) => {
                let v: usize = self.display.parse().expect("mult broke");
                let tmp = format!("{}", v * number);
                if tmp.len() < 5 {
                    self.display = tmp;
                }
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
                let tmp = format!("{:o}", v);
                if tmp.len() < 5 {
                    self.display = tmp;
                }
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
    #[test]
    fn safety_feature() {
        let mut m = Microwave::default();
        m.press(Button::Append('1'));
        assert_eq!("1", m.display);
        m.press(Button::Append('1'));
        assert_eq!("11", m.display);
        m.press(Button::Append('1'));
        assert_eq!("111", m.display);
        m.press(Button::Append('1'));
        assert_eq!("1111", m.display);
        m.press(Button::Append('2'));
        assert_eq!("1111", m.display);
        m.press(Button::Mult(10));
        assert_eq!("1111", m.display);
    }
}

use std::collections::HashMap;
use std::hash::Hash;

#[derive(Debug)]
pub struct GenericTrie<T: Eq + Hash + Clone> {
    pub root: GenericTrieNode<T>,
}

impl<T: Eq + Hash + Clone> GenericTrie<T> {
    pub fn new() -> GenericTrie<T> {
        GenericTrie {
            root: GenericTrieNode::new(),
        }
    }

    pub fn insert(&mut self, path: &[T]) {
        let mut node = &mut self.root;
        for key in path {
            node = node.children.entry(key.clone()).or_default()
        }
        node.ends_a_word = true;
    }
}

impl<T: Eq + Hash + Clone> Default for GenericTrie<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug)]
pub struct GenericTrieNode<T> {
    pub ends_a_word: bool,
    pub children: HashMap<T, GenericTrieNode<T>>,
}

impl<T> GenericTrieNode<T> {
    pub fn new() -> Self {
        GenericTrieNode {
            children: HashMap::new(),
            ends_a_word: false,
        }
    }
}

impl<T> Default for GenericTrieNode<T> {
    fn default() -> Self {
        Self::new()
    }
}
