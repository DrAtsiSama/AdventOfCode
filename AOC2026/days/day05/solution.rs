use std::collections::{HashSet, VecDeque};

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
fn reachable_numbers_v1(buttons: &[Button], max_presses: usize) -> Result<HashSet<u64>, String> {
    let mut reachable = HashSet::new();

    explore_v1(buttons, 0, max_presses, &mut reachable)?;

    Ok(reachable)
}

/// Calcule la somme des valeurs distinctes accessibles.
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
    sum_reachable_v1(input, PART1_MAX_PRESSES).map(|result| result.to_string())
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
fn sum_all_reachable_v1(input: &str) -> Result<u64, String> {
    let buttons = parse_buttons(input)?;
    let reachable = reachable_all_v1(&buttons)?;

    // La somme maximale possible est 49 995 000.
    Ok(reachable.into_iter().sum())
}

/// Partie 2 - Somme des valeurs accessibles
/// avec un nombre quelconque de pressions.
pub fn part2(input: &str) -> Result<String, String> {
    sum_all_reachable_v1(input).map(|result| result.to_string())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
