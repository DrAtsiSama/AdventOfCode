#[path = "broadcast.rs"]
mod broadcast;

#[cfg(test)]
use std::collections::{HashSet, VecDeque};

/// Position d'une case dans une region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Position {
    x: usize,
    y: usize,
}

/// Carte complete d'une region.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Region {
    grid: Vec<Vec<u8>>,
    width: usize,
    height: usize,
    robots: Vec<Position>,
    shelters: Vec<Position>,
}

/// Ensemble de cases accessibles et connexes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(test)]
struct Component {
    robots: Vec<Position>,
    shelters: Vec<Position>,
    vertices: usize,
    edges: usize,
}

/// Construit une region rectangulaire et valide ses symboles.
fn parse_region(lines: &[&str]) -> Result<Region, String> {
    let width = lines.first().ok_or("Region vide")?.len();

    if width == 0 {
        return Err("Region de largeur nulle".to_string());
    }

    let height = lines.len();

    let mut grid = Vec::with_capacity(height);
    let mut robots = Vec::new();
    let mut shelters = Vec::new();

    for (y, line) in lines.iter().enumerate() {
        if line.len() != width {
            return Err(format!("Region non rectangulaire a la ligne {}", y + 1));
        }

        let row = line.as_bytes().to_vec();

        for (x, &tile) in row.iter().enumerate() {
            let position = Position { x, y };

            match tile {
                b'.' | b'#' => {}
                b'@' => robots.push(position),
                b'S' => shelters.push(position),
                _ => {
                    return Err(format!("Symbole invalide a la position ({x}, {y})"));
                }
            }
        }

        grid.push(row);
    }

    Ok(Region {
        grid,
        width,
        height,
        robots,
        shelters,
    })
}

/// Separe les regions delimitees par des lignes vides.
fn parse_input(input: &str) -> Result<Vec<Region>, String> {
    let mut regions = Vec::new();
    let mut lines = Vec::new();

    for line in input.lines() {
        if line.trim().is_empty() {
            if !lines.is_empty() {
                regions.push(parse_region(&lines)?);
                lines.clear();
            }
        } else {
            lines.push(line);
        }
    }

    if !lines.is_empty() {
        regions.push(parse_region(&lines)?);
    }

    if regions.is_empty() {
        return Err("Aucune region disponible".to_string());
    }

    Ok(regions)
}

/// Indique si une position appartient a la grille
/// et ne contient pas de cristal.
fn is_accessible(region: &Region, position: Position) -> bool {
    position.x < region.width
        && position.y < region.height
        && region.grid[position.y][position.x] != b'#'
}

/// Retourne les voisins accessibles dans les quatre directions.
fn neighbors(region: &Region, position: Position) -> Vec<Position> {
    let mut result = Vec::with_capacity(4);

    if position.y > 0 {
        let next = Position {
            x: position.x,
            y: position.y - 1,
        };

        if is_accessible(region, next) {
            result.push(next);
        }
    }

    if position.x < region.width.saturating_sub(1) {
        let next = Position {
            x: position.x + 1,
            y: position.y,
        };

        if is_accessible(region, next) {
            result.push(next);
        }
    }

    if position.y < region.height.saturating_sub(1) {
        let next = Position {
            x: position.x,
            y: position.y + 1,
        };

        if is_accessible(region, next) {
            result.push(next);
        }
    }

    if position.x > 0 {
        let next = Position {
            x: position.x - 1,
            y: position.y,
        };

        if is_accessible(region, next) {
            result.push(next);
        }
    }

    result
}

/// Identifie toutes les composantes connexes accessibles.
#[cfg(test)]
fn find_components(region: &Region) -> Vec<Component> {
    let mut visited = HashSet::new();
    let mut components = Vec::new();

    for y in 0..region.height {
        for x in 0..region.width {
            let start = Position { x, y };

            if !is_accessible(region, start) || !visited.insert(start) {
                continue;
            }

            let mut queue = VecDeque::from([start]);

            let mut component = Component {
                robots: Vec::new(),
                shelters: Vec::new(),
                vertices: 0,
                edges: 0,
            };

            let mut degree_sum = 0;

            while let Some(current) = queue.pop_front() {
                component.vertices += 1;

                match region.grid[current.y][current.x] {
                    b'@' => component.robots.push(current),
                    b'S' => component.shelters.push(current),
                    _ => {}
                }

                for next in neighbors(region, current) {
                    degree_sum += 1;

                    if visited.insert(next) {
                        queue.push_back(next);
                    }
                }
            }

            // Chaque arete non orientee est comptee deux fois.
            component.edges = degree_sum / 2;

            components.push(component);
        }
    }

    components
}

/// Recherche le plus court chemin entre deux positions.
///
/// Le BFS explore les cases par distance croissante.
/// La premiere visite de la cible fournit donc
/// necessairement une distance minimale.
#[cfg(test)]
fn shortest_distance(region: &Region, start: Position, target: Position) -> Option<usize> {
    if !is_accessible(region, start) || !is_accessible(region, target) {
        return None;
    }

    let mut visited = HashSet::from([start]);
    let mut queue = VecDeque::from([(start, 0_usize)]);

    while let Some((current, distance)) = queue.pop_front() {
        if current == target {
            return Some(distance);
        }

        for next in neighbors(region, current) {
            if visited.insert(next) {
                queue.push_back((next, distance + 1));
            }
        }
    }

    None
}

/// Calcule le minimum d'instructions d'une region.
///
/// La V1 traite les composantes contenant au maximum
/// un robot. Cette propriete est verifiee explicitement.
#[cfg(test)]
fn minimum_instructions(region: &Region) -> Result<u128, String> {
    if region.robots.len() > region.shelters.len() {
        return Err("Nombre d'abris insuffisant".to_string());
    }

    let mut total = 0_u128;

    for component in find_components(region) {
        if component.robots.is_empty() {
            continue;
        }

        if component.robots.len() > 1 {
            return Err("Plusieurs robots dans une meme composante : \
                 resolution generale necessaire"
                .to_string());
        }

        if component.shelters.is_empty() {
            return Err("Robot sans abri accessible".to_string());
        }

        let start = component.robots[0];

        let distance = component
            .shelters
            .iter()
            .filter_map(|&target| shortest_distance(region, start, target))
            .min()
            .ok_or("Aucun chemin vers un abri")?;

        total = total
            .checked_add(distance as u128)
            .ok_or("Depassement du total regional")?;
    }

    Ok(total)
}

/// Multiplie les minimums regionaux sans debordement.
#[cfg(test)]
fn multiply_minimums(values: &[u128]) -> Result<u128, String> {
    values.iter().try_fold(1_u128, |product, &value| {
        product
            .checked_mul(value)
            .ok_or_else(|| "Depassement du produit final".to_string())
    })
}

/// Solveur historique V1 de la premiere partie.
#[cfg(test)]
fn solve_part1_v1(input: &str) -> Result<u128, String> {
    let regions = parse_input(input)?;

    let minimums = regions
        .iter()
        .map(minimum_instructions)
        .collect::<Result<Vec<_>, _>>()?;

    multiply_minimums(&minimums)
}

/// Point d'entree public de la premiere partie.
pub fn part1(input: &str) -> Result<String, String> {
    optimized::solve(input, 5).map(|result| result.to_string())
}

/// Solveur historique V1 de la deuxieme partie.
#[cfg(test)]
fn solve_part2_v1(input: &str) -> Result<u128, String> {
    broadcast::solve(input)
}

/// Point d'entree public de la deuxieme partie.
pub fn part2(input: &str) -> Result<String, String> {
    broadcast::optimized::solve(input, 5).map(|result| result.to_string())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[path = "optimized.rs"]
mod optimized;

#[cfg(test)]
#[path = "benchmark.rs"]
mod benchmark;
