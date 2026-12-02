//! Jour 02 — Fulminating Farmland.

/// Motif cyclique des couleurs des points de passage.
const COLORS: [u8; 6] = *b"roygbv";

/// Convertit une couleur en position dans le cycle.
fn color_index(color: u8) -> Option<usize> {
    match color {
        b'r' => Some(0),
        b'o' => Some(1),
        b'y' => Some(2),
        b'g' => Some(3),
        b'b' => Some(4),
        b'v' => Some(5),
        _ => None,
    }
}

/// V1 : simule les déplacements successifs du robot.
fn distance_v1(input: &str) -> Result<u64, String> {
    let program = input.trim();

    // Le robot commence sur un point rouge.
    let mut current = 0_usize;

    // Distance totale parcourue.
    let mut distance = 0_u64;

    for (index, instruction) in program.bytes().enumerate() {
        // Vérifier que l'instruction est valide.
        let target = color_index(instruction).ok_or_else(|| {
            format!(
                "Instruction invalide à la position {} : {:?}",
                index + 1,
                char::from(instruction)
            )
        })?;

        // Le robot doit toujours avancer au moins une fois.
        loop {
            // Avancer dans le cycle de six couleurs.
            current = (current + 1) % COLORS.len();

            // Comptabiliser le déplacement.
            distance = distance
                .checked_add(1)
                .ok_or("Dépassement numérique de la distance.")?;

            // Arrêter le déplacement lorsque la couleur
            // recherchée est atteinte.
            if current == target {
                break;
            }
        }
    }

    Ok(distance)
}

/// Partie 1 : calculer la distance totale du robot.
pub fn part1(input: &str) -> Result<String, String> {
    distance_v1(input).map(|distance| distance.to_string())
}

/// Partie 2 : en attente de déblocage.
pub fn part2(_input: &str) -> Result<String, String> {
    Err("La partie 2 n'est pas encore implémentée.".to_string())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
