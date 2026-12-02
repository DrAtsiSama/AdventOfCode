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

/// Compte les occurrences de chaque couleur du programme.
fn count_colors(input: &str) -> Result<[usize; 6], String> {
    let mut counts = [0_usize; 6];

    for (index, instruction) in input.trim().bytes().enumerate() {
        let color = color_index(instruction).ok_or_else(|| {
            format!(
                "Instruction invalide à la position {} : {:?}",
                index + 1,
                char::from(instruction)
            )
        })?;

        counts[color] += 1;
    }

    Ok(counts)
}

/// V1 : sélection gloutonne, instruction par instruction.
fn greedy_distance_v1(input: &str) -> Result<u64, String> {
    let mut counts = count_colors(input)?;

    // Le robot commence sur un point rouge.
    let mut current = 0_usize;
    let mut distance = 0_u64;

    loop {
        let mut best_target = None;
        let mut best_distance = 0_usize;

        // Examiner toutes les couleurs encore disponibles.
        for (target, &count) in counts.iter().enumerate() {
            if count == 0 {
                continue;
            }

            // Calculer le déplacement dans le cycle.
            // Le résultat est toujours compris entre 1 et 6.
            let movement = 1 + (target + COLORS.len() - 1 - current) % COLORS.len();

            // Conserver le déplacement le plus important.
            if movement > best_distance {
                best_distance = movement;
                best_target = Some(target);
            }
        }

        // Aucune couleur restante : programme terminé.
        let Some(target) = best_target else {
            break;
        };

        // Consommer une instruction de la couleur retenue.
        counts[target] -= 1;

        // Comptabiliser le déplacement.
        distance = distance
            .checked_add(best_distance as u64)
            .ok_or("Dépassement numérique de la distance.")?;

        // Mettre à jour la position du robot.
        current = target;
    }

    Ok(distance)
}

/// Partie 2 : réorganiser les instructions selon la stratégie gloutonne.
pub fn part2(input: &str) -> Result<String, String> {
    greedy_distance_v1(input).map(|distance| distance.to_string())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
