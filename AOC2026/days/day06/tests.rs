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

// ============================================
// V2 - Reduction du travail algorithmique
// ============================================

#[test]
fn v2_part1_official_example() {
    assert_eq!(solve_part1_v2(EXAMPLE), Ok(6));
}

#[test]
fn v2_part1_personal_input() {
    assert_eq!(solve_part1_v2(PERSONAL), Ok(1347));
}

#[test]
fn v2_part1_compare_v1_example() {
    assert_eq!(solve_part1_v2(EXAMPLE), solve_part1_v1(EXAMPLE));
}

#[test]
fn v2_part1_compare_v1_personal() {
    assert_eq!(solve_part1_v2(PERSONAL), solve_part1_v1(PERSONAL));
}

#[test]
fn v2_part1_generated_grids() {
    for side in [3_u32, 5, 7, 9, 11, 21, 41] {
        let input = generate_grid(side);

        assert_eq!(solve_part1_v2(&input), Ok((side * side).div_ceil(2)));

        assert_eq!(solve_part1_v2(&input), solve_part1_v1(&input));
    }
}

#[test]
fn v2_part1_empty_input() {
    assert!(solve_part1_v2("").is_err());
}

#[test]
fn v2_part1_even_grid() {
    assert!(solve_part1_v2(&generate_grid(4)).is_err());
}

#[test]
fn v2_reconstruct_example_center() {
    let graph = parse_graph(EXAMPLE).unwrap();

    let positions = reconstruct_targets_v2(&graph, &[6]).unwrap();

    assert_eq!(positions.len(), 1);
    assert_eq!(positions[&6], (1, 1));
}

#[test]
fn v2_reconstruct_personal_center() {
    let graph = parse_graph(PERSONAL).unwrap();

    let positions = reconstruct_targets_v2(&graph, &[1347]).unwrap();

    assert_eq!(positions.len(), 1);
    assert_eq!(positions[&1347], (20, 20));
}

#[test]
fn v2_reconstruct_personal_targets() {
    let graph = parse_graph(PERSONAL).unwrap();

    let positions = reconstruct_targets_v2(&graph, &[1, 2, 3, 2026]).unwrap();

    assert_eq!(positions.len(), 4);
    assert_eq!(positions[&1], (36, 13));
    assert_eq!(positions[&2], (7, 31));
    assert_eq!(positions[&3], (31, 4));
    assert_eq!(positions[&2026], (25, 27));
}

#[test]
fn v2_reconstruct_duplicate_targets() {
    let graph = parse_graph(EXAMPLE).unwrap();

    let positions = reconstruct_targets_v2(&graph, &[6, 6, 6]).unwrap();

    assert_eq!(positions.len(), 1);
    assert_eq!(positions[&6], (1, 1));
}

#[test]
fn v2_reconstruct_unknown_target() {
    let graph = parse_graph(EXAMPLE).unwrap();

    assert!(reconstruct_targets_v2(&graph, &[999]).is_err());
}

#[test]
fn v2_reconstruct_all_example_positions() {
    let graph = parse_graph(EXAMPLE).unwrap();

    let targets: Vec<LightId> = graph.keys().copied().collect();

    assert_eq!(
        reconstruct_targets_v2(&graph, &targets),
        reconstruct_grid_v1(&graph)
    );
}

#[test]
fn v2_reconstruct_all_personal_positions() {
    let graph = parse_graph(PERSONAL).unwrap();

    let targets: Vec<LightId> = graph.keys().copied().collect();

    assert_eq!(
        reconstruct_targets_v2(&graph, &targets),
        reconstruct_grid_v1(&graph)
    );
}

#[test]
fn v2_reconstruct_generated_grids() {
    for side in [3_u32, 5, 7, 11, 21, 41] {
        let graph = parse_graph(&generate_grid(side)).unwrap();

        let targets: Vec<LightId> = graph.keys().copied().collect();

        assert_eq!(
            reconstruct_targets_v2(&graph, &targets),
            reconstruct_grid_v1(&graph)
        );
    }
}

#[test]
fn v2_part2_official_example() {
    assert_eq!(
        solve_part2_v2(EXAMPLE, &EXAMPLE_REFERENCES, 7),
        Ok((12, 22))
    );
}

#[test]
fn v2_part2_personal_input() {
    assert_eq!(
        solve_part2_v2(PERSONAL, &PERSONAL_REFERENCES, 2026),
        Ok((33, 41))
    );
}

#[test]
fn v2_part2_compare_v1_example() {
    assert_eq!(
        solve_part2_v2(EXAMPLE, &EXAMPLE_REFERENCES, 7),
        solve_part2_v1(EXAMPLE, &EXAMPLE_REFERENCES, 7)
    );
}

#[test]
fn v2_part2_compare_v1_personal() {
    assert_eq!(
        solve_part2_v2(PERSONAL, &PERSONAL_REFERENCES, 2026),
        solve_part2_v1(PERSONAL, &PERSONAL_REFERENCES, 2026)
    );
}

#[test]
fn v2_part2_all_eight_orientations() {
    let input = generate_grid(5);

    for orientation in 0..8 {
        let translate = |point| {
            let (x, y) = transform_point(point, orientation);

            (x + 50, y - 20)
        };

        let references = [
            (1, translate((0, 0))),
            (5, translate((4, 0))),
            (21, translate((0, 4))),
        ];

        let expected = translate((2, 3));

        assert_eq!(solve_part2_v2(&input, &references, 18), Ok(expected));

        assert_eq!(
            solve_part2_v2(&input, &references, 18),
            solve_part2_v1(&input, &references, 18)
        );
    }
}

// ============================================
// V3 - Graphe indexe
// ============================================

#[test]
fn v3_graph_example_structure() {
    let graph = parse_graph_v3(EXAMPLE).unwrap();

    assert_eq!(graph.len(), 9);

    let edges: usize = graph.neighbors.iter().map(Vec::len).sum();

    assert_eq!(edges / 2, 12);
}

#[test]
fn v3_graph_personal_structure() {
    let graph = parse_graph_v3(PERSONAL).unwrap();

    assert_eq!(graph.len(), 1681);

    let edges: usize = graph.neighbors.iter().map(Vec::len).sum();

    assert_eq!(edges / 2, 3280);
}

#[test]
fn v3_graph_index_mapping() {
    let graph = parse_graph_v3(PERSONAL).unwrap();

    for (index, &id) in graph.ids.iter().enumerate() {
        assert_eq!(graph.indices[&id], index);
    }
}

#[test]
fn v3_graph_bidirectional() {
    let graph = parse_graph_v3("1-2").unwrap();

    let a = graph.indices[&1];
    let b = graph.indices[&2];

    assert!(graph.neighbors[a].contains(&b));
    assert!(graph.neighbors[b].contains(&a));
}

#[test]
fn v3_graph_duplicate_edges() {
    let graph = parse_graph_v3("1-2,2\n2-1\n1-2").unwrap();

    assert_eq!(graph.len(), 2);

    let edges: usize = graph.neighbors.iter().map(Vec::len).sum();

    assert_eq!(edges / 2, 1);
}

#[test]
fn v3_graph_sparse_ids() {
    let graph = parse_graph_v3("1-4294967295").unwrap();

    assert_eq!(graph.len(), 2);
    assert_eq!(graph.indices.len(), 2);
    assert_eq!(graph.neighbors.len(), 2);
}

#[test]
fn v3_graph_empty() {
    assert!(parse_graph_v3("").is_err());
}

#[test]
fn v3_graph_invalid_input() {
    for input in ["123", "1-", "1-2,", "abc-2", "1-abc", "1-4294967296"] {
        assert!(parse_graph_v3(input).is_err(), "Input accepte : {input}");
    }
}

#[test]
fn v3_graph_self_loop() {
    assert!(parse_graph_v3("1-1").is_err());
}

#[test]
fn v3_graph_too_many_neighbors() {
    assert!(parse_graph_v3("1-2,3,4,5,6").is_err());
}

#[test]
fn v3_graph_whitespace() {
    let graph = parse_graph_v3("\n 1 - 2, 3 \n\n").unwrap();

    assert_eq!(graph.len(), 3);
    assert_eq!(graph.neighbors[graph.indices[&1]].len(), 2);
}

#[test]
fn v3_graph_compare_v2() {
    for input in [EXAMPLE, PERSONAL] {
        let old = parse_graph(input).unwrap();
        let new = parse_graph_v3(input).unwrap();

        assert_eq!(old.len(), new.len());

        for (&id, neighbors) in &old {
            let index = new.indices[&id];

            let actual: HashSet<LightId> = new.neighbors[index]
                .iter()
                .map(|&neighbor| new.ids[neighbor])
                .collect();

            assert_eq!(&actual, neighbors);
        }
    }
}

// ============================================
// V3 - BFS et coins
// ============================================

#[test]
fn v3_bfs_example_distances() {
    let graph = parse_graph_v3(EXAMPLE).unwrap();

    let distances = bfs_distances_v3(&graph, graph.indices[&4]).unwrap();

    assert_eq!(distances[graph.indices[&4]], 0);
    assert_eq!(distances[graph.indices[&6]], 2);
    assert_eq!(distances[graph.indices[&7]], 4);
}

#[test]
fn v3_bfs_compare_v2_personal() {
    let old = parse_graph(PERSONAL).unwrap();
    let new = parse_graph_v3(PERSONAL).unwrap();

    for corner in [175, 444, 1258, 1574] {
        let old_distances = bfs_distances(&old, corner).unwrap();

        let new_distances = bfs_distances_v3(&new, new.indices[&corner]).unwrap();

        for (&id, &distance) in &old_distances {
            assert_eq!(new_distances[new.indices[&id]], distance);
        }
    }
}

#[test]
fn v3_bfs_invalid_start() {
    let graph = parse_graph_v3(EXAMPLE).unwrap();

    assert!(bfs_distances_v3(&graph, graph.len()).is_err());
}

#[test]
fn v3_bfs_disconnected() {
    let graph = parse_graph_v3("1-2\n3-4").unwrap();

    let distances = bfs_distances_v3(&graph, graph.indices[&1]).unwrap();

    assert_eq!(distances[graph.indices[&3]], UNVISITED);

    assert_eq!(distances[graph.indices[&4]], UNVISITED);
}

#[test]
fn v3_corners_personal() {
    let graph = parse_graph_v3(PERSONAL).unwrap();

    let corners: Vec<LightId> = find_corners_v3(&graph)
        .unwrap()
        .iter()
        .map(|&index| graph.ids[index])
        .collect();

    assert_eq!(corners, vec![175, 444, 1258, 1574]);
}

#[test]
fn v3_adjacent_corners_personal() {
    let graph = parse_graph_v3(PERSONAL).unwrap();

    let (a, b) = find_adjacent_corners_v3(&graph).unwrap();

    assert_eq!(a[graph.indices[&175]], 0);
    assert_eq!(b[graph.indices[&444]], 0);
    assert_eq!(a[graph.indices[&444]], 40);
    assert_eq!(b[graph.indices[&175]], 40);
}

// ============================================
// V3 - Partie 1
// ============================================

#[test]
fn v3_part1_official_example() {
    assert_eq!(solve_part1_v3(EXAMPLE), Ok(6));
}

#[test]
fn v3_part1_personal_input() {
    assert_eq!(solve_part1_v3(PERSONAL), Ok(1347));
}

#[test]
fn v3_part1_generated_grids() {
    for side in [3_u32, 5, 7, 9, 11, 21, 41] {
        let input = generate_grid(side);

        assert_eq!(solve_part1_v3(&input), Ok((side * side).div_ceil(2)));

        assert_eq!(solve_part1_v3(&input), solve_part1_v2(&input));
    }
}

#[test]
fn v3_part1_sparse_grid() {
    let input = generate_grid(3);

    let sparse = input
        .split_inclusive(|c: char| !c.is_ascii_digit())
        .map(|chunk| {
            let digits = chunk.trim_end_matches(|c: char| !c.is_ascii_digit());

            if digits.is_empty() {
                return chunk.to_string();
            }

            let id = digits.parse::<u32>().unwrap();
            let suffix = &chunk[digits.len()..];

            format!("{}{suffix}", id * 100_000_000)
        })
        .collect::<String>();

    assert_eq!(solve_part1_v3(&sparse), Ok(500_000_000));

    assert_eq!(solve_part1_v3(&sparse), solve_part1_v2(&sparse));
}

#[test]
fn v3_part1_even_grid() {
    assert!(solve_part1_v3(&generate_grid(4)).is_err());
}

// ============================================
// V3 - Partie 2
// ============================================

#[test]
fn v3_reconstruct_personal_targets() {
    let graph = parse_graph_v3(PERSONAL).unwrap();

    let positions = reconstruct_targets_v3(&graph, &[1, 2, 3, 2026]).unwrap();

    assert_eq!(positions[&1], (36, 13));
    assert_eq!(positions[&2], (7, 31));
    assert_eq!(positions[&3], (31, 4));
    assert_eq!(positions[&2026], (25, 27));
}

#[test]
fn v3_reconstruct_all_personal_positions() {
    let old = parse_graph(PERSONAL).unwrap();
    let new = parse_graph_v3(PERSONAL).unwrap();

    assert_eq!(
        reconstruct_targets_v3(&new, &new.ids),
        reconstruct_grid_v1(&old)
    );
}

#[test]
fn v3_reconstruct_unknown_target() {
    let graph = parse_graph_v3(EXAMPLE).unwrap();

    assert!(reconstruct_targets_v3(&graph, &[999]).is_err());
}

#[test]
fn v3_part2_official_example() {
    assert_eq!(
        solve_part2_v3(EXAMPLE, &EXAMPLE_REFERENCES, 7),
        Ok((12, 22))
    );
}

#[test]
fn v3_part2_personal_input() {
    assert_eq!(
        solve_part2_v3(PERSONAL, &PERSONAL_REFERENCES, 2026),
        Ok((33, 41))
    );
}

#[test]
fn v3_part2_compare_previous_versions() {
    for (input, references, target) in [
        (EXAMPLE, &EXAMPLE_REFERENCES, 7),
        (PERSONAL, &PERSONAL_REFERENCES, 2026),
    ] {
        let result = solve_part2_v3(input, references, target);

        assert_eq!(result, solve_part2_v1(input, references, target));

        assert_eq!(result, solve_part2_v2(input, references, target));
    }
}

#[test]
fn v3_part2_all_eight_orientations() {
    let input = generate_grid(5);

    for orientation in 0..8 {
        let translate = |point| {
            let (x, y) = transform_point(point, orientation);

            (x + 50, y - 20)
        };

        let references = [
            (1, translate((0, 0))),
            (5, translate((4, 0))),
            (21, translate((0, 4))),
        ];

        assert_eq!(
            solve_part2_v3(&input, &references, 18),
            Ok(translate((2, 3)))
        );
    }
}

// ============================================
// V4 - Indexation adaptative
// ============================================

#[test]
fn v4_index_empty() {
    let index = IdIndexV4::new();

    assert_eq!(index.get(1), None);
    assert_eq!(index.get(u32::MAX), None);
}

#[test]
fn v4_index_direct() {
    let mut index = IdIndexV4::new();

    index.insert(10, 0);
    index.insert(20, 1);

    assert_eq!(index.get(10), Some(0));
    assert_eq!(index.get(20), Some(1));
    assert_eq!(index.get(15), None);

    assert!(matches!(index, IdIndexV4::Direct(_)));
}

#[test]
fn v4_index_direct_limit() {
    let mut index = IdIndexV4::new();

    index.insert(DIRECT_ID_LIMIT, 0);

    assert_eq!(index.get(DIRECT_ID_LIMIT), Some(0));
    assert!(matches!(index, IdIndexV4::Direct(_)));
}

#[test]
fn v4_index_sparse_conversion() {
    let mut index = IdIndexV4::new();

    index.insert(1, 0);
    index.insert(20, 1);
    index.insert(u32::MAX, 2);

    assert_eq!(index.get(1), Some(0));
    assert_eq!(index.get(20), Some(1));
    assert_eq!(index.get(u32::MAX), Some(2));
    assert_eq!(index.get(99), None);

    assert!(matches!(index, IdIndexV4::Sparse(_)));
}

#[test]
fn v4_index_insert_after_conversion() {
    let mut index = IdIndexV4::new();

    index.insert(u32::MAX, 0);
    index.insert(10, 1);
    index.insert(100_000, 2);

    assert_eq!(index.get(u32::MAX), Some(0));
    assert_eq!(index.get(10), Some(1));
    assert_eq!(index.get(100_000), Some(2));

    assert!(matches!(index, IdIndexV4::Sparse(_)));
}

#[test]
fn v4_index_zero_id() {
    let mut index = IdIndexV4::new();

    index.insert(0, 0);

    assert_eq!(index.get(0), Some(0));
    assert_eq!(index.get(1), None);
}

// ============================================
// V4 - Graphe compact
// ============================================

#[test]
fn v4_node_size() {
    assert_eq!(std::mem::size_of::<CompactNode>(), 20);
}

#[test]
fn v4_graph_example_structure() {
    let graph = parse_graph_v4(EXAMPLE).unwrap();

    assert_eq!(graph.len(), 9);

    let edges: usize = graph
        .nodes
        .iter()
        .map(|node| usize::from(node.degree))
        .sum();

    assert_eq!(edges / 2, 12);
}

#[test]
fn v4_graph_personal_structure() {
    let graph = parse_graph_v4(PERSONAL).unwrap();

    assert_eq!(graph.len(), 1681);

    let edges: usize = graph
        .nodes
        .iter()
        .map(|node| usize::from(node.degree))
        .sum();

    assert_eq!(edges / 2, 3280);
}

#[test]
fn v4_graph_personal_index_mapping() {
    let graph = parse_graph_v4(PERSONAL).unwrap();

    for (index, &id) in graph.ids.iter().enumerate() {
        assert_eq!(graph.indices.get(id), Some(index as u32));
    }
}

#[test]
fn v4_graph_sparse_ids() {
    let graph = parse_graph_v4("1-4294967295").unwrap();

    assert_eq!(graph.len(), 2);

    assert!(matches!(graph.indices, IdIndexV4::Sparse(_)));
}

#[test]
fn v4_graph_duplicate_edges() {
    let graph = parse_graph_v4("1-2,2\n2-1\n1-2").unwrap();

    assert_eq!(graph.len(), 2);

    assert_eq!(graph.nodes[0].degree, 1);
    assert_eq!(graph.nodes[1].degree, 1);
}

#[test]
fn v4_graph_self_loop() {
    assert!(parse_graph_v4("1-1").is_err());
}

#[test]
fn v4_graph_too_many_neighbors() {
    assert!(parse_graph_v4("1-2,3,4,5,6").is_err());
}

#[test]
fn v4_graph_invalid_input() {
    for input in ["", "123", "1-", "1-2,", "abc-2", "1-abc", "1-4294967296"] {
        assert!(parse_graph_v4(input).is_err(), "Input accepte : {input}");
    }
}

#[test]
fn v4_graph_whitespace() {
    let graph = parse_graph_v4("\n 1 - 2, 3 \n\n").unwrap();

    assert_eq!(graph.len(), 3);

    let index = graph.indices.get(1).unwrap() as usize;

    assert_eq!(graph.nodes[index].degree, 2);
}

#[test]
fn v4_graph_compare_v3() {
    for input in [EXAMPLE, PERSONAL] {
        let old = parse_graph_v3(input).unwrap();
        let new = parse_graph_v4(input).unwrap();

        assert_eq!(old.len(), new.len());

        for &id in &old.ids {
            let old_index = old.indices[&id];

            let new_index = new.indices.get(id).unwrap() as usize;

            let expected: HashSet<LightId> = old.neighbors[old_index]
                .iter()
                .map(|&index| old.ids[index])
                .collect();

            let actual: HashSet<LightId> = new.nodes[new_index]
                .neighbors()
                .iter()
                .map(|&index| new.ids[index as usize])
                .collect();

            assert_eq!(actual, expected);
        }
    }
}

// ============================================
// V4 - BFS et coins
// ============================================

#[test]
fn v4_corners_personal() {
    let graph = parse_graph_v4(PERSONAL).unwrap();

    let corners = find_corners_v4(&graph)
        .unwrap()
        .map(|index| graph.ids[index as usize]);

    assert_eq!(corners, [175, 444, 1258, 1574]);
}

#[test]
fn v4_bfs_example() {
    let graph = parse_graph_v4(EXAMPLE).unwrap();

    let distances = bfs_distances_v4(&graph, graph.indices.get(4).unwrap()).unwrap();

    assert_eq!(distances[graph.indices.get(4).unwrap() as usize], 0);

    assert_eq!(distances[graph.indices.get(6).unwrap() as usize], 2);

    assert_eq!(distances[graph.indices.get(7).unwrap() as usize], 4);
}

#[test]
fn v4_bfs_compare_v3() {
    let old = parse_graph_v3(PERSONAL).unwrap();
    let new = parse_graph_v4(PERSONAL).unwrap();

    for corner in [175, 444, 1258, 1574] {
        let a = bfs_distances_v3(&old, old.indices[&corner]).unwrap();

        let b = bfs_distances_v4(&new, new.indices.get(corner).unwrap()).unwrap();

        for &id in &old.ids {
            assert_eq!(
                a[old.indices[&id]],
                b[new.indices.get(id).unwrap() as usize] as usize
            );
        }
    }
}

#[test]
fn v4_bfs_disconnected() {
    let graph = parse_graph_v4("1-2\n3-4").unwrap();

    let distances = bfs_distances_v4(&graph, graph.indices.get(1).unwrap()).unwrap();

    assert_eq!(
        distances[graph.indices.get(3).unwrap() as usize],
        COMPACT_UNVISITED
    );
}

#[test]
fn v4_bfs_invalid_start() {
    let graph = parse_graph_v4(EXAMPLE).unwrap();

    assert!(bfs_distances_v4(&graph, graph.len() as u32).is_err());
}

// ============================================
// V4 - Partie 1
// ============================================

#[test]
fn v4_part1_official_example() {
    assert_eq!(solve_part1_v4(EXAMPLE), Ok(6));
}

#[test]
fn v4_part1_personal_input() {
    assert_eq!(solve_part1_v4(PERSONAL), Ok(1347));
}

#[test]
fn v4_part1_generated_grids() {
    for side in [3_u32, 5, 7, 9, 11, 21, 41] {
        let input = generate_grid(side);

        assert_eq!(solve_part1_v4(&input), Ok((side * side).div_ceil(2)));

        assert_eq!(solve_part1_v4(&input), solve_part1_v3(&input));
    }
}

#[test]
fn v4_part1_sparse_grid() {
    let input = generate_grid(3);

    let sparse = input
        .split_inclusive(|c: char| !c.is_ascii_digit())
        .map(|chunk| {
            let digits = chunk.trim_end_matches(|c: char| !c.is_ascii_digit());

            if digits.is_empty() {
                return chunk.to_string();
            }

            let id = digits.parse::<u32>().unwrap();
            let suffix = &chunk[digits.len()..];

            format!("{}{suffix}", id * 100_000_000)
        })
        .collect::<String>();

    assert_eq!(solve_part1_v4(&sparse), Ok(500_000_000));

    assert_eq!(solve_part1_v4(&sparse), solve_part1_v3(&sparse));
}

// ============================================
// V4 - Partie 2
// ============================================

#[test]
fn v4_reconstruct_personal_targets() {
    let graph = parse_graph_v4(PERSONAL).unwrap();

    let positions = reconstruct_targets_v4(&graph, [1, 2, 3, 2026]).unwrap();

    assert_eq!(positions, [(36, 13), (7, 31), (31, 4), (25, 27),]);
}

#[test]
fn v4_part2_official_example() {
    assert_eq!(
        solve_part2_v4(EXAMPLE, &EXAMPLE_REFERENCES, 7),
        Ok((12, 22))
    );
}

#[test]
fn v4_part2_personal_input() {
    assert_eq!(
        solve_part2_v4(PERSONAL, &PERSONAL_REFERENCES, 2026),
        Ok((33, 41))
    );
}

#[test]
fn v4_part2_all_eight_orientations() {
    let input = generate_grid(5);

    for orientation in 0..8 {
        let translate = |point| {
            let (x, y) = transform_point(point, orientation);

            (x + 50, y - 20)
        };

        let references = [
            (1, translate((0, 0))),
            (5, translate((4, 0))),
            (21, translate((0, 4))),
        ];

        let result = solve_part2_v4(&input, &references, 18);

        assert_eq!(result, Ok(translate((2, 3))));

        assert_eq!(result, solve_part2_v3(&input, &references, 18));
    }
}

// ============================================
// V5 - Parsing numerique
// ============================================

#[test]
fn v5_read_id_zero() {
    let mut cursor = 0;

    assert_eq!(read_id_v5(b"0-", &mut cursor), Some(0));

    assert_eq!(cursor, 1);
}

#[test]
fn v5_read_id_standard() {
    let mut cursor = 0;

    assert_eq!(read_id_v5(b"2026,", &mut cursor), Some(2026));

    assert_eq!(cursor, 4);
}

#[test]
fn v5_read_id_maximum() {
    let mut cursor = 0;

    assert_eq!(read_id_v5(b"4294967295", &mut cursor), Some(u32::MAX));
}

#[test]
fn v5_read_id_overflow() {
    let mut cursor = 0;

    assert_eq!(read_id_v5(b"4294967296", &mut cursor), None);
}

#[test]
fn v5_read_id_invalid() {
    let mut cursor = 0;

    assert_eq!(read_id_v5(b"abc", &mut cursor), None);

    assert_eq!(cursor, 0);
}

#[test]
fn v5_fast_parser_example() {
    let input = EXAMPLE.trim();

    let graph = parse_graph_fast_v5(input).unwrap();

    assert_eq!(graph.len(), 9);
}

#[test]
fn v5_fast_parser_personal() {
    let input = PERSONAL.trim();

    let graph = parse_graph_fast_v5(input).unwrap();

    assert_eq!(graph.len(), 1681);

    let edges: usize = graph
        .nodes
        .iter()
        .map(|node| usize::from(node.degree))
        .sum();

    assert_eq!(edges / 2, 3280);
}

#[test]
fn v5_parser_without_final_newline() {
    let graph = parse_graph_v5("1-2,3").unwrap();

    assert_eq!(graph.len(), 3);
}

#[test]
fn v5_parser_with_final_newline() {
    let graph = parse_graph_v5("1-2,3\n").unwrap();

    assert_eq!(graph.len(), 3);
}

#[test]
fn v5_parser_whitespace_fallback() {
    let input = "\n 1 - 2, 3 \n\n";

    assert!(parse_graph_fast_v5(input).is_none());

    assert_eq!(parse_graph_v5(input).unwrap().len(), 3);
}

#[test]
fn v5_parser_crlf_fallback() {
    let input = "1-2\r\n2-3\r\n";

    assert!(parse_graph_fast_v5(input).is_none());

    assert_eq!(parse_graph_v5(input).unwrap().len(), 3);
}

#[test]
fn v5_parser_invalid_inputs() {
    for input in [
        "",
        "123",
        "1-",
        "1-2,",
        "1-1",
        "1-2,3,4,5,6",
        "abc-2",
        "1-4294967296",
    ] {
        assert!(parse_graph_v5(input).is_err(), "Input accepte : {input}");
    }
}

#[test]
fn v5_parser_sparse_ids() {
    let graph = parse_graph_v5("1-4294967295").unwrap();

    assert_eq!(graph.len(), 2);

    assert!(matches!(graph.indices, IdIndexV4::Sparse(_)));
}

#[test]
fn v5_parser_duplicate_edges() {
    let graph = parse_graph_v5("1-2,2\n2-1\n1-2").unwrap();

    assert_eq!(graph.len(), 2);
    assert_eq!(graph.nodes[0].degree, 1);
    assert_eq!(graph.nodes[1].degree, 1);
}

#[test]
fn v5_parser_compare_v4() {
    for input in [EXAMPLE, PERSONAL] {
        let old = parse_graph_v4(input).unwrap();
        let new = parse_graph_v5(input).unwrap();

        assert_eq!(old.ids, new.ids);
        assert_eq!(old.len(), new.len());

        for (a, b) in old.nodes.iter().zip(&new.nodes) {
            assert_eq!(a.degree, b.degree);
            assert_eq!(a.neighbors(), b.neighbors());
        }
    }
}

// ============================================
// V5 - Partie 1
// ============================================

#[test]
fn v5_part1_official_example() {
    assert_eq!(solve_part1_v5(EXAMPLE), Ok(6));
}

#[test]
fn v5_part1_personal_input() {
    assert_eq!(solve_part1_v5(PERSONAL), Ok(1347));
}

#[test]
fn v5_part1_generated_grids() {
    for side in [3_u32, 5, 7, 9, 11, 21, 41, 61] {
        let input = generate_grid(side);

        assert_eq!(solve_part1_v5(&input), Ok((side * side).div_ceil(2)));

        assert_eq!(solve_part1_v5(&input), solve_part1_v4(&input));
    }
}

#[test]
fn v5_part1_even_grid() {
    assert!(solve_part1_v5(&generate_grid(4)).is_err());
}

#[test]
fn v5_part1_sparse_grid() {
    let input = generate_grid(3);

    let sparse = input
        .split_inclusive(|c: char| !c.is_ascii_digit())
        .map(|chunk| {
            let digits = chunk.trim_end_matches(|c: char| !c.is_ascii_digit());

            if digits.is_empty() {
                return chunk.to_string();
            }

            let id = digits.parse::<u32>().unwrap();
            let suffix = &chunk[digits.len()..];

            format!("{}{suffix}", id * 100_000_000)
        })
        .collect::<String>();

    assert_eq!(solve_part1_v5(&sparse), Ok(500_000_000));
}

// ============================================
// V5 - BFS limites
// ============================================

#[test]
fn v5_bfs_limited_example() {
    let graph = parse_graph_v5(EXAMPLE).unwrap();

    let start = graph.indices.get(4).unwrap();
    let center = graph.indices.get(6).unwrap();

    let distances = bfs_limited_v5(&graph, start, &[center; 4], 0).unwrap();

    assert_eq!(distances[center as usize], 2);
}

#[test]
fn v5_bfs_limited_immediate_stop() {
    let graph = parse_graph_v5(EXAMPLE).unwrap();

    let start = graph.indices.get(4).unwrap();

    let distances = bfs_limited_v5(&graph, start, &[start; 4], 0).unwrap();

    assert_eq!(
        distances
            .iter()
            .filter(|&&distance| { distance != COMPACT_UNVISITED })
            .count(),
        1
    );
}

#[test]
fn v5_bfs_limited_minimum_depth() {
    let graph = parse_graph_v5(EXAMPLE).unwrap();

    let start = graph.indices.get(4).unwrap();

    let limited = bfs_limited_v5(&graph, start, &[start; 4], 2).unwrap();

    let full = bfs_distances_v4(&graph, start).unwrap();

    for (index, &distance) in full.iter().enumerate() {
        if distance <= 2 {
            assert_eq!(limited[index], distance);
        }
    }
}

#[test]
fn v5_bfs_limited_personal_targets() {
    let graph = parse_graph_v5(PERSONAL).unwrap();

    let targets = [1, 2, 3, 2026].map(|id| graph.indices.get(id).unwrap());

    for corner in [175, 444, 1258, 1574] {
        let start = graph.indices.get(corner).unwrap();

        let limited = bfs_limited_v5(&graph, start, &targets, 0).unwrap();

        let full = bfs_distances_v4(&graph, start).unwrap();

        for target in targets {
            assert_eq!(limited[target as usize], full[target as usize]);
        }
    }
}

#[test]
fn v5_bfs_limited_unreachable_target() {
    let graph = parse_graph_v5("1-2\n3-4").unwrap();

    let start = graph.indices.get(1).unwrap();
    let target = graph.indices.get(3).unwrap();

    assert!(bfs_limited_v5(&graph, start, &[target; 4], 0,).is_err());
}

// ============================================
// V5 - Partie 2
// ============================================

#[test]
fn v5_reconstruct_personal_targets() {
    let graph = parse_graph_v5(PERSONAL).unwrap();

    assert_eq!(
        reconstruct_targets_v5(&graph, [1, 2, 3, 2026]),
        Ok([(36, 13), (7, 31), (31, 4), (25, 27),])
    );
}

#[test]
fn v5_part2_official_example() {
    assert_eq!(
        solve_part2_v5(EXAMPLE, &EXAMPLE_REFERENCES, 7),
        Ok((12, 22))
    );
}

#[test]
fn v5_part2_personal_input() {
    assert_eq!(
        solve_part2_v5(PERSONAL, &PERSONAL_REFERENCES, 2026),
        Ok((33, 41))
    );
}

#[test]
fn v5_part2_all_eight_orientations() {
    let input = generate_grid(5);

    for orientation in 0..8 {
        let translate = |point| {
            let (x, y) = transform_point(point, orientation);

            (x + 50, y - 20)
        };

        let references = [
            (1, translate((0, 0))),
            (5, translate((4, 0))),
            (21, translate((0, 4))),
        ];

        assert_eq!(
            solve_part2_v5(&input, &references, 18),
            Ok(translate((2, 3)))
        );
    }
}

#[test]
fn v5_compare_all_versions() {
    for (input, references, target) in [
        (EXAMPLE, &EXAMPLE_REFERENCES, 7),
        (PERSONAL, &PERSONAL_REFERENCES, 2026),
    ] {
        let p1 = solve_part1_v5(input);

        assert_eq!(p1, solve_part1_v1(input));
        assert_eq!(p1, solve_part1_v2(input));
        assert_eq!(p1, solve_part1_v3(input));
        assert_eq!(p1, solve_part1_v4(input));

        let p2 = solve_part2_v5(input, references, target);

        assert_eq!(p2, solve_part2_v1(input, references, target));

        assert_eq!(p2, solve_part2_v2(input, references, target));

        assert_eq!(p2, solve_part2_v3(input, references, target));

        assert_eq!(p2, solve_part2_v4(input, references, target));
    }
}

// ============================================
// Benchmark comparatif - Jour 06
// ============================================

type BenchmarkSolverV6<T> = fn(&str) -> Result<T, String>;

const BENCHMARK_WARMUPS_V6: usize = 100;
const BENCHMARK_RUNS_V6: usize = 1_000;
const BENCHMARK_CAMPAIGNS_V6: usize = 3;

/// Statistiques exprimees en microsecondes.
struct BenchmarkStatsV6 {
    minimum: f64,
    maximum: f64,
    mean: f64,
    median: f64,
    p95: f64,
}

/// Mesure un solveur numerique.
///
/// Le parsing et la construction du graphe
/// font partie du temps mesure.
fn benchmark_solver_v6<T>(
    solver: BenchmarkSolverV6<T>,
    input: &str,
    expected: T,
) -> BenchmarkStatsV6
where
    T: std::fmt::Debug + PartialEq + Copy,
{
    use std::hint::black_box;
    use std::time::Instant;

    // Echauffement hors chronometrage.
    for _ in 0..BENCHMARK_WARMUPS_V6 {
        let result = black_box(solver(black_box(input))).unwrap();

        assert_eq!(result, expected);
    }

    let mut samples = Vec::with_capacity(BENCHMARK_RUNS_V6);

    for _ in 0..BENCHMARK_RUNS_V6 {
        let start = Instant::now();

        let result = black_box(solver(black_box(input)));

        let elapsed = start.elapsed();

        // Validation hors chronometrage.
        assert_eq!(result.unwrap(), expected);

        samples.push(elapsed.as_secs_f64() * 1_000_000.0);
    }

    samples.sort_unstable_by(f64::total_cmp);

    let count = samples.len();

    let median = if count.is_multiple_of(2) {
        (samples[count / 2 - 1] + samples[count / 2]) / 2.0
    } else {
        samples[count / 2]
    };

    let p95_index = (count * 95).div_ceil(100) - 1;

    BenchmarkStatsV6 {
        minimum: samples[0],
        maximum: samples[count - 1],
        mean: samples.iter().sum::<f64>() / count as f64,
        median,
        p95: samples[p95_index],
    }
}

/// Adaptateurs pour les solveurs de la partie 2.
///
/// Les references et la cible sont identiques
/// pour toutes les versions.
fn benchmark_part2_v1(input: &str) -> Result<Point, String> {
    solve_part2_v1(input, &PERSONAL_REFERENCES, 2026)
}

fn benchmark_part2_v2(input: &str) -> Result<Point, String> {
    solve_part2_v2(input, &PERSONAL_REFERENCES, 2026)
}

fn benchmark_part2_v3(input: &str) -> Result<Point, String> {
    solve_part2_v3(input, &PERSONAL_REFERENCES, 2026)
}

fn benchmark_part2_v4(input: &str) -> Result<Point, String> {
    solve_part2_v4(input, &PERSONAL_REFERENCES, 2026)
}

fn benchmark_part2_v5(input: &str) -> Result<Point, String> {
    solve_part2_v5(input, &PERSONAL_REFERENCES, 2026)
}

/// Affiche une ligne de statistiques.
fn print_benchmark_stats_v6(version: usize, stats: &BenchmarkStatsV6) {
    println!(
        "V{} | {:>10.3} | {:>10.3} | \
         {:>10.3} | {:>10.3} | {:>10.3}",
        version + 1,
        stats.minimum,
        stats.maximum,
        stats.mean,
        stats.median,
        stats.p95,
    );
}

/// Execute une campagne pour une partie.
///
/// L'ordre des versions est decale a chaque
/// campagne pour reduire les biais d'ordre.
fn benchmark_campaign_v6<T>(
    part: usize,
    campaign: usize,
    solvers: &[BenchmarkSolverV6<T>; 5],
    expected: T,
    medians: &mut [[f64; 3]; 5],
) where
    T: std::fmt::Debug + PartialEq + Copy,
{
    println!();
    println!(
        "PARTIE {} - CAMPAGNE {}/{}",
        part,
        campaign + 1,
        BENCHMARK_CAMPAIGNS_V6,
    );

    println!(
        "Version | Minimum | Maximum | \
         Moyenne | Mediane | P95"
    );

    // Rotation de l'ordre des versions.
    // Les deux parties utilisent un decalage
    // different pour diversifier les mesures.
    let offset = (campaign + (part - 1) * 2) % 5;

    for step in 0..solvers.len() {
        let version = (step + offset) % 5;

        let stats = benchmark_solver_v6(solvers[version], PERSONAL, expected);

        medians[version][campaign] = stats.median;

        print_benchmark_stats_v6(version, &stats);
    }
}

/// Mediane des trois medianes de campagne.
fn consolidated_median_v6(mut values: [f64; 3]) -> f64 {
    values.sort_unstable_by(f64::total_cmp);
    values[1]
}

#[test]
#[ignore = "Benchmark comparatif en release"]
fn benchmark_day06_versions() {
    let part1_solvers: [BenchmarkSolverV6<LightId>; 5] = [
        solve_part1_v1,
        solve_part1_v2,
        solve_part1_v3,
        solve_part1_v4,
        solve_part1_v5,
    ];

    let part2_solvers: [BenchmarkSolverV6<Point>; 5] = [
        benchmark_part2_v1,
        benchmark_part2_v2,
        benchmark_part2_v3,
        benchmark_part2_v4,
        benchmark_part2_v5,
    ];

    let mut part1_medians = [[0.0; 3]; 5];
    let mut part2_medians = [[0.0; 3]; 5];

    println!();
    println!("========================================");
    println!(" JOUR 06 - OBSCURED AIRFIELD");
    println!(" BENCHMARK COMPARATIF V1 A V5");
    println!("========================================");

    println!("Echauffements : {}", BENCHMARK_WARMUPS_V6);

    println!("Mesures : {}", BENCHMARK_RUNS_V6);

    println!("Campagnes : {}", BENCHMARK_CAMPAIGNS_V6);

    println!("Unite : microsecondes");
    println!("Parsing inclus");
    println!("Conversion String exclue");

    for campaign in 0..BENCHMARK_CAMPAIGNS_V6 {
        println!();
        println!("========================================");
        println!(" CAMPAGNE {}/{}", campaign + 1, BENCHMARK_CAMPAIGNS_V6);
        println!("========================================");

        if campaign.is_multiple_of(2) {
            benchmark_campaign_v6(1, campaign, &part1_solvers, 1347, &mut part1_medians);

            benchmark_campaign_v6(2, campaign, &part2_solvers, (33, 41), &mut part2_medians);
        } else {
            benchmark_campaign_v6(2, campaign, &part2_solvers, (33, 41), &mut part2_medians);

            benchmark_campaign_v6(1, campaign, &part1_solvers, 1347, &mut part1_medians);
        }
    }

    let p1_baseline = consolidated_median_v6(part1_medians[0]);

    let p2_baseline = consolidated_median_v6(part2_medians[0]);

    let mut best_p1 = (0, f64::INFINITY);
    let mut best_p2 = (0, f64::INFINITY);

    println!();
    println!("========================================");
    println!(" RESULTATS CONSOLIDES");
    println!("========================================");

    println!(
        "Version | P1 (us) | Gain P1 | \
         P2 (us) | Gain P2 | Total (us)"
    );

    for version in 0..5 {
        let p1 = consolidated_median_v6(part1_medians[version]);

        let p2 = consolidated_median_v6(part2_medians[version]);

        let gain_p1 = (1.0 - p1 / p1_baseline) * 100.0;

        let gain_p2 = (1.0 - p2 / p2_baseline) * 100.0;

        println!(
            "V{} | {:>10.3} | {:>7.2}% | \
             {:>10.3} | {:>7.2}% | {:>10.3}",
            version + 1,
            p1,
            gain_p1,
            p2,
            gain_p2,
            p1 + p2,
        );

        if p1 < best_p1.1 {
            best_p1 = (version + 1, p1);
        }

        if p2 < best_p2.1 {
            best_p2 = (version + 1, p2);
        }
    }

    println!();
    println!("Meilleure P1 : V{} - {:.3} us", best_p1.0, best_p1.1);

    println!("Meilleure P2 : V{} - {:.3} us", best_p2.0, best_p2.1);

    println!("Total optimal : {:.3} us", best_p1.1 + best_p2.1);

    println!();
    println!(
        "Echauffements effectues : {}",
        BENCHMARK_WARMUPS_V6 * BENCHMARK_CAMPAIGNS_V6 * 5 * 2
    );

    println!(
        "Mesures effectuees : {}",
        BENCHMARK_RUNS_V6 * BENCHMARK_CAMPAIGNS_V6 * 5 * 2
    );

    println!("Toutes les reponses sont correctes.");
}
