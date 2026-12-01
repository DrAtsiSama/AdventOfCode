/// Signature commune des fonctions de résolution.
///
/// Chaque fonction reçoit les données sous forme de texte
/// et retourne une réponse ou un message d'erreur.
pub type Solver = fn(&str) -> Result<String, String>;

/// Représentation d'une journée Advent of Code.
pub struct Day {
    pub number: u8,
    pub title: &'static str,
    pub part1: Solver,
    pub part2: Solver,
}

/// Registre des journées implémentées.
///
/// Chaque nouvelle journée sera ajoutée à cette liste.
pub static DAYS: &[Day] = &[];

/// Recherche une journée à partir de son numéro.
pub fn find_day(number: u8) -> Option<&'static Day> {
    DAYS.iter().find(|day| day.number == number)
}

/// Recherche la dernière journée disponible.
pub fn latest_day() -> Option<&'static Day> {
    DAYS.iter().max_by_key(|day| day.number)
}

/// Affiche toutes les journées enregistrées.
pub fn print_days() {
    println!("Journées disponibles :");

    if DAYS.is_empty() {
        println!("  Aucune journée implémentée.");
        return;
    }

    for day in DAYS {
        println!("  Jour {:02} - {}", day.number, day.title);
    }
}
