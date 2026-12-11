use super::super::execute_program;
use super::*;

const EXAMPLE: &str = include_str!("example.txt");
const PERSONAL: &str = include_str!("input.txt");

fn interval(lo: i128, hi: i128) -> Interval {
    Interval::new(lo, hi).unwrap()
}

fn locations(input: &str, target: i128) -> Vec<Interval> {
    reverse_program(&parse_input(input).unwrap(), target).unwrap()
}

fn expand(intervals: &[Interval]) -> Vec<i128> {
    intervals
        .iter()
        .flat_map(|interval| interval.lo..=interval.hi)
        .collect()
}

#[test]
fn test_01_singleton() {
    assert_eq!(Interval::singleton(2026), interval(2026, 2026));
}

#[test]
fn test_02_invalid_interval() {
    assert!(Interval::new(10, 5).is_none());
}

#[test]
fn test_03_cardinality() {
    assert_eq!(interval(-5, 5).cardinality().unwrap(), 11);
    assert_eq!(interval(10, 10).cardinality().unwrap(), 1);
}

#[test]
fn test_04_inverse_addition() {
    assert_eq!(
        inverse_operation(interval(10, 20), Operation::Add(5)).unwrap(),
        interval(5, 15)
    );
}

#[test]
fn test_05_inverse_negative_addition() {
    assert_eq!(
        inverse_operation(interval(10, 20), Operation::Add(-5)).unwrap(),
        interval(15, 25)
    );
}

#[test]
fn test_06_inverse_reflection() {
    assert_eq!(
        inverse_operation(interval(10, 20), Operation::Reflect(100)).unwrap(),
        interval(80, 90)
    );
}

#[test]
fn test_07_less_than_true() {
    assert_eq!(
        restrict_true(interval(0, 20), Condition::LessThan(10)),
        Some(interval(0, 9))
    );
}

#[test]
fn test_08_less_than_false() {
    assert_eq!(
        restrict_false(interval(0, 20), Condition::LessThan(10)),
        Some(interval(10, 20))
    );
}

#[test]
fn test_09_greater_than_true() {
    assert_eq!(
        restrict_true(interval(0, 20), Condition::GreaterThan(10)),
        Some(interval(11, 20))
    );
}

#[test]
fn test_10_greater_than_false() {
    assert_eq!(
        restrict_false(interval(0, 20), Condition::GreaterThan(10)),
        Some(interval(0, 10))
    );
}

#[test]
fn test_11_merge_adjacent() {
    assert_eq!(
        merge_intervals(vec![interval(10, 15), interval(1, 9),]),
        vec![interval(1, 15)]
    );
}

#[test]
fn test_12_merge_overlapping() {
    assert_eq!(
        merge_intervals(vec![interval(1, 10), interval(5, 15), interval(3, 4),]),
        vec![interval(1, 15)]
    );
}

#[test]
fn test_13_keep_disjoint() {
    assert_eq!(
        merge_intervals(vec![interval(20, 30), interval(1, 10),]),
        vec![interval(1, 10), interval(20, 30)]
    );
}

#[test]
fn test_14_two_predecessors() {
    assert_eq!(
        expand(&locations("acc = acc + 10 if acc < 100", 105)),
        vec![95, 105]
    );
}

#[test]
fn test_15_no_predecessor() {
    assert!(locations("acc = acc + 10 if acc > 0", 5).is_empty());
}

#[test]
fn test_16_negative_location() {
    assert_eq!(locations("acc = acc + 10", 5), vec![interval(-5, -5)]);
}

#[test]
fn test_17_empty_program() {
    assert_eq!(locations("", 2026), vec![interval(2026, 2026)]);
}

#[test]
fn test_18_generated_programs_against_brute_force() {
    let operations = [
        "acc = acc + 3",
        "acc = acc + -3",
        "acc = 5 - acc",
        "acc = -5 - acc",
        "acc = acc + 3 if acc < 0",
        "acc = acc + -3 if acc > 0",
        "acc = 5 - acc if acc > 2",
        "acc = -5 - acc if acc < -2",
    ];

    for first in operations {
        for second in operations {
            for third in operations {
                let input = format!("{first}\n{second}\n{third}");

                let program = parse_input(&input).unwrap();

                for target in -5..=5 {
                    let expected: Vec<i128> = (-30..=30)
                        .filter(|&value| execute_program(&program, value).unwrap() == target)
                        .collect();

                    let actual = expand(&reverse_program(&program, target).unwrap());

                    assert_eq!(actual, expected, "{input}, target={target}");
                }
            }
        }
    }
}

#[test]
fn test_19_official_example() {
    let expected = vec![
        412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450, 455,
        456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495, 496, 497,
        498, 503, 504, 507,
    ];

    let intervals = locations(EXAMPLE, 2026);

    assert_eq!(intervals.len(), 19);
    assert_eq!(expand(&intervals), expected);
    assert_eq!(solve(EXAMPLE).unwrap(), 40);
}

#[test]
fn test_20_personal_input() {
    let program = parse_input(PERSONAL).unwrap();
    let intervals = reverse_program(&program, 2026).unwrap();

    assert_eq!(program.len(), 171);
    assert_eq!(intervals.len(), 78_956);

    assert_eq!(intervals.first().unwrap().lo, -19_486_779_539_921);

    assert_eq!(intervals.last().unwrap().hi, 164_792_273_167_041);

    assert_eq!(count_intervals(&intervals).unwrap(), 165_945_186_121_400);

    for interval in intervals.iter().step_by(997) {
        for value in [
            interval.lo,
            interval.hi,
            interval.lo + (interval.hi - interval.lo) / 2,
        ] {
            assert_eq!(execute_program(&program, value).unwrap(), 2026);
        }
    }
}
