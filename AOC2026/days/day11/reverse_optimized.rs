use super::{Interval, count_intervals, inverse_operation, restrict_false, restrict_true};

use super::super::{Condition, Instruction, Operation, parse_input};

/// Ajoute un intervalle a une liste deja ordonnee.
fn append_interval(output: &mut Vec<Interval>, interval: Interval) {
    if let Some(last) = output.last_mut()
        && interval.lo <= last.hi.saturating_add(1)
    {
        last.hi = last.hi.max(interval.hi);
    } else {
        output.push(interval);
    }
}

/// V2 : reutilisation de deux buffers.
fn solve_v2(instructions: &[Instruction], target: i128) -> Result<u128, String> {
    let mut current = vec![Interval::singleton(target)];
    let mut scratch = Vec::new();

    for &instruction in instructions.iter().rev() {
        scratch.clear();

        for &interval in &current {
            let inverse = inverse_operation(interval, instruction.operation)?;

            if let Some(valid) = restrict_true(inverse, instruction.condition) {
                scratch.push(valid);
            }

            if let Some(valid) = restrict_false(interval, instruction.condition) {
                scratch.push(valid);
            }
        }

        scratch.sort_unstable();
        current.clear();

        for &interval in &scratch {
            append_interval(&mut current, interval);
        }

        if current.is_empty() {
            break;
        }
    }

    count_intervals(&current)
}

/// Produit la branche executee dans l'ordre croissant.
fn append_executed(
    current: &[Interval],
    output: &mut Vec<Interval>,
    instruction: Instruction,
) -> Result<(), String> {
    let reflected = matches!(instruction.operation, Operation::Reflect(_));

    for index in 0..current.len() {
        let index = if reflected {
            current.len() - 1 - index
        } else {
            index
        };

        let inverse = inverse_operation(current[index], instruction.operation)?;

        if let Some(valid) = restrict_true(inverse, instruction.condition) {
            append_interval(output, valid);
        }
    }

    Ok(())
}

fn append_skipped(current: &[Interval], output: &mut Vec<Interval>, condition: Condition) {
    for &interval in current {
        if let Some(valid) = restrict_false(interval, condition) {
            append_interval(output, valid);
        }
    }
}

/// V3 : branches ordonnees sans tri general.
fn solve_v3(instructions: &[Instruction], target: i128) -> Result<u128, String> {
    let mut current = vec![Interval::singleton(target)];
    let mut scratch = Vec::new();

    for &instruction in instructions.iter().rev() {
        scratch.clear();

        match instruction.condition {
            Condition::Always => {
                append_executed(&current, &mut scratch, instruction)?;
            }

            Condition::LessThan(_) => {
                append_executed(&current, &mut scratch, instruction)?;

                append_skipped(&current, &mut scratch, instruction.condition);
            }

            Condition::GreaterThan(_) => {
                append_skipped(&current, &mut scratch, instruction.condition);

                append_executed(&current, &mut scratch, instruction)?;
            }
        }

        std::mem::swap(&mut current, &mut scratch);

        if current.is_empty() {
            break;
        }
    }

    count_intervals(&current)
}

/// Genere un solveur specialise pour un type de borne.
/// V4 : i128.
/// V5 : i64 apres verification de la borne arithmetique.
macro_rules! compact_solver {
    ($module:ident, $number:ty) => {
        mod $module {
            use super::*;

            #[derive(Clone, Copy)]
            struct Range {
                lo: $number,
                hi: $number,
            }

            #[derive(Clone, Copy)]
            enum Op {
                Add($number),
                Reflect($number),
            }

            #[derive(Clone, Copy)]
            enum Guard {
                Always,
                Less($number),
                Greater($number),
            }

            fn append(output: &mut Vec<Range>, lo: $number, hi: $number) {
                if lo > hi {
                    return;
                }

                if let Some(last) = output.last_mut()
                    && lo <= last.hi.saturating_add(1)
                {
                    last.hi = last.hi.max(hi);
                } else {
                    output.push(Range { lo, hi });
                }
            }

            fn inverse(range: Range, operation: Op) -> Result<Range, String> {
                let (lo, hi) = match operation {
                    Op::Add(value) => (range.lo.checked_sub(value), range.hi.checked_sub(value)),

                    Op::Reflect(value) => {
                        (value.checked_sub(range.hi), value.checked_sub(range.lo))
                    }
                };

                Ok(Range {
                    lo: lo.ok_or("Depassement inverse")?,
                    hi: hi.ok_or("Depassement inverse")?,
                })
            }

            fn executed(
                current: &[Range],
                output: &mut Vec<Range>,
                operation: Op,
                guard: Guard,
            ) -> Result<(), String> {
                let reflected = matches!(operation, Op::Reflect(_));

                for index in 0..current.len() {
                    let index = if reflected {
                        current.len() - 1 - index
                    } else {
                        index
                    };

                    let mut range = inverse(current[index], operation)?;

                    match guard {
                        Guard::Always => {}

                        Guard::Less(value) => {
                            let Some(upper) = value.checked_sub(1) else {
                                continue;
                            };

                            range.hi = range.hi.min(upper);
                        }

                        Guard::Greater(value) => {
                            let Some(lower) = value.checked_add(1) else {
                                continue;
                            };

                            range.lo = range.lo.max(lower);
                        }
                    }

                    append(output, range.lo, range.hi);
                }

                Ok(())
            }

            fn skipped(current: &[Range], output: &mut Vec<Range>, guard: Guard) {
                for &range in current {
                    match guard {
                        Guard::Always => {}

                        Guard::Less(value) => append(output, range.lo.max(value), range.hi),

                        Guard::Greater(value) => append(output, range.lo, range.hi.min(value)),
                    }
                }
            }

            pub(super) fn solve(
                instructions: &[Instruction],
                target: i128,
            ) -> Result<u128, String> {
                let target = <$number>::try_from(target).map_err(|_| "Cible hors limites")?;

                let mut current = vec![Range {
                    lo: target,
                    hi: target,
                }];

                let mut scratch = Vec::new();

                for &instruction in instructions.iter().rev() {
                    let operation = match instruction.operation {
                        Operation::Add(value) => Op::Add(
                            <$number>::try_from(value).map_err(|_| "Operande hors limites")?,
                        ),

                        Operation::Reflect(value) => Op::Reflect(
                            <$number>::try_from(value).map_err(|_| "Operande hors limites")?,
                        ),
                    };

                    let guard = match instruction.condition {
                        Condition::Always => Guard::Always,

                        Condition::LessThan(value) => Guard::Less(
                            <$number>::try_from(value).map_err(|_| "Seuil hors limites")?,
                        ),

                        Condition::GreaterThan(value) => Guard::Greater(
                            <$number>::try_from(value).map_err(|_| "Seuil hors limites")?,
                        ),
                    };

                    if matches!(guard, Guard::Always) {
                        // Une bijection conserve la separation
                        // des intervalles : aucune fusion necessaire.
                        for range in &mut current {
                            *range = inverse(*range, operation)?;
                        }

                        if matches!(operation, Op::Reflect(_)) {
                            current.reverse();
                        }

                        continue;
                    }

                    scratch.clear();

                    match guard {
                        Guard::Less(_) => {
                            executed(&current, &mut scratch, operation, guard)?;

                            skipped(&current, &mut scratch, guard);
                        }

                        Guard::Greater(_) => {
                            skipped(&current, &mut scratch, guard);

                            executed(&current, &mut scratch, operation, guard)?;
                        }

                        Guard::Always => unreachable!(),
                    }

                    std::mem::swap(&mut current, &mut scratch);

                    if current.is_empty() {
                        break;
                    }
                }

                current.iter().try_fold(0_u128, |total, range| {
                    let lo = i128::from(range.lo);
                    let hi = i128::from(range.hi);

                    let cardinality = hi
                        .abs_diff(lo)
                        .checked_add(1)
                        .ok_or("Cardinalite hors limites")?;

                    total
                        .checked_add(cardinality)
                        .ok_or_else(|| "Total hors limites".into())
                })
            }
        }
    };
}

compact_solver!(wide, i128);
compact_solver!(narrow, i64);

/// Borne conservative sur tous les antecedents possibles.
///
/// Chaque inversion augmente la valeur absolue d'au plus
/// la valeur absolue de son operande.
///
/// B = |target| + somme(|operandes|).
fn fits_i64(instructions: &[Instruction], target: i128) -> bool {
    let mut bound = target.unsigned_abs();

    for instruction in instructions {
        let value = match instruction.operation {
            Operation::Add(value) | Operation::Reflect(value) => value,
        };

        let Some(next) = bound.checked_add(value.unsigned_abs()) else {
            return false;
        };

        bound = next;

        if bound > i64::MAX as u128 {
            return false;
        }

        match instruction.condition {
            Condition::Always => {}

            Condition::LessThan(value) | Condition::GreaterThan(value) => {
                if i64::try_from(value).is_err() {
                    return false;
                }
            }
        }
    }

    bound <= i64::MAX as u128
}

pub(in super::super) fn solve_target(
    instructions: &[Instruction],
    target: i128,
    version: usize,
) -> Result<u128, String> {
    match version {
        2 => solve_v2(instructions, target),

        3 => solve_v3(instructions, target),

        4 => wide::solve(instructions, target),

        5 => {
            if fits_i64(instructions, target) {
                narrow::solve(instructions, target)
            } else {
                wide::solve(instructions, target)
            }
        }

        _ => Err("Version inconnue".into()),
    }
}

pub(in super::super) fn solve(input: &str, version: usize) -> Result<u128, String> {
    let instructions = parse_input(input)?;
    solve_target(&instructions, 2026, version)
}
