use super::*;

#[test]
fn official_example_part1() {
    let input = include_str!("example.txt");

    assert_eq!(part1(input).unwrap(), "186276");
}

#[test]
fn count_example_ids() {
    let input = include_str!("example.txt");
    let frequencies = count_ids(input).unwrap();

    assert_eq!(frequencies.len(), 6);
    assert_eq!(frequencies.get(&57), Some(&6));
    assert_eq!(frequencies.get(&43), Some(&5));
    assert_eq!(frequencies.get(&76), Some(&4));
    assert_eq!(frequencies.get(&78), Some(&3));
    assert_eq!(frequencies.get(&45), Some(&2));
    assert_eq!(frequencies.get(&55), Some(&1));
}

#[test]
fn multiply_three_distinct_ids() {
    let input = "10\n20\n30\n";

    assert_eq!(part1(input).unwrap(), "6000");
}

#[test]
fn ignore_less_frequent_ids() {
    let input = "2\n2\n2\n3\n3\n5\n5\n7\n";

    assert_eq!(part1(input).unwrap(), "30");
}

#[test]
fn accept_empty_lines() {
    let input = "10\n\n20\n\n30\n";

    assert_eq!(part1(input).unwrap(), "6000");
}

#[test]
fn reject_invalid_id() {
    let input = "10\nabc\n30\n";

    assert!(part1(input).is_err());
}

#[test]
fn reject_insufficient_ids() {
    let input = "10\n10\n20\n";

    assert!(part1(input).is_err());
}

#[test]
fn reject_ambiguous_ranking() {
    let input = "1\n1\n2\n2\n3\n4\n";

    assert!(part1(input).is_err());
}

#[test]
fn reject_numeric_overflow() {
    let input = "18446744073709551615\n2\n3\n";

    assert!(part1(input).is_err());
}

#[test]
fn official_example_part2() {
    let input = include_str!("example.txt");

    assert_eq!(part2(input).unwrap(), "193050");
}

#[test]
fn select_least_frequent_ids() {
    let input = "2\n2\n2\n3\n3\n5\n5\n7\n";

    assert_eq!(part2(input).unwrap(), "105");
}

#[test]
fn part2_accept_exactly_three_ids() {
    let input = "10\n20\n30\n";

    assert_eq!(part2(input).unwrap(), "6000");
}

#[test]
fn part2_accept_empty_lines() {
    let input = "10\n\n20\n\n30\n";

    assert_eq!(part2(input).unwrap(), "6000");
}

#[test]
fn part2_reject_invalid_id() {
    let input = "10\nabc\n30\n";

    assert!(part2(input).is_err());
}

#[test]
fn part2_reject_insufficient_ids() {
    let input = "10\n10\n20\n";

    assert!(part2(input).is_err());
}

#[test]
fn part2_reject_ambiguous_ranking() {
    let input = "1\n2\n3\n3\n4\n4\n";

    assert!(part2(input).is_err());
}

#[test]
fn part2_reject_numeric_overflow() {
    let input = "18446744073709551615\n2\n3\n";

    assert!(part2(input).is_err());
}
