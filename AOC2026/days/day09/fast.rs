// Day 09 - Peaceful Parlor
// V5 : tables precalculees et propagation directe.

use super::*;

const IMPOSSIBLE: u8 = 255;

const COSTS: [u64; 16] = [0, 0, 0, 11, 0, 2, 5, 0, 0, 13, 3, 0, 7, 0, 0, 0];

const REVERSE: [u8; 4] = [4, 8, 1, 2];

// ============================================================
// Table de deduction generee a la compilation.
// ============================================================

const fn build_deduction_table() -> [u8; 256] {
    let mut table = [IMPOSSIBLE; 256];
    let mut index = 0;

    while index < 256 {
        let required = (index as u8) & ALL;
        let forbidden = (index as u8) >> 4;

        let mut count = 0;
        let mut candidate = 0;
        let mut shape_index = 0;

        while shape_index < SHAPES.len() {
            let shape = SHAPES[shape_index];

            if shape & required == required && shape & forbidden == 0 {
                count += 1;
                candidate = shape;
            }

            shape_index += 1;
        }

        table[index] = if count == 0 {
            IMPOSSIBLE
        } else if count == 1 {
            candidate
        } else {
            0
        };

        index += 1;
    }

    table
}

const DEDUCTION: [u8; 256] = build_deduction_table();

fn shape_from_constraints(state: u8) -> Result<u8, String> {
    let shape = DEDUCTION[state as usize];

    if shape == IMPOSSIBLE {
        Err("Aucune forme compatible.".to_string())
    } else {
        Ok(shape)
    }
}

fn contribution(mask: u8, factor: u64) -> u64 {
    if mask <= ALL {
        COSTS[mask as usize] * factor
    } else {
        0
    }
}

// ============================================================
// Partie 1 : propagation directe des contraintes.
// ============================================================

struct LocalSolver {
    grid: Grid,
    constraints: Vec<u8>,
    factors: Vec<u64>,
    pending: Vec<usize>,
    total: u64,
    repaired: usize,
    processed: usize,
}

impl LocalSolver {
    fn new(grid: Grid) -> Self {
        let count = grid.cells.len();

        Self {
            grid,
            constraints: vec![0; count],
            factors: vec![0; count],
            pending: Vec::with_capacity(count),
            total: 0,
            repaired: 0,
            processed: 0,
        }
    }

    fn initialize(&mut self) {
        for y in 0..self.grid.height {
            let start = (y + 1) * self.grid.stride + 1;

            for x in 0..self.grid.width {
                let index = start + x;
                let mask = self.grid.cells[index];

                let factor = 1 + y as u64 + 1000 * x as u64;

                self.factors[index] = factor;

                if mask != 0 {
                    self.total += contribution(mask, factor);
                    continue;
                }

                let mut state = 0;

                for (direction, other) in self.grid.neighbors(index).into_iter().enumerate() {
                    let neighbor = self.grid.cells[other];

                    if neighbor == 0 {
                        continue;
                    }

                    let bit = BITS[direction];

                    if neighbor != BLOCKED && neighbor & REVERSE[direction] != 0 {
                        state |= bit;
                    } else {
                        state |= bit << 4;
                    }
                }

                self.constraints[index] = state;

                // Ne traiter que les formes determinables
                // ou les contradictions.
                if DEDUCTION[state as usize] != 0 {
                    self.pending.push(index);
                }
            }
        }
    }

    fn propagate(&mut self) -> Result<(), String> {
        while let Some(index) = self.pending.pop() {
            // Les doublons sont autorises, mais ignores
            // si la piste a deja ete reparee.
            if self.grid.cells[index] != 0 {
                continue;
            }

            self.processed += 1;

            let shape = shape_from_constraints(self.constraints[index])?;

            if shape == 0 {
                continue;
            }

            self.grid.cells[index] = shape;
            self.repaired += 1;

            self.total += contribution(shape, self.factors[index]);

            for (direction, other) in self.grid.neighbors(index).into_iter().enumerate() {
                if self.grid.cells[other] != 0 {
                    continue;
                }

                let reverse = REVERSE[direction];

                let constraint = if shape & BITS[direction] != 0 {
                    reverse
                } else {
                    reverse << 4
                };

                self.constraints[other] |= constraint;

                if DEDUCTION[self.constraints[other] as usize] != 0 {
                    self.pending.push(other);
                }
            }
        }

        Ok(())
    }
}

pub(in super::super) fn solve_part1(input: &str) -> Result<u64, String> {
    let grid = Grid::parse(input)?;
    let mut solver = LocalSolver::new(grid);

    solver.initialize();
    solver.propagate()?;

    Ok(solver.total)
}

// ============================================================
// Partie 2 : validation par parcours du cycle.
// ============================================================

#[cfg(test)]
fn validate_cycle(circuit: &Circuit) -> Result<(), String> {
    let grid = &circuit.grid;

    if !circuit.is_complete() {
        return Err("Circuit incomplet.".to_string());
    }

    let start = grid
        .cells
        .iter()
        .position(|&mask| mask != BLOCKED)
        .ok_or("Circuit vide.")?;

    let mut previous = usize::MAX;
    let mut current = start;
    let mut count = 0;

    loop {
        count += 1;

        if count > grid.total {
            return Err("Circuit invalide.".to_string());
        }

        let mask = circuit.open[current];
        let original = grid.cells[current];

        if mask.count_ones() != 2 {
            return Err("Degre invalide.".to_string());
        }

        if original != 0 && original != mask {
            return Err("Piste connue modifiee.".to_string());
        }

        let mut next = None;

        for (direction, other) in grid.neighbors(current).into_iter().enumerate() {
            if mask & BITS[direction] == 0 {
                continue;
            }

            if grid.cells[other] == BLOCKED || circuit.open[other] & REVERSE[direction] == 0 {
                return Err("Connexion invalide.".to_string());
            }

            if other != previous {
                next = Some(other);
            }
        }

        let next = next.ok_or("Circuit interrompu.")?;

        if next == start {
            if count == grid.total {
                return Ok(());
            }

            return Err("Circuit ferme prematurement.".to_string());
        }

        previous = current;
        current = next;
    }
}

#[cfg(test)]
fn fast_print_time(grid: &Grid, masks: &[u8]) -> u64 {
    let mut total = 0;

    for y in 0..grid.height {
        let start = (y + 1) * grid.stride + 1;
        let mut factor = 1 + y as u64;

        for &mask in &masks[start..start + grid.width] {
            total += contribution(mask, factor);
            factor += 1000;
        }
    }

    total
}

#[cfg(test)]
fn solve_compact(input: &str) -> Result<Option<u64>, String> {
    let grid = Grid::parse(input)?;
    let mut circuit = Circuit::new(grid);

    circuit.initialize()?;
    circuit.propagate()?;

    if !circuit.is_complete() {
        return Ok(None);
    }

    validate_cycle(&circuit)?;

    Ok(Some(fast_print_time(&circuit.grid, &circuit.open)))
}

#[cfg(test)]
pub(in super::super) fn solve_part2(input: &str) -> Result<u64, String> {
    match solve_compact(input)? {
        Some(result) => Ok(result),
        None => solve_part2_v1(input),
    }
}

#[cfg(test)]
#[path = "fast_tests.rs"]
mod tests;
