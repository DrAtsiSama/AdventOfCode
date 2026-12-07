use super::*;

const EXAMPLE: &str = include_str!("example.txt");
const PERSONAL: &str = include_str!("input.txt");

// ============================================
// Validation des noms - 4 tests
// ============================================

#[test]
fn name_valid() {
    assert!(validate_name("A").is_ok());
    assert!(validate_name("SHOVEL").is_ok());
    assert!(validate_name("ABCDEF").is_ok());
}

#[test]
fn name_empty() {
    assert!(validate_name("").is_err());
}

#[test]
fn name_lowercase() {
    assert!(validate_name("Shovel").is_err());
    assert!(validate_name("abc").is_err());
}

#[test]
fn name_invalid_characters() {
    for name in ["A1", "A-B", "A B", "A_B"] {
        assert!(validate_name(name).is_err());
    }
}

// ============================================
// Parsing des coordonnees - 6 tests
// ============================================

#[test]
fn point_positive() {
    assert_eq!(parse_point("123,456").unwrap(), (123, 456));
}

#[test]
fn point_signed() {
    assert_eq!(parse_point("-2,+8").unwrap(), (-2, 8));
}

#[test]
fn point_signed_zero() {
    assert_eq!(parse_point("+0,-0").unwrap(), (0, 0));
}

#[test]
fn point_whitespace() {
    assert_eq!(parse_point(" 12, -34 ").unwrap(), (12, -34));
}

#[test]
fn point_invalid_format() {
    for value in ["", "12", "12,", ",12", "1,2,3", "A,B"] {
        assert!(parse_point(value).is_err());
    }
}

#[test]
fn point_overflow() {
    assert!(parse_point("9223372036854775808,0").is_err());
    assert!(parse_point("0,-9223372036854775809").is_err());
}

// ============================================
// Parsing des instructions - 8 tests
// ============================================

#[test]
fn instruction_absolute() {
    assert_eq!(
        parse_instruction("A is at 123,456").unwrap(),
        ("A".to_string(), Instruction::Absolute((123, 456)))
    );
}

#[test]
fn instruction_relative() {
    assert_eq!(
        parse_instruction("B is -2,+8 from A").unwrap(),
        (
            "B".to_string(),
            Instruction::Relative {
                offset: (-2, 8),
                reference: "A".to_string(),
            }
        )
    );
}

#[test]
fn instruction_between() {
    assert_eq!(
        parse_instruction("C is between A and B").unwrap(),
        (
            "C".to_string(),
            Instruction::Between {
                first: "A".to_string(),
                second: "B".to_string(),
            }
        )
    );
}

#[test]
fn instruction_missing_separator() {
    assert!(parse_instruction("A at 1,2").is_err());
}

#[test]
fn instruction_unknown_type() {
    assert!(parse_instruction("A is near B").is_err());
}

#[test]
fn instruction_invalid_name() {
    assert!(parse_instruction("a is at 1,2").is_err());
}

#[test]
fn instruction_invalid_reference() {
    assert!(parse_instruction("A is +1,+2 from b").is_err());
}

#[test]
fn instruction_invalid_between() {
    assert!(parse_instruction("A is between B").is_err());
    assert!(parse_instruction("A is between B and c").is_err());
}

// ============================================
// Parsing du document - 6 tests
// ============================================

#[test]
fn input_empty() {
    assert!(parse_input("").is_err());
}

#[test]
fn input_blank_lines() {
    let instructions = parse_input("\nA is at 1,2\n\nB is at 3,4\n").unwrap();

    assert_eq!(instructions.len(), 2);
}

#[test]
fn input_multiple_definitions() {
    let instructions = parse_input("A is at 1,2\nA is at 3,4").unwrap();

    assert_eq!(instructions.len(), 1);
    assert_eq!(instructions["A"].len(), 2);
}

#[test]
fn input_invalid_line() {
    let error = parse_input("A is at 1,2\ninvalid").unwrap_err();

    assert!(error.contains("Ligne 2"));
}

#[test]
fn input_example_structure() {
    let instructions = parse_input(EXAMPLE).unwrap();

    assert_eq!(instructions.len(), 8);
    assert!(instructions.contains_key("SHOVEL"));
    assert!(!instructions.contains_key("H"));
}

#[test]
fn input_personal_structure() {
    let instructions = parse_input(PERSONAL).unwrap();

    let count: usize = instructions.values().map(Vec::len).sum();

    assert_eq!(instructions.len(), 650);
    assert_eq!(count, 834);
    assert_eq!(instructions["SHOVEL"].len(), 1);
}

// ============================================
// Operations mathematiques - 8 tests
// ============================================

#[test]
fn add_positive() {
    assert_eq!(add_points((10, 20), (3, 4)).unwrap(), (13, 24));
}

#[test]
fn add_negative() {
    assert_eq!(add_points((10, 20), (-3, -4)).unwrap(), (7, 16));
}

#[test]
fn add_overflow_x() {
    assert!(add_points((i64::MAX, 0), (1, 0)).is_err());
}

#[test]
fn add_overflow_y() {
    assert!(add_points((0, i64::MIN), (0, -1)).is_err());
}

#[test]
fn midpoint_positive() {
    assert_eq!(midpoint((10, 20), (20, 40)).unwrap(), (15, 30));
}

#[test]
fn midpoint_negative() {
    assert_eq!(midpoint((-10, -20), (-20, -40)).unwrap(), (-15, -30));
}

#[test]
fn midpoint_non_integer() {
    assert!(midpoint((0, 0), (1, 2)).is_err());
    assert!(midpoint((0, 0), (2, 1)).is_err());
    assert!(midpoint((-1, 0), (0, 0)).is_err());
}

#[test]
fn midpoint_extreme_values() {
    assert_eq!(
        midpoint((i64::MAX, i64::MIN), (i64::MAX, i64::MIN)).unwrap(),
        (i64::MAX, i64::MIN)
    );

    assert_eq!(
        midpoint((i64::MIN, i64::MIN), (i64::MAX - 1, i64::MAX - 1)).unwrap(),
        (-1, -1)
    );
}

// ============================================
// Moteur de resolution - 14 tests
// ============================================

#[test]
fn resolve_absolute() {
    let instructions = parse_input("A is at 10,20").unwrap();

    let mut resolver = Resolver::new(&instructions);

    assert_eq!(resolver.resolve("A").unwrap(), (10, 20));
}

#[test]
fn resolve_relative() {
    let instructions = parse_input("A is at 10,20\nB is -3,+4 from A").unwrap();

    let mut resolver = Resolver::new(&instructions);

    assert_eq!(resolver.resolve("B").unwrap(), (7, 24));
}

#[test]
fn resolve_between() {
    let instructions = parse_input("A is at 10,20\nB is at 20,40\nC is between A and B").unwrap();

    let mut resolver = Resolver::new(&instructions);

    assert_eq!(resolver.resolve("C").unwrap(), (15, 30));
}

#[test]
fn resolve_unordered() {
    let input = "\
SHOVEL is +2,+4 from B
B is +3,-1 from A
A is at 10,20";

    assert_eq!(solve_part1_v1(input).unwrap(), (15, 23));
}

#[test]
fn resolve_missing_reference() {
    let input = "SHOVEL is +1,+2 from A";

    assert!(solve_part1_v1(input).is_err());
}

#[test]
fn resolve_self_cycle() {
    let input = "SHOVEL is +0,+0 from SHOVEL";

    assert!(solve_part1_v1(input).is_err());
}

#[test]
fn resolve_multiple_cycle() {
    let input = "\
SHOVEL is +1,+1 from A
A is +1,+1 from B
B is +1,+1 from A";

    assert!(solve_part1_v1(input).is_err());
}

#[test]
fn resolve_cycle_with_alternative() {
    let input = "\
SHOVEL is +1,+1 from A
A is +0,+0 from B
B is +0,+0 from A
A is at 10,20";

    assert_eq!(solve_part1_v1(input).unwrap(), (11, 21));
}

#[test]
fn resolve_missing_with_alternative() {
    let input = "\
SHOVEL is +1,+2 from A
A is +0,+0 from UNKNOWN
A is at 10,20";

    assert_eq!(solve_part1_v1(input).unwrap(), (11, 22));
}

#[test]
fn resolve_ignore_unrelated() {
    let input = "\
SHOVEL is at 10,20
A is +1,+1 from UNKNOWN
B is +0,+0 from B";

    assert_eq!(solve_part1_v1(input).unwrap(), (10, 20));
}

#[test]
fn resolve_cache() {
    let instructions = parse_input("A is at 10,20\nB is +1,+2 from A").unwrap();

    let mut resolver = Resolver::new(&instructions);

    assert_eq!(resolver.resolve("B").unwrap(), (11, 22));
    assert_eq!(resolver.cache.len(), 2);

    assert_eq!(resolver.resolve("B").unwrap(), (11, 22));
    assert_eq!(resolver.cache.len(), 2);
    assert!(resolver.visiting.is_empty());
}

#[test]
fn resolve_shared_dependency() {
    let input = "\
A is at 10,20
B is +2,+4 from A
C is +4,+6 from A
SHOVEL is between B and C";

    let instructions = parse_input(input).unwrap();
    let mut resolver = Resolver::new(&instructions);

    assert_eq!(resolver.resolve("SHOVEL").unwrap(), (13, 25));

    assert_eq!(resolver.cache.len(), 4);
}

#[test]
fn resolve_cleanup_after_error() {
    let instructions = parse_input("A is +0,+0 from UNKNOWN\nB is at 10,20").unwrap();

    let mut resolver = Resolver::new(&instructions);

    assert!(resolver.resolve("A").is_err());
    assert!(resolver.visiting.is_empty());
    assert!(!resolver.cache.contains_key("A"));

    assert_eq!(resolver.resolve("B").unwrap(), (10, 20));
}

#[test]
fn resolve_non_integer_with_alternative() {
    let input = "\
A is at 0,0
B is at 1,1
SHOVEL is between A and B
SHOVEL is at 10,20";

    assert_eq!(solve_part1_v1(input).unwrap(), (10, 20));
}

// ============================================
// Resultats V1 - 4 tests
// ============================================

#[test]
fn v1_official_example() {
    assert_eq!(solve_part1_v1(EXAMPLE).unwrap(), (10185, 13797));
}

#[test]
fn v1_personal_input() {
    assert_eq!(solve_part1_v1(PERSONAL).unwrap(), (16477, 15111));
}

#[test]
fn v1_public_example() {
    assert_eq!(part1(EXAMPLE).unwrap(), "10185,13797");
}

#[test]
fn v1_public_personal() {
    assert_eq!(part1(PERSONAL).unwrap(), "16477,15111");
}

// ============================================
// Partie 2 - Arithmetique rationnelle
// ============================================

use super::linear::{Equation, Rational};

const EXAMPLE_PART2: &str = include_str!("example_part2.txt");

#[test]
fn p2_rational_zero() {
    assert_eq!(Rational::new(0, 42).unwrap(), Rational::ZERO);
}

#[test]
fn p2_rational_integer() {
    assert_eq!(Rational::new(12, 3).unwrap(), Rational::integer(4));
}

#[test]
fn p2_rational_simplification() {
    assert_eq!(Rational::new(12, 18).unwrap(), Rational::new(2, 3).unwrap());
}

#[test]
fn p2_rational_negative_denominator() {
    assert_eq!(Rational::new(2, -3).unwrap(), Rational::new(-2, 3).unwrap());
}

#[test]
fn p2_rational_double_negative() {
    assert_eq!(Rational::new(-2, -3).unwrap(), Rational::new(2, 3).unwrap());
}

#[test]
fn p2_rational_invalid_denominator() {
    assert!(Rational::new(1, 0).is_err());
    assert!(Rational::new(0, 0).is_err());
}

#[test]
fn p2_rational_addition() {
    let a = Rational::new(1, 2).unwrap();
    let b = Rational::new(1, 3).unwrap();

    assert_eq!(a.add(b).unwrap(), Rational::new(5, 6).unwrap());
}

#[test]
fn p2_rational_subtraction() {
    let a = Rational::new(1, 2).unwrap();
    let b = Rational::new(1, 3).unwrap();

    assert_eq!(a.sub(b).unwrap(), Rational::new(1, 6).unwrap());
}

#[test]
fn p2_rational_cancellation() {
    let a = Rational::new(5, 7).unwrap();

    assert!(a.sub(a).unwrap().is_zero());
}

#[test]
fn p2_rational_multiplication() {
    let a = Rational::new(2, 3).unwrap();
    let b = Rational::new(9, 4).unwrap();

    assert_eq!(a.mul(b).unwrap(), Rational::new(3, 2).unwrap());
}

#[test]
fn p2_rational_division() {
    let a = Rational::new(2, 3).unwrap();
    let b = Rational::new(4, 5).unwrap();

    assert_eq!(a.div(b).unwrap(), Rational::new(5, 6).unwrap());
}

#[test]
fn p2_rational_division_by_zero() {
    assert!(Rational::integer(1).div(Rational::ZERO).is_err());
}

#[test]
fn p2_rational_to_integer() {
    assert_eq!(Rational::new(-12, 3).unwrap().to_i64().unwrap(), -4);
}

#[test]
fn p2_rational_non_integer() {
    assert!(Rational::new(1, 2).unwrap().to_i64().is_err());
}

#[test]
fn p2_rational_overflow() {
    assert!(
        Rational::integer(i128::MAX)
            .add(Rational::integer(1))
            .is_err()
    );

    assert!(
        Rational::integer(i128::MAX)
            .mul(Rational::integer(2))
            .is_err()
    );
}

#[test]
fn p2_rational_cross_reduction() {
    let a = Rational::new(i128::MAX, 2).unwrap();
    let b = Rational::new(2, i128::MAX).unwrap();

    assert_eq!(a.mul(b).unwrap(), Rational::integer(1));
}

// ============================================
// Partie 2 - Representation des equations
// ============================================

#[test]
fn p2_equation_empty() {
    let equation = Equation::new((0, 0));

    assert_eq!(equation.leading(), None);
}

#[test]
fn p2_equation_coefficient() {
    let mut equation = Equation::new((0, 0));

    equation.add_coefficient(4, Rational::integer(2)).unwrap();

    assert_eq!(equation.leading(), Some((4, Rational::integer(2))));
}

#[test]
fn p2_equation_merge_coefficients() {
    let mut equation = Equation::new((0, 0));

    equation.add_coefficient(2, Rational::integer(2)).unwrap();

    equation.add_coefficient(2, Rational::integer(3)).unwrap();

    assert_eq!(equation.leading(), Some((2, Rational::integer(5))));
}

#[test]
fn p2_equation_remove_zero() {
    let mut equation = Equation::new((0, 0));

    equation.add_coefficient(1, Rational::integer(1)).unwrap();

    equation.add_coefficient(1, Rational::integer(-1)).unwrap();

    assert_eq!(equation.leading(), None);
}

// ============================================
// Partie 2 - Resolution algebrique
// ============================================

#[test]
fn p2_absolute_target() {
    assert_eq!(solve_part2_v1("X is at 10,20").unwrap(), (10, 20));
}

#[test]
fn p2_forward_relative() {
    let input = "\
A is at 10,20
X is +3,-4 from A";

    assert_eq!(solve_part2_v1(input).unwrap(), (13, 16));
}

#[test]
fn p2_reverse_relative() {
    let input = "\
A is at 10,20
A is +3,-4 from X";

    assert_eq!(solve_part2_v1(input).unwrap(), (7, 24));
}

#[test]
fn p2_forward_midpoint() {
    let input = "\
A is at 10,20
B is at 20,40
X is between A and B";

    assert_eq!(solve_part2_v1(input).unwrap(), (15, 30));
}

#[test]
fn p2_reverse_midpoint_first() {
    let input = "\
A is at 10,20
B is at 6,12
B is between X and A";

    assert_eq!(solve_part2_v1(input).unwrap(), (2, 4));
}

#[test]
fn p2_reverse_midpoint_second() {
    let input = "\
A is at 10,20
B is at 6,12
B is between A and X";

    assert_eq!(solve_part2_v1(input).unwrap(), (2, 4));
}

#[test]
fn p2_coupled_equations() {
    let input = "\
A is at 10,20
B is between A and X
B is +2,+4 from X";

    assert_eq!(solve_part2_v1(input).unwrap(), (6, 12));
}

#[test]
fn p2_fractional_intermediate() {
    let input = "\
A is at 0,0
B is at 1,1
C is between A and B
C is between A and X";

    assert_eq!(solve_part2_v1(input).unwrap(), (1, 1));
}

#[test]
fn p2_fractional_target() {
    let input = "\
A is at 0,0
B is at 1,1
X is between A and B";

    assert!(solve_part2_v1(input).is_err());
}

#[test]
fn p2_unrelated_free_variables() {
    let input = "\
X is at 10,20
A is +1,+2 from B";

    assert_eq!(solve_part2_v1(input).unwrap(), (10, 20));
}

#[test]
fn p2_undetermined_target() {
    let input = "A is +1,+2 from X";

    assert!(solve_part2_v1(input).is_err());
}

#[test]
fn p2_missing_target() {
    assert!(solve_part2_v1("A is at 10,20").is_err());
}

#[test]
fn p2_contradictory_system() {
    let input = "\
X is at 10,20
X is at 11,20";

    assert!(solve_part2_v1(input).is_err());
}

#[test]
fn p2_redundant_equations() {
    let input = "\
A is at 10,20
X is +2,+4 from A
X is at 12,24
X is at 12,24";

    assert_eq!(solve_part2_v1(input).unwrap(), (12, 24));
}

// ============================================
// Partie 2 - Resultats et non-regression
// ============================================

#[test]
fn p2_v1_custom_example() {
    assert_eq!(solve_part2_v1(EXAMPLE_PART2).unwrap(), (6, 12));
}

#[test]
fn p2_v1_personal_input() {
    assert_eq!(solve_part2_v1(PERSONAL).unwrap(), (15797, 15050));
}

#[test]
fn p2_v1_public_example() {
    assert_eq!(part2(EXAMPLE_PART2).unwrap(), "6,12");
}

#[test]
fn p2_v1_public_personal() {
    assert_eq!(part2(PERSONAL).unwrap(), "15797,15050");
}

#[test]
fn p2_algebraic_compare_part1_example() {
    let instructions = parse_input(EXAMPLE).unwrap();

    assert_eq!(
        linear::solve(&instructions, "SHOVEL").unwrap(),
        solve_part1_v1(EXAMPLE).unwrap()
    );
}

#[test]
fn p2_algebraic_compare_part1_personal() {
    let instructions = parse_input(PERSONAL).unwrap();

    assert_eq!(
        linear::solve(&instructions, "SHOVEL").unwrap(),
        solve_part1_v1(PERSONAL).unwrap()
    );
}

// ============================================
// V2 - Parsing emprunte
// ============================================

#[test]
fn v2_parse_absolute() {
    assert_eq!(
        parse_instruction_v2("A is at 10,20").unwrap(),
        ("A", BorrowedInstruction::Absolute((10, 20)))
    );
}

#[test]
fn v2_parse_relative() {
    assert_eq!(
        parse_instruction_v2("B is -2,+4 from A").unwrap(),
        (
            "B",
            BorrowedInstruction::Relative {
                offset: (-2, 4),
                reference: "A",
            }
        )
    );
}

#[test]
fn v2_parse_between() {
    assert_eq!(
        parse_instruction_v2("C is between A and B").unwrap(),
        (
            "C",
            BorrowedInstruction::Between {
                first: "A",
                second: "B",
            }
        )
    );
}

#[test]
fn v2_parse_multiple_definitions() {
    let instructions = parse_input_v2("A is at 10,20\nA is +0,+0 from B").unwrap();

    assert_eq!(instructions.len(), 1);
    assert_eq!(instructions["A"].len(), 2);
}

// ============================================
// V2 - Resolution P1
// ============================================

#[test]
fn v2_p1_example() {
    assert_eq!(solve_part1_v2(EXAMPLE).unwrap(), (10185, 13797));
}

#[test]
fn v2_p1_missing_reference() {
    assert!(solve_part1_v2("SHOVEL is +1,+2 from UNKNOWN").is_err());
}

#[test]
fn v2_p1_cycle() {
    let input = "\
SHOVEL is +0,+0 from A
A is +0,+0 from SHOVEL";

    assert!(solve_part1_v2(input).is_err());
}

#[test]
fn v2_p1_alternative() {
    let input = "\
SHOVEL is +1,+2 from UNKNOWN
SHOVEL is at 10,20";

    assert_eq!(solve_part1_v2(input).unwrap(), (10, 20));
}

#[test]
fn v2_p1_ignore_unrelated() {
    let input = "\
SHOVEL is at 10,20
A is +1,+2 from UNKNOWN";

    assert_eq!(solve_part1_v2(input).unwrap(), (10, 20));
}

#[test]
fn v2_p1_compare_examples() {
    assert_eq!(
        solve_part1_v2(EXAMPLE).unwrap(),
        solve_part1_v1(EXAMPLE).unwrap()
    );
}

// ============================================
// V2 - Propagation et resolution P2
// ============================================

#[test]
fn v2_p2_absolute() {
    assert_eq!(solve_part2_v2("X is at 10,20").unwrap(), (10, 20));
}

#[test]
fn v2_p2_forward_propagation() {
    let input = "\
A is at 10,20
B is +2,+4 from A
X is +3,-1 from B";

    assert_eq!(solve_part2_v2(input).unwrap(), (15, 23));
}

#[test]
fn v2_p2_reverse_propagation() {
    let input = "\
A is at 10,20
A is +2,+4 from X";

    assert_eq!(solve_part2_v2(input).unwrap(), (8, 16));
}

#[test]
fn v2_p2_reverse_midpoint() {
    let input = "\
A is at 10,20
B is at 6,12
B is between A and X";

    assert_eq!(solve_part2_v2(input).unwrap(), (2, 4));
}

#[test]
fn v2_p2_gaussian_fallback() {
    assert_eq!(solve_part2_v2(EXAMPLE_PART2).unwrap(), (6, 12));
}

#[test]
fn v2_p2_fractional_intermediate() {
    let input = "\
A is at 0,0
B is at 1,1
C is between A and B
C is between A and X";

    assert_eq!(solve_part2_v2(input).unwrap(), (1, 1));
}

#[test]
fn v2_p2_contradiction() {
    let input = "\
X is at 10,20
X is at 11,20";

    assert!(solve_part2_v2(input).is_err());
}

#[test]
fn v2_p2_unrelated_contradiction() {
    let input = "\
X is at 10,20
A is +1,+0 from B
B is +1,+0 from A";

    assert!(solve_part2_v2(input).is_err());
}

// ============================================
// V2 - Comparaisons personnelles
// ============================================

#[test]
fn v2_p1_compare_personal() {
    assert_eq!(
        solve_part1_v2(PERSONAL).unwrap(),
        solve_part1_v1(PERSONAL).unwrap()
    );
}

#[test]
fn v2_p2_compare_personal() {
    assert_eq!(
        solve_part2_v2(PERSONAL).unwrap(),
        solve_part2_v1(PERSONAL).unwrap()
    );
}

// ============================================
// V3 - Indexation et parsing
// ============================================

use super::indexed::IndexedInstruction;

#[test]
fn v3_index_absolute() {
    let input = indexed::parse("A is at 10,20").unwrap();

    let a = input.index_of("A").unwrap();

    assert_eq!(
        input.definitions[a],
        vec![IndexedInstruction::Absolute((10, 20))]
    );
}

#[test]
fn v3_index_relative() {
    let input = indexed::parse("B is +2,+4 from A").unwrap();

    let a = input.index_of("A").unwrap();
    let b = input.index_of("B").unwrap();

    assert_eq!(
        input.definitions[b],
        vec![IndexedInstruction::Relative {
            offset: (2, 4),
            reference: a,
        }]
    );
}

#[test]
fn v3_index_between() {
    let input = indexed::parse("C is between A and B").unwrap();

    let a = input.index_of("A").unwrap();
    let b = input.index_of("B").unwrap();
    let c = input.index_of("C").unwrap();

    assert_eq!(
        input.definitions[c],
        vec![IndexedInstruction::Between {
            first: a,
            second: b,
        }]
    );
}

#[test]
fn v3_index_unique_names() {
    let input = indexed::parse("A is at 10,20\nB is +0,+0 from A").unwrap();

    assert_eq!(input.len(), 2);

    assert_ne!(input.index_of("A").unwrap(), input.index_of("B").unwrap());
}

#[test]
fn v3_index_multiple_definitions() {
    let input = indexed::parse("A is at 10,20\nA is at 30,40").unwrap();

    let a = input.index_of("A").unwrap();

    assert_eq!(input.len(), 1);
    assert_eq!(input.definitions[a].len(), 2);
}

#[test]
fn v3_index_reference_only() {
    let input = indexed::parse("A is +0,+0 from B").unwrap();

    let b = input.index_of("B").unwrap();

    assert!(input.definitions[b].is_empty());
}

#[test]
fn v3_index_missing_name() {
    let input = indexed::parse("A is at 10,20").unwrap();

    assert!(input.index_of("B").is_err());
}

#[test]
fn v3_index_empty_input() {
    assert!(indexed::parse("\n\n").is_err());
}

#[test]
fn v3_index_invalid_input() {
    assert!(indexed::parse("invalid").is_err());
}

#[test]
fn v3_index_personal_structure() {
    let input = indexed::parse(PERSONAL).unwrap();

    let count: usize = input.definitions.iter().map(Vec::len).sum();

    assert_eq!(input.len(), 941);
    assert_eq!(count, 834);

    let x = input.index_of("X").unwrap();

    assert!(input.definitions[x].is_empty());
}

// ============================================
// V3 - Resolution P1
// ============================================

#[test]
fn v3_p1_example() {
    assert_eq!(solve_part1_v3(EXAMPLE).unwrap(), (10185, 13797));
}

#[test]
fn v3_p1_absolute() {
    assert_eq!(solve_part1_v3("SHOVEL is at 10,20").unwrap(), (10, 20));
}

#[test]
fn v3_p1_relative() {
    let input = "\
SHOVEL is +2,+4 from A
A is at 10,20";

    assert_eq!(solve_part1_v3(input).unwrap(), (12, 24));
}

#[test]
fn v3_p1_between() {
    let input = "\
A is at 10,20
B is at 20,40
SHOVEL is between A and B";

    assert_eq!(solve_part1_v3(input).unwrap(), (15, 30));
}

#[test]
fn v3_p1_cycle() {
    let input = "\
SHOVEL is +0,+0 from A
A is +0,+0 from SHOVEL";

    assert!(solve_part1_v3(input).is_err());
}

#[test]
fn v3_p1_missing_reference() {
    assert!(solve_part1_v3("SHOVEL is +1,+2 from A").is_err());
}

#[test]
fn v3_p1_alternative() {
    let input = "\
SHOVEL is +0,+0 from A
SHOVEL is at 10,20";

    assert_eq!(solve_part1_v3(input).unwrap(), (10, 20));
}

#[test]
fn v3_p1_non_integer_midpoint() {
    let input = "\
A is at 0,0
B is at 1,1
SHOVEL is between A and B";

    assert!(solve_part1_v3(input).is_err());
}

// ============================================
// V3 - Resolution P2
// ============================================

#[test]
fn v3_p2_absolute() {
    assert_eq!(solve_part2_v3("X is at 10,20").unwrap(), (10, 20));
}

#[test]
fn v3_p2_target_first() {
    let input = "\
X is +2,+4 from A
A is at 10,20";

    assert_eq!(solve_part2_v3(input).unwrap(), (12, 24));
}

#[test]
fn v3_p2_target_last() {
    let input = "\
A is at 10,20
A is +2,+4 from X";

    assert_eq!(solve_part2_v3(input).unwrap(), (8, 16));
}

#[test]
fn v3_p2_target_middle() {
    let input = "\
A is at 10,20
X is +2,+4 from A
B is +1,+1 from X";

    assert_eq!(solve_part2_v3(input).unwrap(), (12, 24));
}

#[test]
fn v3_p2_coupled_equations() {
    assert_eq!(solve_part2_v3(EXAMPLE_PART2).unwrap(), (6, 12));
}

#[test]
fn v3_p2_fractional_intermediate() {
    let input = "\
A is at 0,0
B is at 1,1
C is between A and B
C is between A and X";

    assert_eq!(solve_part2_v3(input).unwrap(), (1, 1));
}

#[test]
fn v3_p2_undetermined() {
    assert!(solve_part2_v3("A is +1,+2 from X").is_err());
}

#[test]
fn v3_p2_contradiction() {
    let input = "\
X is at 10,20
X is at 11,20";

    assert!(solve_part2_v3(input).is_err());
}

#[test]
fn v3_p2_free_variables() {
    let input = "\
X is at 10,20
A is +1,+2 from B";

    assert_eq!(solve_part2_v3(input).unwrap(), (10, 20));
}

#[test]
fn v3_p2_repeated_variables() {
    let input = "\
A is at 10,20
A is between X and X";

    assert_eq!(solve_part2_v3(input).unwrap(), (10, 20));
}

// ============================================
// V3 - Comparaisons personnelles
// ============================================

#[test]
fn v3_p1_compare_all_versions() {
    let expected = solve_part1_v1(PERSONAL).unwrap();

    assert_eq!(solve_part1_v2(PERSONAL).unwrap(), expected);

    assert_eq!(solve_part1_v3(PERSONAL).unwrap(), expected);
}

#[test]
fn v3_p2_compare_all_versions() {
    let expected = solve_part2_v1(PERSONAL).unwrap();

    assert_eq!(solve_part2_v2(PERSONAL).unwrap(), expected);

    assert_eq!(solve_part2_v3(PERSONAL).unwrap(), expected);
}

// ============================================
// V4 - Encodage numerique
// ============================================

#[test]
fn v4_encode_single_letter() {
    assert_eq!(compact::encode_name("A"), Some(1));
    assert_eq!(compact::encode_name("Z"), Some(26));
}

#[test]
fn v4_encode_multiple_letters() {
    assert_eq!(compact::encode_name("AA"), Some(28));
    assert_eq!(compact::encode_name("AB"), Some(29));
}

#[test]
fn v4_encode_unique_names() {
    let mut values = HashSet::new();

    for a in b'A'..=b'Z' {
        for b in b'A'..=b'Z' {
            let name = String::from_utf8(vec![a, b]).unwrap();

            assert!(values.insert(compact::encode_name(&name).unwrap()));
        }
    }

    assert_eq!(values.len(), 676);
}

#[test]
fn v4_encode_invalid_names() {
    for name in ["", "abc", "A1", "A B", "A-"] {
        assert_eq!(compact::encode_name(name), None);
    }
}

#[test]
fn v4_encode_overflow() {
    assert_eq!(compact::encode_name(&"Z".repeat(100)), None);
}

#[test]
fn v4_compact_personal_structure() {
    let input = compact::parse(PERSONAL).unwrap().unwrap();

    assert_eq!(input.len(), 941);

    assert_eq!(input.definitions.iter().map(Vec::len).sum::<usize>(), 834);
}

// ============================================
// V4 - Equations entieres
// ============================================

use super::integer::IntegerEquation;

#[test]
fn v4_integer_normalization() {
    let equation = IntegerEquation::new(vec![(0, 6)], (30, 60)).unwrap();

    assert_eq!(equation.leading(), Some((0, 1)));
    assert_eq!(equation.point().unwrap(), (5, 10));
}

#[test]
fn v4_integer_duplicate_coefficients() {
    let equation = IntegerEquation::new(vec![(0, 1), (0, 1)], (20, 40)).unwrap();

    assert_eq!(equation.point().unwrap(), (10, 20));
}

#[test]
fn v4_integer_cancel_coefficients() {
    let equation = IntegerEquation::new(vec![(0, 1), (0, -1)], (0, 0)).unwrap();

    assert_eq!(equation.leading(), None);
}

#[test]
fn v4_integer_elimination() {
    let pivot = IntegerEquation::new(vec![(0, 2), (1, 3)], (12, 24)).unwrap();

    let mut equation = IntegerEquation::new(vec![(0, 3), (1, 2)], (13, 26)).unwrap();

    equation.eliminate(&pivot).unwrap();

    assert_eq!(equation.point().unwrap(), (2, 4));
}

#[test]
fn v4_integer_negative_coefficient() {
    let equation = IntegerEquation::new(vec![(0, -2)], (-10, 20)).unwrap();

    assert_eq!(equation.point().unwrap(), (5, -10));
}

#[test]
fn v4_integer_fractional_result() {
    let equation = IntegerEquation::new(vec![(0, 2)], (1, 3)).unwrap();

    assert!(equation.point().is_err());
}

// ============================================
// V4 - Partie 1
// ============================================

#[test]
fn v4_p1_example() {
    assert_eq!(solve_part1_v4(EXAMPLE).unwrap(), (10185, 13797));
}

#[test]
fn v4_p1_absolute() {
    assert_eq!(solve_part1_v4("SHOVEL is at 10,20").unwrap(), (10, 20));
}

#[test]
fn v4_p1_relative() {
    let input = "\
SHOVEL is +2,+4 from A
A is at 10,20";

    assert_eq!(solve_part1_v4(input).unwrap(), (12, 24));
}

#[test]
fn v4_p1_cycle() {
    let input = "\
SHOVEL is +0,+0 from A
A is +0,+0 from SHOVEL";

    assert!(solve_part1_v4(input).is_err());
}

#[test]
fn v4_p1_alternative() {
    let input = "\
SHOVEL is +0,+0 from A
SHOVEL is at 10,20";

    assert_eq!(solve_part1_v4(input).unwrap(), (10, 20));
}

#[test]
fn v4_p1_fractional_midpoint() {
    let input = "\
A is at 0,0
B is at 1,1
SHOVEL is between A and B";

    assert!(solve_part1_v4(input).is_err());
}

#[test]
fn v4_p1_long_name_fallback() {
    let name = "Z".repeat(100);

    let input = format!("{name} is at 10,20\nSHOVEL is +2,+4 from {name}");

    assert_eq!(solve_part1_v4(&input).unwrap(), (12, 24));
}

// ============================================
// V4 - Partie 2
// ============================================

#[test]
fn v4_p2_example() {
    assert_eq!(solve_part2_v4(EXAMPLE_PART2).unwrap(), (6, 12));
}

#[test]
fn v4_p2_absolute() {
    assert_eq!(solve_part2_v4("X is at 10,20").unwrap(), (10, 20));
}

#[test]
fn v4_p2_reverse_relative() {
    let input = "\
A is at 10,20
A is +2,+4 from X";

    assert_eq!(solve_part2_v4(input).unwrap(), (8, 16));
}

#[test]
fn v4_p2_reverse_midpoint() {
    let input = "\
A is at 10,20
B is at 6,12
B is between A and X";

    assert_eq!(solve_part2_v4(input).unwrap(), (2, 4));
}

#[test]
fn v4_p2_fractional_intermediate() {
    let input = "\
A is at 0,0
B is at 1,1
C is between A and B
C is between A and X";

    assert_eq!(solve_part2_v4(input).unwrap(), (1, 1));
}

#[test]
fn v4_p2_undetermined() {
    assert!(solve_part2_v4("A is +1,+2 from X").is_err());
}

#[test]
fn v4_p2_unrelated_contradiction() {
    let input = "\
X is at 10,20
A is +1,+0 from B
B is +1,+0 from A";

    assert!(solve_part2_v4(input).is_err());
}

#[test]
fn v4_p2_long_name_fallback() {
    let name = "Z".repeat(100);

    let input = format!("{name} is at 10,20\n{name} is +2,+4 from X");

    assert_eq!(solve_part2_v4(&input).unwrap(), (8, 16));
}

#[test]
fn v4_p2_integer_personal_without_fallback() {
    let input = compact::parse(PERSONAL).unwrap().unwrap();
    let target = input.index_of("X").unwrap();

    assert_eq!(
        integer::solve(&input.definitions, target).unwrap(),
        (15797, 15050)
    );
}

// ============================================
// V4 - Comparaison des versions
// ============================================

#[test]
fn v4_p1_compare_all_versions() {
    let expected = solve_part1_v1(PERSONAL).unwrap();

    assert_eq!(solve_part1_v2(PERSONAL).unwrap(), expected);
    assert_eq!(solve_part1_v3(PERSONAL).unwrap(), expected);
    assert_eq!(solve_part1_v4(PERSONAL).unwrap(), expected);
}

#[test]
fn v4_p2_compare_all_versions() {
    let expected = solve_part2_v1(PERSONAL).unwrap();

    assert_eq!(solve_part2_v2(PERSONAL).unwrap(), expected);
    assert_eq!(solve_part2_v3(PERSONAL).unwrap(), expected);
    assert_eq!(solve_part2_v4(PERSONAL).unwrap(), expected);
}

// ============================================
// V5 - Hachage specialise
// ============================================

fn v5_hash(value: u64) -> u64 {
    use std::hash::Hasher;

    let mut hasher = fast::FastHasher::default();

    hasher.write_u64(value);

    hasher.finish()
}

#[test]
fn v5_hash_deterministic() {
    assert_eq!(v5_hash(12345), v5_hash(12345));
}

#[test]
fn v5_hash_distinct_values() {
    assert_ne!(v5_hash(12345), v5_hash(12346));
}

#[test]
fn v5_hash_extreme_values() {
    assert_ne!(v5_hash(0), v5_hash(u64::MAX));
}

#[test]
fn v5_hash_distribution() {
    let mut hashes = std::collections::HashSet::new();

    for value in 0..10000 {
        assert!(hashes.insert(v5_hash(value)));
    }
}

// ============================================
// V5 - Parsing
// ============================================

#[test]
fn v5_parse_empty() {
    assert!(fast::parse("").is_err());
}

#[test]
fn v5_parse_invalid() {
    assert!(fast::parse("invalid").is_err());
}

#[test]
fn v5_parse_duplicate() {
    let input = fast::parse("A is at 10,20\nA is at 10,20")
        .unwrap()
        .unwrap();

    let index = input.index_of("A").unwrap();

    assert_eq!(input.definitions[index].len(), 2);
}

#[test]
fn v5_parse_reference_only() {
    let input = fast::parse("A is +1,+2 from X").unwrap().unwrap();

    let index = input.index_of("X").unwrap();

    assert!(input.definitions[index].is_empty());
}

#[test]
fn v5_parse_long_name() {
    let name = "Z".repeat(100);

    let input = format!("{name} is at 10,20");

    assert!(fast::parse(&input).unwrap().is_none());
}

#[test]
fn v5_parse_personal_structure() {
    let input = fast::parse(PERSONAL).unwrap().unwrap();

    assert_eq!(input.definitions.len(), 941);

    assert_eq!(input.definitions.iter().map(Vec::len).sum::<usize>(), 834);
}

// ============================================
// V5 - Partie 1
// ============================================

#[test]
fn v5_p1_example() {
    assert_eq!(solve_part1_v5(EXAMPLE).unwrap(), (10185, 13797));
}

#[test]
fn v5_p1_absolute() {
    assert_eq!(solve_part1_v5("SHOVEL is at 10,20").unwrap(), (10, 20));
}

#[test]
fn v5_p1_relative() {
    let input = "\
SHOVEL is +2,+4 from A
A is at 10,20";

    assert_eq!(solve_part1_v5(input).unwrap(), (12, 24));
}

#[test]
fn v5_p1_between() {
    let input = "\
A is at 10,20
B is at 20,40
SHOVEL is between A and B";

    assert_eq!(solve_part1_v5(input).unwrap(), (15, 30));
}

#[test]
fn v5_p1_cycle() {
    let input = "\
SHOVEL is +0,+0 from A
A is +0,+0 from SHOVEL";

    assert!(solve_part1_v5(input).is_err());
}

#[test]
fn v5_p1_alternative() {
    let input = "\
SHOVEL is +0,+0 from A
SHOVEL is at 10,20";

    assert_eq!(solve_part1_v5(input).unwrap(), (10, 20));
}

#[test]
fn v5_p1_long_name_fallback() {
    let name = "Z".repeat(100);

    let input = format!("{name} is at 10,20\nSHOVEL is +2,+4 from {name}");

    assert_eq!(solve_part1_v5(&input).unwrap(), (12, 24));
}

#[test]
fn v5_p1_personal_without_fallback() {
    let input = fast::parse(PERSONAL).unwrap().unwrap();

    assert_eq!(fast::solve_part1(&input).unwrap(), (16477, 15111));
}

// ============================================
// V5 - Partie 2
// ============================================

#[test]
fn v5_p2_example() {
    assert_eq!(solve_part2_v5(EXAMPLE_PART2).unwrap(), (6, 12));
}

#[test]
fn v5_p2_absolute() {
    assert_eq!(solve_part2_v5("X is at 10,20").unwrap(), (10, 20));
}

#[test]
fn v5_p2_reverse_relative() {
    let input = "\
A is at 10,20
A is +2,+4 from X";

    assert_eq!(solve_part2_v5(input).unwrap(), (8, 16));
}

#[test]
fn v5_p2_reverse_midpoint() {
    let input = "\
A is at 10,20
B is at 6,12
B is between A and X";

    assert_eq!(solve_part2_v5(input).unwrap(), (2, 4));
}

#[test]
fn v5_p2_fractional_intermediate() {
    let input = "\
A is at 0,0
B is at 1,1
C is between A and B
C is between A and X";

    assert_eq!(solve_part2_v5(input).unwrap(), (1, 1));
}

#[test]
fn v5_p2_undetermined() {
    assert!(solve_part2_v5("A is +1,+2 from X").is_err());
}

#[test]
fn v5_p2_contradiction() {
    let input = "\
X is at 10,20
X is at 11,20";

    assert!(solve_part2_v5(input).is_err());
}

#[test]
fn v5_p2_unrelated_contradiction() {
    let input = "\
X is at 10,20
A is +1,+0 from B
B is +1,+0 from A";

    assert!(solve_part2_v5(input).is_err());
}

#[test]
fn v5_p2_long_name_fallback() {
    let name = "Z".repeat(100);

    let input = format!("{name} is at 10,20\n{name} is +2,+4 from X");

    assert_eq!(solve_part2_v5(&input).unwrap(), (8, 16));
}

#[test]
fn v5_p2_personal_without_fallback() {
    let input = fast::parse(PERSONAL).unwrap().unwrap();

    assert_eq!(fast::solve_part2(&input).unwrap(), (15797, 15050));
}

// ============================================
// V5 - Comparaison des cinq versions
// ============================================

#[test]
fn v5_p1_compare_all_versions() {
    let expected = solve_part1_v1(PERSONAL).unwrap();

    assert_eq!(solve_part1_v2(PERSONAL).unwrap(), expected);
    assert_eq!(solve_part1_v3(PERSONAL).unwrap(), expected);
    assert_eq!(solve_part1_v4(PERSONAL).unwrap(), expected);
    assert_eq!(solve_part1_v5(PERSONAL).unwrap(), expected);
}

#[test]
fn v5_p2_compare_all_versions() {
    let expected = solve_part2_v1(PERSONAL).unwrap();

    assert_eq!(solve_part2_v2(PERSONAL).unwrap(), expected);
    assert_eq!(solve_part2_v3(PERSONAL).unwrap(), expected);
    assert_eq!(solve_part2_v4(PERSONAL).unwrap(), expected);
    assert_eq!(solve_part2_v5(PERSONAL).unwrap(), expected);
}

// ============================================
// Benchmark comparatif - Jour 07
// ============================================

#[test]
#[ignore = "Benchmark comparatif facultatif"]
fn benchmark_day07_versions() {
    use std::hint::black_box;
    use std::time::Instant;

    const CAMPAIGNS: usize = 3;
    const WARMUPS: usize = 100;
    const RUNS: usize = 1000;
    const VERSIONS: usize = 5;

    type NumericSolver = fn(&str) -> Result<Point, String>;

    let solvers: [[NumericSolver; VERSIONS]; 2] = [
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

    let expected = [(16477, 15111), (15797, 15050)];

    // Stockage des medianes en nanosecondes.
    let mut medians = [[[0.0_f64; VERSIONS]; 2]; CAMPAIGNS];

    fn median(values: &[f64]) -> f64 {
        assert!(!values.is_empty());

        let mut sorted = values.to_vec();

        sorted.sort_unstable_by(f64::total_cmp);

        let middle = sorted.len() / 2;

        if sorted.len().is_multiple_of(2) {
            (sorted[middle - 1] + sorted[middle]) / 2.0
        } else {
            sorted[middle]
        }
    }

    println!();
    println!("==================================================");
    println!(" AOC2026 - JOUR 07 - BENCHMARK COMPARATIF V1 A V5");
    println!("==================================================");
    println!("Campagnes    : {CAMPAIGNS}");
    println!("Echauffements: {WARMUPS}");
    println!("Mesures      : {RUNS}");
    println!("Unite        : microsecondes");
    println!();

    // Verification initiale des dix solveurs.
    for part in 0..2 {
        for solver in solvers[part] {
            assert_eq!(solver(PERSONAL).unwrap(), expected[part]);
        }
    }

    for (campaign, campaign_medians) in medians.iter_mut().enumerate() {
        println!();
        println!(
            "=============== CAMPAGNE {}/{} ===============",
            campaign + 1,
            CAMPAIGNS
        );

        // Rotation de l'ordre des parties.
        for part_offset in 0..2 {
            let part = (campaign + part_offset) % 2;

            println!();
            println!("PARTIE {}", part + 1);

            println!(
                "{:<8} {:>12} {:>12} {:>12} {:>12}",
                "Version", "Minimum", "Maximum", "Moyenne", "Mediane"
            );

            // Rotation de l'ordre des versions.
            for version_offset in 0..VERSIONS {
                let version = (campaign + part + version_offset) % VERSIONS;

                let solver = solvers[part][version];

                // Echauffement hors chronometrage.
                for _ in 0..WARMUPS {
                    let result = black_box(solver(black_box(PERSONAL)));

                    assert_eq!(result.unwrap(), expected[part]);
                }

                let mut samples = Vec::with_capacity(RUNS);

                for _ in 0..RUNS {
                    let start = Instant::now();

                    let result = black_box(solver(black_box(PERSONAL)));

                    let elapsed = start.elapsed();

                    // Validation et stockage hors mesure.
                    assert_eq!(result.unwrap(), expected[part]);

                    samples.push(elapsed.as_nanos() as f64);
                }

                let minimum = samples.iter().copied().fold(f64::INFINITY, f64::min);

                let maximum = samples.iter().copied().fold(0.0, f64::max);

                let mean = samples.iter().sum::<f64>() / RUNS as f64;

                let med = median(&samples);

                campaign_medians[part][version] = med;

                println!(
                    "V{:<7} {:>12.3} {:>12.3} {:>12.3} {:>12.3}",
                    version + 1,
                    minimum / 1000.0,
                    maximum / 1000.0,
                    mean / 1000.0,
                    med / 1000.0,
                );
            }
        }
    }

    println!();
    println!("==================================================");

    // Transposition hors chronometrage :
    // campagne / partie / version
    // vers partie / version / campagne.
    let medians: [[[f64; CAMPAIGNS]; VERSIONS]; 2] = std::array::from_fn(|part| {
        std::array::from_fn(|version| {
            std::array::from_fn(|campaign| medians[campaign][part][version])
        })
    });

    println!(" MEDIANES PAR CAMPAGNE");
    println!("==================================================");

    for (part, part_medians) in medians.iter().enumerate() {
        println!();
        println!("PARTIE {}", part + 1);

        println!(
            "{:<8} {:>12} {:>12} {:>12} {:>12}",
            "Version", "Campagne 1", "Campagne 2", "Campagne 3", "Reference"
        );

        for (version, values) in part_medians.iter().enumerate() {
            println!(
                "V{:<7} {:>12.3} {:>12.3} {:>12.3} {:>12.3}",
                version + 1,
                values[0] / 1000.0,
                values[1] / 1000.0,
                values[2] / 1000.0,
                median(values) / 1000.0,
            );
        }
    }

    let mut references = [[0.0_f64; VERSIONS]; 2];

    for (part, part_medians) in medians.iter().enumerate() {
        for (version, values) in part_medians.iter().enumerate() {
            references[part][version] = median(values) / 1000.0;
        }
    }

    println!();
    println!("==================================================");
    println!(" SYNTHESE COMPARATIVE - MICROSECONDES");
    println!("==================================================");

    println!(
        "{:<8} {:>12} {:>12} {:>12} {:>12}",
        "Version", "Partie 1", "Partie 2", "Total", "Gain/V1"
    );

    let baseline = references[0][0] + references[1][0];

    for version in 0..VERSIONS {
        let p1 = references[0][version];
        let p2 = references[1][version];
        let total = p1 + p2;

        let gain = (1.0 - total / baseline) * 100.0;

        println!(
            "V{:<7} {:>12.3} {:>12.3} {:>12.3} {:>11.2}%",
            version + 1,
            p1,
            p2,
            total,
            gain,
        );
    }

    println!();
    println!("MEILLEURES VERSIONS DE LA SERIE");

    for (part, values) in references.iter().enumerate() {
        let (version, duration) = values
            .iter()
            .copied()
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();

        let gain = (1.0 - duration / values[0]) * 100.0;

        println!(
            "Partie {} : V{} - {:.3} us - gain {:.2}%",
            part + 1,
            version + 1,
            duration,
            gain,
        );
    }

    println!();
    println!("Echauffements : {}", CAMPAIGNS * WARMUPS * VERSIONS * 2);

    println!("Mesures       : {}", CAMPAIGNS * RUNS * VERSIONS * 2);

    println!("==================================================");
}
