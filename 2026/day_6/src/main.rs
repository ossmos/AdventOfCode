// TODO: I could also model this using Vec since I know that this is square and how many vertices
// exist
use std::collections::{HashMap, HashSet, VecDeque};

struct Graph {
    edges: HashMap<u32, HashSet<u32>>,
}

impl TryFrom<&str> for Graph {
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

fn get_vertex_distances(start: u32, graph: &Graph) -> Result<HashMap<u32, u32>, &'static str> {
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

fn get_center(graph: &Graph) -> Result<Option<u32>, &'static str> {
    let corners: Vec<u32> = graph
        .edges
        .iter()
        .filter(|(_k, v)| v.len() == 2)
        .map(|(k, _v)| *k)
        .collect();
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

fn read_input(filepath: &str) -> Result<Graph, &'static str> {
    Graph::try_from(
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
}

#[cfg(test)]
mod test {
    use super::{get_center, get_vertex_distances, Graph};
    use std::collections::HashSet;

    #[test]
    fn construct_valid_graph() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        let g = Graph::try_from(input).expect("Invalid graph input");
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
        let g = Graph::try_from(input).expect("Invalid graph input");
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
        let g = Graph::try_from(input).expect("Invalid graph input");
        assert_eq!(get_center(&g).expect("No center found"), Some(6));
    }
}
