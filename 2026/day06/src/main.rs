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
    terminals.iter().for_each(|l| {
        eprintln!("{:?}", l);
    });
    // Q: is this thing shaped like a star? No. Some terminals connect to a node that connects to 3, some don't
    // Since all connections are orthogonal, then perhaps we need to insert the idea of Up,Down,Left,Right into this world
    // and one makes an assumption and then tries to prove it wrong? Which maybe would be asking if you can find a path
    // where you walked up to A and down from B, but never Left from A to B or similar? Still feels like you're constraining and
    // trying to find a way to walk a path without seeing your own path or something? Like... at A, walk Right. Next at B, walk Up to C then Left to D,
    // if D cant connect down to A, then it's an invalid configuration since lights connect orthogonally... right? You'd have to try each
    // direction out from a node though, bfs style? Because we're on a grid, for a path inward of n you'd have to have a path of _at least_ n +1 to find your
    // way back to a node that could potentially connect back... but there's also nothing that says it doesn't have to connect.
    // Just that if it CLAIMS to connect then potentially the path back would need to be n + 1 ish?

    eprintln!("Potential starting nodes {}", terminals.len());
    eprintln!("Potential size of grid side? {}", terminals.len() / 4);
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
