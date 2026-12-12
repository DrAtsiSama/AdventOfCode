#[path = "../days/day01/solution.rs"]
mod day01;

#[path = "../days/day02/solution.rs"]
mod day02;

#[path = "../days/day03/solution.rs"]
mod day03;
#[path = "../days/day04/solution.rs"]
mod day04;
#[path = "../days/day05/solution.rs"]
mod day05;
#[path = "../days/day06/solution.rs"]
mod day06;

#[path = "../days/day07/solution.rs"]
mod day07;

#[path = "../days/day08/solution.rs"]
mod day08;

#[path = "../days/day09/solution.rs"]
mod day09;

#[path = "../days/day10/solution.rs"]
mod day10;
#[path = "../days/day11/solution.rs"]
mod day11;

#[path = "../days/day12/solution.rs"]
mod day12;

/// Signature commune des fonctions de résolution.
pub type Solver = fn(&str) -> Result<String, String>;

/// Représentation d'une journée Advent of Code.
pub struct Day {
    pub number: u8,
    pub title: &'static str,
    pub part1: Solver,
    pub part2: Solver,
}

/// Registre des journées implémentées.
pub static DAYS: &[Day] = &[
    Day {
        number: 1,
        title: "Dusty Shed",
        part1: day01::part1,
        part2: day01::part2,
    },
    Day {
        number: 2,
        title: "Fulminating Farmland",
        part1: day02::part1,
        part2: day02::part2,
    },
    Day {
        number: 3,
        title: "Foggy Forest",
        part1: day03::part1,
        part2: day03::part2,
    },
    Day {
        number: 4,
        title: "Perilous Pier",
        part1: day04::part1,
        part2: day04::part2,
    },
    Day {
        number: 5,
        title: "Rhythmic Factory",
        part1: day05::part1,
        part2: day05::part2,
    },
    Day {
        number: 6,
        title: "Obscured Airfield",
        part1: day06::part1,
        part2: day06::part2,
    },
    Day {
        number: 7,
        title: "Lava Flows",
        part1: day07::part1,
        part2: day07::part2,
    },
    Day {
        number: 8,
        title: "Word Pass",
        part1: day08::part1,
        part2: day08::part2,
    },
    Day {
        number: 9,
        title: "Peaceful Parlor",
        part1: day09::part1,
        part2: day09::part2,
    },
    Day {
        number: 10,
        title: "Icy Expanse",
        part1: day10::part1,
        part2: day10::part2,
    },
    Day {
        number: 11,
        title: "Sprawling Warehouse",
        part1: day11::part1,
        part2: day11::part2,
    },
    Day {
        number: 12,
        title: "Unfathomable Workshop",
        part1: day12::part1,
        part2: day12::part2,
    },
];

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
