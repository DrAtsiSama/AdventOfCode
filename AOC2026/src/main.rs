mod cli;
mod days;

use cli::{Cli, Part};
use days::Day;
use std::env;
use std::fs;
use std::process::ExitCode;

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
    // Le premier argument correspond au nom de l'exécutable.
    // Nous l'ignorons pour ne conserver que les options.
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
    // journée implémentée si aucun numéro n'est renseigné.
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
    println!("Jour {:02} - {}", day.number, day.title);

    let filename = if cli.example {
        "example.txt"
    } else {
        "input.txt"
    };

    let path = format!("days/day{:02}/{filename}", day.number);

    // Les données sont chargées une seule fois.
    let input = fs::read_to_string(&path)
        .map_err(|error| format!("Impossible de lire {path} : {error}"))?;

    if cli.benchmark {
        println!("Benchmark : prévu pour l'étape 4.");
    }

    if matches!(cli.part, Part::One | Part::Both) {
        println!("Partie 1 : {}", (day.part1)(&input)?);
    }

    if matches!(cli.part, Part::Two | Part::Both) {
        println!("Partie 2 : {}", (day.part2)(&input)?);
    }

    Ok(())
}
