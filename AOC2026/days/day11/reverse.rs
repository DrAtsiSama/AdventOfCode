use super::{Condition, Operation};

#[cfg(test)]
use super::{Instruction, parse_input};

/// Intervalle inclusif d'identifiants possibles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Interval {
    lo: i128,
    hi: i128,
}

impl Interval {
    fn new(lo: i128, hi: i128) -> Option<Self> {
        (lo <= hi).then_some(Self { lo, hi })
    }

    fn singleton(value: i128) -> Self {
        Self {
            lo: value,
            hi: value,
        }
    }

    fn cardinality(self) -> Result<u128, String> {
        self.hi
            .abs_diff(self.lo)
            .checked_add(1)
            .ok_or_else(|| "Cardinalite trop importante".into())
    }
}

/// Calcule l'inverse d'une operation sans condition.
fn inverse_operation(interval: Interval, operation: Operation) -> Result<Interval, String> {
    let overflow = || "Depassement arithmetique inverse".to_string();

    let (lo, hi) = match operation {
        Operation::Add(value) => (
            interval.lo.checked_sub(value).ok_or_else(overflow)?,
            interval.hi.checked_sub(value).ok_or_else(overflow)?,
        ),
        Operation::Reflect(value) => (
            value.checked_sub(interval.hi).ok_or_else(overflow)?,
            value.checked_sub(interval.lo).ok_or_else(overflow)?,
        ),
    };

    Ok(Interval { lo, hi })
}

/// Restreint un intervalle aux valeurs satisfaisant la condition.
fn restrict_true(interval: Interval, condition: Condition) -> Option<Interval> {
    match condition {
        Condition::Always => Some(interval),

        Condition::LessThan(value) => {
            let upper = value.checked_sub(1)?;

            Interval::new(interval.lo, interval.hi.min(upper))
        }

        Condition::GreaterThan(value) => {
            let lower = value.checked_add(1)?;

            Interval::new(interval.lo.max(lower), interval.hi)
        }
    }
}

/// Restreint un intervalle aux valeurs ne satisfaisant pas la condition.
fn restrict_false(interval: Interval, condition: Condition) -> Option<Interval> {
    match condition {
        Condition::Always => None,

        Condition::LessThan(value) => Interval::new(interval.lo.max(value), interval.hi),

        Condition::GreaterThan(value) => Interval::new(interval.lo, interval.hi.min(value)),
    }
}

/// Trie puis fusionne les intervalles superposes ou adjacents.
#[cfg(test)]
fn merge_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.sort_unstable();

    let mut merged: Vec<Interval> = Vec::with_capacity(intervals.len());

    for interval in intervals {
        if let Some(last) = merged.last_mut()
            && interval.lo <= last.hi.saturating_add(1)
        {
            last.hi = last.hi.max(interval.hi);
            continue;
        }

        merged.push(interval);
    }

    merged
}

/// Calcule les antecedents d'un ensemble d'intervalles.
#[cfg(test)]
fn reverse_instruction(
    intervals: &[Interval],
    instruction: Instruction,
) -> Result<Vec<Interval>, String> {
    let mut previous = Vec::with_capacity(intervals.len().saturating_mul(2));

    for &interval in intervals {
        // Branche ou l'instruction a ete executee.
        let inverse = inverse_operation(interval, instruction.operation)?;

        if let Some(valid) = restrict_true(inverse, instruction.condition) {
            previous.push(valid);
        }

        // Branche ou l'instruction a ete ignoree.
        if let Some(valid) = restrict_false(interval, instruction.condition) {
            previous.push(valid);
        }
    }

    Ok(merge_intervals(previous))
}

/// Remonte le programme depuis la valeur finale recherchee.
#[cfg(test)]
fn reverse_program(instructions: &[Instruction], target: i128) -> Result<Vec<Interval>, String> {
    let mut intervals = vec![Interval::singleton(target)];

    for &instruction in instructions.iter().rev() {
        intervals = reverse_instruction(&intervals, instruction)?;

        if intervals.is_empty() {
            break;
        }
    }

    Ok(intervals)
}

/// Compte les identifiants sans les enumerer.
fn count_intervals(intervals: &[Interval]) -> Result<u128, String> {
    intervals.iter().try_fold(0_u128, |total, interval| {
        total
            .checked_add(interval.cardinality()?)
            .ok_or_else(|| "Cardinalite totale trop importante".into())
    })
}

#[cfg(test)]
pub(super) fn solve(input: &str) -> Result<u128, String> {
    let instructions = parse_input(input)?;
    let intervals = reverse_program(&instructions, 2026)?;

    count_intervals(&intervals)
}

#[cfg(test)]
#[path = "reverse_tests.rs"]
mod tests;

#[path = "reverse_optimized.rs"]
pub(super) mod optimized;
