use std::collections::HashMap;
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
    // Q: Would would happen if you tried to do shortest path from each terminal to each other?
    // Would the actual shortest paths give you a side potentially? Could one find a corner that way?
    // if I print out the cost from a terminal (797) to all other nodes, the largest cost is 13 to node (463)
    // which doesn't neccesarily means it's opposite. Just that its far away (might be an L shape?)
    // Observation: Not every start node is in the adjacency list as a start node:
    // 858-335,463
    // 740-1224,463,379
    // 819-463,1224
    // 792-463
    // note that there is never a 463-792 because "Connections aren't directional; 1-2 means the same thing as 2-1."
    // but this seems like something at least worth keeping in the brain....
    // if I iterate all terminal nodes, the longest path length I can find is 109 from 775 to 523.
    // if I iterate again (across all terminal nodes) then I can only find ONE path of that length.
    // which suggest that these two are maximally distance from each other... but that doesn't mean they're
    // orthogonal or opposite in the grid itself.
    // So we're still kind of at square one here. I wonder if we counted how many times we travel through each
    // node, if we'd find the center point to be the most traveled through?

    eprintln!("Potential starting nodes {}", terminals.len());
    eprintln!("Potential size of grid side? {}", terminals.len() / 4);

    let start_node = 0;
    let mut edges: Vec<_> = (0..10000).map(|i| vec![]).collect();
    adjacency_list.iter().for_each(|info| {
        edges[info.id.0] = info
            .connections
            .iter()
            .map(|c| Edge { node: c.0, cost: 1 })
            .collect()
    });
    let mut longest_path_length = 0;
    let mut from_to = (0, 0);
    for t in &terminals {
        let distances = dijkstra(&edges[..], t.id.0);
        //  shortest path to each node
        for (i, d) in distances.iter().enumerate() {
            if *d == usize::MAX {
                continue;
            }
            if *d > longest_path_length {
                longest_path_length = *d;
                from_to = (t.id.0, i);
            }
        }
    }
    // from to is just one POSSIBLE one?
    eprintln!(
        "longest path length is {:?}",
        (longest_path_length, from_to)
    );
    // but actually shows just one path of that length...
    for t in &terminals {
        let distances = dijkstra(&edges[..], t.id.0);
        //  shortest path to each node
        for (i, d) in distances.iter().enumerate() {
            if *d == longest_path_length {
                eprintln!("Long path from {:?}", (t.id.0, i));
            }
        }
    }

    let mut stepped_on: HashMap<Id, usize> = HashMap::new();
    for start in terminals {
        let mut seen = HashSet::new();
        let mut q = VecDeque::new();
        q.push_back(start.id);
        while let Some(node) = q.pop_front() {
            if seen.contains(&node) {
                continue;
            }
            stepped_on
                .entry(node)
                .and_modify(|count| *count += 1)
                .or_insert(1);
            for connection in adjacency_list.iter().filter(|a| a.is_connected_to(node)) {
                if seen.contains(&connection.id) {
                    continue;
                }
                q.push_back(connection.id);
            }
            for connection in adjacency_list.iter().filter(|a| a.id == node) {
                for connection in &connection.connections {
                    if seen.contains(connection) {
                        continue;
                    }
                    q.push_back(*connection);
                }
            }
            seen.insert(node);
        }
    }
    let most_steppd_on = stepped_on.into_iter().max_by_key(|(k, v)| *v);
    eprintln!("{:?}", most_steppd_on);
    0
}
fn part2(input: &str) -> usize {
    0
}
// 1297 too low...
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

use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Debug, Clone, Eq, PartialEq)]
struct State {
    cost: usize,
    position: usize,
}

// The priority queue depends on `Ord`.
// Explicitly implement the trait so the queue becomes a min-heap
// instead of a max-heap.
impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        // Notice that the we flip the ordering on costs.
        // In case of a tie we compare positions - this step is necessary
        // to make implementations of `PartialEq` and `Ord` consistent.
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.position.cmp(&other.position))
    }
}

// `PartialOrd` needs to be implemented as well.
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug)]
struct Edge {
    node: usize,
    cost: usize,
}

fn dijkstra(adj_list: &[Vec<Edge>], start: usize) -> Vec<usize> {
    let mut dist: Vec<_> = (0..10000).map(|_| usize::MAX).collect();
    let mut heap = BinaryHeap::new();

    // We're at `start`, with a zero cost
    dist[start] = 0;
    heap.push(State {
        cost: 0,
        position: start,
    });

    // Examine the frontier with lower cost nodes first (min-heap)
    while let Some(State { cost, position }) = heap.pop() {
        // Important as we may have already found a better way
        if cost > dist[position] {
            continue;
        }

        // For each node we can reach, see if we can find a way with
        // a lower cost going through this node
        for edge in &adj_list[position] {
            let next = State {
                cost: cost + edge.cost,
                position: edge.node,
            };

            // If so, add it to the frontier and continue
            if next.cost < dist[next.position] {
                // Relaxation, we have now found a better way
                dist[next.position] = next.cost;
                heap.push(next);
            }
        }
    }

    dist
}
