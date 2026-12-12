use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

use super::graph::Side;
use super::{parser, recursive};

type Weight = u128;
type Matrix = [[Weight; 4]; 4];

const INF: Weight = Weight::MAX;

const N: usize = 0;
const E: usize = 1;
const S: usize = 2;
const W: usize = 3;

const PAIRS: [(usize, usize); 6] = [(N, E), (N, S), (N, W), (E, S), (E, W), (S, W)];

fn empty_matrix() -> Matrix {
    let mut matrix = [[INF; 4]; 4];

    for (i, row) in matrix.iter_mut().enumerate() {
        row[i] = 0;
    }

    matrix
}

fn add(a: Weight, b: Weight) -> Weight {
    a.saturating_add(b)
}

fn side_index(side: Side) -> usize {
    match side {
        Side::North => N,
        Side::East => E,
        Side::South => S,
        Side::West => W,
    }
}

/// Representation numerique des modeles.
struct Model {
    size: usize,
    root: usize,
    layouts: Vec<Vec<usize>>,
    matrices: Vec<Matrix>,
}

impl Model {
    fn parse(input: &str) -> Result<Option<Self>, String> {
        let rooms = parser::parse(input)?;
        let names: Vec<_> = rooms.keys().copied().collect();
        let size = rooms[&'T'].recursive.len();

        // Les optimisations supposent des portes centrees
        // et distinctes.
        if size < 3 || size % 2 == 0 {
            return Ok(None);
        }

        let root = names.binary_search(&'T').map_err(|_| "Salle T absente")?;

        let mut layouts = Vec::new();
        let mut matrices = Vec::new();

        for name in &names {
            let room = &rooms[name];

            let layout = room
                .recursive
                .iter()
                .flatten()
                .map(|name| {
                    names
                        .binary_search(name)
                        .map_err(|_| "Salle inconnue".to_string())
                })
                .collect::<Result<Vec<_>, _>>()?;

            layouts.push(layout);

            let graph = recursive::mundane_graph(&room.mundane)?;

            let mut ports = [None; 4];

            for (&(side, offset), &node) in &graph.ports {
                let index = side_index(side);

                if offset != (size / 2) as u128 || ports[index].is_some() {
                    return Ok(None);
                }

                ports[index] = Some(node);
            }

            let mut matrix = empty_matrix();

            for source in 0..4 {
                let Some(start) = ports[source] else {
                    continue;
                };

                let mut distances = vec![INF; graph.edges.len()];
                let mut heap = BinaryHeap::new();

                distances[start] = 0;
                heap.push(Reverse((0, start)));

                while let Some(Reverse((distance, node))) = heap.pop() {
                    if distances[node] != distance {
                        continue;
                    }

                    for (&other, &weight) in graph.edges[node].as_ref().expect("Sommet absent") {
                        let candidate = add(distance, weight);

                        if candidate < distances[other] {
                            distances[other] = candidate;
                            heap.push(Reverse((candidate, other)));
                        }
                    }
                }

                for (target, port) in ports.iter().enumerate() {
                    if let Some(node) = port {
                        matrix[source][target] = distances[*node];
                    }
                }
            }

            matrices.push(matrix);
        }

        Ok(Some(Self {
            size,
            root,
            layouts,
            matrices,
        }))
    }
}

/// Un poids peut etre constant ou provenir d'une sous-salle.
#[derive(Clone, Copy)]
enum Cost {
    Fixed,
    Room(usize, usize, usize),
}

impl Cost {
    fn value(self, matrices: &[Matrix]) -> Weight {
        match self {
            Self::Fixed => 1,
            Self::Room(room, a, b) => matrices[room][a][b],
        }
    }
}

#[derive(Clone, Copy)]
struct Edge {
    to: usize,
    cost: Cost,
}

struct Network {
    edges: Vec<Vec<Edge>>,
    boundary: Vec<usize>,
    center: [usize; 4],
}

impl Network {
    fn new(layout: &[usize], size: usize) -> Self {
        let mut network = Self {
            edges: vec![Vec::new(); size * size * 4],
            boundary: Vec::with_capacity(size * 4),
            center: [0; 4],
        };

        let middle = size / 2;

        for y in 0..size {
            for x in 0..size {
                let cell = y * size + x;
                let base = cell * 4;
                let room = layout[cell];

                for (a, b) in PAIRS {
                    network.connect(base + a, base + b, Cost::Room(room, a, b));
                }

                if x + 1 < size {
                    network.connect(base + E, (cell + 1) * 4 + W, Cost::Fixed);
                }

                if y + 1 < size {
                    network.connect(base + S, (cell + size) * 4 + N, Cost::Fixed);
                }

                for (outer, side, offset) in [
                    (y == 0, N, x),
                    (x + 1 == size, E, y),
                    (y + 1 == size, S, x),
                    (x == 0, W, y),
                ] {
                    if outer {
                        let node = base + side;
                        network.boundary.push(node);

                        if offset == middle {
                            network.center[side] = node;
                        }
                    }
                }
            }
        }

        network
    }

    fn connect(&mut self, a: usize, b: usize, cost: Cost) {
        self.edges[a].push(Edge { to: b, cost });
        self.edges[b].push(Edge { to: a, cost });
    }

    /// Verifie qu'aucune composante utile ne possede
    /// de porte exterieure non centree.
    fn centered(&self, matrices: &[Matrix]) -> bool {
        let mut visited = vec![false; self.edges.len()];
        let mut boundary = vec![false; self.edges.len()];

        for &node in &self.boundary {
            boundary[node] = true;
        }

        let mut queue = VecDeque::new();

        for &start in &self.boundary {
            if visited[start] {
                continue;
            }

            visited[start] = true;
            queue.push_back(start);

            let mut count = 0;
            let mut noncentered = false;

            while let Some(node) = queue.pop_front() {
                if boundary[node] {
                    count += 1;

                    if !self.center.contains(&node) {
                        noncentered = true;
                    }
                }

                for edge in &self.edges[node] {
                    if !visited[edge.to] && edge.cost.value(matrices) != INF {
                        visited[edge.to] = true;
                        queue.push_back(edge.to);
                    }
                }
            }

            if count >= 2 && noncentered {
                return false;
            }
        }

        true
    }

    /// Dijkstra avec poids calcules a la demande.
    fn distances(&self, start: usize, matrices: &[Matrix]) -> Vec<Weight> {
        let mut distances = vec![INF; self.edges.len()];
        let mut heap = BinaryHeap::new();

        distances[start] = 0;
        heap.push(Reverse((0, start)));

        while let Some(Reverse((distance, node))) = heap.pop() {
            if distances[node] != distance {
                continue;
            }

            for edge in &self.edges[node] {
                let candidate = add(distance, edge.cost.value(matrices));

                if candidate < distances[edge.to] {
                    distances[edge.to] = candidate;
                    heap.push(Reverse((candidate, edge.to)));
                }
            }
        }

        distances
    }

    /// V3 : materialisation dense des poids pour eviter
    /// les recherches repetees dans les matrices.
    fn weighted(&self, matrices: &[Matrix]) -> Vec<Vec<(usize, Weight)>> {
        self.edges
            .iter()
            .map(|edges| {
                edges
                    .iter()
                    .filter_map(|edge| {
                        let weight = edge.cost.value(matrices);

                        (weight != INF).then_some((edge.to, weight))
                    })
                    .collect()
            })
            .collect()
    }

    fn matrix(&self, matrices: &[Matrix], dense: bool) -> Matrix {
        let mut result = empty_matrix();

        let weighted = dense.then(|| self.weighted(matrices));

        for source in 0..3 {
            let distances = match &weighted {
                Some(edges) => dense_distances(edges, self.center[source]),
                None => self.distances(self.center[source], matrices),
            };

            for target in source + 1..4 {
                let distance = distances[self.center[target]];

                result[source][target] = distance;
                result[target][source] = distance;
            }
        }

        result
    }
}

fn dense_distances(edges: &[Vec<(usize, Weight)>], start: usize) -> Vec<Weight> {
    let mut distances = vec![INF; edges.len()];
    let mut heap = BinaryHeap::new();

    distances[start] = 0;
    heap.push(Reverse((0, start)));

    while let Some(Reverse((distance, node))) = heap.pop() {
        if distances[node] != distance {
            continue;
        }

        for &(other, weight) in &edges[node] {
            let candidate = add(distance, weight);

            if candidate < distances[other] {
                distances[other] = candidate;
                heap.push(Reverse((candidate, other)));
            }
        }
    }

    distances
}

/// Signature des connexions accessibles.
fn signature(matrices: &[Matrix]) -> Vec<u8> {
    matrices
        .iter()
        .map(|matrix| {
            PAIRS.iter().enumerate().fold(0_u8, |mask, (i, &(a, b))| {
                mask | (u8::from(matrix[a][b] != INF) << i)
            })
        })
        .collect()
}

/// Chemin optimal represente par un arbre de predecesseurs.
struct Certificate {
    start: usize,
    order: Vec<(usize, usize, Cost)>,
}

impl Certificate {
    fn build(network: &Network, start: usize, matrices: &[Matrix]) -> Self {
        let mut distances = vec![INF; network.edges.len()];
        let mut parents = vec![None; network.edges.len()];
        let mut heap = BinaryHeap::new();
        let mut order = Vec::new();

        distances[start] = 0;
        heap.push(Reverse((0, start)));

        while let Some(Reverse((distance, node))) = heap.pop() {
            if distances[node] != distance {
                continue;
            }

            if let Some((parent, cost)) = parents[node] {
                order.push((node, parent, cost));
            }

            for edge in &network.edges[node] {
                let candidate = add(distance, edge.cost.value(matrices));

                if candidate < distances[edge.to] {
                    distances[edge.to] = candidate;
                    parents[edge.to] = Some((node, edge.cost));

                    heap.push(Reverse((candidate, edge.to)));
                }
            }
        }

        Self { start, order }
    }

    /// Recalcule les distances de l'arbre puis certifie
    /// leur optimalite avec les inegalites de Bellman.
    fn evaluate(&self, network: &Network, matrices: &[Matrix]) -> Option<Vec<Weight>> {
        let mut distances = vec![INF; network.edges.len()];

        distances[self.start] = 0;

        for &(node, parent, cost) in &self.order {
            let distance = add(distances[parent], cost.value(matrices));

            if distance == INF {
                return None;
            }

            distances[node] = distance;
        }

        for (node, edges) in network.edges.iter().enumerate() {
            let distance = distances[node];

            if distance == INF {
                continue;
            }

            for edge in edges {
                let candidate = add(distance, edge.cost.value(matrices));

                if candidate < distances[edge.to] {
                    return None;
                }
            }
        }

        Some(distances)
    }
}

struct CachedNetwork {
    network: Network,
    certificates: Vec<Option<Certificate>>,
}

impl CachedNetwork {
    fn new(layout: &[usize], size: usize) -> Self {
        Self {
            network: Network::new(layout, size),
            certificates: vec![None, None, None],
        }
    }

    /// V5 : reevaluation arithmetique des chemins connus.
    /// Si le certificat echoue, Dijkstra reconstruit le chemin.
    fn certified_matrix(&mut self, matrices: &[Matrix]) -> Matrix {
        let mut result = empty_matrix();

        for source in 0..3 {
            let distances = self.certificates[source]
                .as_ref()
                .and_then(|certificate| certificate.evaluate(&self.network, matrices));

            let distances = match distances {
                Some(distances) => distances,
                None => {
                    let certificate =
                        Certificate::build(&self.network, self.network.center[source], matrices);

                    let distances = self
                        .network
                        .distances(self.network.center[source], matrices);

                    self.certificates[source] = Some(certificate);

                    distances
                }
            };

            for target in source + 1..4 {
                let distance = distances[self.network.center[target]];

                result[source][target] = distance;
                result[target][source] = distance;
            }
        }

        result
    }
}

/// V2 et V3 : reconstruction des reseaux a chaque niveau.
fn rebuilding(model: Model, expansions: usize, dense: bool) -> Option<Weight> {
    let mut matrices = model.matrices;

    for _ in 0..=expansions {
        let mut next = Vec::with_capacity(model.layouts.len());

        for layout in &model.layouts {
            let network = Network::new(layout, model.size);

            if !network.centered(&matrices) {
                return None;
            }

            next.push(network.matrix(&matrices, dense));
        }

        matrices = next;
    }

    Some(matrices[model.root][W][E])
}

/// V4 et V5 : precompilation des reseaux et memorisation
/// des signatures de connectivite deja verifiees.
fn cached(model: Model, expansions: usize, certified: bool) -> Option<Weight> {
    let mut networks: Vec<_> = model
        .layouts
        .iter()
        .map(|layout| CachedNetwork::new(layout, model.size))
        .collect();

    let mut matrices = model.matrices;
    let mut previous_signature = None;

    for _ in 0..=expansions {
        let current_signature = signature(&matrices);

        if previous_signature.as_ref() != Some(&current_signature) {
            for cached in &networks {
                if !cached.network.centered(&matrices) {
                    return None;
                }
            }

            previous_signature = Some(current_signature);
        }

        let mut next = Vec::with_capacity(networks.len());

        for cached in &mut networks {
            let matrix = if certified {
                cached.certified_matrix(&matrices)
            } else {
                cached.network.matrix(&matrices, false)
            };

            next.push(matrix);
        }

        matrices = next;
    }

    Some(matrices[model.root][W][E])
}

pub(super) fn solve_depth(input: &str, version: u8, expansions: usize) -> Result<Weight, String> {
    let Some(model) = Model::parse(input)? else {
        return recursive::solve(input, expansions);
    };

    let result = match version {
        2 => rebuilding(model, expansions, false),
        3 => rebuilding(model, expansions, true),
        4 => cached(model, expansions, false),
        5 => cached(model, expansions, true),
        _ => return Err("Version inconnue".into()),
    };

    match result {
        Some(distance) if distance != INF => Ok(distance),
        _ => recursive::solve(input, expansions),
    }
}

pub(super) fn solve(input: &str, version: u8) -> Result<Weight, String> {
    solve_depth(input, version, 8)
}
