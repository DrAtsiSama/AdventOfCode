use super::*;

const EXAMPLE: &str = include_str!("example.txt");
const PERSONAL: &str = include_str!("input.txt");

// ============================================
// Outils de generation
// ============================================

/// Genere une grille carree avec des identifiants
/// consecutifs, en enregistrant chaque arete une fois.
fn generate_grid(side: u32) -> String {
    let mut lines = Vec::new();

    for row in 0..side {
        for col in 0..side {
            let id = row * side + col + 1;
            let mut neighbors = Vec::new();

            if col + 1 < side {
                neighbors.push((id + 1).to_string());
            }

            if row + 1 < side {
                neighbors.push((id + side).to_string());
            }

            if !neighbors.is_empty() {
                lines.push(format!("{id}-{}", neighbors.join(",")));
            }
        }
    }

    lines.join("\n")
}

fn edge_count(graph: &Graph) -> usize {
    graph.values().map(HashSet::len).sum::<usize>() / 2
}

// ============================================
// Identifiants
// ============================================

#[test]
fn parse_id_valid() {
    assert_eq!(parse_id("2026"), Ok(2026));
}

#[test]
fn parse_id_whitespace() {
    assert_eq!(parse_id(" 42 "), Ok(42));
}

#[test]
fn parse_id_empty() {
    assert!(parse_id("").is_err());
}

#[test]
fn parse_id_invalid() {
    assert!(parse_id("abc").is_err());
    assert!(parse_id("-1").is_err());
    assert!(parse_id("+1").is_err());
}

#[test]
fn parse_id_overflow() {
    assert!(parse_id("4294967296").is_err());
}

// ============================================
// Construction du graphe
// ============================================

#[test]
fn graph_single_edge() {
    let graph = parse_graph("1-2").unwrap();

    assert_eq!(graph.len(), 2);
    assert_eq!(edge_count(&graph), 1);
}

#[test]
fn graph_bidirectional() {
    let graph = parse_graph("1-2").unwrap();

    assert!(graph[&1].contains(&2));
    assert!(graph[&2].contains(&1));
}

#[test]
fn graph_multiple_neighbors() {
    let graph = parse_graph("1-2,3,4").unwrap();

    assert_eq!(graph[&1].len(), 3);
    assert_eq!(graph.len(), 4);
}

#[test]
fn graph_duplicate_edges() {
    let graph = parse_graph("1-2,2\n2-1\n1-2").unwrap();

    assert_eq!(edge_count(&graph), 1);
}

#[test]
fn graph_whitespace() {
    let graph = parse_graph("\n 1 - 2, 3 \n\n").unwrap();

    assert_eq!(graph.len(), 3);
    assert_eq!(edge_count(&graph), 2);
}

#[test]
fn graph_empty() {
    assert!(parse_graph("").is_err());
}

#[test]
fn graph_missing_separator() {
    assert!(parse_graph("123").is_err());
}

#[test]
fn graph_missing_target() {
    assert!(parse_graph("1-").is_err());
    assert!(parse_graph("1-2,").is_err());
}

#[test]
fn graph_self_loop() {
    assert!(parse_graph("1-1").is_err());
}

#[test]
fn graph_example_structure() {
    let graph = parse_graph(EXAMPLE).unwrap();

    assert_eq!(graph.len(), 9);
    assert_eq!(edge_count(&graph), 12);
}

#[test]
fn graph_personal_structure() {
    let graph = parse_graph(PERSONAL).unwrap();

    assert_eq!(graph.len(), 1681);
    assert_eq!(edge_count(&graph), 3280);
}

// ============================================
// Dimensions et coins
// ============================================

#[test]
fn grid_side_valid() {
    assert_eq!(grid_side(9), Ok(3));
    assert_eq!(grid_side(25), Ok(5));
    assert_eq!(grid_side(1681), Ok(41));
}

#[test]
fn grid_side_non_square() {
    assert!(grid_side(10).is_err());
}

#[test]
fn grid_side_even() {
    assert!(grid_side(16).is_err());
}

#[test]
fn grid_side_too_small() {
    assert!(grid_side(0).is_err());
    assert!(grid_side(1).is_err());
}

#[test]
fn corners_example() {
    let graph = parse_graph(EXAMPLE).unwrap();

    assert_eq!(find_corners(&graph).unwrap(), vec![2, 3, 4, 7]);
}

#[test]
fn corners_personal() {
    let graph = parse_graph(PERSONAL).unwrap();

    assert_eq!(find_corners(&graph).unwrap(), vec![175, 444, 1258, 1574]);
}

#[test]
fn corners_invalid_degree() {
    let graph = parse_graph("1-2").unwrap();

    assert!(find_corners(&graph).is_err());
}

// ============================================
// Parcours en largeur
// ============================================

#[test]
fn bfs_example_distances() {
    let graph = parse_graph(EXAMPLE).unwrap();
    let distances = bfs_distances(&graph, 4).unwrap();

    assert_eq!(distances.len(), 9);
    assert_eq!(distances[&4], 0);
    assert_eq!(distances[&6], 2);
    assert_eq!(distances[&7], 4);
}

#[test]
fn bfs_unknown_start() {
    let graph = parse_graph(EXAMPLE).unwrap();

    assert!(bfs_distances(&graph, 999).is_err());
}

#[test]
fn bfs_disconnected_graph() {
    let graph = parse_graph("1-2\n3-4").unwrap();
    let distances = bfs_distances(&graph, 1).unwrap();

    assert_eq!(distances.len(), 2);
    assert!(!distances.contains_key(&3));
}

// ============================================
// Resolution de la partie 1
// ============================================

#[test]
fn v1_official_example() {
    assert_eq!(part1(EXAMPLE), Ok("6".to_string()));
}

#[test]
fn v1_personal_input() {
    assert_eq!(part1(PERSONAL), Ok("1347".to_string()));
}

#[test]
fn v1_generated_grids() {
    for side in [3_u32, 5, 7, 9, 11, 21, 41] {
        let input = generate_grid(side);
        let expected = (side * side).div_ceil(2);

        assert_eq!(
            solve_part1_v1(&input),
            Ok(expected),
            "Grille de taille {side}"
        );
    }
}

#[test]
fn v1_personal_center_distances() {
    let graph = parse_graph(PERSONAL).unwrap();

    for corner in find_corners(&graph).unwrap() {
        let distances = bfs_distances(&graph, corner).unwrap();

        assert_eq!(distances.len(), 1681);
        assert_eq!(distances[&1347], 40);
    }

    assert_eq!(graph[&1347], HashSet::from([79, 392, 1271, 1294]));
}

// ============================================
// Partie 2 - Reconstruction
// ============================================

#[test]
fn adjacent_corners_example() {
    let graph = parse_graph(EXAMPLE).unwrap();
    let (a, b) = find_adjacent_corners(&graph).unwrap();

    assert_eq!(a.len(), 9);
    assert_eq!(b.len(), 9);

    let second = b
        .iter()
        .find(|&(_, &distance)| distance == 0)
        .map(|(&id, _)| id)
        .unwrap();

    assert_eq!(a[&second], 2);
}

#[test]
fn adjacent_corners_personal() {
    let graph = parse_graph(PERSONAL).unwrap();
    let (a, b) = find_adjacent_corners(&graph).unwrap();

    assert_eq!(a[&175], 0);
    assert_eq!(b[&444], 0);
    assert_eq!(a[&444], 40);
    assert_eq!(b[&175], 40);
}

#[test]
fn reconstruct_example_count() {
    let graph = parse_graph(EXAMPLE).unwrap();
    let positions = reconstruct_grid_v1(&graph).unwrap();

    assert_eq!(positions.len(), 9);
}

#[test]
fn reconstruct_example_center() {
    let graph = parse_graph(EXAMPLE).unwrap();
    let positions = reconstruct_grid_v1(&graph).unwrap();

    assert_eq!(positions[&6], (1, 1));
}

#[test]
fn reconstruct_personal_count() {
    let graph = parse_graph(PERSONAL).unwrap();
    let positions = reconstruct_grid_v1(&graph).unwrap();

    assert_eq!(positions.len(), 1681);
}

#[test]
fn reconstruct_personal_center() {
    let graph = parse_graph(PERSONAL).unwrap();
    let positions = reconstruct_grid_v1(&graph).unwrap();

    assert_eq!(positions[&1347], (20, 20));
}

#[test]
fn reconstruct_personal_references() {
    let graph = parse_graph(PERSONAL).unwrap();
    let positions = reconstruct_grid_v1(&graph).unwrap();

    assert_eq!(positions[&1], (36, 13));
    assert_eq!(positions[&2], (7, 31));
    assert_eq!(positions[&3], (31, 4));
}

#[test]
fn reconstruct_personal_target() {
    let graph = parse_graph(PERSONAL).unwrap();
    let positions = reconstruct_grid_v1(&graph).unwrap();

    assert_eq!(positions[&2026], (25, 27));
}

#[test]
fn reconstruct_generated_grids() {
    for side in [3_u32, 5, 7, 11, 21, 41] {
        let graph = parse_graph(&generate_grid(side)).unwrap();

        let positions = reconstruct_grid_v1(&graph).unwrap();

        for row in 0..side {
            for col in 0..side {
                let id = row * side + col + 1;

                assert_eq!(positions[&id], (i64::from(col), i64::from(row)));
            }
        }
    }
}

#[test]
fn reconstruct_unique_positions() {
    let graph = parse_graph(PERSONAL).unwrap();
    let positions = reconstruct_grid_v1(&graph).unwrap();

    let unique: HashSet<Point> = positions.values().copied().collect();

    assert_eq!(unique.len(), 1681);
}

#[test]
fn reconstruct_orthogonal_connections() {
    let graph = parse_graph(PERSONAL).unwrap();
    let positions = reconstruct_grid_v1(&graph).unwrap();

    for (&id, neighbors) in &graph {
        let (x, y) = positions[&id];

        for neighbor in neighbors {
            let (nx, ny) = positions[neighbor];

            assert_eq!(x.abs_diff(nx) + y.abs_diff(ny), 1);
        }
    }
}

// ============================================
// Partie 2 - Transformations
// ============================================

#[test]
fn transform_identity() {
    assert_eq!(transform_point((2, 3), 0), (2, 3));
}

#[test]
fn transform_rotations() {
    assert_eq!(transform_point((2, 3), 1), (-3, 2));
    assert_eq!(transform_point((2, 3), 2), (-2, -3));
    assert_eq!(transform_point((2, 3), 3), (3, -2));
}

#[test]
fn transform_reflections() {
    assert_eq!(transform_point((2, 3), 4), (-2, 3));
    assert_eq!(transform_point((2, 3), 5), (2, -3));
    assert_eq!(transform_point((2, 3), 6), (3, 2));
    assert_eq!(transform_point((2, 3), 7), (-3, -2));
}

#[test]
fn transform_eight_unique_orientations() {
    let points: HashSet<Point> = (0..8)
        .map(|orientation| transform_point((2, 3), orientation))
        .collect();

    assert_eq!(points.len(), 8);
}

#[test]
fn transform_preserves_manhattan_distance() {
    for orientation in 0..8 {
        let a = transform_point((2, 3), orientation);
        let b = transform_point((7, 11), orientation);

        assert_eq!(a.0.abs_diff(b.0) + a.1.abs_diff(b.1), 13);
    }
}

#[test]
fn orient_all_eight_symmetries() {
    let positions = Positions::from([(1, (0, 0)), (2, (2, 0)), (3, (0, 2)), (4, (1, 2))]);

    for orientation in 0..8 {
        let translate = |point| {
            let (x, y) = transform_point(point, orientation);

            (x + 50, y - 20)
        };

        let references = [
            (1, translate((0, 0))),
            (2, translate((2, 0))),
            (3, translate((0, 2))),
        ];

        assert_eq!(
            orient_grid_v1(&positions, &references, 4),
            Ok(translate((1, 2)))
        );
    }
}

#[test]
fn orient_unknown_reference() {
    let positions = Positions::from([(1, (0, 0)), (2, (2, 0)), (3, (0, 2))]);

    let references = [(1, (0, 0)), (2, (2, 0)), (99, (0, 2))];

    assert!(orient_grid_v1(&positions, &references, 1).is_err());
}

#[test]
fn orient_unknown_target() {
    let graph = parse_graph(EXAMPLE).unwrap();
    let positions = reconstruct_grid_v1(&graph).unwrap();

    assert!(orient_grid_v1(&positions, &EXAMPLE_REFERENCES, 999).is_err());
}

#[test]
fn orient_incompatible_references() {
    let graph = parse_graph(EXAMPLE).unwrap();
    let positions = reconstruct_grid_v1(&graph).unwrap();

    let references = [(1, (0, 0)), (2, (100, 100)), (3, (0, 1))];

    assert!(orient_grid_v1(&positions, &references, 7).is_err());
}

#[test]
fn orient_ambiguous_references() {
    let positions = Positions::from([(1, (0, 0)), (2, (1, 0)), (3, (2, 0)), (4, (1, 1))]);

    let references = [(1, (0, 0)), (2, (1, 0)), (3, (2, 0))];

    assert!(orient_grid_v1(&positions, &references, 4).is_err());
}

// ============================================
// Partie 2 - Resolution
// ============================================

#[test]
fn v1_part2_official_example() {
    assert_eq!(
        solve_part2_v1(EXAMPLE, &EXAMPLE_REFERENCES, 7),
        Ok((12, 22))
    );
}

#[test]
fn v1_part2_personal_input() {
    assert_eq!(
        solve_part2_v1(PERSONAL, &PERSONAL_REFERENCES, 2026),
        Ok((33, 41))
    );
}

#[test]
fn v1_part2_public_example() {
    assert_eq!(part2(EXAMPLE), Ok("12,22".to_string()));
}

#[test]
fn v1_part2_public_personal() {
    assert_eq!(part2(PERSONAL), Ok("33,41".to_string()));
}
