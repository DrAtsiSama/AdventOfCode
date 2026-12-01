use std::fs;
use std::path::PathBuf;

/// Construit le chemin vers les données d'une journée.
///
/// Le numéro est formaté sur deux caractères afin de
/// conserver une convention commune : day01, day02...
pub fn input_path(day: u8, example: bool) -> PathBuf {
    let filename = if example { "example.txt" } else { "input.txt" };

    PathBuf::from("days")
        .join(format!("day{day:02}"))
        .join(filename)
}

/// Charge les données d'une journée.
///
/// Le contenu est conservé tel quel : certains exercices
/// peuvent dépendre des espaces ou des retours à la ligne.
pub fn read_input(day: u8, example: bool) -> Result<String, String> {
    let path = input_path(day, example);

    fs::read_to_string(&path)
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
}
