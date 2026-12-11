use super::*;
use std::hint::black_box;
use std::time::Instant;

const EXAMPLE: &str = include_str!("example.txt");
const PERSONAL: &str = include_str!("input.txt");

fn solve_version(input: &str, part: usize, version: usize) -> Result<u128, String> {
    match (part, version) {
        (1, 1) => u128::try_from(solve_part1_v1(input)?).map_err(|_| "Resultat negatif".into()),

        (1, 2..=5) => {
            u128::try_from(optimized::solve(input, version)?).map_err(|_| "Resultat negatif".into())
        }

        (2, 1) => solve_part2_v1(input),

        (2, 2..=5) => reverse::optimized::solve(input, version),

        _ => Err("Partie ou version inconnue".into()),
    }
}

fn compare(input: &str, part: usize, expected: u128) {
    for version in 1..=5 {
        assert_eq!(
            solve_version(input, part, version).unwrap(),
            expected,
            "P{part} V{version}"
        );
    }
}

#[test]
fn compare_example_part1() {
    compare(EXAMPLE, 1, 3545);
}

#[test]
fn compare_example_part2() {
    compare(EXAMPLE, 2, 40);
}

#[test]
fn compare_personal_part1() {
    compare(PERSONAL, 1, 9_104_620);
}

#[test]
fn compare_personal_part2() {
    compare(PERSONAL, 2, 165_945_186_121_400);
}

#[test]
fn compare_signed_part1() {
    for input in [
        "",
        "acc = acc + -5000",
        "acc = -10 - acc",
        "acc = acc + 10 if acc < 2026",
        "acc = acc + 10 if acc > 2026",
        "acc = acc + 10 if acc < 2027",
        "acc = 5 - acc\nacc = acc + -20",
        "acc = acc + +10",
    ] {
        let expected = solve_part1_v1(input).unwrap();

        for version in 2..=5 {
            assert_eq!(
                optimized::solve(input, version).unwrap(),
                expected,
                "V{version}: {input}"
            );
        }
    }
}

#[test]
fn compare_invalid_part1() {
    for input in [
        "invalid",
        "acc = acc * 2",
        "acc = acc + abc",
        "acc = acc + 2 if acc <= 10",
        "acc = acc + abc if acc < 0",
        "acc = acc + 2 if acc > abc",
    ] {
        assert!(solve_part1_v1(input).is_err());

        for version in 2..=5 {
            assert!(
                optimized::solve(input, version).is_err(),
                "V{version}: {input}"
            );
        }
    }
}

#[test]
fn compare_arithmetic_limits() {
    let input = format!("acc = acc + {}", i128::MAX);

    assert!(solve_part1_v1(&input).is_err());

    for version in 2..=5 {
        assert!(optimized::solve(&input, version).is_err());
    }

    let input = format!("acc = acc + {}", i128::MIN);

    let expected = solve_part1_v1(&input).unwrap();

    for version in 2..=5 {
        assert_eq!(optimized::solve(&input, version).unwrap(), expected,);
    }
}

#[test]
fn compare_wide_fallback() {
    let input = "acc = acc + 100000000000000000000";
    let instructions = parse_input(input).unwrap();

    for version in 2..=5 {
        assert_eq!(
            reverse::optimized::solve_target(&instructions, 2026, version,).unwrap(),
            1,
        );
    }
}

#[test]
fn compare_generated_programs() {
    let operations = [
        "acc = acc + 3",
        "acc = acc + -3",
        "acc = 5 - acc",
        "acc = -5 - acc",
        "acc = acc + 3 if acc < 0",
        "acc = acc + -3 if acc > 0",
        "acc = 5 - acc if acc > 2",
        "acc = -5 - acc if acc < -2",
    ];

    for first in operations {
        for second in operations {
            for third in operations {
                let input = format!("{first}\n{second}\n{third}");

                let instructions = parse_input(&input).unwrap();

                let expected = solve_part1_v1(&input).unwrap();

                for version in 2..=5 {
                    assert_eq!(optimized::solve(&input, version).unwrap(), expected,);
                }

                for target in -5..=5 {
                    let expected = (-30..=30)
                        .filter(|&value| execute_program(&instructions, value).unwrap() == target)
                        .count() as u128;

                    for version in 2..=5 {
                        assert_eq!(
                            reverse::optimized::solve_target(&instructions, target, version,)
                                .unwrap(),
                            expected,
                            "V{version}, cible={target}: {input}"
                        );
                    }
                }
            }
        }
    }
}

fn median(values: &mut [u128]) -> u128 {
    values.sort_unstable();

    let middle = values.len() / 2;

    if values.len().is_multiple_of(2) {
        values[middle - 1] + (values[middle] - values[middle - 1]) / 2
    } else {
        values[middle]
    }
}

#[test]
#[ignore = "Benchmark comparatif facultatif"]
fn benchmark_day11_versions() {
    const CAMPAIGNS: usize = 3;

    let mut results = [[[0_u128; 5]; CAMPAIGNS]; 2];

    for (part_index, part_results) in results.iter_mut().enumerate() {
        let part = part_index + 1;

        let (warmups, runs, expected) = if part == 1 {
            (10, 1000, 9_104_620_u128)
        } else {
            (3, 30, 165_945_186_121_400_u128)
        };

        println!("\n=== PARTIE {part} ===");
        println!("Echauffements : {warmups}");
        println!("Mesures : {runs}");

        for (campaign, campaign_results) in part_results.iter_mut().enumerate() {
            println!("\nCampagne {}", campaign + 1);

            for offset in 0..5 {
                let version = (offset + campaign) % 5 + 1;

                for _ in 0..warmups {
                    let result = solve_version(black_box(PERSONAL), part, version).unwrap();

                    assert_eq!(black_box(result), expected);
                }

                let mut times = Vec::with_capacity(runs);

                for _ in 0..runs {
                    let start = Instant::now();

                    let result = solve_version(black_box(PERSONAL), part, version).unwrap();

                    black_box(result);

                    let elapsed = start.elapsed().as_nanos();

                    assert_eq!(result, expected);

                    times.push(elapsed);
                }

                let middle = median(&mut times);

                campaign_results[version - 1] = middle;

                println!(
                    "V{version} | min {:>12.3} us | \
                     mediane {:>12.3} us | max {:>12.3} us",
                    times[0] as f64 / 1000.0,
                    middle as f64 / 1000.0,
                    times[times.len() - 1] as f64 / 1000.0,
                );
            }
        }
    }

    let mut consolidated = [[0_u128; 5]; 2];

    for (part, campaigns) in results.iter().enumerate() {
        for (version, result) in consolidated[part].iter_mut().enumerate() {
            let mut values: [u128; CAMPAIGNS] =
                std::array::from_fn(|campaign| campaigns[campaign][version]);

            *result = median(&mut values);
        }
    }

    let baseline = consolidated[0][0] + consolidated[1][0];

    println!("\n=== MEDIANES CONSOLIDEES ===");
    println!("Version | P1 (us) | P2 (us) | Total (us) | Gain");

    for version in 0..5 {
        let p1 = consolidated[0][version];
        let p2 = consolidated[1][version];
        let total = p1 + p2;

        let gain = 100.0 * (1.0 - total as f64 / baseline as f64);

        println!(
            "V{} | {:.3} | {:.3} | {:.3} | {:.2} %",
            version + 1,
            p1 as f64 / 1000.0,
            p2 as f64 / 1000.0,
            total as f64 / 1000.0,
            gain,
        );
    }

    for (part, values) in consolidated.iter().enumerate() {
        let (version, time) = values
            .iter()
            .enumerate()
            .min_by_key(|(_, value)| *value)
            .unwrap();

        println!(
            "Gagnant P{} : V{} ({:.3} us)",
            part + 1,
            version + 1,
            *time as f64 / 1000.0,
        );
    }

    println!("\nMesures chronometrees : 15450");
    println!("Echauffements : 195");
}
