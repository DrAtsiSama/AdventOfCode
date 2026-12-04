/// Vérifie qu'un caractère appartient à l'alphabet
/// des codes-barres.
fn is_valid_character(character: u8) -> bool {
    matches!(character, b'r' | b'o' | b'y' | b'g' | b'b' | b'v' | b'?')
}

/// Vérifie si un code-barres peut être reproduit
/// avec une séquence de la longueur indiquée.
#[cfg(test)]
fn is_period_valid_v1(barcode: &[u8], period: usize) -> bool {
    // Une valeur inconnue signifie qu'aucune couleur
    // n'a encore été imposée à cette instruction.
    let mut instructions = vec![b'?'; period];

    for (position, &color) in barcode.iter().enumerate() {
        // Les couleurs illisibles n'imposent aucune contrainte.
        if color == b'?' {
            continue;
        }

        let index = position % period;

        match instructions[index] {
            // Première couleur connue pour cette instruction.
            b'?' => instructions[index] = color,

            // La couleur correspond à la contrainte existante.
            existing if existing == color => {}

            // Deux couleurs différentes utilisent
            // la même instruction : période impossible.
            _ => return false,
        }
    }

    true
}

/// Recherche le nombre minimal d'instructions
/// permettant de reproduire un code-barres.
#[cfg(test)]
fn minimum_instructions_v1(barcode: &str) -> Result<usize, String> {
    let bytes = barcode.as_bytes();

    if bytes.is_empty() {
        return Err("Code-barres vide.".to_string());
    }

    // Validation complète avant la recherche.
    for (position, &character) in bytes.iter().enumerate() {
        if !is_valid_character(character) {
            return Err(format!(
                "Caractère invalide à la position {}.",
                position + 1
            ));
        }
    }

    // Les périodes sont testées par ordre croissant.
    for period in 1..=bytes.len() {
        if is_period_valid_v1(bytes, period) {
            return Ok(period);
        }
    }

    // Une période égale à la longueur du code-barres
    // est toujours valide.
    Err("Aucune période valide trouvée.".to_string())
}

/// Calcule le nombre total minimal d'instructions.
#[cfg(test)]
fn total_instructions_v1(input: &str) -> Result<u64, String> {
    let mut total = 0_u64;

    for (line_number, line) in input.lines().enumerate() {
        let barcode = line.trim();

        // Les lignes vides ne représentent aucun code-barres.
        if barcode.is_empty() {
            continue;
        }

        let instructions = minimum_instructions_v1(barcode)
            .map_err(|error| format!("Ligne {} : {}", line_number + 1, error))?;

        total = total
            .checked_add(instructions as u64)
            .ok_or("Dépassement numérique du total.")?;
    }

    Ok(total)
}

/// Partie 1 : nombre total minimal d'instructions.
pub fn part1(input: &str) -> Result<String, String> {
    total_instructions_v5(input).map(|result| result.to_string())
}

/// Reconstruit le code-barres unique en supprimant
/// les retours à la ligne et les espaces périphériques.
fn concatenate_barcodes(input: &str) -> String {
    let mut barcode = String::with_capacity(input.len());

    for line in input.lines() {
        barcode.push_str(line.trim());
    }

    barcode
}

/// Recherche la période minimale du code-barres géant.
#[cfg(test)]
fn giant_barcode_v1(input: &str) -> Result<u64, String> {
    let barcode = concatenate_barcodes(input);

    minimum_instructions_v1(&barcode).map(|result| result as u64)
}

/// Partie 2 : nombre minimal d'instructions
/// pour reproduire le code-barres unique.
pub fn part2(input: &str) -> Result<String, String> {
    giant_barcode_v5(input).map(|result| result.to_string())
}

// ============================================
// V2 - Contraintes et marqueurs de génération
// ============================================

/// Contrainte associée à une génération.
#[cfg(test)]
#[derive(Clone, Copy)]
struct Constraint {
    color: u8,
    generation: usize,
}

/// Extrait les positions des couleurs connues
/// et valide simultanément le code-barres.
#[cfg(test)]
fn known_colors_v2(barcode: &str) -> Result<Vec<(usize, u8)>, String> {
    if barcode.is_empty() {
        return Err("Code-barres vide.".to_string());
    }

    let mut known = Vec::new();

    for (position, color) in barcode.bytes().enumerate() {
        if !is_valid_character(color) {
            return Err(format!(
                "Caractère invalide à la position {}.",
                position + 1
            ));
        }

        if color != b'?' {
            known.push((position, color));
        }
    }

    Ok(known)
}

/// Recherche la période minimale sans réallouer
/// le tableau de contraintes à chaque tentative.
#[cfg(test)]
fn minimum_instructions_v2(barcode: &str) -> Result<usize, String> {
    let known = known_colors_v2(barcode)?;

    // Zéro ou une couleur connue : une instruction suffit.
    if known.len() <= 1 {
        return Ok(1);
    }

    let mut constraints = vec![
        Constraint {
            color: b'?',
            generation: 0,
        };
        barcode.len()
    ];

    for period in 1..=barcode.len() {
        let mut valid = true;

        for &(position, color) in &known {
            let index = position % period;
            let constraint = &mut constraints[index];

            if constraint.generation != period {
                // Première contrainte de cette génération.
                constraint.color = color;
                constraint.generation = period;
            } else if constraint.color != color {
                // Deux couleurs incompatibles.
                valid = false;
                break;
            }
        }

        if valid {
            return Ok(period);
        }
    }

    Err("Aucune période valide trouvée.".to_string())
}

/// Partie 1 - Somme des périodes minimales.
#[cfg(test)]
fn total_instructions_v2(input: &str) -> Result<u64, String> {
    let mut total = 0_u64;

    for (line_number, line) in input.lines().enumerate() {
        let barcode = line.trim();

        if barcode.is_empty() {
            continue;
        }

        let instructions = minimum_instructions_v2(barcode)
            .map_err(|error| format!("Ligne {} : {}", line_number + 1, error))?;

        total = total
            .checked_add(instructions as u64)
            .ok_or("Dépassement numérique du total.")?;
    }

    Ok(total)
}

/// Partie 2 - Période minimale du code-barres géant.
#[cfg(test)]
fn giant_barcode_v2(input: &str) -> Result<u64, String> {
    let barcode = concatenate_barcodes(input);

    minimum_instructions_v2(&barcode).map(|result| result as u64)
}

// ============================================
// V3 - Distances incompatibles
// ============================================

/// Identifie les distances séparant deux couleurs
/// connues et différentes.
#[cfg(test)]
fn incompatible_distances_v3(length: usize, known: &[(usize, u8)]) -> Vec<bool> {
    let mut incompatible = vec![false; length];

    for (index, &(first_position, first_color)) in known.iter().enumerate() {
        for &(second_position, second_color) in &known[index + 1..] {
            if first_color != second_color {
                let distance = second_position - first_position;

                incompatible[distance] = true;
            }
        }
    }

    incompatible
}

/// Recherche la première période dont aucun multiple
/// ne correspond à une distance incompatible.
#[cfg(test)]
fn minimum_instructions_v3(barcode: &str) -> Result<usize, String> {
    let known = known_colors_v2(barcode)?;

    if known.len() <= 1 {
        return Ok(1);
    }

    // Si toutes les couleurs connues sont identiques,
    // une seule instruction suffit.
    if known.iter().all(|&(_, color)| color == known[0].1) {
        return Ok(1);
    }

    let length = barcode.len();

    let incompatible = incompatible_distances_v3(length, &known);

    for period in 1..=length {
        // Une période est valide si aucun de ses
        // multiples ne représente un conflit.
        let valid = (period..length)
            .step_by(period)
            .all(|distance| !incompatible[distance]);

        if valid {
            return Ok(period);
        }
    }

    Err("Aucune période valide trouvée.".to_string())
}

/// Partie 1 - Somme des périodes minimales.
#[cfg(test)]
fn total_instructions_v3(input: &str) -> Result<u64, String> {
    let mut total = 0_u64;

    for (line_number, line) in input.lines().enumerate() {
        let barcode = line.trim();

        if barcode.is_empty() {
            continue;
        }

        let instructions = minimum_instructions_v3(barcode)
            .map_err(|error| format!("Ligne {} : {}", line_number + 1, error))?;

        total = total
            .checked_add(instructions as u64)
            .ok_or("Dépassement numérique du total.")?;
    }

    Ok(total)
}

/// Partie 2 - Période minimale du code-barres géant.
#[cfg(test)]
fn giant_barcode_v3(input: &str) -> Result<u64, String> {
    let barcode = concatenate_barcodes(input);

    minimum_instructions_v3(&barcode).map(|result| result as u64)
}

// ============================================
// V4 - Masques binaires et distances mémorisées
// ============================================

const BARCODE_WORD_BITS: usize = 64;

/// Représentation compacte des couleurs du code-barres.
struct BarcodeBits {
    length: usize,
    known: Vec<u64>,
    planes: [Vec<u64>; 3],
}

impl BarcodeBits {
    /// Construit les quatre masques binaires.
    fn parse(barcode: &str) -> Result<Self, String> {
        if barcode.is_empty() {
            return Err("Code-barres vide.".to_string());
        }

        let length = barcode.len();
        let words = length.div_ceil(BARCODE_WORD_BITS);

        let mut result = Self {
            length,
            known: vec![0; words],
            planes: std::array::from_fn(|_| vec![0; words]),
        };

        for (position, color) in barcode.bytes().enumerate() {
            let code = match color {
                b'r' => 0_u8,
                b'o' => 1,
                b'y' => 2,
                b'g' => 3,
                b'b' => 4,
                b'v' => 5,
                b'?' => continue,
                _ => {
                    return Err(format!(
                        "Caractère invalide à la position {}.",
                        position + 1
                    ));
                }
            };

            let word = position / BARCODE_WORD_BITS;
            let bit = position % BARCODE_WORD_BITS;
            let mask = 1_u64 << bit;

            result.known[word] |= mask;

            for (plane, values) in result.planes.iter_mut().enumerate() {
                if code & (1_u8 << plane) != 0 {
                    values[word] |= mask;
                }
            }
        }

        Ok(result)
    }

    /// Lit un mot décalé, y compris lorsque les bits
    /// proviennent de deux mots consécutifs.
    fn shifted_word(values: &[u64], index: usize, shift: usize) -> u64 {
        let lower = values.get(index).copied().unwrap_or(0);

        if shift == 0 {
            return lower;
        }

        let upper = values.get(index + 1).copied().unwrap_or(0);

        (lower >> shift) | (upper << (BARCODE_WORD_BITS - shift))
    }

    /// Détermine si deux couleurs différentes sont
    /// séparées par la distance indiquée.
    fn has_conflict(&self, distance: usize) -> bool {
        if distance == 0 || distance >= self.length {
            return false;
        }

        let word_shift = distance / BARCODE_WORD_BITS;
        let bit_shift = distance % BARCODE_WORD_BITS;

        let overlap = self.length - distance;
        let words = overlap.div_ceil(BARCODE_WORD_BITS);

        for word in 0..words {
            let shifted_index = word + word_shift;

            let shifted_known = Self::shifted_word(&self.known, shifted_index, bit_shift);

            let common = self.known[word] & shifted_known;

            // Aucun couple de couleurs connues.
            if common == 0 {
                continue;
            }

            let mut differences = 0_u64;

            for plane in &self.planes {
                let shifted = Self::shifted_word(plane, shifted_index, bit_shift);

                differences |= plane[word] ^ shifted;
            }

            // Au moins deux couleurs connues différentes.
            if common & differences != 0 {
                return true;
            }
        }

        false
    }
}

/// Recherche la période minimale en mémorisant
/// les incompatibilités calculées à la demande.
#[cfg(test)]
fn minimum_instructions_v4(barcode: &str) -> Result<usize, String> {
    let bits = BarcodeBits::parse(barcode)?;
    let length = bits.length;

    // 0 = non vérifiée
    // 1 = compatible
    // 2 = incompatible
    let mut distances = vec![0_u8; length];

    for period in 1..=length {
        let mut valid = true;

        for distance in (period..length).step_by(period) {
            let state = &mut distances[distance];

            if *state == 0 {
                *state = if bits.has_conflict(distance) { 2 } else { 1 };
            }

            if *state == 2 {
                valid = false;
                break;
            }
        }

        if valid {
            return Ok(period);
        }
    }

    Err("Aucune période valide trouvée.".to_string())
}

/// Partie 1 - Somme des périodes minimales.
#[cfg(test)]
fn total_instructions_v4(input: &str) -> Result<u64, String> {
    let mut total = 0_u64;

    for (line_number, line) in input.lines().enumerate() {
        let barcode = line.trim();

        if barcode.is_empty() {
            continue;
        }

        let instructions = minimum_instructions_v4(barcode)
            .map_err(|error| format!("Ligne {} : {}", line_number + 1, error))?;

        total = total
            .checked_add(instructions as u64)
            .ok_or("Dépassement numérique du total.")?;
    }

    Ok(total)
}

/// Partie 2 - Période minimale du code-barres géant.
#[cfg(test)]
fn giant_barcode_v4(input: &str) -> Result<u64, String> {
    let barcode = concatenate_barcodes(input);

    minimum_instructions_v4(&barcode).map(|result| result as u64)
}

// ============================================
// V5 - Approche hybride spécialisée
// ============================================

const SMALL_BARCODE_LIMIT: usize = 64;

/// Construit à la compilation les masques
/// des périodes interdites pour chaque distance.
const fn build_divisor_masks_v5() -> [u64; 64] {
    let mut masks = [0_u64; 64];
    let mut distance = 1;

    while distance < 64 {
        let mut divisor = 1;

        while divisor <= distance {
            if distance % divisor == 0 {
                masks[distance] |= 1_u64 << (divisor - 1);
            }

            divisor += 1;
        }

        distance += 1;
    }

    masks
}

const DIVISOR_MASKS_V5: [u64; 64] = build_divisor_masks_v5();

/// Recherche spécialisée pour les codes-barres
/// de 1 à 64 caractères, sans allocation dynamique.
fn minimum_small_barcode_v5(barcode: &str) -> Result<usize, String> {
    let bytes = barcode.as_bytes();

    if bytes.is_empty() || bytes.len() > SMALL_BARCODE_LIMIT {
        return Err("Longueur incompatible avec le solveur compact.".to_string());
    }

    // Validation complète avant la recherche.
    for (position, &color) in bytes.iter().enumerate() {
        if !is_valid_character(color) {
            return Err(format!(
                "Caractère invalide à la position {}.",
                position + 1
            ));
        }
    }

    let mut forbidden = 0_u64;

    // Chaque paire de couleurs différentes interdit
    // les périodes divisant leur distance.
    for (first, &first_color) in bytes.iter().enumerate() {
        if first_color == b'?' {
            continue;
        }

        for (offset, &second_color) in bytes[first + 1..].iter().enumerate() {
            if second_color == b'?' || first_color == second_color {
                continue;
            }

            let distance = offset + 1;

            forbidden |= DIVISOR_MASKS_V5[distance];
        }
    }

    // Le premier bit à zéro représente
    // la première période autorisée.
    Ok(forbidden.trailing_ones() as usize + 1)
}

/// Recherche spécialisée pour les grands codes-barres.
///
/// Contrairement à la V4, les distances sont
/// directement vérifiées sans cache intermédiaire.
fn minimum_large_barcode_v5(barcode: &str) -> Result<usize, String> {
    let bits = BarcodeBits::parse(barcode)?;
    let length = bits.length;

    for period in 1..=length {
        let valid = (period..length)
            .step_by(period)
            .all(|distance| !bits.has_conflict(distance));

        if valid {
            return Ok(period);
        }
    }

    Err("Aucune période valide trouvée.".to_string())
}

/// Sélectionne le solveur adapté à la longueur.
fn minimum_instructions_v5(barcode: &str) -> Result<usize, String> {
    if barcode.len() <= SMALL_BARCODE_LIMIT {
        minimum_small_barcode_v5(barcode)
    } else {
        minimum_large_barcode_v5(barcode)
    }
}

/// Partie 1 - Somme des périodes minimales.
fn total_instructions_v5(input: &str) -> Result<u64, String> {
    let mut total = 0_u64;

    for (line_number, line) in input.lines().enumerate() {
        let barcode = line.trim();

        if barcode.is_empty() {
            continue;
        }

        let instructions = minimum_instructions_v5(barcode)
            .map_err(|error| format!("Ligne {} : {}", line_number + 1, error))?;

        total = total
            .checked_add(instructions as u64)
            .ok_or("Dépassement numérique du total.")?;
    }

    Ok(total)
}

/// Partie 2 - Période minimale du code-barres géant.
fn giant_barcode_v5(input: &str) -> Result<u64, String> {
    let barcode = concatenate_barcodes(input);

    minimum_instructions_v5(&barcode).map(|result| result as u64)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
