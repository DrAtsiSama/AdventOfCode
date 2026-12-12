use super::graph::{Graph, Side};
use super::*;

const EXAMPLE: &str = include_str!("example.txt");
const PERSONAL: &str = include_str!("input.txt");

macro_rules! depth_test {
    ($name:ident, $input:expr, $depth:expr, $expected:expr) => {
        #[test]
        fn $name() {
            assert_eq!(recursive::solve($input, $depth).unwrap(), $expected);
        }
    };
}

// Comparaison avec les resultats du prototype Python.
depth_test!(example_depth_0, EXAMPLE, 0, 40);
depth_test!(example_depth_1, EXAMPLE, 1, 222);
depth_test!(example_depth_2, EXAMPLE, 2, 1168);
depth_test!(example_depth_3, EXAMPLE, 3, 6006);
depth_test!(example_depth_4, EXAMPLE, 4, 30520);
depth_test!(example_depth_5, EXAMPLE, 5, 154062);
depth_test!(example_depth_6, EXAMPLE, 6, 774688);
depth_test!(example_depth_7, EXAMPLE, 7, 3886566);
depth_test!(example_depth_8, EXAMPLE, 8, 19472200);

depth_test!(personal_depth_0, PERSONAL, 0, 1294);
depth_test!(personal_depth_1, PERSONAL, 1, 40770);
depth_test!(personal_depth_2, PERSONAL, 2, 1246900);
depth_test!(personal_depth_3, PERSONAL, 3, 38099454);
depth_test!(personal_depth_4, PERSONAL, 4, 1164316338);
depth_test!(personal_depth_5, PERSONAL, 5, 35575001850);
depth_test!(personal_depth_6, PERSONAL, 6, 1086935277380);
depth_test!(personal_depth_7, PERSONAL, 7, 33209253830054);
depth_test!(personal_depth_8, PERSONAL, 8, 1014643972861384);

#[test]
fn public_example_part1() {
    assert_eq!(part1(EXAMPLE).unwrap(), "19472200");
}

#[test]
fn public_personal_part1() {
    assert_eq!(part1(PERSONAL).unwrap(), "1014643972861384");
}

#[test]
fn narrative_part2() {
    assert_eq!(
        part2("").unwrap(),
        "Livraison des fournitures - Joyeux Noel !"
    );
}

#[test]
fn parse_example() {
    let rooms = parser::parse(EXAMPLE).unwrap();

    assert_eq!(rooms.len(), 4);
    assert_eq!(rooms[&'T'].recursive.len(), 5);
}

#[test]
fn parse_personal() {
    let rooms = parser::parse(PERSONAL).unwrap();

    assert_eq!(rooms.len(), 36);
    assert_eq!(rooms[&'T'].recursive.len(), 19);
}

#[test]
fn parse_empty() {
    assert!(parser::parse("").is_err());
}

#[test]
fn parse_missing_root() {
    assert!(parser::parse("Room \"A\":\nA\n.").is_err());
}

#[test]
fn parse_unknown_room() {
    assert!(parser::parse("Room \"T\":\nA\n.").is_err());
}

#[test]
fn parse_duplicate_room() {
    assert!(parser::parse("Room \"T\":\nT\n.\nRoom \"T\":\nT\n.").is_err());
}

#[test]
fn parse_invalid_dimensions() {
    assert!(parser::parse("Room \"T\":\nTT\n.").is_err());
}

#[test]
fn weighted_chain() {
    let mut graph = Graph::default();

    let a = graph.add_node();
    let b = graph.add_node();
    let c = graph.add_node();

    graph.ports.insert((Side::West, 0), a);
    graph.ports.insert((Side::East, 0), c);

    graph.add_edge(a, b, 7);
    graph.add_edge(b, c, 11);

    graph.compress().unwrap();

    assert_eq!(graph.edges.len(), 2);
    assert_eq!(graph.shortest_crossing().unwrap(), Some(18));
}

#[test]
fn remove_dead_end() {
    let mut graph = Graph::default();

    let a = graph.add_node();
    let b = graph.add_node();
    let c = graph.add_node();

    graph.ports.insert((Side::West, 0), a);
    graph.ports.insert((Side::East, 0), b);

    graph.add_edge(a, b, 5);
    graph.add_edge(a, c, 100);

    graph.compress().unwrap();

    assert_eq!(graph.edges.len(), 2);
    assert_eq!(graph.shortest_crossing().unwrap(), Some(5));
}

#[test]
fn disconnected_ports() {
    let mut graph = Graph::default();

    let a = graph.add_node();
    let b = graph.add_node();

    graph.ports.insert((Side::West, 0), a);
    graph.ports.insert((Side::East, 0), b);

    graph.compress().unwrap();

    assert!(graph.edges.is_empty());
    assert_eq!(graph.shortest_crossing().unwrap(), None);
}

#[test]
fn shortest_parallel_path() {
    let mut graph = Graph::default();

    let a = graph.add_node();
    let b = graph.add_node();
    let c = graph.add_node();

    graph.ports.insert((Side::West, 0), a);
    graph.ports.insert((Side::East, 0), c);

    graph.add_edge(a, c, 20);
    graph.add_edge(a, b, 3);
    graph.add_edge(b, c, 4);

    graph.compress().unwrap();

    assert_eq!(graph.shortest_crossing().unwrap(), Some(7));
}

#[test]
fn multiple_starting_ports() {
    let mut graph = Graph::default();

    let a = graph.add_node();
    let b = graph.add_node();
    let c = graph.add_node();

    graph.ports.insert((Side::West, 0), a);
    graph.ports.insert((Side::West, 1), b);
    graph.ports.insert((Side::East, 0), c);

    graph.add_edge(a, c, 20);
    graph.add_edge(b, c, 4);

    graph.compress().unwrap();

    assert_eq!(graph.shortest_crossing().unwrap(), Some(4));
}

#[test]
fn mundane_example_root() {
    let rooms = parser::parse(EXAMPLE).unwrap();
    let graph = recursive::mundane_graph(&rooms[&'T'].mundane).unwrap();

    assert_eq!(graph.shortest_crossing().unwrap(), Some(6));
}

#[test]
fn mundane_personal_root() {
    let rooms = parser::parse(PERSONAL).unwrap();
    let graph = recursive::mundane_graph(&rooms[&'T'].mundane).unwrap();

    assert_eq!(graph.shortest_crossing().unwrap(), Some(30));
}

// Construction physique independante pour les petites profondeurs.
fn brute_force(input: &str, expansions: usize) -> Option<usize> {
    use std::collections::VecDeque;

    let rooms = parser::parse(input).unwrap();
    let mut grid = rooms[&'T'].recursive.clone();

    for _ in 0..expansions {
        let mut next = Vec::new();

        for row in &grid {
            for (y, _) in rooms[&row[0]].recursive.iter().enumerate() {
                let mut expanded: Vec<char> = Vec::new();

                for name in row {
                    expanded.extend_from_slice(&rooms[name].recursive[y]);
                }

                next.push(expanded);
            }
        }

        grid = next;
    }

    let mut physical = Vec::new();

    for row in &grid {
        for (y, _) in rooms[&row[0]].mundane.iter().enumerate() {
            let mut expanded: Vec<char> = Vec::new();

            for name in row {
                expanded.extend_from_slice(&rooms[name].mundane[y]);
            }

            physical.push(expanded);
        }
    }

    let height = physical.len();
    let width = physical[0].len();

    let mut distances = vec![vec![usize::MAX; width]; height];
    let mut queue = VecDeque::new();

    for y in 0..height {
        if physical[y][0] == '.' {
            distances[y][0] = 0;
            queue.push_back((0, y));
        }
    }

    while let Some((x, y)) = queue.pop_front() {
        let distance = distances[y][x];

        if x + 1 == width {
            return Some(distance);
        }

        for (dx, dy) in [(-1_isize, 0_isize), (1, 0), (0, -1), (0, 1)] {
            let Some(nx) = x.checked_add_signed(dx) else {
                continue;
            };

            let Some(ny) = y.checked_add_signed(dy) else {
                continue;
            };

            if nx < width
                && ny < height
                && physical[ny][nx] == '.'
                && distances[ny][nx] == usize::MAX
            {
                distances[ny][nx] = distance + 1;
                queue.push_back((nx, ny));
            }
        }
    }

    None
}

#[test]
fn compare_brute_example_depth_0() {
    assert_eq!(brute_force(EXAMPLE, 0), Some(40));
}

#[test]
fn compare_brute_example_depth_1() {
    assert_eq!(brute_force(EXAMPLE, 1), Some(222));
}

#[test]
fn compare_brute_example_depth_2() {
    assert_eq!(brute_force(EXAMPLE, 2), Some(1168));
}

#[test]
fn compare_brute_personal_depth_0() {
    assert_eq!(brute_force(PERSONAL, 0), Some(1294));
}
