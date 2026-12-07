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
