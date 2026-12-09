// Day 09 - Peaceful Parlor
// Benchmark comparatif des cinq versions.

use super::*;
use std::hint::black_box;
use std::time::Instant;

const PERSONAL: &str = include_str!("input.txt");

const WARMUPS: usize = 100;
const RUNS: usize = 1000;
const CAMPAIGNS: usize = 3;
const VERSIONS: usize = 5;

type Solver = fn(&str) -> Result<u64, String>;

const SOLVERS: [[Solver; VERSIONS]; 2] = [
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

const EXPECTED: [u64; 2] = [7_948_364_570, 8_651_487_363];

struct BenchmarkStats {
    minimum: f64,
    maximum: f64,
    mean: f64,
    median: f64,
}

fn median(samples: &mut [f64]) -> f64 {
    assert!(!samples.is_empty());

    samples.sort_unstable_by(f64::total_cmp);

    let middle = samples.len() / 2;

    if samples.len().is_multiple_of(2) {
        (samples[middle - 1] + samples[middle]) / 2.0
    } else {
        samples[middle]
    }
}

fn benchmark_solver(solver: Solver, input: &str, expected: u64) -> BenchmarkStats {
    // Verification initiale hors chronometrage.
    assert_eq!(solver(input).unwrap(), expected);

    // Echauffement.
    for _ in 0..WARMUPS {
        let result = black_box(solver(black_box(input))).unwrap();

        assert_eq!(result, expected);
    }

    let mut samples = Vec::with_capacity(RUNS);

    // Mesures individuelles.
    for _ in 0..RUNS {
        let start = Instant::now();

        let result = black_box(solver(black_box(input)));

        let elapsed = start.elapsed();

        // Verification hors chronometrage.
        assert_eq!(result.unwrap(), expected);

        samples.push(elapsed.as_secs_f64() * 1_000_000.0);
    }

    let mean = samples.iter().sum::<f64>() / RUNS as f64;

    let median = median(&mut samples);

    BenchmarkStats {
        minimum: samples[0],
        maximum: samples[samples.len() - 1],
        mean,
        median,
    }
}

#[test]
#[ignore]
fn benchmark_compare_versions_day09() {
    let series = std::env::var("AOC_BENCH_SERIES")
        .unwrap_or_else(|_| "1".to_string())
        .parse::<usize>()
        .expect("Numero de serie invalide.");

    assert!((1..=2).contains(&series), "La serie doit etre 1 ou 2.");

    let mut medians = [[[0.0_f64; VERSIONS]; 2]; CAMPAIGNS];

    println!();
    println!("========================================");
    println!(" JOUR 09 - BENCHMARK COMPARATIF FINAL");
    println!("========================================");
    println!("Serie : {series}/2");
    println!("Campagnes : {CAMPAIGNS}");
    println!("Echauffements : {WARMUPS}");
    println!("Mesures : {RUNS}");
    println!("Unite : microsecondes");

    for (campaign, campaign_medians) in medians.iter_mut().enumerate() {
        let rotation = ((series - 1) * CAMPAIGNS + campaign) % VERSIONS;

        let first_part = (campaign + series - 1) % 2;

        println!();
        println!("========================================");
        println!(" CAMPAGNE {}/{}", campaign + 1, CAMPAIGNS);
        println!("========================================");

        for part_offset in 0..2 {
            let part = (first_part + part_offset) % 2;

            println!();
            println!("--- PARTIE {} ---", part + 1);

            println!(
                "{:<8} {:>12} {:>12} {:>12} {:>12}",
                "Version", "Minimum", "Maximum", "Moyenne", "Mediane"
            );

            for offset in 0..VERSIONS {
                let version = (rotation + offset) % VERSIONS;

                let stats = benchmark_solver(SOLVERS[part][version], PERSONAL, EXPECTED[part]);

                campaign_medians[part][version] = stats.median;

                println!(
                    "V{:<7} {:>12.3} {:>12.3} \
                     {:>12.3} {:>12.3}",
                    version + 1,
                    stats.minimum,
                    stats.maximum,
                    stats.mean,
                    stats.median,
                );
            }
        }
    }

    println!();
    println!("========================================");
    println!(" MEDIANES BRUTES - SERIE {series}");
    println!("========================================");

    for part in 0..2 {
        println!();
        println!("PARTIE {}", part + 1);

        println!(
            "{:<8} {:>12} {:>12} {:>12} {:>12}",
            "Version", "Campagne 1", "Campagne 2", "Campagne 3", "Consolidee"
        );

        let mut consolidated = [0.0_f64; VERSIONS];

        for (version, result) in consolidated.iter_mut().enumerate() {
            let raw = [
                medians[0][part][version],
                medians[1][part][version],
                medians[2][part][version],
            ];

            let mut sorted = raw;

            *result = median(&mut sorted);

            println!(
                "V{:<7} {:>12.3} {:>12.3} \
                 {:>12.3} {:>12.3}",
                version + 1,
                raw[0],
                raw[1],
                raw[2],
                *result,
            );
        }

        let (winner, best) = consolidated
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(b.1))
            .unwrap();

        println!();
        println!(
            "Meilleure version P{} : V{} ({:.3} us)",
            part + 1,
            winner + 1,
            best
        );
    }

    println!();
    println!("========================================");
    println!(" BILAN DE LA SERIE");
    println!("========================================");

    println!("Echauffements : {}", CAMPAIGNS * 2 * VERSIONS * WARMUPS);

    println!(
        "Mesures chronometrees : {}",
        CAMPAIGNS * 2 * VERSIONS * RUNS
    );

    println!("Toutes les reponses sont correctes.");
}
