use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};

pub(super) type Weight = u128;
pub(super) type Node = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Side {
    North,
    East,
    South,
    West,
}

#[derive(Debug, Default)]
pub(super) struct Graph {
    pub edges: Vec<Option<BTreeMap<Node, Weight>>>,
    pub ports: BTreeMap<(Side, u128), Node>,
}

impl Graph {
    pub fn add_node(&mut self) -> Node {
        let node = self.edges.len();
        self.edges.push(Some(BTreeMap::new()));
        node
    }

    pub fn add_edge(&mut self, a: Node, b: Node, weight: Weight) {
        if a == b {
            return;
        }

        for (from, to) in [(a, b), (b, a)] {
            self.edges[from]
                .as_mut()
                .expect("Sommet absent")
                .entry(to)
                .and_modify(|old| *old = (*old).min(weight))
                .or_insert(weight);
        }
    }

    fn remove_node(&mut self, node: Node) {
        if let Some(neighbors) = self.edges[node].take() {
            for other in neighbors.keys() {
                if let Some(edges) = &mut self.edges[*other] {
                    edges.remove(&node);
                }
            }
        }
    }

    fn terminals(&self) -> BTreeSet<Node> {
        self.ports.values().copied().collect()
    }

    /// Supprime les branches internes sans issue.
    fn prune_leaves(&mut self) {
        let terminals = self.terminals();
        let mut queue = VecDeque::new();

        for (node, edges) in self.edges.iter().enumerate() {
            if !terminals.contains(&node) && edges.as_ref().is_some_and(|e| e.len() <= 1) {
                queue.push_back(node);
            }
        }

        while let Some(node) = queue.pop_front() {
            let Some(edges) = &self.edges[node] else {
                continue;
            };

            if terminals.contains(&node) || edges.len() > 1 {
                continue;
            }

            let neighbors: Vec<_> = edges.keys().copied().collect();

            self.remove_node(node);

            for other in neighbors {
                if !terminals.contains(&other)
                    && self.edges[other].as_ref().is_some_and(|e| e.len() <= 1)
                {
                    queue.push_back(other);
                }
            }
        }
    }

    /// Supprime les composantes ne reliant pas deux portes.
    fn prune_components(&mut self) {
        let terminals = self.terminals();
        let mut visited = vec![false; self.edges.len()];

        for start in 0..self.edges.len() {
            if visited[start] || self.edges[start].is_none() {
                continue;
            }

            let mut stack = vec![start];
            let mut component = Vec::new();
            let mut count = 0;

            visited[start] = true;

            while let Some(node) = stack.pop() {
                component.push(node);

                if terminals.contains(&node) {
                    count += 1;
                }

                for &other in self.edges[node].as_ref().expect("Sommet absent").keys() {
                    if !visited[other] {
                        visited[other] = true;
                        stack.push(other);
                    }
                }
            }

            if count < 2 {
                for node in component {
                    self.remove_node(node);
                }
            }
        }

        self.ports.retain(|_, node| self.edges[*node].is_some());
    }

    /// Remplace les chaines internes par des aretes ponderees.
    fn contract_chains(&mut self) -> Result<(), String> {
        let terminals = self.terminals();
        let mut queue = VecDeque::new();

        for (node, edges) in self.edges.iter().enumerate() {
            if !terminals.contains(&node) && edges.as_ref().is_some_and(|e| e.len() == 2) {
                queue.push_back(node);
            }
        }

        while let Some(node) = queue.pop_front() {
            let Some(edges) = &self.edges[node] else {
                continue;
            };

            if terminals.contains(&node) || edges.len() != 2 {
                continue;
            }

            let mut iter = edges.iter();

            let (&a, &wa) = iter.next().expect("Arete absente");
            let (&b, &wb) = iter.next().expect("Arete absente");

            let weight = wa.checked_add(wb).ok_or("Distance trop importante")?;

            self.remove_node(node);
            self.add_edge(a, b, weight);

            for other in [a, b] {
                if !terminals.contains(&other)
                    && self.edges[other].as_ref().is_some_and(|e| e.len() == 2)
                {
                    queue.push_back(other);
                }
            }
        }

        Ok(())
    }

    /// Renumerote les sommets restants.
    fn compact(&mut self) {
        let mut mapping = vec![None; self.edges.len()];
        let mut next = 0;

        for (node, edges) in self.edges.iter().enumerate() {
            if edges.is_some() {
                mapping[node] = Some(next);
                next += 1;
            }
        }

        let mut compacted = Vec::with_capacity(next);

        for edges in self.edges.iter().flatten() {
            let neighbors = edges
                .iter()
                .map(|(&node, &weight)| (mapping[node].expect("Sommet absent"), weight))
                .collect();

            compacted.push(Some(neighbors));
        }

        for node in self.ports.values_mut() {
            *node = mapping[*node].expect("Porte absente");
        }

        self.edges = compacted;
    }

    pub fn compress(&mut self) -> Result<(), String> {
        self.prune_leaves();
        self.prune_components();
        self.contract_chains()?;
        self.compact();

        Ok(())
    }

    /// Dijkstra multisource : bord ouest vers bord est.
    pub fn shortest_crossing(&self) -> Result<Option<Weight>, String> {
        let mut distances = vec![None; self.edges.len()];
        let mut queue = BinaryHeap::new();

        let targets: BTreeSet<_> = self
            .ports
            .iter()
            .filter_map(|(&(side, _), &node)| (side == Side::East).then_some(node))
            .collect();

        for (&(side, _), &node) in &self.ports {
            if side == Side::West {
                distances[node] = Some(0);
                queue.push(Reverse((0_u128, node)));
            }
        }

        while let Some(Reverse((distance, node))) = queue.pop() {
            if distances[node] != Some(distance) {
                continue;
            }

            if targets.contains(&node) {
                return Ok(Some(distance));
            }

            for (&other, &weight) in self.edges[node].as_ref().expect("Sommet absent") {
                let candidate = distance
                    .checked_add(weight)
                    .ok_or("Distance trop importante")?;

                if distances[other].is_none_or(|old| candidate < old) {
                    distances[other] = Some(candidate);
                    queue.push(Reverse((candidate, other)));
                }
            }
        }

        Ok(None)
    }
}
