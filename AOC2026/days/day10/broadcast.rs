#[cfg(test)]
use super::multiply_minimums;
use super::{Position, Region, is_accessible, neighbors, parse_input};

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, VecDeque};

const DIRECTIONS: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

const INF: usize = usize::MAX;

/// Automate representant un robot dans son labyrinthe.
#[derive(Debug, Clone)]
struct Robot {
    start: usize,
    goal: usize,
    transitions: Vec<[usize; 4]>,
    reverse: Vec<[Vec<usize>; 4]>,
    distances: Vec<usize>,
}

impl Robot {
    fn size(&self) -> usize {
        self.transitions.len()
    }
}

/// Table de distances exactes pour deux robots.
#[derive(Debug)]
struct Pattern {
    first: usize,
    second: usize,
    second_size: usize,
    distances: Vec<usize>,
}

impl Pattern {
    fn distance(&self, state: &[usize]) -> usize {
        self.distances[state[self.first] * self.second_size + state[self.second]]
    }
}

/// Etat collectif en attente dans la file A*.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SearchNode {
    state: Vec<usize>,
    g: usize,
    f: usize,
}

/// BinaryHeap est un tas maximum.
/// On inverse donc la comparaison de f.
///
/// A f egal, on privilegie les etats les plus profonds.
impl Ord for SearchNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f
            .cmp(&self.f)
            .then_with(|| self.g.cmp(&other.g))
            .then_with(|| other.state.cmp(&self.state))
    }
}

impl PartialOrd for SearchNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Statistiques de resolution d'une region.
#[derive(Debug, Default, PartialEq, Eq)]
struct SearchResult {
    distance: usize,
    expanded: usize,
    discovered: usize,
    pattern_entries: usize,
}

/// Applique une direction a une position de la grille.
fn offset(position: Position, direction: usize) -> Option<Position> {
    let (dx, dy) = DIRECTIONS[direction];

    Some(Position {
        x: position.x.checked_add_signed(dx)?,
        y: position.y.checked_add_signed(dy)?,
    })
}

/// Construit les veritables transitions inverses.
///
/// Une instruction peut avoir plusieurs predecesseurs
/// lorsqu'un robot est bloque contre un cristal.
fn reverse_transitions(transitions: &[[usize; 4]]) -> Vec<[Vec<usize>; 4]> {
    let mut reverse = vec![std::array::from_fn(|_| Vec::new()); transitions.len()];

    for (source, targets) in transitions.iter().enumerate() {
        for (direction, &target) in targets.iter().enumerate() {
            reverse[target][direction].push(source);
        }
    }

    reverse
}

/// Distances individuelles minimales vers un abri.
fn individual_distances(transitions: &[[usize; 4]], goal: usize) -> Vec<usize> {
    let mut distances = vec![INF; transitions.len()];

    distances[goal] = 0;

    let mut queue = VecDeque::from([goal]);

    while let Some(current) = queue.pop_front() {
        let distance = distances[current] + 1;

        // Les passages physiques sont non orientes.
        // Un BFS direct depuis l'abri suffit ici.
        for &next in &transitions[current] {
            if distances[next] == INF {
                distances[next] = distance;
                queue.push_back(next);
            }
        }
    }

    distances
}

/// Construit un automate pour chaque labyrinthe independant.
fn build_robots(region: &Region) -> Result<Vec<Robot>, String> {
    let mut robots = Vec::new();
    let mut visited = vec![vec![false; region.width]; region.height];

    for &start in &region.robots {
        if visited[start.y][start.x] {
            return Err("Plusieurs robots dans une meme composante".to_string());
        }

        let mut positions = vec![start];

        let mut indexes = HashMap::from([(start, 0_usize)]);

        let mut queue = VecDeque::from([start]);

        let mut robot_count = 0;
        let mut shelters = Vec::new();

        visited[start.y][start.x] = true;

        while let Some(current) = queue.pop_front() {
            match region.grid[current.y][current.x] {
                b'@' => robot_count += 1,
                b'S' => shelters.push(current),
                _ => {}
            }

            for next in neighbors(region, current) {
                if !visited[next.y][next.x] {
                    visited[next.y][next.x] = true;

                    indexes.insert(next, positions.len());
                    positions.push(next);

                    queue.push_back(next);
                }
            }
        }

        if robot_count != 1 {
            return Err("Un seul robot par composante est requis".to_string());
        }

        if shelters.len() != 1 {
            return Err("Un seul abri par composante est requis".to_string());
        }

        let goal = indexes[&shelters[0]];

        let mut transitions = Vec::with_capacity(positions.len());

        for (index, &position) in positions.iter().enumerate() {
            let targets = std::array::from_fn(|direction| {
                offset(position, direction)
                    .filter(|&next| is_accessible(region, next))
                    .and_then(|next| indexes.get(&next).copied())
                    .unwrap_or(index)
            });

            transitions.push(targets);
        }

        let reverse = reverse_transitions(&transitions);

        let distances = individual_distances(&transitions, goal);

        robots.push(Robot {
            start: 0,
            goal,
            transitions,
            reverse,
            distances,
        });
    }

    Ok(robots)
}

/// Calcule les distances collectives exactes d'une paire.
///
/// Le BFS part de l'etat final et explore les veritables
/// predecesseurs pour chaque instruction collective.
fn pair_distances(first: &Robot, second: &Robot) -> Result<Vec<usize>, String> {
    let second_size = second.size();

    let total = first
        .size()
        .checked_mul(second_size)
        .ok_or("Table de paire trop grande")?;

    let mut distances = vec![INF; total];

    let goal = first.goal * second_size + second.goal;

    distances[goal] = 0;

    let mut queue = VecDeque::from([goal]);

    while let Some(current) = queue.pop_front() {
        let a = current / second_size;
        let b = current % second_size;

        let distance = distances[current] + 1;

        for direction in 0..4 {
            for &previous_a in &first.reverse[a][direction] {
                let base = previous_a * second_size;

                for &previous_b in &second.reverse[b][direction] {
                    let previous = base + previous_b;

                    if distances[previous] == INF {
                        distances[previous] = distance;
                        queue.push_back(previous);
                    }
                }
            }
        }
    }

    Ok(distances)
}

/// Construit toutes les tables de distances par paires.
fn build_patterns(robots: &[Robot]) -> Result<Vec<Pattern>, String> {
    let mut patterns = Vec::new();

    for first in 0..robots.len() {
        for second in first + 1..robots.len() {
            patterns.push(Pattern {
                first,
                second,
                second_size: robots[second].size(),
                distances: pair_distances(&robots[first], &robots[second])?,
            });
        }
    }

    Ok(patterns)
}

/// Heuristique admissible et consistante.
///
/// Toute sequence collective resolvant tous les robots
/// doit egalement resoudre chacun des sous-problemes.
fn heuristic(state: &[usize], robots: &[Robot], patterns: &[Pattern]) -> usize {
    let individual = robots
        .iter()
        .zip(state)
        .map(|(robot, &position)| robot.distances[position])
        .max()
        .unwrap_or(0);

    patterns
        .iter()
        .map(|pattern| pattern.distance(state))
        .fold(individual, usize::max)
}

/// Applique une instruction collective.
///
/// Un robot bloque reste immobile.
/// Un robot dans son abri continue de suivre les ordres.
fn broadcast_move(state: &[usize], robots: &[Robot], direction: usize) -> Vec<usize> {
    robots
        .iter()
        .zip(state)
        .map(|(robot, &position)| robot.transitions[position][direction])
        .collect()
}

/// Etat initial du groupe.
fn initial_state(robots: &[Robot]) -> Vec<usize> {
    robots.iter().map(|robot| robot.start).collect()
}

/// Etat final du groupe.
fn goal_state(robots: &[Robot]) -> Vec<usize> {
    robots.iter().map(|robot| robot.goal).collect()
}

/// Recherche optimale A* sur les positions collectives.
fn astar(robots: &[Robot], patterns: &[Pattern]) -> Result<SearchResult, String> {
    let start = initial_state(robots);
    let goal = goal_state(robots);

    let initial_h = heuristic(&start, robots, patterns);

    if initial_h == INF {
        return Err("Etat collectif insoluble".to_string());
    }

    let mut best = HashMap::from([(start.clone(), 0_usize)]);

    let mut queue = BinaryHeap::from([SearchNode {
        state: start,
        g: 0,
        f: initial_h,
    }]);

    let mut expanded = 0;

    let pattern_entries = patterns.iter().map(|pattern| pattern.distances.len()).sum();

    while let Some(node) = queue.pop() {
        // Ignore les anciennes entrees de la file
        // lorsqu'un meilleur chemin a ete decouvert.
        if best.get(&node.state) != Some(&node.g) {
            continue;
        }

        if node.state == goal {
            return Ok(SearchResult {
                distance: node.g,
                expanded,
                discovered: best.len(),
                pattern_entries,
            });
        }

        expanded += 1;

        for direction in 0..4 {
            let next = broadcast_move(&node.state, robots, direction);

            if next == node.state {
                continue;
            }

            let next_g = node
                .g
                .checked_add(1)
                .ok_or("Distance collective trop grande")?;

            if next_g >= best.get(&next).copied().unwrap_or(INF) {
                continue;
            }

            let h = heuristic(&next, robots, patterns);

            if h == INF {
                continue;
            }

            let f = next_g.checked_add(h).ok_or("Priorite A* trop grande")?;

            best.insert(next.clone(), next_g);

            queue.push(SearchNode {
                state: next,
                g: next_g,
                f,
            });
        }
    }

    Err("Aucune solution collective".to_string())
}

/// Resout une region en choisissant la strategie adaptee
/// au nombre de robots.
#[cfg(test)]
fn solve_region(region: &Region) -> Result<SearchResult, String> {
    let robots = build_robots(region)?;

    match robots.len() {
        0 => Ok(SearchResult::default()),

        1 => {
            let robot = &robots[0];

            Ok(SearchResult {
                distance: robot.distances[robot.start],
                ..SearchResult::default()
            })
        }

        2 => {
            let distances = pair_distances(&robots[0], &robots[1])?;

            let initial = robots[0].start * robots[1].size() + robots[1].start;

            let distance = distances[initial];

            if distance == INF {
                return Err("Paire de robots insoluble".to_string());
            }

            Ok(SearchResult {
                distance,
                pattern_entries: distances.len(),
                ..SearchResult::default()
            })
        }

        _ => {
            let patterns = build_patterns(&robots)?;

            astar(&robots, &patterns)
        }
    }
}

/// Solveur V1 de la deuxieme partie.
#[cfg(test)]
pub(super) fn solve(input: &str) -> Result<u128, String> {
    let regions = parse_input(input)?;

    let minimums = regions
        .iter()
        .map(|region| solve_region(region).map(|result| result.distance as u128))
        .collect::<Result<Vec<_>, _>>()?;

    multiply_minimums(&minimums)
}

#[cfg(test)]
#[path = "broadcast_tests.rs"]
mod tests;

#[path = "broadcast_optimized.rs"]
pub(super) mod optimized;
