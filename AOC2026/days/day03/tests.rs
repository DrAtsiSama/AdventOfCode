use super::*;

// ============================================================
// Exemples officiels
// ============================================================

#[test]
fn official_example_one_large_square() {
    let input = "#...#\n.....\n.....\n.....\n#...#";

    assert_eq!(count_squares_v1(input).unwrap(), 1);
}

#[test]
fn official_example_offset_square() {
    let input = ".#..#\n.....\n.....\n.#..#\n.....";

    assert_eq!(count_squares_v1(input).unwrap(), 1);
}

#[test]
fn official_example_small_square() {
    let input = ".....\n.....\n.##..\n.##..\n.....";

    assert_eq!(count_squares_v1(input).unwrap(), 1);
}

#[test]
fn official_example_irregular_forest() {
    let input = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";

    assert_eq!(count_squares_v1(input).unwrap(), 1);
}

#[test]
fn official_example_nested_squares() {
    let input = "#..#\n.##.\n.##.\n#..#";

    assert_eq!(count_squares_v1(input).unwrap(), 2);
}

#[test]
fn official_example_overlapping_squares() {
    let input = "#...#\n.....\n..#.#\n.....\n#.#.#";

    assert_eq!(count_squares_v1(input).unwrap(), 2);
}

#[test]
fn official_example_rectangular_forest() {
    let input = "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#";

    assert_eq!(count_squares_v1(input).unwrap(), 2);
}

#[test]
fn official_example_two_small_squares() {
    let input = ".##..\n.##.#\n.....\n#.##.\n..##.";

    assert_eq!(count_squares_v1(input).unwrap(), 2);
}

#[test]
fn official_example_five_squares() {
    let input = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";

    assert_eq!(count_squares_v1(input).unwrap(), 5);
}

#[test]
fn official_example_thirty_squares() {
    let input = "#####\n#####\n#####\n#####\n#####";

    assert_eq!(count_squares_v1(input).unwrap(), 30);
}

// ============================================================
// Grilles sans carré
// ============================================================

#[test]
fn empty_grid() {
    assert_eq!(count_squares_v1("").unwrap(), 0);
}

#[test]
fn grid_without_trees() {
    assert_eq!(count_squares_v1("...\n...\n...").unwrap(), 0);
}

#[test]
fn single_tree() {
    assert_eq!(count_squares_v1("#").unwrap(), 0);
}

#[test]
fn single_row() {
    assert_eq!(count_squares_v1("#####").unwrap(), 0);
}

#[test]
fn single_column() {
    assert_eq!(count_squares_v1("#\n#\n#\n#").unwrap(), 0);
}

// ============================================================
// Grilles rectangulaires
// ============================================================

#[test]
fn wide_rectangular_grid() {
    let input = "####\n####";

    assert_eq!(count_squares_v1(input).unwrap(), 3);
}

#[test]
fn tall_rectangular_grid() {
    let input = "##\n##\n##\n##";

    assert_eq!(count_squares_v1(input).unwrap(), 3);
}

// ============================================================
// Cas géométriques particuliers
// ============================================================

#[test]
fn reject_non_square_rectangle() {
    let input = "#..#\n....\n#..#";

    assert_eq!(count_squares_v1(input).unwrap(), 0);
}

#[test]
fn ignore_rotated_square() {
    let input = ".#.\n#.#\n.#.";

    assert_eq!(count_squares_v1(input).unwrap(), 0);
}

#[test]
fn count_squares_with_internal_trees() {
    let input = "###\n###\n###";

    // Quatre carrés de côté 1 et un carré de côté 2.
    assert_eq!(count_squares_v1(input).unwrap(), 5);
}

// ============================================================
// Validation des données
// ============================================================

#[test]
fn accept_trailing_newline() {
    assert_eq!(count_squares_v1("##\n##\n").unwrap(), 1);
}

#[test]
fn accept_windows_line_endings() {
    assert_eq!(count_squares_v1("##\r\n##\r\n").unwrap(), 1);
}

#[test]
fn reject_invalid_character() {
    assert!(count_squares_v1("#x\n##").is_err());
}

#[test]
fn reject_non_ascii_character() {
    assert!(count_squares_v1("#é\n##").is_err());
}

#[test]
fn reject_irregular_grid() {
    assert!(count_squares_v1("###\n##").is_err());
}

#[test]
fn reject_internal_empty_line() {
    assert!(count_squares_v1("##\n\n##").is_err());
}

// ============================================================
// Représentation de la grille
// ============================================================

#[test]
fn parse_grid_dimensions() {
    let grid = Grid::parse("#..#\n....\n#..#").unwrap();

    assert_eq!(grid.width, 4);
    assert_eq!(grid.height, 3);
}

#[test]
fn parse_tree_positions() {
    let grid = Grid::parse("#.\n.#").unwrap();

    assert!(grid.has_tree(0, 0));
    assert!(!grid.has_tree(1, 0));
    assert!(!grid.has_tree(0, 1));
    assert!(grid.has_tree(1, 1));
}

// ============================================================
// Données personnelles validées
// ============================================================

#[test]
fn personal_input_part1() {
    let input = include_str!("input.txt");

    assert_eq!(count_squares_v1(input).unwrap(), 329);
}

// ============================================================
// Partie 2 — Exemples officiels
// ============================================================

#[test]
fn part2_official_aligned_square() {
    let input = "#...#\n.....\n.....\n.....\n#...#";

    assert_eq!(count_all_squares_v1(input).unwrap(), 1);
}

#[test]
fn part2_official_rotated_square() {
    let input = ".#...\n....#\n.....\n#....\n...#.";

    assert_eq!(count_all_squares_v1(input).unwrap(), 1);
}

#[test]
fn part2_official_diamond_square() {
    let input = "..#..\n.....\n#...#\n.....\n..#..";

    assert_eq!(count_all_squares_v1(input).unwrap(), 1);
}

#[test]
fn part2_official_large_rotated_square() {
    let input = "....#..\n.......\n#......\n.......\n......#\n.......\n..#....";

    assert_eq!(count_all_squares_v1(input).unwrap(), 1);
}

#[test]
fn part2_official_six_aligned_and_rotated_squares() {
    let input = "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#";

    assert_eq!(count_all_squares_v1(input).unwrap(), 6);
}

#[test]
fn part2_official_six_rotated_squares() {
    let input = "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..";

    assert_eq!(count_all_squares_v1(input).unwrap(), 6);
}

#[test]
fn part2_official_irregular_forest() {
    let input = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";

    assert_eq!(count_all_squares_v1(input).unwrap(), 5);
}

#[test]
fn part2_official_full_grid() {
    let input = "#######\n#######\n#######\n#######\n#######\n#######\n#######";

    assert_eq!(count_all_squares_v1(input).unwrap(), 196);
}

// ============================================================
// Partie 2 — Cas complémentaires
// ============================================================

#[test]
fn part2_shared_example() {
    let input = include_str!("example.txt");

    assert_eq!(count_all_squares_v1(input).unwrap(), 6);
}

#[test]
fn part2_empty_grid() {
    assert_eq!(count_all_squares_v1("").unwrap(), 0);
}

#[test]
fn part2_grid_without_trees() {
    assert_eq!(count_all_squares_v1("...\n...\n...").unwrap(), 0);
}

#[test]
fn part2_insufficient_trees() {
    assert_eq!(count_all_squares_v1("##\n#.").unwrap(), 0);
}

#[test]
fn part2_single_row() {
    assert_eq!(count_all_squares_v1("#####").unwrap(), 0);
}

#[test]
fn part2_single_column() {
    assert_eq!(count_all_squares_v1("#\n#\n#\n#").unwrap(), 0);
}

#[test]
fn part2_single_small_square() {
    assert_eq!(count_all_squares_v1("##\n##").unwrap(), 1);
}

#[test]
fn part2_small_full_grid() {
    assert_eq!(count_all_squares_v1("###\n###\n###").unwrap(), 6);
}

#[test]
fn part2_five_by_five_full_grid() {
    let input = "#####\n#####\n#####\n#####\n#####";

    assert_eq!(count_all_squares_v1(input).unwrap(), 50);
}

#[test]
fn part2_rectangular_grid() {
    assert_eq!(count_all_squares_v1("####\n####").unwrap(), 3);
}

#[test]
fn part2_reject_rectangle() {
    assert_eq!(count_all_squares_v1("#..#\n....\n#..#").unwrap(), 0);
}

#[test]
fn part2_reject_invalid_character() {
    assert!(count_all_squares_v1("#x\n##").is_err());
}

#[test]
fn part2_reject_irregular_grid() {
    assert!(count_all_squares_v1("###\n##").is_err());
}

#[test]
fn part2_accept_windows_line_endings() {
    assert_eq!(count_all_squares_v1("##\r\n##\r\n").unwrap(), 1);
}

// ============================================================
// Méthodes géométriques
// ============================================================

#[test]
fn extract_tree_positions() {
    let grid = Grid::parse("#.#\n...\n.#.").unwrap();

    assert_eq!(grid.tree_positions(), vec![(0, 0), (2, 0), (1, 2)]);
}

#[test]
fn signed_coordinates_inside_grid() {
    let grid = Grid::parse("#.\n.#").unwrap();

    assert!(grid.has_tree_signed(0, 0));
    assert!(grid.has_tree_signed(1, 1));
    assert!(!grid.has_tree_signed(1, 0));
}

#[test]
fn signed_coordinates_outside_grid() {
    let grid = Grid::parse("##\n##").unwrap();

    assert!(!grid.has_tree_signed(-1, 0));
    assert!(!grid.has_tree_signed(0, -1));
    assert!(!grid.has_tree_signed(2, 0));
    assert!(!grid.has_tree_signed(0, 2));
}

#[test]
fn part2_includes_all_part1_squares() {
    let input = include_str!("input.txt");

    let aligned = count_squares_v1(input).unwrap();
    let all = count_all_squares_v1(input).unwrap();

    assert!(all >= aligned);
}

// ============================================================
// Partie 2 — Données personnelles validées
// ============================================================

#[test]
fn personal_input_part2() {
    let input = include_str!("input.txt");

    assert_eq!(count_all_squares_v1(input).unwrap(), 1622);
}

// ============================================================
// V2 — Validation des optimisations
// ============================================================

#[test]
fn v2_part1_shared_example() {
    let input = include_str!("example.txt");

    assert_eq!(count_squares_v2(input).unwrap(), 5);
}

#[test]
fn v2_part2_shared_example() {
    let input = include_str!("example.txt");

    assert_eq!(count_all_squares_v2(input).unwrap(), 6);
}

#[test]
fn v2_part1_personal_input() {
    let input = include_str!("input.txt");

    assert_eq!(count_squares_v2(input).unwrap(), 329);
}

#[test]
fn v2_part2_personal_input() {
    let input = include_str!("input.txt");

    assert_eq!(count_all_squares_v2(input).unwrap(), 1622);
}

#[test]
fn v2_part2_rotated_square() {
    let input = ".#...\n....#\n.....\n#....\n...#.";

    assert_eq!(count_all_squares_v2(input).unwrap(), 1);
}

#[test]
fn v2_part2_diamond_square() {
    let input = "..#..\n.....\n#...#\n.....\n..#..";

    assert_eq!(count_all_squares_v2(input).unwrap(), 1);
}

#[test]
fn v2_empty_grids() {
    assert_eq!(count_squares_v2("").unwrap(), 0);
    assert_eq!(count_all_squares_v2("").unwrap(), 0);
}

#[test]
fn v2_invalid_grids() {
    for input in ["#x\n##", "###\n##", "##\n\n##"] {
        assert!(count_squares_v2(input).is_err());
        assert!(count_all_squares_v2(input).is_err());
    }
}

#[test]
fn v2_full_grids_against_mathematical_formulas() {
    for size in 1_usize..=10 {
        let row = "#".repeat(size);
        let input = vec![row; size].join("\n");

        let n = size as u64;

        // Nombre de carrés alignés.
        let expected_part1 = n * (n - 1) * (2 * n - 1) / 6;

        // Nombre de carrés de toutes orientations.
        let expected_part2 = n * n * (n * n - 1) / 12;

        assert_eq!(
            count_squares_v2(&input).unwrap(),
            expected_part1,
            "Partie 1 : grille {size}x{size}"
        );

        assert_eq!(
            count_all_squares_v2(&input).unwrap(),
            expected_part2,
            "Partie 2 : grille {size}x{size}"
        );
    }
}

/// Construit une grille à partir d'un masque binaire.
///
/// Chaque bit indique la présence ou l'absence d'un arbre.
fn grid_from_mask(width: usize, height: usize, mask: usize) -> String {
    let mut input = String::new();

    for y in 0..height {
        for x in 0..width {
            let bit = y * width + x;

            let character = if mask & (1 << bit) != 0 { '#' } else { '.' };

            input.push(character);
        }

        input.push('\n');
    }

    input
}

/// Compare exhaustivement les V1 et V2 sur une dimension donnée.
fn compare_v1_v2_grids(width: usize, height: usize) {
    let configurations = 1_usize << (width * height);

    for mask in 0..configurations {
        let input = grid_from_mask(width, height, mask);

        let part1_v1 = count_squares_v1(&input).unwrap();
        let part1_v2 = count_squares_v2(&input).unwrap();

        let part2_v1 = count_all_squares_v1(&input).unwrap();
        let part2_v2 = count_all_squares_v2(&input).unwrap();

        assert_eq!(
            part1_v1, part1_v2,
            "Partie 1 : {width}x{height}, masque {mask}\n{input}"
        );

        assert_eq!(
            part2_v1, part2_v2,
            "Partie 2 : {width}x{height}, masque {mask}\n{input}"
        );

        assert!(part2_v2 >= part1_v2);
    }
}

#[test]
fn v2_exhaustive_grids_2x2() {
    compare_v1_v2_grids(2, 2);
}

#[test]
fn v2_exhaustive_grids_3x3() {
    compare_v1_v2_grids(3, 3);
}

#[test]
fn v2_exhaustive_grids_3x4() {
    compare_v1_v2_grids(3, 4);
}

#[test]
fn v2_exhaustive_grids_4x3() {
    compare_v1_v2_grids(4, 3);
}

#[test]
fn v2_exhaustive_grids_4x4() {
    compare_v1_v2_grids(4, 4);
}

// ============================================================
// V3 — Validation des optimisations
// ============================================================

#[test]
fn v3_tree_positions_by_row() {
    let grid = Grid::parse("#..#\n....\n.#.#\n##..").unwrap();

    assert_eq!(
        grid.trees_by_row(),
        vec![vec![0, 3], vec![], vec![1, 3], vec![0, 1],]
    );
}

#[test]
fn v3_shared_example() {
    let input = include_str!("example.txt");

    assert_eq!(count_squares_v3(input).unwrap(), 5);
    assert_eq!(count_all_squares_v3(input).unwrap(), 6);
}

#[test]
fn v3_personal_input() {
    let input = include_str!("input.txt");

    assert_eq!(count_squares_v3(input).unwrap(), 329);
    assert_eq!(count_all_squares_v3(input).unwrap(), 1622);
}

#[test]
fn v3_rotated_square() {
    let input = ".#...\n....#\n.....\n#....\n...#.";

    assert_eq!(count_squares_v3(input).unwrap(), 0);
    assert_eq!(count_all_squares_v3(input).unwrap(), 1);
}

#[test]
fn v3_large_rotated_square() {
    let input = "....#..\n.......\n#......\n.......\n......#\n.......\n..#....";

    assert_eq!(count_all_squares_v3(input).unwrap(), 1);
}

#[test]
fn v3_empty_and_small_grids() {
    for input in ["", "#", "#####", "#\n#\n#", "...\n..."] {
        assert_eq!(count_squares_v3(input).unwrap(), 0);
        assert_eq!(count_all_squares_v3(input).unwrap(), 0);
    }
}

#[test]
fn v3_invalid_grids() {
    for input in ["#x\n##", "###\n##", "##\n\n##", "#é\n##"] {
        assert!(count_squares_v3(input).is_err());
        assert!(count_all_squares_v3(input).is_err());
    }
}

#[test]
fn v3_full_grids_against_mathematical_formulas() {
    for size in 1_usize..=10 {
        let row = "#".repeat(size);
        let input = vec![row; size].join("\n");

        let n = size as u64;

        let expected_part1 = n * (n - 1) * (2 * n - 1) / 6;
        let expected_part2 = n * n * (n * n - 1) / 12;

        assert_eq!(count_squares_v3(&input).unwrap(), expected_part1);

        assert_eq!(count_all_squares_v3(&input).unwrap(), expected_part2);
    }
}

#[test]
fn v3_rectangular_grids() {
    for (width, height) in [(2, 10), (10, 2), (5, 8), (8, 5)] {
        let row = "#".repeat(width);
        let input = vec![row; height].join("\n");

        assert_eq!(
            count_squares_v3(&input).unwrap(),
            count_squares_v1(&input).unwrap()
        );

        assert_eq!(
            count_all_squares_v3(&input).unwrap(),
            count_all_squares_v1(&input).unwrap()
        );
    }
}

/// Compare les trois versions sur toutes les configurations
/// possibles d'une grille de dimensions données.
fn compare_v1_v2_v3_grids(width: usize, height: usize) {
    let configurations = 1_usize << (width * height);

    for mask in 0..configurations {
        let input = grid_from_mask(width, height, mask);

        let p1_v1 = count_squares_v1(&input).unwrap();
        let p1_v2 = count_squares_v2(&input).unwrap();
        let p1_v3 = count_squares_v3(&input).unwrap();

        let p2_v1 = count_all_squares_v1(&input).unwrap();
        let p2_v2 = count_all_squares_v2(&input).unwrap();
        let p2_v3 = count_all_squares_v3(&input).unwrap();

        assert_eq!(p1_v1, p1_v2);
        assert_eq!(
            p1_v1, p1_v3,
            "Partie 1 : {width}x{height}, masque {mask}\n{input}"
        );

        assert_eq!(p2_v1, p2_v2);
        assert_eq!(
            p2_v1, p2_v3,
            "Partie 2 : {width}x{height}, masque {mask}\n{input}"
        );

        assert!(p2_v3 >= p1_v3);
    }
}

#[test]
fn v3_exhaustive_grids_2x2() {
    compare_v1_v2_v3_grids(2, 2);
}

#[test]
fn v3_exhaustive_grids_3x3() {
    compare_v1_v2_v3_grids(3, 3);
}

#[test]
fn v3_exhaustive_grids_3x4() {
    compare_v1_v2_v3_grids(3, 4);
}

#[test]
fn v3_exhaustive_grids_4x3() {
    compare_v1_v2_v3_grids(4, 3);
}

#[test]
fn v3_exhaustive_grids_4x4() {
    compare_v1_v2_v3_grids(4, 4);
}

// ============================================================
// V4 — Validation de la représentation binaire
// ============================================================

#[test]
fn v4_bit_grid_dimensions() {
    let grid = BitGrid::parse("#..#\n....\n#..#").unwrap();

    assert_eq!(grid.width, 4);
    assert_eq!(grid.height, 3);
    assert_eq!(grid.words_per_row, 1);
}

#[test]
fn v4_bit_grid_tree_positions() {
    let grid = BitGrid::parse("#.#.\n.#.#").unwrap();

    assert!(grid.has_tree(0, 0));
    assert!(!grid.has_tree(1, 0));
    assert!(grid.has_tree(2, 0));
    assert!(grid.has_tree(1, 1));
    assert!(grid.has_tree(3, 1));
}

#[test]
fn v4_low_bits_masks() {
    assert_eq!(low_bits_mask(0), 0);
    assert_eq!(low_bits_mask(1), 1);
    assert_eq!(low_bits_mask(4), 0b1111);
    assert_eq!(low_bits_mask(63), u64::MAX >> 1);
    assert_eq!(low_bits_mask(64), u64::MAX);
}

#[test]
fn v4_word_boundaries() {
    for width in [63, 64, 65, 127, 128, 129, 141, 193] {
        let row = "#".repeat(width);
        let grid = BitGrid::parse(&row).unwrap();

        assert_eq!(grid.width, width);
        assert_eq!(grid.words_per_row, width.div_ceil(64));

        for x in 0..width {
            assert!(grid.has_tree(x, 0));
        }

        // Les bits inutilisés doivent rester à zéro.
        let remaining = width % 64;

        if remaining != 0 {
            assert_eq!(
                grid.row(0).last().copied().unwrap(),
                low_bits_mask(remaining)
            );
        }
    }
}

#[test]
fn v4_shared_example() {
    let input = include_str!("example.txt");

    assert_eq!(count_squares_v4(input).unwrap(), 5);
    assert_eq!(count_all_squares_v4(input).unwrap(), 6);
}

#[test]
fn v4_personal_input() {
    let input = include_str!("input.txt");

    assert_eq!(count_squares_v4(input).unwrap(), 329);
    assert_eq!(count_all_squares_v4(input).unwrap(), 1622);
}

#[test]
fn v4_empty_and_small_grids() {
    for input in ["", "#", "#####", "#\n#\n#", "...\n..."] {
        assert_eq!(count_squares_v4(input).unwrap(), 0);
        assert_eq!(count_all_squares_v4(input).unwrap(), 0);
    }
}

#[test]
fn v4_invalid_grids() {
    for input in ["#x\n##", "###\n##", "##\n\n##", "#é\n##"] {
        assert!(count_squares_v4(input).is_err());
        assert!(count_all_squares_v4(input).is_err());
    }
}

#[test]
fn v4_full_grids_against_mathematical_formulas() {
    for size in 1_usize..=10 {
        let row = "#".repeat(size);
        let input = vec![row; size].join("\n");

        let n = size as u64;

        let expected_part1 = n * (n - 1) * (2 * n - 1) / 6;
        let expected_part2 = n * n * (n * n - 1) / 12;

        assert_eq!(count_squares_v4(&input).unwrap(), expected_part1);

        assert_eq!(count_all_squares_v4(&input).unwrap(), expected_part2);
    }
}

/// Construit une grille à partir de coordonnées d'arbres.
fn v4_grid_from_positions(width: usize, height: usize, positions: &[(usize, usize)]) -> String {
    let mut cells = vec![vec![b'.'; width]; height];

    for &(x, y) in positions {
        cells[y][x] = b'#';
    }

    cells
        .into_iter()
        .map(|row| String::from_utf8(row).unwrap())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn v4_aligned_squares_crossing_word_boundaries() {
    for (x, side) in [
        (63, 1),
        (62, 3),
        (0, 63),
        (0, 64),
        (0, 65),
        (63, 64),
        (0, 128),
        (0, 192),
    ] {
        let input = v4_grid_from_positions(
            x + side + 1,
            side + 1,
            &[(x, 0), (x + side, 0), (x, side), (x + side, side)],
        );

        assert_eq!(count_squares_v4(&input).unwrap(), 1);
        assert_eq!(count_all_squares_v4(&input).unwrap(), 1);
    }
}

#[test]
fn v4_rotated_square_crossing_word_boundaries() {
    let input = v4_grid_from_positions(130, 10, &[(63, 0), (66, 1), (65, 4), (62, 3)]);

    assert_eq!(count_squares_v4(&input).unwrap(), 0);
    assert_eq!(count_all_squares_v4(&input).unwrap(), 1);
}

#[test]
fn v4_rectangular_grids() {
    for (width, height) in [
        (2, 10),
        (10, 2),
        (63, 5),
        (64, 5),
        (65, 5),
        (129, 5),
        (5, 129),
    ] {
        let row = "#".repeat(width);
        let input = vec![row; height].join("\n");

        assert_eq!(
            count_squares_v4(&input).unwrap(),
            count_squares_v3(&input).unwrap()
        );

        assert_eq!(
            count_all_squares_v4(&input).unwrap(),
            count_all_squares_v3(&input).unwrap()
        );
    }
}

/// Compare les V3 et V4 sur toutes les configurations possibles.
fn compare_v3_v4_grids(width: usize, height: usize) {
    let configurations = 1_usize << (width * height);

    for mask in 0..configurations {
        let input = grid_from_mask(width, height, mask);

        let p1_v3 = count_squares_v3(&input).unwrap();
        let p1_v4 = count_squares_v4(&input).unwrap();

        let p2_v3 = count_all_squares_v3(&input).unwrap();
        let p2_v4 = count_all_squares_v4(&input).unwrap();

        assert_eq!(
            p1_v3, p1_v4,
            "Partie 1 : {width}x{height}, masque {mask}\n{input}"
        );

        assert_eq!(
            p2_v3, p2_v4,
            "Partie 2 : {width}x{height}, masque {mask}\n{input}"
        );

        assert!(p2_v4 >= p1_v4);
    }
}

#[test]
fn v4_exhaustive_grids_2x2() {
    compare_v3_v4_grids(2, 2);
}

#[test]
fn v4_exhaustive_grids_3x3() {
    compare_v3_v4_grids(3, 3);
}

#[test]
fn v4_exhaustive_grids_3x4() {
    compare_v3_v4_grids(3, 4);
}

#[test]
fn v4_exhaustive_grids_4x3() {
    compare_v3_v4_grids(4, 3);
}

#[test]
fn v4_exhaustive_grids_4x4() {
    compare_v3_v4_grids(4, 4);
}

// ============================================================
// V5 — Grille plate et diagonales
// ============================================================

#[test]
fn v5_flat_grid_dimensions() {
    let grid = FlatGrid::parse("#..#\n....\n#..#").unwrap();

    assert_eq!(grid.width, 4);
    assert_eq!(grid.height, 3);
    assert_eq!(grid.cells.len(), 12);
}

#[test]
fn v5_flat_grid_tree_positions() {
    let grid = FlatGrid::parse("#.#\n.#.").unwrap();

    assert_eq!(grid.rows, vec![vec![0, 2], vec![1]]);

    assert!(grid.has_tree(0, 0));
    assert!(grid.has_tree(2, 0));
    assert!(grid.has_tree(1, 1));
    assert!(!grid.has_tree(1, 0));
}

#[test]
fn v5_signed_coordinates() {
    let grid = FlatGrid::parse("##\n##").unwrap();

    assert!(grid.has_tree_signed(0, 0));
    assert!(grid.has_tree_signed(1, 1));

    assert!(!grid.has_tree_signed(-1, 0));
    assert!(!grid.has_tree_signed(0, -1));
    assert!(!grid.has_tree_signed(2, 0));
    assert!(!grid.has_tree_signed(0, 2));
}

#[test]
fn v5_shared_example() {
    let input = include_str!("example.txt");

    assert_eq!(count_squares_v5(input).unwrap(), 5);
    assert_eq!(count_all_squares_v5(input).unwrap(), 6);
}

#[test]
fn v5_personal_input() {
    let input = include_str!("input.txt");

    assert_eq!(count_squares_v5(input).unwrap(), 329);
    assert_eq!(count_all_squares_v5(input).unwrap(), 1622);
}

#[test]
fn v5_empty_and_small_grids() {
    for input in ["", "#", "#####", "#\n#\n#", "...\n..."] {
        assert_eq!(count_squares_v5(input).unwrap(), 0);
        assert_eq!(count_all_squares_v5(input).unwrap(), 0);
    }
}

#[test]
fn v5_invalid_grids() {
    for input in ["#x\n##", "###\n##", "##\n\n##", "#é\n##"] {
        assert!(count_squares_v5(input).is_err());
        assert!(count_all_squares_v5(input).is_err());
    }
}

#[test]
fn v5_aligned_square() {
    assert_eq!(count_all_squares_v5("##\n##").unwrap(), 1);
}

#[test]
fn v5_horizontal_diagonal() {
    let input = ".#.\n#.#\n.#.";

    assert_eq!(count_squares_v5(input).unwrap(), 0);
    assert_eq!(count_all_squares_v5(input).unwrap(), 1);
}

#[test]
fn v5_rotated_square() {
    let input = ".#...\n....#\n.....\n#....\n...#.";

    assert_eq!(count_squares_v5(input).unwrap(), 0);
    assert_eq!(count_all_squares_v5(input).unwrap(), 1);
}

#[test]
fn v5_reject_non_integer_corners() {
    let input = "##.\n...\n...";

    assert_eq!(count_all_squares_v5(input).unwrap(), 0);
}

#[test]
fn v5_full_grids_against_mathematical_formulas() {
    for size in 1_usize..=10 {
        let row = "#".repeat(size);
        let input = vec![row; size].join("\n");

        let n = size as u64;

        assert_eq!(
            count_squares_v5(&input).unwrap(),
            n * (n - 1) * (2 * n - 1) / 6
        );

        assert_eq!(
            count_all_squares_v5(&input).unwrap(),
            n * n * (n * n - 1) / 12
        );
    }
}

#[test]
fn v5_rectangular_grids() {
    for (width, height) in [(2, 10), (10, 2), (65, 5), (5, 65), (141, 5)] {
        let row = "#".repeat(width);
        let input = vec![row; height].join("\n");

        assert_eq!(
            count_squares_v5(&input).unwrap(),
            count_squares_v3(&input).unwrap()
        );

        assert_eq!(
            count_all_squares_v5(&input).unwrap(),
            count_all_squares_v3(&input).unwrap()
        );
    }
}

/// Comparaison exhaustive des V3, V4 et V5.
fn compare_v3_v4_v5_grids(width: usize, height: usize) {
    let configurations = 1_usize << (width * height);

    for mask in 0..configurations {
        let input = grid_from_mask(width, height, mask);

        let p1 = count_squares_v3(&input).unwrap();
        let p2 = count_all_squares_v3(&input).unwrap();

        assert_eq!(count_squares_v4(&input).unwrap(), p1);
        assert_eq!(count_all_squares_v4(&input).unwrap(), p2);

        assert_eq!(
            count_squares_v5(&input).unwrap(),
            p1,
            "Partie 1 : {width}x{height}, masque {mask}"
        );

        assert_eq!(
            count_all_squares_v5(&input).unwrap(),
            p2,
            "Partie 2 : {width}x{height}, masque {mask}"
        );
    }
}

#[test]
fn v5_exhaustive_grids_2x2() {
    compare_v3_v4_v5_grids(2, 2);
}

#[test]
fn v5_exhaustive_grids_3x3() {
    compare_v3_v4_v5_grids(3, 3);
}

#[test]
fn v5_exhaustive_grids_3x4() {
    compare_v3_v4_v5_grids(3, 4);
}

#[test]
fn v5_exhaustive_grids_4x3() {
    compare_v3_v4_v5_grids(4, 3);
}

#[test]
fn v5_exhaustive_grids_4x4() {
    compare_v3_v4_v5_grids(4, 4);
}

// ============================================================
// Benchmark comparatif final — V1 à V5
// ============================================================

#[test]
#[ignore = "Benchmark comparatif à exécuter en mode release"]
fn benchmark_day03_versions() {
    use std::hint::black_box;
    use std::time::{Duration, Instant};

    const CAMPAIGNS: usize = 3;
    const WARMUP: usize = 100;
    const ITERATIONS: usize = 1000;
    const VERSION_COUNT: usize = 5;

    type NumericSolver = fn(&str) -> Result<u64, String>;

    let input = include_str!("input.txt");

    let part1_versions: [NumericSolver; VERSION_COUNT] = [
        count_squares_v1,
        count_squares_v2,
        count_squares_v3,
        count_squares_v4,
        count_squares_v5,
    ];

    let part2_versions: [NumericSolver; VERSION_COUNT] = [
        count_all_squares_v1,
        count_all_squares_v2,
        count_all_squares_v3,
        count_all_squares_v4,
        count_all_squares_v5,
    ];

    /// Calcule la médiane d'un ensemble de durées.
    fn median(samples: &mut [Duration]) -> Duration {
        samples.sort_unstable();

        let middle = samples.len() / 2;

        if samples.len().is_multiple_of(2) {
            (samples[middle - 1] + samples[middle]) / 2
        } else {
            samples[middle]
        }
    }

    /// Convertit une durée en microsecondes.
    fn micros(duration: Duration) -> f64 {
        duration.as_secs_f64() * 1_000_000.0
    }

    println!();
    println!("==============================================");
    println!("     DAY 03 - BENCHMARK COMPARATIF FINAL");
    println!("==============================================");
    println!("Campagnes   : {CAMPAIGNS}");
    println!("Prechauffage: {WARMUP}");
    println!("Iterations  : {ITERATIONS}");
    println!("Versions    : {VERSION_COUNT}");

    for (part, versions, expected) in [(1, part1_versions, 329_u64), (2, part2_versions, 1622_u64)]
    {
        let mut campaign_medians = [[Duration::ZERO; VERSION_COUNT]; CAMPAIGNS];

        println!();
        println!("==============================================");
        println!("PARTIE {part} - Resultat attendu : {expected}");
        println!("==============================================");

        for (campaign, medians) in campaign_medians.iter_mut().enumerate() {
            println!();
            println!("Campagne {}/{}", campaign + 1, CAMPAIGNS);

            // Rotation de l'ordre pour limiter les biais.
            for offset in 0..VERSION_COUNT {
                let index = (campaign + offset) % VERSION_COUNT;
                let solver = versions[index];

                // Vérification préalable.
                assert_eq!(solver(input).unwrap(), expected);

                // Préchauffage.
                for _ in 0..WARMUP {
                    let result = black_box(solver(black_box(input))).unwrap();

                    assert_eq!(result, expected);
                }

                let mut samples = Vec::with_capacity(ITERATIONS);

                // Mesures individuelles.
                for _ in 0..ITERATIONS {
                    let start = Instant::now();

                    let result = black_box(solver(black_box(input)));

                    let elapsed = start.elapsed();

                    // Validation en dehors du chronométrage.
                    assert_eq!(result.unwrap(), expected);

                    samples.push(elapsed);
                }

                let average = samples.iter().copied().sum::<Duration>() / ITERATIONS as u32;

                let med = median(&mut samples);

                medians[index] = med;

                println!(
                    "V{} | Min: {:>10.3} us | Moy: {:>10.3} us | Med: {:>10.3} us | Max: {:>10.3} us",
                    index + 1,
                    micros(samples[0]),
                    micros(average),
                    micros(med),
                    micros(samples[samples.len() - 1])
                );
            }
        }

        // Synthèse des trois campagnes.
        let mut final_medians = [Duration::ZERO; VERSION_COUNT];

        for (index, final_median) in final_medians.iter_mut().enumerate() {
            let mut samples = campaign_medians.map(|medians| medians[index]);

            *final_median = median(&mut samples);
        }

        let reference = micros(final_medians[0]);

        println!();
        println!("SYNTHESE FINALE - PARTIE {part}");
        println!("----------------------------------------------");

        for (index, &duration) in final_medians.iter().enumerate() {
            let time = micros(duration);
            let gain = (1.0 - time / reference) * 100.0;
            let speedup = reference / time;

            println!(
                "V{} | Mediane: {:>10.3} us | Gain: {:>7.2}% | x{:.2}",
                index + 1,
                time,
                gain,
                speedup
            );
        }

        let best = final_medians
            .iter()
            .enumerate()
            .min_by_key(|(_, duration)| *duration)
            .unwrap();

        println!();
        println!(
            "MEILLEURE VERSION : V{} ({:.3} us)",
            best.0 + 1,
            micros(*best.1)
        );
    }

    println!();
    println!("Benchmark termine avec succes.");
}
