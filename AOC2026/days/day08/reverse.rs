// ============================================
// Advent of Code 2026 - Jour 08
// Resolution inverse - V1
// ============================================

// Calcule le nombre de caracteres ajoutes
// apres N etapes.
//
// L'utilisation de u128 permet de manipuler
// les produits triangulaires sans debordement
// pour des indices de type u64.
pub(super) fn triangular(step: u64) -> u128 {
    let n = u128::from(step);

    n * (n + 1) / 2
}

// Longueur totale apres N etapes.
pub(super) fn sequence_length(seed_length: u64, step: u64) -> u128 {
    u128::from(seed_length) + triangular(step)
}

// Recherche la premiere etape dont la longueur
// totale est strictement superieure a l'indice.
//
// Les indices sont numerotes a partir de zero.
pub(super) fn find_step(seed_length: u64, index: u64) -> u64 {
    if index < seed_length {
        return 0;
    }

    let target = u128::from(index);

    // Recherche exponentielle d'une borne haute.
    let mut high = 1_u64;

    while sequence_length(seed_length, high) <= target {
        high *= 2;
    }

    // Recherche dichotomique de l'etape exacte.
    let mut low = 1_u64;

    while low < high {
        let middle = low + (high - low) / 2;

        if sequence_length(seed_length, middle) > target {
            high = middle;
        } else {
            low = middle + 1;
        }
    }

    low
}

// Retrouve l'indice d'origine d'un caractere
// ajoute pendant une etape.
pub(super) fn previous_index(seed_length: u64, index: u64) -> Result<u64, String> {
    if index < seed_length {
        return Ok(index);
    }

    let step = find_step(seed_length, index);

    let previous_length = sequence_length(seed_length, step - 1);

    let offset = u128::from(index) - previous_length;

    // Le bloc est copie en ordre inverse.
    let source_end = 2 * u128::from(step) - 2;

    let source = source_end
        .checked_sub(offset)
        .ok_or_else(|| "Indice source invalide.".to_string())?;

    // La source doit exister avant l'etape.
    if source >= previous_length {
        return Err(format!(
            "Etape {step} impossible : \
                 chaine trop courte."
        ));
    }

    u64::try_from(source).map_err(|_| "Depassement de l'indice source.".to_string())
}

// Verifie que toutes les etapes necessaires
// peuvent etre executees avec la graine.
//
// Une graine d'au moins deux lettres permet
// toutes les etapes. Une graine d'une lettre
// permet uniquement la premiere etape.
fn validate_sequence(seed_length: u64, end: u64) -> Result<(), String> {
    if seed_length == 0 {
        return Err("Graine vide.".to_string());
    }

    if seed_length == 1 && end > 2 {
        return Err("Graine trop courte pour cette position.".to_string());
    }

    Ok(())
}

// Remonte les indices jusqu'a retrouver
// un caractere appartenant a la graine.
pub(super) fn resolve_character(seed: &[u8], mut index: u64) -> Result<u8, String> {
    let seed_length = u64::try_from(seed.len()).map_err(|_| "Graine trop longue.".to_string())?;

    let end = index
        .checked_add(1)
        .ok_or_else(|| "Depassement de l'indice maximal.".to_string())?;

    validate_sequence(seed_length, end)?;

    while index >= seed_length {
        let previous = previous_index(seed_length, index)?;

        // Protection contre une boucle invalide.
        if previous >= index {
            return Err("La resolution inverse ne progresse pas.".to_string());
        }

        index = previous;
    }

    Ok(seed[index as usize])
}

// Extrait un mot de passe sans construire
// la chaine complete.
//
// start : indice de depart inclusif.
// end   : indice de fin exclusif.
pub(super) fn extract(seed: &[u8], start: u64, end: u64) -> Result<String, String> {
    if start >= end {
        return Err("Bornes du mot de passe invalides.".to_string());
    }

    validate_sequence(seed.len() as u64, end)?;

    let length = usize::try_from(end - start).map_err(|_| "Mot de passe trop long.".to_string())?;

    let mut password = Vec::new();

    password
        .try_reserve_exact(length)
        .map_err(|_| "Allocation du mot de passe impossible.".to_string())?;

    for index in start..end {
        password.push(resolve_character(seed, index)?);
    }

    String::from_utf8(password).map_err(|_| "Mot de passe UTF-8 invalide.".to_string())
}
