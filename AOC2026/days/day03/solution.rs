/// Représentation d'une grille contenant des arbres.
struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Vec<bool>>,
}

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

impl Grid {
    /// Récupère les coordonnées de tous les arbres.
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

/// Résolution de la première partie.
pub fn part1(input: &str) -> Result<String, String> {
    count_squares_v1(input).map(|result| result.to_string())
}

/// V1 : recherche de tous les carrés, quelle que soit leur orientation.
///
/// Chaque paire ordonnée d'arbres représente un côté potentiel.
/// Une rotation de 90 degrés permet de calculer les deux autres sommets.
///
/// Chaque carré est détecté quatre fois, une fois par côté.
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

/// Résolution de la deuxième partie.
pub fn part2(input: &str) -> Result<String, String> {
    count_all_squares_v1(input).map(|result| result.to_string())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
