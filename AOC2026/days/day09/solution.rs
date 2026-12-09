#[path = "paths.rs"]
mod paths;

#[cfg(test)]
#[path = "compact.rs"]
mod compact;

#[path = "circuit.rs"]
mod circuit;

// Day 09 - Peaceful Parlor
// V1 : propagation locale par parcours successifs.

const UP: u8 = 0b0001;
const RIGHT: u8 = 0b0010;
const DOWN: u8 = 0b0100;
const LEFT: u8 = 0b1000;

const SHAPES: [(u8, u8); 6] = [
    (b'|', UP | DOWN),
    (b'-', LEFT | RIGHT),
    (b'F', DOWN | RIGHT),
    (b'7', DOWN | LEFT),
    (b'L', UP | RIGHT),
    (b'J', UP | LEFT),
];

#[cfg(test)]
const DIRECTIONS: [(u8, u8); 4] = [(UP, DOWN), (RIGHT, LEFT), (DOWN, UP), (LEFT, RIGHT)];

type Board = Vec<Vec<u8>>;

// Lecture et validation de la grille.
fn parse_input(input: &str) -> Result<Board, String> {
    let board: Board = input.lines().map(|line| line.as_bytes().to_vec()).collect();

    let width = board
        .first()
        .ok_or_else(|| "Grille vide.".to_string())?
        .len();

    if width == 0 {
        return Err("Largeur nulle.".to_string());
    }

    for (y, row) in board.iter().enumerate() {
        if row.len() != width {
            return Err(format!("Ligne {} non rectangulaire.", y + 1));
        }

        for (x, &tile) in row.iter().enumerate() {
            if !matches!(tile, b'#' | b'.' | b'|' | b'-' | b'F' | b'7' | b'L' | b'J') {
                return Err(format!("Caractere invalide en ({x}, {y})."));
            }
        }
    }

    Ok(board)
}

// Conversion d'une piste connue en masque de connexions.
fn trace_mask(tile: u8) -> Option<u8> {
    SHAPES
        .iter()
        .find(|&&(shape, _)| shape == tile)
        .map(|&(_, mask)| mask)
}

// Recuperation securisee d'un voisin.
#[cfg(test)]
fn neighbor(board: &Board, x: usize, y: usize, direction: u8) -> Option<u8> {
    let (nx, ny) = match direction {
        UP => (x, y.checked_sub(1)?),
        RIGHT => (x.checked_add(1)?, y),
        DOWN => (x, y.checked_add(1)?),
        LEFT => (x.checked_sub(1)?, y),
        _ => return None,
    };

    board.get(ny)?.get(nx).copied()
}

// Construction des masques obligatoires et interdits.
#[cfg(test)]
fn constraints(board: &Board, x: usize, y: usize) -> (u8, u8) {
    let mut required = 0;
    let mut forbidden = 0;

    for (direction, opposite) in DIRECTIONS {
        match neighbor(board, x, y, direction) {
            None | Some(b'#') => {
                forbidden |= direction;
            }
            Some(b'.') => {
                // Aucune information disponible.
            }
            Some(tile) => {
                if trace_mask(tile).is_some_and(|mask| mask & opposite != 0) {
                    required |= direction;
                } else {
                    forbidden |= direction;
                }
            }
        }
    }

    (required, forbidden)
}

// Recherche d'une forme compatible unique.
#[cfg(test)]
fn deduce_tile(required: u8, forbidden: u8) -> Result<Option<u8>, String> {
    let mut candidate = None;
    let mut count = 0;

    for (shape, mask) in SHAPES {
        if mask & required == required && mask & forbidden == 0 {
            candidate = Some(shape);
            count += 1;
        }
    }

    match count {
        0 => Err("Aucune forme compatible.".to_string()),
        1 => Ok(candidate),
        _ => Ok(None),
    }
}

// Un parcours complet avec mise a jour immediate des pistes.
#[cfg(test)]
fn repair_pass(board: &mut Board) -> Result<usize, String> {
    let mut repaired = 0;

    for y in 0..board.len() {
        for x in 0..board[y].len() {
            if board[y][x] != b'.' {
                continue;
            }

            let (required, forbidden) = constraints(board, x, y);

            let candidate = deduce_tile(required, forbidden)
                .map_err(|error| format!("{error} Position ({x}, {y})."))?;

            if let Some(tile) = candidate {
                board[y][x] = tile;
                repaired += 1;
            }
        }
    }

    Ok(repaired)
}

// Propagation jusqu'au point fixe.
#[cfg(test)]
fn repair_board(board: &mut Board) -> Result<usize, String> {
    let mut total = 0;

    loop {
        let repaired = repair_pass(board)?;

        total += repaired;

        if repaired == 0 {
            return Ok(total);
        }
    }
}

// Temps d'impression de base, en microsecondes.
fn base_print_time(tile: u8) -> u64 {
    match tile {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    }
}

// Somme des temps d'impression ponderes par la position.
fn print_time(board: &Board) -> u64 {
    let mut total = 0_u64;

    for (y, row) in board.iter().enumerate() {
        for (x, &tile) in row.iter().enumerate() {
            let factor = 1 + y as u64 + 1000 * x as u64;
            total += base_print_time(tile) * factor;
        }
    }

    total
}

#[cfg(test)]
fn solve_part1_v1(input: &str) -> Result<u64, String> {
    let mut board = parse_input(input)?;

    repair_board(&mut board)?;

    Ok(print_time(&board))
}

pub fn part1(input: &str) -> Result<String, String> {
    solve_part1_v5(input).map(|result| result.to_string())
}

fn solve_part2_v1(input: &str) -> Result<u64, String> {
    circuit::solve(input)
}

pub fn part2(input: &str) -> Result<String, String> {
    solve_part2_v4(input).map(|result| result.to_string())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[cfg(test)]
fn solve_part1_v2(input: &str) -> Result<u64, String> {
    compact::solve_part1(input)
}

#[cfg(test)]
fn solve_part2_v2(input: &str) -> Result<u64, String> {
    compact::solve_part2(input)
}

#[cfg(test)]
fn solve_part1_v3(input: &str) -> Result<u64, String> {
    compact::event::solve_part1(input)
}

#[cfg(test)]
fn solve_part2_v3(input: &str) -> Result<u64, String> {
    compact::event::solve_part2(input)
}

#[cfg(test)]
fn solve_part1_v4(input: &str) -> Result<u64, String> {
    paths::solve_part1(input)
}

fn solve_part2_v4(input: &str) -> Result<u64, String> {
    paths::solve_part2(input)
}

fn solve_part1_v5(input: &str) -> Result<u64, String> {
    paths::fast::solve_part1(input)
}

#[cfg(test)]
fn solve_part2_v5(input: &str) -> Result<u64, String> {
    paths::fast::solve_part2(input)
}

#[cfg(test)]
#[path = "benchmark.rs"]
mod benchmark;
