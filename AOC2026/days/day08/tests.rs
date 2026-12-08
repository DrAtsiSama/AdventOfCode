use super::*;

const EXAMPLE: &str = include_str!("example.txt");
const PERSONAL: &str = include_str!("input.txt");

// ============================================
// Outils de test
// ============================================

fn make_input(seed: &str, start: usize, length: usize) -> String {
    format!(
        "Seed: {seed}\n\
         Password start: {start}\n\
         Password length: {length}"
    )
}

fn generate(seed: &str, length: usize) -> String {
    String::from_utf8(generate_sequence_v1(seed.as_bytes(), length).unwrap()).unwrap()
}

// ============================================
// Parsing - 20 tests
// ============================================

#[test]
fn parse_example() {
    let p = parse_input(EXAMPLE).unwrap();

    assert_eq!(p.seed, b"abcde");
    assert_eq!(p.start, 60);
    assert_eq!(p.length, 8);
}

#[test]
fn parse_personal() {
    let p = parse_input(PERSONAL).unwrap();

    assert_eq!(p.seed, b"swbchgpd");
    assert_eq!(p.start, 1267);
    assert_eq!(p.length, 16);
}

#[test]
fn parse_empty() {
    assert!(parse_input("").is_err());
}

#[test]
fn parse_missing_seed() {
    assert!(parse_input("Password start: 1\nPassword length: 1").is_err());
}

#[test]
fn parse_missing_start() {
    assert!(parse_input("Seed: abc\nPassword length: 1").is_err());
}

#[test]
fn parse_missing_length() {
    assert!(parse_input("Seed: abc\nPassword start: 1").is_err());
}

#[test]
fn parse_empty_seed() {
    assert!(parse_input(&make_input("", 1, 1)).is_err());
}

#[test]
fn parse_numeric_seed() {
    assert!(parse_input(&make_input("abc123", 1, 1)).is_err());
}

#[test]
fn parse_unicode_seed() {
    assert!(parse_input(&make_input("abcé", 1, 1)).is_err());
}

#[test]
fn parse_uppercase_seed() {
    let p = parse_input(&make_input("ABC", 1, 1)).unwrap();

    assert_eq!(p.seed, b"ABC");
}

#[test]
fn parse_zero_start() {
    assert!(parse_input(&make_input("abc", 0, 1)).is_err());
}

#[test]
fn parse_zero_length() {
    assert!(parse_input(&make_input("abc", 1, 0)).is_err());
}

#[test]
fn parse_invalid_start() {
    assert!(
        parse_input(
            "Seed: abc\n\
             Password start: x\n\
             Password length: 1"
        )
        .is_err()
    );
}

#[test]
fn parse_negative_length() {
    assert!(
        parse_input(
            "Seed: abc\n\
             Password start: 1\n\
             Password length: -1"
        )
        .is_err()
    );
}

#[test]
fn parse_duplicate_seed() {
    let input = format!("{EXAMPLE}\nSeed: xyz");

    assert!(parse_input(&input).is_err());
}

#[test]
fn parse_duplicate_start() {
    let input = format!("{EXAMPLE}\nPassword start: 1");

    assert!(parse_input(&input).is_err());
}

#[test]
fn parse_duplicate_length() {
    let input = format!("{EXAMPLE}\nPassword length: 1");

    assert!(parse_input(&input).is_err());
}

#[test]
fn parse_unknown_parameter() {
    let input = format!("{EXAMPLE}\nUnknown: 1");

    assert!(parse_input(&input).is_err());
}

#[test]
fn parse_invalid_line() {
    let input = format!("{EXAMPLE}\ninvalid");

    assert!(parse_input(&input).is_err());
}

#[test]
fn parse_whitespace_and_order() {
    let p = parse_input(
        "\n Password length : 2 \n\
         \n Seed : abc \n\
         Password start : 1 \n",
    )
    .unwrap();

    assert_eq!(p.seed, b"abc");
    assert_eq!(p.start, 1);
    assert_eq!(p.length, 2);
}

// ============================================
// Generation - 15 tests
// ============================================

#[test]
fn generate_step_zero() {
    assert_eq!(generate("abcde", 5), "abcde");
}

#[test]
fn generate_step_one() {
    assert_eq!(generate("abcde", 6), "abcdea");
}

#[test]
fn generate_step_two() {
    assert_eq!(generate("abcde", 8), "abcdeacb");
}

#[test]
fn generate_step_three() {
    assert_eq!(generate("abcde", 11), "abcdeacbedc");
}

#[test]
fn generate_step_four() {
    assert_eq!(generate("abcde", 15), "abcdeacbedccaed");
}

#[test]
fn generate_step_five() {
    assert_eq!(generate("abcde", 20), "abcdeacbedccaedebcae");
}

#[test]
fn generate_step_six() {
    assert_eq!(generate("abcde", 26), "abcdeacbedccaedebcaecdebca");
}

#[test]
fn generate_step_seven() {
    assert_eq!(generate("abcde", 33), "abcdeacbedccaedebcaecdebcaaccdebc");
}

#[test]
fn generate_step_eight_length() {
    assert_eq!(generate("abcde", 41).len(), 41);
}

#[test]
fn generate_step_nine_length() {
    assert_eq!(generate("abcde", 50).len(), 50);
}

#[test]
fn generate_step_ten_length() {
    assert_eq!(generate("abcde", 60).len(), 60);
}

#[test]
fn generate_step_eleven_length() {
    assert_eq!(generate("abcde", 67).len(), 71);
}

#[test]
fn generate_personal_length() {
    assert_eq!(generate("swbchgpd", 1282).len(), 1283);
}

#[test]
fn generate_short_seed_error() {
    assert!(generate_sequence_v1(b"a", 3).is_err());
}

#[test]
fn generate_repeated_letters() {
    assert!(generate("aaaaa", 100).bytes().all(|byte| byte == b'a'));
}

// ============================================
// Bornes et extraction - 10 tests
// ============================================

#[test]
fn bounds_example() {
    let p = parse_input(EXAMPLE).unwrap();

    assert_eq!(password_bounds(&p).unwrap(), (59, 67));
}

#[test]
fn bounds_personal() {
    let p = parse_input(PERSONAL).unwrap();

    assert_eq!(password_bounds(&p).unwrap(), (1266, 1282));
}

#[test]
fn bounds_first_position() {
    let p = parse_input(&make_input("abc", 1, 1)).unwrap();

    assert_eq!(password_bounds(&p).unwrap(), (0, 1));
}

#[test]
fn bounds_overflow() {
    let p = Parameters {
        seed: b"abc".to_vec(),
        start: usize::MAX,
        length: 2,
    };

    assert!(password_bounds(&p).is_err());
}

#[test]
fn bounds_zero_position() {
    let p = Parameters {
        seed: b"abc".to_vec(),
        start: 0,
        length: 1,
    };

    assert!(password_bounds(&p).is_err());
}

#[test]
fn extract_first_character() {
    assert_eq!(extract_password(b"abcde", 0, 1).unwrap(), "a");
}

#[test]
fn extract_last_character() {
    assert_eq!(extract_password(b"abcde", 4, 5).unwrap(), "e");
}

#[test]
fn extract_complete_sequence() {
    assert_eq!(extract_password(b"abcde", 0, 5).unwrap(), "abcde");
}

#[test]
fn extract_out_of_bounds() {
    assert!(extract_password(b"abcde", 0, 6).is_err());
}

#[test]
fn extract_invalid_utf8() {
    assert!(extract_password(&[255], 0, 1).is_err());
}

// ============================================
// Solveur complet - 5 tests
// ============================================

#[test]
fn v1_p1_example() {
    assert_eq!(solve_part1_v1(EXAMPLE).unwrap(), "dceacbed");
}

#[test]
fn v1_p1_personal() {
    assert_eq!(solve_part1_v1(PERSONAL).unwrap(), "sdpbwhcbpghcssbw");
}

#[test]
fn v1_p1_password_in_seed() {
    let input = make_input("abcde", 2, 3);

    assert_eq!(solve_part1_v1(&input).unwrap(), "bcd");
}

#[test]
fn v1_p1_cross_step_boundary() {
    let input = make_input("abcde", 4, 4);

    assert_eq!(solve_part1_v1(&input).unwrap(), "deac");
}

#[test]
fn v1_p1_single_character() {
    let input = make_input("abcde", 6, 1);

    assert_eq!(solve_part1_v1(&input).unwrap(), "a");
}

// ============================================
// Partie 2 - V1
// Longueurs triangulaires - 8 tests
// ============================================

#[test]
fn reverse_triangular_zero() {
    assert_eq!(reverse::triangular(0), 0);
}

#[test]
fn reverse_triangular_one() {
    assert_eq!(reverse::triangular(1), 1);
}

#[test]
fn reverse_triangular_two() {
    assert_eq!(reverse::triangular(2), 3);
}

#[test]
fn reverse_triangular_three() {
    assert_eq!(reverse::triangular(3), 6);
}

#[test]
fn reverse_triangular_fifty() {
    assert_eq!(reverse::triangular(50), 1275);
}

#[test]
fn reverse_triangular_large() {
    assert_eq!(reverse::triangular(1_000_000), 500_000_500_000);
}

#[test]
fn reverse_triangular_u64_max() {
    assert_eq!(
        reverse::triangular(u64::MAX),
        u128::from(u64::MAX) * (1_u128 << 63)
    );
}

#[test]
fn reverse_sequence_lengths() {
    assert_eq!(reverse::sequence_length(5, 0), 5);
    assert_eq!(reverse::sequence_length(5, 1), 6);
    assert_eq!(reverse::sequence_length(5, 2), 8);
    assert_eq!(reverse::sequence_length(8, 50), 1283);
}

// ============================================
// Recherche dichotomique - 10 tests
// ============================================

#[test]
fn reverse_find_step_seed_start() {
    assert_eq!(reverse::find_step(5, 0), 0);
}

#[test]
fn reverse_find_step_seed_end() {
    assert_eq!(reverse::find_step(5, 4), 0);
}

#[test]
fn reverse_find_step_one() {
    assert_eq!(reverse::find_step(5, 5), 1);
}

#[test]
fn reverse_find_step_two_start() {
    assert_eq!(reverse::find_step(5, 6), 2);
}

#[test]
fn reverse_find_step_two_end() {
    assert_eq!(reverse::find_step(5, 7), 2);
}

#[test]
fn reverse_find_step_three_start() {
    assert_eq!(reverse::find_step(5, 8), 3);
}

#[test]
fn reverse_find_step_three_end() {
    assert_eq!(reverse::find_step(5, 10), 3);
}

#[test]
fn reverse_find_step_four() {
    assert_eq!(reverse::find_step(5, 11), 4);
}

#[test]
fn reverse_find_step_personal() {
    assert_eq!(reverse::find_step(8, 1266), 50);
    assert_eq!(reverse::find_step(8, 1281), 50);
}

#[test]
fn reverse_find_step_large_boundaries() {
    for index in [1_000_000_u64, 1_000_000_000, 100_000_000_000_000, u64::MAX] {
        let step = reverse::find_step(8, index);

        assert!(reverse::sequence_length(8, step - 1) <= u128::from(index));

        assert!(reverse::sequence_length(8, step) > u128::from(index));
    }
}

// ============================================
// Correspondance inverse - 8 tests
// ============================================

#[test]
fn reverse_previous_seed() {
    assert_eq!(reverse::previous_index(5, 3).unwrap(), 3);
}

#[test]
fn reverse_previous_step_one() {
    assert_eq!(reverse::previous_index(5, 5).unwrap(), 0);
}

#[test]
fn reverse_previous_step_two_first() {
    assert_eq!(reverse::previous_index(5, 6).unwrap(), 2);
}

#[test]
fn reverse_previous_step_two_last() {
    assert_eq!(reverse::previous_index(5, 7).unwrap(), 1);
}

#[test]
fn reverse_previous_step_three_first() {
    assert_eq!(reverse::previous_index(5, 8).unwrap(), 4);
}

#[test]
fn reverse_previous_step_three_middle() {
    assert_eq!(reverse::previous_index(5, 9).unwrap(), 3);
}

#[test]
fn reverse_previous_step_three_last() {
    assert_eq!(reverse::previous_index(5, 10).unwrap(), 2);
}

#[test]
fn reverse_previous_always_decreases() {
    for index in 5..10_000 {
        let previous = reverse::previous_index(5, index).unwrap();

        assert!(previous < index);
    }
}

// ============================================
// Resolution de caracteres - 8 tests
// ============================================

#[test]
fn reverse_character_seed() {
    assert_eq!(reverse::resolve_character(b"abcde", 2).unwrap(), b'c');
}

#[test]
fn reverse_character_step_one() {
    assert_eq!(reverse::resolve_character(b"abcde", 5).unwrap(), b'a');
}

#[test]
fn reverse_character_step_two() {
    assert_eq!(reverse::resolve_character(b"abcde", 6).unwrap(), b'c');
}

#[test]
fn reverse_character_multiple_steps() {
    assert_eq!(reverse::resolve_character(b"abcde", 59).unwrap(), b'd');
}

#[test]
fn reverse_character_repeated_seed() {
    assert_eq!(
        reverse::resolve_character(b"aaaaa", 100_000_000_000_000,).unwrap(),
        b'a'
    );
}

#[test]
fn reverse_character_empty_seed() {
    assert!(reverse::resolve_character(b"", 0).is_err());
}

#[test]
fn reverse_character_single_seed() {
    assert_eq!(reverse::resolve_character(b"a", 1).unwrap(), b'a');

    assert!(reverse::resolve_character(b"a", 2).is_err());
}

#[test]
fn reverse_character_matches_forward() {
    for seed in ["ab", "abc", "abcde", "swbchgpd", "ABCDE", "aaaaa"] {
        let sequence = generate_sequence_v1(seed.as_bytes(), 4096).unwrap();

        for (index, &expected) in sequence.iter().enumerate() {
            assert_eq!(
                reverse::resolve_character(seed.as_bytes(), index as u64,).unwrap(),
                expected,
                "Graine {seed}, indice {index}"
            );
        }
    }
}

// ============================================
// Extraction inverse - 8 tests
// ============================================

#[test]
fn reverse_extract_seed() {
    assert_eq!(reverse::extract(b"abcde", 0, 5).unwrap(), "abcde");
}

#[test]
fn reverse_extract_cross_boundary() {
    assert_eq!(reverse::extract(b"abcde", 3, 7).unwrap(), "deac");
}

#[test]
fn reverse_extract_part1_example() {
    assert_eq!(reverse::extract(b"abcde", 59, 67).unwrap(), "dceacbed");
}

#[test]
fn reverse_extract_part1_personal() {
    assert_eq!(
        reverse::extract(b"swbchgpd", 1266, 1282,).unwrap(),
        "sdpbwhcbpghcssbw"
    );
}

#[test]
fn reverse_extract_empty_range() {
    assert!(reverse::extract(b"abcde", 5, 5).is_err());
}

#[test]
fn reverse_extract_invalid_range() {
    assert!(reverse::extract(b"abcde", 10, 5).is_err());
}

#[test]
fn reverse_extract_invalid_utf8() {
    assert!(reverse::extract(&[255, 255], 0, 1).is_err());
}

#[test]
fn reverse_extract_matches_forward() {
    for seed in ["ab", "abcde", "swbchgpd"] {
        for start in [0_usize, 1, 5, 10, 100, 1000] {
            for length in [1_usize, 2, 8, 16, 32] {
                let end = start + length;

                let sequence = generate_sequence_v1(seed.as_bytes(), end).unwrap();

                let expected = extract_password(&sequence, start, end).unwrap();

                let actual = reverse::extract(seed.as_bytes(), start as u64, end as u64).unwrap();

                assert_eq!(actual, expected);
            }
        }
    }
}

// ============================================
// Solveur complet P2 - 8 tests
// ============================================

#[test]
fn v1_p2_example() {
    assert_eq!(solve_part2_v1(EXAMPLE).unwrap(), "edebcaac");
}

#[test]
fn v1_p2_personal() {
    assert_eq!(solve_part2_v1(PERSONAL).unwrap(), "dppcsdpghwbsdpgc");
}

#[test]
fn v1_p2_repeated_letters() {
    let input = make_input("aaaaa", 1, 16);

    assert_eq!(solve_part2_v1(&input).unwrap(), "aaaaaaaaaaaaaaaa");
}

#[test]
fn v1_p2_single_character() {
    let input = make_input("abcde", 60, 1);

    assert_eq!(solve_part2_v1(&input).unwrap(), "e");
}

#[test]
fn v1_p2_invalid_input() {
    assert!(solve_part2_v1("").is_err());
}

#[test]
fn v1_p2_short_seed() {
    let input = make_input("a", 1, 8);

    assert!(solve_part2_v1(&input).is_err());
}

#[test]
fn v1_p2_position_overflow() {
    let input = make_input("abcde", usize::MAX, 1);

    assert!(solve_part2_v1(&input).is_err());
}

#[test]
fn v1_p2_offset_consistency() {
    let parameters = parse_input(PERSONAL).unwrap();

    let (start, end) = password_bounds(&parameters).unwrap();

    let expected = reverse::extract(
        &parameters.seed,
        start as u64 + PART2_OFFSET,
        end as u64 + PART2_OFFSET,
    )
    .unwrap();

    assert_eq!(solve_part2_v1(PERSONAL).unwrap(), expected);
}
