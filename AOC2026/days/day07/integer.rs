use super::Point;
use super::indexed::IndexedInstruction;

// ============================================
// V4 - Arithmetique entiere
// ============================================

fn overflow() -> String {
    "Depassement entier pendant elimination.".to_string()
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }

    a
}

fn multiply(a: i128, b: i128) -> Result<i128, String> {
    a.checked_mul(b).ok_or_else(overflow)
}

fn subtract(a: i128, b: i128) -> Result<i128, String> {
    a.checked_sub(b).ok_or_else(overflow)
}

// ============================================
// V4 - Equations creuses entieres
// ============================================

#[derive(Debug, Clone)]
pub(super) struct IntegerEquation {
    coefficients: Vec<(usize, i128)>,
    result: [i128; 2],
}

impl IntegerEquation {
    pub(super) fn new(mut coefficients: Vec<(usize, i128)>, result: Point) -> Result<Self, String> {
        coefficients.sort_unstable_by_key(|&(index, _)| index);

        let mut merged: Vec<(usize, i128)> = Vec::with_capacity(coefficients.len());

        for (index, coefficient) in coefficients {
            if let Some((last_index, last_coefficient)) = merged.last_mut()
                && *last_index == index
            {
                *last_coefficient = last_coefficient
                    .checked_add(coefficient)
                    .ok_or_else(overflow)?;
            } else {
                merged.push((index, coefficient));
            }
        }

        merged.retain(|&(_, coefficient)| coefficient != 0);

        let mut equation = Self {
            coefficients: merged,
            result: [i128::from(result.0), i128::from(result.1)],
        };

        equation.normalize()?;

        Ok(equation)
    }

    pub(super) fn leading(&self) -> Option<(usize, i128)> {
        self.coefficients.first().copied()
    }

    fn contradiction(&self) -> bool {
        self.coefficients.is_empty() && self.result != [0, 0]
    }

    // Division par le PGCD commun de toute la ligne.
    fn normalize(&mut self) -> Result<(), String> {
        let mut divisor = 0_u128;

        for &(_, coefficient) in &self.coefficients {
            divisor = gcd(divisor, coefficient.unsigned_abs());

            if divisor == 1 {
                return Ok(());
            }
        }

        for &value in &self.result {
            divisor = gcd(divisor, value.unsigned_abs());

            if divisor == 1 {
                return Ok(());
            }
        }

        if divisor <= 1 {
            return Ok(());
        }

        if divisor == (1_u128 << 127) {
            for (_, coefficient) in &mut self.coefficients {
                *coefficient = if *coefficient == 0 { 0 } else { -1 };
            }

            for value in &mut self.result {
                *value = if *value == 0 { 0 } else { -1 };
            }

            return Ok(());
        }

        let divisor = i128::try_from(divisor).map_err(|_| overflow())?;

        for (_, coefficient) in &mut self.coefficients {
            *coefficient /= divisor;
        }

        for value in &mut self.result {
            *value /= divisor;
        }

        Ok(())
    }

    pub(super) fn eliminate(&mut self, pivot: &Self) -> Result<(), String> {
        let (index, coefficient) = self.leading().ok_or_else(|| "Equation vide.".to_string())?;

        let (pivot_index, pivot_coefficient) =
            pivot.leading().ok_or_else(|| "Pivot vide.".to_string())?;

        if index != pivot_index {
            return Err("Pivot incompatible.".to_string());
        }

        // Reduction des multiplicateurs avant elimination.
        let divisor = gcd(coefficient.unsigned_abs(), pivot_coefficient.unsigned_abs());

        let (left_factor, right_factor) = if divisor == (1_u128 << 127) {
            (1, 1)
        } else {
            let divisor = i128::try_from(divisor).map_err(|_| overflow())?;

            (pivot_coefficient / divisor, coefficient / divisor)
        };

        // Fusion lineaire des deux vecteurs tries.
        let mut merged = Vec::with_capacity(self.coefficients.len() + pivot.coefficients.len());

        // Le premier coefficient est elimine par construction.
        let mut left = 1;
        let mut right = 1;

        while left < self.coefficients.len() || right < pivot.coefficients.len() {
            let a = self.coefficients.get(left).copied();
            let b = pivot.coefficients.get(right).copied();

            let (index, value) = match (a, b) {
                (Some((ia, ca)), Some((ib, cb))) if ia == ib => {
                    left += 1;
                    right += 1;

                    (
                        ia,
                        subtract(multiply(ca, left_factor)?, multiply(cb, right_factor)?)?,
                    )
                }

                (Some((ia, ca)), Some((ib, _))) if ia < ib => {
                    left += 1;

                    (ia, multiply(ca, left_factor)?)
                }

                (_, Some((ib, cb))) => {
                    right += 1;

                    (ib, subtract(0, multiply(cb, right_factor)?)?)
                }

                (Some((ia, ca)), None) => {
                    left += 1;

                    (ia, multiply(ca, left_factor)?)
                }

                (None, None) => break,
            };

            if value != 0 {
                merged.push((index, value));
            }
        }

        for axis in 0..2 {
            self.result[axis] = subtract(
                multiply(self.result[axis], left_factor)?,
                multiply(pivot.result[axis], right_factor)?,
            )?;
        }

        self.coefficients = merged;

        self.normalize()
    }

    pub(super) fn point(&self) -> Result<Point, String> {
        if self.coefficients.len() != 1 {
            return Err("Position indeterminee.".to_string());
        }

        let coefficient = self.coefficients[0].1;

        let divide = |value: i128| -> Result<i64, String> {
            if value.checked_rem(coefficient).ok_or_else(overflow)? != 0 {
                return Err("Coordonnee finale non entiere.".to_string());
            }

            let result = value.checked_div(coefficient).ok_or_else(overflow)?;

            i64::try_from(result).map_err(|_| overflow())
        };

        Ok((divide(self.result[0])?, divide(self.result[1])?))
    }
}

// ============================================
// V4 - Systeme lineaire entier
// ============================================

struct IntegerSystem {
    pivots: Vec<Option<IntegerEquation>>,
}

impl IntegerSystem {
    fn new(count: usize) -> Self {
        Self {
            pivots: vec![None; count],
        }
    }

    fn insert(&mut self, mut equation: IntegerEquation) -> Result<(), String> {
        while let Some((index, _)) = equation.leading() {
            if let Some(pivot) = &self.pivots[index] {
                equation.eliminate(pivot)?;
            } else {
                self.pivots[index] = Some(equation);

                return Ok(());
            }
        }

        if equation.contradiction() {
            return Err("Systeme incompatible.".to_string());
        }

        Ok(())
    }

    fn solve_last(&self) -> Result<Point, String> {
        self.pivots
            .last()
            .and_then(Option::as_ref)
            .ok_or_else(|| "Position indeterminee.".to_string())?
            .point()
    }
}

// ============================================
// V4 - Construction des equations
// ============================================

fn build_equation(
    index: usize,
    instruction: IndexedInstruction,
    target: usize,
    last: usize,
) -> Result<IntegerEquation, String> {
    let remap = |index| {
        if index == target {
            last
        } else if index == last {
            target
        } else {
            index
        }
    };

    let index = remap(index);

    match instruction {
        IndexedInstruction::Absolute(point) => IntegerEquation::new(vec![(index, 1)], point),

        IndexedInstruction::Relative { offset, reference } => {
            IntegerEquation::new(vec![(index, 1), (remap(reference), -1)], offset)
        }

        IndexedInstruction::Between { first, second } => IntegerEquation::new(
            vec![(index, 2), (remap(first), -1), (remap(second), -1)],
            (0, 0),
        ),
    }
}

// ============================================
// V4 - Solveur entier
// ============================================

pub(super) fn solve(
    definitions: &[Vec<IndexedInstruction>],
    target: usize,
) -> Result<Point, String> {
    let last = definitions.len() - 1;

    let mut system = IntegerSystem::new(definitions.len());

    // Positions absolues en premier, comme dans V3.
    for absolute_pass in [true, false] {
        for (index, instructions) in definitions.iter().enumerate() {
            for &instruction in instructions {
                let is_absolute = matches!(instruction, IndexedInstruction::Absolute(_));

                if is_absolute != absolute_pass {
                    continue;
                }

                system.insert(build_equation(index, instruction, target, last)?)?;
            }
        }
    }

    system.solve_last()
}

// ============================================
// V5 - Elimination avec buffer reutilisable
// ============================================

impl IntegerEquation {
    fn eliminate_reused(
        &mut self,
        pivot: &Self,
        merged: &mut Vec<(usize, i128)>,
    ) -> Result<(), String> {
        let (index, coefficient) = self.leading().ok_or_else(|| "Equation vide.".to_string())?;

        let (pivot_index, pivot_coefficient) =
            pivot.leading().ok_or_else(|| "Pivot vide.".to_string())?;

        if index != pivot_index {
            return Err("Pivot incompatible.".to_string());
        }

        // Reduction des multiplicateurs avant elimination.
        let divisor = gcd(coefficient.unsigned_abs(), pivot_coefficient.unsigned_abs());

        let (left_factor, right_factor) = if divisor == (1_u128 << 127) {
            (1, 1)
        } else {
            let divisor = i128::try_from(divisor).map_err(|_| overflow())?;

            (pivot_coefficient / divisor, coefficient / divisor)
        };

        // Fusion lineaire des deux vecteurs tries.
        merged.clear();
        merged.reserve(self.coefficients.len() + pivot.coefficients.len());

        // Le premier coefficient est elimine par construction.
        let mut left = 1;
        let mut right = 1;

        while left < self.coefficients.len() || right < pivot.coefficients.len() {
            let a = self.coefficients.get(left).copied();
            let b = pivot.coefficients.get(right).copied();

            let (index, value) = match (a, b) {
                (Some((ia, ca)), Some((ib, cb))) if ia == ib => {
                    left += 1;
                    right += 1;

                    (
                        ia,
                        subtract(multiply(ca, left_factor)?, multiply(cb, right_factor)?)?,
                    )
                }

                (Some((ia, ca)), Some((ib, _))) if ia < ib => {
                    left += 1;

                    (ia, multiply(ca, left_factor)?)
                }

                (_, Some((ib, cb))) => {
                    right += 1;

                    (ib, subtract(0, multiply(cb, right_factor)?)?)
                }

                (Some((ia, ca)), None) => {
                    left += 1;

                    (ia, multiply(ca, left_factor)?)
                }

                (None, None) => break,
            };

            if value != 0 {
                merged.push((index, value));
            }
        }

        for axis in 0..2 {
            self.result[axis] = subtract(
                multiply(self.result[axis], left_factor)?,
                multiply(pivot.result[axis], right_factor)?,
            )?;
        }

        std::mem::swap(&mut self.coefficients, merged);

        self.normalize()
    }
}

// ============================================
// V5 - Systeme avec buffer partage
// ============================================

struct ReusedSystem {
    pivots: Vec<Option<IntegerEquation>>,
    scratch: Vec<(usize, i128)>,
}

impl ReusedSystem {
    fn new(count: usize) -> Self {
        Self {
            pivots: vec![None; count],
            scratch: Vec::with_capacity(16),
        }
    }

    fn insert(&mut self, mut equation: IntegerEquation) -> Result<(), String> {
        while let Some((index, _)) = equation.leading() {
            if let Some(pivot) = &self.pivots[index] {
                equation.eliminate_reused(pivot, &mut self.scratch)?;
            } else {
                self.pivots[index] = Some(equation);

                return Ok(());
            }
        }

        if equation.contradiction() {
            return Err("Systeme incompatible.".to_string());
        }

        Ok(())
    }

    fn solve_last(&self) -> Result<Point, String> {
        self.pivots
            .last()
            .and_then(Option::as_ref)
            .ok_or_else(|| "Position indeterminee.".to_string())?
            .point()
    }
}

// ============================================
// V5 - Solveur entier optimise
// ============================================

pub(super) fn solve_reused(
    definitions: &[Vec<IndexedInstruction>],
    target: usize,
) -> Result<Point, String> {
    let last = definitions.len() - 1;

    let mut system = ReusedSystem::new(definitions.len());

    for absolute_pass in [true, false] {
        for (index, instructions) in definitions.iter().enumerate() {
            for &instruction in instructions {
                let is_absolute = matches!(instruction, IndexedInstruction::Absolute(_));

                if is_absolute != absolute_pass {
                    continue;
                }

                system.insert(build_equation(index, instruction, target, last)?)?;
            }
        }
    }

    system.solve_last()
}
