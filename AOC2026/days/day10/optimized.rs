use super::{Region, parse_input};
use std::collections::VecDeque;

const INF: usize = usize::MAX;

/// Grille indexee, avec bordure optionnelle.
struct Grid {
    tiles: Vec<u8>,
    width: usize,
    robots: Vec<usize>,
    padded: bool,
}

impl Grid {
    fn new(region: &Region, padded: bool) -> Self {
        let border = usize::from(padded);
        let width = region.width + 2 * border;
        let height = region.height + 2 * border;

        let mut tiles = vec![b'#'; width * height];

        for (y, row) in region.grid.iter().enumerate() {
            let start = (y + border) * width + border;
            tiles[start..start + row.len()].copy_from_slice(row);
        }

        let robots = region
            .robots
            .iter()
            .map(|p| (p.y + border) * width + p.x + border)
            .collect();

        Self {
            tiles,
            width,
            robots,
            padded,
        }
    }

    /// Les voisins invalides sont remplaces par la case actuelle.
    fn neighbors(&self, p: usize) -> [usize; 4] {
        let w = self.width;

        if self.padded {
            return [p - w, p + 1, p + w, p - 1];
        }

        let x = p % w;

        [
            if p >= w { p - w } else { p },
            if x + 1 < w { p + 1 } else { p },
            if p + w < self.tiles.len() { p + w } else { p },
            if x > 0 { p - 1 } else { p },
        ]
    }
}

/// V2 : identification des composantes puis BFS des distances.
fn regional_v2(region: &Region) -> Result<u128, String> {
    let grid = Grid::new(region, false);
    let mut visited = vec![false; grid.tiles.len()];
    let mut distances = vec![INF; grid.tiles.len()];
    let mut queue = VecDeque::new();

    let mut total = 0_u128;

    for &start in &grid.robots {
        if visited[start] {
            return Err("Plusieurs robots dans une composante".into());
        }

        visited[start] = true;
        queue.push_back(start);

        let mut shelters = 0;

        while let Some(p) = queue.pop_front() {
            if grid.tiles[p] == b'S' {
                shelters += 1;
            }

            for next in grid.neighbors(p) {
                if grid.tiles[next] != b'#' && !visited[next] {
                    visited[next] = true;
                    queue.push_back(next);
                }
            }
        }

        if shelters == 0 {
            return Err("Robot sans abri".into());
        }

        distances[start] = 0;
        queue.push_back(start);

        let mut minimum = INF;

        while let Some(p) = queue.pop_front() {
            if grid.tiles[p] == b'S' {
                minimum = distances[p];
                queue.clear();
                break;
            }

            for next in grid.neighbors(p) {
                if grid.tiles[next] != b'#' && distances[next] == INF {
                    distances[next] = distances[p] + 1;
                    queue.push_back(next);
                }
            }
        }

        total = total
            .checked_add(minimum as u128)
            .ok_or("Depassement du total")?;
    }

    Ok(total)
}

/// V3/V4 : un seul parcours valide la composante et calcule
/// simultanement la distance minimale vers un abri.
fn regional_fused(region: &Region, padded: bool) -> Result<u128, String> {
    let grid = Grid::new(region, padded);

    let mut distances = vec![INF; grid.tiles.len()];
    let mut queue = Vec::new();

    let mut total = 0_u128;

    for &start in &grid.robots {
        if distances[start] != INF {
            return Err("Plusieurs robots dans une composante".into());
        }

        queue.clear();
        queue.push(start);
        distances[start] = 0;

        let mut head = 0;
        let mut minimum = INF;

        while head < queue.len() {
            let p = queue[head];
            head += 1;

            let distance = distances[p];

            if grid.tiles[p] == b'S' {
                minimum = minimum.min(distance);
            }

            for next in grid.neighbors(p) {
                if grid.tiles[next] != b'#' && distances[next] == INF {
                    distances[next] = distance + 1;
                    queue.push(next);
                }
            }
        }

        if minimum == INF {
            return Err("Robot sans abri".into());
        }

        total = total
            .checked_add(minimum as u128)
            .ok_or("Depassement du total")?;
    }

    Ok(total)
}

/// V5 : DFS sur les composantes arborescentes.
/// Un cycle declenche le BFS V4, qui reste exact.
fn regional_v5(region: &Region) -> Result<u128, String> {
    let grid = Grid::new(region, true);

    let mut visited = vec![false; grid.tiles.len()];
    let mut stack = Vec::new();

    let mut total = 0_u128;

    for &start in &grid.robots {
        if visited[start] {
            return Err("Plusieurs robots dans une composante".into());
        }

        stack.push((start, INF, 0_usize));
        visited[start] = true;

        let mut minimum = INF;

        while let Some((p, parent, distance)) = stack.pop() {
            if grid.tiles[p] == b'S' {
                minimum = minimum.min(distance);
            }

            for next in grid.neighbors(p) {
                if grid.tiles[next] == b'#' || next == parent {
                    continue;
                }

                if visited[next] {
                    return regional_fused(region, true);
                }

                visited[next] = true;
                stack.push((next, p, distance + 1));
            }
        }

        if minimum == INF {
            return Err("Robot sans abri".into());
        }

        total = total
            .checked_add(minimum as u128)
            .ok_or("Depassement du total")?;
    }

    Ok(total)
}

pub(super) fn solve(input: &str, version: usize) -> Result<u128, String> {
    let regions = parse_input(input)?;

    regions.iter().try_fold(1_u128, |product, region| {
        let minimum = match version {
            2 => regional_v2(region),
            3 => regional_fused(region, false),
            4 => regional_fused(region, true),
            5 => regional_v5(region),
            _ => Err("Version inconnue".into()),
        }?;

        product
            .checked_mul(minimum)
            .ok_or_else(|| "Depassement du produit".into())
    })
}
