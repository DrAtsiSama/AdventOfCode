use super::*;

const EXAMPLE: &str = include_str!("example.txt");

fn run(input: &str, initial: i128) -> i128 {
    execute_program(&parse_input(input).unwrap(), initial).unwrap()
}

#[test]
fn test_01_add_positive() {
    assert_eq!(run("acc = acc + 10", 11), 21);
}

#[test]
fn test_02_add_negative() {
    assert_eq!(run("acc = acc + -3", 11), 8);
}

#[test]
fn test_03_add_zero() {
    assert_eq!(run("acc = acc + 0", 11), 11);
}

#[test]
fn test_04_reflect_positive() {
    assert_eq!(run("acc = 93 - acc", 8), 85);
}

#[test]
fn test_05_reflect_negative() {
    assert_eq!(run("acc = -10 - acc", 5), -15);
}

#[test]
fn test_06_reflect_negative_acc() {
    assert_eq!(run("acc = 10 - acc", -5), 15);
}

#[test]
fn test_07_less_true() {
    assert_eq!(run("acc = acc + 10 if acc < 100", 90), 100);
}

#[test]
fn test_08_less_false() {
    assert_eq!(run("acc = acc + 10 if acc < 100", 110), 110);
}

#[test]
fn test_09_less_equal() {
    assert_eq!(run("acc = acc + 10 if acc < 100", 100), 100);
}

#[test]
fn test_10_greater_true() {
    assert_eq!(run("acc = 20 - acc if acc > 5", 8), 12);
}

#[test]
fn test_11_greater_false() {
    assert_eq!(run("acc = 20 - acc if acc > 5", 3), 3);
}

#[test]
fn test_12_greater_equal() {
    assert_eq!(run("acc = 20 - acc if acc > 5", 5), 5);
}

#[test]
fn test_13_negative_threshold() {
    assert_eq!(run("acc = acc + 5 if acc < -10", -20), -15);
}

#[test]
fn test_14_instruction_order() {
    assert_eq!(run("acc = acc + -3\nacc = 93 - acc", 11), 85);
}

#[test]
fn test_15_condition_reevaluation() {
    assert_eq!(
        run(
            "acc = acc + 10 if acc < 100\n\
             acc = acc + 10 if acc < 100",
            90
        ),
        100
    );
}

#[test]
fn test_16_large_numbers() {
    assert_eq!(
        run("acc = 145305745796430 - acc", 2026),
        145_305_745_794_404
    );
}

#[test]
fn test_17_invalid_syntax() {
    for input in [
        "invalid",
        "acc = acc * 2",
        "acc = acc + abc",
        "acc = acc + 2 if acc <= 10",
        "acc = acc + 2 if acc > abc",
    ] {
        assert!(parse_input(input).is_err(), "{input}");
    }
}

#[test]
fn test_18_overflow() {
    let instructions = parse_input("acc = acc + 1").unwrap();
    assert!(execute_program(&instructions, i128::MAX).is_err());

    let instructions = parse_input("acc = 0 - acc").unwrap();
    assert!(execute_program(&instructions, i128::MIN).is_err());
}

#[test]
fn test_19_blank_lines() {
    assert_eq!(run("\nacc = acc + 5\n\n", 10), 15);
    assert_eq!(run("", 2026), 2026);
}

#[test]
fn test_20_official_example() {
    assert_eq!(solve_part1_v1(EXAMPLE).unwrap(), 3545);
    assert_eq!(part1(EXAMPLE).unwrap(), "3545");
}
