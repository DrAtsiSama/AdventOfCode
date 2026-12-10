use super::*;
use std::hint::black_box;
use std::time::Instant;

const EXAMPLE: &str = include_str!("example.txt");
const PERSONAL: &str = include_str!("input.txt");

fn solve_version(input: &str, part: usize, version: usize) -> Result<u128, String> {
    match (part, version) {
        (1, 1) => solve_part1_v1(input),
        (2, 1) => solve_part2_v1(input),
        (1, 2..=5) => optimized::solve(input, version),
        (2, 2..=5) => broadcast::optimized::solve(input, version),
        _ => Err("Partie ou version inconnue".into()),
    }
}

fn compare(input: &str, part: usize) {
    let expected = solve_version(input, part, 1).ok();

    for version in 2..=5 {
        assert_eq!(
            solve_version(input, part, version).ok(),
            expected,
            "Partie {part}, version {version}, entree {input:?}"
        );
    }
}

#[test]
fn optimized_example_part1() {
    for version in 1..=5 {
        assert_eq!(solve_version(EXAMPLE, 1, version).unwrap(), 48_384);
    }
}

#[test]
fn optimized_example_part2() {
    for version in 1..=5 {
        assert_eq!(solve_version(EXAMPLE, 2, version).unwrap(), 11_424);
    }
}

#[test]
fn optimized_personal_part1() {
    for version in 1..=5 {
        assert_eq!(solve_version(PERSONAL, 1, version).unwrap(), 45_237_104_640);
    }
}

#[test]
fn optimized_personal_part2() {
    for version in 1..=5 {
        assert_eq!(solve_version(PERSONAL, 2, version).unwrap(), 949_939_200);
    }
}

#[test]
fn optimized_personal_regions() {
    for region in PERSONAL.trim().split("\n\n") {
        compare(region, 1);
        compare(region, 2);
    }
}

#[test]
fn optimized_small_grids() {
    for input in [
        "@S",
        "S@",
        "@...S",
        "@S#@..S",
        "@S#S@",
        "@.#.@\n.S#S.",
        "@#@\nS#S",
        "S#S\n@#@",
        "@.#@#@.\n.S#S#.S",
        "@..\n.#.\n..S",
        "@..\n...\n..S",
        "@#S\n.#.\n...",
        "...",
        "@S\n\n@..S",
    ] {
        compare(input, 1);
        compare(input, 2);
    }
}

#[test]
fn optimized_invalid_grids() {
    for input in ["", "@X", "@..", "@#S", "@@SS", "@S\n...", "@S#@@"] {
        compare(input, 1);
        compare(input, 2);
    }
}

#[test]
fn optimized_multiple_shelters() {
    for input in ["S@S", "S...@S", "@.S\n...\nS.."] {
        compare(input, 1);
        compare(input, 2);
    }
}

/// Enumeration de petits labyrinthes a deux robots.
/// Chaque resultat est compare au solveur historique.
#[test]
fn optimized_generated_pairs() {
    for first in 0_u8..16 {
        for second in 0_u8..16 {
            let mut rows = [
                vec![b'@', b'.', b'.', b'#', b'@', b'.', b'.'],
                vec![b'.', b'.', b'S', b'#', b'.', b'.', b'S'],
            ];

            for (offset, mask) in [(0, first), (4, second)] {
                for (bit, (y, x)) in [(0, (0, 1)), (1, (0, 2)), (2, (1, 0)), (3, (1, 1))] {
                    if mask & (1 << bit) != 0 {
                        rows[y][offset + x] = b'#';
                    }
                }
            }

            let input = rows
                .iter()
                .map(|row| std::str::from_utf8(row).unwrap())
                .collect::<Vec<_>>()
                .join("\n");

            compare(&input, 1);
            compare(&input, 2);
        }
    }
}

fn median(values: &mut [u128]) -> u128 {
    values.sort_unstable();

    let middle = values.len() / 2;

    if values.len().is_multiple_of(2) {
        (values[middle - 1] + values[middle]) / 2
    } else {
        values[middle]
    }
}

#[test]
#[ignore]
fn benchmark_day10_versions() {
    const CAMPAIGNS: usize = 3;

    let mut medians: Vec<Vec<Vec<u128>>> = vec![vec![Vec::new(); 5]; 2];

    let mut total_measures = 0;
    let mut total_warmups = 0;

    for campaign in 0..CAMPAIGNS {
        println!("\n=== CAMPAGNE {}/{} ===", campaign + 1, CAMPAIGNS);

        for part in 1..=2 {
            let (warmups, runs, expected) = if part == 1 {
                (10, 300, 45_237_104_640_u128)
            } else {
                (3, 30, 949_939_200_u128)
            };

            for offset in 0..5 {
                let version = (offset + campaign) % 5 + 1;

                for _ in 0..warmups {
                    let value =
                        black_box(solve_version(black_box(PERSONAL), part, version).unwrap());

                    assert_eq!(value, expected);
                }

                total_warmups += warmups;

                let mut samples = Vec::with_capacity(runs);

                for _ in 0..runs {
                    let started = Instant::now();

                    let value =
                        black_box(solve_version(black_box(PERSONAL), part, version).unwrap());

                    let elapsed = started.elapsed().as_nanos();

                    assert_eq!(value, expected);
                    samples.push(elapsed);
                }

                total_measures += runs;

                let middle = median(&mut samples);

                medians[part - 1][version - 1].push(middle);

                println!(
                    "P{} V{} | min {:>12.3} us | mediane {:>12.3} us | max {:>12.3} us",
                    part,
                    version,
                    samples[0] as f64 / 1000.0,
                    middle as f64 / 1000.0,
                    samples[runs - 1] as f64 / 1000.0,
                );
            }
        }
    }

    println!("\n=== MEDIANES CONSOLIDEES ===");

    let mut consolidated = [[0_u128; 5]; 2];

    for part in 0..2 {
        for version in 0..5 {
            consolidated[part][version] = median(&mut medians[part][version]);
        }
    }

    let baseline = consolidated[0][0] + consolidated[1][0];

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
        let (version, value) = values
            .iter()
            .enumerate()
            .min_by_key(|(_, value)| *value)
            .unwrap();

        println!(
            "GAGNANT P{} : V{} - {:.3} us",
            part + 1,
            version + 1,
            *value as f64 / 1000.0,
        );
    }

    println!("Mesures : {total_measures}");
    println!("Echauffements : {total_warmups}");
}
