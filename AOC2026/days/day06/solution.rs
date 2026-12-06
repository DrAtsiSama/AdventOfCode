use std::collections::HashMap;
#[cfg(test)]
use std::collections::HashSet;
#[cfg(test)]
use std::collections::VecDeque;

/// Identifiant d'une lumiere.
type LightId = u32;

/// Graphe non oriente des connexions entre les lumieres.
#[cfg(test)]
type Graph = HashMap<LightId, HashSet<LightId>>;

/// Distances minimales depuis une lumiere.
#[cfg(test)]
type Distances = HashMap<LightId, usize>;

/// Cartes de distances depuis deux coins adjacents.
#[cfg(test)]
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
#[cfg(test)]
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
#[cfg(test)]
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
#[cfg(test)]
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
#[cfg(test)]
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
#[cfg(test)]
fn solve_part1_v1(input: &str) -> Result<LightId, String> {
    let graph = parse_graph(input)?;
    find_center_v1(&graph)
}

// ============================================
// Partie 2 - Reconstruction et orientation
// ============================================

type Point = (i64, i64);
#[cfg(test)]
type Positions = HashMap<LightId, Point>;
type Reference = (LightId, Point);

/// Identifie deux coins adjacents et calcule
/// leurs cartes de distances.
#[cfg(test)]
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
#[cfg(test)]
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
#[cfg(test)]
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
// V2 - Reduction du travail algorithmique
// ============================================

/// Recherche le centre a partir de deux coins adjacents.
#[cfg(test)]
fn find_center_v2(graph: &Graph) -> Result<LightId, String> {
    let side = grid_side(graph.len())?;
    let expected_distance = side - 1;

    let (distances_a, distances_b) = find_adjacent_corners(graph)?;

    let mut candidates = distances_a.iter().filter_map(|(&id, &distance)| {
        if distance == expected_distance && distances_b.get(&id) == Some(&expected_distance) {
            Some(id)
        } else {
            None
        }
    });

    let center = candidates
        .next()
        .ok_or_else(|| "Aucune lumiere centrale trouvee.".to_string())?;

    if candidates.next().is_some() {
        return Err("Plusieurs lumieres centrales trouvees.".to_string());
    }

    Ok(center)
}

/// Solveur numerique V2 de la premiere partie.
#[cfg(test)]
fn solve_part1_v2(input: &str) -> Result<LightId, String> {
    let graph = parse_graph(input)?;
    find_center_v2(&graph)
}

/// Reconstruit les coordonnees d'une seule lumiere.
#[cfg(test)]
fn reconstruct_point_v2(
    id: LightId,
    distances_a: &Distances,
    distances_b: &Distances,
    limit: i64,
) -> Result<Point, String> {
    let da = *distances_a
        .get(&id)
        .ok_or_else(|| format!("Lumiere inconnue : {id}"))? as i64;

    let db = *distances_b
        .get(&id)
        .ok_or_else(|| format!("Lumiere inaccessible : {id}"))? as i64;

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

    Ok((x, y))
}

/// Reconstruit uniquement les lumieres demandees.
#[cfg(test)]
fn reconstruct_targets_v2(graph: &Graph, targets: &[LightId]) -> Result<Positions, String> {
    let side = grid_side(graph.len())?;
    let limit = (side - 1) as i64;

    let (distances_a, distances_b) = find_adjacent_corners(graph)?;

    let mut positions = Positions::with_capacity(targets.len());

    for &id in targets {
        let point = reconstruct_point_v2(id, &distances_a, &distances_b, limit)?;

        positions.insert(id, point);
    }

    Ok(positions)
}

/// Resout la partie 2 a partir d'un graphe deja analyse.
#[cfg(test)]
fn find_target_v2(
    graph: &Graph,
    references: &[Reference; 3],
    target: LightId,
) -> Result<Point, String> {
    let targets = [references[0].0, references[1].0, references[2].0, target];

    let positions = reconstruct_targets_v2(graph, &targets)?;

    orient_grid_v1(&positions, references, target)
}

/// Solveur numerique generique V2 de la partie 2.
#[cfg(test)]
fn solve_part2_v2(
    input: &str,
    references: &[Reference; 3],
    target: LightId,
) -> Result<Point, String> {
    let graph = parse_graph(input)?;

    find_target_v2(&graph, references, target)
}

// ============================================
// V3 - Graphe indexe et BFS sans hachage
// ============================================

#[cfg(test)]
const UNVISITED: usize = usize::MAX;

/// Graphe utilisant des indices internes consecutifs.
///
/// Les identifiants originaux restent disponibles,
/// mais les parcours utilisent uniquement des vecteurs.
#[cfg(test)]
struct IndexedGraph {
    ids: Vec<LightId>,
    indices: HashMap<LightId, usize>,
    neighbors: Vec<Vec<usize>>,
}

#[cfg(test)]
impl IndexedGraph {
    fn new() -> Self {
        Self {
            ids: Vec::new(),
            indices: HashMap::new(),
            neighbors: Vec::new(),
        }
    }

    /// Retourne un indice existant ou cree un sommet.
    fn get_or_insert(&mut self, id: LightId) -> usize {
        if let Some(&index) = self.indices.get(&id) {
            return index;
        }

        let index = self.ids.len();

        self.ids.push(id);
        self.indices.insert(id, index);
        self.neighbors.push(Vec::with_capacity(4));

        index
    }

    /// Ajoute une connexion non orientee.
    ///
    /// Une grille possede au maximum quatre voisins
    /// par sommet : une recherche lineaire est suffisante.
    fn add_edge(&mut self, a: usize, b: usize) -> Result<(), String> {
        if a == b {
            return Err("Connexion reflexive interdite.".to_string());
        }

        if self.neighbors[a].contains(&b) {
            return Ok(());
        }

        if self.neighbors[a].len() >= 4 || self.neighbors[b].len() >= 4 {
            return Err("Une lumiere possede plus de quatre voisins.".to_string());
        }

        self.neighbors[a].push(b);
        self.neighbors[b].push(a);

        Ok(())
    }

    fn len(&self) -> usize {
        self.ids.len()
    }
}

/// Construit directement le graphe indexe.
///
/// Aucun graphe HashMap + HashSet intermediaire
/// n'est necessaire.
#[cfg(test)]
fn parse_graph_v3(input: &str) -> Result<IndexedGraph, String> {
    let mut graph = IndexedGraph::new();

    for (index, line) in input.lines().enumerate() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let (source, targets) = line
            .split_once('-')
            .ok_or_else(|| format!("Ligne {} invalide.", index + 1))?;

        let source_id = parse_id(source)?;
        let source_index = graph.get_or_insert(source_id);

        for target in targets.split(',') {
            let target_id = parse_id(target)?;
            let target_index = graph.get_or_insert(target_id);

            graph.add_edge(source_index, target_index)?;
        }
    }

    if graph.len() == 0 {
        return Err("Graphe vide.".to_string());
    }

    Ok(graph)
}

/// Identifie les coins dans le graphe indexe.
#[cfg(test)]
fn find_corners_v3(graph: &IndexedGraph) -> Result<Vec<usize>, String> {
    let mut corners = Vec::with_capacity(4);

    for (index, neighbors) in graph.neighbors.iter().enumerate() {
        match neighbors.len() {
            2 => corners.push(index),
            3 | 4 => {}
            degree => {
                return Err(format!(
                    "Degre invalide pour {} : {degree}",
                    graph.ids[index]
                ));
            }
        }
    }

    if corners.len() != 4 {
        return Err(format!("Quatre coins attendus, {} trouves.", corners.len()));
    }

    // Conserve les memes coins de reference
    // que les versions V1 et V2.
    corners.sort_unstable_by_key(|&index| graph.ids[index]);

    Ok(corners)
}

/// BFS utilisant exclusivement des indices internes.
///
/// UNVISITED indique qu'un sommet n'a pas ete visite.
#[cfg(test)]
fn bfs_distances_v3(graph: &IndexedGraph, start: usize) -> Result<Vec<usize>, String> {
    if start >= graph.len() {
        return Err("Indice de depart invalide.".to_string());
    }

    let mut distances = vec![UNVISITED; graph.len()];

    let mut queue = VecDeque::with_capacity(graph.len());

    distances[start] = 0;
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let next_distance = distances[current] + 1;

        for &neighbor in &graph.neighbors[current] {
            if distances[neighbor] == UNVISITED {
                distances[neighbor] = next_distance;
                queue.push_back(neighbor);
            }
        }
    }

    Ok(distances)
}

#[cfg(test)]
type IndexedCornerDistances = (Vec<usize>, Vec<usize>);

/// Calcule les distances depuis deux coins adjacents.
#[cfg(test)]
fn find_adjacent_corners_v3(graph: &IndexedGraph) -> Result<IndexedCornerDistances, String> {
    let side = grid_side(graph.len())?;
    let corners = find_corners_v3(graph)?;

    let first = corners[0];

    let distances_a = bfs_distances_v3(graph, first)?;

    if distances_a.contains(&UNVISITED) {
        return Err("Graphe non connexe.".to_string());
    }

    let second = corners
        .iter()
        .copied()
        .find(|&index| distances_a[index] == side - 1)
        .ok_or_else(|| "Aucun coin adjacent trouve.".to_string())?;

    let distances_b = bfs_distances_v3(graph, second)?;

    Ok((distances_a, distances_b))
}

// ============================================
// V3 - Partie 1
// ============================================

#[cfg(test)]
fn find_center_v3(graph: &IndexedGraph) -> Result<LightId, String> {
    let side = grid_side(graph.len())?;
    let expected_distance = side - 1;

    let (distances_a, distances_b) = find_adjacent_corners_v3(graph)?;

    let mut center = None;

    for (index, (&da, &db)) in distances_a.iter().zip(&distances_b).enumerate() {
        if da == expected_distance && db == expected_distance {
            if center.is_some() {
                return Err("Plusieurs centres trouves.".to_string());
            }

            center = Some(graph.ids[index]);
        }
    }

    center.ok_or_else(|| "Aucune lumiere centrale trouvee.".to_string())
}

#[cfg(test)]
fn solve_part1_v3(input: &str) -> Result<LightId, String> {
    let graph = parse_graph_v3(input)?;

    find_center_v3(&graph)
}

// ============================================
// V3 - Partie 2
// ============================================

/// Reconstruit une position a partir des vecteurs
/// de distances.
#[cfg(test)]
fn reconstruct_point_v3(
    graph: &IndexedGraph,
    id: LightId,
    distances_a: &[usize],
    distances_b: &[usize],
    limit: i64,
) -> Result<Point, String> {
    let index = *graph
        .indices
        .get(&id)
        .ok_or_else(|| format!("Lumiere inconnue : {id}"))?;

    let da = distances_a[index];
    let db = distances_b[index];

    if da == UNVISITED || db == UNVISITED {
        return Err(format!("Lumiere inaccessible : {id}"));
    }

    let da = da as i64;
    let db = db as i64;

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

    Ok((x, y))
}

#[cfg(test)]
fn reconstruct_targets_v3(graph: &IndexedGraph, targets: &[LightId]) -> Result<Positions, String> {
    let side = grid_side(graph.len())?;
    let limit = (side - 1) as i64;

    let (distances_a, distances_b) = find_adjacent_corners_v3(graph)?;

    let mut positions = Positions::with_capacity(targets.len());

    for &id in targets {
        let point = reconstruct_point_v3(graph, id, &distances_a, &distances_b, limit)?;

        positions.insert(id, point);
    }

    Ok(positions)
}

#[cfg(test)]
fn find_target_v3(
    graph: &IndexedGraph,
    references: &[Reference; 3],
    target: LightId,
) -> Result<Point, String> {
    let targets = [references[0].0, references[1].0, references[2].0, target];

    let positions = reconstruct_targets_v3(graph, &targets)?;

    orient_grid_v1(&positions, references, target)
}

#[cfg(test)]
fn solve_part2_v3(
    input: &str,
    references: &[Reference; 3],
    target: LightId,
) -> Result<Point, String> {
    let graph = parse_graph_v3(input)?;

    find_target_v3(&graph, references, target)
}

// ============================================
// V4 - Adjacence compacte et indexation adaptative
// ============================================

const COMPACT_UNVISITED: u32 = u32::MAX;
const DIRECT_ID_LIMIT: u32 = 65_535;

/// Correspondance entre identifiants et indices.
///
/// Le mode direct evite le hachage pour les petits
/// identifiants. Le mode sparse prend le relais
/// lorsque les identifiants deviennent trop grands.
enum IdIndexV4 {
    Direct(Vec<u32>),
    Sparse(HashMap<LightId, u32>),
}

impl IdIndexV4 {
    fn new() -> Self {
        Self::Direct(Vec::new())
    }

    fn get(&self, id: LightId) -> Option<u32> {
        match self {
            Self::Direct(indices) => indices
                .get(id as usize)
                .copied()
                .filter(|&index| index != COMPACT_UNVISITED),
            Self::Sparse(indices) => indices.get(&id).copied(),
        }
    }

    fn insert(&mut self, id: LightId, index: u32) {
        // Conversion unique vers une representation
        // sparse si un identifiant depasse le plafond.
        if id > DIRECT_ID_LIMIT
            && let Self::Direct(indices) = self
        {
            let sparse = indices
                .iter()
                .enumerate()
                .filter_map(|(id, &index)| {
                    if index == COMPACT_UNVISITED {
                        None
                    } else {
                        Some((id as LightId, index))
                    }
                })
                .collect();

            *self = Self::Sparse(sparse);
        }

        match self {
            Self::Direct(indices) => {
                let position = id as usize;

                if position >= indices.len() {
                    indices.resize(position + 1, COMPACT_UNVISITED);
                }

                indices[position] = index;
            }
            Self::Sparse(indices) => {
                indices.insert(id, index);
            }
        }
    }
}

/// Liste compacte contenant au maximum quatre voisins.
struct CompactNode {
    neighbors: [u32; 4],
    degree: u8,
}

impl CompactNode {
    fn new() -> Self {
        Self {
            neighbors: [0; 4],
            degree: 0,
        }
    }

    fn neighbors(&self) -> &[u32] {
        &self.neighbors[..usize::from(self.degree)]
    }

    fn push(&mut self, neighbor: u32) {
        self.neighbors[usize::from(self.degree)] = neighbor;

        self.degree += 1;
    }
}

/// Graphe compact : aucune allocation individuelle
/// pour les listes de voisins.
struct CompactGraph {
    ids: Vec<LightId>,
    indices: IdIndexV4,
    nodes: Vec<CompactNode>,
}

impl CompactGraph {
    fn new() -> Self {
        Self {
            ids: Vec::new(),
            indices: IdIndexV4::new(),
            nodes: Vec::new(),
        }
    }

    fn len(&self) -> usize {
        self.ids.len()
    }

    fn get_or_insert(&mut self, id: LightId) -> Result<u32, String> {
        if let Some(index) = self.indices.get(id) {
            return Ok(index);
        }

        let index = u32::try_from(self.ids.len()).map_err(|_| "Trop de sommets.".to_string())?;

        if index == COMPACT_UNVISITED {
            return Err("Capacite maximale atteinte.".to_string());
        }

        self.ids.push(id);
        self.nodes.push(CompactNode::new());
        self.indices.insert(id, index);

        Ok(index)
    }

    fn add_edge(&mut self, a: u32, b: u32) -> Result<(), String> {
        if a == b {
            return Err("Connexion reflexive interdite.".to_string());
        }

        let ai = a as usize;
        let bi = b as usize;

        if self.nodes[ai].neighbors().contains(&b) {
            return Ok(());
        }

        if self.nodes[ai].degree >= 4 || self.nodes[bi].degree >= 4 {
            return Err("Plus de quatre voisins.".to_string());
        }

        self.nodes[ai].push(b);
        self.nodes[bi].push(a);

        Ok(())
    }
}

/// Parsing direct vers la representation compacte.
fn parse_graph_v4(input: &str) -> Result<CompactGraph, String> {
    let mut graph = CompactGraph::new();

    for (index, line) in input.lines().enumerate() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let (source, targets) = line
            .split_once('-')
            .ok_or_else(|| format!("Ligne {} invalide.", index + 1))?;

        let source_id = parse_id(source)?;
        let source_index = graph.get_or_insert(source_id)?;

        for target in targets.split(',') {
            let target_id = parse_id(target)?;
            let target_index = graph.get_or_insert(target_id)?;

            graph.add_edge(source_index, target_index)?;
        }
    }

    if graph.len() == 0 {
        return Err("Graphe vide.".to_string());
    }

    Ok(graph)
}

/// Les quatre coins sont stockes sur la pile.
fn find_corners_v4(graph: &CompactGraph) -> Result<[u32; 4], String> {
    let mut corners = [0; 4];
    let mut count = 0;

    for (index, node) in graph.nodes.iter().enumerate() {
        match node.degree {
            2 => {
                if count == 4 {
                    return Err("Trop de coins.".to_string());
                }

                corners[count] = index as u32;
                count += 1;
            }
            3 | 4 => {}
            degree => {
                return Err(format!(
                    "Degre invalide pour {} : {degree}",
                    graph.ids[index]
                ));
            }
        }
    }

    if count != 4 {
        return Err("Quatre coins attendus.".to_string());
    }

    corners.sort_unstable_by_key(|&index| graph.ids[index as usize]);

    Ok(corners)
}

/// BFS avec une file lineaire.
///
/// Chaque sommet est ajoute une seule fois.
/// Un curseur remplace les operations pop_front.
#[cfg(test)]
fn bfs_distances_v4(graph: &CompactGraph, start: u32) -> Result<Vec<u32>, String> {
    if start as usize >= graph.len() {
        return Err("Indice de depart invalide.".to_string());
    }

    let mut distances = vec![COMPACT_UNVISITED; graph.len()];

    let mut queue = Vec::with_capacity(graph.len());

    let mut head = 0;

    distances[start as usize] = 0;
    queue.push(start);

    while head < queue.len() {
        let current = queue[head] as usize;
        head += 1;

        let next_distance = distances[current] + 1;

        for &neighbor in graph.nodes[current].neighbors() {
            let index = neighbor as usize;

            if distances[index] == COMPACT_UNVISITED {
                distances[index] = next_distance;
                queue.push(neighbor);
            }
        }
    }

    Ok(distances)
}

#[cfg(test)]
type CompactCornerDistances = (Vec<u32>, Vec<u32>);

#[cfg(test)]
fn find_adjacent_corners_v4(graph: &CompactGraph) -> Result<CompactCornerDistances, String> {
    let side = grid_side(graph.len())?;
    let corners = find_corners_v4(graph)?;

    let distances_a = bfs_distances_v4(graph, corners[0])?;

    if distances_a.contains(&COMPACT_UNVISITED) {
        return Err("Graphe non connexe.".to_string());
    }

    let expected_distance = (side - 1) as u32;

    let second = corners
        .iter()
        .copied()
        .find(|&index| distances_a[index as usize] == expected_distance)
        .ok_or_else(|| "Aucun coin adjacent trouve.".to_string())?;

    let distances_b = bfs_distances_v4(graph, second)?;

    Ok((distances_a, distances_b))
}

// ============================================
// V4 - Partie 1
// ============================================

#[cfg(test)]
fn find_center_v4(graph: &CompactGraph) -> Result<LightId, String> {
    let side = grid_side(graph.len())?;
    let expected_distance = (side - 1) as u32;

    let (a, b) = find_adjacent_corners_v4(graph)?;

    let mut center = None;

    for (index, (&da, &db)) in a.iter().zip(&b).enumerate() {
        if da == expected_distance && db == expected_distance {
            if center.is_some() {
                return Err("Plusieurs centres trouves.".to_string());
            }

            center = Some(graph.ids[index]);
        }
    }

    center.ok_or_else(|| "Aucune lumiere centrale trouvee.".to_string())
}

#[cfg(test)]
fn solve_part1_v4(input: &str) -> Result<LightId, String> {
    let graph = parse_graph_v4(input)?;

    find_center_v4(&graph)
}

// ============================================
// V4 - Partie 2
// ============================================

/// Reconstruit une position sans carte de positions.
fn reconstruct_point_v4(
    graph: &CompactGraph,
    id: LightId,
    distances_a: &[u32],
    distances_b: &[u32],
    limit: i64,
) -> Result<Point, String> {
    let index = graph
        .indices
        .get(id)
        .ok_or_else(|| format!("Lumiere inconnue : {id}"))? as usize;

    let da = distances_a[index];
    let db = distances_b[index];

    if da == COMPACT_UNVISITED || db == COMPACT_UNVISITED {
        return Err(format!("Lumiere inaccessible : {id}"));
    }

    let da = i64::from(da);
    let db = i64::from(db);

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

    Ok((x, y))
}

/// Les trois references et la cible sont stockees
/// dans un tableau fixe, sans allocation dynamique.
#[cfg(test)]
fn reconstruct_targets_v4(
    graph: &CompactGraph,
    targets: [LightId; 4],
) -> Result<[Point; 4], String> {
    let side = grid_side(graph.len())?;
    let limit = (side - 1) as i64;

    let (a, b) = find_adjacent_corners_v4(graph)?;

    let mut positions = [(0, 0); 4];

    for (index, id) in targets.into_iter().enumerate() {
        positions[index] = reconstruct_point_v4(graph, id, &a, &b, limit)?;
    }

    Ok(positions)
}

/// Recherche l'orientation sans HashMap de positions.
///
/// Les trois premieres positions correspondent aux
/// references ; la quatrieme correspond a la cible.
fn orient_grid_v4(positions: [Point; 4], references: &[Reference; 3]) -> Result<Point, String> {
    let mut solution = None;

    for orientation in 0..8 {
        let (x, y) = transform_point(positions[0], orientation);

        let tx = references[0].1.0 - x;
        let ty = references[0].1.1 - y;

        let compatible = positions[..3]
            .iter()
            .zip(references)
            .all(|(&point, &(_, expected))| {
                let (x, y) = transform_point(point, orientation);

                (x + tx, y + ty) == expected
            });

        if compatible {
            let (x, y) = transform_point(positions[3], orientation);

            if solution.is_some() {
                return Err("Orientation ambigue.".to_string());
            }

            solution = Some((x + tx, y + ty));
        }
    }

    solution.ok_or_else(|| "Aucune orientation compatible.".to_string())
}

#[cfg(test)]
fn find_target_v4(
    graph: &CompactGraph,
    references: &[Reference; 3],
    target: LightId,
) -> Result<Point, String> {
    let targets = [references[0].0, references[1].0, references[2].0, target];

    let positions = reconstruct_targets_v4(graph, targets)?;

    orient_grid_v4(positions, references)
}

#[cfg(test)]
fn solve_part2_v4(
    input: &str,
    references: &[Reference; 3],
    target: LightId,
) -> Result<Point, String> {
    let graph = parse_graph_v4(input)?;

    find_target_v4(&graph, references, target)
}

// ============================================
// V5 - Parsing numerique specialise
// ============================================

/// Lit directement un identifiant decimal.
///
/// Retourne None si le format est invalide
/// ou si la valeur depasse u32::MAX.
fn read_id_v5(bytes: &[u8], cursor: &mut usize) -> Option<LightId> {
    let start = *cursor;
    let mut value = 0_u32;

    while let Some(&byte) = bytes.get(*cursor) {
        if !byte.is_ascii_digit() {
            break;
        }

        value = value.checked_mul(10)?.checked_add(u32::from(byte - b'0'))?;

        *cursor += 1;
    }

    if *cursor == start { None } else { Some(value) }
}

/// Chemin rapide pour le format standard du puzzle.
///
/// Les formats particuliers sont delegues
/// au parseur V4.
fn parse_graph_fast_v5(input: &str) -> Option<CompactGraph> {
    let bytes = input.as_bytes();
    let mut graph = CompactGraph::new();
    let mut cursor = 0;

    while cursor < bytes.len() {
        let source = read_id_v5(bytes, &mut cursor)?;

        if bytes.get(cursor) != Some(&b'-') {
            return None;
        }

        cursor += 1;

        let source_index = graph.get_or_insert(source).ok()?;

        loop {
            let target = read_id_v5(bytes, &mut cursor)?;

            let target_index = graph.get_or_insert(target).ok()?;

            graph.add_edge(source_index, target_index).ok()?;

            match bytes.get(cursor).copied() {
                Some(b',') => {
                    cursor += 1;
                }
                Some(b'\n') => {
                    cursor += 1;
                    break;
                }
                None => break,
                _ => return None,
            }
        }
    }

    if graph.len() == 0 { None } else { Some(graph) }
}

fn parse_graph_v5(input: &str) -> Result<CompactGraph, String> {
    if let Some(graph) = parse_graph_fast_v5(input) {
        Ok(graph)
    } else {
        parse_graph_v4(input)
    }
}

// ============================================
// V5 - Partie 1 : BFS multi-source
// ============================================

/// Recherche le centre en progressant simultanement
/// depuis toutes les lumieres du bord.
///
/// Les distances sont representees implicitement
/// par les couches successives de la file BFS.
fn find_center_v5(graph: &CompactGraph) -> Result<LightId, String> {
    let side = grid_side(graph.len())?;

    // Verification des degres et des quatre coins.
    find_corners_v4(graph)?;

    let mut visited = vec![false; graph.len()];

    let mut queue = Vec::with_capacity(graph.len());

    // Toutes les lumieres du bord sont des sources.
    for (index, node) in graph.nodes.iter().enumerate() {
        if node.degree < 4 {
            visited[index] = true;
            queue.push(index as u32);
        }
    }

    let expected_boundary = 4 * (side - 1);

    if queue.len() != expected_boundary {
        return Err("Nombre de lumieres de bord invalide.".to_string());
    }

    let mut head = 0;
    let mut depth = 0;

    let mut layer_start = 0;
    let mut layer_end = queue.len();

    // Chaque iteration traite une couche complete.
    while head < queue.len() {
        layer_start = head;
        layer_end = queue.len();

        while head < layer_end {
            let current = queue[head] as usize;
            head += 1;

            for &neighbor in graph.nodes[current].neighbors() {
                let index = neighbor as usize;

                if !visited[index] {
                    visited[index] = true;
                    queue.push(neighbor);
                }
            }
        }

        if head < queue.len() {
            depth += 1;
        }
    }

    if queue.len() != graph.len() {
        return Err("Certaines lumieres sont inaccessibles.".to_string());
    }

    if depth != side / 2 {
        return Err("Profondeur centrale invalide.".to_string());
    }

    if layer_end - layer_start != 1 {
        return Err("Le centre n'est pas unique.".to_string());
    }

    let center = queue[layer_start] as usize;

    Ok(graph.ids[center])
}

fn solve_part1_v5(input: &str) -> Result<LightId, String> {
    let graph = parse_graph_v5(input)?;

    find_center_v5(&graph)
}

// ============================================
// V5 - Partie 2 : BFS avec arret anticipe
// ============================================

/// BFS limite aux distances necessaires.
///
/// min_depth garantit que tous les sommets
/// jusqu'a cette profondeur ont ete decouverts.
///
/// Le parcours s'arrete lorsque les quatre
/// cibles sont connues et la profondeur minimale
/// est atteinte.
fn bfs_limited_v5(
    graph: &CompactGraph,
    start: u32,
    targets: &[u32; 4],
    min_depth: u32,
) -> Result<Vec<u32>, String> {
    if start as usize >= graph.len() || targets.iter().any(|&index| index as usize >= graph.len()) {
        return Err("Indice de sommet invalide.".to_string());
    }

    let mut distances = vec![COMPACT_UNVISITED; graph.len()];

    let mut queue = Vec::with_capacity(graph.len());

    distances[start as usize] = 0;
    queue.push(start);

    let mut head = 0;

    // Un bit par cible permet de suivre les
    // decouvertes, y compris les cibles dupliquees.
    let mut remaining = 0b1111_u8;

    for (bit, &target) in targets.iter().enumerate() {
        if target == start {
            remaining &= !(1_u8 << bit);
        }
    }

    while head < queue.len() {
        let current = queue[head] as usize;
        let distance = distances[current];

        // Toutes les distances jusqu'a distance
        // sont deja connues lorsque cette couche
        // commence a etre traitee.
        if remaining == 0 && distance >= min_depth {
            break;
        }

        head += 1;

        let next_distance = distance + 1;

        for &neighbor in graph.nodes[current].neighbors() {
            let index = neighbor as usize;

            if distances[index] != COMPACT_UNVISITED {
                continue;
            }

            distances[index] = next_distance;
            queue.push(neighbor);

            if remaining != 0 {
                for (bit, &target) in targets.iter().enumerate() {
                    if neighbor == target {
                        remaining &= !(1_u8 << bit);
                    }
                }
            }
        }
    }

    if remaining != 0 {
        return Err("Certaines cibles sont inaccessibles.".to_string());
    }

    Ok(distances)
}

/// Reconstruit les quatre positions necessaires
/// sans parcourir systematiquement toute la grille.
fn reconstruct_targets_v5(
    graph: &CompactGraph,
    targets: [LightId; 4],
) -> Result<[Point; 4], String> {
    let side = grid_side(graph.len())?;
    let limit = (side - 1) as u32;

    let corners = find_corners_v4(graph)?;

    let mut target_indices = [0_u32; 4];

    for (index, id) in targets.into_iter().enumerate() {
        target_indices[index] = graph
            .indices
            .get(id)
            .ok_or_else(|| format!("Lumiere inconnue : {id}"))?;
    }

    // Le premier parcours doit au minimum
    // atteindre la distance entre deux coins
    // adjacents.
    let a = bfs_limited_v5(graph, corners[0], &target_indices, limit)?;

    let second = corners
        .iter()
        .copied()
        .find(|&index| a[index as usize] == limit)
        .ok_or_else(|| "Aucun coin adjacent trouve.".to_string())?;

    // Le second parcours ne necessite aucune
    // profondeur minimale.
    let b = bfs_limited_v5(graph, second, &target_indices, 0)?;

    let mut positions = [(0, 0); 4];

    for (index, id) in targets.into_iter().enumerate() {
        positions[index] = reconstruct_point_v4(graph, id, &a, &b, i64::from(limit))?;
    }

    Ok(positions)
}

fn find_target_v5(
    graph: &CompactGraph,
    references: &[Reference; 3],
    target: LightId,
) -> Result<Point, String> {
    let targets = [references[0].0, references[1].0, references[2].0, target];

    let positions = reconstruct_targets_v5(graph, targets)?;

    orient_grid_v4(positions, references)
}

#[cfg(test)]
fn solve_part2_v5(
    input: &str,
    references: &[Reference; 3],
    target: LightId,
) -> Result<Point, String> {
    let graph = parse_graph_v5(input)?;

    find_target_v5(&graph, references, target)
}

// ============================================
// Solveurs publics
// ============================================

/// Resolution de la premiere partie.
pub fn part1(input: &str) -> Result<String, String> {
    solve_part1_v5(input).map(|result| result.to_string())
}

/// Resolution de la deuxieme partie.
pub fn part2(input: &str) -> Result<String, String> {
    let graph = parse_graph_v5(input)?;

    let (references, target) = if graph.len() == 9 {
        (&EXAMPLE_REFERENCES, 7)
    } else {
        (&PERSONAL_REFERENCES, 2026)
    };

    let (x, y) = find_target_v5(&graph, references, target)?;

    Ok(format!("{x},{y}"))
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
