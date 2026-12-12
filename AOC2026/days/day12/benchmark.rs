use std::hint::black_box;
use std::time::{Duration, Instant};

use super::{optimized, solve_part1_v1};

const INPUT: &str = include_str!("input.txt");
const EXPECTED: u128 = 1014643972861384;

const CAMPAIGNS: usize = 3;
const WARMUPS: usize = 5;
const RUNS: usize = 100;

fn solve(version: usize, input: &str) -> u128 {
    match version {
        1 => solve_part1_v1(input).unwrap(),
        2..=5 => optimized::solve(input, version as u8).unwrap(),
        _ => unreachable!(),
    }
}

fn median(values: &mut [Duration]) -> Duration {
    values.sort_unstable();

    let middle = values.len() / 2;

    if values.len().is_multiple_of(2) {
        (values[middle - 1] + values[middle]) / 2
    } else {
        values[middle]
    }
}

fn micros(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1_000_000.0
}

#[test]
#[ignore = "Benchmark comparatif en mode release"]
fn compare_versions() {
    let mut campaign_medians: [Vec<Duration>; 5] = std::array::from_fn(|_| Vec::new());

    println!("\n=== DAY 12 - BENCHMARK COMPARATIF ===");
    println!("Campagnes : {CAMPAIGNS}");
    println!("Echauffements : {WARMUPS}");
    println!("Mesures par version : {RUNS}");

    for campaign in 0..CAMPAIGNS {
        println!("\n=== CAMPAGNE {} ===", campaign + 1);

        for offset in 0..5 {
            let version = (campaign + offset) % 5 + 1;

            for _ in 0..WARMUPS {
                let result = black_box(solve(version, black_box(INPUT)));

                assert_eq!(result, EXPECTED);
            }

            let mut samples = Vec::with_capacity(RUNS);

            for _ in 0..RUNS {
                let started = Instant::now();

                let result = black_box(solve(version, black_box(INPUT)));

                let elapsed = started.elapsed();

                assert_eq!(result, EXPECTED);
                samples.push(elapsed);
            }

            let middle = median(&mut samples);
            let minimum = samples[0];
            let maximum = samples[RUNS - 1];

            let average = samples.iter().map(|value| micros(*value)).sum::<f64>() / RUNS as f64;

            campaign_medians[version - 1].push(middle);

            println!(
                "V{} | min={:.3} us | max={:.3} us | \
                 moyenne={:.3} us | mediane={:.3} us",
                version,
                micros(minimum),
                micros(maximum),
                average,
                micros(middle),
            );
        }
    }

    println!("\n=== MEDIANES CONSOLIDEES ===");

    let baseline = micros(median(&mut campaign_medians[0]));

    for (index, values) in campaign_medians.iter_mut().enumerate() {
        let value = micros(median(values));
        let gain = (1.0 - value / baseline) * 100.0;
        let speedup = baseline / value;

        println!(
            "V{} | mediane={:.3} us | gain={:.2}% | x{:.2}",
            index + 1,
            value,
            gain,
            speedup,
        );
    }

    println!("\nMesures chronometrees : {}", CAMPAIGNS * RUNS * 5);
    println!("Echauffements : {}", CAMPAIGNS * WARMUPS * 5);
    println!("OK - TOUTES LES REPONSES SONT IDENTIQUES.");
}

/// Comparaison ciblee des deux meilleures versions.
/// L'ordre alterne a chaque iteration pour limiter les biais.
#[test]
#[ignore = "Benchmark final V4 contre V5"]
fn compare_finalists() {
    const FINAL_CAMPAIGNS: usize = 3;
    const FINAL_WARMUPS: usize = 5;
    const FINAL_RUNS: usize = 100;

    let mut consolidated: [Vec<Duration>; 2] = std::array::from_fn(|_| Vec::new());

    let mut victories = [0_usize; 2];

    println!("\n=== DAY 12 - DUEL FINAL V4 / V5 ===");

    for campaign in 0..FINAL_CAMPAIGNS {
        println!("\n=== CAMPAGNE {} ===", campaign + 1);

        for iteration in 0..FINAL_WARMUPS {
            for offset in 0..2 {
                let version = 4 + (campaign + iteration + offset) % 2;

                let result = black_box(solve(version, black_box(INPUT)));

                assert_eq!(result, EXPECTED);
            }
        }

        let mut samples: [Vec<Duration>; 2] =
            std::array::from_fn(|_| Vec::with_capacity(FINAL_RUNS));

        for iteration in 0..FINAL_RUNS {
            for offset in 0..2 {
                let version = 4 + (campaign + iteration + offset) % 2;

                let started = Instant::now();

                let result = black_box(solve(version, black_box(INPUT)));

                let elapsed = started.elapsed();

                assert_eq!(result, EXPECTED);

                samples[version - 4].push(elapsed);
            }
        }

        let mut medians = [Duration::ZERO; 2];

        for (index, values) in samples.iter_mut().enumerate() {
            let middle = median(values);
            let minimum = values[0];
            let maximum = values[FINAL_RUNS - 1];

            let average =
                values.iter().map(|value| micros(*value)).sum::<f64>() / FINAL_RUNS as f64;

            medians[index] = middle;
            consolidated[index].push(middle);

            println!(
                "V{} | min={:.3} us | max={:.3} us | \
                 moyenne={:.3} us | mediane={:.3} us",
                index + 4,
                micros(minimum),
                micros(maximum),
                average,
                micros(middle),
            );
        }

        if medians[0] < medians[1] {
            victories[0] += 1;
            println!("Vainqueur : V4");
        } else if medians[1] < medians[0] {
            victories[1] += 1;
            println!("Vainqueur : V5");
        } else {
            println!("Egalite");
        }
    }

    println!("\n=== RESULTATS CONSOLIDES ===");

    let v4 = micros(median(&mut consolidated[0]));
    let v5 = micros(median(&mut consolidated[1]));

    println!(
        "V4 | mediane={:.3} us | victoires={}/{}",
        v4, victories[0], FINAL_CAMPAIGNS,
    );

    println!(
        "V5 | mediane={:.3} us | victoires={}/{}",
        v5, victories[1], FINAL_CAMPAIGNS,
    );

    let difference = (v4 - v5).abs();

    println!("Ecart absolu : {:.3} us", difference);

    println!("Ecart relatif : {:.3}%", difference / v4.max(v5) * 100.0,);

    println!(
        "Version la plus rapide : {}",
        if v4 < v5 {
            "V4"
        } else if v5 < v4 {
            "V5"
        } else {
            "Egalite"
        }
    );

    println!(
        "Mesures chronometrees : {}",
        FINAL_CAMPAIGNS * FINAL_RUNS * 2,
    );

    println!("Echauffements : {}", FINAL_CAMPAIGNS * FINAL_WARMUPS * 2,);

    println!("OK - DUEL FINAL TERMINE.");
}
