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
#[cfg(test)]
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
    distance_v4(input).map(|distance| distance.to_string())
}

/// Compte les occurrences de chaque couleur du programme.
#[cfg(test)]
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
#[cfg(test)]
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
    greedy_distance_v4(input).map(|distance| distance.to_string())
}

/// Calcule directement la distance entre deux couleurs.
///
/// Les indices doivent appartenir au cycle de six couleurs.
/// La distance retournée est toujours comprise entre 1 et 6.
#[cfg(test)]
fn forward_distance(current: usize, target: usize) -> u64 {
    (1 + (target + COLORS.len() - 1 - current) % COLORS.len()) as u64
}

/// V2 : calcul direct des déplacements par arithmétique modulaire.
#[cfg(test)]
fn distance_v2(input: &str) -> Result<u64, String> {
    let mut current = 0_usize;
    let mut distance = 0_u64;

    for (index, instruction) in input.trim().bytes().enumerate() {
        let target = color_index(instruction).ok_or_else(|| {
            format!(
                "Instruction invalide à la position {} : {:?}",
                index + 1,
                char::from(instruction)
            )
        })?;

        // Calculer directement la distance vers la cible.
        let movement = forward_distance(current, target);

        distance = distance
            .checked_add(movement)
            .ok_or("Dépassement numérique de la distance.")?;

        current = target;
    }

    Ok(distance)
}

/// V2 : sélection gloutonne et consommation par groupes.
#[cfg(test)]
fn greedy_distance_v2(input: &str) -> Result<u64, String> {
    let mut counts = count_colors(input)?;

    let mut current = 0_usize;
    let mut distance = 0_u64;

    loop {
        let mut best_target = None;
        let mut best_distance = 0_u64;

        // Rechercher la meilleure couleur disponible.
        for (target, &count) in counts.iter().enumerate() {
            if count == 0 {
                continue;
            }

            let movement = forward_distance(current, target);

            if movement > best_distance {
                best_distance = movement;
                best_target = Some(target);
            }
        }

        let Some(target) = best_target else {
            break;
        };

        // Récupérer toutes les occurrences de cette couleur.
        let count =
            u64::try_from(counts[target]).map_err(|_| "Nombre d'instructions trop important.")?;

        // La première instruction nécessite best_distance unités.
        // Toutes les suivantes nécessitent six unités.
        let group_distance = (count - 1)
            .checked_mul(COLORS.len() as u64)
            .and_then(|remaining| remaining.checked_add(best_distance))
            .ok_or("Dépassement numérique de la distance.")?;

        distance = distance
            .checked_add(group_distance)
            .ok_or("Dépassement numérique de la distance.")?;

        // Toutes les instructions de cette couleur sont consommées.
        counts[target] = 0;

        current = target;
    }

    Ok(distance)
}

/// Table précalculée des distances entre les couleurs.
#[cfg(test)]
const DISTANCES: [[u8; 6]; 6] = [
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6],
];

/// Ordre de consommation des couleurs depuis le rouge.
#[cfg(test)]
const GREEDY_ORDER: [usize; 6] = [0, 5, 4, 3, 2, 1];

/// V3 : consultation directe d'une table de distances.
#[cfg(test)]
fn distance_v3(input: &str) -> Result<u64, String> {
    let mut current = 0_usize;
    let mut distance = 0_u64;

    for (index, instruction) in input.trim().bytes().enumerate() {
        let target = color_index(instruction).ok_or_else(|| {
            format!(
                "Instruction invalide à la position {} : {:?}",
                index + 1,
                char::from(instruction)
            )
        })?;

        // Consulter directement la distance précalculée.
        let movement = u64::from(DISTANCES[current][target]);

        distance = distance
            .checked_add(movement)
            .ok_or("Dépassement numérique de la distance.")?;

        current = target;
    }

    Ok(distance)
}

/// V3 : consommation directe des groupes dans l'ordre glouton.
#[cfg(test)]
fn greedy_distance_v3(input: &str) -> Result<u64, String> {
    let counts = count_colors(input)?;

    let mut current = 0_usize;
    let mut distance = 0_u64;

    // Parcourir directement les couleurs dans l'ordre optimal
    // imposé par la stratégie gloutonne.
    for target in GREEDY_ORDER {
        if counts[target] == 0 {
            continue;
        }

        let count =
            u64::try_from(counts[target]).map_err(|_| "Nombre d'instructions trop important.")?;

        // Distance jusqu'à la première occurrence.
        let movement = u64::from(DISTANCES[current][target]);

        // Toutes les occurrences suivantes nécessitent six unités.
        let group_distance = (count - 1)
            .checked_mul(COLORS.len() as u64)
            .and_then(|remaining| remaining.checked_add(movement))
            .ok_or("Dépassement numérique de la distance.")?;

        distance = distance
            .checked_add(group_distance)
            .ok_or("Dépassement numérique de la distance.")?;

        current = target;
    }

    Ok(distance)
}

/// V4 : calcul de la distance par comptage des cycles franchis.
fn distance_v4(input: &str) -> Result<u64, String> {
    let mut current = 0_usize;
    let mut cycles = 0_u64;

    for (index, instruction) in input.trim().bytes().enumerate() {
        let target = color_index(instruction).ok_or_else(|| {
            format!(
                "Instruction invalide à la position {} : {:?}",
                index + 1,
                char::from(instruction)
            )
        })?;

        // Une couleur identique ou précédente impose
        // le passage au cycle suivant.
        if target <= current {
            cycles += 1;
        }

        current = target;
    }

    // Position absolue = cycles complets + position finale.
    cycles
        .checked_mul(COLORS.len() as u64)
        .and_then(|distance| distance.checked_add(current as u64))
        .ok_or_else(|| "Dépassement numérique de la distance.".to_string())
}

/// V4 : calcul mathématique direct de la distance gloutonne.
fn greedy_distance_v4(input: &str) -> Result<u64, String> {
    let program = input.trim();

    // Six représente l'absence de couleur non rouge.
    let mut min_non_red = COLORS.len();

    for (index, instruction) in program.bytes().enumerate() {
        let target = color_index(instruction).ok_or_else(|| {
            format!(
                "Instruction invalide à la position {} : {:?}",
                index + 1,
                char::from(instruction)
            )
        })?;

        // Seul le plus petit indice non nul est nécessaire.
        if target != 0 {
            min_non_red = min_non_red.min(target);
        }
    }

    // Calculer la distance maximale théorique.
    // Utiliser u128 pour éviter un dépassement intermédiaire.
    let maximum = program.len() as u128 * COLORS.len() as u128;

    // Déduire la perte totale liée aux changements de couleur.
    let loss = (COLORS.len() - min_non_red) as u128;

    // Vérifier que le résultat final est représentable en u64.
    u64::try_from(maximum - loss).map_err(|_| "Dépassement numérique de la distance.".to_string())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
