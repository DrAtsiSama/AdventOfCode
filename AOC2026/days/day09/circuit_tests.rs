use super::*;

const EXAMPLE: &str = include_str!("example.txt");
const SMALL: &str = include_str!("example_small.txt");
const LARGE: &str = include_str!("example_large.txt");
const PERSONAL: &str = include_str!("input.txt");

const EXPECTED_EXAMPLE: &str = "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ";

const EXPECTED_LARGE: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J";

fn make_circuit(input: &str) -> Circuit {
    Circuit::from_board(&parse_input(input).unwrap()).unwrap()
}

fn validate_solution(input: &str, result: &Board) {
    let original = parse_input(input).unwrap();

    assert_eq!(original.len(), result.len());

    for (before, after) in original.iter().zip(result) {
        assert_eq!(before.len(), after.len());

        for (&old, &new) in before.iter().zip(after) {
            if old != b'.' {
                assert_eq!(old, new);
            } else {
                assert!(trace_mask(new).is_some());
            }
        }
    }

    let circuit = Circuit::from_board(result).unwrap();

    assert_eq!(circuit.unresolved_edges(), 0);
    assert_eq!(circuit.to_board().unwrap(), *result);
}

// ============================================================
// 01-08 : Union-Find
// ============================================================

#[test]
fn p2_v1_01_initial_roots() {
    let mut uf = UnionFind::new(8);

    for node in 0..8 {
        assert_eq!(uf.find(node), node);
    }
}

#[test]
fn p2_v1_02_initial_sizes() {
    let mut uf = UnionFind::new(4);

    for node in 0..4 {
        assert_eq!(uf.component_size(node), 1);
    }
}

#[test]
fn p2_v1_03_union() {
    let mut uf = UnionFind::new(4);

    assert!(uf.union(0, 1));
    assert_eq!(uf.find(0), uf.find(1));
}

#[test]
fn p2_v1_04_repeated_union() {
    let mut uf = UnionFind::new(2);

    assert!(uf.union(0, 1));
    assert!(!uf.union(0, 1));
}

#[test]
fn p2_v1_05_self_union() {
    let mut uf = UnionFind::new(1);

    assert!(!uf.union(0, 0));
}

#[test]
fn p2_v1_06_component_size() {
    let mut uf = UnionFind::new(4);

    uf.union(0, 1);
    uf.union(1, 2);

    assert_eq!(uf.component_size(0), 3);
    assert_eq!(uf.component_size(3), 1);
}

#[test]
fn p2_v1_07_merge_components() {
    let mut uf = UnionFind::new(4);

    uf.union(0, 1);
    uf.union(2, 3);
    uf.union(1, 3);

    assert_eq!(uf.component_size(0), 4);
}

#[test]
fn p2_v1_08_large_component() {
    let mut uf = UnionFind::new(1000);

    for node in 1..1000 {
        assert!(uf.union(node - 1, node));
    }

    assert_eq!(uf.component_size(999), 1000);
}

// ============================================================
// 09-18 : Construction du circuit
// ============================================================

#[test]
fn p2_v1_09_dimensions() {
    let circuit = make_circuit(EXAMPLE);

    assert_eq!(circuit.width, 6);
    assert_eq!(circuit.height, 6);
}

#[test]
fn p2_v1_10_active_count() {
    assert_eq!(make_circuit(EXAMPLE).total, 34);
}

#[test]
fn p2_v1_11_personal_count() {
    assert_eq!(make_circuit(PERSONAL).total, 19000);
}

#[test]
fn p2_v1_12_neighbors() {
    let circuit = make_circuit("...\n...\n...");

    assert_eq!(circuit.neighbor(4, 0), Some(1));
    assert_eq!(circuit.neighbor(4, 1), Some(5));
    assert_eq!(circuit.neighbor(4, 2), Some(7));
    assert_eq!(circuit.neighbor(4, 3), Some(3));
}

#[test]
fn p2_v1_13_boundary() {
    let circuit = make_circuit("..\n..");

    assert_eq!(circuit.edges[0][0], CLOSED);
    assert_eq!(circuit.edges[0][3], CLOSED);
}

#[test]
fn p2_v1_14_obstruction() {
    let circuit = make_circuit(".#\n..");

    assert_eq!(circuit.edges[0][1], CLOSED);
    assert_eq!(circuit.edges[1], [CLOSED; 4]);
}

#[test]
fn p2_v1_15_known_shape() {
    let circuit = make_circuit("F.\n..");

    assert_eq!(circuit.edges[0], [CLOSED, OPEN, OPEN, CLOSED]);
}

#[test]
fn p2_v1_16_reciprocal_edges() {
    let circuit = make_circuit("F.\n..");

    assert_eq!(circuit.edges[1][3], OPEN);
    assert_eq!(circuit.edges[2][0], OPEN);
}

#[test]
fn p2_v1_17_all_obstructions() {
    let board = parse_input("##\n##").unwrap();

    assert!(Circuit::from_board(&board).is_err());
}

#[test]
fn p2_v1_18_invalid_known_shape() {
    let board = parse_input("J.\n..").unwrap();

    assert!(Circuit::from_board(&board).is_err());
}

// ============================================================
// 19-28 : Propagation
// ============================================================

#[test]
fn p2_v1_19_set_edge_open() {
    let mut circuit = make_circuit("..\n..");

    assert!(circuit.set_edge(0, 1, OPEN).unwrap());
    assert_eq!(circuit.edges[1][3], OPEN);
}

#[test]
fn p2_v1_20_set_edge_closed() {
    let mut circuit = make_circuit("..\n..");

    assert!(circuit.set_edge(0, 1, CLOSED).unwrap());
    assert_eq!(circuit.edges[1][3], CLOSED);
}

#[test]
fn p2_v1_21_set_edge_unchanged() {
    let mut circuit = make_circuit("..\n..");

    circuit.set_edge(0, 1, OPEN).unwrap();

    assert!(!circuit.set_edge(0, 1, OPEN).unwrap());
}

#[test]
fn p2_v1_22_set_edge_conflict() {
    let mut circuit = make_circuit("..\n..");

    circuit.set_edge(0, 1, OPEN).unwrap();

    assert!(circuit.set_edge(0, 1, CLOSED).is_err());
}

#[test]
fn p2_v1_23_force_corner() {
    let mut circuit = make_circuit("..\n..");

    circuit.propagate_degrees().unwrap();

    assert_eq!(circuit.edges[0][1], OPEN);
    assert_eq!(circuit.edges[0][2], OPEN);
}

#[test]
fn p2_v1_24_two_open_connections() {
    let mut circuit = make_circuit("....\n....\n....\n....");

    // Case interieure : x = 1, y = 1.
    let node = 5;

    circuit.set_edge(node, 0, OPEN).unwrap();
    circuit.set_edge(node, 2, OPEN).unwrap();

    circuit.propagate_degrees().unwrap();

    assert_eq!(circuit.edges[node][0], OPEN);
    assert_eq!(circuit.edges[node][1], CLOSED);
    assert_eq!(circuit.edges[node][2], OPEN);
    assert_eq!(circuit.edges[node][3], CLOSED);
}

#[test]
fn p2_v1_25_too_many_connections() {
    let mut circuit = make_circuit("...\n...\n...");

    for direction in [0, 1, 2] {
        circuit.set_edge(4, direction, OPEN).unwrap();
    }

    assert!(circuit.propagate_degrees().is_err());
}

#[test]
fn p2_v1_26_not_enough_connections() {
    let mut circuit = make_circuit(".");

    assert!(circuit.propagate_degrees().is_err());
}

#[test]
fn p2_v1_27_fixed_point() {
    let mut circuit = make_circuit("..\n..");
    let mut stats = Statistics::default();

    circuit.propagate(&mut stats).unwrap();

    assert!(!circuit.propagate_degrees().unwrap());
    assert!(!circuit.prevent_subcycles().unwrap());
}

#[test]
fn p2_v1_28_unresolved_edges() {
    let mut circuit = make_circuit("..\n..");

    assert_eq!(circuit.unresolved_edges(), 4);

    circuit.propagate(&mut Statistics::default()).unwrap();

    assert_eq!(circuit.unresolved_edges(), 0);
}

// ============================================================
// 29-36 : Validite du circuit
// ============================================================

#[test]
fn p2_v1_29_complete_loop() {
    let circuit = make_circuit("F7\nLJ");

    assert!(circuit.to_board().is_ok());
}

#[test]
fn p2_v1_30_disjoint_loops() {
    let circuit = make_circuit("F7#F7\nLJ#LJ");

    assert!(circuit.components().is_err());
}

#[test]
fn p2_v1_31_disconnected_grid() {
    let circuit = make_circuit("..#..\n..#..");

    assert!(circuit.check_possible_connectivity().is_err());
}

#[test]
fn p2_v1_32_possible_connectivity() {
    let circuit = make_circuit("....\n....");

    assert!(circuit.check_possible_connectivity().is_ok());
}

#[test]
fn p2_v1_33_prevent_small_cycle() {
    let mut circuit = make_circuit("....\n....");

    circuit.set_edge(0, 1, OPEN).unwrap();
    circuit.set_edge(1, 2, OPEN).unwrap();
    circuit.set_edge(5, 3, OPEN).unwrap();

    circuit.prevent_subcycles().unwrap();

    assert_eq!(circuit.edges[0][2], CLOSED);
}

#[test]
fn p2_v1_34_allow_final_cycle() {
    let mut circuit = make_circuit("..\n..");

    circuit.set_edge(0, 1, OPEN).unwrap();
    circuit.set_edge(1, 2, OPEN).unwrap();
    circuit.set_edge(3, 3, OPEN).unwrap();

    circuit.prevent_subcycles().unwrap();

    assert_eq!(circuit.edges[0][2], UNKNOWN);
}

#[test]
fn p2_v1_35_incomplete_board() {
    let circuit = make_circuit("..\n..");

    assert!(circuit.to_board().is_err());
}

#[test]
fn p2_v1_36_complete_component_size() {
    let circuit = make_circuit(SMALL);
    let mut components = circuit.components().unwrap();

    assert_eq!(components.component_size(0), 8);
}

// ============================================================
// 37-50 : Resolution complete
// ============================================================

#[test]
fn p2_v1_37_example_cost() {
    assert_eq!(solve(EXAMPLE).unwrap(), 662985);
}

#[test]
fn p2_v1_38_large_cost() {
    assert_eq!(solve(LARGE).unwrap(), 2663193);
}

#[test]
fn p2_v1_39_small_cost() {
    assert_eq!(solve(SMALL).unwrap(), 50104);
}

#[test]
fn p2_v1_40_example_board() {
    let (board, _) = solve_with_stats(EXAMPLE).unwrap();

    assert_eq!(board, parse_input(EXPECTED_EXAMPLE).unwrap());
}

#[test]
fn p2_v1_41_large_board() {
    let (board, _) = solve_with_stats(LARGE).unwrap();

    assert_eq!(board, parse_input(EXPECTED_LARGE).unwrap());
}

#[test]
fn p2_v1_42_example_validity() {
    let (board, _) = solve_with_stats(EXAMPLE).unwrap();

    validate_solution(EXAMPLE, &board);
}

#[test]
fn p2_v1_43_large_validity() {
    let (board, _) = solve_with_stats(LARGE).unwrap();

    validate_solution(LARGE, &board);
}

#[test]
fn p2_v1_44_two_by_two() {
    let (board, _) = solve_with_stats("..\n..").unwrap();

    assert_eq!(board, parse_input("F7\nLJ").unwrap());
}

#[test]
fn p2_v1_45_rectangular_loop() {
    let (board, _) = solve_with_stats("....\n....").unwrap();

    assert_eq!(board, parse_input("F--7\nL--J").unwrap());
}

#[test]
fn p2_v1_46_impossible_single_tile() {
    assert!(solve(".").is_err());
}

#[test]
fn p2_v1_47_impossible_odd_grid() {
    assert!(solve("...\n...\n...").is_err());
}

#[test]
fn p2_v1_48_invalid_input() {
    assert!(solve("X").is_err());
    assert!(solve("").is_err());
}

#[test]
fn p2_v1_49_disconnected_input() {
    assert!(solve("..#..\n..#..").is_err());
}

#[test]
fn p2_v1_50_already_repaired() {
    let (board, stats) = solve_with_stats(SMALL).unwrap();

    validate_solution(SMALL, &board);

    assert_eq!(stats.branches, 0);
    assert_eq!(stats.backtracks, 0);
}

// Diagnostic personnel : execute manuellement avant les benchmarks.
#[test]
#[ignore]
fn diagnostic_personal_circuit() {
    let start = std::time::Instant::now();

    let (board, stats) = solve_with_stats(PERSONAL).unwrap();

    let elapsed = start.elapsed();

    validate_solution(PERSONAL, &board);

    println!("Resultat : {}", print_time(&board));
    println!("Parcours : {}", stats.passes);
    println!("Branches : {}", stats.branches);
    println!("Retours arriere : {}", stats.backtracks);
    println!("Profondeur maximale : {}", stats.max_depth);
    println!("Temps : {elapsed:?}");
    println!("Circuit complet valide.");
}

// Regression personnelle : resolution complete sans backtracking.
#[test]
fn p2_v1_51_personal_solution() {
    let (board, stats) = solve_with_stats(PERSONAL).unwrap();

    validate_solution(PERSONAL, &board);

    assert_eq!(print_time(&board), 8_651_487_363_u64);

    assert_eq!(stats.branches, 0);
    assert_eq!(stats.backtracks, 0);
    assert_eq!(stats.max_depth, 0);
}
