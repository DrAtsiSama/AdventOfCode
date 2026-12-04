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
