// Day 09 - Peaceful Parlor
// V1 P2 : propagation des connexions et circuit unique.

use super::{Board, parse_input, print_time, trace_mask};

const UNKNOWN: u8 = 0;
const OPEN: u8 = 1;
const CLOSED: u8 = 2;

const BITS: [u8; 4] = [1, 2, 4, 8];

#[derive(Debug, Default)]
pub(super) struct Statistics {
    pub(super) passes: usize,
    pub(super) branches: usize,
    pub(super) backtracks: usize,
    pub(super) max_depth: usize,
}

// Union-Find avec compression des chemins et fusion par taille.
struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
            size: vec![1; count],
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

        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }

        self.parent[b] = a;
        self.size[a] += self.size[b];

        true
    }

    fn component_size(&mut self, node: usize) -> usize {
        let root = self.find(node);
        self.size[root]
    }
}

// Une case possede quatre connexions : haut, droite, bas, gauche.
#[derive(Debug, Clone)]
struct Circuit {
    width: usize,
    height: usize,
    active: Vec<bool>,
    edges: Vec<[u8; 4]>,
    total: usize,
}

impl Circuit {
    fn neighbor(&self, node: usize, direction: usize) -> Option<usize> {
        let x = node % self.width;
        let y = node / self.width;

        match direction {
            0 if y > 0 => Some(node - self.width),
            1 if x + 1 < self.width => Some(node + 1),
            2 if y + 1 < self.height => Some(node + self.width),
            3 if x > 0 => Some(node - 1),
            _ => None,
        }
    }

    // Modifie simultanement les deux extremites d'une connexion.
    fn set_edge(&mut self, node: usize, direction: usize, state: u8) -> Result<bool, String> {
        let current = self.edges[node][direction];

        if current == state {
            return Ok(false);
        }

        if current != UNKNOWN {
            return Err("Connexion contradictoire.".to_string());
        }

        let neighbor = self.neighbor(node, direction);

        if let Some(other) = neighbor {
            let opposite = (direction + 2) % 4;
            let previous = self.edges[other][opposite];

            if previous != UNKNOWN && previous != state {
                return Err("Connexion non reciproque.".to_string());
            }

            if state == OPEN && !self.active[other] {
                return Err("Connexion vers un obstacle.".to_string());
            }

            self.edges[other][opposite] = state;
        } else if state == OPEN {
            return Err("Connexion hors de la grille.".to_string());
        }

        self.edges[node][direction] = state;

        Ok(true)
    }

    fn from_board(board: &Board) -> Result<Self, String> {
        let height = board.len();
        let width = board[0].len();
        let count = width * height;

        let active: Vec<bool> = board.iter().flatten().map(|&tile| tile != b'#').collect();

        let total = active.iter().filter(|&&value| value).count();

        if total == 0 {
            return Err("Aucune piste a connecter.".to_string());
        }

        let mut circuit = Self {
            width,
            height,
            active,
            edges: vec![[UNKNOWN; 4]; count],
            total,
        };

        // Interdire les connexions vers les obstacles et l'exterieur.
        for node in 0..count {
            for direction in 0..4 {
                let allowed = circuit.active[node]
                    && circuit
                        .neighbor(node, direction)
                        .is_some_and(|other| circuit.active[other]);

                if !allowed {
                    circuit.set_edge(node, direction, CLOSED)?;
                }
            }
        }

        // Appliquer les formes deja connues.
        for (node, &tile) in board.iter().flatten().enumerate() {
            if let Some(mask) = trace_mask(tile) {
                for (direction, bit) in BITS.iter().enumerate() {
                    let state = if mask & bit != 0 { OPEN } else { CLOSED };

                    circuit.set_edge(node, direction, state)?;
                }
            }
        }

        Ok(circuit)
    }

    // Propagation de la contrainte locale : exactement deux connexions.
    fn propagate_degrees(&mut self) -> Result<bool, String> {
        let mut changed = false;

        for node in 0..self.edges.len() {
            if !self.active[node] {
                continue;
            }

            let open = self.edges[node]
                .iter()
                .filter(|&&state| state == OPEN)
                .count();

            let unknown = self.edges[node]
                .iter()
                .filter(|&&state| state == UNKNOWN)
                .count();

            if open > 2 || open + unknown < 2 {
                return Err("Nombre de connexions impossible.".to_string());
            }

            let forced = if open == 2 {
                Some(CLOSED)
            } else if open + unknown == 2 {
                Some(OPEN)
            } else {
                None
            };

            if let Some(state) = forced {
                for direction in 0..4 {
                    if self.edges[node][direction] == UNKNOWN {
                        changed |= self.set_edge(node, direction, state)?;
                    }
                }
            }
        }

        Ok(changed)
    }

    // Reconstruire les composantes des connexions obligatoires.
    fn components(&self) -> Result<UnionFind, String> {
        let mut components = UnionFind::new(self.edges.len());

        for node in 0..self.edges.len() {
            if !self.active[node] {
                continue;
            }

            // Droite et bas uniquement : chaque arete est traitee une fois.
            for direction in [1, 2] {
                if self.edges[node][direction] != OPEN {
                    continue;
                }

                let other = self
                    .neighbor(node, direction)
                    .ok_or_else(|| "Connexion hors grille.".to_string())?;

                if !components.union(node, other) && components.component_size(node) != self.total {
                    return Err("Circuit ferme prematurement.".to_string());
                }
            }
        }

        Ok(components)
    }

    // Interdire les connexions qui fermeraient une boucle incomplete.
    fn prevent_subcycles(&mut self) -> Result<bool, String> {
        let mut components = self.components()?;
        let mut changed = false;

        for node in 0..self.edges.len() {
            if !self.active[node] {
                continue;
            }

            for direction in [1, 2] {
                if self.edges[node][direction] != UNKNOWN {
                    continue;
                }

                let Some(other) = self.neighbor(node, direction) else {
                    continue;
                };

                if components.find(node) == components.find(other)
                    && components.component_size(node) < self.total
                {
                    changed |= self.set_edge(node, direction, CLOSED)?;
                }
            }
        }

        Ok(changed)
    }

    // Verifier que les connexions encore possibles permettent
    // de rejoindre toutes les pistes.
    fn check_possible_connectivity(&self) -> Result<(), String> {
        let start = self
            .active
            .iter()
            .position(|&value| value)
            .ok_or_else(|| "Circuit vide.".to_string())?;

        let mut visited = vec![false; self.edges.len()];
        let mut stack = vec![start];

        visited[start] = true;

        let mut count = 0;

        while let Some(node) = stack.pop() {
            count += 1;

            for direction in 0..4 {
                if self.edges[node][direction] == CLOSED {
                    continue;
                }

                if let Some(other) = self.neighbor(node, direction)
                    && self.active[other]
                    && !visited[other]
                {
                    visited[other] = true;
                    stack.push(other);
                }
            }
        }

        if count != self.total {
            return Err("Circuit global impossible.".to_string());
        }

        Ok(())
    }

    fn propagate(&mut self, stats: &mut Statistics) -> Result<(), String> {
        loop {
            stats.passes += 1;

            let degrees = self.propagate_degrees()?;
            let subcycles = self.prevent_subcycles()?;

            if !degrees && !subcycles {
                break;
            }
        }

        self.check_possible_connectivity()
    }

    fn unresolved_edges(&self) -> usize {
        self.edges
            .iter()
            .map(|edges| usize::from(edges[1] == UNKNOWN) + usize::from(edges[2] == UNKNOWN))
            .sum()
    }

    // Choisir une case contrainte pour limiter le branchement.
    fn choose_edge(&self) -> Option<(usize, usize)> {
        let mut best = None;
        let mut best_score = usize::MAX;

        for (node, edges) in self.edges.iter().enumerate() {
            if !self.active[node] {
                continue;
            }

            let unknown = edges.iter().filter(|&&state| state == UNKNOWN).count();

            if unknown == 0 || unknown >= best_score {
                continue;
            }

            if let Some(direction) = edges.iter().position(|&state| state == UNKNOWN) {
                best = Some((node, direction));
                best_score = unknown;
            }
        }

        best
    }

    // Validation et conversion vers la representation originale.
    fn to_board(&self) -> Result<Board, String> {
        if self.unresolved_edges() != 0 {
            return Err("Circuit incomplet.".to_string());
        }

        let mut components = self.components()?;
        let mut board = vec![vec![b'#'; self.width]; self.height];

        for node in 0..self.edges.len() {
            if !self.active[node] {
                continue;
            }

            if components.component_size(node) != self.total {
                return Err("Plusieurs circuits distincts.".to_string());
            }

            let mut mask = 0_u8;

            for (direction, bit) in BITS.iter().enumerate() {
                if self.edges[node][direction] == OPEN {
                    mask |= bit;
                }
            }

            let tile = match mask {
                5 => b'|',
                10 => b'-',
                6 => b'F',
                12 => b'7',
                3 => b'L',
                9 => b'J',
                _ => return Err("Forme finale invalide.".to_string()),
            };

            board[node / self.width][node % self.width] = tile;
        }

        Ok(board)
    }
}

// Recherche avec retour arriere, uniquement si necessaire.
fn search(mut circuit: Circuit, stats: &mut Statistics, depth: usize) -> Result<Board, String> {
    stats.max_depth = stats.max_depth.max(depth);

    circuit.propagate(stats)?;

    let Some((node, direction)) = circuit.choose_edge() else {
        return circuit.to_board();
    };

    for state in [OPEN, CLOSED] {
        stats.branches += 1;

        let mut candidate = circuit.clone();

        if candidate.set_edge(node, direction, state).is_ok()
            && let Ok(board) = search(candidate, stats, depth + 1)
        {
            return Ok(board);
        }

        stats.backtracks += 1;
    }

    Err("Aucun circuit complet compatible.".to_string())
}

pub(super) fn solve_with_stats(input: &str) -> Result<(Board, Statistics), String> {
    let board = parse_input(input)?;
    let circuit = Circuit::from_board(&board)?;

    let mut stats = Statistics::default();
    let repaired = search(circuit, &mut stats, 0)?;

    Ok((repaired, stats))
}

pub(super) fn solve(input: &str) -> Result<u64, String> {
    let (board, _) = solve_with_stats(input)?;

    Ok(print_time(&board))
}

#[cfg(test)]
#[path = "circuit_tests.rs"]
mod tests;
