use std::collections::{HashMap, HashSet, VecDeque};

/// Identifiant d'une lumiere.
type LightId = u32;

/// Graphe non oriente des connexions entre les lumieres.
type Graph = HashMap<LightId, HashSet<LightId>>;

/// Distances minimales depuis une lumiere.
type Distances = HashMap<LightId, usize>;

/// Cartes de distances depuis deux coins adjacents.
type CornerDistances = (Distances, Distances);

// ============================================
// Analyse des donnees
// ============================================

/// Convertit un identifiant textuel en entier.
fn parse_id(value: &str) -> Result<LightId, String> {
    let value = value.trim();

    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!("Identifiant invalide : {value}"));
    }

    value
        .parse::<LightId>()
        .map_err(|_| format!("Identifiant invalide : {value}"))
}

/// Construit le graphe non oriente.
///
/// Une connexion A-B est enregistree dans les deux sens.
/// Les HashSet evitent les connexions dupliquees.
fn parse_graph(input: &str) -> Result<Graph, String> {
    let mut graph = Graph::new();

    for (index, line) in input.lines().enumerate() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let (source, targets) = line
            .split_once('-')
            .ok_or_else(|| format!("Ligne {} invalide.", index + 1))?;

        let source = parse_id(source)?;

        for target in targets.split(',') {
            let target = parse_id(target)?;

            if source == target {
                return Err(format!("Connexion reflexive interdite : {source}"));
            }

            graph.entry(source).or_default().insert(target);
            graph.entry(target).or_default().insert(source);
        }
    }

    if graph.is_empty() {
        return Err("Graphe vide.".to_string());
    }

    Ok(graph)
}

// ============================================
// Analyse de la grille
// ============================================

/// Determine la taille du cote de la grille.
///
/// Une grille carree doit contenir N*N lumieres.
/// N doit etre impair pour posseder un centre unique.
fn grid_side(vertex_count: usize) -> Result<usize, String> {
    let side = vertex_count.isqrt();

    if side * side != vertex_count {
        return Err("Le nombre de lumieres ne forme pas un carre.".to_string());
    }

    if side < 3 || side.is_multiple_of(2) {
        return Err("La grille doit avoir un cote impair d'au moins 3.".to_string());
    }

    Ok(side)
}

/// Identifie les quatre coins de la grille.
///
/// Coin : 2 voisins.
/// Bord : 3 voisins.
/// Interieur : 4 voisins.
fn find_corners(graph: &Graph) -> Result<Vec<LightId>, String> {
    let mut corners = Vec::new();

    for (&id, neighbors) in graph {
        match neighbors.len() {
            2 => corners.push(id),
            3 | 4 => {}
            degree => {
                return Err(format!("Degre invalide pour la lumiere {id} : {degree}"));
            }
        }
    }

    if corners.len() != 4 {
        return Err(format!("Quatre coins attendus, {} trouves.", corners.len()));
    }

    corners.sort_unstable();

    Ok(corners)
}

// ============================================
// Parcours en largeur
// ============================================

/// Calcule la distance minimale entre le sommet de depart
/// et chaque sommet accessible.
///
/// Le graphe est non pondere : chaque connexion coute 1.
fn bfs_distances(graph: &Graph, start: LightId) -> Result<Distances, String> {
    if !graph.contains_key(&start) {
        return Err(format!("Sommet de depart inconnu : {start}"));
    }

    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();

    distances.insert(start, 0_usize);
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let distance = distances[&current];

        for &neighbor in &graph[&current] {
            // Un sommet deja visite possede deja
            // sa distance minimale.
            if let std::collections::hash_map::Entry::Vacant(entry) = distances.entry(neighbor) {
                entry.insert(distance + 1);
                queue.push_back(neighbor);
            }
        }
    }

    Ok(distances)
}

// ============================================
// V1 - Recherche du centre par quatre BFS
// ============================================

/// Recherche la lumiere equidistante des quatre coins.
fn find_center_v1(graph: &Graph) -> Result<LightId, String> {
    let side = grid_side(graph.len())?;
    let corners = find_corners(graph)?;

    // Dans une grille carree impaire, la distance
    // entre un coin et le centre vaut N-1.
    let expected_distance = side - 1;

    let mut distance_maps = Vec::with_capacity(4);

    for corner in corners {
        let distances = bfs_distances(graph, corner)?;

        if distances.len() != graph.len() {
            return Err("Le graphe n'est pas connexe.".to_string());
        }

        distance_maps.push(distances);
    }

    let mut candidates = graph.keys().copied().filter(|id| {
        distance_maps
            .iter()
            .all(|distances| distances.get(id) == Some(&expected_distance))
    });

    let center = candidates
        .next()
        .ok_or_else(|| "Aucune lumiere centrale trouvee.".to_string())?;

    if candidates.next().is_some() {
        return Err("Plusieurs lumieres centrales trouvees.".to_string());
    }

    Ok(center)
}

/// Solveur numerique de reference.
fn solve_part1_v1(input: &str) -> Result<LightId, String> {
    let graph = parse_graph(input)?;
    find_center_v1(&graph)
}

// ============================================
// Partie 2 - Reconstruction et orientation
// ============================================

type Point = (i64, i64);
type Positions = HashMap<LightId, Point>;
type Reference = (LightId, Point);

/// Identifie deux coins adjacents et calcule
/// leurs cartes de distances.
fn find_adjacent_corners(graph: &Graph) -> Result<CornerDistances, String> {
    let side = grid_side(graph.len())?;
    let corners = find_corners(graph)?;

    let first = corners[0];
    let distances_a = bfs_distances(graph, first)?;

    if distances_a.len() != graph.len() {
        return Err("Graphe non connexe.".to_string());
    }

    // Deux coins adjacents sont separes de N-1
    // connexions. Deux coins opposes de 2*(N-1).
    let second = corners
        .iter()
        .copied()
        .find(|id| distances_a.get(id) == Some(&(side - 1)))
        .ok_or_else(|| "Aucun coin adjacent trouve.".to_string())?;

    let distances_b = bfs_distances(graph, second)?;

    Ok((distances_a, distances_b))
}

/// Reconstruit les coordonnees relatives de la grille
/// a partir des distances depuis deux coins adjacents.
fn reconstruct_grid_v1(graph: &Graph) -> Result<Positions, String> {
    let side = grid_side(graph.len())?;
    let limit = (side - 1) as i64;

    let (distances_a, distances_b) = find_adjacent_corners(graph)?;

    let mut positions = Positions::with_capacity(graph.len());

    let mut occupied = HashSet::with_capacity(graph.len());

    for &id in graph.keys() {
        let da = distances_a[&id] as i64;
        let db = distances_b[&id] as i64;

        let numerator_x = da - db + limit;
        let numerator_y = da + db - limit;

        if numerator_x % 2 != 0 || numerator_y % 2 != 0 {
            return Err(format!("Coordonnees non entieres pour {id}."));
        }

        let x = numerator_x / 2;
        let y = numerator_y / 2;

        if !(0..=limit).contains(&x) || !(0..=limit).contains(&y) {
            return Err(format!("Coordonnees hors grille pour {id}."));
        }

        if !occupied.insert((x, y)) {
            return Err(format!("Position dupliquee : {x},{y}"));
        }

        positions.insert(id, (x, y));
    }

    // Verification des connexions orthogonales.
    for (&id, neighbors) in graph {
        let (x, y) = positions[&id];

        for neighbor in neighbors {
            let (nx, ny) = positions[neighbor];

            if x.abs_diff(nx) + y.abs_diff(ny) != 1 {
                return Err(format!("Connexion non orthogonale : {id}-{neighbor}"));
            }
        }
    }

    Ok(positions)
}

/// Applique une des huit symetries du carre.
fn transform_point((x, y): Point, orientation: usize) -> Point {
    match orientation {
        0 => (x, y),
        1 => (-y, x),
        2 => (-x, -y),
        3 => (y, -x),
        4 => (-x, y),
        5 => (x, -y),
        6 => (y, x),
        7 => (-y, -x),
        _ => unreachable!("Orientation invalide."),
    }
}

/// Recherche une orientation compatible avec
/// les trois positions de reference.
fn orient_grid_v1(
    positions: &Positions,
    references: &[Reference; 3],
    target: LightId,
) -> Result<Point, String> {
    for &(id, _) in references {
        if !positions.contains_key(&id) {
            return Err(format!("Lumiere de reference inconnue : {id}"));
        }
    }

    let target_position = *positions
        .get(&target)
        .ok_or_else(|| format!("Lumiere recherchee inconnue : {target}"))?;

    let (first_id, first_expected) = references[0];

    let mut solution = None;

    for orientation in 0..8 {
        let (x, y) = transform_point(positions[&first_id], orientation);

        let tx = first_expected.0 - x;
        let ty = first_expected.1 - y;

        let compatible = references.iter().all(|&(id, expected)| {
            let (x, y) = transform_point(positions[&id], orientation);

            (x + tx, y + ty) == expected
        });

        if compatible {
            let (x, y) = transform_point(target_position, orientation);

            if solution.is_some() {
                return Err("Orientation ambigue.".to_string());
            }

            solution = Some((x + tx, y + ty));
        }
    }

    solution.ok_or_else(|| "Aucune orientation compatible.".to_string())
}

/// Solveur generique de reference pour la partie 2.
#[cfg(test)]
fn solve_part2_v1(
    input: &str,
    references: &[Reference; 3],
    target: LightId,
) -> Result<Point, String> {
    let graph = parse_graph(input)?;
    let positions = reconstruct_grid_v1(&graph)?;

    orient_grid_v1(&positions, references, target)
}

const PERSONAL_REFERENCES: [Reference; 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

const EXAMPLE_REFERENCES: [Reference; 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

// ============================================
// Solveurs publics
// ============================================

/// Resolution de la premiere partie.
pub fn part1(input: &str) -> Result<String, String> {
    solve_part1_v1(input).map(|result| result.to_string())
}

/// Resolution de la deuxieme partie.
pub fn part2(input: &str) -> Result<String, String> {
    let graph = parse_graph(input)?;
    let positions = reconstruct_grid_v1(&graph)?;

    // Le CLI ne transmet pas directement le mode exemple.
    // Les deux jeux officiels ont des dimensions differentes.
    let (references, target) = if graph.len() == 9 {
        (&EXAMPLE_REFERENCES, 7)
    } else {
        (&PERSONAL_REFERENCES, 2026)
    };

    let (x, y) = orient_grid_v1(&positions, references, target)?;

    Ok(format!("{x},{y}"))
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
