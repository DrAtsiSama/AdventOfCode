use std::fs;
use std::path::{Path, PathBuf};

/// Construit le chemin du dossier d'une journée.
fn day_directory(day: u8) -> PathBuf {
    PathBuf::from("days").join(format!("day{day:02}"))
}

/// Construit le chemin vers les données communes.
fn input_path(day: u8, example: bool) -> PathBuf {
    let filename = if example { "example.txt" } else { "input.txt" };

    day_directory(day).join(filename)
}

/// Construit le chemin vers un exemple spécifique.
fn specific_example_path(day: u8, part: u8) -> PathBuf {
    day_directory(day).join(format!("example_part{part}.txt"))
}

/// Sélectionne les données adaptées à la partie demandée.
///
/// Les exemples spécifiques sont prioritaires.
/// En leur absence, l'exemple commun est utilisé.
pub fn resolve_input_path(day: u8, example: bool, part: u8) -> Result<PathBuf, String> {
    if !matches!(part, 1 | 2) {
        return Err(format!("Partie invalide : {part}."));
    }

    if example {
        let specific = specific_example_path(day, part);

        let exists = specific
            .try_exists()
            .map_err(|error| format!("Impossible de vérifier {} : {error}", specific.display()))?;

        if exists {
            return Ok(specific);
        }
    }

    Ok(input_path(day, example))
}

/// Charge les données depuis le chemin sélectionné.
///
/// Le contenu est conservé tel quel.
pub fn read_input(path: &Path) -> Result<String, String> {
    fs::read_to_string(path)
        .map_err(|error| format!("Impossible de lire {} : {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_input_path() {
        assert_eq!(input_path(1, false), PathBuf::from("days/day01/input.txt"));
    }

    #[test]
    fn example_input_path() {
        assert_eq!(input_path(1, true), PathBuf::from("days/day01/example.txt"));
    }

    #[test]
    fn double_digit_day_path() {
        assert_eq!(input_path(12, false), PathBuf::from("days/day12/input.txt"));
    }

    #[test]
    fn specific_part1_example_path() {
        assert_eq!(
            specific_example_path(4, 1),
            PathBuf::from("days/day04/example_part1.txt")
        );
    }

    #[test]
    fn specific_part2_example_path() {
        assert_eq!(
            specific_example_path(4, 2),
            PathBuf::from("days/day04/example_part2.txt")
        );
    }

    #[test]
    fn personal_input_is_shared() {
        let first = resolve_input_path(4, false, 1);
        let second = resolve_input_path(4, false, 2);

        assert_eq!(first, second);

        assert_eq!(first, Ok(PathBuf::from("days/day04/input.txt")));
    }

    #[test]
    fn fallback_to_shared_example() {
        assert_eq!(
            resolve_input_path(1, true, 1),
            Ok(PathBuf::from("days/day01/example.txt"))
        );
    }

    #[test]
    fn select_specific_part2_example() {
        assert_eq!(
            resolve_input_path(4, true, 2),
            Ok(PathBuf::from("days/day04/example_part2.txt"))
        );
    }

    #[test]
    fn fallback_to_shared_part1_example() {
        assert_eq!(
            resolve_input_path(4, true, 1),
            Ok(PathBuf::from("days/day04/example.txt"))
        );
    }

    #[test]
    fn reject_invalid_part() {
        assert!(resolve_input_path(4, true, 0).is_err());
        assert!(resolve_input_path(4, true, 3).is_err());
    }

    #[test]
    fn read_existing_example() {
        let path = resolve_input_path(4, true, 2).unwrap();

        let input = read_input(&path).unwrap();

        assert_eq!(input, include_str!("../../days/day04/example_part2.txt"));
    }

    #[test]
    fn reject_missing_file() {
        let path = PathBuf::from("days/day04/nonexistent_test_file.txt");

        assert!(read_input(&path).is_err());
    }
}
