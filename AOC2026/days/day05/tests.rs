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

// ============================================
// V2 - Déduplication et accès direct
// ============================================

fn visited_set_v2(visited: &[bool; DISPLAY_STATE_COUNT]) -> HashSet<u64> {
    visited
        .iter()
        .enumerate()
        .filter_map(|(value, &is_visited)| is_visited.then_some(value as u64))
        .collect()
}

#[test]
fn v2_part1_official_example() {
    assert_eq!(
        sum_reachable_v2(include_str!("example.txt"), 3).unwrap(),
        4268
    );
}

#[test]
fn v2_part1_personal_input() {
    assert_eq!(
        sum_reachable_v2(include_str!("input.txt"), 3).unwrap(),
        18787
    );
}

#[test]
fn v2_part1_personal_progression() {
    let buttons = parse_buttons(include_str!("input.txt")).unwrap();

    for presses in 0..=3 {
        assert_eq!(
            reachable_numbers_v2(&buttons, presses).unwrap(),
            reachable_numbers_v1(&buttons, presses).unwrap()
        );
    }
}

#[test]
fn v2_part1_official_progression() {
    let buttons = parse_buttons(include_str!("example.txt")).unwrap();

    for presses in 0..=4 {
        assert_eq!(
            reachable_numbers_v2(&buttons, presses).unwrap(),
            reachable_numbers_v1(&buttons, presses).unwrap()
        );
    }
}

#[test]
fn v2_part1_empty_buttons() {
    assert_eq!(reachable_numbers_v2(&[], 3).unwrap(), HashSet::from([0]));
}

#[test]
fn v2_part1_zero_presses() {
    let buttons = parse_buttons("[9] [3]").unwrap();

    assert_eq!(
        reachable_numbers_v2(&buttons, 0).unwrap(),
        HashSet::from([0])
    );
}

#[test]
fn v2_part1_duplicate_buttons() {
    let buttons = parse_buttons("[9] [9] [bksp]").unwrap();

    assert_eq!(
        reachable_numbers_v2(&buttons, 4).unwrap(),
        reachable_numbers_v1(&buttons, 4).unwrap()
    );
}

#[test]
fn v2_part1_preserves_previous_levels() {
    let buttons = parse_buttons("[9]").unwrap();

    assert_eq!(
        reachable_numbers_v2(&buttons, 3).unwrap(),
        HashSet::from([0, 9, 99, 999])
    );
}

#[test]
fn v2_part1_reject_overflow() {
    assert!(sum_reachable_v2("[18446744073709551615] [*2]", 2).is_err());
}

#[test]
fn v2_part2_official_example() {
    assert_eq!(
        sum_all_reachable_v2(include_str!("example.txt")).unwrap(),
        35332647
    );
}

#[test]
fn v2_part2_personal_input() {
    assert_eq!(
        sum_all_reachable_v2(include_str!("input.txt")).unwrap(),
        41068008
    );
}

#[test]
fn v2_part2_exact_official_states() {
    let buttons = parse_buttons(include_str!("example.txt")).unwrap();

    assert_eq!(
        visited_set_v2(&reachable_all_v2(&buttons).unwrap()),
        reachable_all_v1(&buttons).unwrap()
    );
}

#[test]
fn v2_part2_exact_personal_states() {
    let buttons = parse_buttons(include_str!("input.txt")).unwrap();

    assert_eq!(
        visited_set_v2(&reachable_all_v2(&buttons).unwrap()),
        reachable_all_v1(&buttons).unwrap()
    );
}

#[test]
fn v2_part2_all_possible_states() {
    let input = "[0] [1] [2] [3] [4] [5] [6] [7] [8] [9]";
    let buttons = parse_buttons(input).unwrap();

    let visited = reachable_all_v2(&buttons).unwrap();

    assert!(visited.iter().all(|&value| value));

    assert_eq!(sum_all_reachable_v2(input).unwrap(), 49995000);
}

#[test]
fn v2_part2_empty_buttons() {
    assert_eq!(
        visited_set_v2(&reachable_all_v2(&[]).unwrap()),
        HashSet::from([0])
    );
}

#[test]
fn v2_compare_multiple_button_configurations() {
    for input in [
        "",
        "[9]",
        "[3] [9]",
        "[9] [bksp]",
        "[2] [*2] [/2]",
        "[0->2] [2->0]",
        "[7] [oct]",
        "[12] [12->3] [bksp]",
        "[9] [*9] [/2] [oct] [bksp]",
        "[3] [3] [*5] [0->2]",
    ] {
        let buttons = parse_buttons(input).unwrap();

        for presses in 0..=4 {
            assert_eq!(
                reachable_numbers_v2(&buttons, presses).unwrap(),
                reachable_numbers_v1(&buttons, presses).unwrap(),
                "Configuration P1 : {input}, pressions : {presses}"
            );
        }

        assert_eq!(
            visited_set_v2(&reachable_all_v2(&buttons).unwrap()),
            reachable_all_v1(&buttons).unwrap(),
            "Configuration P2 : {input}"
        );
    }
}

// ============================================
// V3 - Frontiere minimale et file compacte
// ============================================

fn queue_set_v3(queue: &[u16]) -> HashSet<u64> {
    queue.iter().copied().map(u64::from).collect()
}

#[test]
fn v3_part1_official_example() {
    assert_eq!(
        sum_reachable_v3(include_str!("example.txt"), 3).unwrap(),
        4268
    );
}

#[test]
fn v3_part1_personal_input() {
    assert_eq!(
        sum_reachable_v3(include_str!("input.txt"), 3).unwrap(),
        18787
    );
}

#[test]
fn v3_part1_zero_presses() {
    let buttons = parse_buttons("[9] [3]").unwrap();

    assert_eq!(
        reachable_numbers_v3(&buttons, 0).unwrap(),
        HashSet::from([0])
    );
}

#[test]
fn v3_part1_empty_buttons() {
    assert_eq!(reachable_numbers_v3(&[], 3).unwrap(), HashSet::from([0]));
}

#[test]
fn v3_part1_cycles() {
    let buttons = parse_buttons("[9] [bksp]").unwrap();

    assert_eq!(
        reachable_numbers_v3(&buttons, 3).unwrap(),
        HashSet::from([0, 9, 99, 999])
    );
}

#[test]
fn v3_part1_no_effect_buttons() {
    let buttons = parse_buttons("[*9] [/2] [oct] [bksp]").unwrap();

    assert_eq!(
        reachable_numbers_v3(&buttons, 100).unwrap(),
        HashSet::from([0])
    );
}

#[test]
fn v3_part1_duplicate_buttons() {
    let buttons = parse_buttons("[9] [9] [bksp]").unwrap();

    assert_eq!(
        reachable_numbers_v3(&buttons, 4).unwrap(),
        reachable_numbers_v1(&buttons, 4).unwrap()
    );
}

#[test]
fn v3_part1_overflow() {
    assert!(sum_reachable_v3("[18446744073709551615] [*2]", 2).is_err());
}

#[test]
fn v3_part1_exact_progression() {
    for input in [include_str!("example.txt"), include_str!("input.txt")] {
        let buttons = parse_buttons(input).unwrap();

        for presses in 0..=4 {
            let v1 = reachable_numbers_v1(&buttons, presses).unwrap();
            let v2 = reachable_numbers_v2(&buttons, presses).unwrap();
            let v3 = reachable_numbers_v3(&buttons, presses).unwrap();

            assert_eq!(v1, v2);
            assert_eq!(v2, v3);
        }
    }
}

#[test]
fn v3_part2_official_example() {
    assert_eq!(
        sum_all_reachable_v3(include_str!("example.txt")).unwrap(),
        35332647
    );
}

#[test]
fn v3_part2_personal_input() {
    assert_eq!(
        sum_all_reachable_v3(include_str!("input.txt")).unwrap(),
        41068008
    );
}

#[test]
fn v3_part2_empty_buttons() {
    let (queue, sum) = reachable_all_v3(&[]).unwrap();

    assert_eq!(queue, vec![0]);
    assert_eq!(sum, 0);
}

#[test]
fn v3_part2_cycles() {
    let buttons = parse_buttons("[9] [bksp]").unwrap();
    let (queue, sum) = reachable_all_v3(&buttons).unwrap();

    assert_eq!(queue_set_v3(&queue), HashSet::from([0, 9, 99, 999, 9999]));

    assert_eq!(sum, 11106);
}

#[test]
fn v3_part2_all_possible_states() {
    let buttons = parse_buttons("[0] [1] [2] [3] [4] [5] [6] [7] [8] [9]").unwrap();

    let (queue, sum) = reachable_all_v3(&buttons).unwrap();

    assert_eq!(queue.len(), 10000);
    assert_eq!(queue_set_v3(&queue).len(), 10000);
    assert_eq!(sum, 49995000);
}

#[test]
fn v3_part2_exact_official_states() {
    let buttons = parse_buttons(include_str!("example.txt")).unwrap();

    let (queue, sum) = reachable_all_v3(&buttons).unwrap();
    let states = queue_set_v3(&queue);

    assert_eq!(queue.len(), states.len());
    assert_eq!(states, reachable_all_v1(&buttons).unwrap());
    assert_eq!(states, visited_set_v2(&reachable_all_v2(&buttons).unwrap()));

    assert_eq!(sum, states.iter().copied().sum::<u64>());
}

#[test]
fn v3_part2_exact_personal_states() {
    let buttons = parse_buttons(include_str!("input.txt")).unwrap();

    let (queue, sum) = reachable_all_v3(&buttons).unwrap();
    let states = queue_set_v3(&queue);

    assert_eq!(queue.len(), 8823);
    assert_eq!(queue.len(), states.len());
    assert_eq!(states, reachable_all_v1(&buttons).unwrap());
    assert_eq!(states, visited_set_v2(&reachable_all_v2(&buttons).unwrap()));

    assert_eq!(sum, states.iter().copied().sum::<u64>());
}

#[test]
fn v3_part2_display_boundaries() {
    let buttons = parse_buttons(include_str!("input.txt")).unwrap();
    let (queue, _) = reachable_all_v3(&buttons).unwrap();

    assert_eq!(queue.first(), Some(&0));
    assert!(queue.contains(&9999));
    assert!(queue.iter().all(|&value| value <= 9999));
}

#[test]
fn v3_compare_multiple_configurations() {
    for input in [
        "",
        "[9]",
        "[3] [9]",
        "[9] [bksp]",
        "[2] [*2] [/2]",
        "[0->2] [2->0]",
        "[7] [oct]",
        "[12] [12->3] [bksp]",
        "[9] [*9] [/2] [oct] [bksp]",
        "[3] [3] [*5] [0->2]",
    ] {
        let buttons = parse_buttons(input).unwrap();

        for presses in 0..=4 {
            let v1 = reachable_numbers_v1(&buttons, presses).unwrap();
            let v2 = reachable_numbers_v2(&buttons, presses).unwrap();
            let v3 = reachable_numbers_v3(&buttons, presses).unwrap();

            assert_eq!(v1, v2, "P1 V2 : {input}");
            assert_eq!(v2, v3, "P1 V3 : {input}");
        }

        let v1 = reachable_all_v1(&buttons).unwrap();
        let v2 = visited_set_v2(&reachable_all_v2(&buttons).unwrap());

        let (queue, sum) = reachable_all_v3(&buttons).unwrap();
        let v3 = queue_set_v3(&queue);

        assert_eq!(v1, v2, "P2 V2 : {input}");
        assert_eq!(v2, v3, "P2 V3 : {input}");
        assert_eq!(queue.len(), v3.len());
        assert_eq!(sum, v3.iter().copied().sum::<u64>());
    }
}

// ============================================
// V4 - Transformations arithmetiques
// ============================================

/// Compare les resultats sans imposer des messages
/// d'erreur strictement identiques.
fn assert_operation_v4(value: u64, button: Button) {
    let reference = apply_button(value, button);
    let optimized = apply_button_v4(value, button);

    assert_eq!(
        reference.ok(),
        optimized.ok(),
        "Valeur : {value}, bouton : {button:?}"
    );
}

#[test]
fn v4_append_from_zero() {
    assert_eq!(append_v4(0, 9).unwrap(), 9);
    assert_eq!(append_v4(0, u64::MAX).unwrap(), u64::MAX);
}

#[test]
fn v4_append_multiple_digits() {
    assert_eq!(append_v4(123, 45).unwrap(), 12345);
    assert_eq!(append_v4(123, 0).unwrap(), 1230);
    assert_eq!(append_v4(12, 100).unwrap(), 12100);
}

#[test]
fn v4_append_overflow() {
    assert!(append_v4(u64::MAX, 9).is_err());
    assert!(append_v4(u64::MAX, u64::MAX).is_err());
}

#[test]
fn v4_replace_multiple_occurrences() {
    assert_eq!(replace_digit_v4(1213, 1, 9).unwrap(), 9293);
    assert_eq!(replace_digit_v4(1111, 1, 9).unwrap(), 9999);
}

#[test]
fn v4_replace_zero() {
    assert_eq!(replace_digit_v4(0, 0, 2).unwrap(), 2);
    assert_eq!(replace_digit_v4(101, 0, 2).unwrap(), 121);
    assert_eq!(replace_digit_v4(0, 1, 9).unwrap(), 0);
}

#[test]
fn v4_replace_leading_zero() {
    assert_eq!(replace_digit_v4(123, 1, 0).unwrap(), 23);
    assert_eq!(replace_digit_v4(101, 1, 0).unwrap(), 0);
}

#[test]
fn v4_replace_overflow() {
    assert!(replace_digit_v4(u64::MAX, 1, 9).is_err());
}

#[test]
fn v4_replace_complex_fallback() {
    for button in [
        Button::Replace(12, 3),
        Button::Replace(1, 99),
        Button::Replace(123, 456),
        Button::Replace(12, 0),
    ] {
        for value in [0, 1, 12, 123, 121212, u64::MAX] {
            assert_operation_v4(value, button);
        }
    }
}

#[test]
fn v4_octal_examples() {
    assert_eq!(octal_v4(0).unwrap(), 0);
    assert_eq!(octal_v4(9).unwrap(), 11);
    assert_eq!(octal_v4(123).unwrap(), 173);
    assert_eq!(octal_v4(173).unwrap(), 255);
}

#[test]
fn v4_octal_overflow() {
    assert!(octal_v4(u64::MAX).is_err());
}

#[test]
fn v4_exhaustive_single_digit_replacements() {
    for value in 0..=9999 {
        for source in 0..=9 {
            for target in 0..=9 {
                assert_operation_v4(value, Button::Replace(source, target));
            }
        }
    }
}

#[test]
fn v4_exhaustive_personal_operations() {
    let buttons = parse_buttons(include_str!("input.txt")).unwrap();

    for value in 0..=9999 {
        for &button in &buttons {
            assert_operation_v4(value, button);
        }
    }
}

#[test]
fn v4_exhaustive_bounded_operations() {
    let buttons = parse_buttons(include_str!("input.txt")).unwrap();

    for value in 0..=9999 {
        for &button in &buttons {
            assert_eq!(
                apply_button_bounded(value, button).unwrap(),
                apply_button_bounded_v4(value, button).unwrap(),
                "Valeur : {value}, bouton : {button:?}"
            );
        }
    }
}

#[test]
fn v4_large_values() {
    for value in [
        0,
        9,
        99,
        9999,
        10000,
        1_000_000_000,
        u64::MAX / 2,
        u64::MAX - 1,
        u64::MAX,
    ] {
        for button in [
            Button::Append(0),
            Button::Append(9),
            Button::Append(u64::MAX),
            Button::Multiply(9),
            Button::Divide(2),
            Button::Replace(1, 9),
            Button::Replace(9, 0),
            Button::Octal,
            Button::Backspace,
        ] {
            assert_operation_v4(value, button);
        }
    }
}

#[test]
fn v4_part1_official_example() {
    assert_eq!(
        sum_reachable_v4(include_str!("example.txt"), 3).unwrap(),
        4268
    );
}

#[test]
fn v4_part1_personal_input() {
    assert_eq!(
        sum_reachable_v4(include_str!("input.txt"), 3).unwrap(),
        18787
    );
}

#[test]
fn v4_part1_exact_states() {
    for input in [
        include_str!("example.txt"),
        include_str!("input.txt"),
        "[12] [12->3] [bksp]",
        "[0->2] [2->0]",
        "",
    ] {
        let buttons = parse_buttons(input).unwrap();

        for presses in 0..=4 {
            assert_eq!(
                reachable_numbers_v4(&buttons, presses).unwrap(),
                reachable_numbers_v1(&buttons, presses).unwrap()
            );
        }
    }
}

#[test]
fn v4_part2_official_example() {
    assert_eq!(
        sum_all_reachable_v4(include_str!("example.txt")).unwrap(),
        35332647
    );
}

#[test]
fn v4_part2_personal_input() {
    assert_eq!(
        sum_all_reachable_v4(include_str!("input.txt")).unwrap(),
        41068008
    );
}

#[test]
fn v4_part2_exact_states() {
    for input in [
        include_str!("example.txt"),
        include_str!("input.txt"),
        "[9] [bksp]",
        "[2] [*2] [/2]",
        "[12] [12->3] [bksp]",
        "[0] [1] [2] [3] [4] [5] [6] [7] [8] [9]",
        "",
    ] {
        let buttons = parse_buttons(input).unwrap();

        let (queue, sum) = reachable_all_v4(&buttons).unwrap();

        let states = queue_set_v3(&queue);

        assert_eq!(states, reachable_all_v1(&buttons).unwrap());
        assert_eq!(queue.len(), states.len());
        assert_eq!(sum, states.iter().copied().sum::<u64>());
    }
}

// ============================================
// V5 - Specialisation finale
// ============================================

#[test]
fn v5_bitset_size() {
    assert_eq!(VISITED_WORD_COUNT, 157);

    assert_eq!(std::mem::size_of::<[u64; VISITED_WORD_COUNT]>(), 1256);
}

#[test]
fn v5_bitset_boundaries() {
    let mut visited = [0_u64; VISITED_WORD_COUNT];

    for value in [0, 1, 63, 64, 65, 127, 128, 9998, 9999] {
        assert!(mark_visited_v5(&mut visited, value));
        assert!(!mark_visited_v5(&mut visited, value));
    }
}

#[test]
fn v5_bitset_all_states() {
    let mut visited = [0_u64; VISITED_WORD_COUNT];

    for value in 0..=9999 {
        assert!(mark_visited_v5(&mut visited, value));
    }

    for value in 0..=9999 {
        assert!(!mark_visited_v5(&mut visited, value));
    }

    assert_eq!(
        visited.iter().map(|word| word.count_ones()).sum::<u32>(),
        10000
    );
}

#[test]
fn v5_append_boundaries() {
    assert_eq!(
        apply_button_bounded_v5(999, Button::Append(9)).unwrap(),
        9999
    );

    assert_eq!(
        apply_button_bounded_v5(9999, Button::Append(9)).unwrap(),
        9999
    );

    assert_eq!(
        apply_button_bounded_v5(0, Button::Append(9999)).unwrap(),
        9999
    );
}

#[test]
fn v5_multiply_boundaries() {
    assert_eq!(
        apply_button_bounded_v5(4096, Button::Multiply(2)).unwrap(),
        8192
    );

    assert_eq!(
        apply_button_bounded_v5(8192, Button::Multiply(2)).unwrap(),
        8192
    );
}

#[test]
fn v5_division_boundaries() {
    assert_eq!(
        apply_button_bounded_v5(9999, Button::Divide(2)).unwrap(),
        4999
    );

    assert!(apply_button_bounded_v5(9999, Button::Divide(0)).is_err());
}

#[test]
fn v5_octal_boundaries() {
    assert_eq!(apply_button_bounded_v5(4095, Button::Octal).unwrap(), 7777);

    assert_eq!(apply_button_bounded_v5(4096, Button::Octal).unwrap(), 4096);

    assert_eq!(apply_button_bounded_v5(9999, Button::Octal).unwrap(), 9999);
}

#[test]
fn v5_replace_boundaries() {
    assert_eq!(
        apply_button_bounded_v5(0, Button::Replace(0, 9)).unwrap(),
        9
    );

    assert_eq!(
        apply_button_bounded_v5(9999, Button::Replace(9, 0)).unwrap(),
        0
    );

    assert_eq!(
        apply_button_bounded_v5(101, Button::Replace(1, 0)).unwrap(),
        0
    );
}

#[test]
fn v5_large_operands_fallback() {
    for value in [0_u16, 1, 9, 9999] {
        for button in [
            Button::Append(u64::MAX),
            Button::Multiply(u64::MAX),
            Button::Divide(u64::MAX),
            Button::Replace(1, 99999),
            Button::Replace(12, 3),
        ] {
            assert_eq!(
                apply_button_bounded_v4(u64::from(value), button).unwrap(),
                u64::from(apply_button_bounded_v5(value, button).unwrap())
            );
        }
    }
}

#[test]
fn v5_reject_invalid_initial_value() {
    assert!(apply_button_bounded_v5(10000, Button::Backspace).is_err());
}

#[test]
fn v5_exhaustive_personal_operations() {
    let buttons = parse_buttons(include_str!("input.txt")).unwrap();

    for value in 0_u16..=9999 {
        for &button in &buttons {
            assert_eq!(
                apply_button_bounded(u64::from(value), button).unwrap(),
                u64::from(apply_button_bounded_v5(value, button).unwrap()),
                "Valeur : {value}, bouton : {button:?}"
            );
        }
    }
}

#[test]
fn v5_exhaustive_digit_replacements() {
    for value in 0_u16..=9999 {
        for source in 0..=9 {
            for target in 0..=9 {
                let button = Button::Replace(source, target);

                assert_eq!(
                    apply_button_bounded(u64::from(value), button).unwrap(),
                    u64::from(apply_button_bounded_v5(value, button).unwrap())
                );
            }
        }
    }
}

#[test]
fn v5_exhaustive_octal_conversion() {
    for value in 0_u16..=9999 {
        assert_eq!(
            apply_button_bounded(u64::from(value), Button::Octal).unwrap(),
            u64::from(apply_button_bounded_v5(value, Button::Octal).unwrap())
        );
    }
}

#[test]
fn v5_part1_official_example() {
    assert_eq!(
        sum_reachable_v5(include_str!("example.txt"), 3).unwrap(),
        4268
    );
}

#[test]
fn v5_part1_personal_input() {
    assert_eq!(
        sum_reachable_v5(include_str!("input.txt"), 3).unwrap(),
        18787
    );
}

#[test]
fn v5_part1_exact_states() {
    for input in [
        include_str!("example.txt"),
        include_str!("input.txt"),
        "[9]",
        "[9] [9] [bksp]",
        "[12] [12->3] [bksp]",
        "[0->2] [2->0]",
        "",
    ] {
        let buttons = parse_buttons(input).unwrap();

        for presses in 0..=4 {
            let values = reachable_numbers_v5(&buttons, presses).unwrap();

            assert!(values.windows(2).all(|pair| pair[0] < pair[1]));

            let states: HashSet<u64> = values.into_iter().collect();

            assert_eq!(states, reachable_numbers_v1(&buttons, presses).unwrap());

            assert_eq!(states, reachable_numbers_v4(&buttons, presses).unwrap());
        }
    }
}

#[test]
fn v5_part2_official_example() {
    assert_eq!(
        sum_all_reachable_v5(include_str!("example.txt")).unwrap(),
        35332647
    );
}

#[test]
fn v5_part2_personal_input() {
    assert_eq!(
        sum_all_reachable_v5(include_str!("input.txt")).unwrap(),
        41068008
    );
}

#[test]
fn v5_part2_all_possible_states() {
    let buttons = parse_buttons("[0] [1] [2] [3] [4] [5] [6] [7] [8] [9]").unwrap();

    let (queue, sum) = reachable_all_v5(&buttons).unwrap();

    assert_eq!(queue.len(), 10000);
    assert_eq!(queue_set_v3(&queue).len(), 10000);
    assert_eq!(sum, 49995000);
}

#[test]
fn v5_part2_exact_states() {
    for input in [
        include_str!("example.txt"),
        include_str!("input.txt"),
        "[9] [bksp]",
        "[2] [*2] [/2]",
        "[12] [12->3] [bksp]",
        "[0->2] [2->0]",
        "",
    ] {
        let buttons = parse_buttons(input).unwrap();

        let (queue, sum) = reachable_all_v5(&buttons).unwrap();
        let states = queue_set_v3(&queue);

        let (queue_v4, sum_v4) = reachable_all_v4(&buttons).unwrap();

        assert_eq!(states, reachable_all_v1(&buttons).unwrap());
        assert_eq!(states, queue_set_v3(&queue_v4));
        assert_eq!(queue.len(), states.len());
        assert_eq!(sum, sum_v4);
        assert_eq!(sum, states.iter().copied().sum::<u64>());
    }
}

// ============================================
// Benchmark comparatif - Jour 05
// ============================================

#[test]
#[ignore = "Benchmark comparatif facultatif"]
fn benchmark_day05_versions() {
    use std::hint::black_box;
    use std::time::{Duration, Instant};

    const VERSION_COUNT: usize = 5;
    const CAMPAIGNS: usize = 3;
    const WARMUP: usize = 100;
    const ITERATIONS: usize = 1000;

    type Solver = fn(&str) -> Result<u64, String>;

    // Adapte les solveurs P1 a une signature commune.
    let part1_solvers: [Solver; VERSION_COUNT] = [
        |input| sum_reachable_v1(input, 3),
        |input| sum_reachable_v2(input, 3),
        |input| sum_reachable_v3(input, 3),
        |input| sum_reachable_v4(input, 3),
        |input| sum_reachable_v5(input, 3),
    ];

    let part2_solvers: [Solver; VERSION_COUNT] = [
        sum_all_reachable_v1,
        sum_all_reachable_v2,
        sum_all_reachable_v3,
        sum_all_reachable_v4,
        sum_all_reachable_v5,
    ];

    let input = include_str!("input.txt");

    /// Calcule la mediane d'une collection de durees.
    fn median(samples: &mut [Duration]) -> Duration {
        assert!(!samples.is_empty());

        samples.sort_unstable();

        let middle = samples.len() / 2;

        if samples.len().is_multiple_of(2) {
            (samples[middle - 1] + samples[middle]) / 2
        } else {
            samples[middle]
        }
    }

    /// Convertit une duree en microsecondes.
    fn micros(duration: Duration) -> f64 {
        duration.as_secs_f64() * 1_000_000.0
    }

    /// Compare toutes les versions d'une partie.
    fn compare_part(part: usize, input: &str, expected: u64, solvers: &[Solver; VERSION_COUNT]) {
        let mut campaign_medians = [[Duration::ZERO; VERSION_COUNT]; CAMPAIGNS];

        println!();
        println!("========================================");
        println!("PARTIE {part}");
        println!("========================================");
        println!("Resultat attendu : {expected}");

        // Verification initiale de toutes les versions.
        for (index, solver) in solvers.iter().enumerate() {
            assert_eq!(
                solver(input).unwrap(),
                expected,
                "Resultat incorrect pour V{}",
                index + 1
            );
        }

        for (campaign, medians) in campaign_medians.iter_mut().enumerate() {
            println!();
            println!("--- Campagne {} / {} ---", campaign + 1, CAMPAIGNS);

            // Rotation de l'ordre des versions.
            for offset in 0..VERSION_COUNT {
                let index = (campaign + offset) % VERSION_COUNT;
                let solver = solvers[index];

                // Prechauffage non chronometre.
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

                    // Verification hors chronometrage.
                    assert_eq!(result.unwrap(), expected);

                    samples.push(elapsed);
                }

                let med = median(&mut samples);

                let min = samples[0];
                let max = samples[samples.len() - 1];

                let mean = samples
                    .iter()
                    .map(|duration| micros(*duration))
                    .sum::<f64>()
                    / samples.len() as f64;

                medians[index] = med;

                println!(
                    "V{} | min {:>10.3} us | \
                     max {:>10.3} us | \
                     moy {:>10.3} us | \
                     med {:>10.3} us",
                    index + 1,
                    micros(min),
                    micros(max),
                    mean,
                    micros(med)
                );
            }
        }

        // Mediane des medianes de campagne.
        let mut final_medians = [Duration::ZERO; VERSION_COUNT];

        for (index, final_median) in final_medians.iter_mut().enumerate() {
            let mut samples = campaign_medians.map(|medians| medians[index]);

            *final_median = median(&mut samples);
        }

        let baseline = micros(final_medians[0]);

        println!();
        println!("========================================");
        println!("SYNTHESE PARTIE {part}");
        println!("========================================");

        println!(
            "{:<8} {:>12} {:>12} {:>12} {:>12} {:>10} {:>10}",
            "Version", "C1 (us)", "C2 (us)", "C3 (us)", "Final (us)", "Gain (%)", "Facteur"
        );

        for (index, duration) in final_medians.iter().enumerate() {
            let final_time = micros(*duration);

            let gain = (1.0 - final_time / baseline) * 100.0;

            let speedup = baseline / final_time;

            println!(
                "V{:<7} {:>12.3} {:>12.3} {:>12.3} \
                 {:>12.3} {:>10.2} {:>9.2}x",
                index + 1,
                micros(campaign_medians[0][index]),
                micros(campaign_medians[1][index]),
                micros(campaign_medians[2][index]),
                final_time,
                gain,
                speedup
            );
        }

        let (winner, best) = final_medians
            .iter()
            .enumerate()
            .min_by_key(|(_, duration)| **duration)
            .unwrap();

        println!();
        println!(
            "Meilleure version P{part} : V{} ({:.3} us)",
            winner + 1,
            micros(*best)
        );
    }

    println!();
    println!("========================================");
    println!("BENCHMARK COMPARATIF - JOUR 05");
    println!("========================================");
    println!("Versions       : {VERSION_COUNT}");
    println!("Campagnes      : {CAMPAIGNS}");
    println!("Prechauffages  : {WARMUP}");
    println!("Mesures        : {ITERATIONS}");
    println!(
        "Total mesures  : {}",
        VERSION_COUNT * CAMPAIGNS * ITERATIONS * 2
    );

    let start = Instant::now();

    compare_part(1, input, 18787, &part1_solvers);
    compare_part(2, input, 41068008, &part2_solvers);

    println!();
    println!("========================================");
    println!("FIN DU BENCHMARK COMPARATIF");
    println!("========================================");
    println!("Duree totale : {:.3} s", start.elapsed().as_secs_f64());
}
