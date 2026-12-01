/// Partie de l'exercice que l'utilisateur souhaite exécuter.
#[derive(Debug, PartialEq, Eq, Default)]
pub enum Part {
    One,
    Two,
    #[default]
    Both,
}

/// Configuration obtenue à partir des arguments du terminal.
#[derive(Debug, PartialEq, Eq, Default)]
pub struct Cli {
    pub day: Option<u8>,
    pub part: Part,
    pub all: bool,
    pub example: bool,
    pub benchmark: bool,
    pub list: bool,
    pub help: bool,
}

impl Cli {
    /// Analyse les arguments et vérifie leur validité.
    ///
    /// Result permet de retourner soit une configuration valide,
    /// soit un message expliquant l'erreur rencontrée.
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut cli = Self::default();
        let mut args = args.into_iter();

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--day" | "-d" => {
                    let value = args.next().ok_or("Une journée doit être renseignée.")?;

                    let day = value
                        .parse::<u8>()
                        .map_err(|_| "Numéro de journée invalide.")?;

                    if !(1..=25).contains(&day) {
                        return Err("La journée doit être comprise entre 1 et 25.".to_string());
                    }

                    cli.day = Some(day);
                }

                "--part" | "-p" => {
                    let value = args.next().ok_or("Une partie doit être renseignée.")?;

                    cli.part = match value.as_str() {
                        "1" => Part::One,
                        "2" => Part::Two,
                        _ => {
                            return Err("La partie doit être 1 ou 2.".to_string());
                        }
                    };
                }

                "--all" | "-a" => cli.all = true,
                "--example" | "-e" => cli.example = true,
                "--benchmark" | "-b" => cli.benchmark = true,
                "--list" | "-l" => cli.list = true,
                "--help" | "-h" => cli.help = true,

                _ => {
                    return Err(format!("Argument inconnu : {arg}"));
                }
            }
        }

        // Les deux modes de sélection sont incompatibles.
        if cli.all && cli.day.is_some() {
            return Err("--all et --day ne peuvent pas être utilisés ensemble.".to_string());
        }

        Ok(cli)
    }

    /// Affiche les commandes disponibles.
    pub fn print_help() {
        println!(
            "\
ADVENT OF CODE 2026 - Rust

UTILISATION :
    aoc2026 [OPTIONS]

OPTIONS :
    -d, --day <N>       Sélectionner une journée
    -p, --part <1|2>    Sélectionner une partie
    -a, --all           Exécuter toutes les journées
    -e, --example       Utiliser les données d'exemple
    -b, --benchmark     Activer le benchmark
    -l, --list          Lister les journées disponibles
    -h, --help          Afficher cette aide

Sans argument :
    Exécute la dernière journée disponible.
"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Transforme des arguments de test en chaînes Rust.
    fn parse(args: &[&str]) -> Result<Cli, String> {
        Cli::parse(args.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn default_configuration() {
        let cli = parse(&[]).unwrap();

        assert_eq!(cli.day, None);
        assert_eq!(cli.part, Part::Both);
        assert!(!cli.all);
    }

    #[test]
    fn select_day() {
        let cli = parse(&["--day", "1"]).unwrap();

        assert_eq!(cli.day, Some(1));
    }

    #[test]
    fn select_part() {
        let cli = parse(&["--part", "2"]).unwrap();

        assert_eq!(cli.part, Part::Two);
    }

    #[test]
    fn enable_example() {
        let cli = parse(&["--example"]).unwrap();

        assert!(cli.example);
    }

    #[test]
    fn enable_benchmark() {
        let cli = parse(&["--benchmark"]).unwrap();

        assert!(cli.benchmark);
    }

    #[test]
    fn select_all_days() {
        let cli = parse(&["--all"]).unwrap();

        assert!(cli.all);
    }

    #[test]
    fn reject_invalid_day() {
        assert!(parse(&["--day", "0"]).is_err());
        assert!(parse(&["--day", "26"]).is_err());
        assert!(parse(&["--day", "abc"]).is_err());
    }

    #[test]
    fn reject_invalid_part() {
        assert!(parse(&["--part", "3"]).is_err());
    }

    #[test]
    fn reject_missing_value() {
        assert!(parse(&["--day"]).is_err());
        assert!(parse(&["--part"]).is_err());
    }

    #[test]
    fn reject_unknown_argument() {
        assert!(parse(&["--unknown"]).is_err());
    }

    #[test]
    fn reject_conflicting_arguments() {
        assert!(parse(&["--all", "--day", "1"]).is_err());
    }

    #[test]
    fn support_short_arguments() {
        let cli = parse(&["-d", "1", "-p", "2", "-e"]).unwrap();

        assert_eq!(cli.day, Some(1));
        assert_eq!(cli.part, Part::Two);
        assert!(cli.example);
    }
}
