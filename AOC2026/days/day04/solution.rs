/// Vérifie qu'un caractère appartient à l'alphabet
/// des codes-barres.
fn is_valid_character(character: u8) -> bool {
    matches!(character, b'r' | b'o' | b'y' | b'g' | b'b' | b'v' | b'?')
}

/// Vérifie si un code-barres peut être reproduit
/// avec une séquence de la longueur indiquée.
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
    total_instructions_v1(input).map(|result| result.to_string())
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
fn giant_barcode_v1(input: &str) -> Result<u64, String> {
    let barcode = concatenate_barcodes(input);

    minimum_instructions_v1(&barcode).map(|result| result as u64)
}

/// Partie 2 : nombre minimal d'instructions
/// pour reproduire le code-barres unique.
pub fn part2(input: &str) -> Result<String, String> {
    giant_barcode_v1(input).map(|result| result.to_string())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
