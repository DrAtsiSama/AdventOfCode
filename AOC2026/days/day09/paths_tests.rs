use super::*;

const EXAMPLE: &str = include_str!("example.txt");
const SMALL: &str = include_str!("example_small.txt");
const LARGE: &str = include_str!("example_large.txt");
const PERSONAL: &str = include_str!("input.txt");

// ============================================================
// 01-06 : Grille bordee.
// ============================================================

#[test]
fn v4_01_dimensions() {
    let grid = Grid::parse(EXAMPLE).unwrap();

    assert_eq!(grid.width, 6);
    assert_eq!(grid.height, 6);
    assert_eq!(grid.stride, 8);
    assert_eq!(grid.cells.len(), 64);
}

#[test]
fn v4_02_personal_dimensions() {
    let grid = Grid::parse(PERSONAL).unwrap();

    assert_eq!(grid.width, 140);
    assert_eq!(grid.height, 140);
    assert_eq!(grid.stride, 142);
    assert_eq!(grid.cells.len(), 20164);
    assert_eq!(grid.total, 19000);
}

#[test]
fn v4_03_border() {
    let grid = Grid::parse("..\n..").unwrap();

    assert_eq!(
        grid.cells,
        vec![
            BLOCKED, BLOCKED, BLOCKED, BLOCKED, BLOCKED, 0, 0, BLOCKED, BLOCKED, 0, 0, BLOCKED,
            BLOCKED, BLOCKED, BLOCKED, BLOCKED,
        ]
    );
}

#[test]
fn v4_04_neighbors() {
    let grid = Grid::parse("..\n..").unwrap();

    assert_eq!(grid.neighbors(5), [1, 6, 9, 4]);
}

#[test]
fn v4_05_invalid_input() {
    for input in ["", "\n", "X", "..\n."] {
        assert!(Grid::parse(input).is_err());
    }
}

#[test]
fn v4_06_obstacles() {
    let grid = Grid::parse(".#\n..").unwrap();

    assert_eq!(grid.total, 3);
    assert_eq!(grid.cells[6], BLOCKED);
}

// ============================================================
// 07-12 : Gestion des chemins.
// ============================================================

#[test]
fn v4_07_isolated_paths() {
    let paths = Paths::new(4);

    assert_eq!(paths.opposite, vec![0, 1, 2, 3]);
    assert_eq!(paths.sizes, vec![1, 1, 1, 1]);
}

#[test]
fn v4_08_join_isolated() {
    let mut paths = Paths::new(4);

    assert_eq!(paths.join(0, 1, 4).unwrap(), Some((0, 1, 2)));

    assert_eq!(paths.opposite[0], 1);
    assert_eq!(paths.opposite[1], 0);
}

#[test]
fn v4_09_extend_path() {
    let mut paths = Paths::new(4);

    paths.join(0, 1, 4).unwrap();

    assert_eq!(paths.join(1, 2, 4).unwrap(), Some((0, 2, 3)));

    assert_eq!(paths.sizes[0], 3);
    assert_eq!(paths.sizes[2], 3);
}

#[test]
fn v4_10_merge_paths() {
    let mut paths = Paths::new(4);

    paths.join(0, 1, 4).unwrap();
    paths.join(2, 3, 4).unwrap();

    assert_eq!(paths.join(1, 2, 4).unwrap(), Some((0, 3, 4)));
}

#[test]
fn v4_11_premature_cycle() {
    let mut paths = Paths::new(5);

    paths.join(0, 1, 5).unwrap();
    paths.join(1, 2, 5).unwrap();
    paths.join(2, 3, 5).unwrap();

    assert!(paths.join(3, 0, 5).is_err());
}

#[test]
fn v4_12_final_cycle() {
    let mut paths = Paths::new(4);

    paths.join(0, 1, 4).unwrap();
    paths.join(1, 2, 4).unwrap();
    paths.join(2, 3, 4).unwrap();

    assert_eq!(paths.join(3, 0, 4).unwrap(), None);
}

// ============================================================
// 13-18 : Partie 1.
// ============================================================

#[test]
fn v4_13_p1_example() {
    assert_eq!(solve_part1(EXAMPLE).unwrap(), 290521);
}

#[test]
fn v4_14_p1_small() {
    assert_eq!(solve_part1(SMALL).unwrap(), 50104);
}

#[test]
fn v4_15_p1_large() {
    assert_eq!(solve_part1(LARGE).unwrap(), 1853455);
}

#[test]
fn v4_16_p1_personal() {
    assert_eq!(solve_part1(PERSONAL).unwrap(), 7_948_364_570);
}

#[test]
fn v4_17_p1_repair_count() {
    let mut grid = Grid::parse(PERSONAL).unwrap();
    let mut stats = Statistics::default();

    repair_shapes(&mut grid, &mut stats).unwrap();

    assert_eq!(stats.repaired, 11339);

    assert_eq!(grid.cells.iter().filter(|&&mask| mask == 0).count(), 1893);
}

#[test]
fn v4_18_p1_equivalence_v3() {
    for input in [EXAMPLE, SMALL, LARGE, PERSONAL] {
        assert_eq!(
            solve_part1(input).unwrap(),
            super::super::solve_part1_v3(input).unwrap()
        );
    }
}

// ============================================================
// 19-30 : Partie 2.
// ============================================================

#[test]
fn v4_19_p2_example() {
    assert_eq!(solve_part2(EXAMPLE).unwrap(), 662985);
}

#[test]
fn v4_20_p2_small() {
    assert_eq!(solve_part2(SMALL).unwrap(), 50104);
}

#[test]
fn v4_21_p2_large() {
    assert_eq!(solve_part2(LARGE).unwrap(), 2663193);
}

#[test]
fn v4_22_p2_personal() {
    assert_eq!(solve_part2(PERSONAL).unwrap(), 8_651_487_363);
}

#[test]
fn v4_23_p2_without_fallback() {
    assert_eq!(solve_compact(PERSONAL).unwrap(), Some(8_651_487_363));
}

#[test]
fn v4_24_p2_reciprocity() {
    let mut circuit = Circuit::new(Grid::parse("..\n..").unwrap());

    circuit.initialize().unwrap();

    circuit.open_edge(5, 1).unwrap();

    assert_ne!(circuit.open[5] & 2, 0);
    assert_ne!(circuit.open[6] & 8, 0);
}

#[test]
fn v4_25_p2_prevent_subcycle() {
    let mut circuit = Circuit::new(Grid::parse("....\n....").unwrap());

    circuit.initialize().unwrap();

    // Chemin de quatre pistes dans une grille de huit.
    circuit.open_edge(7, 1).unwrap();
    circuit.open_edge(8, 2).unwrap();
    circuit.open_edge(14, 3).unwrap();

    assert_ne!(circuit.closed[7] & 4, 0);
    assert_ne!(circuit.closed[13] & 1, 0);

    assert_eq!(circuit.stats.prevented, 1);
}

#[test]
fn v4_26_p2_final_cycle() {
    let mut circuit = Circuit::new(Grid::parse("..\n..").unwrap());

    circuit.initialize().unwrap();
    circuit.propagate().unwrap();

    assert!(circuit.is_complete());
    circuit.validate_complete().unwrap();

    assert_eq!(circuit.stats.merges, 3);
}

#[test]
fn v4_27_p2_disjoint_loops() {
    assert!(solve_part2("F7#F7\nLJ#LJ").is_err());
}

#[test]
fn v4_28_p2_invalid_inputs() {
    for input in ["", "X", ".", "##\n##", "...\n...\n...", "..#..\n..#.."] {
        assert!(
            solve_part2(input).is_err(),
            "Entree invalide acceptee : {input:?}"
        );
    }
}

#[test]
fn v4_29_p2_equivalence_v3() {
    for input in [EXAMPLE, SMALL, LARGE, PERSONAL] {
        assert_eq!(
            solve_part2(input).unwrap(),
            super::super::solve_part2_v3(input).unwrap()
        );
    }
}

#[test]
fn v4_30_p2_personal_validation() {
    let mut circuit = Circuit::new(Grid::parse(PERSONAL).unwrap());

    circuit.initialize().unwrap();
    circuit.propagate().unwrap();
    circuit.validate_complete().unwrap();

    assert_eq!(circuit.stats.merges, circuit.grid.total - 1);

    assert_eq!(circuit.grid.print_time(&circuit.open), 8_651_487_363);
}

// ============================================================
// Diagnostic facultatif.
// ============================================================

#[test]
#[ignore]
fn diagnostic_paths_day09() {
    let mut grid = Grid::parse(PERSONAL).unwrap();
    let mut circuit = Circuit::new(grid.clone());
    let mut stats = Statistics::default();

    let start = std::time::Instant::now();

    repair_shapes(&mut grid, &mut stats).unwrap();

    let elapsed1 = start.elapsed();

    let start = std::time::Instant::now();

    circuit.initialize().unwrap();
    circuit.propagate().unwrap();
    circuit.validate_complete().unwrap();

    let elapsed2 = start.elapsed();

    assert_eq!(grid.print_time(&grid.cells), 7_948_364_570);

    assert_eq!(circuit.grid.print_time(&circuit.open), 8_651_487_363);

    println!("=== V4 - PARTIE 1 ===");
    println!("Cases traitees : {}", stats.processed);
    println!("Pistes reparees : {}", stats.repaired);
    println!("Temps : {elapsed1:?}");

    println!("=== V4 - PARTIE 2 ===");
    println!("Cases traitees : {}", circuit.stats.processed);
    println!("Fusions : {}", circuit.stats.merges);
    println!(
        "Fermetures prematurees interdites : {}",
        circuit.stats.prevented
    );
    println!("Reconstructions Union-Find : 0");
    println!("Fallback : non");
    println!("Temps : {elapsed2:?}");
}
