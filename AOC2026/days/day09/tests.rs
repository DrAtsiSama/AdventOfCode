use super::*;

const EXAMPLE: &str = include_str!("example.txt");
const SMALL: &str = include_str!("example_small.txt");
const LARGE: &str = include_str!("example_large.txt");
const PERSONAL: &str = include_str!("input.txt");

const EXPECTED_EXAMPLE: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

const EXPECTED_LARGE: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

fn board(input: &str) -> Board {
    parse_input(input).unwrap()
}

fn repaired_board(input: &str) -> Board {
    let mut result = board(input);
    repair_board(&mut result).unwrap();
    result
}

// ============================================================
// 01-10 : Parsing
// ============================================================

#[test]
fn v1_01_parse_empty() {
    assert!(parse_input("").is_err());
}

#[test]
fn v1_02_parse_zero_width() {
    assert!(parse_input("\n").is_err());
}

#[test]
fn v1_03_parse_single_tile() {
    assert_eq!(board("#"), vec![vec![b'#']]);
}

#[test]
fn v1_04_parse_rectangular() {
    assert_eq!(board("...\n...").len(), 2);
}

#[test]
fn v1_05_parse_non_rectangular() {
    assert!(parse_input("...\n..").is_err());
}

#[test]
fn v1_06_parse_invalid_character() {
    assert!(parse_input("X").is_err());
}

#[test]
fn v1_07_parse_all_symbols() {
    assert_eq!(board("#.|-F7LJ")[0], b"#.|-F7LJ");
}

#[test]
fn v1_08_parse_trailing_newline() {
    assert_eq!(board("..\n..\n").len(), 2);
}

#[test]
fn v1_09_parse_crlf() {
    assert_eq!(board("..\r\n..\r\n"), board("..\n.."));
}

#[test]
fn v1_10_parse_personal_dimensions() {
    let grid = board(PERSONAL);
    assert_eq!(grid.len(), 140);
    assert!(grid.iter().all(|row| row.len() == 140));
}

// ============================================================
// 11-20 : Masques et directions
// ============================================================

#[test]
fn v1_11_mask_vertical() {
    assert_eq!(trace_mask(b'|'), Some(UP | DOWN));
}

#[test]
fn v1_12_mask_horizontal() {
    assert_eq!(trace_mask(b'-'), Some(LEFT | RIGHT));
}

#[test]
fn v1_13_mask_f() {
    assert_eq!(trace_mask(b'F'), Some(DOWN | RIGHT));
}

#[test]
fn v1_14_mask_seven() {
    assert_eq!(trace_mask(b'7'), Some(DOWN | LEFT));
}

#[test]
fn v1_15_mask_l() {
    assert_eq!(trace_mask(b'L'), Some(UP | RIGHT));
}

#[test]
fn v1_16_mask_j() {
    assert_eq!(trace_mask(b'J'), Some(UP | LEFT));
}

#[test]
fn v1_17_mask_obstruction() {
    assert_eq!(trace_mask(b'#'), None);
}

#[test]
fn v1_18_mask_damaged() {
    assert_eq!(trace_mask(b'.'), None);
}

#[test]
fn v1_19_mask_invalid() {
    assert_eq!(trace_mask(b'X'), None);
}

#[test]
fn v1_20_all_shapes_have_two_connections() {
    for (_, mask) in SHAPES {
        assert_eq!(mask.count_ones(), 2);
    }
}

// ============================================================
// 21-30 : Contraintes de voisinage
// ============================================================

#[test]
fn v1_21_neighbor_up() {
    assert_eq!(neighbor(&board("F7\nLJ"), 0, 1, UP), Some(b'F'));
}

#[test]
fn v1_22_neighbor_right() {
    assert_eq!(neighbor(&board("F7\nLJ"), 0, 0, RIGHT), Some(b'7'));
}

#[test]
fn v1_23_neighbor_down() {
    assert_eq!(neighbor(&board("F7\nLJ"), 0, 0, DOWN), Some(b'L'));
}

#[test]
fn v1_24_neighbor_left() {
    assert_eq!(neighbor(&board("F7\nLJ"), 1, 0, LEFT), Some(b'F'));
}

#[test]
fn v1_25_neighbor_outside() {
    let grid = board(".");
    for (direction, _) in DIRECTIONS {
        assert_eq!(neighbor(&grid, 0, 0, direction), None);
    }
}

#[test]
fn v1_26_constraints_top_left() {
    assert_eq!(constraints(&board("..\n.."), 0, 0), (0, UP | LEFT));
}

#[test]
fn v1_27_constraints_obstruction() {
    assert_eq!(constraints(&board("...\n..#\n..."), 1, 1), (0, RIGHT));
}

#[test]
fn v1_28_constraints_required_connection() {
    assert_eq!(constraints(&board("...\nF..\n..."), 1, 1), (LEFT, 0));
}

#[test]
fn v1_29_constraints_forbidden_connection() {
    assert_eq!(constraints(&board("...\n|..\n..."), 1, 1), (0, LEFT));
}

#[test]
fn v1_30_constraints_two_required() {
    assert_eq!(
        constraints(&board("...\nF.7\n..."), 1, 1),
        (LEFT | RIGHT, 0)
    );
}

// ============================================================
// 31-40 : Deduction et propagation
// ============================================================

#[test]
fn v1_31_deduce_no_information() {
    assert_eq!(deduce_tile(0, 0).unwrap(), None);
}

#[test]
fn v1_32_deduce_top_left() {
    assert_eq!(deduce_tile(0, UP | LEFT).unwrap(), Some(b'F'));
}

#[test]
fn v1_33_deduce_top_right() {
    assert_eq!(deduce_tile(0, UP | RIGHT).unwrap(), Some(b'7'));
}

#[test]
fn v1_34_deduce_bottom_left() {
    assert_eq!(deduce_tile(0, DOWN | LEFT).unwrap(), Some(b'L'));
}

#[test]
fn v1_35_deduce_bottom_right() {
    assert_eq!(deduce_tile(0, DOWN | RIGHT).unwrap(), Some(b'J'));
}

#[test]
fn v1_36_deduce_horizontal() {
    assert_eq!(deduce_tile(LEFT | RIGHT, 0).unwrap(), Some(b'-'));
}

#[test]
fn v1_37_deduce_vertical() {
    assert_eq!(deduce_tile(UP | DOWN, 0).unwrap(), Some(b'|'));
}

#[test]
fn v1_38_deduce_contradiction() {
    assert!(deduce_tile(UP | DOWN | LEFT, 0).is_err());
    assert!(deduce_tile(UP, UP).is_err());
    assert!(deduce_tile(0, UP | DOWN | LEFT).is_err());
}

#[test]
fn v1_39_repair_two_by_two() {
    assert_eq!(repaired_board("..\n.."), board("F7\nLJ"));
}

#[test]
fn v1_40_repair_fixed_point() {
    let mut grid = repaired_board(EXAMPLE);
    assert_eq!(repair_pass(&mut grid).unwrap(), 0);
}

// ============================================================
// 41-45 : Temps d'impression
// ============================================================

#[test]
fn v1_41_base_print_times() {
    let expected = [
        (b'|', 2),
        (b'-', 3),
        (b'F', 5),
        (b'7', 7),
        (b'L', 11),
        (b'J', 13),
    ];

    for (tile, time) in expected {
        assert_eq!(base_print_time(tile), time);
    }
}

#[test]
fn v1_42_unknown_and_obstruction_cost_zero() {
    assert_eq!(base_print_time(b'.'), 0);
    assert_eq!(base_print_time(b'#'), 0);
    assert_eq!(print_time(&board(".#\n#.")), 0);
}

#[test]
fn v1_43_horizontal_position_factor() {
    assert_eq!(print_time(&board("#J")), 13 * 1001);
}

#[test]
fn v1_44_vertical_position_factor() {
    assert_eq!(print_time(&board("#\nJ")), 13 * 2);
}

#[test]
fn v1_45_position_factor_2026() {
    let mut grid = vec![vec![b'#'; 3]; 26];
    grid[25][2] = b'J';

    assert_eq!(print_time(&grid), 26338);
}

// ============================================================
// 46-50 : Resolution complete
// ============================================================

#[test]
fn v1_46_solve_example() {
    assert_eq!(solve_part1_v1(EXAMPLE).unwrap(), 290521);
}

#[test]
fn v1_47_solve_small() {
    assert_eq!(solve_part1_v1(SMALL).unwrap(), 50104);
}

#[test]
fn v1_48_solve_large() {
    assert_eq!(solve_part1_v1(LARGE).unwrap(), 1853455);
}

#[test]
fn v1_49_repaired_example_boards() {
    assert_eq!(repaired_board(EXAMPLE), board(EXPECTED_EXAMPLE));

    assert_eq!(repaired_board(LARGE), board(EXPECTED_LARGE));
}

#[test]
fn v1_50_solve_personal_consistency() {
    let grid = repaired_board(PERSONAL);
    let result = solve_part1_v1(PERSONAL).unwrap();

    assert_eq!(result, print_time(&grid));
    assert_eq!(result, 7_948_364_570_u64);
    assert!(result > u64::from(u32::MAX));

    assert_eq!(part1(PERSONAL).unwrap(), result.to_string());
}
