/// Représentation d'une grille contenant des arbres.
#[cfg(test)]
struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Vec<bool>>,
}

#[cfg(test)]
impl Grid {
    /// Construit une grille à partir des données de l'exercice.
    ///
    /// Les caractères '#' représentent les arbres.
    /// Les caractères '.' représentent les cases vides.
    fn parse(input: &str) -> Result<Self, String> {
        let input = input.trim();

        // Un programme vide représente une grille vide.
        if input.is_empty() {
            return Ok(Self {
                width: 0,
                height: 0,
                cells: Vec::new(),
            });
        }

        let mut cells = Vec::new();
        let mut width = None;

        for (y, line) in input.lines().enumerate() {
            let mut row = Vec::with_capacity(line.len());

            // Convertir chaque caractère en booléen.
            for (x, character) in line.bytes().enumerate() {
                let tree = match character {
                    b'#' => true,
                    b'.' => false,
                    _ => {
                        return Err(format!(
                            "Caractère invalide à la ligne {}, colonne {}.",
                            y + 1,
                            x + 1
                        ));
                    }
                };

                row.push(tree);
            }

            // Toutes les lignes doivent avoir la même largeur.
            match width {
                Some(expected) if row.len() != expected => {
                    return Err(format!(
                        "Largeur invalide à la ligne {} : {} au lieu de {}.",
                        y + 1,
                        row.len(),
                        expected
                    ));
                }
                None => {
                    width = Some(row.len());
                }
                _ => {}
            }

            cells.push(row);
        }

        Ok(Self {
            width: width.unwrap_or(0),
            height: cells.len(),
            cells,
        })
    }

    /// Indique si un arbre est présent aux coordonnées données.
    fn has_tree(&self, x: usize, y: usize) -> bool {
        self.cells[y][x]
    }
}

#[cfg(test)]
impl Grid {
    /// Récupère les coordonnées de tous les arbres.
    #[cfg(test)]
    fn tree_positions(&self) -> Vec<(isize, isize)> {
        let mut positions = Vec::new();

        for y in 0..self.height {
            for x in 0..self.width {
                if self.has_tree(x, y) {
                    positions.push((x as isize, y as isize));
                }
            }
        }

        positions
    }

    /// Vérifie une position pouvant contenir des coordonnées négatives.
    ///
    /// Une position située hors de la grille ne contient aucun arbre.
    #[cfg(test)]
    fn has_tree_signed(&self, x: isize, y: isize) -> bool {
        if x < 0 || y < 0 {
            return false;
        }

        let x = x as usize;
        let y = y as usize;

        x < self.width && y < self.height && self.has_tree(x, y)
    }
}

/// V1 : recherche exhaustive des carrés alignés sur la grille.
///
/// Chaque carré est identifié par son sommet supérieur gauche
/// et la longueur de son côté.
#[cfg(test)]
fn count_squares_v1(input: &str) -> Result<u64, String> {
    let grid = Grid::parse(input)?;

    let mut squares = 0_u64;

    // Une grille trop petite ne peut contenir aucun carré.
    if grid.width < 2 || grid.height < 2 {
        return Ok(0);
    }

    // Parcourir tous les sommets supérieurs gauches possibles.
    for y in 0..grid.height {
        for x in 0..grid.width {
            // Calculer la longueur maximale sans sortir de la grille.
            let max_side = (grid.width - 1 - x).min(grid.height - 1 - y);

            // Tester toutes les longueurs de côté possibles.
            for side in 1..=max_side {
                if grid.has_tree(x, y)
                    && grid.has_tree(x + side, y)
                    && grid.has_tree(x, y + side)
                    && grid.has_tree(x + side, y + side)
                {
                    squares = squares
                        .checked_add(1)
                        .ok_or("Dépassement numérique du nombre de carrés.")?;
                }
            }
        }
    }

    Ok(squares)
}

/// V2 : recherche des carrés à partir des arbres uniquement.
///
/// Les positions vides sont éliminées avant le parcours
/// des longueurs de côté possibles.
#[cfg(test)]
fn count_squares_v2(input: &str) -> Result<u64, String> {
    let grid = Grid::parse(input)?;

    let mut squares = 0_u64;

    if grid.width < 2 || grid.height < 2 {
        return Ok(0);
    }

    for y in 0..grid.height {
        for x in 0..grid.width {
            // Aucun carré ne peut commencer sur une case vide.
            if !grid.has_tree(x, y) {
                continue;
            }

            let max_side = (grid.width - 1 - x).min(grid.height - 1 - y);

            // Le premier sommet est déjà validé.
            for side in 1..=max_side {
                if grid.has_tree(x + side, y)
                    && grid.has_tree(x, y + side)
                    && grid.has_tree(x + side, y + side)
                {
                    squares = squares
                        .checked_add(1)
                        .ok_or("Dépassement numérique du nombre de carrés.")?;
                }
            }
        }
    }

    Ok(squares)
}

/// Résolution de la première partie.
pub fn part1(input: &str) -> Result<String, String> {
    count_squares_v5(input).map(|result| result.to_string())
}

/// V1 : recherche de tous les carrés, quelle que soit leur orientation.
///
/// Chaque paire ordonnée d'arbres représente un côté potentiel.
/// Une rotation de 90 degrés permet de calculer les deux autres sommets.
///
/// Chaque carré est détecté quatre fois, une fois par côté.
#[cfg(test)]
fn count_all_squares_v1(input: &str) -> Result<u64, String> {
    let grid = Grid::parse(input)?;
    let trees = grid.tree_positions();

    let mut squares = 0_u64;

    // Un carré nécessite au minimum quatre arbres.
    if trees.len() < 4 {
        return Ok(0);
    }

    // Parcourir toutes les paires ordonnées d'arbres.
    for &(ax, ay) in &trees {
        for &(bx, by) in &trees {
            // Un côté doit avoir une longueur strictement positive.
            if ax == bx && ay == by {
                continue;
            }

            // Calculer le vecteur directeur du côté AB.
            let dx = bx - ax;
            let dy = by - ay;

            // Rotation de 90 degrés du vecteur AB.
            let rx = -dy;
            let ry = dx;

            // Calculer les deux autres sommets.
            let cx = bx + rx;
            let cy = by + ry;

            let dx_corner = ax + rx;
            let dy_corner = ay + ry;

            // Vérifier la présence des deux arbres manquants.
            if grid.has_tree_signed(cx, cy) && grid.has_tree_signed(dx_corner, dy_corner) {
                squares = squares
                    .checked_add(1)
                    .ok_or("Dépassement numérique du nombre de carrés.")?;
            }
        }
    }

    // Chaque carré possède quatre côtés orientés.
    if !squares.is_multiple_of(4) {
        return Err("Nombre de détections incohérent.".to_string());
    }

    Ok(squares / 4)
}

/// V2 : recherche des carrés avec une orientation unique.
///
/// Chaque paire non ordonnée est parcourue une seule fois.
///
/// L'ordre des arbres garantit que dy >= 0.
/// La condition dx > 0 sélectionne un seul côté par carré.
#[cfg(test)]
fn count_all_squares_v2(input: &str) -> Result<u64, String> {
    let grid = Grid::parse(input)?;
    let trees = grid.tree_positions();

    let mut squares = 0_u64;

    if trees.len() < 4 {
        return Ok(0);
    }

    for (index, &(ax, ay)) in trees.iter().enumerate() {
        // Ne parcourir que les arbres suivants.
        for &(bx, by) in &trees[index + 1..] {
            // Sélectionner une orientation unique.
            if bx <= ax {
                continue;
            }

            let dx = bx - ax;
            let dy = by - ay;

            // Rotation de 90 degrés : (dx, dy) -> (-dy, dx).
            let cx = bx - dy;
            let cy = by + dx;

            let dx_corner = ax - dy;
            let dy_corner = ay + dx;

            if grid.has_tree_signed(cx, cy) && grid.has_tree_signed(dx_corner, dy_corner) {
                squares = squares
                    .checked_add(1)
                    .ok_or("Dépassement numérique du nombre de carrés.")?;
            }
        }
    }

    // Chaque carré est directement comptabilisé une seule fois.
    Ok(squares)
}

/// Résolution de la deuxième partie.
pub fn part2(input: &str) -> Result<String, String> {
    count_all_squares_v4(input).map(|result| result.to_string())
}

// ============================================================
// V3 — Représentation des arbres par ligne
// ============================================================

#[cfg(test)]
impl Grid {
    /// Regroupe les coordonnées horizontales des arbres par ligne.
    ///
    /// Les coordonnées sont naturellement triées par ordre croissant.
    fn trees_by_row(&self) -> Vec<Vec<usize>> {
        let mut rows = Vec::with_capacity(self.height);

        for y in 0..self.height {
            let mut trees = Vec::new();

            for x in 0..self.width {
                if self.has_tree(x, y) {
                    trees.push(x);
                }
            }

            rows.push(trees);
        }

        rows
    }
}

// ============================================================
// Partie 1 — V3
// ============================================================

/// V3 : recherche à partir des paires horizontales d'arbres.
///
/// Les deux sommets supérieurs sont directement connus.
/// Seuls les deux sommets inférieurs doivent être vérifiés.
#[cfg(test)]
fn count_squares_v3(input: &str) -> Result<u64, String> {
    let grid = Grid::parse(input)?;

    if grid.width < 2 || grid.height < 2 {
        return Ok(0);
    }

    let rows = grid.trees_by_row();
    let mut squares = 0_u64;

    for (y, trees) in rows.iter().enumerate() {
        let max_side = grid.height - 1 - y;

        for (index, &ax) in trees.iter().enumerate() {
            for &bx in &trees[index + 1..] {
                let side = bx - ax;

                // Les arbres suivants sont encore plus éloignés.
                if side > max_side {
                    break;
                }

                let bottom_y = y + side;

                // Vérifier uniquement les deux sommets inférieurs.
                if grid.has_tree(ax, bottom_y) && grid.has_tree(bx, bottom_y) {
                    squares = squares
                        .checked_add(1)
                        .ok_or("Dépassement numérique du nombre de carrés.")?;
                }
            }
        }
    }

    Ok(squares)
}

// ============================================================
// Partie 2 — V3
// ============================================================

/// V3 : recherche par ligne et filtrage géométrique.
///
/// Les contraintes géométriques limitent les coordonnées
/// possibles du deuxième sommet.
///
/// Chaque carré est détecté exactement une fois.
#[cfg(test)]
fn count_all_squares_v3(input: &str) -> Result<u64, String> {
    let grid = Grid::parse(input)?;

    if grid.width < 2 || grid.height < 2 {
        return Ok(0);
    }

    let rows = grid.trees_by_row();
    let mut squares = 0_u64;

    for (ay, trees) in rows.iter().enumerate() {
        for &ax in trees {
            // Le déplacement vertical doit respecter dy <= ax.
            let max_dy = ax.min(grid.height - 1 - ay);

            for (dy, candidates) in rows[ay..=ay + max_dy].iter().enumerate() {
                let by = ay + dy;

                // Le sommet inférieur doit rester dans la grille.
                let max_dx = grid.height - 1 - by;

                if max_dx == 0 {
                    break;
                }

                // Le deuxième arbre doit se trouver à droite.
                let min_bx = ax + 1;

                let max_bx = ax.saturating_add(max_dx).min(grid.width - 1);

                if min_bx > max_bx {
                    break;
                }

                // Rechercher les limites dans la ligne triée.
                let start = candidates.partition_point(|&x| x < min_bx);

                let end = candidates.partition_point(|&x| x <= max_bx);

                // Parcourir uniquement les candidats valides.
                for &bx in &candidates[start..end] {
                    let dx = bx - ax;

                    // Les contraintes garantissent que les
                    // coordonnées restent dans la grille.
                    let cx = bx - dy;
                    let cy = by + dx;

                    let dx_corner = ax - dy;
                    let dy_corner = ay + dx;

                    if grid.has_tree(cx, cy) && grid.has_tree(dx_corner, dy_corner) {
                        squares = squares
                            .checked_add(1)
                            .ok_or("Dépassement numérique du nombre de carrés.")?;
                    }
                }
            }
        }
    }

    Ok(squares)
}

// ============================================================
// V4 — Représentation binaire de la grille
// ============================================================

/// Nombre de cases représentées par un mot binaire.
const WORD_BITS: usize = 64;

/// Grille compacte utilisant des mots de 64 bits.
struct BitGrid {
    width: usize,
    height: usize,
    words_per_row: usize,
    cells: Vec<u64>,
}

impl BitGrid {
    /// Construit directement la représentation binaire.
    fn parse(input: &str) -> Result<Self, String> {
        let input = input.trim();

        if input.is_empty() {
            return Ok(Self {
                width: 0,
                height: 0,
                words_per_row: 0,
                cells: Vec::new(),
            });
        }

        let width = input.lines().next().unwrap_or("").len();
        let words_per_row = width.div_ceil(WORD_BITS);

        let mut cells = Vec::new();
        let mut height = 0;

        for (y, line) in input.lines().enumerate() {
            if line.len() != width {
                return Err(format!(
                    "Largeur invalide à la ligne {} : {} au lieu de {}.",
                    y + 1,
                    line.len(),
                    width
                ));
            }

            let offset = cells.len();
            cells.resize(offset + words_per_row, 0_u64);

            for (x, character) in line.bytes().enumerate() {
                match character {
                    b'#' => {
                        let word = x / WORD_BITS;
                        let bit = x % WORD_BITS;

                        cells[offset + word] |= 1_u64 << bit;
                    }
                    b'.' => {}
                    _ => {
                        return Err(format!(
                            "Caractère invalide à la ligne {}, colonne {}.",
                            y + 1,
                            x + 1
                        ));
                    }
                }
            }

            height += 1;
        }

        Ok(Self {
            width,
            height,
            words_per_row,
            cells,
        })
    }

    /// Retourne les mots binaires d'une ligne.
    fn row(&self, y: usize) -> &[u64] {
        let start = y * self.words_per_row;

        &self.cells[start..start + self.words_per_row]
    }

    /// Vérifie la présence d'un arbre.
    fn has_tree(&self, x: usize, y: usize) -> bool {
        let word = x / WORD_BITS;
        let bit = x % WORD_BITS;

        self.row(y)[word] & (1_u64 << bit) != 0
    }
}

/// Construit un masque contenant les n bits de poids faible.
///
/// Le cas n = 64 est traité séparément pour éviter
/// un décalage invalide de 64 positions.
fn low_bits_mask(n: usize) -> u64 {
    if n >= WORD_BITS {
        u64::MAX
    } else {
        (1_u64 << n) - 1
    }
}

// ============================================================
// Partie 1 — V4
// ============================================================

/// V4 : intersections binaires entre les lignes.
///
/// Pour chaque longueur de côté, on recherche les colonnes
/// communes à deux lignes séparées de cette distance.
#[cfg(test)]
fn count_squares_v4(input: &str) -> Result<u64, String> {
    let grid = BitGrid::parse(input)?;

    if grid.width < 2 || grid.height < 2 {
        return Ok(0);
    }

    let mut squares = 0_u64;
    let mut common = vec![0_u64; grid.words_per_row];

    let max_side = (grid.width - 1).min(grid.height - 1);

    for side in 1..=max_side {
        // Décomposer le décalage en mots entiers et bits.
        let word_shift = side / WORD_BITS;
        let bit_shift = side % WORD_BITS;

        for y in 0..grid.height - side {
            let top = grid.row(y);
            let bottom = grid.row(y + side);

            // Identifier les colonnes contenant deux arbres.
            for (index, value) in common.iter_mut().enumerate() {
                *value = top[index] & bottom[index];
            }

            for index in 0..grid.words_per_row - word_shift {
                let source = index + word_shift;

                // Décaler les bits vers les petites coordonnées.
                let mut shifted = common[source] >> bit_shift;

                // Récupérer les bits du mot suivant si nécessaire.
                if bit_shift != 0 && source + 1 < common.len() {
                    shifted |= common[source + 1] << (WORD_BITS - bit_shift);
                }

                // Deux bits séparés de side forment un carré.
                let matches = common[index] & shifted;

                squares = squares
                    .checked_add(u64::from(matches.count_ones()))
                    .ok_or("Dépassement numérique du nombre de carrés.")?;
            }
        }
    }

    Ok(squares)
}

// ============================================================
// Partie 2 — V4
// ============================================================

/// V4 : sélection binaire des candidats géométriques.
///
/// Les arbres sont parcourus à partir des bits actifs.
/// Les candidats hors de la zone valide sont éliminés
/// directement à l'aide de masques binaires.
fn count_all_squares_v4(input: &str) -> Result<u64, String> {
    let grid = BitGrid::parse(input)?;

    if grid.width < 2 || grid.height < 2 {
        return Ok(0);
    }

    let mut squares = 0_u64;

    for ay in 0..grid.height {
        for (word_index, &word) in grid.row(ay).iter().enumerate() {
            let mut active = word;

            while active != 0 {
                // Extraire le premier arbre disponible.
                let bit = active.trailing_zeros() as usize;
                let ax = word_index * WORD_BITS + bit;

                // Retirer le bit que nous venons de traiter.
                active &= active - 1;

                let max_dy = ax.min(grid.height - 1 - ay);

                for dy in 0..=max_dy {
                    let by = ay + dy;
                    let max_dx = grid.height - 1 - by;

                    if max_dx == 0 {
                        break;
                    }

                    let min_bx = ax + 1;
                    let max_bx = ax.saturating_add(max_dx).min(grid.width - 1);

                    if min_bx > max_bx {
                        break;
                    }

                    let first_word = min_bx / WORD_BITS;
                    let last_word = max_bx / WORD_BITS;

                    let row = grid.row(by);

                    // Parcourir uniquement les mots de la zone valide.
                    for (candidate_word, &value) in
                        row.iter().enumerate().take(last_word + 1).skip(first_word)
                    {
                        let mut candidates = value;

                        // Éliminer les bits précédant min_bx.
                        if candidate_word == first_word {
                            candidates &= u64::MAX << (min_bx % WORD_BITS);
                        }

                        // Éliminer les bits suivant max_bx.
                        if candidate_word == last_word {
                            candidates &= low_bits_mask(max_bx % WORD_BITS + 1);
                        }

                        while candidates != 0 {
                            let candidate_bit = candidates.trailing_zeros() as usize;

                            let bx = candidate_word * WORD_BITS + candidate_bit;

                            candidates &= candidates - 1;

                            let dx = bx - ax;

                            // Calculer les deux sommets manquants.
                            let cx = bx - dy;
                            let cy = by + dx;

                            let dx_corner = ax - dy;
                            let dy_corner = ay + dx;

                            if grid.has_tree(cx, cy) && grid.has_tree(dx_corner, dy_corner) {
                                squares = squares
                                    .checked_add(1)
                                    .ok_or("Dépassement numérique du nombre de carrés.")?;
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(squares)
}

// ============================================================
// V5 — Grille plate et recherche par diagonales
// ============================================================

/// Grille contiguë en mémoire.
///
/// Les coordonnées des arbres sont enregistrées directement
/// pendant la lecture des données.
struct FlatGrid {
    width: usize,
    height: usize,
    cells: Vec<bool>,
    rows: Vec<Vec<usize>>,
}

impl FlatGrid {
    fn parse(input: &str) -> Result<Self, String> {
        let input = input.trim();

        if input.is_empty() {
            return Ok(Self {
                width: 0,
                height: 0,
                cells: Vec::new(),
                rows: Vec::new(),
            });
        }

        let width = input.lines().next().unwrap_or("").len();

        let mut cells = Vec::with_capacity(input.len());
        let mut rows = Vec::new();

        for (y, line) in input.lines().enumerate() {
            if line.len() != width {
                return Err(format!(
                    "Largeur invalide à la ligne {} : {} au lieu de {}.",
                    y + 1,
                    line.len(),
                    width
                ));
            }

            let mut trees = Vec::new();

            for (x, character) in line.bytes().enumerate() {
                match character {
                    b'#' => {
                        cells.push(true);
                        trees.push(x);
                    }
                    b'.' => cells.push(false),
                    _ => {
                        return Err(format!(
                            "Caractère invalide à la ligne {}, colonne {}.",
                            y + 1,
                            x + 1
                        ));
                    }
                }
            }

            rows.push(trees);
        }

        Ok(Self {
            width,
            height: rows.len(),
            cells,
            rows,
        })
    }

    /// Accès direct à une case de la grille plate.
    fn has_tree(&self, x: usize, y: usize) -> bool {
        self.cells[y * self.width + x]
    }

    /// Vérification d'une position potentiellement hors grille.
    #[cfg(test)]
    fn has_tree_signed(&self, x: isize, y: isize) -> bool {
        x >= 0
            && y >= 0
            && (x as usize) < self.width
            && (y as usize) < self.height
            && self.has_tree(x as usize, y as usize)
    }
}

// ============================================================
// Partie 1 — V5
// ============================================================

/// Recherche par paires horizontales avec une grille plate.
fn count_squares_v5(input: &str) -> Result<u64, String> {
    let grid = FlatGrid::parse(input)?;

    if grid.width < 2 || grid.height < 2 {
        return Ok(0);
    }

    let mut squares = 0_u64;

    for (y, trees) in grid.rows.iter().enumerate() {
        let max_side = grid.height - 1 - y;

        for (index, &ax) in trees.iter().enumerate() {
            for &bx in &trees[index + 1..] {
                let side = bx - ax;

                if side > max_side {
                    break;
                }

                let bottom_y = y + side;

                if grid.has_tree(ax, bottom_y) && grid.has_tree(bx, bottom_y) {
                    squares = squares
                        .checked_add(1)
                        .ok_or("Dépassement numérique du nombre de carrés.")?;
                }
            }
        }
    }

    Ok(squares)
}

// ============================================================
// Partie 2 — V5
// ============================================================

/// Recherche des carrés à partir de leurs diagonales.
///
/// Une orientation canonique permet de compter chaque
/// carré exactement une fois.
#[cfg(test)]
fn count_all_squares_v5(input: &str) -> Result<u64, String> {
    let grid = FlatGrid::parse(input)?;

    if grid.width < 2 || grid.height < 2 {
        return Ok(0);
    }

    // Les positions sont triées par ligne puis par colonne.
    let mut trees = Vec::new();

    for (y, row) in grid.rows.iter().enumerate() {
        for &x in row {
            trees.push((x as isize, y as isize));
        }
    }

    let mut squares = 0_u64;

    for (index, &(ax, ay)) in trees.iter().enumerate() {
        for &(bx, by) in &trees[index + 1..] {
            let dx = bx - ax;
            let dy = by - ay;

            // Ne conserver qu'une orientation de diagonale.
            if dx <= 0 {
                continue;
            }

            // Les autres sommets doivent avoir des
            // coordonnées entières.
            if (dx & 1) != (dy & 1) {
                continue;
            }

            let sum_x = ax + bx;
            let sum_y = ay + by;

            // Calcul des deux sommets manquants.
            let cx = (sum_x - dy) / 2;
            let cy = (sum_y + dx) / 2;

            let dx_corner = (sum_x + dy) / 2;
            let dy_corner = (sum_y - dx) / 2;

            if grid.has_tree_signed(cx, cy) && grid.has_tree_signed(dx_corner, dy_corner) {
                squares = squares
                    .checked_add(1)
                    .ok_or("Dépassement numérique du nombre de carrés.")?;
            }
        }
    }

    Ok(squares)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
