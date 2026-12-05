use super::*;

// ============================================
// Analyse des boutons
// ============================================

#[test]
fn parse_append_button() {
    assert_eq!(parse_button("[9]").unwrap(), Button::Append(9));
    assert_eq!(parse_button("[123]").unwrap(), Button::Append(123));
}

#[test]
fn parse_multiply_button() {
    assert_eq!(parse_button("[*9]").unwrap(), Button::Multiply(9));
    assert_eq!(parse_button("[*11]").unwrap(), Button::Multiply(11));
}

#[test]
fn parse_divide_button() {
    assert_eq!(parse_button("[/2]").unwrap(), Button::Divide(2));
    assert_eq!(parse_button("[/7]").unwrap(), Button::Divide(7));
}

#[test]
fn parse_replace_button() {
    assert_eq!(parse_button("[1->9]").unwrap(), Button::Replace(1, 9));
    assert_eq!(parse_button("[0->2]").unwrap(), Button::Replace(0, 2));
}

#[test]
fn parse_octal_button() {
    assert_eq!(parse_button("[oct]").unwrap(), Button::Octal);
}

#[test]
fn parse_backspace_button() {
    assert_eq!(parse_button("[bksp]").unwrap(), Button::Backspace);
}

#[test]
fn parse_official_buttons() {
    let buttons = parse_buttons(include_str!("example.txt")).unwrap();

    assert_eq!(
        buttons,
        vec![
            Button::Append(9),
            Button::Multiply(9),
            Button::Divide(2),
            Button::Replace(1, 9),
            Button::Octal,
            Button::Backspace,
        ]
    );
}

#[test]
fn parse_personal_buttons() {
    let buttons = parse_buttons(include_str!("input.txt")).unwrap();

    assert_eq!(
        buttons,
        vec![
            Button::Append(9),
            Button::Backspace,
            Button::Multiply(9),
            Button::Divide(2),
            Button::Multiply(5),
            Button::Octal,
            Button::Replace(1, 9),
            Button::Replace(0, 2),
            Button::Append(3),
        ]
    );
}

#[test]
fn parse_whitespace() {
    assert_eq!(
        parse_buttons("  [9]\n\t[*5]\r\n[oct]  ").unwrap(),
        vec![Button::Append(9), Button::Multiply(5), Button::Octal,]
    );
}

#[test]
fn parse_empty_input() {
    assert!(parse_buttons("").unwrap().is_empty());
    assert!(parse_buttons(" \n\t").unwrap().is_empty());
}

#[test]
fn reject_invalid_buttons() {
    for token in [
        "",
        "9",
        "[9",
        "9]",
        "[]",
        "[unknown]",
        "[*]",
        "[/]",
        "[1->]",
        "[->9]",
        "[1->2->3]",
        "[-1]",
        "[+1]",
        "[é]",
        "[1.5]",
    ] {
        assert!(
            parse_button(token).is_err(),
            "Bouton invalide accepté : {token}"
        );
    }
}

#[test]
fn reject_zero_divisor() {
    assert!(parse_button("[/0]").is_err());
}

#[test]
fn reject_number_overflow() {
    assert!(parse_button("[18446744073709551616]").is_err());
}

// ============================================
// Application des opérations
// ============================================

#[test]
fn append_from_zero() {
    assert_eq!(apply_button(0, Button::Append(3)).unwrap(), 3);
}

#[test]
fn append_single_digit() {
    assert_eq!(apply_button(3, Button::Append(3)).unwrap(), 33);
    assert_eq!(apply_button(12, Button::Append(9)).unwrap(), 129);
}

#[test]
fn append_multiple_digits() {
    assert_eq!(apply_button(12, Button::Append(345)).unwrap(), 12345);
}

#[test]
fn append_zero() {
    assert_eq!(apply_button(12, Button::Append(0)).unwrap(), 120);
    assert_eq!(apply_button(0, Button::Append(0)).unwrap(), 0);
}

#[test]
fn multiply_values() {
    assert_eq!(apply_button(123, Button::Multiply(11)).unwrap(), 1353);
    assert_eq!(apply_button(0, Button::Multiply(11)).unwrap(), 0);
    assert_eq!(apply_button(123, Button::Multiply(0)).unwrap(), 0);
}

#[test]
fn divide_values() {
    assert_eq!(apply_button(118, Button::Divide(7)).unwrap(), 16);
    assert_eq!(apply_button(16, Button::Divide(7)).unwrap(), 2);
    assert_eq!(apply_button(9, Button::Divide(2)).unwrap(), 4);
    assert_eq!(apply_button(0, Button::Divide(2)).unwrap(), 0);
}

#[test]
fn divide_by_zero() {
    assert!(apply_button(123, Button::Divide(0)).is_err());
}

#[test]
fn replace_all_occurrences() {
    assert_eq!(apply_button(101, Button::Replace(1, 8)).unwrap(), 808);
    assert_eq!(apply_button(111, Button::Replace(1, 9)).unwrap(), 999);
}

#[test]
fn replace_zero() {
    assert_eq!(apply_button(0, Button::Replace(0, 8)).unwrap(), 8);
    assert_eq!(apply_button(101, Button::Replace(0, 2)).unwrap(), 121);
}

#[test]
fn replace_absent_number() {
    assert_eq!(apply_button(123, Button::Replace(9, 8)).unwrap(), 123);
}

#[test]
fn replace_multiple_digits() {
    assert_eq!(apply_button(121212, Button::Replace(12, 3)).unwrap(), 333);
}

#[test]
fn replace_with_leading_zero() {
    assert_eq!(apply_button(101, Button::Replace(1, 0)).unwrap(), 0);
    assert_eq!(apply_button(123, Button::Replace(1, 0)).unwrap(), 23);
}

#[test]
fn octal_conversion() {
    assert_eq!(apply_button(123, Button::Octal).unwrap(), 173);
    assert_eq!(apply_button(173, Button::Octal).unwrap(), 255);
    assert_eq!(apply_button(9, Button::Octal).unwrap(), 11);
}

#[test]
fn octal_zero() {
    assert_eq!(apply_button(0, Button::Octal).unwrap(), 0);
}

#[test]
fn backspace_values() {
    assert_eq!(apply_button(26, Button::Backspace).unwrap(), 2);
    assert_eq!(apply_button(2, Button::Backspace).unwrap(), 0);
    assert_eq!(apply_button(0, Button::Backspace).unwrap(), 0);
}

#[test]
fn reject_append_overflow() {
    assert!(apply_button(u64::MAX, Button::Append(9)).is_err());
}

#[test]
fn reject_multiply_overflow() {
    assert!(apply_button(u64::MAX, Button::Multiply(2)).is_err());
}

#[test]
fn reject_replace_overflow() {
    assert!(apply_button(u64::MAX, Button::Replace(1, 99)).is_err());
}

#[test]
fn reject_octal_overflow() {
    assert!(apply_button(u64::MAX, Button::Octal).is_err());
}

// ============================================
// Exploration exhaustive V1
// ============================================

#[test]
fn reachable_without_pressing() {
    let buttons = parse_buttons("[9] [3]").unwrap();

    assert_eq!(
        reachable_numbers_v1(&buttons, 0).unwrap(),
        HashSet::from([0])
    );
}

#[test]
fn reachable_with_one_press() {
    let buttons = parse_buttons("[9] [3]").unwrap();

    assert_eq!(
        reachable_numbers_v1(&buttons, 1).unwrap(),
        HashSet::from([0, 3, 9])
    );
}

#[test]
fn reachable_with_two_presses() {
    let buttons = parse_buttons("[9] [3]").unwrap();

    assert_eq!(
        reachable_numbers_v1(&buttons, 2).unwrap(),
        HashSet::from([0, 3, 9, 33, 39, 93, 99])
    );
}

#[test]
fn reachable_without_buttons() {
    assert_eq!(reachable_numbers_v1(&[], 3).unwrap(), HashSet::from([0]));
}

#[test]
fn reachable_with_single_button() {
    let buttons = parse_buttons("[9]").unwrap();

    assert_eq!(
        reachable_numbers_v1(&buttons, 3).unwrap(),
        HashSet::from([0, 9, 99, 999])
    );
}

#[test]
fn reachable_with_duplicate_buttons() {
    let buttons = parse_buttons("[9] [9]").unwrap();

    assert_eq!(
        reachable_numbers_v1(&buttons, 3).unwrap(),
        HashSet::from([0, 9, 99, 999])
    );
}

#[test]
fn reachable_with_no_effect_buttons() {
    let buttons = parse_buttons("[*9] [/2] [oct] [bksp]").unwrap();

    assert_eq!(
        reachable_numbers_v1(&buttons, 3).unwrap(),
        HashSet::from([0])
    );
}

#[test]
fn reachable_with_zero_replacement() {
    let buttons = parse_buttons("[0->2]").unwrap();

    assert_eq!(
        reachable_numbers_v1(&buttons, 3).unwrap(),
        HashSet::from([0, 2])
    );
}

#[test]
fn reachable_propagates_overflow() {
    let buttons = vec![Button::Append(u64::MAX), Button::Multiply(2)];

    assert!(reachable_numbers_v1(&buttons, 2).is_err());
}

#[test]
fn reject_sum_overflow() {
    let input = "[18446744073709551615] [1]";

    assert!(sum_reachable_v1(input, 1).is_err());
}

// ============================================
// Exemples et données personnelles
// ============================================

#[test]
fn official_reachable_numbers() {
    let buttons = parse_buttons(include_str!("example.txt")).unwrap();

    let expected = HashSet::from([
        0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999,
    ]);

    assert_eq!(reachable_numbers_v1(&buttons, 3).unwrap(), expected);
}

#[test]
fn official_example_part1() {
    assert_eq!(part1(include_str!("example.txt")).unwrap(), "4268");
}

#[test]
fn personal_reachable_progression() {
    let buttons = parse_buttons(include_str!("input.txt")).unwrap();

    for (presses, expected_count, expected_sum) in
        [(0, 1, 0), (1, 4, 14), (2, 19, 542), (3, 91, 18787)]
    {
        let reachable = reachable_numbers_v1(&buttons, presses).unwrap();

        assert_eq!(reachable.len(), expected_count);
        assert_eq!(reachable.iter().copied().sum::<u64>(), expected_sum);
    }
}

#[test]
fn personal_input_part1() {
    assert_eq!(part1(include_str!("input.txt")).unwrap(), "18787");
}

#[test]
fn part1_empty_input() {
    assert_eq!(part1("").unwrap(), "0");
}

#[test]
fn part1_reject_invalid_input() {
    assert!(part1("[9] [unknown]").is_err());
}

// ============================================
// Partie 2 - Limite d'affichage et exploration complète
// ============================================

#[test]
fn part2_accept_maximum_display() {
    assert_eq!(apply_button_bounded(999, Button::Append(9)).unwrap(), 9999);
}

#[test]
fn part2_ignore_append_above_limit() {
    assert_eq!(apply_button_bounded(9999, Button::Append(9)).unwrap(), 9999);
}

#[test]
fn part2_accept_multiplication() {
    assert_eq!(
        apply_button_bounded(4096, Button::Multiply(2)).unwrap(),
        8192
    );
}

#[test]
fn part2_ignore_multiplication_above_limit() {
    assert_eq!(
        apply_button_bounded(8192, Button::Multiply(2)).unwrap(),
        8192
    );
}

#[test]
fn part2_exact_multiplication_boundary() {
    assert_eq!(
        apply_button_bounded(3333, Button::Multiply(3)).unwrap(),
        9999
    );
}

#[test]
fn part2_multiplication_above_boundary() {
    assert_eq!(
        apply_button_bounded(3334, Button::Multiply(3)).unwrap(),
        3334
    );
}

#[test]
fn part2_accept_division() {
    assert_eq!(apply_button_bounded(9999, Button::Divide(2)).unwrap(), 4999);
}

#[test]
fn part2_reject_zero_divisor() {
    assert!(apply_button_bounded(123, Button::Divide(0)).is_err());
}

#[test]
fn part2_accept_octal_conversion() {
    assert_eq!(apply_button_bounded(511, Button::Octal).unwrap(), 777);
}

#[test]
fn part2_octal_boundary() {
    assert_eq!(apply_button_bounded(4095, Button::Octal).unwrap(), 7777);
}

#[test]
fn part2_ignore_octal_above_limit() {
    assert_eq!(apply_button_bounded(4096, Button::Octal).unwrap(), 4096);
}

#[test]
fn part2_accept_replacement() {
    assert_eq!(
        apply_button_bounded(1111, Button::Replace(1, 9)).unwrap(),
        9999
    );
}

#[test]
fn part2_ignore_replacement_above_limit() {
    assert_eq!(
        apply_button_bounded(1111, Button::Replace(1, 99)).unwrap(),
        1111
    );
}

#[test]
fn part2_accept_backspace() {
    assert_eq!(apply_button_bounded(9999, Button::Backspace).unwrap(), 999);
}

#[test]
fn part2_ignore_numeric_overflow() {
    assert_eq!(
        apply_button_bounded(9999, Button::Multiply(u64::MAX)).unwrap(),
        9999
    );

    assert_eq!(
        apply_button_bounded(9999, Button::Append(u64::MAX)).unwrap(),
        9999
    );
}

#[test]
fn part2_reject_invalid_initial_value() {
    assert!(apply_button_bounded(10000, Button::Backspace).is_err());
}

#[test]
fn part2_reachable_without_buttons() {
    assert_eq!(reachable_all_v1(&[]).unwrap(), HashSet::from([0]));
}

#[test]
fn part2_reachable_single_append() {
    let buttons = parse_buttons("[9]").unwrap();

    assert_eq!(
        reachable_all_v1(&buttons).unwrap(),
        HashSet::from([0, 9, 99, 999, 9999])
    );
}

#[test]
fn part2_reachable_with_cycles() {
    let buttons = parse_buttons("[9] [bksp]").unwrap();

    assert_eq!(
        reachable_all_v1(&buttons).unwrap(),
        HashSet::from([0, 9, 99, 999, 9999])
    );
}

#[test]
fn part2_reachable_no_effect_buttons() {
    let buttons = parse_buttons("[*9] [/2] [oct] [bksp]").unwrap();

    assert_eq!(reachable_all_v1(&buttons).unwrap(), HashSet::from([0]));
}

#[test]
fn part2_reachable_all_possible_values() {
    let buttons = parse_buttons("[0] [1] [2] [3] [4] [5] [6] [7] [8] [9]").unwrap();

    let reachable = reachable_all_v1(&buttons).unwrap();

    assert_eq!(reachable.len(), 10000);
    assert_eq!(reachable.iter().copied().sum::<u64>(), 49995000);
}

#[test]
fn part2_official_example() {
    let input = include_str!("example.txt");
    let buttons = parse_buttons(input).unwrap();
    let reachable = reachable_all_v1(&buttons).unwrap();

    assert_eq!(reachable.len(), 8040);
    assert_eq!(sum_all_reachable_v1(input).unwrap(), 35332647);
    assert_eq!(part2(input).unwrap(), "35332647");
}

#[test]
fn part2_personal_input() {
    let input = include_str!("input.txt");
    let buttons = parse_buttons(input).unwrap();
    let reachable = reachable_all_v1(&buttons).unwrap();

    assert_eq!(reachable.len(), 8823);
    assert_eq!(sum_all_reachable_v1(input).unwrap(), 41068008);
    assert_eq!(part2(input).unwrap(), "41068008");
}

#[test]
fn part2_all_states_within_display_limit() {
    let buttons = parse_buttons(include_str!("input.txt")).unwrap();
    let reachable = reachable_all_v1(&buttons).unwrap();

    assert!(reachable.iter().all(|&value| value <= 9999));
    assert!(reachable.contains(&0));
    assert!(reachable.contains(&9999));
}

#[test]
fn part2_contains_personal_part1_states() {
    let buttons = parse_buttons(include_str!("input.txt")).unwrap();

    let part1_states = reachable_numbers_v1(&buttons, 3).unwrap();
    let part2_states = reachable_all_v1(&buttons).unwrap();

    assert!(part1_states.is_subset(&part2_states));
}

#[test]
fn part2_reject_invalid_input() {
    assert!(part2("[9] [unknown]").is_err());
    assert!(part2("[/0]").is_err());
}
