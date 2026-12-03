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
