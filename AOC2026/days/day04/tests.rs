use super::*;

// ============================================
// Exemples officiels
// ============================================

#[test]
fn official_barcode_1() {
    assert_eq!(minimum_instructions_v1("rgbrgbrgbr"), Ok(3));
}

#[test]
fn official_barcode_2() {
    assert_eq!(minimum_instructions_v1("?rv"), Ok(2));
}

#[test]
fn official_barcode_3() {
    assert_eq!(minimum_instructions_v1("o??v???y"), Ok(5));
}

#[test]
fn official_barcode_4() {
    assert_eq!(minimum_instructions_v1("??bg?v??"), Ok(4));
}

#[test]
fn official_barcode_5() {
    assert_eq!(minimum_instructions_v1("??b?????"), Ok(1));
}

#[test]
fn official_barcode_6() {
    assert_eq!(minimum_instructions_v1("???"), Ok(1));
}

#[test]
fn official_example() {
    let input = include_str!("example.txt");

    assert_eq!(total_instructions_v1(input), Ok(16));
    assert_eq!(part1(input), Ok("16".to_string()));
}

// ============================================
// Cas limites
// ============================================

#[test]
fn single_known_color() {
    assert_eq!(minimum_instructions_v1("r"), Ok(1));
}

#[test]
fn single_unknown_color() {
    assert_eq!(minimum_instructions_v1("?"), Ok(1));
}

#[test]
fn identical_colors() {
    assert_eq!(minimum_instructions_v1("rrrrrrrr"), Ok(1));
}

#[test]
fn all_unknown_colors() {
    assert_eq!(minimum_instructions_v1("????????"), Ok(1));
}

#[test]
fn different_colors() {
    assert_eq!(minimum_instructions_v1("roygbv"), Ok(6));
}

#[test]
fn alternating_colors() {
    assert_eq!(minimum_instructions_v1("rbrbrbrb"), Ok(2));
}

#[test]
fn truncated_period() {
    assert_eq!(minimum_instructions_v1("rgbrg"), Ok(3));
}

#[test]
fn unknown_between_conflicting_colors() {
    assert_eq!(minimum_instructions_v1("r?b"), Ok(3));
}

#[test]
fn unknown_between_identical_colors() {
    assert_eq!(minimum_instructions_v1("r?r"), Ok(1));
}

#[test]
fn unknown_at_start() {
    assert_eq!(minimum_instructions_v1("??r"), Ok(1));
}

#[test]
fn unknown_at_end() {
    assert_eq!(minimum_instructions_v1("r??"), Ok(1));
}

#[test]
fn non_divisible_period() {
    assert_eq!(minimum_instructions_v1("rbr"), Ok(2));
}

#[test]
fn barcode_longer_than_personal_input() {
    assert_eq!(minimum_instructions_v1("roygbvroygbvroygbv"), Ok(6));
}

// ============================================
// Validation des périodes
// ============================================

#[test]
fn valid_period() {
    assert!(is_period_valid_v1(b"rgbrgbrgbr", 3));
}

#[test]
fn invalid_period() {
    assert!(!is_period_valid_v1(b"rgbrgbrgbr", 2));
}

#[test]
fn unknown_does_not_remove_constraint() {
    assert!(!is_period_valid_v1(b"r?b", 1));
}

#[test]
fn full_length_period_is_valid() {
    assert!(is_period_valid_v1(b"roygbv", 6));
}

// ============================================
// Validation des données
// ============================================

#[test]
fn empty_barcode() {
    assert!(minimum_instructions_v1("").is_err());
}

#[test]
fn invalid_character() {
    assert!(minimum_instructions_v1("rxb").is_err());
}

#[test]
fn uppercase_character() {
    assert!(minimum_instructions_v1("RGB").is_err());
}

#[test]
fn non_ascii_character() {
    assert!(minimum_instructions_v1("réb").is_err());
}

#[test]
fn internal_space() {
    assert!(minimum_instructions_v1("r b").is_err());
}

#[test]
fn invalid_input_line() {
    let result = total_instructions_v1("rgb\nrx");

    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Ligne 2"));
}

// ============================================
// Traitement global
// ============================================

#[test]
fn empty_input() {
    assert_eq!(total_instructions_v1(""), Ok(0));
}

#[test]
fn multiple_barcodes() {
    assert_eq!(total_instructions_v1("rr\nrb\nrgb"), Ok(6));
}

#[test]
fn blank_lines() {
    assert_eq!(total_instructions_v1("rr\n\nrb\n"), Ok(3));
}

#[test]
fn windows_line_endings() {
    assert_eq!(total_instructions_v1("rr\r\nrb\r\n"), Ok(3));
}

#[test]
fn surrounding_whitespace() {
    assert_eq!(total_instructions_v1("  rr  \n rb "), Ok(3));
}

// ============================================
// Données personnelles
// ============================================

#[test]
fn personal_input_part1() {
    let input = include_str!("input.txt");

    assert_eq!(total_instructions_v1(input), Ok(8027));
    assert_eq!(part1(input), Ok("8027".to_string()));
}

// ============================================
// Partie 2 - Exemple officiel
// ============================================

#[test]
fn part2_official_example() {
    let input = include_str!("example_part2.txt");

    assert_eq!(giant_barcode_v1(input), Ok(16));
    assert_eq!(part2(input), Ok("16".to_string()));
}

#[test]
fn part2_official_barcode_length() {
    let input = include_str!("example_part2.txt");

    assert_eq!(concatenate_barcodes(input).len(), 70);
}

#[test]
fn part2_official_concatenation() {
    let input = include_str!("example_part2.txt");

    assert_eq!(
        concatenate_barcodes(input),
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
    );
}

#[test]
fn part2_official_instruction_sequence() {
    let barcode = concatenate_barcodes(include_str!("example_part2.txt"));

    let instructions = b"rrovbrgogryybvro";

    for (position, color) in barcode.bytes().enumerate() {
        assert!(color == b'?' || color == instructions[position % instructions.len()]);
    }
}

// ============================================
// Partie 2 - Concaténation
// ============================================

#[test]
fn part2_concatenate_multiple_lines() {
    assert_eq!(concatenate_barcodes("rgb\nrgb\nrgb"), "rgbrgbrgb");
}

#[test]
fn part2_concatenate_blank_lines() {
    assert_eq!(concatenate_barcodes("rgb\n\nrgb\n"), "rgbrgb");
}

#[test]
fn part2_concatenate_windows_line_endings() {
    assert_eq!(concatenate_barcodes("rgb\r\nrgb\r\n"), "rgbrgb");
}

#[test]
fn part2_concatenate_surrounding_whitespace() {
    assert_eq!(concatenate_barcodes("  rgb  \n rgb "), "rgbrgb");
}

#[test]
fn part2_personal_barcode_length() {
    let input = include_str!("input.txt");

    assert_eq!(concatenate_barcodes(input).len(), 20000);
}

// ============================================
// Partie 2 - Recherche de période
// ============================================

#[test]
fn part2_single_color() {
    assert_eq!(giant_barcode_v1("r"), Ok(1));
}

#[test]
fn part2_all_unknown() {
    assert_eq!(giant_barcode_v1("???\n????"), Ok(1));
}

#[test]
fn part2_repeated_colors() {
    assert_eq!(giant_barcode_v1("rrr\nrrr"), Ok(1));
}

#[test]
fn part2_alternating_colors() {
    assert_eq!(giant_barcode_v1("rb\nrb\nrb"), Ok(2));
}

#[test]
fn part2_period_crosses_line_boundaries() {
    assert_eq!(giant_barcode_v1("rg\nbrgb\nrg"), Ok(3));
}

#[test]
fn part2_unknown_crosses_line_boundaries() {
    assert_eq!(giant_barcode_v1("r?\nb"), Ok(3));
}

#[test]
fn part2_truncated_period() {
    assert_eq!(giant_barcode_v1("rgb\nrg"), Ok(3));
}

#[test]
fn part2_all_different_colors() {
    assert_eq!(giant_barcode_v1("roy\ngbv"), Ok(6));
}

#[test]
fn part2_independent_of_line_breaks() {
    let expected = giant_barcode_v1("rgbrgbrgb");

    assert_eq!(giant_barcode_v1("rgb\nrgb\nrgb"), expected);
    assert_eq!(giant_barcode_v1("r\ngbr\ngbrgb"), expected);
    assert_eq!(giant_barcode_v1("rgbrgb\nrgb"), expected);
}

#[test]
fn part2_large_repeated_barcode() {
    let barcode = "roygbv".repeat(3000);

    assert_eq!(giant_barcode_v1(&barcode), Ok(6));
}

#[test]
fn part2_large_unknown_barcode() {
    let barcode = "?".repeat(20000);

    assert_eq!(giant_barcode_v1(&barcode), Ok(1));
}

#[test]
fn part2_conflicting_distance() {
    assert_eq!(giant_barcode_v1("r????\n???b"), Ok(3));
}

// ============================================
// Partie 2 - Validation
// ============================================

#[test]
fn part2_reject_empty_input() {
    assert!(giant_barcode_v1("").is_err());
}

#[test]
fn part2_reject_blank_input() {
    assert!(giant_barcode_v1("\n\n").is_err());
}

#[test]
fn part2_reject_invalid_character() {
    assert!(giant_barcode_v1("rgb\nrx").is_err());
}

#[test]
fn part2_reject_non_ascii_character() {
    assert!(giant_barcode_v1("rgb\né").is_err());
}

#[test]
fn part2_reject_internal_whitespace() {
    assert!(giant_barcode_v1("rgb\nr b").is_err());
}

#[test]
fn part2_reject_uppercase_character() {
    assert!(giant_barcode_v1("rgb\nRGB").is_err());
}

#[test]
fn personal_input_part2() {
    let input = include_str!("input.txt");

    assert_eq!(giant_barcode_v1(input), Ok(1696));
    assert_eq!(part2(input), Ok("1696".to_string()));
}

// ============================================
// V2 - Marqueurs de génération
// ============================================

#[test]
fn v2_extract_known_colors() {
    assert_eq!(
        known_colors_v2("?r??b?v?"),
        Ok(vec![(1, b'r'), (4, b'b'), (6, b'v')])
    );
}

#[test]
fn v2_extract_unknown_colors() {
    assert_eq!(known_colors_v2("????"), Ok(vec![]));
}

#[test]
fn v2_reject_empty_barcode() {
    assert!(known_colors_v2("").is_err());
}

#[test]
fn v2_reject_invalid_character() {
    assert!(known_colors_v2("r?x").is_err());
}

#[test]
fn v2_official_barcodes() {
    for (barcode, expected) in [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ] {
        assert_eq!(minimum_instructions_v2(barcode), Ok(expected));
    }
}

#[test]
fn v2_official_part1() {
    assert_eq!(total_instructions_v2(include_str!("example.txt")), Ok(16));
}

#[test]
fn v2_official_part2() {
    assert_eq!(giant_barcode_v2(include_str!("example_part2.txt")), Ok(16));
}

#[test]
fn v2_personal_part1() {
    assert_eq!(total_instructions_v2(include_str!("input.txt")), Ok(8027));
}

#[test]
fn v2_personal_part2() {
    assert_eq!(giant_barcode_v2(include_str!("input.txt")), Ok(1696));
}

#[test]
fn v2_generation_isolation() {
    assert_eq!(minimum_instructions_v2("?rv"), Ok(2));
    assert_eq!(minimum_instructions_v2("r?b"), Ok(3));
    assert_eq!(minimum_instructions_v2("r???b"), Ok(3));
}

#[test]
fn v2_large_repeated_barcode() {
    let barcode = "roygbv".repeat(3000);

    assert_eq!(minimum_instructions_v2(&barcode), Ok(6));
}

#[test]
fn v2_large_unknown_barcode() {
    let barcode = "?".repeat(20000);

    assert_eq!(minimum_instructions_v2(&barcode), Ok(1));
}

#[test]
fn v2_validation_before_fast_path() {
    assert!(minimum_instructions_v2("?x?").is_err());
    assert!(minimum_instructions_v2("r?x").is_err());
}

#[test]
fn v2_exhaustive_comparison() {
    let alphabet = b"roygbv?";

    // Toutes les chaînes possibles de longueur 1 à 6.
    for length in 1..=6_usize {
        let combinations = alphabet.len().pow(length as u32);

        for mut number in 0..combinations {
            let mut bytes = vec![b'?'; length];

            for byte in &mut bytes {
                *byte = alphabet[number % alphabet.len()];
                number /= alphabet.len();
            }

            let barcode = String::from_utf8(bytes).unwrap();

            assert_eq!(
                minimum_instructions_v1(&barcode),
                minimum_instructions_v2(&barcode),
                "Code-barres : {barcode}"
            );
        }
    }
}

// ============================================
// V3 - Distances incompatibles
// ============================================

#[test]
fn v3_single_incompatible_distance() {
    let barcode = "r?????b";
    let known = known_colors_v2(barcode).unwrap();

    let distances = incompatible_distances_v3(barcode.len(), &known);

    assert_eq!(
        distances,
        vec![false, false, false, false, false, false, true]
    );
}

#[test]
fn v3_multiple_incompatible_distances() {
    let barcode = "r?b??v";
    let known = known_colors_v2(barcode).unwrap();

    let distances = incompatible_distances_v3(barcode.len(), &known);

    assert_eq!(distances, vec![false, false, true, true, false, true]);
}

#[test]
fn v3_identical_colors_are_compatible() {
    let barcode = "r?r?r";
    let known = known_colors_v2(barcode).unwrap();

    let distances = incompatible_distances_v3(barcode.len(), &known);

    assert!(distances.iter().all(|&value| !value));
}

#[test]
fn v3_duplicate_distances() {
    let barcode = "rbrb";
    let known = known_colors_v2(barcode).unwrap();

    let distances = incompatible_distances_v3(barcode.len(), &known);

    assert_eq!(distances, vec![false, true, false, true]);
}

#[test]
fn v3_forbidden_divisors() {
    assert_eq!(minimum_instructions_v3("r?????b"), Ok(4));

    assert_eq!(minimum_instructions_v3("r?b??v"), Ok(4));
}

#[test]
fn v3_period_does_not_need_to_divide_length() {
    assert_eq!(minimum_instructions_v3("rgbrgbrgbr"), Ok(3));
}

#[test]
fn v3_official_barcodes() {
    for (barcode, expected) in [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ] {
        assert_eq!(minimum_instructions_v3(barcode), Ok(expected));
    }
}

#[test]
fn v3_official_part1() {
    assert_eq!(total_instructions_v3(include_str!("example.txt")), Ok(16));
}

#[test]
fn v3_official_part2() {
    assert_eq!(giant_barcode_v3(include_str!("example_part2.txt")), Ok(16));
}

#[test]
fn v3_personal_part1() {
    assert_eq!(total_instructions_v3(include_str!("input.txt")), Ok(8027));
}

#[test]
fn v3_personal_part2() {
    assert_eq!(giant_barcode_v3(include_str!("input.txt")), Ok(1696));
}

#[test]
fn v3_large_identical_barcode() {
    let barcode = "r".repeat(20000);

    assert_eq!(minimum_instructions_v3(&barcode), Ok(1));
}

#[test]
fn v3_large_unknown_barcode() {
    let barcode = "?".repeat(20000);

    assert_eq!(minimum_instructions_v3(&barcode), Ok(1));
}

#[test]
fn v3_reject_invalid_barcodes() {
    for barcode in ["", "r?x", "RGB", "r b", "é"] {
        assert!(
            minimum_instructions_v3(barcode).is_err(),
            "Code-barres : {barcode}"
        );
    }
}

#[test]
fn v3_exhaustive_comparison() {
    let alphabet = b"roygbv?";

    for length in 1..=6_usize {
        let combinations = alphabet.len().pow(length as u32);

        for mut number in 0..combinations {
            let mut bytes = vec![b'?'; length];

            for byte in &mut bytes {
                *byte = alphabet[number % alphabet.len()];
                number /= alphabet.len();
            }

            let barcode = String::from_utf8(bytes).unwrap();

            let expected = minimum_instructions_v1(&barcode);

            assert_eq!(
                minimum_instructions_v2(&barcode),
                expected,
                "V2 - Code-barres : {barcode}"
            );

            assert_eq!(
                minimum_instructions_v3(&barcode),
                expected,
                "V3 - Code-barres : {barcode}"
            );
        }
    }
}

// ============================================
// V4 - Masques binaires
// ============================================

#[test]
fn v4_parse_dimensions() {
    let bits = BarcodeBits::parse(&"?".repeat(129)).unwrap();

    assert_eq!(bits.length, 129);
    assert_eq!(bits.known.len(), 3);

    for plane in &bits.planes {
        assert_eq!(plane.len(), 3);
    }
}

#[test]
fn v4_parse_known_mask() {
    let bits = BarcodeBits::parse("r?b").unwrap();

    assert_eq!(bits.known[0], 0b101);
}

#[test]
fn v4_parse_color_planes() {
    let bits = BarcodeBits::parse("roygbv").unwrap();

    assert_eq!(bits.known[0], 0b111111);
    assert_eq!(bits.planes[0][0], 0b101010);
    assert_eq!(bits.planes[1][0], 0b001100);
    assert_eq!(bits.planes[2][0], 0b110000);
}

#[test]
fn v4_shift_without_offset() {
    let words = [42_u64, 84_u64];

    assert_eq!(BarcodeBits::shifted_word(&words, 0, 0), 42);
}

#[test]
fn v4_shift_across_words() {
    let words = [0_u64, 1_u64];

    assert_eq!(BarcodeBits::shifted_word(&words, 0, 1), 1_u64 << 63);
}

#[test]
fn v4_conflicting_colors() {
    let bits = BarcodeBits::parse("r?b").unwrap();

    assert!(!bits.has_conflict(1));
    assert!(bits.has_conflict(2));
}

#[test]
fn v4_identical_colors() {
    let bits = BarcodeBits::parse("r?r").unwrap();

    assert!(!bits.has_conflict(1));
    assert!(!bits.has_conflict(2));
}

#[test]
fn v4_unknown_colors() {
    let bits = BarcodeBits::parse("????").unwrap();

    for distance in 0..=4 {
        assert!(!bits.has_conflict(distance));
    }
}

#[test]
fn v4_word_boundaries() {
    for distance in [1, 63, 64, 65, 127, 128, 129, 191, 192, 193] {
        let mut bytes = vec![b'?'; distance + 1];

        bytes[0] = b'r';
        bytes[distance] = b'b';

        let barcode = String::from_utf8(bytes).unwrap();
        let bits = BarcodeBits::parse(&barcode).unwrap();

        for offset in 1..=distance {
            assert_eq!(
                bits.has_conflict(offset),
                offset == distance,
                "Distance : {distance}, offset : {offset}"
            );
        }
    }
}

#[test]
fn v4_conflict_crossing_word_boundary() {
    let mut bytes = vec![b'?'; 130];

    bytes[63] = b'r';
    bytes[64] = b'b';

    let barcode = String::from_utf8(bytes).unwrap();
    let bits = BarcodeBits::parse(&barcode).unwrap();

    assert!(bits.has_conflict(1));
    assert!(!bits.has_conflict(2));
}

#[test]
fn v4_official_barcodes() {
    for (barcode, expected) in [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ] {
        assert_eq!(minimum_instructions_v4(barcode), Ok(expected));
    }
}

#[test]
fn v4_official_part1() {
    assert_eq!(total_instructions_v4(include_str!("example.txt")), Ok(16));
}

#[test]
fn v4_official_part2() {
    assert_eq!(giant_barcode_v4(include_str!("example_part2.txt")), Ok(16));
}

#[test]
fn v4_personal_part1() {
    assert_eq!(total_instructions_v4(include_str!("input.txt")), Ok(8027));
}

#[test]
fn v4_personal_part2() {
    assert_eq!(giant_barcode_v4(include_str!("input.txt")), Ok(1696));
}

#[test]
fn v4_large_repeated_barcode() {
    let barcode = "roygbv".repeat(3000);

    assert_eq!(minimum_instructions_v4(&barcode), Ok(6));
}

#[test]
fn v4_large_unknown_barcode() {
    let barcode = "?".repeat(20000);

    assert_eq!(minimum_instructions_v4(&barcode), Ok(1));
}

#[test]
fn v4_reject_invalid_barcodes() {
    for barcode in ["", "r?x", "RGB", "r b", "é"] {
        assert!(
            minimum_instructions_v4(barcode).is_err(),
            "Code-barres : {barcode}"
        );
    }
}

#[test]
fn v4_compare_distances() {
    for length in [1, 2, 8, 63, 64, 65, 127, 128, 129, 257] {
        let alphabet = b"roygbv?";
        let mut state = 42_u64;
        let mut bytes = Vec::new();

        for _ in 0..length {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);

            let index = ((state >> 32) as usize) % alphabet.len();

            bytes.push(alphabet[index]);
        }

        let barcode = String::from_utf8(bytes).unwrap();

        let known = known_colors_v2(&barcode).unwrap();

        let expected = incompatible_distances_v3(barcode.len(), &known);

        let bits = BarcodeBits::parse(&barcode).unwrap();

        for (distance, &conflict) in expected.iter().enumerate() {
            assert_eq!(
                bits.has_conflict(distance),
                conflict,
                "Longueur : {length}, distance : {distance}"
            );
        }
    }
}

#[test]
fn v4_exhaustive_comparison() {
    let alphabet = b"roygbv?";

    for length in 1..=6_usize {
        let combinations = alphabet.len().pow(length as u32);

        for mut number in 0..combinations {
            let mut bytes = vec![b'?'; length];

            for byte in &mut bytes {
                *byte = alphabet[number % alphabet.len()];
                number /= alphabet.len();
            }

            let barcode = String::from_utf8(bytes).unwrap();

            let expected = minimum_instructions_v1(&barcode);

            assert_eq!(
                minimum_instructions_v2(&barcode),
                expected,
                "V2 - Code-barres : {barcode}"
            );

            assert_eq!(
                minimum_instructions_v3(&barcode),
                expected,
                "V3 - Code-barres : {barcode}"
            );

            assert_eq!(
                minimum_instructions_v4(&barcode),
                expected,
                "V4 - Code-barres : {barcode}"
            );
        }
    }
}

// ============================================
// V5 - Approche hybride spécialisée
// ============================================

#[test]
fn v5_divisor_masks() {
    assert_eq!(DIVISOR_MASKS_V5[0], 0);
    assert_eq!(DIVISOR_MASKS_V5[1], 0b00000001);
    assert_eq!(DIVISOR_MASKS_V5[2], 0b00000011);
    assert_eq!(DIVISOR_MASKS_V5[3], 0b00000101);
    assert_eq!(DIVISOR_MASKS_V5[4], 0b00001011);
    assert_eq!(DIVISOR_MASKS_V5[5], 0b00010001);
    assert_eq!(DIVISOR_MASKS_V5[6], 0b00100111);
    assert_eq!(DIVISOR_MASKS_V5[7], 0b01000001);
    assert_eq!(DIVISOR_MASKS_V5[8], 0b10001011);
}

#[test]
fn v5_all_divisor_masks() {
    for (distance, &mask) in DIVISOR_MASKS_V5.iter().enumerate().skip(1) {
        for period in 1..=64 {
            let forbidden = mask & (1_u64 << (period - 1)) != 0;

            assert_eq!(
                forbidden,
                distance % period == 0,
                "Distance : {distance}, période : {period}"
            );
        }
    }
}

#[test]
fn v5_small_barcode_examples() {
    for (barcode, expected) in [
        ("r", 1),
        ("?", 1),
        ("????", 1),
        ("rrrr", 1),
        ("r?b", 3),
        ("r?r", 1),
        ("r?????b", 4),
        ("r?b??v", 4),
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ] {
        assert_eq!(
            minimum_small_barcode_v5(barcode),
            Ok(expected),
            "Code-barres : {barcode}"
        );
    }
}

#[test]
fn v5_small_barcode_limits() {
    assert!(minimum_small_barcode_v5("").is_err());

    assert!(minimum_small_barcode_v5(&"?".repeat(65)).is_err());

    assert_eq!(minimum_small_barcode_v5(&"?".repeat(64)), Ok(1));
}

#[test]
fn v5_maximum_small_period() {
    let mut barcode = "r".repeat(63);
    barcode.push('b');

    // Toutes les distances de 1 à 63
    // sont incompatibles.
    assert_eq!(minimum_small_barcode_v5(&barcode), Ok(64));
}

#[test]
fn v5_dispatch_boundaries() {
    for length in [1, 2, 8, 63, 64, 65, 127, 128, 129, 193] {
        let mut barcode = "r".repeat(length - 1);
        barcode.push('b');

        assert_eq!(
            minimum_instructions_v5(&barcode),
            Ok(length),
            "Longueur : {length}"
        );

        assert_eq!(
            minimum_instructions_v5(&barcode),
            minimum_instructions_v4(&barcode)
        );
    }
}

#[test]
fn v5_large_repeated_barcode() {
    let barcode = "roygbv".repeat(3000);

    assert_eq!(minimum_instructions_v5(&barcode), Ok(6));
}

#[test]
fn v5_large_unknown_barcode() {
    let barcode = "?".repeat(20000);

    assert_eq!(minimum_instructions_v5(&barcode), Ok(1));
}

#[test]
fn v5_large_identical_barcode() {
    let barcode = "r".repeat(20000);

    assert_eq!(minimum_instructions_v5(&barcode), Ok(1));
}

#[test]
fn v5_official_part1() {
    assert_eq!(total_instructions_v5(include_str!("example.txt")), Ok(16));
}

#[test]
fn v5_official_part2() {
    assert_eq!(giant_barcode_v5(include_str!("example_part2.txt")), Ok(16));
}

#[test]
fn v5_personal_part1() {
    assert_eq!(total_instructions_v5(include_str!("input.txt")), Ok(8027));
}

#[test]
fn v5_personal_part2() {
    assert_eq!(giant_barcode_v5(include_str!("input.txt")), Ok(1696));
}

#[test]
fn v5_reject_invalid_barcodes() {
    for barcode in ["", "r?x", "RGB", "r b", "é"] {
        assert!(
            minimum_instructions_v5(barcode).is_err(),
            "Code-barres : {barcode}"
        );
    }

    let mut large = "?".repeat(100);
    large.push('x');

    assert!(minimum_instructions_v5(&large).is_err());
}

#[test]
fn v5_generated_large_barcodes() {
    let alphabet = b"roygbv?";

    for length in [63, 64, 65, 127, 128, 129, 257, 513] {
        for seed in 1..=8_u64 {
            let mut state = seed;
            let mut bytes = Vec::new();

            for _ in 0..length {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1);

                let index = ((state >> 32) as usize) % alphabet.len();

                bytes.push(alphabet[index]);
            }

            let barcode = String::from_utf8(bytes).unwrap();

            let expected = minimum_instructions_v1(&barcode);

            assert_eq!(minimum_instructions_v4(&barcode), expected);

            assert_eq!(
                minimum_instructions_v5(&barcode),
                expected,
                "Longueur : {length}, seed : {seed}"
            );
        }
    }
}

#[test]
fn v5_exhaustive_comparison() {
    let alphabet = b"roygbv?";

    for length in 1..=6_usize {
        let combinations = alphabet.len().pow(length as u32);

        for mut number in 0..combinations {
            let mut bytes = vec![b'?'; length];

            for byte in &mut bytes {
                *byte = alphabet[number % alphabet.len()];
                number /= alphabet.len();
            }

            let barcode = String::from_utf8(bytes).unwrap();

            let expected = minimum_instructions_v1(&barcode);

            assert_eq!(minimum_instructions_v2(&barcode), expected);

            assert_eq!(minimum_instructions_v3(&barcode), expected);

            assert_eq!(minimum_instructions_v4(&barcode), expected);

            assert_eq!(
                minimum_instructions_v5(&barcode),
                expected,
                "Code-barres : {barcode}"
            );
        }
    }
}

// ============================================
// Benchmark comparatif - V1 à V5
// ============================================

#[test]
#[ignore = "Benchmark comparatif à exécuter en mode release"]
fn benchmark_day04_versions() {
    use std::hint::black_box;
    use std::time::{Duration, Instant};

    const VERSION_COUNT: usize = 5;
    const CAMPAIGNS: usize = 3;
    const WARMUP: usize = 100;
    const ITERATIONS: usize = 1000;

    type NumericSolver = fn(&str) -> Result<u64, String>;

    let input = include_str!("input.txt");

    let part1_versions: [(&str, NumericSolver); VERSION_COUNT] = [
        ("V1", total_instructions_v1),
        ("V2", total_instructions_v2),
        ("V3", total_instructions_v3),
        ("V4", total_instructions_v4),
        ("V5", total_instructions_v5),
    ];

    let part2_versions: [(&str, NumericSolver); VERSION_COUNT] = [
        ("V1", giant_barcode_v1),
        ("V2", giant_barcode_v2),
        ("V3", giant_barcode_v3),
        ("V4", giant_barcode_v4),
        ("V5", giant_barcode_v5),
    ];

    fn median(samples: &mut [Duration]) -> Duration {
        samples.sort_unstable();

        let middle = samples.len() / 2;

        if samples.len().is_multiple_of(2) {
            (samples[middle - 1] + samples[middle]) / 2
        } else {
            samples[middle]
        }
    }

    fn microseconds(duration: Duration) -> f64 {
        duration.as_secs_f64() * 1_000_000.0
    }

    let benchmark_start = Instant::now();

    println!();
    println!("============================================");
    println!(" BENCHMARK COMPARATIF - JOUR 04");
    println!("============================================");
    println!("Versions       : {VERSION_COUNT}");
    println!("Campagnes      : {CAMPAIGNS}");
    println!("Echauffements  : {WARMUP}");
    println!("Mesures        : {ITERATIONS}");
    println!();

    for (part, expected, versions) in [(1, 8027_u64, part1_versions), (2, 1696_u64, part2_versions)]
    {
        println!("============================================");
        println!(" PARTIE {part}");
        println!("============================================");

        // Validation initiale de toutes les versions.
        for (name, solver) in versions {
            assert_eq!(
                solver(input),
                Ok(expected),
                "Résultat incorrect : {name}, P{part}"
            );
        }

        let mut campaign_medians = [[Duration::ZERO; VERSION_COUNT]; CAMPAIGNS];

        for (campaign, medians) in campaign_medians.iter_mut().enumerate() {
            println!();
            println!("--- Campagne {} ---", campaign + 1);

            // Rotation de l'ordre des versions.
            for offset in 0..VERSION_COUNT {
                let index = (campaign + offset) % VERSION_COUNT;

                let (name, solver) = versions[index];

                // Echauffement non chronométré.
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

                    // Validation hors chronométrage.
                    assert_eq!(result, Ok(expected));

                    samples.push(elapsed);
                }

                let med = median(&mut samples);

                let minimum = samples[0];
                let maximum = samples[samples.len() - 1];

                let mean = samples
                    .iter()
                    .map(|sample| microseconds(*sample))
                    .sum::<f64>()
                    / samples.len() as f64;

                medians[index] = med;

                println!(
                    "{name} | min {:>10.3} us \
                     | moy {:>10.3} us \
                     | med {:>10.3} us \
                     | max {:>10.3} us",
                    microseconds(minimum),
                    mean,
                    microseconds(med),
                    microseconds(maximum)
                );
            }
        }

        // Médiane des médianes pour chaque version.
        let mut final_medians = [Duration::ZERO; VERSION_COUNT];

        for (index, final_median) in final_medians.iter_mut().enumerate() {
            let mut samples = campaign_medians.map(|medians| medians[index]);

            *final_median = median(&mut samples);
        }

        let baseline = microseconds(final_medians[0]);

        println!();
        println!("--- RESULTATS DEFINITIFS P{part} ---");

        println!(
            "{:<8} {:>12} {:>12} {:>12}",
            "Version", "Mediane(us)", "Gain(%)", "Facteur"
        );

        for (index, (name, _)) in versions.iter().enumerate() {
            let current = microseconds(final_medians[index]);

            let gain = (1.0 - current / baseline) * 100.0;

            let speedup = baseline / current;

            println!(
                "{:<8} {:>12.3} {:>11.2}% {:>11.2}x",
                name, current, gain, speedup
            );
        }

        let best_index = final_medians
            .iter()
            .enumerate()
            .min_by_key(|(_, duration)| *duration)
            .map(|(index, _)| index)
            .unwrap();

        println!();
        println!(
            "Meilleure version P{part} : {} ({:.3} us)",
            versions[best_index].0,
            microseconds(final_medians[best_index])
        );

        println!();
    }

    println!("============================================");
    println!(" BILAN GLOBAL");
    println!("============================================");

    println!(
        "Mesures chronometrees : {}",
        2 * VERSION_COUNT * CAMPAIGNS * ITERATIONS
    );

    println!(
        "Echauffements         : {}",
        2 * VERSION_COUNT * CAMPAIGNS * WARMUP
    );

    println!(
        "Duree totale          : {:.2} s",
        benchmark_start.elapsed().as_secs_f64()
    );

    println!("============================================");
}
