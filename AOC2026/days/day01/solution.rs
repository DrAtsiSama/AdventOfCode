use std::collections::HashMap;

/// Définit le critère de sélection des identifiants.
enum FrequencyOrder {
    MostCommon,
    LeastCommon,
}

/// Compte le nombre d'apparitions de chaque identifiant.
fn count_ids(input: &str) -> Result<HashMap<u64, usize>, String> {
    let mut frequencies = HashMap::new();

    for (index, line) in input.lines().enumerate() {
        let line = line.trim();

        // Ignorer les éventuelles lignes vides.
        if line.is_empty() {
            continue;
        }

        // Convertir la ligne en entier non signé.
        let id = line
            .parse::<u64>()
            .map_err(|_| format!("Identifiant invalide à la ligne {} : {line}", index + 1))?;

        // Créer ou incrémenter le compteur.
        *frequencies.entry(id).or_insert(0) += 1;
    }

    Ok(frequencies)
}

/// Sélectionne trois identifiants selon leur fréquence
/// et retourne leur produit.
#[cfg(test)]
fn multiply_ranked_ids_v2(input: &str, order: FrequencyOrder) -> Result<String, String> {
    let frequencies = count_ids(input)?;

    if frequencies.len() < 3 {
        return Err("Au moins trois identifiants distincts sont nécessaires.".to_string());
    }

    // Transformer les fréquences en vecteur de tuples.
    let mut ranked_ids: Vec<(u64, usize)> = frequencies.into_iter().collect();

    // Adapter le sens du tri au critère demandé.
    ranked_ids.sort_unstable_by(|a, b| {
        let frequency_comparison = match order {
            FrequencyOrder::MostCommon => b.1.cmp(&a.1),
            FrequencyOrder::LeastCommon => a.1.cmp(&b.1),
        };

        // Garantir un classement déterministe en cas
        // d'égalité entre deux fréquences.
        frequency_comparison.then_with(|| a.0.cmp(&b.0))
    });

    // Refuser une sélection ambiguë à la frontière
    // entre le troisième et le quatrième identifiant.
    if ranked_ids.len() > 3 && ranked_ids[2].1 == ranked_ids[3].1 {
        return Err(
            "Impossible de départager les troisième et quatrième identifiants.".to_string(),
        );
    }

    // Calculer le produit des trois identifiants retenus.
    // Un produit contenant zéro est toujours nul.
    // Éviter un dépassement numérique intermédiaire.
    if ranked_ids.iter().take(3).any(|&(id, _)| id == 0) {
        return Ok("0".to_string());
    }

    let result = ranked_ids
        .iter()
        .take(3)
        .try_fold(1_u64, |product, &(id, _)| product.checked_mul(id))
        .ok_or("Dépassement numérique lors de la multiplication.")?;

    Ok(result.to_string())
}

/// Taille du tableau de fréquences optimisé.
///
/// Les identifiants supérieurs ou égaux à cette limite
/// sont traités avec une HashMap.
const FREQUENCY_TABLE_SIZE: usize = 1000;

/// Sélectionne les trois meilleurs identifiants à partir
/// d'un ensemble de couples (identifiant, fréquence).
///
/// Cette fonction est commune aux versions V3 et V4.
fn select_ranked_ids(
    frequencies: impl IntoIterator<Item = (u64, usize)>,
    order: FrequencyOrder,
) -> Result<String, String> {
    // Conserver quatre candidats pour détecter les égalités
    // entre le troisième et le quatrième identifiant.
    let mut best: [Option<(u64, usize)>; 4] = [None; 4];

    for candidate in frequencies {
        // Un identifiant absent ne doit pas être sélectionné.
        if candidate.1 == 0 {
            continue;
        }

        for position in 0..best.len() {
            let is_better = match best[position] {
                None => true,
                Some(current) => {
                    let comparison = match order {
                        FrequencyOrder::MostCommon => current.1.cmp(&candidate.1),
                        FrequencyOrder::LeastCommon => candidate.1.cmp(&current.1),
                    };

                    comparison.then_with(|| candidate.0.cmp(&current.0)).is_lt()
                }
            };

            if is_better {
                // Décaler les candidats moins bien classés.
                for index in (position + 1..best.len()).rev() {
                    best[index] = best[index - 1];
                }

                best[position] = Some(candidate);
                break;
            }
        }
    }

    // Vérifier qu'au moins trois identifiants sont présents.
    if best[2].is_none() {
        return Err("Au moins trois identifiants distincts sont nécessaires.".to_string());
    }

    // Vérifier que la sélection n'est pas ambiguë.
    if let (Some(third), Some(fourth)) = (best[2], best[3])
        && third.1 == fourth.1
    {
        return Err(
            "Impossible de départager les troisième et quatrième identifiants.".to_string(),
        );
    }

    // Calculer le produit des trois identifiants retenus.
    // Un produit contenant zéro est toujours nul.
    // Éviter un dépassement numérique intermédiaire.
    if best.iter().take(3).flatten().any(|&(id, _)| id == 0) {
        return Ok("0".to_string());
    }

    let result = best
        .iter()
        .take(3)
        .flatten()
        .try_fold(1_u64, |product, &(id, _)| product.checked_mul(id))
        .ok_or("Dépassement numérique lors de la multiplication.")?;

    Ok(result.to_string())
}

/// V3 : comptage avec une HashMap et sélection directe.
fn multiply_ranked_ids_v3(input: &str, order: FrequencyOrder) -> Result<String, String> {
    let frequencies = count_ids(input)?;

    select_ranked_ids(frequencies, order)
}

/// V4 : comptage dans un tableau de taille fixe.
///
/// Si un identifiant dépasse la capacité du tableau,
/// revenir à la version générique utilisant une HashMap.
fn multiply_ranked_ids_v4(input: &str, order: FrequencyOrder) -> Result<String, String> {
    let mut frequencies = [0_usize; FREQUENCY_TABLE_SIZE];

    for (index, line) in input.lines().enumerate() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let id = line
            .parse::<u64>()
            .map_err(|_| format!("Identifiant invalide à la ligne {} : {line}", index + 1))?;

        // Ne pas limiter artificiellement les identifiants
        // autorisés par l'énoncé.
        if id >= FREQUENCY_TABLE_SIZE as u64 {
            return multiply_ranked_ids_v3(input, order);
        }

        // L'identifiant devient directement un indice.
        frequencies[id as usize] += 1;
    }

    // Transformer le tableau en couples (id, fréquence)
    // sans créer de vecteur intermédiaire.
    let candidates = frequencies
        .into_iter()
        .enumerate()
        .map(|(id, count)| (id as u64, count));

    select_ranked_ids(candidates, order)
}

/// Partie 1 : produit des trois identifiants
/// les plus fréquents.
pub fn part1(input: &str) -> Result<String, String> {
    multiply_ranked_ids_v4(input, FrequencyOrder::MostCommon)
}

/// Partie 2 : produit des trois identifiants
/// les moins fréquents.
pub fn part2(input: &str) -> Result<String, String> {
    multiply_ranked_ids_v4(input, FrequencyOrder::LeastCommon)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
