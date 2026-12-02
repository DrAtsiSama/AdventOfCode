use super::*;

#[test]
fn official_example_part1() {
    let input = include_str!("example.txt");

    assert_eq!(part1(input).unwrap(), "16");
}

#[test]
fn official_forward_sequence() {
    assert_eq!(part1("roygbv").unwrap(), "11");
}

#[test]
fn official_reverse_sequence() {
    assert_eq!(part1("vbgyor").unwrap(), "30");
}

#[test]
fn official_repeated_violet() {
    assert_eq!(part1("vvvvvv").unwrap(), "35");
}

#[test]
fn move_to_next_orange() {
    assert_eq!(part1("o").unwrap(), "1");
}

#[test]
fn move_to_next_red() {
    assert_eq!(part1("r").unwrap(), "6");
}

#[test]
fn move_to_next_violet() {
    assert_eq!(part1("v").unwrap(), "5");
}

#[test]
fn repeat_same_color() {
    assert_eq!(part1("rrr").unwrap(), "18");
}

#[test]
fn wrap_around_cycle() {
    assert_eq!(part1("vr").unwrap(), "6");
}

#[test]
fn accept_trailing_newline() {
    assert_eq!(part1("obbvb\n").unwrap(), "16");
}

#[test]
fn accept_empty_program() {
    assert_eq!(part1("").unwrap(), "0");
}

#[test]
fn reject_invalid_instruction() {
    assert!(part1("obxvb").is_err());
}

#[test]
fn reject_internal_whitespace() {
    assert!(part1("ob bvb").is_err());
}

#[test]
fn reject_non_ascii_instruction() {
    assert!(part1("obévb").is_err());
}

#[test]
fn validate_color_indices() {
    for (index, color) in COLORS.iter().enumerate() {
        assert_eq!(color_index(*color), Some(index));
    }

    assert_eq!(color_index(b'x'), None);
}

#[test]
fn official_example_part2() {
    assert_eq!(part2("rybryb").unwrap(), "32");
}

#[test]
fn official_part2_second_example() {
    assert_eq!(part2("vrvbvg").unwrap(), "33");
}

#[test]
fn official_part2_third_example() {
    assert_eq!(part2("groovyyoyo").unwrap(), "55");
}

#[test]
fn official_part2_fourth_example() {
    assert_eq!(part2("roygbvroygbvroygbv").unwrap(), "103");
}

#[test]
fn count_color_occurrences() {
    assert_eq!(count_colors("rybryb").unwrap(), [2, 0, 2, 0, 2, 0]);
}

#[test]
fn part2_empty_program() {
    assert_eq!(part2("").unwrap(), "0");
}

#[test]
fn part2_single_red() {
    assert_eq!(part2("r").unwrap(), "6");
}

#[test]
fn part2_single_orange() {
    assert_eq!(part2("o").unwrap(), "1");
}

#[test]
fn part2_single_violet() {
    assert_eq!(part2("v").unwrap(), "5");
}

#[test]
fn part2_repeated_red() {
    assert_eq!(part2("rrrrrr").unwrap(), "36");
}

#[test]
fn part2_repeated_violet() {
    assert_eq!(part2("vvvvvv").unwrap(), "35");
}

#[test]
fn part2_all_colors_once() {
    assert_eq!(part2("roygbv").unwrap(), "31");
}

#[test]
fn part2_independent_of_initial_order() {
    assert_eq!(part2("rybryb").unwrap(), part2("rrbbyy").unwrap());
}

#[test]
fn part2_accept_trailing_newline() {
    assert_eq!(part2("rybryb\n").unwrap(), "32");
}

#[test]
fn part2_reject_invalid_instruction() {
    assert!(part2("ryxryb").is_err());
}

#[test]
fn part2_reject_internal_whitespace() {
    assert!(part2("ryb ryb").is_err());
}
