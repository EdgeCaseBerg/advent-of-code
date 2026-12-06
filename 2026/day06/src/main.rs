use std::collections::HashSet;
use std::collections::VecDeque;
use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {}", part1(&raw_data));
    eprintln!("p2: {}", part2(&raw_data));
}
// notable:
// large, SQUARE grid of lights
// each light is connected ORTHOGONALLY

fn part1(input: &str) -> usize {
    let adjacency_list = parse(input);
    // Q: corners have 2 connections only?
    // let corners: Vec<_> = adjacency_list.into_iter().filter(|info| info.size() == 2).collect();
    // corners.into_iter().for_each(|info| { eprintln!("{:?}", info);});
    // prints WAY more than 4, so that idea is shot

    // Q: since we're on a grid, the highest number of connections is 4, right?
    // let most_connected = adjacency_list.iter().max_by_key(|info| info.size()).unwrap();
    // let big_connectors: Vec<_> = adjacency_list.iter().filter(|info| info.size() == most_connected.size()).collect();
    // big_connectors.into_iter().for_each(|info| {eprintln!("{:?}", info);});
    // Yes, observation: there are 100 of these which is a pretty round number.

    // Q: what is the longest path in the grid?
    // begets the question of _where do you start walking the grid from?
    // Q: What are the terminal nodes?
    let terminals: Vec<_> = adjacency_list
        .iter()
        .filter(|info| info.size() == 1)
        .collect();
    eprintln!("Potential starting nodes {}", terminals.len());
    eprintln!("Size of grid size? {}", terminals.len().isqrt());
    0
}
fn part2(input: &str) -> usize {
    0
}

fn longest_path(al: &AdjacencyList) -> Info {
    assert!(!al.is_empty());
    todo!();
}

#[derive(Copy, Clone, PartialEq, Eq, Default, Hash, Debug)]
struct Id(usize);
#[derive(Clone, PartialEq, Eq, Default, Hash, Debug)]
struct Info {
    id: Id,
    connections: Vec<Id>,
}
impl Info {
    fn size(&self) -> usize {
        self.connections.len()
    }
    fn is_connected_to(&self, id: Id) -> bool {
        self.connections.contains(&id)
    }
}

type AdjacencyList = Vec<Info>;
fn parse(raw_data: &str) -> AdjacencyList {
    raw_data
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            let id_and_connections: Vec<_> = line.split("-").collect();
            let id = Id(id_and_connections[0]
                .trim()
                .parse()
                .expect("cant convert id into number"));
            let connections = id_and_connections[1]
                .split(",")
                .map(|id| {
                    Id(id
                        .trim()
                        .parse()
                        .expect("cant convert connection into number"))
                })
                .collect();
            Info { id, connections }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        let example = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
        assert_eq!(6, part1(&example));
    }
}
