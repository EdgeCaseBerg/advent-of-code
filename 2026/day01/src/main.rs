use std::fs;
use std::collections::HashMap;

fn main() {
    part1();
    part2();
}


fn part1() {
    let raw_data = fs::read_to_string("src/input1.txt").expect("bad input data");
    let lines = raw_data.lines().filter(|line| !line.is_empty());
    let mut m = HashMap::new();
    for id in lines {
        m.entry(id).and_modify(|count| *count += 1).or_insert(1);
    }
    let mut sorted: Vec<(u32, u32)> = m.into_iter().map(|(k,v)| (k.parse().unwrap(), v)).collect();
    sorted.sort_by_key(|t| t.1);
    for (key, counts) in &sorted {
        eprintln!("{:?}", (key, counts));
    }
    let n = sorted.len();
    eprintln!("Answer: {}", sorted[n-1].0 * sorted[n-2].0 * sorted[n-3].0);
}

fn part2() {
    let raw_data = fs::read_to_string("src/input1.txt").expect("bad input data");
    let lines = raw_data.lines().filter(|line| !line.is_empty());
    let mut m = HashMap::new();
    for id in lines {
        m.entry(id).and_modify(|count| *count += 1).or_insert(1);
    }
    let mut sorted: Vec<(u32, u32)> = m.into_iter().map(|(k,v)| (k.parse().unwrap(), v)).collect();
    sorted.sort_by_key(|t| t.1);
    for (key, counts) in &sorted {
        eprintln!("{:?}", (key, counts));
    }
    let n = sorted.len();
    eprintln!("Answer: {}", sorted[0].0 * sorted[1].0 * sorted[2].0);
}