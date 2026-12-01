use super::*;

#[test]
fn official_example_part1() {
    let input = include_str!("example.txt");

    assert_eq!(part1(input).unwrap(), "186276");
}

#[test]
fn count_example_ids() {
    let input = include_str!("example.txt");
    let frequencies = count_ids(input).unwrap();

    assert_eq!(frequencies.len(), 6);
    assert_eq!(frequencies.get(&57), Some(&6));
    assert_eq!(frequencies.get(&43), Some(&5));
    assert_eq!(frequencies.get(&76), Some(&4));
    assert_eq!(frequencies.get(&78), Some(&3));
    assert_eq!(frequencies.get(&45), Some(&2));
    assert_eq!(frequencies.get(&55), Some(&1));
}

#[test]
fn multiply_three_distinct_ids() {
    let input = "10\n20\n30\n";

    assert_eq!(part1(input).unwrap(), "6000");
}

#[test]
fn ignore_less_frequent_ids() {
    let input = "2\n2\n2\n3\n3\n5\n5\n7\n";

    assert_eq!(part1(input).unwrap(), "30");
}

#[test]
fn accept_empty_lines() {
    let input = "10\n\n20\n\n30\n";

    assert_eq!(part1(input).unwrap(), "6000");
}

#[test]
fn reject_invalid_id() {
    let input = "10\nabc\n30\n";

    assert!(part1(input).is_err());
}

#[test]
fn reject_insufficient_ids() {
    let input = "10\n10\n20\n";

    assert!(part1(input).is_err());
}

#[test]
fn reject_ambiguous_ranking() {
    let input = "1\n1\n2\n2\n3\n4\n";

    assert!(part1(input).is_err());
}

#[test]
fn reject_numeric_overflow() {
    let input = "18446744073709551615\n2\n3\n";

    assert!(part1(input).is_err());
}

#[test]
fn official_example_part2() {
    let input = include_str!("example.txt");

    assert_eq!(part2(input).unwrap(), "193050");
}

#[test]
fn select_least_frequent_ids() {
    let input = "2\n2\n2\n3\n3\n5\n5\n7\n";

    assert_eq!(part2(input).unwrap(), "105");
}

#[test]
fn part2_accept_exactly_three_ids() {
    let input = "10\n20\n30\n";

    assert_eq!(part2(input).unwrap(), "6000");
}

#[test]
fn part2_accept_empty_lines() {
    let input = "10\n\n20\n\n30\n";

    assert_eq!(part2(input).unwrap(), "6000");
}

#[test]
fn part2_reject_invalid_id() {
    let input = "10\nabc\n30\n";

    assert!(part2(input).is_err());
}

#[test]
fn part2_reject_insufficient_ids() {
    let input = "10\n10\n20\n";

    assert!(part2(input).is_err());
}

#[test]
fn part2_reject_ambiguous_ranking() {
    let input = "1\n2\n3\n3\n4\n4\n";

    assert!(part2(input).is_err());
}

#[test]
fn part2_reject_numeric_overflow() {
    let input = "18446744073709551615\n2\n3\n";

    assert!(part2(input).is_err());
}

#[test]
fn compare_v2_v3_official_example() {
    let input = include_str!("example.txt");

    assert_eq!(
        multiply_ranked_ids_v2(input, FrequencyOrder::MostCommon),
        multiply_ranked_ids_v3(input, FrequencyOrder::MostCommon)
    );

    assert_eq!(
        multiply_ranked_ids_v2(input, FrequencyOrder::LeastCommon),
        multiply_ranked_ids_v3(input, FrequencyOrder::LeastCommon)
    );
}

#[test]
fn compare_v2_v3_multiple_inputs() {
    let inputs = [
        "",
        "1\n2\n",
        "10\n20\n30\n",
        "1\n1\n2\n2\n3\n4\n",
        "2\n2\n2\n3\n3\n5\n5\n7\n",
        "1\n2\n3\n3\n4\n4\n",
        "10\nabc\n30\n",
        "18446744073709551615\n2\n3\n",
    ];

    for input in inputs {
        assert_eq!(
            multiply_ranked_ids_v2(input, FrequencyOrder::MostCommon),
            multiply_ranked_ids_v3(input, FrequencyOrder::MostCommon)
        );

        assert_eq!(
            multiply_ranked_ids_v2(input, FrequencyOrder::LeastCommon),
            multiply_ranked_ids_v3(input, FrequencyOrder::LeastCommon)
        );
    }
}

#[test]
fn compare_v2_v3_generated_inputs() {
    for seed in 0..100 {
        let mut input = String::new();

        for id in 1..=20 {
            let count = (id * 17 + seed * 13) % 23 + 1;

            for _ in 0..count {
                input.push_str(&format!("{id}\n"));
            }
        }

        assert_eq!(
            multiply_ranked_ids_v2(&input, FrequencyOrder::MostCommon),
            multiply_ranked_ids_v3(&input, FrequencyOrder::MostCommon)
        );

        assert_eq!(
            multiply_ranked_ids_v2(&input, FrequencyOrder::LeastCommon),
            multiply_ranked_ids_v3(&input, FrequencyOrder::LeastCommon)
        );
    }
}

#[test]
fn compare_v2_v3_v4_official_example() {
    let input = include_str!("example.txt");

    assert_eq!(
        multiply_ranked_ids_v2(input, FrequencyOrder::MostCommon),
        multiply_ranked_ids_v4(input, FrequencyOrder::MostCommon)
    );

    assert_eq!(
        multiply_ranked_ids_v3(input, FrequencyOrder::LeastCommon),
        multiply_ranked_ids_v4(input, FrequencyOrder::LeastCommon)
    );
}

#[test]
fn v4_ignore_absent_ids() {
    let input = "10\n20\n30\n";

    assert_eq!(part2(input).unwrap(), "6000");
}

#[test]
fn v4_accept_zero_id() {
    let input = "0\n1\n2\n";

    assert_eq!(part1(input).unwrap(), "0");
    assert_eq!(part2(input).unwrap(), "0");
}

#[test]
fn v4_accept_upper_table_boundary() {
    let input = "997\n998\n999\n";

    assert_eq!(part1(input).unwrap(), "994010994");
    assert_eq!(part2(input).unwrap(), "994010994");
}

#[test]
fn v4_fallback_at_table_limit() {
    let input = "10\n20\n1000\n";

    assert_eq!(part1(input).unwrap(), "200000");
    assert_eq!(part2(input).unwrap(), "200000");
}

#[test]
fn v4_fallback_for_large_ids() {
    let input = "1000\n2000\n3000\n";

    assert_eq!(part1(input).unwrap(), "6000000000");
    assert_eq!(part2(input).unwrap(), "6000000000");
}

#[test]
fn v4_fallback_reject_invalid_id() {
    let input = "1000\nabc\n30\n";

    assert!(part1(input).is_err());
    assert!(part2(input).is_err());
}

#[test]
fn compare_v2_v3_v4_generated_inputs() {
    for seed in 0..100 {
        let mut input = String::new();

        for id in 1..=20 {
            let count = (id * 17 + seed * 13) % 23 + 1;

            for _ in 0..count {
                input.push_str(&format!("{id}\n"));
            }
        }

        assert_eq!(
            multiply_ranked_ids_v2(&input, FrequencyOrder::MostCommon),
            multiply_ranked_ids_v4(&input, FrequencyOrder::MostCommon)
        );

        assert_eq!(
            multiply_ranked_ids_v3(&input, FrequencyOrder::LeastCommon),
            multiply_ranked_ids_v4(&input, FrequencyOrder::LeastCommon)
        );
    }
}

/// Benchmark comparatif des différentes implémentations.
///
/// Ce test est ignoré lors des tests unitaires classiques.
/// Il doit être exécuté explicitement en mode release.
#[test]
#[ignore = "Benchmark comparatif à exécuter en mode release"]
fn benchmark_day01_versions() {
    use std::hint::black_box;
    use std::time::{Duration, Instant};

    const WARMUP: usize = 100;
    const ITERATIONS: usize = 1000;

    type Algorithm = fn(&str, FrequencyOrder) -> Result<String, String>;

    let input = include_str!("input.txt");

    let algorithms: [(&str, Algorithm); 3] = [
        ("V2 - HashMap + tri", multiply_ranked_ids_v2),
        ("V3 - HashMap + selection", multiply_ranked_ids_v3),
        ("V4 - Tableau + selection", multiply_ranked_ids_v4),
    ];

    println!();
    println!("========================================");
    println!("     BENCHMARK COMPARATIF - JOUR 01");
    println!("========================================");
    println!("Prechauffage : {WARMUP}");
    println!("Mesures par version : {ITERATIONS}");
    println!("Identifiants : {}", input.lines().count());

    for (part, expected) in [(1, "33712536"), (2, "39373224")] {
        let order = || {
            if part == 1 {
                FrequencyOrder::MostCommon
            } else {
                FrequencyOrder::LeastCommon
            }
        };

        // Vérifier les résultats avant les mesures.
        for (_, algorithm) in algorithms {
            assert_eq!(algorithm(input, order()).unwrap(), expected);
        }

        // Préchauffer chaque implémentation.
        for _ in 0..WARMUP {
            for (_, algorithm) in algorithms {
                let _ = black_box(algorithm(black_box(input), order()).unwrap());
            }
        }

        let mut samples: [Vec<Duration>; 3] =
            std::array::from_fn(|_| Vec::with_capacity(ITERATIONS));

        // Alterner l'ordre des algorithmes pour réduire
        // l'influence de leur position dans le benchmark.
        for iteration in 0..ITERATIONS {
            for offset in 0..algorithms.len() {
                let index = (iteration + offset) % algorithms.len();

                let (_, algorithm) = algorithms[index];

                let start = Instant::now();

                let result = black_box(algorithm(black_box(input), order()).unwrap());

                let elapsed = start.elapsed();

                assert_eq!(result, expected);

                samples[index].push(elapsed);
            }
        }

        println!();
        println!("PARTIE {part}");
        println!("----------------------------------------");

        for (index, (name, _)) in algorithms.iter().enumerate() {
            let durations = &mut samples[index];

            durations.sort_unstable();

            let total: Duration = durations.iter().copied().sum();

            let average = total / ITERATIONS as u32;

            let median = (durations[ITERATIONS / 2 - 1] + durations[ITERATIONS / 2]) / 2;

            let micros = |duration: Duration| duration.as_secs_f64() * 1_000_000.0;

            println!();
            println!("{name}");
            println!("  Minimum : {:.3} us", micros(durations[0]));
            println!("  Maximum : {:.3} us", micros(durations[ITERATIONS - 1]));
            println!("  Moyenne : {:.3} us", micros(average));
            println!("  Mediane : {:.3} us", micros(median));
        }
    }

    println!();
}

#[test]
fn zero_prevents_intermediate_overflow_part1() {
    let input = concat!(
        "18446744073709551615\n",
        "18446744073709551615\n",
        "18446744073709551615\n",
        "2\n",
        "2\n",
        "0\n",
    );

    assert_eq!(
        multiply_ranked_ids_v2(input, FrequencyOrder::MostCommon).unwrap(),
        "0"
    );

    assert_eq!(
        multiply_ranked_ids_v3(input, FrequencyOrder::MostCommon).unwrap(),
        "0"
    );

    assert_eq!(part1(input).unwrap(), "0");
}

#[test]
fn zero_prevents_intermediate_overflow_part2() {
    let input = concat!("18446744073709551615\n", "2\n", "2\n", "0\n", "0\n", "0\n",);

    assert_eq!(
        multiply_ranked_ids_v2(input, FrequencyOrder::LeastCommon).unwrap(),
        "0"
    );

    assert_eq!(
        multiply_ranked_ids_v3(input, FrequencyOrder::LeastCommon).unwrap(),
        "0"
    );

    assert_eq!(part2(input).unwrap(), "0");
}

#[test]
fn zero_does_not_hide_ambiguous_ranking() {
    let input = "0\n1\n2\n3\n";

    assert!(part1(input).is_err());
    assert!(part2(input).is_err());
}
