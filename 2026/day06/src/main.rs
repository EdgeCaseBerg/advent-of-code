use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    let (answer, matrix) = part1(&raw_data);
    eprintln!("p1: {}", answer);
    eprintln!("p2: {:?}", part2(matrix));
}
// notable:
// large, SQUARE grid of lights
// each light is connected ORTHOGONALLY

fn part1(input: &str) -> (usize, Matrix) {
    // let adjacency_list = parse(input);
    // for info in adjacency_list.iter() {
    //     for connection in &info.connections {
    //         eprintln!("{} -> {}", info.id.0, connection.0);
    //     }
    // }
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
    // let terminals: Vec<_> = adjacency_list
    //     .iter()
    //     .filter(|info| info.size() == 1)
    //     .collect();
    // terminals.iter().for_each(|l| {
    //     eprintln!("{:?}", l);
    // });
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
    // 0
    // Post- Wild Last Boss appearing realization:
    // My method in finding corners was flawed, since the input list isn't a COMPLETE adjacency list, checking connections
    // there won't actually give us the _REAL_ corners which is why we had more than four. We need to compute the actual adjacency
    // list back and forward to find the real corners and then once we have THOSE, then we can find out which one is in the top left
    // by tryin got place its children who also must connect to the other webbings of the corners... more on that in a minute.
    let partial = parse(&input);
    let mut aj: HashMap<Id, HashSet<Id>> = HashMap::new();
    let mut q = VecDeque::new();
    q.push_back(partial[0].id);
    for info in partial {
        aj.entry(info.id)
            .and_modify(|set| {
                for id in &info.connections {
                    set.insert(*id);
                }
            })
            .or_insert(info.connections.clone().into_iter().collect());
        info.connections.clone().into_iter().for_each(|connection| {
            aj.entry(connection)
                .and_modify(|set| {
                    set.insert(info.id);
                })
                .or_insert(HashSet::from([info.id]));
        });
    }
    let corners: Vec<_> = aj
        .iter()
        .filter(|(k, v)| v.len() == 2)
        .map(|(k, v)| k)
        .collect();
    let mut edges: Vec<_> = (0..10000).map(|i| vec![]).collect();
    aj.iter().for_each(|(id, connections)| {
        edges[id.0] = connections
            .iter()
            .map(|c| Edge { node: c.0, cost: 1 })
            .collect()
    });
    eprintln!("{:?}", corners);
    let tl_distances = dijkstra(&edges[..], corners[0].0);
    // the shortest path from corner to corner is a straight line, so +1 to get the full size of the matrix and avoid index out of bound bs
    let mut matrix = empty_matrix(tl_distances[corners[1].0] + 2);
    let mut sorted_corners: Vec<_> = corners
        .iter()
        .map(|corner| (corner, tl_distances[corner.0]))
        .collect();
    sorted_corners.sort_by_key(|t| t.1);
    eprintln!("{:?}", sorted_corners);
    let length = tl_distances[sorted_corners[1].0.0]; // the farthest corner is the diagonal so we want index 1 or 2 to avoid 0 and that
    // we can now place two KNOWN positions into the grid.
    matrix[0][length] = Some(**sorted_corners[0].0);
    matrix[length][length] = Some(**sorted_corners[3].0);

    // we don't known which position the other two corners go yet
    // as, since its a square, they'll of course be equidistance from both placed corners.
    // to sort out
    // if we take the distances from our "tl" corner to one of the nearby corners
    // it's all in manhattan,
    let near_size_distances = dijkstra(&edges[..], sorted_corners[1].0.0);

    eprintln!("corners: {:?}", corners);
    // now we start in the corner, an then begin placing tiles down with our known constraints in the general
    // direction of another corner.
    let mut q = VecDeque::from([(*corners[0], (0, 0))]);
    let mut already_placed = HashSet::new();
    // Top left seed.
    matrix[0][0] = Some(*corners[0]);
    while let Some((node, position)) = q.pop_front() {
        // there will be 2 nodes to our right and left that we haven't placed
        // most of the time:
        let connections = aj.get(&node).unwrap();
        let (r, c) = position;
        let to_place: Vec<_> = connections
            .iter()
            .filter(|c| !already_placed.contains(*c))
            .collect();
        if already_placed.contains(&node) {
            continue;
        }
        already_placed.insert(node);
        // Our own neighbors only share 1 other node. diagonally away from us
        // ■■□□□□□□□□□□□□□□
        // ■□□□□□□□□□□□□□□□ <-- 2nd columnh here is our diag
        // □□□□□□□□□□□□□□□□
        //
        let mut shared: HashSet<_> = to_place
            .clone()
            .into_iter()
            .map(|neigbor| aj.get(neigbor).unwrap().clone())
            .reduce(|set1, set2| {
                let shrunk: Vec<_> = set1.intersection(&set2).collect();
                let mut h: HashSet<Id> = HashSet::new();
                shrunk.iter().for_each(|id| {
                    h.insert(**id);
                });
                h
            })
            .unwrap();
        shared.remove(&node);
        // When we hit a corner, we get more than  1 shared node, but we already have the corners
        // so no one cares and we skip
        if shared.len() != 1 {
            continue;
        }
        // this assert is how I found the corner issue
        assert_eq!(
            1,
            shared.len(),
            "{:?}",
            (node, connections, position, shared)
        );
        let to_place_diagonally = shared.iter().next().unwrap();
        matrix[r + 1][c + 1] = Some(*to_place_diagonally);
        // and then if you take that newly placed node, each neighbor and the existing node
        // we're on, only overlaps in one space as well:
        // Our own neighbors only share 1 other node. diagonally away from us
        // ■r□□□□□□□□□□□□□□
        // b■□□□□□□□□□□□□□□ <-- 2nd columnh here is our diag
        // □□□□□□□□□□□□□□□□
        //
        let mut right_and_bottom = to_place.clone();
        right_and_bottom.sort_by_key(|neighbor| near_size_distances[neighbor.0]);
        if right_and_bottom.len() != 2 {
            continue;
        }
        let right = right_and_bottom[0];
        let bottom = right_and_bottom[1];
        // This will form part of our "wall" in the next round. but now we need to decide how to place
        // the bottom and right, and to do that we can use the distances from the near edge. As long as
        // we're consistent, it doesn't _really_ matter which corner and potentially if we get the near edge 'wrong'
        // and it doesn't actually connect then they can just be swapped. They don't really matter that much for the purpose
        // of finding a midpoint but for understanding consider the distance from highlighted corners to b vs r
        // ■r□□□□□□
        // b□□□□□□□ <-- distance from b to bottom ■ is 3, but from ■ to 3 is more, so we can tell which is nearer to us
        // □□□□□□□□
        // □□□□□□□□
        // ■□□□□□□□
        // and so we can use that to bias towards one corner over the other. doing the right first:
        match matrix[r][c + 1] {
            None => {
                matrix[r][c + 1] = Some(*right);
            }
            Some(already_there) => {
                // eprintln!(
                //     "should check if this is correct or not: {:?}",
                //     (already_there, right)
                // );
            }
        }

        match matrix[r + 1][c] {
            None => {
                matrix[r + 1][c] = Some(*bottom);
            }
            Some(already_there) => {
                // eprintln!(
                //     "should check if this is correct or not: {:?}",
                //     (already_there, bottom)
                // );
            }
        }
        // then finally. Add the right and the bottom nodes to the queue so we can think about them next.
        // Because we've filled in this space and the one to the +1 +1 from us,
        q.push_back((*right, (r, c + 1)));
        q.push_back((*bottom, (r + 1, c)));
    }
    // print_matrix(&matrix);
    // finally return the middle point
    let middle = matrix[length / 2][length / 2].unwrap().0;
    (middle, matrix)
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

type Matrix = Vec<Vec<Option<Id>>>;
fn empty_matrix(size: usize) -> Matrix {
    (0..size)
        .map(|r| (0..size).map(|c| None).collect())
        .collect()
}
fn print_matrix(m: &Matrix) {
    (0..m.len()).for_each(|r| {
        println!("|");
        (0..m.len()).for_each(|c| match m[r][c] {
            Some(id) => {
                print!("[{:4?}]", id.0)
            }
            None => {
                print!("[    ]");
            }
        });
    });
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
        assert_eq!(6, part1(&example).0);
    }
}

fn part2(matrix: Matrix) -> (usize, usize) {
    let new_placement_1 = (Id(1), (47, 30));
    let new_placement_2 = (Id(2), (29, 59));
    let new_placement_3 = (Id(3), (56, 35));
    let mut placements = vec![];
    let target_id = Id(2026);
    let mut target = None;
    for (r, row) in matrix.iter().enumerate() {
        for (c, col) in row.iter().enumerate() {
            for (id, new) in [new_placement_1, new_placement_2, new_placement_3] {
                if *col == Some(id) {
                    let p = Placement {
                        id,
                        original: (r, c),
                        new,
                    };
                    placements.push(p);
                }
            }
            if *col == Some(target_id) {
                target = Some((r, c));
            }
        }
    }
    placements.iter().for_each(|placement| {
        eprintln!("{:?}", placement);
    });
    let new_position = laziness(placements, target.unwrap());
    /*
    x, y is regular coordinates.
    u, v is transformed coordinates
    u=ax+by+tx
    v=cx+dy+ty.
    [u] = [a b tx] [x]
    [v] = [c d ty] [y]
    [1] = [0 0 1 ] [1]
    */

    new_position
}

use nalgebra::{SMatrix, SVector};
fn laziness(placements: Vec<Placement>, desired: (usize, usize)) -> (usize, usize) {
    // Replace these with your corresponding points.
    let source = [
        placements[0].original,
        placements[1].original,
        placements[2].original,
    ];

    let destination = [placements[0].new, placements[1].new, placements[2].new];

    // A * parameters = b
    // parameters are [a, b, c, d, tx, ty]
    let mut matrix = SMatrix::<f64, 6, 6>::zeros();
    let mut values = SVector::<f64, 6>::zeros();

    for i in 0..3 {
        let (x, y) = source[i];
        let (u, v) = destination[i];

        // u = a*x + b*y + tx
        matrix[(2 * i, 0)] = x as f64;
        matrix[(2 * i, 1)] = y as f64;
        matrix[(2 * i, 4)] = 1.0;
        values[2 * i] = u as f64;

        // v = c*x + d*y + ty
        matrix[(2 * i + 1, 2)] = x as f64;
        matrix[(2 * i + 1, 3)] = y as f64;
        matrix[(2 * i + 1, 5)] = 1.0;
        values[2 * i + 1] = v as f64;
    }

    let Some(p) = matrix.lu().solve(&values) else {
        eprintln!("Could not solve: the source points may be collinear.");
        panic!("oh no");
    };

    let [a, b, c, d, tx, ty] = p.as_slice() else {
        unreachable!()
    };

    println!("Transformation matrix:");
    println!("[[{a}, {b}, {tx}],");
    println!(" [{c}, {d}, {ty}],");
    println!(" [0, 0, 1]]");
    let (x, y) = desired;
    let u = p[0] * x as f64 + p[1] * y as f64 + p[4];
    let v = p[2] * x as f64 + p[3] * y as f64 + p[5];
    (u as usize, v as usize)
}

#[derive(Debug, Clone)]
struct Placement {
    id: Id,
    original: (usize, usize),
    new: (usize, usize),
}

// lifted from from https://idiomatic-rust-snippets.org/algorithms/graph/shortest-path.html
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
