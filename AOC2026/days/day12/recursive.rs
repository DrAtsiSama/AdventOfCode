use std::collections::BTreeMap;

use super::graph::{Graph, Node, Side, Weight};
use super::parser;

type Graphs = BTreeMap<char, Graph>;

/// Construit le graphe physique d'une salle ordinaire.
pub(super) fn mundane_graph(grid: &[Vec<char>]) -> Result<Graph, String> {
    let n = grid.len();
    let mut graph = Graph::default();
    let mut nodes = vec![vec![None; n]; n];

    for (y, row) in grid.iter().enumerate() {
        for (x, &value) in row.iter().enumerate() {
            if value != '.' {
                continue;
            }

            let node = graph.add_node();
            nodes[y][x] = Some(node);

            for (condition, side, offset) in [
                (x == 0, Side::West, y),
                (x + 1 == n, Side::East, y),
                (y == 0, Side::North, x),
                (y + 1 == n, Side::South, x),
            ] {
                if condition {
                    graph.ports.insert((side, offset as u128), node);
                }
            }

            if x > 0
                && let Some(other) = nodes[y][x - 1]
            {
                graph.add_edge(node, other, 1);
            }

            if y > 0
                && let Some(other) = nodes[y - 1][x]
            {
                graph.add_edge(node, other, 1);
            }
        }
    }

    graph.compress()?;

    Ok(graph)
}

/// Assemble les graphes compresses du niveau precedent.
fn compose(template: &[Vec<char>], previous: &Graphs, child_width: u128) -> Result<Graph, String> {
    let n = template.len();
    let mut graph = Graph::default();

    let mut child_ports: Vec<BTreeMap<(Side, u128), Node>> = Vec::with_capacity(n * n);

    for (y, row) in template.iter().enumerate() {
        for (x, name) in row.iter().enumerate() {
            let child = previous.get(name).ok_or("Sous-salle inconnue")?;

            let mapping: Vec<_> = (0..child.edges.len()).map(|_| graph.add_node()).collect();

            for (node, edges) in child.edges.iter().enumerate() {
                for (&other, &weight) in edges.as_ref().expect("Sommet absent") {
                    if node < other {
                        graph.add_edge(mapping[node], mapping[other], weight);
                    }
                }
            }

            let mut local = BTreeMap::new();

            for (&(side, offset), &node) in &child.ports {
                let node = mapping[node];

                local.insert((side, offset), node);

                let outer = match side {
                    Side::West if x == 0 => Some(y),
                    Side::East if x + 1 == n => Some(y),
                    Side::North if y == 0 => Some(x),
                    Side::South if y + 1 == n => Some(x),
                    _ => None,
                };

                if let Some(index) = outer {
                    let position = (index as u128)
                        .checked_mul(child_width)
                        .and_then(|v| v.checked_add(offset))
                        .ok_or("Coordonnee trop importante")?;

                    graph.ports.insert((side, position), node);
                }
            }

            // Connexion avec les sous-salles deja instanciees.
            for (&(side, offset), &node) in &local {
                let adjacent = match side {
                    Side::West if x > 0 => Some((y * n + x - 1, Side::East)),
                    Side::North if y > 0 => Some(((y - 1) * n + x, Side::South)),
                    _ => None,
                };

                if let Some((index, opposite)) = adjacent
                    && let Some(&other) = child_ports[index].get(&(opposite, offset))
                {
                    graph.add_edge(node, other, 1);
                }
            }

            child_ports.push(local);
        }
    }

    graph.compress()?;

    Ok(graph)
}

/// Resout une profondeur configurable pour les tests.
pub(super) fn solve(input: &str, expansions: usize) -> Result<Weight, String> {
    let rooms = parser::parse(input)?;

    let size = rooms[&'T'].recursive.len() as u128;
    let mut width = size;
    let mut previous = Graphs::new();

    for (&name, room) in &rooms {
        previous.insert(name, mundane_graph(&room.mundane)?);
    }

    // Le premier assemblage correspond a l'expansion zero.
    for _ in 0..=expansions {
        let mut current = Graphs::new();

        for (&name, room) in &rooms {
            current.insert(name, compose(&room.recursive, &previous, width)?);
        }

        previous = current;

        width = width
            .checked_mul(size)
            .ok_or("Dimensions trop importantes")?;
    }

    previous[&'T']
        .shortest_crossing()?
        .ok_or_else(|| "Aucun chemin entre les deux bords".into())
}
