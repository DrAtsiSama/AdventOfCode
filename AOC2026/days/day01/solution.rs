use std::collections::HashMap;

/// Compte le nombre d'apparitions de chaque identifiant.
fn count_ids(input: &str) -> Result<HashMap<u64, usize>, String> {
    let mut frequencies = HashMap::new();

    for (index, line) in input.lines().enumerate() {
        let line = line.trim();

        // Ignorer les éventuelles lignes vides.
        if line.is_empty() {
            continue;
        }

        // Convertir la chaîne de caractères en entier positif ou nul.
        let id = line
            .parse::<u64>()
            .map_err(|_| format!("Identifiant invalide à la ligne {} : {line}", index + 1))?;

        // Créer un compteur à zéro si l'identifiant
        // n'existe pas encore, puis l'incrémenter.
        *frequencies.entry(id).or_insert(0) += 1;
    }

    Ok(frequencies)
}

/// Résolution de la première partie.
///
/// Recherche les trois identifiants les plus fréquents
/// et retourne leur produit.
pub fn part1(input: &str) -> Result<String, String> {
    let frequencies = count_ids(input)?;

    if frequencies.len() < 3 {
        return Err("Au moins trois identifiants distincts sont nécessaires.".to_string());
    }

    // Transformer la HashMap en tableau de couples :
    // (identifiant, nombre d'occurrences).
    let mut ranked_ids: Vec<(u64, usize)> = frequencies.into_iter().collect();

    // Trier par fréquence décroissante.
    // En cas d'égalité, utiliser l'identifiant croissant
    // pour obtenir un classement déterministe.
    ranked_ids.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    // Une égalité à la frontière du classement rendrait
    // la sélection des trois identifiants ambiguë.
    if ranked_ids.len() > 3 && ranked_ids[2].1 == ranked_ids[3].1 {
        return Err(
            "Impossible de départager les troisième et quatrième identifiants.".to_string(),
        );
    }

    // Multiplier les trois premiers identifiants.
    // checked_mul protège contre les dépassements numériques.
    let result = ranked_ids
        .iter()
        .take(3)
        .try_fold(1_u64, |product, &(id, _)| product.checked_mul(id))
        .ok_or("Dépassement numérique lors de la multiplication.")?;

    Ok(result.to_string())
}

/// Résolution de la deuxième partie.
pub fn part2(_input: &str) -> Result<String, String> {
    Err("Partie 2 non implémentée.".to_string())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
