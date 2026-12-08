// ============================================
// Advent of Code 2026 - Jour 08
// Word Pass
// ============================================

#[path = "reverse.rs"]
mod reverse;

const PART2_OFFSET: u64 = 100_000_000_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Parameters {
    seed: Vec<u8>,
    start: usize,
    length: usize,
}

// ============================================
// Parsing des donnees
// ============================================

fn parse_input(input: &str) -> Result<Parameters, String> {
    let mut seed = None;
    let mut start = None;
    let mut length = None;

    for line in input.lines() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let (key, value) = line
            .split_once(':')
            .ok_or_else(|| format!("Ligne invalide : {line}"))?;

        let value = value.trim();

        match key.trim() {
            "Seed" => {
                if seed.is_some() {
                    return Err("Graine dupliquee.".to_string());
                }

                if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_alphabetic()) {
                    return Err("Graine invalide.".to_string());
                }

                seed = Some(value.as_bytes().to_vec());
            }

            "Password start" => {
                if start.is_some() {
                    return Err("Position dupliquee.".to_string());
                }

                let position = value
                    .parse::<usize>()
                    .map_err(|_| "Position invalide.".to_string())?;

                if position == 0 {
                    return Err("La position doit commencer a 1.".to_string());
                }

                start = Some(position);
            }

            "Password length" => {
                if length.is_some() {
                    return Err("Longueur dupliquee.".to_string());
                }

                let size = value
                    .parse::<usize>()
                    .map_err(|_| "Longueur invalide.".to_string())?;

                if size == 0 {
                    return Err("La longueur doit etre positive.".to_string());
                }

                length = Some(size);
            }

            _ => {
                return Err(format!("Parametre inconnu : {key}"));
            }
        }
    }

    Ok(Parameters {
        seed: seed.ok_or_else(|| "Graine manquante.".to_string())?,

        start: start.ok_or_else(|| "Position manquante.".to_string())?,

        length: length.ok_or_else(|| "Longueur manquante.".to_string())?,
    })
}

// ============================================
// V1 - Construction complete
// ============================================

#[cfg(test)]
fn generate_sequence_v1(seed: &[u8], required_length: usize) -> Result<Vec<u8>, String> {
    let mut sequence = seed.to_vec();

    let mut step = 1_usize;

    while sequence.len() < required_length {
        // Conversion de la position N en indice N - 1.
        let source_start = step - 1;

        // Borne exclusive de la zone a copier.
        let source_end = source_start
            .checked_add(step)
            .ok_or_else(|| "Depassement de la taille maximale.".to_string())?;

        // Les caracteres doivent exister avant la copie.
        if source_end > sequence.len() {
            return Err(format!(
                "Etape {step} impossible : \
                     chaine trop courte."
            ));
        }

        // Copie temporaire des N caracteres inverses.
        let reversed: Vec<u8> = sequence[source_start..source_end]
            .iter()
            .rev()
            .copied()
            .collect();

        sequence.extend(reversed);

        step = step
            .checked_add(1)
            .ok_or_else(|| "Depassement du nombre d'etapes.".to_string())?;
    }

    Ok(sequence)
}

// ============================================
// Extraction du mot de passe
// ============================================

fn password_bounds(parameters: &Parameters) -> Result<(usize, usize), String> {
    let start = parameters
        .start
        .checked_sub(1)
        .ok_or_else(|| "Position de depart invalide.".to_string())?;

    let end = start
        .checked_add(parameters.length)
        .ok_or_else(|| "Depassement des bornes du mot de passe.".to_string())?;

    Ok((start, end))
}

#[cfg(test)]
fn extract_password(sequence: &[u8], start: usize, end: usize) -> Result<String, String> {
    let password = sequence
        .get(start..end)
        .ok_or_else(|| "Mot de passe hors limites.".to_string())?;

    String::from_utf8(password.to_vec()).map_err(|_| "Mot de passe UTF-8 invalide.".to_string())
}

// ============================================
// Solveurs
// ============================================

#[cfg(test)]
fn solve_part1_v1(input: &str) -> Result<String, String> {
    let parameters = parse_input(input)?;

    let (start, end) = password_bounds(&parameters)?;

    let sequence = generate_sequence_v1(&parameters.seed, end)?;

    extract_password(&sequence, start, end)
}

pub fn part1(input: &str) -> Result<String, String> {
    solve_part1_v5(input)
}

// ============================================
// V1 - Partie 2 : resolution inverse
// ============================================

#[cfg(test)]
fn solve_part2_v1(input: &str) -> Result<String, String> {
    let parameters = parse_input(input)?;

    let (start, end) = password_bounds(&parameters)?;

    let start = u64::try_from(start).map_err(|_| "Position trop grande.".to_string())?;

    let end = u64::try_from(end).map_err(|_| "Position trop grande.".to_string())?;

    // Application du nouveau protocole.
    let start = start
        .checked_add(PART2_OFFSET)
        .ok_or_else(|| "Depassement de la position de depart.".to_string())?;

    let end = end
        .checked_add(PART2_OFFSET)
        .ok_or_else(|| "Depassement de la position de fin.".to_string())?;

    reverse::extract(&parameters.seed, start, end)
}

pub fn part2(input: &str) -> Result<String, String> {
    solve_part2_v4(input)
}

// ============================================
// V2 - Partie 1 : generation sans temporaire
// ============================================

#[cfg(test)]
fn generate_sequence_v2(seed: &[u8], required_length: usize) -> Result<Vec<u8>, String> {
    let mut sequence = seed.to_vec();

    let mut step = 1_usize;

    while sequence.len() < required_length {
        let source_start = step - 1;

        let source_end = source_start
            .checked_add(step)
            .ok_or_else(|| "Depassement de la taille maximale.".to_string())?;

        if source_end > sequence.len() {
            return Err(format!(
                "Etape {step} impossible : \
                     chaine trop courte."
            ));
        }

        // Les indices sources appartiennent tous
        // a la chaine avant le debut de l'etape.
        // Aucun vecteur temporaire n'est necessaire.
        for index in (source_start..source_end).rev() {
            let character = sequence[index];
            sequence.push(character);
        }

        step = step
            .checked_add(1)
            .ok_or_else(|| "Depassement du nombre d'etapes.".to_string())?;
    }

    Ok(sequence)
}

#[cfg(test)]
fn solve_part1_v2(input: &str) -> Result<String, String> {
    let parameters = parse_input(input)?;

    let (start, end) = password_bounds(&parameters)?;

    let sequence = generate_sequence_v2(&parameters.seed, end)?;

    extract_password(&sequence, start, end)
}

// ============================================
// V2 - Partie 2 : inversion mathematique
// ============================================

#[cfg(test)]
fn solve_part2_v2(input: &str) -> Result<String, String> {
    let parameters = parse_input(input)?;

    let (start, end) = password_bounds(&parameters)?;

    let start = u64::try_from(start).map_err(|_| "Position trop grande.".to_string())?;

    let end = u64::try_from(end).map_err(|_| "Position trop grande.".to_string())?;

    let start = start
        .checked_add(PART2_OFFSET)
        .ok_or_else(|| "Depassement de la position de depart.".to_string())?;

    let end = end
        .checked_add(PART2_OFFSET)
        .ok_or_else(|| "Depassement de la position de fin.".to_string())?;

    reverse::extract_v2(&parameters.seed, start, end)
}

// ============================================
// V3 - Partie 1 : generation preallouee
// ============================================

#[cfg(test)]
fn generate_sequence_v3(seed: &[u8], required_length: usize) -> Result<Vec<u8>, String> {
    let capacity = required_length.max(seed.len());

    let mut sequence = Vec::new();

    // Reservation unique avant la generation.
    sequence
        .try_reserve_exact(capacity)
        .map_err(|_| "Allocation de la chaine impossible.".to_string())?;

    sequence.extend_from_slice(seed);

    let mut step = 1_usize;

    while sequence.len() < required_length {
        let source_start = step - 1;

        let source_end = source_start
            .checked_add(step)
            .ok_or_else(|| "Depassement de la taille maximale.".to_string())?;

        // Verification du bloc source complet.
        if source_end > sequence.len() {
            return Err(format!(
                "Etape {step} impossible : \
                     chaine trop courte."
            ));
        }

        let remaining = required_length - sequence.len();

        // Seule la partie utile du dernier bloc
        // doit etre ajoutee.
        let count = step.min(remaining);

        let useful_start = source_end - count;

        for index in (useful_start..source_end).rev() {
            let character = sequence[index];
            sequence.push(character);
        }

        step = step
            .checked_add(1)
            .ok_or_else(|| "Depassement du nombre d'etapes.".to_string())?;
    }

    Ok(sequence)
}

#[cfg(test)]
fn solve_part1_v3(input: &str) -> Result<String, String> {
    let parameters = parse_input(input)?;

    let (start, end) = password_bounds(&parameters)?;

    let sequence = generate_sequence_v3(&parameters.seed, end)?;

    extract_password(&sequence, start, end)
}

// ============================================
// V3 - Partie 2 : cache des blocs
// ============================================

#[cfg(test)]
fn solve_part2_v3(input: &str) -> Result<String, String> {
    let parameters = parse_input(input)?;

    let (start, end) = password_bounds(&parameters)?;

    let start = u64::try_from(start).map_err(|_| "Position trop grande.".to_string())?;

    let end = u64::try_from(end).map_err(|_| "Position trop grande.".to_string())?;

    let start = start
        .checked_add(PART2_OFFSET)
        .ok_or_else(|| "Depassement de la position de depart.".to_string())?;

    let end = end
        .checked_add(PART2_OFFSET)
        .ok_or_else(|| "Depassement de la position de fin.".to_string())?;

    reverse::extract_v3(&parameters.seed, start, end)
}

// ============================================
// V4 - Solveur commun par intervalles
// ============================================

fn solve_with_offset_v4(input: &str, offset: u64) -> Result<String, String> {
    let parameters = parse_input(input)?;

    let (start, end) = password_bounds(&parameters)?;

    let start = u64::try_from(start).map_err(|_| "Position trop grande.".to_string())?;

    let end = u64::try_from(end).map_err(|_| "Position trop grande.".to_string())?;

    let start = start
        .checked_add(offset)
        .ok_or_else(|| "Depassement de la position de depart.".to_string())?;

    let end = end
        .checked_add(offset)
        .ok_or_else(|| "Depassement de la position de fin.".to_string())?;

    reverse::extract_v4(&parameters.seed, start, end)
}

// Partie 1 : position originale.
#[cfg(test)]
fn solve_part1_v4(input: &str) -> Result<String, String> {
    solve_with_offset_v4(input, 0)
}

// Partie 2 : nouveau protocole.
fn solve_part2_v4(input: &str) -> Result<String, String> {
    solve_with_offset_v4(input, PART2_OFFSET)
}

// ============================================
// V5 - Parsing emprunte
// ============================================

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParametersV5<'a> {
    seed: &'a [u8],
    start: u64,
    length: u64,
}

fn parse_input_v5(input: &str) -> Result<ParametersV5<'_>, String> {
    let mut seed = None;
    let mut start = None;
    let mut length = None;

    for line in input.lines() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let (key, value) = line
            .split_once(':')
            .ok_or_else(|| format!("Ligne invalide : {line}"))?;

        let value = value.trim();

        match key.trim() {
            "Seed" => {
                if seed.is_some() {
                    return Err("Graine dupliquee.".to_string());
                }

                if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_alphabetic()) {
                    return Err("Graine invalide.".to_string());
                }

                // Emprunt direct du texte d'entree.
                seed = Some(value.as_bytes());
            }

            "Password start" => {
                if start.is_some() {
                    return Err("Position dupliquee.".to_string());
                }

                let position = value
                    .parse::<u64>()
                    .map_err(|_| "Position invalide.".to_string())?;

                if position == 0 {
                    return Err("La position doit commencer a 1.".to_string());
                }

                start = Some(position);
            }

            "Password length" => {
                if length.is_some() {
                    return Err("Longueur dupliquee.".to_string());
                }

                let size = value
                    .parse::<u64>()
                    .map_err(|_| "Longueur invalide.".to_string())?;

                if size == 0 {
                    return Err("La longueur doit etre positive.".to_string());
                }

                length = Some(size);
            }

            _ => {
                return Err(format!("Parametre inconnu : {key}"));
            }
        }
    }

    Ok(ParametersV5 {
        seed: seed.ok_or_else(|| "Graine manquante.".to_string())?,

        start: start.ok_or_else(|| "Position manquante.".to_string())?,

        length: length.ok_or_else(|| "Longueur manquante.".to_string())?,
    })
}

// ============================================
// V5 - Solveur commun optimise
// ============================================

fn solve_with_offset_v5(input: &str, offset: u64) -> Result<String, String> {
    let parameters = parse_input_v5(input)?;

    let start = (parameters.start - 1)
        .checked_add(offset)
        .ok_or_else(|| "Depassement de la position de depart.".to_string())?;

    let end = start
        .checked_add(parameters.length)
        .ok_or_else(|| "Depassement de la position de fin.".to_string())?;

    reverse::extract_v5(parameters.seed, start, end)
}

fn solve_part1_v5(input: &str) -> Result<String, String> {
    solve_with_offset_v5(input, 0)
}

#[cfg(test)]
fn solve_part2_v5(input: &str) -> Result<String, String> {
    solve_with_offset_v5(input, PART2_OFFSET)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
