use super::*;

const EXAMPLE: &str = include_str!("example.txt");
const SMALL: &str = include_str!("example_small.txt");
const LARGE: &str = include_str!("example_large.txt");
const PERSONAL: &str = include_str!("input.txt");

// ============================================================
// 01-08 : Encodage compact
// ============================================================

#[test]
fn v2_01_encode() {
    assert_eq!(encode(6, 9), 0x96);
}

#[test]
fn v2_02_opened() {
    assert_eq!(opened(0x96), 6);
}

#[test]
fn v2_03_closed() {
    assert_eq!(closed(0x96), 9);
}

#[test]
fn v2_04_unknown() {
    assert_eq!(unknown(0), ALL);
    assert_eq!(unknown(encode(UP, LEFT)), RIGHT | DOWN);
}

#[test]
fn v2_05_complete_shapes() {
    for shape in SHAPES {
        let state = complete(shape);

        assert_eq!(opened(state), shape);
        assert_eq!(unknown(state), 0);
        assert_eq!(opened(state) & closed(state), 0);
    }
}

#[test]
fn v2_06_trace_masks() {
    for (tile, mask) in [
        (b'|', 5),
        (b'-', 10),
        (b'F', 6),
        (b'7', 12),
        (b'L', 3),
        (b'J', 9),
    ] {
        assert_eq!(trace_mask(tile), Some(mask));
    }

    assert_eq!(trace_mask(b'.'), None);
    assert_eq!(trace_mask(b'#'), None);
}

#[test]
fn v2_07_trace_costs() {
    for (mask, cost) in [(5, 2), (10, 3), (6, 5), (12, 7), (3, 11), (9, 13)] {
        assert_eq!(trace_cost(mask), cost);
    }
}

#[test]
fn v2_08_opposite_directions() {
    for direction in DIRECTIONS {
        assert_eq!(opposite(opposite(direction)), direction);

        assert_ne!(opposite(direction), direction);
    }
}

// ============================================================
// 09-14 : Grille contigue
// ============================================================

#[test]
fn v2_09_dimensions() {
    let grid = Grid::parse(EXAMPLE).unwrap();

    assert_eq!(grid.width, 6);
    assert_eq!(grid.height, 6);
    assert_eq!(grid.cells.len(), 36);
}

#[test]
fn v2_10_active_count() {
    let grid = Grid::parse(EXAMPLE).unwrap();

    assert_eq!(grid.total, 34);
}

#[test]
fn v2_11_personal_dimensions() {
    let grid = Grid::parse(PERSONAL).unwrap();

    assert_eq!(grid.width, 140);
    assert_eq!(grid.height, 140);
    assert_eq!(grid.cells.len(), 19600);
    assert_eq!(grid.total, 19000);
}

#[test]
fn v2_12_neighbors() {
    let grid = Grid::parse("...\n...\n...").unwrap();

    assert_eq!(grid.neighbor(4, UP), Some(1));
    assert_eq!(grid.neighbor(4, RIGHT), Some(5));
    assert_eq!(grid.neighbor(4, DOWN), Some(7));
    assert_eq!(grid.neighbor(4, LEFT), Some(3));
}

#[test]
fn v2_13_boundaries() {
    let grid = Grid::parse("..\n..").unwrap();

    assert_eq!(grid.neighbor(0, UP), None);
    assert_eq!(grid.neighbor(0, LEFT), None);
    assert_eq!(grid.neighbor(1, RIGHT), None);
    assert_eq!(grid.neighbor(3, DOWN), None);
}

#[test]
fn v2_14_obstacles() {
    let grid = Grid::parse(".#\n..").unwrap();

    assert_eq!(grid.cells[1], BLOCKED);
    assert_eq!(grid.total, 3);
    assert_eq!(grid.local_constraints(0), (0, UP | RIGHT | LEFT));
}

// ============================================================
// 15-20 : Partie 1
// ============================================================

#[test]
fn v2_15_p1_example() {
    assert_eq!(solve_part1(EXAMPLE).unwrap(), 290521);
}

#[test]
fn v2_16_p1_small() {
    assert_eq!(solve_part1(SMALL).unwrap(), 50104);
}

#[test]
fn v2_17_p1_large() {
    assert_eq!(solve_part1(LARGE).unwrap(), 1853455);
}

#[test]
fn v2_18_p1_personal() {
    assert_eq!(solve_part1(PERSONAL).unwrap(), 7_948_364_570);
}

#[test]
fn v2_19_p1_corner_propagation() {
    let mut grid = Grid::parse("..\n..").unwrap();

    assert!(grid.propagate_shapes().unwrap());
    assert_eq!(grid.cells[0], complete(6));
}

#[test]
fn v2_20_p1_fixed_point() {
    let mut grid = Grid::parse(EXAMPLE).unwrap();

    while grid.propagate_shapes().unwrap() {}

    assert!(!grid.propagate_shapes().unwrap());
    assert_eq!(grid.print_time(), 290521);
}

// ============================================================
// 21-30 : Partie 2
// ============================================================

#[test]
fn v2_21_p2_example() {
    assert_eq!(solve_part2(EXAMPLE).unwrap(), 662985);
}

#[test]
fn v2_22_p2_small() {
    assert_eq!(solve_part2(SMALL).unwrap(), 50104);
}

#[test]
fn v2_23_p2_large() {
    assert_eq!(solve_part2(LARGE).unwrap(), 2663193);
}

#[test]
fn v2_24_p2_personal() {
    assert_eq!(solve_part2(PERSONAL).unwrap(), 8_651_487_363);
}

#[test]
fn v2_25_p2_personal_without_fallback() {
    assert_eq!(solve_part2_compact(PERSONAL).unwrap(), Some(8_651_487_363));
}

#[test]
fn v2_26_p2_reciprocal_edge() {
    let mut grid = Grid::parse("..\n..").unwrap();

    grid.initialize_edges().unwrap();
    grid.set_edge(0, RIGHT, true).unwrap();

    assert_ne!(opened(grid.cells[0]) & RIGHT, 0);
    assert_ne!(opened(grid.cells[1]) & LEFT, 0);
}

#[test]
fn v2_27_p2_conflicting_edge() {
    let mut grid = Grid::parse("..\n..").unwrap();

    grid.initialize_edges().unwrap();
    grid.set_edge(0, RIGHT, true).unwrap();

    assert!(grid.set_edge(0, RIGHT, false).is_err());
}

#[test]
fn v2_28_p2_disjoint_loops() {
    assert!(solve_part2("F7#F7\nLJ#LJ").is_err());
}

#[test]
fn v2_29_p2_prevent_subcycle() {
    let mut grid = Grid::parse("....\n....").unwrap();

    grid.initialize_edges().unwrap();

    grid.set_edge(0, RIGHT, true).unwrap();
    grid.set_edge(1, DOWN, true).unwrap();
    grid.set_edge(5, LEFT, true).unwrap();

    assert!(grid.prevent_subcycles().unwrap());

    assert_ne!(closed(grid.cells[0]) & DOWN, 0);
    assert_ne!(closed(grid.cells[4]) & UP, 0);
}

#[test]
fn v2_30_p2_impossible_inputs() {
    // Une piste entierement fermee ne doit jamais
    // etre confondue avec un obstacle.
    assert_ne!(BLOCKED, encode(0, ALL));

    let mut grid = Grid::parse(".").unwrap();

    grid.initialize_edges().unwrap();

    assert_ne!(grid.cells[0], BLOCKED);
    assert_eq!(opened(grid.cells[0]), 0);
    assert_eq!(closed(grid.cells[0]), ALL);
    assert!(grid.propagate_degrees().is_err());

    // Un obstacle doit rester inchange.
    let mut obstacle = Grid::parse("#").unwrap();

    assert!(!obstacle.set_edge(0, UP, false).unwrap());
    assert!(obstacle.set_edge(0, UP, true).is_err());
    assert_eq!(obstacle.cells[0], BLOCKED);

    for input in ["", "X", ".", "##\n##", "...\n...\n...", "..#..\n..#.."] {
        assert!(
            solve_part2(input).is_err(),
            "Entree invalide acceptee : {input:?}"
        );
    }
}
