use super::*;

const EXAMPLE: &str = include_str!("example.txt");
const SMALL: &str = include_str!("example_small.txt");
const LARGE: &str = include_str!("example_large.txt");
const PERSONAL: &str = include_str!("input.txt");

// ============================================================
// 01-08 : Tables precalculees.
// ============================================================

#[test]
fn v5_01_table_size() {
    assert_eq!(DEDUCTION.len(), 256);
}

#[test]
fn v5_02_no_constraints() {
    assert_eq!(DEDUCTION[0], 0);
}

#[test]
fn v5_03_unique_shape() {
    assert_eq!(shape_from_constraints(0x96).unwrap(), 6);
}

#[test]
fn v5_04_ambiguous_shape() {
    assert_eq!(shape_from_constraints(0x10).unwrap(), 0);
}

#[test]
fn v5_05_impossible_shape() {
    assert!(shape_from_constraints(0xF0).is_err());
}

#[test]
fn v5_06_conflicting_constraints() {
    assert!(shape_from_constraints(0x11).is_err());
}

#[test]
fn v5_07_exhaustive_deduction_table() {
    for state in 0_u8..=255 {
        let expected = deduce(state & ALL, state >> 4).map(|shape| shape.unwrap_or(0));

        assert_eq!(
            shape_from_constraints(state).ok(),
            expected.ok(),
            "Etat : {state:#04x}"
        );
    }
}

#[test]
fn v5_08_cost_table() {
    for mask in 0_u8..=255 {
        assert_eq!(contribution(mask, 1), cost(mask));
    }
}

// ============================================================
// 09-18 : Partie 1.
// ============================================================

#[test]
fn v5_09_p1_example() {
    assert_eq!(solve_part1(EXAMPLE).unwrap(), 290521);
}

#[test]
fn v5_10_p1_small() {
    assert_eq!(solve_part1(SMALL).unwrap(), 50104);
}

#[test]
fn v5_11_p1_large() {
    assert_eq!(solve_part1(LARGE).unwrap(), 1853455);
}

#[test]
fn v5_12_p1_personal() {
    assert_eq!(solve_part1(PERSONAL).unwrap(), 7_948_364_570);
}

#[test]
fn v5_13_p1_corner_constraints() {
    let mut solver = LocalSolver::new(Grid::parse("..\n..").unwrap());

    solver.initialize();

    assert_eq!(solver.constraints[5], 0x90);
    assert_eq!(DEDUCTION[0x90], 6);
}

#[test]
fn v5_14_p1_initial_cost() {
    let mut solver = LocalSolver::new(Grid::parse(SMALL).unwrap());

    solver.initialize();

    assert_eq!(solver.total, 50104);
    assert!(solver.pending.is_empty());
}

#[test]
fn v5_15_p1_repair_count() {
    let mut solver = LocalSolver::new(Grid::parse(PERSONAL).unwrap());

    solver.initialize();
    solver.propagate().unwrap();

    assert_eq!(solver.repaired, 11339);

    assert_eq!(
        solver.grid.cells.iter().filter(|&&mask| mask == 0).count(),
        1893
    );
}

#[test]
fn v5_16_p1_incremental_cost() {
    let mut solver = LocalSolver::new(Grid::parse(PERSONAL).unwrap());

    solver.initialize();
    solver.propagate().unwrap();

    assert_eq!(solver.total, solver.grid.print_time(&solver.grid.cells));
}

#[test]
fn v5_17_p1_equivalence_v4() {
    for input in [EXAMPLE, SMALL, LARGE, PERSONAL] {
        assert_eq!(
            solve_part1(input).unwrap(),
            super::super::super::solve_part1_v4(input).unwrap()
        );
    }
}

#[test]
fn v5_18_p1_full_grid_equivalence() {
    for input in [EXAMPLE, SMALL, LARGE, PERSONAL] {
        let mut reference = Grid::parse(input).unwrap();

        repair_shapes(&mut reference, &mut Statistics::default()).unwrap();

        let mut solver = LocalSolver::new(Grid::parse(input).unwrap());

        solver.initialize();
        solver.propagate().unwrap();

        assert_eq!(solver.grid.cells, reference.cells);
    }
}

// ============================================================
// 19-30 : Partie 2.
// ============================================================

#[test]
fn v5_19_p2_example() {
    assert_eq!(solve_part2(EXAMPLE).unwrap(), 662985);
}

#[test]
fn v5_20_p2_small() {
    assert_eq!(solve_part2(SMALL).unwrap(), 50104);
}

#[test]
fn v5_21_p2_large() {
    assert_eq!(solve_part2(LARGE).unwrap(), 2663193);
}

#[test]
fn v5_22_p2_personal() {
    assert_eq!(solve_part2(PERSONAL).unwrap(), 8_651_487_363);
}

#[test]
fn v5_23_p2_without_fallback() {
    assert_eq!(solve_compact(PERSONAL).unwrap(), Some(8_651_487_363));
}

#[test]
fn v5_24_p2_cycle_validation() {
    let mut circuit = Circuit::new(Grid::parse("..\n..").unwrap());

    circuit.initialize().unwrap();
    circuit.propagate().unwrap();

    validate_cycle(&circuit).unwrap();
}

#[test]
fn v5_25_p2_incomplete_cycle() {
    let circuit = Circuit::new(Grid::parse("..\n..").unwrap());

    assert!(validate_cycle(&circuit).is_err());
}

#[test]
fn v5_26_p2_disjoint_cycles() {
    let mut circuit = Circuit::new(Grid::parse("F7#F7\nLJ#LJ").unwrap());

    for (index, &mask) in circuit.grid.cells.iter().enumerate() {
        if mask != BLOCKED {
            circuit.open[index] = mask;
        }
    }

    assert!(validate_cycle(&circuit).is_err());
}

#[test]
fn v5_27_p2_non_reciprocal_edge() {
    let mut circuit = Circuit::new(Grid::parse("..\n..").unwrap());

    circuit.initialize().unwrap();
    circuit.propagate().unwrap();

    circuit.open[5] = 3;

    assert!(validate_cycle(&circuit).is_err());
}

#[test]
fn v5_28_p2_cost_equivalence() {
    let mut circuit = Circuit::new(Grid::parse(PERSONAL).unwrap());

    circuit.initialize().unwrap();
    circuit.propagate().unwrap();

    assert_eq!(
        fast_print_time(&circuit.grid, &circuit.open),
        circuit.grid.print_time(&circuit.open)
    );
}

#[test]
fn v5_29_p2_equivalence_v4() {
    for input in [EXAMPLE, SMALL, LARGE, PERSONAL] {
        assert_eq!(
            solve_part2(input).unwrap(),
            super::super::super::solve_part2_v4(input).unwrap()
        );
    }
}

#[test]
fn v5_30_invalid_inputs() {
    for input in ["", "X", ".", "##\n##", "...\n...\n...", "..#..\n..#.."] {
        assert!(
            solve_part2(input).is_err(),
            "Entree invalide acceptee : {input:?}"
        );
    }

    for input in ["", "X", ".", "..\n."] {
        assert!(solve_part1(input).is_err());
    }
}

// ============================================================
// Diagnostic facultatif.
// ============================================================

#[test]
#[ignore]
fn diagnostic_fast_day09() {
    let mut solver = LocalSolver::new(Grid::parse(PERSONAL).unwrap());

    let start = std::time::Instant::now();

    solver.initialize();
    solver.propagate().unwrap();

    let elapsed1 = start.elapsed();

    assert_eq!(solver.total, 7_948_364_570);

    println!("=== V5 - PARTIE 1 ===");
    println!("Cases traitees : {}", solver.processed);
    println!("Pistes reparees : {}", solver.repaired);
    println!("Temps : {elapsed1:?}");

    let mut circuit = Circuit::new(Grid::parse(PERSONAL).unwrap());

    let start = std::time::Instant::now();

    circuit.initialize().unwrap();
    circuit.propagate().unwrap();

    let propagation = start.elapsed();

    let start = std::time::Instant::now();

    validate_cycle(&circuit).unwrap();

    let validation = start.elapsed();

    let start = std::time::Instant::now();

    let result = fast_print_time(&circuit.grid, &circuit.open);

    let cost_time = start.elapsed();

    assert_eq!(result, 8_651_487_363);

    println!("=== V5 - PARTIE 2 ===");
    println!("Fusions : {}", circuit.stats.merges);
    println!("Propagation : {propagation:?}");
    println!("Validation : {validation:?}");
    println!("Calcul du cout : {cost_time:?}");
    println!("Fallback : non");
}
