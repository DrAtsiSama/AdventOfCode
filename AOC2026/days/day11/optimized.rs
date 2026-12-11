use super::{Condition, Instruction, Operation, parse_instruction, parse_number};

/// V2 : parsing et execution sans vecteur intermediaire.
fn solve_v2(input: &str) -> Result<i128, String> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .try_fold(2026_i128, |acc, line| parse_instruction(line)?.execute(acc))
}

/// V3 : parsing par tokens sans allocation.
fn parse_tokens(line: &str) -> Result<Instruction, String> {
    let mut tokens = line.split_ascii_whitespace();

    if tokens.next() != Some("acc") || tokens.next() != Some("=") {
        return Err("Instruction invalide".into());
    }

    let first = tokens.next().ok_or("Operation manquante")?;
    let operator = tokens.next().ok_or("Operateur manquant")?;
    let last = tokens.next().ok_or("Operande manquante")?;

    let operation = match (first, operator, last) {
        ("acc", "+", value) => Operation::Add(parse_number(value)?),
        (value, "-", "acc") => Operation::Reflect(parse_number(value)?),
        _ => return Err("Operation invalide".into()),
    };

    let condition = match tokens.next() {
        None => Condition::Always,

        Some("if") => {
            if tokens.next() != Some("acc") {
                return Err("Condition invalide".into());
            }

            let operator = tokens.next().ok_or("Comparateur manquant")?;

            let value = parse_number(tokens.next().ok_or("Seuil manquant")?)?;

            match operator {
                "<" => Condition::LessThan(value),
                ">" => Condition::GreaterThan(value),
                _ => return Err("Comparateur invalide".into()),
            }
        }

        _ => return Err("Condition invalide".into()),
    };

    if tokens.next().is_some() {
        return Err("Tokens supplementaires".into());
    }

    Ok(Instruction {
        operation,
        condition,
    })
}

fn solve_v3(input: &str) -> Result<i128, String> {
    let mut acc = 2026_i128;

    for line in input.lines().map(str::trim) {
        if !line.is_empty() {
            acc = parse_tokens(line)?.execute(acc)?;
        }
    }

    Ok(acc)
}

/// V4/V5 : interpreteur specialise dans le format officiel.
fn execute_specialized(
    line: &str,
    acc: i128,
    number: fn(&str) -> Result<i128, String>,
) -> Result<i128, String> {
    let expression = line.strip_prefix("acc = ").ok_or("Instruction invalide")?;

    let (operation, enabled) =
        if let Some((operation, condition)) = expression.split_once(" if acc ") {
            let (operator, threshold) = condition.split_once(' ').ok_or("Condition invalide")?;

            let threshold = number(threshold)?;

            let enabled = match operator {
                "<" => acc < threshold,
                ">" => acc > threshold,
                _ => return Err("Comparateur invalide".into()),
            };

            (operation, enabled)
        } else {
            (expression, true)
        };

    if let Some(value) = operation.strip_prefix("acc + ") {
        let value = number(value)?;

        if enabled {
            acc.checked_add(value)
                .ok_or_else(|| "Depassement arithmetique".into())
        } else {
            Ok(acc)
        }
    } else if let Some(value) = operation.strip_suffix(" - acc") {
        let value = number(value)?;

        if enabled {
            value
                .checked_sub(acc)
                .ok_or_else(|| "Depassement arithmetique".into())
        } else {
            Ok(acc)
        }
    } else {
        Err("Operation invalide".into())
    }
}

/// Parsing numerique direct avec accumulation negative.
/// Cette representation accepte egalement i128::MIN.
fn parse_bytes(value: &str) -> Result<i128, String> {
    let bytes = value.as_bytes();

    let (negative, digits) = match bytes.first() {
        Some(b'-') => (true, &bytes[1..]),
        Some(b'+') => (false, &bytes[1..]),
        _ => (false, bytes),
    };

    if digits.is_empty() {
        return Err("Nombre vide".into());
    }

    let mut result = 0_i128;

    for &byte in digits {
        if !byte.is_ascii_digit() {
            return Err("Nombre invalide".into());
        }

        result = result
            .checked_mul(10)
            .and_then(|value| value.checked_sub(i128::from(byte - b'0')))
            .ok_or("Depassement numerique")?;
    }

    if negative {
        Ok(result)
    } else {
        result
            .checked_neg()
            .ok_or_else(|| "Depassement numerique".into())
    }
}

fn solve_specialized(
    input: &str,
    number: fn(&str) -> Result<i128, String>,
) -> Result<i128, String> {
    let mut acc = 2026_i128;

    for line in input.lines().map(str::trim) {
        if !line.is_empty() {
            acc = execute_specialized(line, acc, number)?;
        }
    }

    Ok(acc)
}

pub(super) fn solve(input: &str, version: usize) -> Result<i128, String> {
    match version {
        2 => solve_v2(input),
        3 => solve_v3(input),
        4 => solve_specialized(input, parse_number),
        5 => solve_specialized(input, parse_bytes),
        _ => Err("Version inconnue".into()),
    }
}
