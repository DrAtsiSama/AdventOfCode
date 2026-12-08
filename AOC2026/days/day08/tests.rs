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

// ============================================
// V2 - Generation directe - 8 tests
// ============================================

#[test]
fn v2_generate_seed_only() {
    assert_eq!(generate_sequence_v2(b"abcde", 5).unwrap(), b"abcde");
}

#[test]
fn v2_generate_first_step() {
    assert_eq!(generate_sequence_v2(b"abcde", 6).unwrap(), b"abcdea");
}

#[test]
fn v2_generate_second_step() {
    assert_eq!(generate_sequence_v2(b"abcde", 8).unwrap(), b"abcdeacb");
}

#[test]
fn v2_generate_third_step() {
    assert_eq!(generate_sequence_v2(b"abcde", 11).unwrap(), b"abcdeacbedc");
}

#[test]
fn v2_generate_personal_length() {
    assert_eq!(generate_sequence_v2(b"swbchgpd", 1282).unwrap().len(), 1283);
}

#[test]
fn v2_generate_short_seed() {
    assert!(generate_sequence_v2(b"a", 3).is_err());
}

#[test]
fn v2_generate_repeated_letters() {
    assert!(
        generate_sequence_v2(b"aaaaa", 4096)
            .unwrap()
            .iter()
            .all(|&character| character == b'a')
    );
}

#[test]
fn v2_generate_matches_v1() {
    for seed in ["ab", "abc", "abcde", "swbchgpd", "ABCDE", "aaaaa"] {
        for length in [1_usize, 2, 5, 10, 100, 1000, 4096, 10_000] {
            let expected = generate_sequence_v1(seed.as_bytes(), length).unwrap();

            let actual = generate_sequence_v2(seed.as_bytes(), length).unwrap();

            assert_eq!(actual, expected);
        }
    }
}

// ============================================
// V2 - Inversion mathematique - 8 tests
// ============================================

#[test]
fn v2_step_inside_seed() {
    assert_eq!(reverse::find_step_v2(5, 0), 0);
    assert_eq!(reverse::find_step_v2(5, 4), 0);
}

#[test]
fn v2_step_one() {
    assert_eq!(reverse::find_step_v2(5, 5), 1);
}

#[test]
fn v2_step_two() {
    assert_eq!(reverse::find_step_v2(5, 6), 2);
    assert_eq!(reverse::find_step_v2(5, 7), 2);
}

#[test]
fn v2_step_three() {
    for index in 8..11 {
        assert_eq!(reverse::find_step_v2(5, index), 3);
    }
}

#[test]
fn v2_step_personal() {
    assert_eq!(reverse::find_step_v2(8, 1266), 50);

    assert_eq!(reverse::find_step_v2(8, 1281), 50);
}

#[test]
fn v2_step_triangular_boundaries() {
    for seed_length in [2_u64, 5, 8, 32] {
        for step in [1_u64, 2, 3, 10, 100, 1000, 1_000_000, 14_142_136] {
            let start = reverse::sequence_length(seed_length, step - 1) as u64;

            let end = reverse::sequence_length(seed_length, step) as u64;

            assert_eq!(reverse::find_step_v2(seed_length, start), step);

            assert_eq!(reverse::find_step_v2(seed_length, end - 1), step);

            assert_eq!(reverse::find_step_v2(seed_length, end), step + 1);
        }
    }
}

#[test]
fn v2_step_u64_max() {
    let step = reverse::find_step_v2(8, u64::MAX);

    assert_eq!(step, reverse::find_step(8, u64::MAX));

    assert!(reverse::sequence_length(8, step - 1) <= u128::from(u64::MAX));

    assert!(reverse::sequence_length(8, step) > u128::from(u64::MAX));
}

#[test]
fn v2_step_matches_v1() {
    for seed_length in [2_u64, 5, 8, 32] {
        for index in 0..10_000 {
            assert_eq!(
                reverse::find_step_v2(seed_length, index),
                reverse::find_step(seed_length, index)
            );
        }

        for index in [
            1_000_000_u64,
            1_000_000_000,
            100_000_000_000_000,
            u64::MAX - 1,
            u64::MAX,
        ] {
            assert_eq!(
                reverse::find_step_v2(seed_length, index),
                reverse::find_step(seed_length, index)
            );
        }
    }
}

// ============================================
// V2 - Resolution inverse - 8 tests
// ============================================

#[test]
fn v2_previous_matches_v1() {
    for seed_length in [2_u64, 5, 8, 32] {
        for index in 0..4096 {
            assert_eq!(
                reverse::previous_index_v2(seed_length, index,).unwrap(),
                reverse::previous_index(seed_length, index,).unwrap()
            );
        }
    }
}

#[test]
fn v2_character_matches_forward() {
    for seed in ["ab", "abcde", "swbchgpd"] {
        let sequence = generate_sequence_v1(seed.as_bytes(), 4096).unwrap();

        for (index, &expected) in sequence.iter().enumerate() {
            assert_eq!(
                reverse::resolve_character_v2(seed.as_bytes(), index as u64,).unwrap(),
                expected
            );
        }
    }
}

#[test]
fn v2_character_large_indices() {
    for index in [
        1_000_000_u64,
        1_000_000_000,
        100_000_000_000_000,
        u64::MAX - 1,
    ] {
        assert_eq!(
            reverse::resolve_character_v2(b"swbchgpd", index,).unwrap(),
            reverse::resolve_character(b"swbchgpd", index,).unwrap()
        );
    }
}

#[test]
fn v2_character_empty_seed() {
    assert!(reverse::resolve_character_v2(b"", 0).is_err());
}

#[test]
fn v2_character_single_seed() {
    assert_eq!(reverse::resolve_character_v2(b"a", 1).unwrap(), b'a');

    assert!(reverse::resolve_character_v2(b"a", 2).is_err());
}

#[test]
fn v2_extract_matches_v1() {
    for seed in ["ab", "abcde", "swbchgpd"] {
        for start in [0_u64, 1, 100, 1000, 100_000_000_000_000] {
            for length in [1_u64, 8, 16, 32] {
                let end = start + length;

                assert_eq!(
                    reverse::extract_v2(seed.as_bytes(), start, end,).unwrap(),
                    reverse::extract(seed.as_bytes(), start, end,).unwrap()
                );
            }
        }
    }
}

#[test]
fn v2_extract_invalid_bounds() {
    assert!(reverse::extract_v2(b"abcde", 5, 5).is_err());

    assert!(reverse::extract_v2(b"abcde", 10, 5).is_err());
}

#[test]
fn v2_extract_invalid_utf8() {
    assert!(reverse::extract_v2(&[255, 255], 0, 1).is_err());
}

// ============================================
// V2 - Solveurs complets - 6 tests
// ============================================

#[test]
fn v2_p1_example() {
    assert_eq!(solve_part1_v2(EXAMPLE).unwrap(), "dceacbed");
}

#[test]
fn v2_p1_personal() {
    assert_eq!(solve_part1_v2(PERSONAL).unwrap(), "sdpbwhcbpghcssbw");
}

#[test]
fn v2_p2_example() {
    assert_eq!(solve_part2_v2(EXAMPLE).unwrap(), "edebcaac");
}

#[test]
fn v2_p2_personal() {
    assert_eq!(solve_part2_v2(PERSONAL).unwrap(), "dppcsdpghwbsdpgc");
}

#[test]
fn v2_p1_matches_v1() {
    for seed in ["ab", "abcde", "swbchgpd"] {
        for start in [1_usize, 5, 60, 1267, 10_000] {
            for length in [1_usize, 8, 16, 32] {
                let input = make_input(seed, start, length);

                assert_eq!(
                    solve_part1_v2(&input).unwrap(),
                    solve_part1_v1(&input).unwrap()
                );
            }
        }
    }
}

#[test]
fn v2_p2_matches_v1() {
    for seed in ["ab", "abcde", "swbchgpd"] {
        for start in [1_usize, 5, 60, 1267, 10_000] {
            for length in [1_usize, 8, 16, 32] {
                let input = make_input(seed, start, length);

                assert_eq!(
                    solve_part2_v2(&input).unwrap(),
                    solve_part2_v1(&input).unwrap()
                );
            }
        }
    }
}

// ============================================
// V3 - Generation preallouee - 10 tests
// ============================================

#[test]
fn v3_generate_seed_only() {
    assert_eq!(generate_sequence_v3(b"abcde", 5).unwrap(), b"abcde");
}

#[test]
fn v3_generate_shorter_than_seed() {
    assert_eq!(generate_sequence_v3(b"abcde", 2).unwrap(), b"abcde");
}

#[test]
fn v3_generate_first_step() {
    assert_eq!(generate_sequence_v3(b"abcde", 6).unwrap(), b"abcdea");
}

#[test]
fn v3_generate_partial_second_step() {
    assert_eq!(generate_sequence_v3(b"abcde", 7).unwrap(), b"abcdeac");
}

#[test]
fn v3_generate_complete_second_step() {
    assert_eq!(generate_sequence_v3(b"abcde", 8).unwrap(), b"abcdeacb");
}

#[test]
fn v3_generate_partial_third_step() {
    assert_eq!(generate_sequence_v3(b"abcde", 10).unwrap(), b"abcdeacbed");
}

#[test]
fn v3_generate_personal_exact_length() {
    assert_eq!(generate_sequence_v3(b"swbchgpd", 1282).unwrap().len(), 1282);
}

#[test]
fn v3_generate_short_seed() {
    assert!(generate_sequence_v3(b"a", 3).is_err());
}

#[test]
fn v3_generate_single_seed_valid() {
    assert_eq!(generate_sequence_v3(b"a", 2).unwrap(), b"aa");
}

#[test]
fn v3_generate_matches_v1_prefix() {
    for seed in ["ab", "abc", "abcde", "swbchgpd", "ABCDE", "aaaaa"] {
        for length in 1_usize..512 {
            let expected = generate_sequence_v1(seed.as_bytes(), length).unwrap();

            let actual = generate_sequence_v3(seed.as_bytes(), length).unwrap();

            let expected_length = length.max(seed.len());

            assert_eq!(actual.len(), expected_length);

            assert_eq!(actual.as_slice(), &expected[..expected_length]);
        }
    }
}

// ============================================
// V3 - Resolution avec cache - 10 tests
// ============================================

#[test]
fn v3_extract_seed() {
    assert_eq!(reverse::extract_v3(b"abcde", 0, 5).unwrap(), "abcde");
}

#[test]
fn v3_extract_cross_seed_boundary() {
    assert_eq!(reverse::extract_v3(b"abcde", 3, 7).unwrap(), "deac");
}

#[test]
fn v3_extract_single_character() {
    assert_eq!(reverse::extract_v3(b"abcde", 59, 60).unwrap(), "d");
}

#[test]
fn v3_extract_repeated_letters() {
    assert_eq!(
        reverse::extract_v3(b"aaaaa", 100_000_000_000_000, 100_000_000_000_064,).unwrap(),
        "a".repeat(64)
    );
}

#[test]
fn v3_extract_invalid_bounds() {
    assert!(reverse::extract_v3(b"abcde", 5, 5).is_err());

    assert!(reverse::extract_v3(b"abcde", 10, 5).is_err());
}

#[test]
fn v3_extract_invalid_seed() {
    assert!(reverse::extract_v3(b"", 0, 1).is_err());

    assert!(reverse::extract_v3(b"a", 0, 3).is_err());
}

#[test]
fn v3_extract_invalid_utf8() {
    assert!(reverse::extract_v3(&[255, 255], 0, 1).is_err());
}

#[test]
fn v3_extract_triangular_boundaries() {
    for step in [1_u64, 2, 3, 10, 50, 100, 1000, 1_000_000, 14_142_136] {
        let boundary = reverse::sequence_length(5, step) as u64;

        let start = boundary - 1;
        let end = boundary + 16;

        assert_eq!(
            reverse::extract_v3(b"abcde", start, end,).unwrap(),
            reverse::extract_v2(b"abcde", start, end,).unwrap()
        );
    }
}

#[test]
fn v3_extract_near_u64_max() {
    assert_eq!(
        reverse::extract_v3(b"swbchgpd", u64::MAX - 64, u64::MAX,).unwrap(),
        reverse::extract_v2(b"swbchgpd", u64::MAX - 64, u64::MAX,).unwrap()
    );
}

#[test]
fn v3_extract_matches_forward() {
    for seed in ["ab", "abcde", "swbchgpd"] {
        let sequence = generate_sequence_v1(seed.as_bytes(), 4096).unwrap();

        for start in (0_usize..4000).step_by(7) {
            for length in [1_usize, 8, 16, 32, 64] {
                let end = start + length;

                let expected = extract_password(&sequence, start, end).unwrap();

                let actual =
                    reverse::extract_v3(seed.as_bytes(), start as u64, end as u64).unwrap();

                assert_eq!(actual, expected);
            }
        }
    }
}

// ============================================
// V3 - Solveurs complets - 10 tests
// ============================================

#[test]
fn v3_p1_example() {
    assert_eq!(solve_part1_v3(EXAMPLE).unwrap(), "dceacbed");
}

#[test]
fn v3_p1_personal() {
    assert_eq!(solve_part1_v3(PERSONAL).unwrap(), "sdpbwhcbpghcssbw");
}

#[test]
fn v3_p2_example() {
    assert_eq!(solve_part2_v3(EXAMPLE).unwrap(), "edebcaac");
}

#[test]
fn v3_p2_personal() {
    assert_eq!(solve_part2_v3(PERSONAL).unwrap(), "dppcsdpghwbsdpgc");
}

#[test]
fn v3_p1_invalid_input() {
    assert!(solve_part1_v3("").is_err());
}

#[test]
fn v3_p2_invalid_input() {
    assert!(solve_part2_v3("").is_err());
}

#[test]
fn v3_p2_short_seed() {
    let input = make_input("a", 1, 8);

    assert!(solve_part2_v3(&input).is_err());
}

#[test]
fn v3_p2_position_overflow() {
    let input = make_input("abcde", usize::MAX, 1);

    assert!(solve_part2_v3(&input).is_err());
}

#[test]
fn v3_p1_matches_previous_versions() {
    for seed in ["ab", "abcde", "swbchgpd"] {
        for start in [1_usize, 5, 60, 1267, 10_000] {
            for length in [1_usize, 8, 16, 32, 64] {
                let input = make_input(seed, start, length);

                let actual = solve_part1_v3(&input).unwrap();

                assert_eq!(actual, solve_part1_v1(&input).unwrap());

                assert_eq!(actual, solve_part1_v2(&input).unwrap());
            }
        }
    }
}

#[test]
fn v3_p2_matches_previous_versions() {
    for seed in ["ab", "abcde", "swbchgpd"] {
        for start in [1_usize, 5, 60, 1267, 10_000, 1_000_000] {
            for length in [1_usize, 8, 16, 32, 64] {
                let input = make_input(seed, start, length);

                let actual = solve_part2_v3(&input).unwrap();

                assert_eq!(actual, solve_part2_v1(&input).unwrap());

                assert_eq!(actual, solve_part2_v2(&input).unwrap());
            }
        }
    }
}

// ============================================
// V4 - Intervalles simples - 8 tests
// ============================================

#[test]
fn v4_extract_first_character() {
    assert_eq!(reverse::extract_v4(b"abcde", 0, 1).unwrap(), "a");
}

#[test]
fn v4_extract_full_seed() {
    assert_eq!(reverse::extract_v4(b"abcde", 0, 5).unwrap(), "abcde");
}

#[test]
fn v4_extract_partial_seed() {
    assert_eq!(reverse::extract_v4(b"abcde", 1, 4).unwrap(), "bcd");
}

#[test]
fn v4_extract_first_block() {
    assert_eq!(reverse::extract_v4(b"abcde", 5, 6).unwrap(), "a");
}

#[test]
fn v4_extract_second_block() {
    assert_eq!(reverse::extract_v4(b"abcde", 6, 8).unwrap(), "cb");
}

#[test]
fn v4_extract_third_block() {
    assert_eq!(reverse::extract_v4(b"abcde", 8, 11).unwrap(), "edc");
}

#[test]
fn v4_extract_fourth_block() {
    assert_eq!(reverse::extract_v4(b"abcde", 11, 15).unwrap(), "caed");
}

#[test]
fn v4_extract_fifth_block() {
    assert_eq!(reverse::extract_v4(b"abcde", 15, 20).unwrap(), "ebcae");
}

// ============================================
// V4 - Frontieres triangulaires - 6 tests
// ============================================

#[test]
fn v4_extract_cross_seed_boundary() {
    assert_eq!(reverse::extract_v4(b"abcde", 3, 7).unwrap(), "deac");
}

#[test]
fn v4_extract_cross_two_blocks() {
    assert_eq!(reverse::extract_v4(b"abcde", 7, 10).unwrap(), "bed");
}

#[test]
fn v4_extract_cross_multiple_blocks() {
    assert_eq!(reverse::extract_v4(b"abcde", 4, 15).unwrap(), "eacbedccaed");
}

#[test]
fn v4_extract_all_small_boundaries() {
    for step in 1_u64..100 {
        let boundary = reverse::sequence_length(5, step) as u64;

        let start = boundary.saturating_sub(4);
        let end = boundary + 8;

        assert_eq!(
            reverse::extract_v4(b"abcde", start, end,).unwrap(),
            reverse::extract_v3(b"abcde", start, end,).unwrap()
        );
    }
}

#[test]
fn v4_extract_large_boundaries() {
    for step in [
        1_000_u64,
        1_000_000,
        14_142_136,
        100_000_000,
        1_000_000_000,
        6_000_000_000,
    ] {
        let boundary = reverse::sequence_length(8, step) as u64;

        let start = boundary - 64;
        let end = boundary + 64;

        assert_eq!(
            reverse::extract_v4(b"swbchgpd", start, end,).unwrap(),
            reverse::extract_v2(b"swbchgpd", start, end,).unwrap()
        );
    }
}

#[test]
fn v4_extract_nested_boundaries() {
    for seed in ["ab", "abc", "abcde", "swbchgpd"] {
        let sequence = generate_sequence_v1(seed.as_bytes(), 4096).unwrap();

        for start in (0_usize..3800).step_by(13) {
            let end = start + 256;

            let expected = extract_password(&sequence, start, end).unwrap();

            let actual = reverse::extract_v4(seed.as_bytes(), start as u64, end as u64).unwrap();

            assert_eq!(actual, expected);
        }
    }
}

// ============================================
// V4 - Cas limites - 6 tests
// ============================================

#[test]
fn v4_extract_empty_interval() {
    assert!(reverse::extract_v4(b"abcde", 5, 5).is_err());
}

#[test]
fn v4_extract_invalid_interval() {
    assert!(reverse::extract_v4(b"abcde", 10, 5).is_err());
}

#[test]
fn v4_extract_empty_seed() {
    assert!(reverse::extract_v4(b"", 0, 1).is_err());
}

#[test]
fn v4_extract_single_seed() {
    assert_eq!(reverse::extract_v4(b"a", 0, 2).unwrap(), "aa");

    assert!(reverse::extract_v4(b"a", 0, 3).is_err());
}

#[test]
fn v4_extract_invalid_utf8() {
    assert!(reverse::extract_v4(&[255, 255], 0, 1).is_err());
}

#[test]
fn v4_extract_near_u64_max() {
    for length in [1_u64, 16, 64, 256] {
        let start = u64::MAX - length;
        let end = u64::MAX;

        assert_eq!(
            reverse::extract_v4(b"swbchgpd", start, end,).unwrap(),
            reverse::extract_v2(b"swbchgpd", start, end,).unwrap()
        );
    }
}

// ============================================
// V4 - Solveurs complets - 10 tests
// ============================================

#[test]
fn v4_p1_example() {
    assert_eq!(solve_part1_v4(EXAMPLE).unwrap(), "dceacbed");
}

#[test]
fn v4_p1_personal() {
    assert_eq!(solve_part1_v4(PERSONAL).unwrap(), "sdpbwhcbpghcssbw");
}

#[test]
fn v4_p2_example() {
    assert_eq!(solve_part2_v4(EXAMPLE).unwrap(), "edebcaac");
}

#[test]
fn v4_p2_personal() {
    assert_eq!(solve_part2_v4(PERSONAL).unwrap(), "dppcsdpghwbsdpgc");
}

#[test]
fn v4_p1_invalid_input() {
    assert!(solve_part1_v4("").is_err());
}

#[test]
fn v4_p2_invalid_input() {
    assert!(solve_part2_v4("").is_err());
}

#[test]
fn v4_p2_position_overflow() {
    let input = make_input("abcde", usize::MAX, 1);

    assert!(solve_part2_v4(&input).is_err());
}

#[test]
fn v4_p1_matches_previous_versions() {
    for seed in ["ab", "abcde", "swbchgpd", "ABCDE", "aaaaa"] {
        for start in [1_usize, 5, 60, 1267, 10_000] {
            for length in [1_usize, 8, 16, 64, 256] {
                let input = make_input(seed, start, length);

                let actual = solve_part1_v4(&input).unwrap();

                assert_eq!(actual, solve_part1_v1(&input).unwrap());

                assert_eq!(actual, solve_part1_v2(&input).unwrap());

                assert_eq!(actual, solve_part1_v3(&input).unwrap());
            }
        }
    }
}

#[test]
fn v4_p2_matches_previous_versions() {
    for seed in ["ab", "abcde", "swbchgpd"] {
        for start in [1_usize, 60, 1267, 10_000, 1_000_000] {
            for length in [1_usize, 8, 16, 64, 256] {
                let input = make_input(seed, start, length);

                let actual = solve_part2_v4(&input).unwrap();

                assert_eq!(actual, solve_part2_v1(&input).unwrap());

                assert_eq!(actual, solve_part2_v2(&input).unwrap());

                assert_eq!(actual, solve_part2_v3(&input).unwrap());
            }
        }
    }
}

#[test]
fn v4_extract_exhaustive_small_intervals() {
    for seed in ["ab", "abcde", "swbchgpd"] {
        let sequence = generate_sequence_v1(seed.as_bytes(), 128).unwrap();

        // Toutes les combinaisons d'intervalles
        // non vides dans les 128 premiers caracteres.
        for start in 0_usize..128 {
            for end in start + 1..=128 {
                let expected = extract_password(&sequence, start, end).unwrap();

                let actual =
                    reverse::extract_v4(seed.as_bytes(), start as u64, end as u64).unwrap();

                assert_eq!(
                    actual, expected,
                    "Graine {seed}, intervalle [{start}, {end}["
                );
            }
        }
    }
}

// ============================================
// V5 - Parsing emprunte - 10 tests
// ============================================

#[test]
fn v5_parse_example() {
    let parameters = parse_input_v5(EXAMPLE).unwrap();

    assert_eq!(parameters.seed, b"abcde");
    assert_eq!(parameters.start, 60);
    assert_eq!(parameters.length, 8);
}

#[test]
fn v5_parse_personal() {
    let parameters = parse_input_v5(PERSONAL).unwrap();

    assert_eq!(parameters.seed, b"swbchgpd");
    assert_eq!(parameters.start, 1267);
    assert_eq!(parameters.length, 16);
}

#[test]
fn v5_parse_borrowed_seed() {
    let input = make_input("abcde", 60, 8);

    let parameters = parse_input_v5(&input).unwrap();

    let offset = input.find("abcde").unwrap();

    // La graine doit pointer directement
    // vers le texte original.
    assert_eq!(
        parameters.seed.as_ptr(),
        input.as_bytes()[offset..].as_ptr()
    );
}

#[test]
fn v5_parse_whitespace_and_order() {
    let input = "\n Password length : 8\n\
                 Seed : abcde\n\
                 Password start : 60\n";

    let parameters = parse_input_v5(input).unwrap();

    assert_eq!(parameters.seed, b"abcde");
    assert_eq!(parameters.start, 60);
    assert_eq!(parameters.length, 8);
}

#[test]
fn v5_parse_invalid_seed() {
    for seed in ["", "abc123", "abc!", "é", "a b"] {
        let input = make_input(seed, 1, 8);

        assert!(parse_input_v5(&input).is_err());
    }
}

#[test]
fn v5_parse_invalid_position() {
    for value in ["0", "-1", "abc", "18446744073709551616"] {
        let input = format!(
            "Seed: abcde\n\
             Password start: {value}\n\
             Password length: 8"
        );

        assert!(parse_input_v5(&input).is_err());
    }
}

#[test]
fn v5_parse_invalid_length() {
    for value in ["0", "-1", "abc", "18446744073709551616"] {
        let input = format!(
            "Seed: abcde\n\
             Password start: 60\n\
             Password length: {value}"
        );

        assert!(parse_input_v5(&input).is_err());
    }
}

#[test]
fn v5_parse_duplicate_parameters() {
    for duplicate in ["Seed: abcde", "Password start: 60", "Password length: 8"] {
        let input = format!("{EXAMPLE}\n{duplicate}");

        assert!(parse_input_v5(&input).is_err());
    }
}

#[test]
fn v5_parse_missing_parameters() {
    for input in [
        "",
        "Seed: abcde",
        "Seed: abcde\nPassword start: 60",
        "Seed: abcde\nPassword length: 8",
        "Password start: 60\nPassword length: 8",
    ] {
        assert!(parse_input_v5(input).is_err());
    }
}

#[test]
fn v5_parse_unknown_or_malformed_line() {
    for extra in ["Unknown: 42", "Invalid line"] {
        let input = format!("{EXAMPLE}\n{extra}");

        assert!(parse_input_v5(&input).is_err());
    }
}

// ============================================
// V5 - Calculs et resolution - 10 tests
// ============================================

#[test]
fn v5_step_inside_seed() {
    assert_eq!(reverse::find_step_v5(5, 0), 0);
    assert_eq!(reverse::find_step_v5(5, 4), 0);
}

#[test]
fn v5_step_matches_v2() {
    for seed_length in [2_u64, 5, 8, 32] {
        for index in 0..10_000 {
            assert_eq!(
                reverse::find_step_v5(seed_length, index),
                reverse::find_step_v2(seed_length, index)
            );
        }
    }
}

#[test]
fn v5_step_discriminant_boundary() {
    let limit = (u64::MAX - 1) / 8;

    for seed_length in [2_u64, 5, 8, 32] {
        for q in limit - 16..=limit + 16 {
            let index = q + seed_length;

            assert_eq!(
                reverse::find_step_v5(seed_length, index),
                reverse::find_step_v2(seed_length, index)
            );
        }
    }
}

#[test]
fn v5_step_u64_max() {
    for seed_length in [2_u64, 5, 8, 32] {
        assert_eq!(
            reverse::find_step_v5(seed_length, u64::MAX),
            reverse::find_step_v2(seed_length, u64::MAX)
        );
    }
}

#[test]
fn v5_extract_cross_seed_boundary() {
    assert_eq!(reverse::extract_v5(b"abcde", 3, 7).unwrap(), "deac");
}

#[test]
fn v5_extract_invalid_parameters() {
    assert!(reverse::extract_v5(b"", 0, 1).is_err());
    assert!(reverse::extract_v5(b"a", 0, 3).is_err());
    assert!(reverse::extract_v5(b"abcde", 5, 5).is_err());
    assert!(reverse::extract_v5(b"abcde", 10, 5).is_err());
    assert!(reverse::extract_v5(&[255, 255], 0, 1).is_err());

    assert_eq!(reverse::extract_v5(b"a", 0, 2).unwrap(), "aa");
}

#[test]
fn v5_extract_large_triangular_boundaries() {
    for step in [
        1_000_u64,
        1_000_000,
        14_142_136,
        1_000_000_000,
        u64::from(u32::MAX),
        u64::from(u32::MAX) + 1,
        6_000_000_000,
    ] {
        let boundary = reverse::sequence_length(8, step) as u64;

        let start = boundary - 64;
        let end = boundary + 64;

        assert_eq!(
            reverse::extract_v5(b"swbchgpd", start, end,).unwrap(),
            reverse::extract_v4(b"swbchgpd", start, end,).unwrap()
        );
    }
}

#[test]
fn v5_extract_near_u64_max() {
    for length in [1_u64, 8, 16, 64, 256, 1024] {
        let start = u64::MAX - length;
        let end = u64::MAX;

        assert_eq!(
            reverse::extract_v5(b"swbchgpd", start, end,).unwrap(),
            reverse::extract_v2(b"swbchgpd", start, end,).unwrap()
        );
    }
}

#[test]
fn v5_extract_repeated_letters() {
    assert_eq!(
        reverse::extract_v5(b"aaaaa", 100_000_000_000_000, 100_000_000_001_024,).unwrap(),
        "a".repeat(1024)
    );
}

#[test]
fn v5_extract_exhaustive_small_intervals() {
    for seed in ["ab", "abcde", "swbchgpd"] {
        let sequence = generate_sequence_v1(seed.as_bytes(), 128).unwrap();

        for start in 0_usize..128 {
            for end in start + 1..=128 {
                let expected = extract_password(&sequence, start, end).unwrap();

                let actual =
                    reverse::extract_v5(seed.as_bytes(), start as u64, end as u64).unwrap();

                assert_eq!(
                    actual, expected,
                    "Graine {seed}, intervalle [{start}, {end}["
                );
            }
        }
    }
}

// ============================================
// V5 - Solveurs complets - 10 tests
// ============================================

#[test]
fn v5_p1_example() {
    assert_eq!(solve_part1_v5(EXAMPLE).unwrap(), "dceacbed");
}

#[test]
fn v5_p1_personal() {
    assert_eq!(solve_part1_v5(PERSONAL).unwrap(), "sdpbwhcbpghcssbw");
}

#[test]
fn v5_p2_example() {
    assert_eq!(solve_part2_v5(EXAMPLE).unwrap(), "edebcaac");
}

#[test]
fn v5_p2_personal() {
    assert_eq!(solve_part2_v5(PERSONAL).unwrap(), "dppcsdpghwbsdpgc");
}

#[test]
fn v5_p1_invalid_input() {
    assert!(solve_part1_v5("").is_err());
}

#[test]
fn v5_p2_invalid_input() {
    assert!(solve_part2_v5("").is_err());
}

#[test]
fn v5_p1_position_overflow() {
    let input = format!(
        "Seed: abcde\n\
         Password start: {}\n\
         Password length: 2",
        u64::MAX
    );

    assert!(solve_part1_v5(&input).is_err());
}

#[test]
fn v5_p2_position_overflow() {
    let input = format!(
        "Seed: abcde\n\
         Password start: {}\n\
         Password length: 1",
        u64::MAX
    );

    assert!(solve_part2_v5(&input).is_err());
}

#[test]
fn v5_p1_matches_all_versions() {
    for seed in ["ab", "abcde", "swbchgpd", "ABCDE", "aaaaa"] {
        for start in [1_usize, 5, 60, 1267, 10_000] {
            for length in [1_usize, 8, 16, 64, 256] {
                let input = make_input(seed, start, length);

                let actual = solve_part1_v5(&input).unwrap();

                assert_eq!(actual, solve_part1_v1(&input).unwrap());

                assert_eq!(actual, solve_part1_v2(&input).unwrap());

                assert_eq!(actual, solve_part1_v3(&input).unwrap());

                assert_eq!(actual, solve_part1_v4(&input).unwrap());
            }
        }
    }
}

#[test]
fn v5_p2_matches_all_versions() {
    for seed in ["ab", "abcde", "swbchgpd"] {
        for start in [1_usize, 60, 1267, 10_000, 1_000_000] {
            for length in [1_usize, 8, 16, 64, 256] {
                let input = make_input(seed, start, length);

                let actual = solve_part2_v5(&input).unwrap();

                assert_eq!(actual, solve_part2_v1(&input).unwrap());

                assert_eq!(actual, solve_part2_v2(&input).unwrap());

                assert_eq!(actual, solve_part2_v3(&input).unwrap());

                assert_eq!(actual, solve_part2_v4(&input).unwrap());
            }
        }
    }
}

// ============================================
// Benchmark comparatif final - Jour 08
// ============================================

type BenchmarkSolverV8 = fn(&str) -> Result<String, String>;

const BENCHMARK_V8_WARMUPS: usize = 100;
const BENCHMARK_V8_RUNS: usize = 1_000;
const BENCHMARK_V8_CAMPAIGNS: usize = 3;

#[derive(Debug, Clone, Copy)]
struct BenchmarkStatsV8 {
    minimum: f64,
    maximum: f64,
    mean: f64,
    median: f64,
}

fn benchmark_median_v8(values: &mut [f64]) -> f64 {
    assert!(!values.is_empty());

    values.sort_unstable_by(f64::total_cmp);

    let middle = values.len() / 2;

    if values.len().is_multiple_of(2) {
        (values[middle - 1] + values[middle]) / 2.0
    } else {
        values[middle]
    }
}

// Mesure le solveur complet, parsing et creation
// de la String inclus.
//
// Les assertions et la liberation du resultat
// restent en dehors de la zone chronometree.
fn benchmark_solver_v8(solver: BenchmarkSolverV8, input: &str, expected: &str) -> BenchmarkStatsV8 {
    use std::hint::black_box;
    use std::time::Instant;

    // Validation initiale.
    assert_eq!(solver(input).unwrap(), expected);

    // Echauffement du solveur.
    for _ in 0..BENCHMARK_V8_WARMUPS {
        let result = black_box(solver(black_box(input))).unwrap();

        assert_eq!(result, expected);
    }

    let mut samples = Vec::with_capacity(BENCHMARK_V8_RUNS);

    for _ in 0..BENCHMARK_V8_RUNS {
        let start = Instant::now();

        let result = black_box(solver(black_box(input)));

        let elapsed = start.elapsed();

        // Validation hors chronometrage.
        assert_eq!(result.unwrap(), expected);

        samples.push(elapsed.as_secs_f64() * 1_000_000_000.0);
    }

    let mean = samples.iter().sum::<f64>() / samples.len() as f64;

    let median = benchmark_median_v8(&mut samples);

    BenchmarkStatsV8 {
        minimum: samples[0],
        maximum: samples[samples.len() - 1],
        mean,
        median,
    }
}

#[test]
#[ignore = "Benchmark comparatif optionnel en mode release"]
fn benchmark_compare_versions_day08() {
    let solvers: [[BenchmarkSolverV8; 5]; 2] = [
        [
            solve_part1_v1,
            solve_part1_v2,
            solve_part1_v3,
            solve_part1_v4,
            solve_part1_v5,
        ],
        [
            solve_part2_v1,
            solve_part2_v2,
            solve_part2_v3,
            solve_part2_v4,
            solve_part2_v5,
        ],
    ];

    let expected = ["sdpbwhcbpghcssbw", "dppcsdpghwbsdpgc"];

    // Permet de modifier la rotation initiale
    // entre les deux series independantes.
    let series = std::env::var("AOC_BENCH_SERIES")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(1);

    assert!(
        (1..=2).contains(&series),
        "AOC_BENCH_SERIES doit valoir 1 ou 2."
    );

    let mut medians = [[[0.0_f64; 5]; 2]; BENCHMARK_V8_CAMPAIGNS];

    println!();
    println!("============================================");
    println!(" JOUR 08 - WORD PASS - BENCHMARK COMPARATIF");
    println!("============================================");
    println!("Serie        : {series}/2");
    println!("Versions     : V1 a V5");
    println!("Campagnes    : {BENCHMARK_V8_CAMPAIGNS}");
    println!("Echauffements: {BENCHMARK_V8_WARMUPS}");
    println!("Mesures      : {BENCHMARK_V8_RUNS}");
    println!("Unite        : nanosecondes");
    println!("Parsing      : inclus");
    println!("Resultat     : inclus");
    println!("Lecture      : exclue");
    println!();

    for (campaign, campaign_medians) in medians.iter_mut().enumerate() {
        println!(
            "=== CAMPAGNE {}/{} ===",
            campaign + 1,
            BENCHMARK_V8_CAMPAIGNS
        );

        // Rotation globale des versions.
        // Serie 1 : rotations 0, 1, 2.
        // Serie 2 : rotations 3, 4, 0.
        let rotation = ((series - 1) * BENCHMARK_V8_CAMPAIGNS + campaign) % 5;

        // Alternance de l'ordre des parties.
        let first_part = (campaign + series - 1) % 2;

        for part_offset in 0..2 {
            let part = (first_part + part_offset) % 2;

            println!();
            println!("Partie {}", part + 1);

            println!(
                "{:<8} {:>12} {:>12} {:>12} {:>12}",
                "Version", "Min (ns)", "Max (ns)", "Moy (ns)", "Med (ns)"
            );

            for offset in 0..5 {
                let version = (rotation + offset) % 5;

                let stats = benchmark_solver_v8(solvers[part][version], PERSONAL, expected[part]);

                campaign_medians[part][version] = stats.median;

                println!(
                    "V{:<7} {:>12.3} {:>12.3} \
                     {:>12.3} {:>12.3}",
                    version + 1,
                    stats.minimum,
                    stats.maximum,
                    stats.mean,
                    stats.median
                );
            }
        }

        println!();
    }

    // Mediane des trois medianes de campagne.
    let mut consolidated = [[0.0_f64; 5]; 2];

    for part in 0..2 {
        for version in 0..5 {
            let mut values = medians.map(|campaign| campaign[part][version]);
            consolidated[part][version] = benchmark_median_v8(&mut values);
        }
    }

    let baseline_total = consolidated[0][0] + consolidated[1][0];

    println!("============================================");
    println!(" SYNTHESE DE LA SERIE {series}");
    println!("============================================");
    println!();

    println!(
        "{:<8} {:>12} {:>12} {:>12} {:>12}",
        "Version", "P1 (ns)", "P2 (ns)", "Total (ns)", "Gain (%)"
    );

    for version in 0..5 {
        let part1 = consolidated[0][version];
        let part2 = consolidated[1][version];

        let total = part1 + part2;

        let gain = (1.0 - total / baseline_total) * 100.0;

        println!(
            "V{:<7} {:>12.3} {:>12.3} \
             {:>12.3} {:>11.2}%",
            version + 1,
            part1,
            part2,
            total,
            gain
        );
    }

    println!();
    println!("=== CLASSEMENT PAR PARTIE ===");

    for (part, values) in consolidated.iter().enumerate() {
        let mut ranking = [0_usize, 1, 2, 3, 4];

        ranking.sort_unstable_by(|&left, &right| values[left].total_cmp(&values[right]));

        println!();
        println!("Partie {}", part + 1);

        for (rank, &version) in ranking.iter().enumerate() {
            let time = values[version];

            let gain = (1.0 - time / values[0]) * 100.0;

            let speedup = values[0] / time;

            println!(
                "{}. V{} : {:.3} ns | \
                 gain {:+.2}% | x{:.2}",
                rank + 1,
                version + 1,
                time,
                gain,
                speedup
            );
        }
    }

    println!();
    println!("=== VOLUME EXPERIMENTAL ===");
    println!(
        "Echauffements : {}",
        5 * 2 * BENCHMARK_V8_CAMPAIGNS * BENCHMARK_V8_WARMUPS
    );
    println!(
        "Mesures       : {}",
        5 * 2 * BENCHMARK_V8_CAMPAIGNS * BENCHMARK_V8_RUNS
    );
}
