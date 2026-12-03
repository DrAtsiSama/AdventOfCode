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
