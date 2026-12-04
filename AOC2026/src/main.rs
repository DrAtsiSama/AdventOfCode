mod cli;
mod days;
mod utils;

use cli::{Cli, Part};
use days::{Day, Solver};
use std::env;
use std::process::ExitCode;
use utils::benchmark::{benchmark, format_duration, measure};
use utils::input::{read_input, resolve_input_path};

fn main() -> ExitCode {
    // Une erreur est affichée proprement dans le terminal
    // et renvoie un code de sortie non nul.
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Erreur : {error}");
            ExitCode::FAILURE
        }
    }
}

/// Point d'entrée de la logique applicative.
fn run() -> Result<(), String> {
    let cli = Cli::parse(env::args().skip(1))?;

    if cli.help {
        Cli::print_help();
        return Ok(());
    }

    println!("========================================");
    println!("        ADVENT OF CODE 2026 - RUST");
    println!("========================================");

    if cli.list {
        days::print_days();
        return Ok(());
    }

    if cli.all {
        if days::DAYS.is_empty() {
            println!("Aucune journée disponible.");
        }

        for day in days::DAYS {
            run_day(day, &cli)?;
        }

        return Ok(());
    }

    // Sélection d'une journée précise ou de la dernière
    // journée implémentée.
    let day = match cli.day {
        Some(number) => days::find_day(number)
            .ok_or_else(|| format!("Le jour {number:02} n'est pas implémenté."))?,
        None => match days::latest_day() {
            Some(day) => day,
            None => {
                println!("Aucune journée disponible.");
                return Ok(());
            }
        },
    };

    run_day(day, &cli)
}

/// Exécute les parties demandées pour une journée.
fn run_day(day: &Day, cli: &Cli) -> Result<(), String> {
    println!();
    println!("----------------------------------------");
    println!("Jour {:02} - {}", day.number, day.title);
    println!("----------------------------------------");

    println!(
        "Données : {}",
        if cli.example {
            "Exemple"
        } else {
            "Personnelles"
        }
    );

    // Conservation du dernier fichier chargé.
    // Les deux parties peuvent partager les mêmes données.
    let mut cached_input: Option<(std::path::PathBuf, String)> = None;

    for (number, solver) in [(1_u8, day.part1), (2_u8, day.part2)] {
        let selected = match cli.part {
            Part::One => number == 1,
            Part::Two => number == 2,
            Part::Both => true,
        };

        if !selected {
            continue;
        }

        let path = resolve_input_path(day.number, cli.example, number)?;

        let needs_read = cached_input
            .as_ref()
            .is_none_or(|(cached_path, _)| cached_path != &path);

        if needs_read {
            // La lecture reste mesurée séparément
            // du temps de résolution.
            let (input, duration) = measure(|| read_input(&path));

            println!("Fichier : {}", path.display());
            println!("Lecture : {}", format_duration(duration));

            cached_input = Some((path, input?));
        } else {
            println!("Fichier : {} (réutilisé)", path.display());
        }

        let (_, input) = cached_input.as_ref().ok_or("Aucune donnée chargée.")?;

        run_part(number, solver, input, cli.benchmark)?;
    }

    Ok(())
}

/// Exécute une partie en mode normal ou benchmark.
fn run_part(
    number: u8,
    solver: Solver,
    input: &str,
    benchmark_enabled: bool,
) -> Result<(), String> {
    println!();
    println!("Partie {number}");

    if benchmark_enabled {
        let (result, stats) = benchmark(|| solver(input))?;

        println!("  Résultat   : {result}");
        stats.print();
    } else {
        let (result, duration) = measure(|| solver(input));

        println!("  Résultat   : {}", result?);
        println!("  Temps      : {}", format_duration(duration));
    }

    Ok(())
}
