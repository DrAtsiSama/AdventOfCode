#[path = "fast.rs"]
pub(super) mod fast;

// Day 09 - Peaceful Parlor
// V4 : grille bordee et fusion incrementale des chemins.

use super::solve_part2_v1;
use std::collections::VecDeque;

const ALL: u8 = 15;
const BLOCKED: u8 = 255;

const BITS: [u8; 4] = [1, 2, 4, 8];
const SHAPES: [u8; 6] = [5, 10, 6, 12, 3, 9];

fn tile_mask(tile: u8) -> Result<u8, String> {
    match tile {
        b'.' => Ok(0),
        b'#' => Ok(BLOCKED),
        b'|' => Ok(5),
        b'-' => Ok(10),
        b'F' => Ok(6),
        b'7' => Ok(12),
        b'L' => Ok(3),
        b'J' => Ok(9),
        _ => Err("Caractere invalide.".to_string()),
    }
}

fn cost(mask: u8) -> u64 {
    match mask {
        5 => 2,
        10 => 3,
        6 => 5,
        12 => 7,
        3 => 11,
        9 => 13,
        _ => 0,
    }
}

#[derive(Clone)]
struct Grid {
    width: usize,
    height: usize,
    stride: usize,
    cells: Vec<u8>,
    total: usize,
}

impl Grid {
    fn parse(input: &str) -> Result<Self, String> {
        let width = input.lines().next().ok_or("Grille vide.")?.len();

        if width == 0 {
            return Err("Grille vide.".to_string());
        }

        let stride = width + 2;
        let mut cells = vec![BLOCKED; stride];

        let mut height = 0;
        let mut total = 0;

        for line in input.lines() {
            if line.len() != width {
                return Err("Grille non rectangulaire.".to_string());
            }

            cells.push(BLOCKED);

            for tile in line.bytes() {
                let mask = tile_mask(tile)?;

                if mask != BLOCKED {
                    total += 1;
                }

                cells.push(mask);
            }

            cells.push(BLOCKED);
            height += 1;
        }

        cells.resize(cells.len() + stride, BLOCKED);

        Ok(Self {
            width,
            height,
            stride,
            cells,
            total,
        })
    }

    fn neighbors(&self, index: usize) -> [usize; 4] {
        [
            index - self.stride,
            index + 1,
            index + self.stride,
            index - 1,
        ]
    }

    fn print_time(&self, masks: &[u8]) -> u64 {
        let mut total = 0;

        for y in 0..self.height {
            let start = (y + 1) * self.stride + 1;

            for (x, &mask) in masks[start..start + self.width].iter().enumerate() {
                total += cost(mask) * (1 + y as u64 + 1000 * x as u64);
            }
        }

        total
    }
}

// ============================================================
// File de propagation.
// ============================================================

struct Queue {
    pending: VecDeque<usize>,
    queued: Vec<bool>,
}

impl Queue {
    fn new(count: usize) -> Self {
        Self {
            pending: VecDeque::with_capacity(count),
            queued: vec![false; count],
        }
    }

    fn push(&mut self, index: usize) {
        if !self.queued[index] {
            self.queued[index] = true;
            self.pending.push_back(index);
        }
    }

    fn pop(&mut self) -> Option<usize> {
        let index = self.pending.pop_front()?;
        self.queued[index] = false;
        Some(index)
    }
}

#[derive(Default)]
struct Statistics {
    processed: usize,
    #[cfg(test)]
    repaired: usize,
    merges: usize,
    prevented: usize,
}

// ============================================================
// Partie 1 : propagation sur grille bordee.
// ============================================================

#[cfg(test)]
fn deduce(required: u8, forbidden: u8) -> Result<Option<u8>, String> {
    let mut candidate = None;

    for shape in SHAPES {
        if shape & required != required || shape & forbidden != 0 {
            continue;
        }

        if candidate.is_some() {
            return Ok(None);
        }

        candidate = Some(shape);
    }

    candidate
        .map(Some)
        .ok_or_else(|| "Aucune forme compatible.".to_string())
}

#[cfg(test)]
fn repair_shapes(grid: &mut Grid, stats: &mut Statistics) -> Result<(), String> {
    let mut queue = Queue::new(grid.cells.len());

    for (index, &mask) in grid.cells.iter().enumerate() {
        if mask == 0 {
            queue.push(index);
        }
    }

    while let Some(index) = queue.pop() {
        if grid.cells[index] != 0 {
            continue;
        }

        stats.processed += 1;

        let mut required = 0;
        let mut forbidden = 0;

        let neighbors = grid.neighbors(index);

        for (direction, &other) in neighbors.iter().enumerate() {
            let mask = grid.cells[other];

            if mask == 0 {
                continue;
            }

            let bit = BITS[direction];
            let reverse = BITS[(direction + 2) % 4];

            if mask == BLOCKED || mask & reverse == 0 {
                forbidden |= bit;
            } else {
                required |= bit;
            }
        }

        let Some(shape) = deduce(required, forbidden)? else {
            continue;
        };

        grid.cells[index] = shape;
        stats.repaired += 1;

        for other in neighbors {
            if grid.cells[other] == 0 {
                queue.push(other);
            }
        }
    }

    Ok(())
}

#[cfg(test)]
pub(super) fn solve_part1(input: &str) -> Result<u64, String> {
    let mut grid = Grid::parse(input)?;
    let mut stats = Statistics::default();

    repair_shapes(&mut grid, &mut stats)?;

    Ok(grid.print_time(&grid.cells))
}

// ============================================================
// Gestion des chemins.
// Les informations ne sont valides qu'aux extremites.
// ============================================================

struct Paths {
    opposite: Vec<usize>,
    sizes: Vec<usize>,
}

impl Paths {
    fn new(count: usize) -> Self {
        Self {
            opposite: (0..count).collect(),
            sizes: vec![1; count],
        }
    }

    fn join(
        &mut self,
        a: usize,
        b: usize,
        total: usize,
    ) -> Result<Option<(usize, usize, usize)>, String> {
        let left = self.opposite[a];
        let right = self.opposite[b];

        // Les deux extremites appartiennent deja
        // au meme chemin : fermeture d'un cycle.
        if left == b {
            if self.sizes[a] != total {
                return Err("Circuit ferme prematurement.".to_string());
            }

            return Ok(None);
        }

        let size = self.sizes[a] + self.sizes[b];

        self.opposite[left] = right;
        self.opposite[right] = left;

        self.sizes[left] = size;
        self.sizes[right] = size;

        Ok(Some((left, right, size)))
    }
}

// ============================================================
// Partie 2 : connexions et chemins incrementaux.
// ============================================================

struct Circuit {
    grid: Grid,
    open: Vec<u8>,
    closed: Vec<u8>,
    paths: Paths,
    queue: Queue,
    stats: Statistics,
}

impl Circuit {
    fn new(grid: Grid) -> Self {
        let count = grid.cells.len();

        Self {
            grid,
            open: vec![0; count],
            closed: vec![0; count],
            paths: Paths::new(count),
            queue: Queue::new(count),
            stats: Statistics::default(),
        }
    }

    fn direction_between(&self, a: usize, b: usize) -> Option<usize> {
        self.grid.neighbors(a).iter().position(|&other| other == b)
    }

    fn close_edge(&mut self, index: usize, direction: usize) -> Result<bool, String> {
        let bit = BITS[direction];

        if self.open[index] & bit != 0 {
            return Err("Connexion contradictoire.".to_string());
        }

        if self.closed[index] & bit != 0 {
            return Ok(false);
        }

        self.closed[index] |= bit;
        self.queue.push(index);

        let other = self.grid.neighbors(index)[direction];

        if self.grid.cells[other] != BLOCKED {
            let reverse = BITS[(direction + 2) % 4];

            if self.open[other] & reverse != 0 {
                return Err("Connexion contradictoire.".to_string());
            }

            self.closed[other] |= reverse;
            self.queue.push(other);
        }

        Ok(true)
    }

    fn open_edge(&mut self, index: usize, direction: usize) -> Result<bool, String> {
        let bit = BITS[direction];
        let reverse = BITS[(direction + 2) % 4];

        let other = self.grid.neighbors(index)[direction];

        if self.grid.cells[other] == BLOCKED {
            return Err("Connexion vers un obstacle.".to_string());
        }

        if self.closed[index] & bit != 0 || self.closed[other] & reverse != 0 {
            return Err("Connexion contradictoire.".to_string());
        }

        if self.open[index] & bit != 0 {
            return Ok(false);
        }

        // Les sommets de degre deux ne sont plus
        // des extremites disponibles.
        if self.open[index].count_ones() >= 2 || self.open[other].count_ones() >= 2 {
            return Err("Degre impossible.".to_string());
        }

        let merged = self.paths.join(index, other, self.grid.total)?;

        self.open[index] |= bit;
        self.open[other] |= reverse;

        self.queue.push(index);
        self.queue.push(other);

        if let Some((left, right, size)) = merged {
            self.stats.merges += 1;

            // Interdire immediatement la fermeture
            // d'un chemin qui ne couvre pas la grille.
            if size < self.grid.total
                && let Some(direction) = self.direction_between(left, right)
                && self.open[left] & BITS[direction] == 0
                && self.close_edge(left, direction)?
            {
                self.stats.prevented += 1;
            }
        }

        Ok(true)
    }

    fn initialize(&mut self) -> Result<(), String> {
        if self.grid.total == 0 {
            return Err("Aucune piste a connecter.".to_string());
        }

        // Initialiser toutes les interdictions avant
        // d'ajouter les connexions obligatoires.
        for index in 0..self.grid.cells.len() {
            let mask = self.grid.cells[index];

            if mask == BLOCKED {
                continue;
            }

            self.queue.push(index);

            let neighbors = self.grid.neighbors(index);

            for (direction, &other) in neighbors.iter().enumerate() {
                if self.grid.cells[other] == BLOCKED || (mask != 0 && mask & BITS[direction] == 0) {
                    self.close_edge(index, direction)?;
                }
            }
        }

        // Ajouter les pistes connues aux chemins.
        for index in 0..self.grid.cells.len() {
            let mask = self.grid.cells[index];

            if mask == 0 || mask == BLOCKED {
                continue;
            }

            for (direction, &bit) in BITS.iter().enumerate() {
                if mask & bit != 0 {
                    self.open_edge(index, direction)?;
                }
            }
        }

        Ok(())
    }

    fn propagate(&mut self) -> Result<(), String> {
        while let Some(index) = self.queue.pop() {
            self.stats.processed += 1;

            let open = self.open[index].count_ones();

            let pending = ALL & !(self.open[index] | self.closed[index]);

            let possible = open + pending.count_ones();

            if open > 2 || possible < 2 {
                return Err("Degre impossible.".to_string());
            }

            if open == 2 {
                for (direction, &bit) in BITS.iter().enumerate() {
                    if pending & bit != 0 {
                        self.close_edge(index, direction)?;
                    }
                }
            } else if possible == 2 {
                for (direction, &bit) in BITS.iter().enumerate() {
                    if pending & bit != 0 {
                        self.open_edge(index, direction)?;
                    }
                }
            }
        }

        Ok(())
    }

    fn is_complete(&self) -> bool {
        self.grid
            .cells
            .iter()
            .zip(&self.open)
            .all(|(&tile, &mask)| tile == BLOCKED || mask.count_ones() == 2)
    }

    // Validation finale independante de la structure Paths.
    // Parcourir le circuit et verifier qu'il couvre toutes
    // les pistes, sans utiliser Union-Find.
    fn validate_complete(&self) -> Result<(), String> {
        if !self.is_complete() {
            return Err("Circuit incomplet.".to_string());
        }

        let start = self
            .grid
            .cells
            .iter()
            .position(|&tile| tile != BLOCKED)
            .ok_or("Circuit vide.")?;

        let mut visited = vec![false; self.grid.cells.len()];
        let mut stack = vec![start];

        visited[start] = true;

        let mut count = 0;

        while let Some(index) = stack.pop() {
            count += 1;

            let mask = self.open[index];
            let original = self.grid.cells[index];

            if original != 0 && original != mask {
                return Err("Piste connue modifiee.".to_string());
            }

            for (direction, &other) in self.grid.neighbors(index).iter().enumerate() {
                if mask & BITS[direction] == 0 {
                    continue;
                }

                let reverse = BITS[(direction + 2) % 4];

                if self.grid.cells[other] == BLOCKED || self.open[other] & reverse == 0 {
                    return Err("Connexion invalide.".to_string());
                }

                if !visited[other] {
                    visited[other] = true;
                    stack.push(other);
                }
            }
        }

        if count != self.grid.total {
            return Err("Circuit disjoint.".to_string());
        }

        Ok(())
    }
}

fn solve_compact(input: &str) -> Result<Option<u64>, String> {
    let grid = Grid::parse(input)?;
    let mut circuit = Circuit::new(grid);

    circuit.initialize()?;
    circuit.propagate()?;

    if !circuit.is_complete() {
        return Ok(None);
    }

    circuit.validate_complete()?;

    Ok(Some(circuit.grid.print_time(&circuit.open)))
}

pub(super) fn solve_part2(input: &str) -> Result<u64, String> {
    match solve_compact(input)? {
        Some(result) => Ok(result),
        None => solve_part2_v1(input),
    }
}

#[cfg(test)]
#[path = "paths_tests.rs"]
mod tests;
