#[cfg(test)]
use std::collections::HashSet;

#[cfg(test)]
use std::collections::VecDeque;

/// Nombre maximal de pressions autorisées en partie 1.
const PART1_MAX_PRESSES: usize = 3;

/// Représente les différents boutons du micro-ondes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

/// Convertit une chaîne contenant uniquement des chiffres
/// décimaux en entier non signé.
fn parse_number(value: &str) -> Result<u64, String> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!("Nombre invalide : {value}."));
    }

    value
        .parse::<u64>()
        .map_err(|_| format!("Nombre hors limites : {value}."))
}

/// Interprète un bouton à partir de sa représentation textuelle.
fn parse_button(token: &str) -> Result<Button, String> {
    let content = token
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .ok_or_else(|| format!("Format de bouton invalide : {token}."))?;

    match content {
        "oct" => return Ok(Button::Octal),
        "bksp" => return Ok(Button::Backspace),
        _ => {}
    }

    if let Some(value) = content.strip_prefix('*') {
        return Ok(Button::Multiply(parse_number(value)?));
    }

    if let Some(value) = content.strip_prefix('/') {
        let divisor = parse_number(value)?;

        if divisor == 0 {
            return Err("Division par zéro interdite.".to_string());
        }

        return Ok(Button::Divide(divisor));
    }

    if let Some((source, target)) = content.split_once("->") {
        return Ok(Button::Replace(
            parse_number(source)?,
            parse_number(target)?,
        ));
    }

    Ok(Button::Append(parse_number(content)?))
}

/// Charge l'ensemble des boutons disponibles.
fn parse_buttons(input: &str) -> Result<Vec<Button>, String> {
    input.split_whitespace().map(parse_button).collect()
}

/// Applique une opération à la valeur affichée.
///
/// Les conversions textuelles sont volontairement conservées
/// dans cette première version pour faciliter sa compréhension.
fn apply_button(value: u64, button: Button) -> Result<u64, String> {
    match button {
        Button::Append(number) => {
            if value == 0 {
                return Ok(number);
            }

            format!("{value}{number}")
                .parse::<u64>()
                .map_err(|_| "Dépassement lors de la concaténation.".to_string())
        }

        Button::Multiply(multiplier) => value
            .checked_mul(multiplier)
            .ok_or_else(|| "Dépassement lors de la multiplication.".to_string()),

        Button::Divide(divisor) => value
            .checked_div(divisor)
            .ok_or_else(|| "Division par zéro interdite.".to_string()),

        Button::Replace(source, target) => {
            let source = source.to_string();
            let target = target.to_string();

            value
                .to_string()
                .replace(source.as_str(), target.as_str())
                .parse::<u64>()
                .map_err(|_| "Dépassement lors du remplacement.".to_string())
        }

        Button::Octal => format!("{value:o}")
            .parse::<u64>()
            .map_err(|_| "Dépassement lors de la conversion octale.".to_string()),

        Button::Backspace => Ok(value / 10),
    }
}

// ============================================
// V1 - Exploration exhaustive récursive
// ============================================

/// Explore toutes les séquences possibles.
///
/// L'ensemble élimine les doublons parmi les résultats,
/// mais les séquences redondantes restent explorées.
#[cfg(test)]
fn explore_v1(
    buttons: &[Button],
    value: u64,
    remaining_presses: usize,
    reachable: &mut HashSet<u64>,
) -> Result<(), String> {
    // La valeur est accessible même si toutes les pressions
    // disponibles n'ont pas encore été utilisées.
    reachable.insert(value);

    if remaining_presses == 0 {
        return Ok(());
    }

    for &button in buttons {
        let next_value = apply_button(value, button)?;

        explore_v1(buttons, next_value, remaining_presses - 1, reachable)?;
    }

    Ok(())
}

/// Retourne toutes les valeurs accessibles en partant de zéro.
#[cfg(test)]
fn reachable_numbers_v1(buttons: &[Button], max_presses: usize) -> Result<HashSet<u64>, String> {
    let mut reachable = HashSet::new();

    explore_v1(buttons, 0, max_presses, &mut reachable)?;

    Ok(reachable)
}

/// Calcule la somme des valeurs distinctes accessibles.
#[cfg(test)]
fn sum_reachable_v1(input: &str, max_presses: usize) -> Result<u64, String> {
    let buttons = parse_buttons(input)?;
    let reachable = reachable_numbers_v1(&buttons, max_presses)?;

    reachable.into_iter().try_fold(0_u64, |sum, value| {
        sum.checked_add(value)
            .ok_or_else(|| "Dépassement lors du calcul de la somme.".to_string())
    })
}

/// Partie 1 - Somme des valeurs accessibles
/// avec au maximum trois pressions.
pub fn part1(input: &str) -> Result<String, String> {
    sum_reachable_v5(input, PART1_MAX_PRESSES).map(|result| result.to_string())
}

// ============================================
// Partie 2 - Exploration complète V1
// ============================================

/// Valeur maximale affichable par le micro-ondes.
const MAX_DISPLAY_VALUE: u64 = 9999;

/// Applique un bouton en respectant la limite
/// de quatre chiffres.
///
/// Une opération dépassant cette limite est ignorée.
#[cfg(test)]
fn apply_button_bounded(value: u64, button: Button) -> Result<u64, String> {
    if value > MAX_DISPLAY_VALUE {
        return Err("Valeur initiale hors limites.".to_string());
    }

    // Une division par zéro reste une erreur.
    if matches!(button, Button::Divide(0)) {
        return Err("Division par zéro interdite.".to_string());
    }

    match apply_button(value, button) {
        Ok(next_value) if next_value <= MAX_DISPLAY_VALUE => Ok(next_value),
        Ok(_) => Ok(value),

        // Les autres erreurs possibles correspondent
        // à des dépassements numériques, donc également
        // à un dépassement de la limite d'affichage.
        Err(_) => Ok(value),
    }
}

/// Explore toutes les valeurs accessibles.
///
/// Chaque valeur est ajoutée une seule fois à la file,
/// ce qui garantit la terminaison malgré les cycles.
#[cfg(test)]
fn reachable_all_v1(buttons: &[Button]) -> Result<HashSet<u64>, String> {
    let mut reachable = HashSet::from([0_u64]);
    let mut queue = VecDeque::from([0_u64]);

    while let Some(value) = queue.pop_front() {
        for &button in buttons {
            let next_value = apply_button_bounded(value, button)?;

            if reachable.insert(next_value) {
                queue.push_back(next_value);
            }
        }
    }

    Ok(reachable)
}

/// Calcule la somme de toutes les valeurs accessibles.
#[cfg(test)]
fn sum_all_reachable_v1(input: &str) -> Result<u64, String> {
    let buttons = parse_buttons(input)?;
    let reachable = reachable_all_v1(&buttons)?;

    // La somme maximale possible est 49 995 000.
    Ok(reachable.into_iter().sum())
}

/// Partie 2 - Somme des valeurs accessibles
/// avec un nombre quelconque de pressions.
pub fn part2(input: &str) -> Result<String, String> {
    sum_all_reachable_v5(input).map(|result| result.to_string())
}

// ============================================
// V2 - Déduplication et accès direct
// ============================================

/// Explore les valeurs accessibles par niveaux.
///
/// Une même valeur n'est développée qu'une fois
/// pour chaque profondeur d'exploration.
#[cfg(test)]
fn reachable_numbers_v2(buttons: &[Button], max_presses: usize) -> Result<HashSet<u64>, String> {
    let mut reachable = HashSet::from([0_u64]);
    let mut current = HashSet::from([0_u64]);

    for _ in 0..max_presses {
        let mut next = HashSet::new();

        for &value in &current {
            for &button in buttons {
                let next_value = apply_button(value, button)?;

                next.insert(next_value);
            }
        }

        reachable.extend(next.iter().copied());

        if next.is_empty() {
            break;
        }

        current = next;
    }

    Ok(reachable)
}

/// Partie 1 - Somme des valeurs accessibles.
#[cfg(test)]
fn sum_reachable_v2(input: &str, max_presses: usize) -> Result<u64, String> {
    let buttons = parse_buttons(input)?;
    let reachable = reachable_numbers_v2(&buttons, max_presses)?;

    reachable.into_iter().try_fold(0_u64, |sum, value| {
        sum.checked_add(value)
            .ok_or_else(|| "Dépassement lors du calcul de la somme.".to_string())
    })
}

/// Nombre total de valeurs affichables.
const DISPLAY_STATE_COUNT: usize = 10_000;

/// Explore le graphe en utilisant directement
/// les valeurs affichées comme indices.
#[cfg(test)]
fn reachable_all_v2(buttons: &[Button]) -> Result<[bool; DISPLAY_STATE_COUNT], String> {
    let mut visited = [false; DISPLAY_STATE_COUNT];
    let mut queue = VecDeque::from([0_u64]);

    visited[0] = true;

    while let Some(value) = queue.pop_front() {
        for &button in buttons {
            let next_value = apply_button_bounded(value, button)?;

            let index = next_value as usize;

            if !visited[index] {
                visited[index] = true;
                queue.push_back(next_value);
            }
        }
    }

    Ok(visited)
}

/// Partie 2 - Somme des indices visités.
#[cfg(test)]
fn sum_all_reachable_v2(input: &str) -> Result<u64, String> {
    let buttons = parse_buttons(input)?;
    let visited = reachable_all_v2(&buttons)?;

    Ok(visited
        .iter()
        .enumerate()
        .filter_map(|(value, &is_visited)| is_visited.then_some(value as u64))
        .sum())
}

// ============================================
// V3 - Frontiere minimale et file compacte
// ============================================

/// Explore uniquement les valeurs nouvellement
/// decouvertes a chaque profondeur.
#[cfg(test)]
fn reachable_numbers_v3(buttons: &[Button], max_presses: usize) -> Result<HashSet<u64>, String> {
    let mut reachable = HashSet::from([0_u64]);
    let mut current = vec![0_u64];
    let mut next = Vec::new();

    for _ in 0..max_presses {
        next.clear();

        for &value in &current {
            for &button in buttons {
                let next_value = apply_button(value, button)?;

                // Une valeur deja connue n'a pas besoin
                // d'etre developpee une seconde fois.
                if reachable.insert(next_value) {
                    next.push(next_value);
                }
            }
        }

        if next.is_empty() {
            break;
        }

        // Reutilisation des allocations des deux vecteurs.
        std::mem::swap(&mut current, &mut next);
    }

    Ok(reachable)
}

/// Calcule la somme des valeurs accessibles en P1.
#[cfg(test)]
fn sum_reachable_v3(input: &str, max_presses: usize) -> Result<u64, String> {
    let buttons = parse_buttons(input)?;

    reachable_numbers_v3(&buttons, max_presses)?
        .into_iter()
        .try_fold(0_u64, |sum, value| {
            sum.checked_add(value)
                .ok_or_else(|| "Depassement lors du calcul de la somme.".to_string())
        })
}

/// Explore les valeurs affichables avec une file compacte.
///
/// La somme est calculee lors de chaque premiere
/// decouverte, sans parcours supplementaire.
#[cfg(test)]
fn reachable_all_v3(buttons: &[Button]) -> Result<(Vec<u16>, u64), String> {
    let mut visited = [false; DISPLAY_STATE_COUNT];

    let mut queue = Vec::<u16>::new();
    let mut cursor = 0;
    let mut sum = 0_u64;

    visited[0] = true;
    queue.push(0);

    while cursor < queue.len() {
        let value = u64::from(queue[cursor]);

        cursor += 1;

        for &button in buttons {
            let next_value = apply_button_bounded(value, button)?;
            let index = next_value as usize;

            if !visited[index] {
                visited[index] = true;

                // La limite de 9999 garantit la conversion.
                queue.push(next_value as u16);

                sum += next_value;
            }
        }
    }

    Ok((queue, sum))
}

/// Partie 2 - Somme calculee pendant l'exploration.
#[cfg(test)]
fn sum_all_reachable_v3(input: &str) -> Result<u64, String> {
    let buttons = parse_buttons(input)?;

    let (_, sum) = reachable_all_v3(&buttons)?;

    Ok(sum)
}

// ============================================
// V4 - Transformations arithmetiques
// ============================================

/// Convertit un resultat intermediaire en u64.
fn checked_result_v4(value: u128) -> Result<u64, String> {
    u64::try_from(value).map_err(|_| "Depassement numerique.".to_string())
}

/// Concatene deux nombres sans allocation textuelle.
fn append_v4(value: u64, number: u64) -> Result<u64, String> {
    if value == 0 {
        return Ok(number);
    }

    let digits = if number == 0 { 1 } else { number.ilog10() + 1 };

    let factor = 10_u128.pow(digits);

    let result = u128::from(value)
        .checked_mul(factor)
        .and_then(|v| v.checked_add(u128::from(number)))
        .ok_or_else(|| "Depassement lors de la concatenation.".to_string())?;

    checked_result_v4(result)
}

/// Remplace toutes les occurrences d'un chiffre.
///
/// Cette fonction est specialisee pour source et cible
/// compris entre 0 et 9.
fn replace_digit_v4(mut value: u64, source: u64, target: u64) -> Result<u64, String> {
    if value == 0 {
        return Ok(if source == 0 { target } else { 0 });
    }

    let mut result = 0_u128;
    let mut factor = 1_u128;

    while value != 0 {
        let digit = value % 10;

        let replacement = if digit == source { target } else { digit };

        result += u128::from(replacement) * factor;

        value /= 10;
        factor *= 10;
    }

    checked_result_v4(result)
}

/// Produit les chiffres octaux sous forme d'entier decimal.
fn octal_v4(mut value: u64) -> Result<u64, String> {
    let mut result = 0_u128;
    let mut factor = 1_u128;

    while value != 0 {
        result += u128::from(value % 8) * factor;

        value /= 8;
        factor *= 10;
    }

    checked_result_v4(result)
}

/// Applique les transformations numeriques V4.
fn apply_button_v4(value: u64, button: Button) -> Result<u64, String> {
    match button {
        Button::Append(number) => append_v4(value, number),

        Button::Multiply(multiplier) => value
            .checked_mul(multiplier)
            .ok_or_else(|| "Depassement lors de la multiplication.".to_string()),

        Button::Divide(divisor) => value
            .checked_div(divisor)
            .ok_or_else(|| "Division par zero interdite.".to_string()),

        Button::Replace(source, target) if source <= 9 && target <= 9 => {
            replace_digit_v4(value, source, target)
        }

        // Conservation de la semantique historique
        // pour les remplacements de plusieurs chiffres.
        Button::Replace(_, _) => apply_button(value, button),

        Button::Octal => octal_v4(value),

        Button::Backspace => Ok(value / 10),
    }
}

/// Applique la limite de quatre chiffres.
fn apply_button_bounded_v4(value: u64, button: Button) -> Result<u64, String> {
    if value > MAX_DISPLAY_VALUE {
        return Err("Valeur initiale hors limites.".to_string());
    }

    if matches!(button, Button::Divide(0)) {
        return Err("Division par zero interdite.".to_string());
    }

    match apply_button_v4(value, button) {
        Ok(next_value) if next_value <= MAX_DISPLAY_VALUE => Ok(next_value),
        Ok(_) | Err(_) => Ok(value),
    }
}

#[cfg(test)]
fn reachable_numbers_v4(buttons: &[Button], max_presses: usize) -> Result<HashSet<u64>, String> {
    let mut reachable = HashSet::from([0_u64]);
    let mut current = vec![0_u64];
    let mut next = Vec::new();

    for _ in 0..max_presses {
        next.clear();

        for &value in &current {
            for &button in buttons {
                let next_value = apply_button_v4(value, button)?;

                // Une valeur deja connue n'a pas besoin
                // d'etre developpee une seconde fois.
                if reachable.insert(next_value) {
                    next.push(next_value);
                }
            }
        }

        if next.is_empty() {
            break;
        }

        // Reutilisation des allocations des deux vecteurs.
        std::mem::swap(&mut current, &mut next);
    }

    Ok(reachable)
}

#[cfg(test)]
fn sum_reachable_v4(input: &str, max_presses: usize) -> Result<u64, String> {
    let buttons = parse_buttons(input)?;

    reachable_numbers_v4(&buttons, max_presses)?
        .into_iter()
        .try_fold(0_u64, |sum, value| {
            sum.checked_add(value)
                .ok_or_else(|| "Depassement lors du calcul de la somme.".to_string())
        })
}

#[cfg(test)]
fn reachable_all_v4(buttons: &[Button]) -> Result<(Vec<u16>, u64), String> {
    let mut visited = [false; DISPLAY_STATE_COUNT];

    let mut queue = Vec::<u16>::new();
    let mut cursor = 0;
    let mut sum = 0_u64;

    visited[0] = true;
    queue.push(0);

    while cursor < queue.len() {
        let value = u64::from(queue[cursor]);

        cursor += 1;

        for &button in buttons {
            let next_value = apply_button_bounded_v4(value, button)?;
            let index = next_value as usize;

            if !visited[index] {
                visited[index] = true;

                // La limite de 9999 garantit la conversion.
                queue.push(next_value as u16);

                sum += next_value;
            }
        }
    }

    Ok((queue, sum))
}

#[cfg(test)]
fn sum_all_reachable_v4(input: &str) -> Result<u64, String> {
    let buttons = parse_buttons(input)?;

    let (_, sum) = reachable_all_v4(&buttons)?;

    Ok(sum)
}

// ============================================
// V5 - Specialisation finale
// ============================================

/// Explore les niveaux avec des vecteurs tries.
///
/// Cette approche evite le hachage des petites
/// collections de valeurs de la partie 1.
fn reachable_numbers_v5(buttons: &[Button], max_presses: usize) -> Result<Vec<u64>, String> {
    let mut reachable = vec![0_u64];
    let mut current = vec![0_u64];
    let mut next = Vec::new();

    for _ in 0..max_presses {
        next.clear();

        for &value in &current {
            for &button in buttons {
                next.push(apply_button_v4(value, button)?);
            }
        }

        if next.is_empty() {
            break;
        }

        next.sort_unstable();
        next.dedup();

        reachable.extend_from_slice(&next);

        std::mem::swap(&mut current, &mut next);
    }

    reachable.sort_unstable();
    reachable.dedup();

    Ok(reachable)
}

/// Partie 1 - Somme des valeurs distinctes.
fn sum_reachable_v5(input: &str, max_presses: usize) -> Result<u64, String> {
    let buttons = parse_buttons(input)?;

    reachable_numbers_v5(&buttons, max_presses)?
        .into_iter()
        .try_fold(0_u64, |sum, value| {
            sum.checked_add(value)
                .ok_or_else(|| "Depassement lors du calcul de la somme.".to_string())
        })
}

/// Nombre de mots necessaires pour 10000 bits.
const VISITED_WORD_COUNT: usize = DISPLAY_STATE_COUNT.div_ceil(64);

/// Marque un etat et indique s'il est nouveau.
fn mark_visited_v5(visited: &mut [u64; VISITED_WORD_COUNT], value: u16) -> bool {
    let index = usize::from(value);

    let word = index / 64;
    let mask = 1_u64 << (index % 64);

    let is_new = visited[word] & mask == 0;

    visited[word] |= mask;

    is_new
}

/// Transformations specialisees pour un ecran
/// limite a quatre chiffres.
fn apply_button_bounded_v5(value: u16, button: Button) -> Result<u16, String> {
    if u64::from(value) > MAX_DISPLAY_VALUE {
        return Err("Valeur initiale hors limites.".to_string());
    }

    let number = u32::from(value);

    let result = match button {
        Button::Append(operand) if operand <= 9999 => {
            let operand = operand as u32;

            let factor = match operand {
                0..=9 => 10,
                10..=99 => 100,
                100..=999 => 1000,
                _ => 10000,
            };

            number * factor + operand
        }

        Button::Multiply(operand) if operand <= 9999 => number * operand as u32,

        Button::Divide(0) => {
            return Err("Division par zero interdite.".to_string());
        }

        Button::Divide(operand) if operand <= 9999 => number / operand as u32,

        Button::Replace(source, target) if source <= 9 && target <= 9 => {
            let source = source as u32;
            let target = target as u32;

            if number == 0 {
                if source == 0 { target } else { 0 }
            } else {
                let mut remaining = number;
                let mut factor = 1_u32;
                let mut result = 0_u32;

                while remaining != 0 {
                    let digit = remaining % 10;

                    let replacement = if digit == source { target } else { digit };

                    result += replacement * factor;

                    remaining /= 10;
                    factor *= 10;
                }

                result
            }
        }

        Button::Octal => {
            // Au-dela de 4095, la representation
            // octale comporte au moins cinq chiffres.
            if number >= 4096 {
                return Ok(value);
            }

            let mut remaining = number;
            let mut factor = 1_u32;
            let mut result = 0_u32;

            while remaining != 0 {
                result += (remaining & 7) * factor;

                remaining >>= 3;
                factor *= 10;
            }

            result
        }

        Button::Backspace => number / 10,

        // Operandes importants et remplacements complexes :
        // conservation de la semantique de la V4.
        _ => {
            return apply_button_bounded_v4(u64::from(value), button).map(|result| result as u16);
        }
    };

    if result <= 9999 {
        Ok(result as u16)
    } else {
        Ok(value)
    }
}

/// Explore le graphe avec un bitset et une file u16.
fn reachable_all_v5(buttons: &[Button]) -> Result<(Vec<u16>, u64), String> {
    let mut visited = [0_u64; VISITED_WORD_COUNT];

    let mut queue = vec![0_u16];
    let mut cursor = 0;
    let mut sum = 0_u64;

    mark_visited_v5(&mut visited, 0);

    while cursor < queue.len() {
        let value = queue[cursor];

        cursor += 1;

        for &button in buttons {
            let next_value = apply_button_bounded_v5(value, button)?;

            if mark_visited_v5(&mut visited, next_value) {
                queue.push(next_value);

                sum += u64::from(next_value);
            }
        }
    }

    Ok((queue, sum))
}

/// Partie 2 - Somme des etats accessibles.
fn sum_all_reachable_v5(input: &str) -> Result<u64, String> {
    let buttons = parse_buttons(input)?;

    let (_, sum) = reachable_all_v5(&buttons)?;

    Ok(sum)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
