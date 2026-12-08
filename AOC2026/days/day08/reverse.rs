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
#[cfg(test)]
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
#[cfg(test)]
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
#[cfg(test)]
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
#[cfg(test)]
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

// ============================================
// V2 - Inversion mathematique directe
// ============================================

// Retrouve directement l'etape contenant un indice
// par inversion des nombres triangulaires.
//
// Les calculs intermediaires utilisent u128 pour
// supporter toute la plage des indices u64.
pub(super) fn find_step_v2(seed_length: u64, index: u64) -> u64 {
    if index < seed_length {
        return 0;
    }

    let q = u128::from(index - seed_length);

    let discriminant = 1 + 8 * q;

    let root = discriminant.isqrt();

    root.div_ceil(2) as u64
}

// Calcule l'indice source sans recherche dichotomique.
#[cfg(test)]
pub(super) fn previous_index_v2(seed_length: u64, index: u64) -> Result<u64, String> {
    if index < seed_length {
        return Ok(index);
    }

    let step = find_step_v2(seed_length, index);

    let previous_length = sequence_length(seed_length, step - 1);

    let offset = u128::from(index) - previous_length;

    let source_end = 2 * u128::from(step) - 2;

    let source = source_end
        .checked_sub(offset)
        .ok_or_else(|| "Indice source invalide.".to_string())?;

    if source >= previous_length {
        return Err(format!(
            "Etape {step} impossible : \
                 chaine trop courte."
        ));
    }

    u64::try_from(source).map_err(|_| "Depassement de l'indice source.".to_string())
}

// Resolution d'un caractere avec la formule directe.
#[cfg(test)]
pub(super) fn resolve_character_v2(seed: &[u8], mut index: u64) -> Result<u8, String> {
    let seed_length = u64::try_from(seed.len()).map_err(|_| "Graine trop longue.".to_string())?;

    let end = index
        .checked_add(1)
        .ok_or_else(|| "Depassement de l'indice maximal.".to_string())?;

    validate_sequence(seed_length, end)?;

    while index >= seed_length {
        let previous = previous_index_v2(seed_length, index)?;

        if previous >= index {
            return Err("La resolution inverse ne progresse pas.".to_string());
        }

        index = previous;
    }

    Ok(seed[index as usize])
}

// Extraction V2 : chaque caractere est encore
// traite independamment, mais sans dichotomie.
#[cfg(test)]
pub(super) fn extract_v2(seed: &[u8], start: u64, end: u64) -> Result<String, String> {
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
        password.push(resolve_character_v2(seed, index)?);
    }

    String::from_utf8(password).map_err(|_| "Mot de passe UTF-8 invalide.".to_string())
}

// ============================================
// V3 - Mutualisation des blocs triangulaires
// ============================================

// Informations necessaires pour retrouver
// l'origine des caracteres d'un meme bloc.
#[cfg(test)]
#[derive(Debug, Clone, Copy, Default)]
struct CachedBlock {
    start: u128,
    end: u128,
    source_end: u64,
}

#[cfg(test)]
impl CachedBlock {
    fn contains(&self, index: u64) -> bool {
        let index = u128::from(index);

        self.start <= index && index < self.end
    }

    fn from_index(seed_length: u64, index: u64) -> Self {
        let step = find_step_v2(seed_length, index);

        Self {
            start: sequence_length(seed_length, step - 1),
            end: sequence_length(seed_length, step),
            source_end: 2 * step - 2,
        }
    }

    fn previous_index(&self, index: u64) -> u64 {
        let offset = u128::from(index) - self.start;

        self.source_end - offset as u64
    }
}

// Un cache par profondeur de resolution.
//
// 64 entrees suffisent pour les indices u64.
// Le cache est reutilise entre les caracteres.
#[cfg(test)]
const CACHE_DEPTH_V3: usize = 64;

#[cfg(test)]
fn resolve_cached_v3(
    seed: &[u8],
    mut index: u64,
    cache: &mut [CachedBlock; CACHE_DEPTH_V3],
) -> Result<u8, String> {
    let seed_length = seed.len() as u64;

    let mut depth = 0_usize;

    while index >= seed_length {
        let block = cache
            .get_mut(depth)
            .ok_or_else(|| "Profondeur maximale atteinte.".to_string())?;

        // Les indices voisins peuvent appartenir
        // au meme bloc que le caractere precedent.
        if !block.contains(index) {
            *block = CachedBlock::from_index(seed_length, index);
        }

        let previous = block.previous_index(index);

        if previous >= index {
            return Err("La resolution inverse ne progresse pas.".to_string());
        }

        index = previous;
        depth += 1;
    }

    Ok(seed[index as usize])
}

// Extraction avec validation unique et cache
// partage entre tous les caracteres.
#[cfg(test)]
pub(super) fn extract_v3(seed: &[u8], start: u64, end: u64) -> Result<String, String> {
    if start >= end {
        return Err("Bornes du mot de passe invalides.".to_string());
    }

    validate_sequence(seed.len() as u64, end)?;

    let length = usize::try_from(end - start).map_err(|_| "Mot de passe trop long.".to_string())?;

    let mut password = Vec::new();

    password
        .try_reserve_exact(length)
        .map_err(|_| "Allocation du mot de passe impossible.".to_string())?;

    let mut cache = [CachedBlock::default(); CACHE_DEPTH_V3];

    for index in start..end {
        password.push(resolve_cached_v3(seed, index, &mut cache)?);
    }

    String::from_utf8(password).map_err(|_| "Mot de passe UTF-8 invalide.".to_string())
}

// ============================================
// V4 - Resolution inverse par intervalles
// ============================================

// Represente un intervalle semi-ouvert.
//
// reversed indique le sens de lecture :
// false : start vers end
// true  : end - 1 vers start
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct IntervalV4 {
    start: u64,
    end: u64,
    reversed: bool,
}

// Transforme un intervalle contenu dans un bloc
// triangulaire en son intervalle source.
//
// Chaque transformation inverse l'orientation.
fn map_interval_v4(interval: IntervalV4, block_start: u64, step: u64) -> IntervalV4 {
    let source_end = 2 * step - 2;

    let first_offset = interval.start - block_start;
    let last_offset = interval.end - 1 - block_start;

    IntervalV4 {
        start: source_end - last_offset,
        end: source_end - first_offset + 1,
        reversed: !interval.reversed,
    }
}

// Resout un intervalle en le decoupant aux
// frontieres des blocs triangulaires.
//
// Les sous-intervalles sont traites dans leur
// ordre de lecture, sans stockage intermediaire.
fn resolve_interval_v4(seed: &[u8], interval: IntervalV4, output: &mut Vec<u8>) {
    let seed_length = seed.len() as u64;

    let mut start = interval.start;
    let mut end = interval.end;

    while start < end {
        // Intervalle entierement dans la graine.
        if end <= seed_length {
            let slice = &seed[start as usize..end as usize];

            if interval.reversed {
                output.extend(slice.iter().rev().copied());
            } else {
                output.extend_from_slice(slice);
            }

            return;
        }

        if interval.reversed {
            // Parcours depuis la droite.
            let step = find_step_v2(seed_length, end - 1);

            let block_start = sequence_length(seed_length, step - 1) as u64;

            let chunk_start = start.max(block_start);

            let chunk = IntervalV4 {
                start: chunk_start,
                end,
                reversed: true,
            };

            let source = map_interval_v4(chunk, block_start, step);

            resolve_interval_v4(seed, source, output);

            // Poursuite vers les blocs precedents.
            end = chunk_start;
        } else {
            // Parcours depuis la gauche.
            if start < seed_length {
                output.extend_from_slice(&seed[start as usize..seed_length as usize]);

                start = seed_length;
                continue;
            }

            let step = find_step_v2(seed_length, start);

            let block_start = sequence_length(seed_length, step - 1) as u64;

            // La longueur du bloc peut depasser u64::MAX.
            // La borne demandee reste representable.
            let block_end = sequence_length(seed_length, step);

            let chunk_end = u128::from(end).min(block_end) as u64;

            let chunk = IntervalV4 {
                start,
                end: chunk_end,
                reversed: false,
            };

            let source = map_interval_v4(chunk, block_start, step);

            resolve_interval_v4(seed, source, output);

            // Poursuite vers les blocs suivants.
            start = chunk_end;
        }
    }
}

// Point d'entree commun aux deux parties.
//
// Les bornes et la graine sont validees une seule
// fois avant la resolution recursive.
pub(super) fn extract_v4(seed: &[u8], start: u64, end: u64) -> Result<String, String> {
    if start >= end {
        return Err("Bornes du mot de passe invalides.".to_string());
    }

    validate_sequence(seed.len() as u64, end)?;

    let length = usize::try_from(end - start).map_err(|_| "Mot de passe trop long.".to_string())?;

    let mut password = Vec::new();

    password
        .try_reserve_exact(length)
        .map_err(|_| "Allocation du mot de passe impossible.".to_string())?;

    let interval = IntervalV4 {
        start,
        end,
        reversed: false,
    };

    resolve_interval_v4(seed, interval, &mut password);

    debug_assert_eq!(password.len(), length);

    String::from_utf8(password).map_err(|_| "Mot de passe UTF-8 invalide.".to_string())
}

// ============================================
// V5 - Resolution inverse optimisee
// ============================================

// Utilise une racine carree sur 64 bits lorsque
// le discriminant est representable.
//
// Repli vers la V2 pour les indices extremes.
pub(super) fn find_step_v5(seed_length: u64, index: u64) -> u64 {
    if index < seed_length {
        return 0;
    }

    let q = index - seed_length;

    if q <= (u64::MAX - 1) / 8 {
        let root = (1 + 8 * q).isqrt();

        root.div_ceil(2)
    } else {
        find_step_v2(seed_length, index)
    }
}

// Calcule les bornes du bloc contenant index.
//
// La borne superieure est saturee a u64::MAX
// car les intervalles utilisent des bornes
// exclusives representables sur 64 bits.
fn block_bounds_v5(seed_length: u64, index: u64) -> (u64, u64, u64) {
    let step = find_step_v5(seed_length, index);

    let previous = step - 1;

    let start = if previous <= u64::from(u32::MAX) {
        seed_length + previous * step / 2
    } else {
        sequence_length(seed_length, previous) as u64
    };

    let end = start.saturating_add(step);

    (step, start, end)
}

// Resolution hybride :
//
// - Remontee iterative pour un intervalle complet.
// - Recursion uniquement lors d'un decoupage.
// - Copie directe lorsque la graine est atteinte.
fn resolve_interval_v5(seed: &[u8], mut interval: IntervalV4, output: &mut Vec<u8>) {
    let seed_length = seed.len() as u64;

    while interval.start < interval.end {
        if interval.end <= seed_length {
            let slice = &seed[interval.start as usize..interval.end as usize];

            if interval.reversed {
                output.extend(slice.iter().rev().copied());
            } else {
                output.extend_from_slice(slice);
            }

            return;
        }

        // Prefixe directement disponible dans la graine.
        if !interval.reversed && interval.start < seed_length {
            output.extend_from_slice(&seed[interval.start as usize..seed_length as usize]);

            interval.start = seed_length;
            continue;
        }

        // Choix du premier bloc selon le sens de lecture.
        let index = if interval.reversed {
            interval.end - 1
        } else {
            interval.start
        };

        let (step, block_start, block_end) = block_bounds_v5(seed_length, index);

        let chunk = IntervalV4 {
            start: interval.start.max(block_start),
            end: interval.end.min(block_end),
            reversed: interval.reversed,
        };

        let source = map_interval_v4(chunk, block_start, step);

        // L'intervalle entier appartient au meme bloc :
        // aucun appel recursif supplementaire.
        if chunk.start == interval.start && chunk.end == interval.end {
            interval = source;
            continue;
        }

        // Un decoupage est necessaire.
        resolve_interval_v5(seed, source, output);

        // Traite ensuite la partie restante.
        if interval.reversed {
            interval.end = chunk.start;
        } else {
            interval.start = chunk.end;
        }
    }
}

pub(super) fn extract_v5(seed: &[u8], start: u64, end: u64) -> Result<String, String> {
    if start >= end {
        return Err("Bornes du mot de passe invalides.".to_string());
    }

    validate_sequence(seed.len() as u64, end)?;

    let length = usize::try_from(end - start).map_err(|_| "Mot de passe trop long.".to_string())?;

    let mut password = Vec::new();

    password
        .try_reserve_exact(length)
        .map_err(|_| "Allocation du mot de passe impossible.".to_string())?;

    resolve_interval_v5(
        seed,
        IntervalV4 {
            start,
            end,
            reversed: false,
        },
        &mut password,
    );

    debug_assert_eq!(password.len(), length);

    String::from_utf8(password).map_err(|_| "Mot de passe UTF-8 invalide.".to_string())
}
