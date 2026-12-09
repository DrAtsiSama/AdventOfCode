#[path = "event.rs"]
pub(super) mod event;

// Day 09 - Peaceful Parlor
// V2 : grille contigue et connexions compactes.

use super::{parse_input, solve_part2_v1};

const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;
const ALL: u8 = 15;

const DIRECTIONS: [u8; 4] = [UP, RIGHT, DOWN, LEFT];
const SHAPES: [u8; 6] = [5, 10, 6, 12, 3, 9];

// Valeur speciale utilisee pour les obstacles.
const BLOCKED: u8 = 0xFF;

const fn trace_mask(tile: u8) -> Option<u8> {
    match tile {
        b'|' => Some(5),
        b'-' => Some(10),
        b'F' => Some(6),
        b'7' => Some(12),
        b'L' => Some(3),
        b'J' => Some(9),
        _ => None,
    }
}

const fn trace_cost(mask: u8) -> u64 {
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

const fn opposite(direction: u8) -> u8 {
    match direction {
        UP => DOWN,
        RIGHT => LEFT,
        DOWN => UP,
        LEFT => RIGHT,
        _ => 0,
    }
}

// Masque inferieur : connexions obligatoires.
// Masque superieur : connexions interdites.
const fn encode(open: u8, closed: u8) -> u8 {
    open | (closed << 4)
}

const fn opened(state: u8) -> u8 {
    state & ALL
}

const fn closed(state: u8) -> u8 {
    state >> 4
}

const fn unknown(state: u8) -> u8 {
    ALL & !(opened(state) | closed(state))
}

const fn complete(mask: u8) -> u8 {
    encode(mask, ALL ^ mask)
}

#[derive(Debug, Clone)]
struct Grid {
    width: usize,
    height: usize,
    cells: Vec<u8>,
    total: usize,
}

impl Grid {
    fn parse(input: &str) -> Result<Self, String> {
        // Reutilisation du parseur valide de la V1.
        let board = parse_input(input)?;
        let height = board.len();
        let width = board[0].len();

        let mut cells = Vec::with_capacity(width * height);
        let mut total = 0;

        for tile in board.into_iter().flatten() {
            if tile == b'#' {
                cells.push(BLOCKED);
            } else {
                total += 1;

                cells.push(trace_mask(tile).map_or(0, complete));
            }
        }

        Ok(Self {
            width,
            height,
            cells,
            total,
        })
    }

    fn neighbor(&self, index: usize, direction: u8) -> Option<usize> {
        match direction {
            UP if index >= self.width => Some(index - self.width),
            RIGHT if index % self.width + 1 < self.width => Some(index + 1),
            DOWN if index / self.width + 1 < self.height => Some(index + self.width),
            LEFT if !index.is_multiple_of(self.width) => Some(index - 1),
            _ => None,
        }
    }

    fn print_time(&self) -> u64 {
        let mut total = 0_u64;

        for (index, &state) in self.cells.iter().enumerate() {
            if state == BLOCKED || unknown(state) != 0 {
                continue;
            }

            let x = (index % self.width) as u64;
            let y = (index / self.width) as u64;

            total += trace_cost(opened(state)) * (1 + y + 1000 * x);
        }

        total
    }

    // P1 : seules les formes entierement determinees
    // sont propagees, comme dans la V1.
    fn local_constraints(&self, index: usize) -> (u8, u8) {
        let mut required = 0;
        let mut forbidden = 0;

        for direction in DIRECTIONS {
            match self.neighbor(index, direction) {
                Some(other) if self.cells[other] != BLOCKED => {
                    let state = self.cells[other];
                    let reverse = opposite(direction);

                    if opened(state) & reverse != 0 {
                        required |= direction;
                    }

                    if closed(state) & reverse != 0 {
                        forbidden |= direction;
                    }
                }
                _ => forbidden |= direction,
            }
        }

        (required, forbidden)
    }

    #[cfg(test)]
    fn propagate_shapes(&mut self) -> Result<bool, String> {
        let mut changed = false;

        for index in 0..self.cells.len() {
            if self.cells[index] != 0 {
                continue;
            }

            let (required, forbidden) = self.local_constraints(index);

            let mut candidate = 0;
            let mut count = 0;

            for shape in SHAPES {
                if shape & required == required && shape & forbidden == 0 {
                    candidate = shape;
                    count += 1;
                }
            }

            if count == 0 {
                return Err("Aucune forme compatible.".to_string());
            }

            if count == 1 {
                self.cells[index] = complete(candidate);
                changed = true;
            }
        }

        Ok(changed)
    }

    // Mise a jour locale d'une connexion.
    fn set_direction(
        &mut self,
        index: usize,
        direction: u8,
        is_open: bool,
    ) -> Result<bool, String> {
        let state = self.cells[index];

        if state == BLOCKED {
            return if is_open {
                Err("Connexion vers un obstacle.".to_string())
            } else {
                Ok(false)
            };
        }

        let bit = if is_open { direction } else { direction << 4 };

        let conflict = if is_open { direction << 4 } else { direction };

        if state & conflict != 0 {
            return Err("Connexion contradictoire.".to_string());
        }

        if state & bit != 0 {
            return Ok(false);
        }

        self.cells[index] |= bit;

        Ok(true)
    }

    // Mise a jour reciproque d'une arete.
    fn set_edge(&mut self, index: usize, direction: u8, is_open: bool) -> Result<bool, String> {
        let neighbor = self.neighbor(index, direction);

        if is_open
            && (self.cells[index] == BLOCKED
                || neighbor.is_none_or(|other| self.cells[other] == BLOCKED))
        {
            return Err("Connexion impossible.".to_string());
        }

        let mut changed = self.set_direction(index, direction, is_open)?;

        if let Some(other) = neighbor {
            changed |= self.set_direction(other, opposite(direction), is_open)?;
        }

        Ok(changed)
    }

    // P2 : initialiser les connexions reciproques,
    // les obstacles et les limites de la grille.
    fn initialize_edges(&mut self) -> Result<(), String> {
        for index in 0..self.cells.len() {
            if self.cells[index] == BLOCKED {
                continue;
            }

            for direction in DIRECTIONS {
                let state = self.cells[index];

                let unavailable = self
                    .neighbor(index, direction)
                    .is_none_or(|other| self.cells[other] == BLOCKED);

                if unavailable {
                    self.set_edge(index, direction, false)?;
                } else if opened(state) & direction != 0 {
                    self.set_edge(index, direction, true)?;
                } else if closed(state) & direction != 0 {
                    self.set_edge(index, direction, false)?;
                }
            }
        }

        Ok(())
    }

    #[cfg(test)]
    fn propagate_degrees(&mut self) -> Result<bool, String> {
        let mut changed = false;

        for index in 0..self.cells.len() {
            let state = self.cells[index];

            if state == BLOCKED {
                continue;
            }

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
                        changed |= self.set_edge(index, direction, is_open)?;
                    }
                }
            }
        }

        Ok(changed)
    }

    fn components(&self) -> Result<Components, String> {
        let mut components = Components::new(self.cells.len());

        for index in 0..self.cells.len() {
            let state = self.cells[index];

            if state == BLOCKED {
                continue;
            }

            for direction in [RIGHT, DOWN] {
                if opened(state) & direction == 0 {
                    continue;
                }

                let other = self
                    .neighbor(index, direction)
                    .ok_or("Connexion hors grille.")?;

                if !components.union(index, other) && components.size(index) != self.total {
                    return Err("Boucle prematuree.".to_string());
                }
            }
        }

        Ok(components)
    }

    #[cfg(test)]
    fn prevent_subcycles(&mut self) -> Result<bool, String> {
        let mut components = self.components()?;
        let mut changed = false;

        for index in 0..self.cells.len() {
            let state = self.cells[index];

            if state == BLOCKED {
                continue;
            }

            for direction in [RIGHT, DOWN] {
                if unknown(state) & direction == 0 {
                    continue;
                }

                let Some(other) = self.neighbor(index, direction) else {
                    continue;
                };

                if components.find(index) == components.find(other)
                    && components.size(index) < self.total
                {
                    changed |= self.set_edge(index, direction, false)?;
                }
            }
        }

        Ok(changed)
    }

    fn is_complete(&self) -> bool {
        self.cells
            .iter()
            .all(|&state| state == BLOCKED || unknown(state) == 0)
    }

    fn validate_complete(&self) -> Result<(), String> {
        if self.total == 0 || !self.is_complete() {
            return Err("Circuit incomplet.".to_string());
        }

        let mut components = self.components()?;

        for (index, &state) in self.cells.iter().enumerate() {
            if state == BLOCKED {
                continue;
            }

            if opened(state).count_ones() != 2 || opened(state) & closed(state) != 0 {
                return Err("Piste invalide.".to_string());
            }

            if components.size(index) != self.total {
                return Err("Circuit disjoint.".to_string());
            }

            for direction in DIRECTIONS {
                if opened(state) & direction == 0 {
                    continue;
                }

                let other = self
                    .neighbor(index, direction)
                    .ok_or("Connexion hors grille.")?;

                if opened(self.cells[other]) & opposite(direction) == 0 {
                    return Err("Connexion non reciproque.".to_string());
                }
            }
        }

        Ok(())
    }
}

struct Components {
    parent: Vec<usize>,
    sizes: Vec<usize>,
}

impl Components {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
            sizes: vec![1; count],
        }
    }

    fn find(&mut self, mut node: usize) -> usize {
        while self.parent[node] != node {
            self.parent[node] = self.parent[self.parent[node]];

            node = self.parent[node];
        }

        node
    }

    fn union(&mut self, a: usize, b: usize) -> bool {
        let mut a = self.find(a);
        let mut b = self.find(b);

        if a == b {
            return false;
        }

        if self.sizes[a] < self.sizes[b] {
            std::mem::swap(&mut a, &mut b);
        }

        self.parent[b] = a;
        self.sizes[a] += self.sizes[b];

        true
    }

    fn size(&mut self, node: usize) -> usize {
        let root = self.find(node);
        self.sizes[root]
    }
}

#[cfg(test)]
pub(super) fn solve_part1(input: &str) -> Result<u64, String> {
    let mut grid = Grid::parse(input)?;

    while grid.propagate_shapes()? {}

    Ok(grid.print_time())
}

// None signifie que la propagation seule ne suffit pas.
#[cfg(test)]
fn solve_part2_compact(input: &str) -> Result<Option<u64>, String> {
    let mut grid = Grid::parse(input)?;

    grid.initialize_edges()?;

    loop {
        let local = grid.propagate_degrees()?;
        let global = grid.prevent_subcycles()?;

        if !local && !global {
            break;
        }
    }

    if !grid.is_complete() {
        return Ok(None);
    }

    grid.validate_complete()?;

    Ok(Some(grid.print_time()))
}

#[cfg(test)]
pub(super) fn solve_part2(input: &str) -> Result<u64, String> {
    match solve_part2_compact(input)? {
        Some(result) => Ok(result),

        // Conserver la recherche generale de la V1.
        None => solve_part2_v1(input),
    }
}

#[cfg(test)]
#[path = "compact_tests.rs"]
mod tests;
