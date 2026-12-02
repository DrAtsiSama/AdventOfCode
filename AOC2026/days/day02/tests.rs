use super::*;

#[test]
fn official_example_part1() {
    let input = include_str!("example.txt");

    assert_eq!(part1(input).unwrap(), "16");
}

#[test]
fn official_forward_sequence() {
    assert_eq!(part1("roygbv").unwrap(), "11");
}

#[test]
fn official_reverse_sequence() {
    assert_eq!(part1("vbgyor").unwrap(), "30");
}

#[test]
fn official_repeated_violet() {
    assert_eq!(part1("vvvvvv").unwrap(), "35");
}

#[test]
fn move_to_next_orange() {
    assert_eq!(part1("o").unwrap(), "1");
}

#[test]
fn move_to_next_red() {
    assert_eq!(part1("r").unwrap(), "6");
}

#[test]
fn move_to_next_violet() {
    assert_eq!(part1("v").unwrap(), "5");
}

#[test]
fn repeat_same_color() {
    assert_eq!(part1("rrr").unwrap(), "18");
}

#[test]
fn wrap_around_cycle() {
    assert_eq!(part1("vr").unwrap(), "6");
}

#[test]
fn accept_trailing_newline() {
    assert_eq!(part1("obbvb\n").unwrap(), "16");
}

#[test]
fn accept_empty_program() {
    assert_eq!(part1("").unwrap(), "0");
}

#[test]
fn reject_invalid_instruction() {
    assert!(part1("obxvb").is_err());
}

#[test]
fn reject_internal_whitespace() {
    assert!(part1("ob bvb").is_err());
}

#[test]
fn reject_non_ascii_instruction() {
    assert!(part1("obévb").is_err());
}

#[test]
fn validate_color_indices() {
    for (index, color) in COLORS.iter().enumerate() {
        assert_eq!(color_index(*color), Some(index));
    }

    assert_eq!(color_index(b'x'), None);
}

#[test]
fn official_example_part2() {
    assert_eq!(part2("rybryb").unwrap(), "32");
}

#[test]
fn official_part2_second_example() {
    assert_eq!(part2("vrvbvg").unwrap(), "33");
}

#[test]
fn official_part2_third_example() {
    assert_eq!(part2("groovyyoyo").unwrap(), "55");
}

#[test]
fn official_part2_fourth_example() {
    assert_eq!(part2("roygbvroygbvroygbv").unwrap(), "103");
}

#[test]
fn count_color_occurrences() {
    assert_eq!(count_colors("rybryb").unwrap(), [2, 0, 2, 0, 2, 0]);
}

#[test]
fn part2_empty_program() {
    assert_eq!(part2("").unwrap(), "0");
}

#[test]
fn part2_single_red() {
    assert_eq!(part2("r").unwrap(), "6");
}

#[test]
fn part2_single_orange() {
    assert_eq!(part2("o").unwrap(), "1");
}

#[test]
fn part2_single_violet() {
    assert_eq!(part2("v").unwrap(), "5");
}

#[test]
fn part2_repeated_red() {
    assert_eq!(part2("rrrrrr").unwrap(), "36");
}

#[test]
fn part2_repeated_violet() {
    assert_eq!(part2("vvvvvv").unwrap(), "35");
}

#[test]
fn part2_all_colors_once() {
    assert_eq!(part2("roygbv").unwrap(), "31");
}

#[test]
fn part2_independent_of_initial_order() {
    assert_eq!(part2("rybryb").unwrap(), part2("rrbbyy").unwrap());
}

#[test]
fn part2_accept_trailing_newline() {
    assert_eq!(part2("rybryb\n").unwrap(), "32");
}

#[test]
fn part2_reject_invalid_instruction() {
    assert!(part2("ryxryb").is_err());
}

#[test]
fn part2_reject_internal_whitespace() {
    assert!(part2("ryb ryb").is_err());
}

#[test]
fn validate_all_forward_distances() {
    let expected = [
        [6, 1, 2, 3, 4, 5],
        [5, 6, 1, 2, 3, 4],
        [4, 5, 6, 1, 2, 3],
        [3, 4, 5, 6, 1, 2],
        [2, 3, 4, 5, 6, 1],
        [1, 2, 3, 4, 5, 6],
    ];

    for (current, row) in expected.iter().enumerate() {
        for (target, &distance) in row.iter().enumerate() {
            assert_eq!(forward_distance(current, target), distance);
        }
    }
}

#[test]
fn part2_shared_example() {
    assert_eq!(part2("obbvb").unwrap(), "25");
}

#[test]
fn compare_v1_v2_part1_examples() {
    for input in ["obbvb", "roygbv", "vbgyor", "vvvvvv"] {
        assert_eq!(distance_v1(input), distance_v2(input));
    }
}

#[test]
fn compare_v1_v2_part2_examples() {
    for input in [
        "rybryb",
        "vrvbvg",
        "groovyyoyo",
        "roygbvroygbvroygbv",
        "obbvb",
    ] {
        assert_eq!(greedy_distance_v1(input), greedy_distance_v2(input));
    }
}

#[test]
fn compare_v1_v2_personal_input() {
    let input = include_str!("input.txt");

    assert_eq!(distance_v1(input).unwrap(), 3270);
    assert_eq!(distance_v2(input).unwrap(), 3270);

    assert_eq!(greedy_distance_v1(input).unwrap(), 5431);
    assert_eq!(greedy_distance_v2(input).unwrap(), 5431);
}

#[test]
fn compare_v1_v2_empty_program() {
    assert_eq!(distance_v1(""), distance_v2(""));
    assert_eq!(greedy_distance_v1(""), greedy_distance_v2(""));
}

#[test]
fn compare_v1_v2_invalid_programs() {
    for input in ["x", "obxvb", "ryb ryb", "obévb"] {
        assert!(distance_v1(input).is_err());
        assert!(distance_v2(input).is_err());

        assert!(greedy_distance_v1(input).is_err());
        assert!(greedy_distance_v2(input).is_err());
    }
}

#[test]
fn v2_large_color_group() {
    let input = "v".repeat(10_000);

    assert_eq!(distance_v2(&input).unwrap(), 59_999);
    assert_eq!(greedy_distance_v2(&input).unwrap(), 59_999);
}

#[test]
fn compare_v1_v2_exhaustive_programs() {
    let mut tested = 0;

    for length in 0..=5 {
        let combinations = COLORS.len().pow(length);

        for combination in 0..combinations {
            let mut value = combination;
            let mut program = String::new();

            // Générer un programme à partir d'un nombre en base 6.
            for _ in 0..length {
                let color = COLORS[value % COLORS.len()];

                program.push(char::from(color));

                value /= COLORS.len();
            }

            assert_eq!(
                distance_v1(&program),
                distance_v2(&program),
                "Différence P1 pour {program}"
            );

            assert_eq!(
                greedy_distance_v1(&program),
                greedy_distance_v2(&program),
                "Différence P2 pour {program}"
            );

            tested += 1;
        }
    }

    assert_eq!(tested, 9331);
}

#[test]
fn validate_distance_lookup_table() {
    for (current, row) in DISTANCES.iter().enumerate() {
        for (target, &movement) in row.iter().enumerate() {
            assert_eq!(u64::from(movement), forward_distance(current, target));
        }
    }
}

#[test]
fn validate_greedy_order() {
    assert_eq!(GREEDY_ORDER, [0, 5, 4, 3, 2, 1]);

    let mut sorted = GREEDY_ORDER;
    sorted.sort_unstable();

    assert_eq!(sorted, [0, 1, 2, 3, 4, 5]);
}

#[test]
fn compare_v1_v2_v3_examples() {
    for input in [
        "",
        "obbvb",
        "roygbv",
        "vbgyor",
        "vvvvvv",
        "rybryb",
        "vrvbvg",
        "groovyyoyo",
        "roygbvroygbvroygbv",
    ] {
        let expected_part1 = distance_v1(input).unwrap();
        let expected_part2 = greedy_distance_v1(input).unwrap();

        assert_eq!(distance_v2(input).unwrap(), expected_part1);
        assert_eq!(distance_v3(input).unwrap(), expected_part1);

        assert_eq!(greedy_distance_v2(input).unwrap(), expected_part2);
        assert_eq!(greedy_distance_v3(input).unwrap(), expected_part2);
    }
}

#[test]
fn compare_v1_v2_v3_personal_input() {
    let input = include_str!("input.txt");

    assert_eq!(distance_v1(input).unwrap(), 3270);
    assert_eq!(distance_v2(input).unwrap(), 3270);
    assert_eq!(distance_v3(input).unwrap(), 3270);

    assert_eq!(greedy_distance_v1(input).unwrap(), 5431);
    assert_eq!(greedy_distance_v2(input).unwrap(), 5431);
    assert_eq!(greedy_distance_v3(input).unwrap(), 5431);
}

#[test]
fn v3_reject_invalid_programs() {
    for input in ["x", "obxvb", "ryb ryb", "obévb"] {
        assert!(distance_v3(input).is_err());
        assert!(greedy_distance_v3(input).is_err());
    }
}

#[test]
fn v3_large_color_group() {
    let input = "v".repeat(10_000);

    assert_eq!(distance_v3(&input).unwrap(), 59_999);
    assert_eq!(greedy_distance_v3(&input).unwrap(), 59_999);
}

#[test]
fn compare_v1_v2_v3_exhaustive_programs() {
    let mut tested = 0;

    for length in 0..=5 {
        let combinations = COLORS.len().pow(length);

        for combination in 0..combinations {
            let mut value = combination;
            let mut program = String::new();

            for _ in 0..length {
                let color = COLORS[value % COLORS.len()];

                program.push(char::from(color));

                value /= COLORS.len();
            }

            let expected_part1 = distance_v1(&program).unwrap();
            let expected_part2 = greedy_distance_v1(&program).unwrap();

            assert_eq!(
                distance_v2(&program).unwrap(),
                expected_part1,
                "Différence P1 V2 pour {program}"
            );

            assert_eq!(
                distance_v3(&program).unwrap(),
                expected_part1,
                "Différence P1 V3 pour {program}"
            );

            assert_eq!(
                greedy_distance_v2(&program).unwrap(),
                expected_part2,
                "Différence P2 V2 pour {program}"
            );

            assert_eq!(
                greedy_distance_v3(&program).unwrap(),
                expected_part2,
                "Différence P2 V3 pour {program}"
            );

            tested += 1;
        }
    }

    assert_eq!(tested, 9331);
}

#[test]
fn compare_v1_v2_v3_v4_examples() {
    for input in [
        "",
        "obbvb",
        "roygbv",
        "vbgyor",
        "vvvvvv",
        "rybryb",
        "vrvbvg",
        "groovyyoyo",
        "roygbvroygbvroygbv",
    ] {
        let expected_part1 = distance_v1(input).unwrap();
        let expected_part2 = greedy_distance_v1(input).unwrap();

        assert_eq!(distance_v2(input).unwrap(), expected_part1);
        assert_eq!(distance_v3(input).unwrap(), expected_part1);
        assert_eq!(distance_v4(input).unwrap(), expected_part1);

        assert_eq!(greedy_distance_v2(input).unwrap(), expected_part2);
        assert_eq!(greedy_distance_v3(input).unwrap(), expected_part2);
        assert_eq!(greedy_distance_v4(input).unwrap(), expected_part2);
    }
}

#[test]
fn compare_v1_v2_v3_v4_personal_input() {
    let input = include_str!("input.txt");

    assert_eq!(distance_v1(input).unwrap(), 3270);
    assert_eq!(distance_v2(input).unwrap(), 3270);
    assert_eq!(distance_v3(input).unwrap(), 3270);
    assert_eq!(distance_v4(input).unwrap(), 3270);

    assert_eq!(greedy_distance_v1(input).unwrap(), 5431);
    assert_eq!(greedy_distance_v2(input).unwrap(), 5431);
    assert_eq!(greedy_distance_v3(input).unwrap(), 5431);
    assert_eq!(greedy_distance_v4(input).unwrap(), 5431);
}

#[test]
fn v4_reject_invalid_programs() {
    for input in ["x", "obxvb", "ryb ryb", "obévb"] {
        assert!(distance_v4(input).is_err());
        assert!(greedy_distance_v4(input).is_err());
    }
}

#[test]
fn v4_empty_and_whitespace_programs() {
    for input in ["", " ", "\n", "\t", "\r\n"] {
        assert_eq!(distance_v4(input).unwrap(), 0);
        assert_eq!(greedy_distance_v4(input).unwrap(), 0);
    }
}

#[test]
fn v4_large_color_group() {
    let input = "v".repeat(10_000);

    assert_eq!(distance_v4(&input).unwrap(), 59_999);
    assert_eq!(greedy_distance_v4(&input).unwrap(), 59_999);
}

#[test]
fn v4_part1_cycle_boundaries() {
    assert_eq!(distance_v4("r").unwrap(), 6);
    assert_eq!(distance_v4("vr").unwrap(), 6);
    assert_eq!(distance_v4("rr").unwrap(), 12);
    assert_eq!(distance_v4("roygbv").unwrap(), 11);
    assert_eq!(distance_v4("roygbvr").unwrap(), 12);
}

#[test]
fn v4_part2_all_possible_losses() {
    let examples = [
        ("rrrrrr", 36),
        ("rrrrrv", 35),
        ("rrrrrb", 34),
        ("rrrrrg", 33),
        ("rrrrry", 32),
        ("rrrrro", 31),
    ];

    for (input, expected) in examples {
        assert_eq!(greedy_distance_v4(input).unwrap(), expected);
    }
}

#[test]
fn v4_part2_all_color_subsets() {
    // Six couleurs donnent 2^6 = 64 sous-ensembles.
    for mask in 0_usize..(1 << COLORS.len()) {
        let mut program = String::new();

        for (index, &color) in COLORS.iter().enumerate() {
            if mask & (1 << index) != 0 {
                program.push(char::from(color));
            }
        }

        assert_eq!(
            greedy_distance_v4(&program),
            greedy_distance_v1(&program),
            "Différence pour le sous-ensemble {program}"
        );
    }
}

#[test]
fn compare_v1_v2_v3_v4_exhaustive_programs() {
    let mut tested = 0;

    for length in 0..=6 {
        let combinations = COLORS.len().pow(length);

        for combination in 0..combinations {
            let mut value = combination;
            let mut program = String::new();

            for _ in 0..length {
                let color = COLORS[value % COLORS.len()];

                program.push(char::from(color));

                value /= COLORS.len();
            }

            let expected_part1 = distance_v1(&program).unwrap();
            let expected_part2 = greedy_distance_v1(&program).unwrap();

            for solver in [distance_v2, distance_v3, distance_v4] {
                assert_eq!(
                    solver(&program).unwrap(),
                    expected_part1,
                    "Différence P1 pour {program}"
                );
            }

            for solver in [greedy_distance_v2, greedy_distance_v3, greedy_distance_v4] {
                assert_eq!(
                    solver(&program).unwrap(),
                    expected_part2,
                    "Différence P2 pour {program}"
                );
            }

            tested += 1;
        }
    }

    assert_eq!(tested, 55_987);
}

#[test]
#[ignore = "Benchmark comparatif à exécuter en mode release"]
fn benchmark_day02_versions() {
    use std::hint::black_box;
    use std::time::{Duration, Instant};

    const CAMPAIGNS: usize = 3;
    const WARMUP: usize = 100;
    const ITERATIONS: usize = 1_000;

    type NumericSolver = fn(&str) -> Result<u64, String>;

    let input = include_str!("input.txt");

    let part1_versions: [(&str, NumericSolver); 4] = [
        ("V1 - Simulation", distance_v1),
        ("V2 - Modulo", distance_v2),
        ("V3 - Lookup Table", distance_v3),
        ("V4 - Cycles", distance_v4),
    ];

    let part2_versions: [(&str, NumericSolver); 4] = [
        ("V1 - Glouton individuel", greedy_distance_v1),
        ("V2 - Glouton par groupes", greedy_distance_v2),
        ("V3 - Parcours direct", greedy_distance_v3),
        ("V4 - Formule directe", greedy_distance_v4),
    ];

    // Calculer la médiane d'un ensemble de mesures.
    fn median(samples: &mut [Duration]) -> Duration {
        samples.sort_unstable();

        let middle = samples.len() / 2;

        if samples.len().is_multiple_of(2) {
            (samples[middle - 1] + samples[middle]) / 2
        } else {
            samples[middle]
        }
    }

    // Afficher les durées en microsecondes.
    fn micros(duration: Duration) -> f64 {
        duration.as_secs_f64() * 1_000_000.0
    }

    println!();
    println!("========================================");
    println!(" BENCHMARK COMPARATIF - JOUR 02");
    println!("========================================");
    println!("Instructions : {}", input.trim().len());
    println!("Campagnes    : {CAMPAIGNS}");
    println!("Prechauffages: {WARMUP}");
    println!("Mesures      : {ITERATIONS}");
    println!();

    for (part, versions, expected) in [(1, part1_versions, 3270_u64), (2, part2_versions, 5431_u64)]
    {
        let mut campaign_medians = [[Duration::ZERO; 4]; CAMPAIGNS];

        println!("========================================");
        println!(" PARTIE {part}");
        println!("========================================");

        for (campaign, medians) in campaign_medians.iter_mut().enumerate() {
            println!();
            println!("Campagne {}/{}", campaign + 1, CAMPAIGNS);

            // Faire tourner l'ordre de passage des versions.
            for offset in 0..versions.len() {
                let index = (campaign + offset) % versions.len();
                let (name, solver) = versions[index];

                // Prechauffer la fonction avant les mesures.
                for _ in 0..WARMUP {
                    let result = black_box(solver(black_box(input))).unwrap();

                    assert_eq!(result, expected);
                }

                let mut samples = Vec::with_capacity(ITERATIONS);

                // Chronometrer uniquement la resolution.
                for _ in 0..ITERATIONS {
                    let start = Instant::now();

                    let result = black_box(solver(black_box(input)));

                    let elapsed = start.elapsed();

                    // Verifier le resultat hors chronometrage.
                    assert_eq!(result.unwrap(), expected);

                    samples.push(elapsed);
                }

                let total: Duration = samples.iter().copied().sum();

                let average = total / ITERATIONS as u32;

                let med = median(&mut samples);

                let min = samples[0];
                let max = samples[samples.len() - 1];

                medians[index] = med;

                println!("{name}");
                println!("  Minimum : {:.3} us", micros(min));
                println!("  Moyenne : {:.3} us", micros(average));
                println!("  Mediane : {:.3} us", micros(med));
                println!("  Maximum : {:.3} us", micros(max));
            }
        }

        // Calculer la mediane des medianes.
        let mut final_medians = [Duration::ZERO; 4];

        for (index, final_median) in final_medians.iter_mut().enumerate() {
            let mut samples = campaign_medians.map(|medians| medians[index]);

            *final_median = median(&mut samples);
        }

        let reference = final_medians[0].as_secs_f64();

        println!();
        println!("----------------------------------------");
        println!(" SYNTHESE FINALE - PARTIE {part}");
        println!("----------------------------------------");

        for (index, (name, _)) in versions.iter().enumerate() {
            let duration = final_medians[index];
            let seconds = duration.as_secs_f64();

            let gain = (1.0 - seconds / reference) * 100.0;
            let speedup = reference / seconds;

            println!("{name}");
            println!("  Mediane finale : {:.3} us", micros(duration));
            println!("  Gain / V1      : {:.2} %", gain);
            println!("  Acceleration   : x{:.2}", speedup);
        }

        let best_index = final_medians
            .iter()
            .enumerate()
            .min_by_key(|(_, duration)| *duration)
            .map(|(index, _)| index)
            .unwrap();

        println!();
        println!("Meilleure version : {}", versions[best_index].0);
        println!(
            "Temps de reference : {:.3} us",
            micros(final_medians[best_index])
        );
        println!();
    }
}
