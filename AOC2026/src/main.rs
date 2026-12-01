mod cli;
mod days;
mod utils;

use cli::{Cli, Part};
use days::{Day, Solver};
use std::env;
use std::process::ExitCode;
use utils::benchmark::{benchmark, format_duration, measure};
use utils::input::read_input;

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

    // La lecture des données est mesurée séparément
    // afin de ne pas fausser le temps des algorithmes.
    let (input, duration) = measure(|| read_input(day.number, cli.example));

    let input = input?;

    println!("Lecture : {}", format_duration(duration));

    if matches!(cli.part, Part::One | Part::Both) {
        run_part(1, day.part1, &input, cli.benchmark)?;
    }

    if matches!(cli.part, Part::Two | Part::Both) {
        run_part(2, day.part2, &input, cli.benchmark)?;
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
