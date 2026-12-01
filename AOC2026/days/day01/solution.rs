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
fn multiply_ranked_ids(input: &str, order: FrequencyOrder) -> Result<String, String> {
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
    let result = ranked_ids
        .iter()
        .take(3)
        .try_fold(1_u64, |product, &(id, _)| product.checked_mul(id))
        .ok_or("Dépassement numérique lors de la multiplication.")?;

    Ok(result.to_string())
}

/// Partie 1 : produit des trois identifiants
/// les plus fréquents.
pub fn part1(input: &str) -> Result<String, String> {
    multiply_ranked_ids(input, FrequencyOrder::MostCommon)
}

/// Partie 2 : produit des trois identifiants
/// les moins fréquents.
pub fn part2(input: &str) -> Result<String, String> {
    multiply_ranked_ids(input, FrequencyOrder::LeastCommon)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
