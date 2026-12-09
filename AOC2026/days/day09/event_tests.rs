use super::*;

const EXAMPLE: &str = include_str!("example.txt");
const SMALL: &str = include_str!("example_small.txt");
const LARGE: &str = include_str!("example_large.txt");
const PERSONAL: &str = include_str!("input.txt");

// ============================================================
// 01-06 : File de travail.
// ============================================================

#[test]
fn v3_01_queue_empty() {
    let mut queue = WorkQueue::new(4);

    assert_eq!(queue.pop(), None);
}

#[test]
fn v3_02_queue_single() {
    let mut queue = WorkQueue::new(4);

    queue.push(2);

    assert_eq!(queue.pop(), Some(2));
    assert_eq!(queue.pop(), None);
}

#[test]
fn v3_03_queue_fifo() {
    let mut queue = WorkQueue::new(4);

    queue.push(2);
    queue.push(0);
    queue.push(3);

    assert_eq!(queue.pop(), Some(2));
    assert_eq!(queue.pop(), Some(0));
    assert_eq!(queue.pop(), Some(3));
}

#[test]
fn v3_04_queue_deduplication() {
    let mut queue = WorkQueue::new(4);

    for _ in 0..10 {
        queue.push(1);
    }

    assert_eq!(queue.pending.len(), 1);
    assert_eq!(queue.pop(), Some(1));
    assert_eq!(queue.pop(), None);
}

#[test]
fn v3_05_queue_reinsertion() {
    let mut queue = WorkQueue::new(4);

    queue.push(1);

    assert_eq!(queue.pop(), Some(1));

    queue.push(1);

    assert_eq!(queue.pop(), Some(1));
    assert_eq!(queue.pop(), None);
}

#[test]
fn v3_06_queue_flags() {
    let mut queue = WorkQueue::new(4);

    queue.push(3);

    assert!(queue.queued[3]);

    queue.pop();

    assert!(!queue.queued[3]);
}

// ============================================================
// 07-15 : Partie 1.
// ============================================================

#[test]
fn v3_07_deduce_unique() {
    assert_eq!(deduce_shape(0, UP | LEFT).unwrap(), Some(RIGHT | DOWN));
}

#[test]
fn v3_08_deduce_ambiguous() {
    assert_eq!(deduce_shape(0, UP).unwrap(), None);
}

#[test]
fn v3_09_deduce_impossible() {
    assert!(deduce_shape(0, UP | RIGHT | LEFT).is_err());
}

#[test]
fn v3_10_p1_example() {
    assert_eq!(solve_part1(EXAMPLE).unwrap(), 290521);
}

#[test]
fn v3_11_p1_small() {
    assert_eq!(solve_part1(SMALL).unwrap(), 50104);
}

#[test]
fn v3_12_p1_large() {
    assert_eq!(solve_part1(LARGE).unwrap(), 1853455);
}

#[test]
fn v3_13_p1_personal() {
    assert_eq!(solve_part1(PERSONAL).unwrap(), 7_948_364_570);
}

#[test]
fn v3_14_p1_personal_repair_count() {
    let mut grid = Grid::parse(PERSONAL).unwrap();
    let mut stats = Statistics::default();

    repair_shapes(&mut grid, &mut stats).unwrap();

    assert_eq!(stats.repaired, 11339);

    let remaining = grid.cells.iter().filter(|&&state| state == 0).count();

    assert_eq!(remaining, 1893);
}

#[test]
fn v3_15_p1_equivalence_v2() {
    for input in [EXAMPLE, SMALL, LARGE, PERSONAL] {
        let mut reference = Grid::parse(input).unwrap();
        let mut candidate = reference.clone();

        while reference.propagate_shapes().unwrap() {}

        let mut stats = Statistics::default();

        repair_shapes(&mut candidate, &mut stats).unwrap();

        // Comparaison de la grille entiere,
        // pas uniquement du resultat numerique.
        assert_eq!(candidate.cells, reference.cells);

        assert_eq!(
            solve_part1(input).unwrap(),
            super::super::super::solve_part1_v2(input).unwrap()
        );
    }
}

// ============================================================
// 16-30 : Partie 2.
// ============================================================

#[test]
fn v3_16_p2_example() {
    assert_eq!(solve_part2(EXAMPLE).unwrap(), 662985);
}

#[test]
fn v3_17_p2_small() {
    assert_eq!(solve_part2(SMALL).unwrap(), 50104);
}

#[test]
fn v3_18_p2_large() {
    assert_eq!(solve_part2(LARGE).unwrap(), 2663193);
}

#[test]
fn v3_19_p2_personal() {
    assert_eq!(solve_part2(PERSONAL).unwrap(), 8_651_487_363);
}

#[test]
fn v3_20_p2_personal_without_fallback() {
    let mut grid = Grid::parse(PERSONAL).unwrap();
    let mut stats = Statistics::default();

    assert!(repair_circuit(&mut grid, &mut stats).unwrap());

    assert_eq!(grid.print_time(), 8_651_487_363);
    assert!(grid.is_complete());
    grid.validate_complete().unwrap();
}

#[test]
fn v3_21_p2_edge_enqueues_endpoints() {
    let mut grid = Grid::parse("..\n..").unwrap();
    let mut queue = WorkQueue::new(4);

    grid.initialize_edges().unwrap();

    assert!(update_edge(&mut grid, &mut queue, 0, RIGHT, true,).unwrap());

    assert_eq!(queue.pop(), Some(0));
    assert_eq!(queue.pop(), Some(1));
    assert_eq!(queue.pop(), None);
}

#[test]
fn v3_22_p2_unchanged_edge() {
    let mut grid = Grid::parse("..\n..").unwrap();
    let mut queue = WorkQueue::new(4);

    grid.initialize_edges().unwrap();

    assert!(!update_edge(&mut grid, &mut queue, 0, UP, false,).unwrap());

    assert_eq!(queue.pop(), None);
}

#[test]
fn v3_23_p2_reciprocity() {
    let mut grid = Grid::parse("..\n..").unwrap();
    let mut queue = WorkQueue::new(4);

    grid.initialize_edges().unwrap();

    update_edge(&mut grid, &mut queue, 0, RIGHT, true).unwrap();

    assert_ne!(opened(grid.cells[0]) & RIGHT, 0);
    assert_ne!(opened(grid.cells[1]) & LEFT, 0);
}

#[test]
fn v3_24_p2_degree_propagation() {
    let mut grid = Grid::parse("..\n..").unwrap();
    let mut queue = WorkQueue::new(4);
    let mut stats = Statistics::default();

    grid.initialize_edges().unwrap();

    queue.push(0);

    propagate_degrees(&mut grid, &mut queue, &mut stats).unwrap();

    assert!(grid.is_complete());
    grid.validate_complete().unwrap();
}

#[test]
fn v3_25_p2_impossible_degree() {
    let mut grid = Grid::parse(".").unwrap();
    let mut queue = WorkQueue::new(1);
    let mut stats = Statistics::default();

    grid.initialize_edges().unwrap();

    queue.push(0);

    assert!(propagate_degrees(&mut grid, &mut queue, &mut stats,).is_err());
}

#[test]
fn v3_26_p2_subcycle_enqueues_endpoints() {
    let mut grid = Grid::parse("....\n....").unwrap();
    let mut queue = WorkQueue::new(8);
    let mut stats = Statistics::default();

    grid.initialize_edges().unwrap();

    grid.set_edge(0, RIGHT, true).unwrap();
    grid.set_edge(1, DOWN, true).unwrap();
    grid.set_edge(5, LEFT, true).unwrap();

    assert!(prevent_subcycles(&mut grid, &mut queue, &mut stats,).unwrap());

    assert_ne!(closed(grid.cells[0]) & DOWN, 0);
    assert_ne!(closed(grid.cells[4]) & UP, 0);

    assert!(queue.queued[0]);
    assert!(queue.queued[4]);

    assert!(stats.subcycles_closed >= 1);
}

#[test]
fn v3_27_p2_disjoint_loops() {
    assert!(solve_part2("F7#F7\nLJ#LJ").is_err());
}

#[test]
fn v3_28_p2_invalid_inputs() {
    for input in ["", "X", ".", "##\n##", "...\n...\n...", "..#..\n..#.."] {
        assert!(
            solve_part2(input).is_err(),
            "Entree invalide acceptee : {input:?}"
        );
    }
}

#[test]
fn v3_29_p2_equivalence_v2() {
    for input in [EXAMPLE, SMALL, LARGE, PERSONAL] {
        assert_eq!(
            solve_part2(input).unwrap(),
            super::super::super::solve_part2_v2(input).unwrap()
        );
    }
}

#[test]
fn v3_30_p2_preserve_known_shapes() {
    let original = Grid::parse(PERSONAL).unwrap();
    let mut repaired = original.clone();
    let mut stats = Statistics::default();

    assert!(repair_circuit(&mut repaired, &mut stats,).unwrap());

    for (&before, &after) in original.cells.iter().zip(&repaired.cells) {
        if before != 0 {
            assert_eq!(before, after);
        }
    }

    repaired.validate_complete().unwrap();
}

// ============================================================
// Diagnostic facultatif.
// ============================================================

#[test]
#[ignore]
fn diagnostic_event_propagation_day09() {
    let mut p1 = Grid::parse(PERSONAL).unwrap();
    let mut p2 = p1.clone();

    let mut stats1 = Statistics::default();
    let mut stats2 = Statistics::default();

    let start1 = std::time::Instant::now();

    repair_shapes(&mut p1, &mut stats1).unwrap();

    let elapsed1 = start1.elapsed();

    let start2 = std::time::Instant::now();

    let complete = repair_circuit(&mut p2, &mut stats2).unwrap();

    let elapsed2 = start2.elapsed();

    assert!(complete);

    assert_eq!(p1.print_time(), 7_948_364_570);
    assert_eq!(p2.print_time(), 8_651_487_363);

    println!("=== V3 - PARTIE 1 ===");
    println!("Cases traitees : {}", stats1.processed);
    println!("Pistes reparees : {}", stats1.repaired);
    println!("Temps : {elapsed1:?}");

    println!("=== V3 - PARTIE 2 ===");
    println!("Cases traitees : {}", stats2.processed);
    println!("Parcours globaux : {}", stats2.global_passes);
    println!(
        "Fermetures prematurees interdites : {}",
        stats2.subcycles_closed
    );
    println!("Fallback : non");
    println!("Temps : {elapsed2:?}");
}
