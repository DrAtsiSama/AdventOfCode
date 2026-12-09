// Day 09 - Peaceful Parlor
// V3 : propagation evenementielle.

use super::*;
use std::collections::VecDeque;

// ============================================================
// File de travail avec deduplication.
// ============================================================

struct WorkQueue {
    pending: VecDeque<usize>,
    queued: Vec<bool>,
}

impl WorkQueue {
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

#[derive(Debug, Default)]
struct Statistics {
    processed: usize,
    repaired: usize,
    global_passes: usize,
    subcycles_closed: usize,
}

// ============================================================
// Partie 1 : propagation des formes completes.
// ============================================================

fn deduce_shape(required: u8, forbidden: u8) -> Result<Option<u8>, String> {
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

fn repair_shapes(grid: &mut Grid, stats: &mut Statistics) -> Result<(), String> {
    let mut queue = WorkQueue::new(grid.cells.len());

    // Toutes les pistes endommagees doivent etre
    // examinees au moins une fois.
    for (index, &state) in grid.cells.iter().enumerate() {
        if state == 0 {
            queue.push(index);
        }
    }

    while let Some(index) = queue.pop() {
        if grid.cells[index] != 0 {
            continue;
        }

        stats.processed += 1;

        let (required, forbidden) = grid.local_constraints(index);

        let Some(shape) = deduce_shape(required, forbidden)? else {
            continue;
        };

        grid.cells[index] = complete(shape);
        stats.repaired += 1;

        // Seuls les voisins encore endommages peuvent
        // beneficier de cette nouvelle information.
        for direction in DIRECTIONS {
            if let Some(other) = grid.neighbor(index, direction)
                && grid.cells[other] == 0
            {
                queue.push(other);
            }
        }
    }

    Ok(())
}

pub(in super::super) fn solve_part1(input: &str) -> Result<u64, String> {
    let mut grid = Grid::parse(input)?;
    let mut stats = Statistics::default();

    repair_shapes(&mut grid, &mut stats)?;

    Ok(grid.print_time())
}

// ============================================================
// Partie 2 : propagation des connexions.
// ============================================================

fn update_edge(
    grid: &mut Grid,
    queue: &mut WorkQueue,
    index: usize,
    direction: u8,
    is_open: bool,
) -> Result<bool, String> {
    let other = grid.neighbor(index, direction);

    if !grid.set_edge(index, direction, is_open)? {
        return Ok(false);
    }

    // Toute modification d'une arete peut modifier
    // les contraintes de ses deux extremites.
    if grid.cells[index] != BLOCKED {
        queue.push(index);
    }

    if let Some(other) = other
        && grid.cells[other] != BLOCKED
    {
        queue.push(other);
    }

    Ok(true)
}

fn propagate_degrees(
    grid: &mut Grid,
    queue: &mut WorkQueue,
    stats: &mut Statistics,
) -> Result<(), String> {
    while let Some(index) = queue.pop() {
        let state = grid.cells[index];

        if state == BLOCKED {
            continue;
        }

        stats.processed += 1;

        let open = opened(state).count_ones();
        let pending = unknown(state);
        let possible = open + pending.count_ones();

        if open > 2 || possible < 2 {
            return Err("Degre impossible.".to_string());
        }

        let forced = if open == 2 {
            Some(false)
        } else if possible == 2 {
            Some(true)
        } else {
            None
        };

        if let Some(is_open) = forced {
            for direction in DIRECTIONS {
                if pending & direction != 0 {
                    update_edge(grid, queue, index, direction, is_open)?;
                }
            }
        }
    }

    Ok(())
}

// Phase globale : reconstruire les composantes,
// puis interdire les fermetures prematurees.
//
// Contrairement a la V2, les modifications alimentent
// directement la file de propagation locale.
fn prevent_subcycles(
    grid: &mut Grid,
    queue: &mut WorkQueue,
    stats: &mut Statistics,
) -> Result<bool, String> {
    let mut components = grid.components()?;
    let mut changed = false;

    stats.global_passes += 1;

    for index in 0..grid.cells.len() {
        if grid.cells[index] == BLOCKED {
            continue;
        }

        for direction in [RIGHT, DOWN] {
            if unknown(grid.cells[index]) & direction == 0 {
                continue;
            }

            let Some(other) = grid.neighbor(index, direction) else {
                continue;
            };

            if components.find(index) == components.find(other)
                && components.size(index) < grid.total
                && update_edge(grid, queue, index, direction, false)?
            {
                changed = true;
                stats.subcycles_closed += 1;
            }
        }
    }

    Ok(changed)
}

fn repair_circuit(grid: &mut Grid, stats: &mut Statistics) -> Result<bool, String> {
    if grid.total == 0 {
        return Err("Aucune piste a connecter.".to_string());
    }

    grid.initialize_edges()?;

    let mut queue = WorkQueue::new(grid.cells.len());

    // Initialisation des contraintes de degre.
    for (index, &state) in grid.cells.iter().enumerate() {
        if state != BLOCKED {
            queue.push(index);
        }
    }

    loop {
        // Epuiser toutes les deductions locales.
        propagate_degrees(grid, &mut queue, stats)?;

        if grid.is_complete() {
            grid.validate_complete()?;
            return Ok(true);
        }

        // Rechercher les nouvelles deductions globales.
        if !prevent_subcycles(grid, &mut queue, stats)? {
            // Point fixe incomplet : recherche necessaire.
            return Ok(false);
        }
    }
}

pub(in super::super) fn solve_part2(input: &str) -> Result<u64, String> {
    let mut grid = Grid::parse(input)?;
    let mut stats = Statistics::default();

    if repair_circuit(&mut grid, &mut stats)? {
        return Ok(grid.print_time());
    }

    // Recherche generale conservee depuis la V1.
    solve_part2_v1(input)
}

#[cfg(test)]
#[path = "event_tests.rs"]
mod tests;
