// TODO: I could also model this using Vec since I know that this is square and how many vertices
// exist
use std::collections::{HashMap, HashSet, VecDeque};

struct GridGraph {
    edges: HashMap<u32, HashSet<u32>>,
}

#[derive(Debug)]
struct Orientation {
    swap: bool,
    negate_x: bool,
    negate_y: bool,
}

impl Orientation {
    pub fn transform(&self, c: &Coordinate) -> Coordinate {
        // TODO: refactor to apply each option one after another (reduces it to 3 cases)
        match self {
            Orientation {
                swap: true,
                negate_x: true,
                negate_y: true,
            } => Coordinate { x: -c.y, y: -c.x },
            Orientation {
                swap: true,
                negate_x: true,
                negate_y: false,
            } => Coordinate { x: -c.y, y: c.x },
            Orientation {
                swap: true,
                negate_x: false,
                negate_y: false,
            } => Coordinate { x: c.y, y: c.x },
            Orientation {
                swap: true,
                negate_x: false,
                negate_y: true,
            } => Coordinate { x: c.y, y: -c.x },
            Orientation {
                swap: false,
                negate_x: true,
                negate_y: true,
            } => Coordinate { x: -c.x, y: -c.y },
            Orientation {
                swap: false,
                negate_x: false,
                negate_y: true,
            } => Coordinate { x: c.x, y: -c.y },
            Orientation {
                swap: false,
                negate_x: true,
                negate_y: false,
            } => Coordinate { x: -c.x, y: c.y },
            Orientation {
                swap: false,
                negate_x: false,
                negate_y: false,
            } => Coordinate { x: c.x, y: c.y },
        }
    }
}

#[derive(Debug, Eq, PartialEq, Clone)]
struct Coordinate {
    x: i32,
    y: i32,
}

impl GridGraph {
    fn side_length(&self) -> u32 {
        self.edges
            .len()
            .isqrt()
            .try_into()
            .expect("side length is not square")
    }
}

impl TryFrom<&str> for GridGraph {
    type Error = &'static str;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        let mut edges: HashMap<u32, HashSet<u32>> = HashMap::new();
        for line in s.lines() {
            let mut split = line.split("-");
            let vertex = (split.next().ok_or("Unable to get starting vertex")?)
                .parse::<u32>()
                .map_err(|_| "Invalid u32")?;
            let neighbors: HashSet<u32> = (split.next().ok_or("Unable to get neighbors")?)
                .split(",")
                .map(|e| e.parse::<u32>())
                .collect::<Result<_, _>>()
                .map_err(|_| "Unable to parse neighbors")?;
            let entry = edges.entry(vertex).or_default();
            entry.extend(&neighbors);
            for n in neighbors {
                let entry = edges.entry(n).or_default();
                entry.insert(vertex);
            }
        }
        Ok(Self { edges })
    }
}

fn get_vertex_distances(start: u32, graph: &GridGraph) -> Result<HashMap<u32, u32>, &'static str> {
    let mut distances: HashMap<u32, u32> = HashMap::new();
    distances.insert(start, 0);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some((node, i)) = queue.pop_front() {
        // get all nodes in the queue
        for neighbor in graph.edges.get(&node).expect("No entry for vertex") {
            // TODO: refactor to insert and is_none
            if distances.contains_key(neighbor) {
                continue;
            }
            distances.insert(*neighbor, i + 1);
            queue.push_back((*neighbor, i + 1));
        }
        // check if the nodes are already in distances (if yes do nothing)
        // collect all the remaining neighbors in the distances (i + 1) and put them back in the queue
        // put the neighbors in the queue
    }
    Ok(distances)
}

fn get_corners(graph: &GridGraph) -> Vec<u32> {
    graph
        .edges
        .iter()
        .filter(|(_k, v)| v.len() == 2)
        .map(|(k, _v)| *k)
        .collect()
}

fn get_center(graph: &GridGraph) -> Result<Option<u32>, &'static str> {
    let corners = get_corners(graph);
    let distances: Vec<HashMap<u32, u32>> = corners
        .into_iter()
        .map(|c| get_vertex_distances(c, graph))
        .collect::<Result<_, _>>()?;
    Ok(graph
        .edges
        .keys()
        .find(|k| {
            distances
                .iter()
                .map(|d| *d.get(k).expect("Key not found"))
                .collect::<HashSet<u32>>()
                .len()
                == 1
        })
        .copied())
}

fn get_adjacent_corners(graph: &GridGraph, corner: u32) -> Vec<u32> {
    let corners = get_corners(graph);
    let side_length = graph.side_length();
    let distance_map = get_vertex_distances(corner, graph).unwrap();
    distance_map
        .into_iter()
        .filter(|(k, v)| corners.contains(k) && *v == side_length - 1)
        .map(|(k, _)| k)
        .collect()
}

fn get_vertex_coordinates(
    origin: u32,
    adjacent: u32,
    graph: &GridGraph,
) -> Result<HashMap<u32, Coordinate>, &'static str> {
    let corners = get_corners(graph); // TODO: this should return an Option or Result
    if !corners.contains(&origin) {
        return Err("Invalid origin");
    }
    let side_length = graph.side_length();
    let adjacent_corners = get_adjacent_corners(graph, origin);
    if !adjacent_corners.contains(&adjacent) {
        return Err("Adjacent corner is not a valid adjacent corner");
    }
    // origin (0, 0)
    // adjacent (n - 1, 0)
    let origin_distances = get_vertex_distances(origin, graph)?;
    let adjacent_distances = get_vertex_distances(adjacent, graph)?;
    let coordinates: HashMap<u32, Coordinate> = graph
        .edges
        .keys()
        .map(|vertex| {
            let d_a = origin_distances.get(vertex).unwrap();
            let d_b = adjacent_distances.get(vertex).unwrap();
            let gx = ((side_length - 1) + d_a - d_b) / 2;
            let gy = d_a - gx;
            (
                *vertex,
                Coordinate {
                    x: gx as i32,
                    y: gy as i32,
                },
            )
        })
        .collect();
    Ok(coordinates)
}

fn get_transform(
    coordinates: &HashMap<u32, Coordinate>,
    a: (u32, Coordinate),
    b: (u32, Coordinate),
    c: (u32, Coordinate),
) -> Option<(i32, i32, Orientation)> {
    for swap in [true, false] {
        for negate_x in [true, false] {
            for negate_y in [true, false] {
                let orientation = Orientation {
                    swap,
                    negate_x,
                    negate_y,
                };
                // TODO: Implement these operations as traits (much cleaner)
                let (a_i, a_c) = a.clone();
                let a_my_frame = coordinates.get(&a_i).expect("Unable to find vertex");
                let oriented_a = orientation.transform(a_my_frame);
                let shift_x = a_c.x - oriented_a.x;
                let shift_y = a_c.y - oriented_a.y;
                let shifted_a_c = Coordinate {
                    x: oriented_a.x + shift_x,
                    y: oriented_a.y + shift_y,
                };
                if a_c != shifted_a_c {
                    continue;
                }
                let (b_i, b_c) = b.clone();
                let b_my_frame = coordinates.get(&b_i).expect("Unable to find vertex");
                let oriented_b = orientation.transform(b_my_frame);
                let shifted_b_c = Coordinate {
                    x: oriented_b.x + shift_x,
                    y: oriented_b.y + shift_y,
                };
                if b_c != shifted_b_c {
                    continue;
                }
                let (c_i, c_c) = c.clone();
                let c_my_frame = coordinates.get(&c_i).expect("Unable to find vertex");
                let oriented_c = orientation.transform(c_my_frame);
                let shifted_c_c = Coordinate {
                    x: oriented_c.x + shift_x,
                    y: oriented_c.y + shift_y,
                };
                if c_c != shifted_c_c {
                    continue;
                }
                return Some((shift_x, shift_y, orientation));
            }
        }
    }
    None
}

fn read_input(filepath: &str) -> Result<GridGraph, &'static str> {
    GridGraph::try_from(
        std::fs::read_to_string(filepath)
            .map_err(|_| "Error opening file")?
            .as_str(),
    )
}

fn main() {
    let g = read_input("input.txt").expect("Invalid Graph input file");
    let center = get_center(&g)
        .expect("Error calculating center")
        .expect("No center found");
    println!("Center: {}", center);
    println!("Distance");

    let corners = get_corners(&g);
    let origin: u32 = *corners.first().expect("Unable to get first corner");
    let adjacent = *get_adjacent_corners(&g, origin)
        .first()
        .expect("Unable to get adjacent corner");
    let coordinates =
        get_vertex_coordinates(origin, adjacent, &g).expect("Error computing vertex coordinates");
    let a = (1, Coordinate { x: 47, y: 30 });
    let b = (2, Coordinate { x: 29, y: 59 });
    let c = (3, Coordinate { x: 56, y: 35 });
    let (shift_x, shift_y, orientation) =
        get_transform(&coordinates, a, b, c).expect("Unable to compute transform");
    let oriented = orientation.transform(
        coordinates
            .get(&2026)
            .expect("Unable to find vertex coordinate"),
    );
    let shifted = Coordinate {
        x: oriented.x + shift_x,
        y: oriented.y + shift_y,
    };
    println!("Coordinate: {:?}", shifted);
}

#[cfg(test)]
mod test {
    use super::{
        get_adjacent_corners, get_center, get_transform, get_vertex_coordinates,
        get_vertex_distances, Coordinate, GridGraph, Orientation,
    };
    use std::collections::HashSet;

    #[test]
    fn construct_valid_graph() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        let g = GridGraph::try_from(input).expect("Invalid graph input");
        let nodes: Vec<u32> = (1..=9).collect();
        let edges: Vec<HashSet<u32>> = vec![
            HashSet::from([3, 4, 6]),
            HashSet::from([5, 9]),
            HashSet::from([1, 8]),
            HashSet::from([1, 9]),
            HashSet::from([2, 6, 7]),
            HashSet::from([1, 5, 8, 9]),
            HashSet::from([5, 8]),
            HashSet::from([3, 6, 7]),
            HashSet::from([2, 4, 6]),
        ]
        .into_iter()
        .collect();
        for (node, neighbors) in nodes.into_iter().zip(edges) {
            assert_eq!(
                g.edges
                    .get(&node)
                    .unwrap_or_else(|| panic!("Missing vertex {}", node)),
                &neighbors
            );
        }
    }

    #[test]
    fn test_distances() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        let g = GridGraph::try_from(input).expect("Invalid graph input");
        let distances = get_vertex_distances(1, &g).expect("Unable to calculate distance");
        assert_eq!(*distances.get(&1).expect("Missing vertex key"), 0u32);
        assert_eq!(*distances.get(&2).expect("Missing vertex key"), 3u32);
        assert_eq!(*distances.get(&3).expect("Missing vertex key"), 1u32);
        assert_eq!(*distances.get(&4).expect("Missing vertex key"), 1u32);
        assert_eq!(*distances.get(&5).expect("Missing vertex key"), 2u32);
        assert_eq!(*distances.get(&6).expect("Missing vertex key"), 1u32);
        assert_eq!(*distances.get(&7).expect("Missing vertex key"), 3u32);
        assert_eq!(*distances.get(&8).expect("Missing vertex key"), 2u32);
        assert_eq!(*distances.get(&9).expect("Missing vertex key"), 2u32);
    }

    #[test]
    fn test_get_center() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        let g = GridGraph::try_from(input).expect("Invalid graph input");
        assert_eq!(get_center(&g).expect("No center found"), Some(6));
    }

    #[test]
    fn test_get_side_length() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        let g = GridGraph::try_from(input).expect("Invalid graph input");
        assert_eq!(g.side_length(), 3);
    }

    #[test]
    fn test_get_adjacent_corners() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        let g = GridGraph::try_from(input).expect("Invalid graph input");
        let adjacent_corners = get_adjacent_corners(&g, 4);
        assert_eq!(adjacent_corners.len(), 2);
        assert!(adjacent_corners.iter().all(|c| [2, 3].contains(c)));
    }

    #[test]
    fn test_get_coordinates() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        let g = GridGraph::try_from(input).expect("Invalid graph input");
        let coordinates =
            get_vertex_coordinates(3, 7, &g).expect("Error computing vertex coordinates");
        assert_eq!(
            coordinates.get(&3).expect("Missing coordinate"),
            &Coordinate { x: 0, y: 0 }
        );
        assert_eq!(
            coordinates.get(&7).expect("Missing coordinate"),
            &Coordinate { x: 2, y: 0 }
        );
        assert_eq!(
            coordinates.get(&6).expect("Missing coordinate"),
            &Coordinate { x: 1, y: 1 }
        );
        assert_eq!(
            coordinates.get(&9).expect("Missing coordinate"),
            &Coordinate { x: 1, y: 2 }
        );
    }

    #[test]
    fn test_orientation_transform() {
        let c = Coordinate { x: 1, y: 2 };
        let orientation = Orientation {
            swap: true,
            negate_x: true,
            negate_y: true,
        };
        let transformed = orientation.transform(&c);
        assert_eq!(transformed.x, -2);
        assert_eq!(transformed.y, -1);
    }

    #[test]
    fn test_get_transform() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        let g = GridGraph::try_from(input).expect("Invalid graph input");
        let coordinates =
            get_vertex_coordinates(3, 7, &g).expect("Error computing vertex coordinates");
        let a = (1, Coordinate { x: 11, y: 20 });
        let b = (2, Coordinate { x: 10, y: 22 });
        let c = (3, Coordinate { x: 12, y: 20 });
        let (shift_x, shift_y, orientation) =
            get_transform(&coordinates, a, b, c).expect("Unable to compute transform");
        let oriented_7 = orientation.transform(
            coordinates
                .get(&7)
                .expect("Unable to find vertex coordinate"),
        );
        let shifted_7 = Coordinate {
            x: oriented_7.x + shift_x,
            y: oriented_7.y + shift_y,
        };
        assert_eq!(shifted_7, Coordinate { x: 12, y: 22 });
    }
}
