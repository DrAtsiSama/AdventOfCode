use std::collections::BTreeMap;
#[cfg(test)]
use std::collections::{BTreeSet, HashMap};

use super::Point;
#[cfg(test)]
use super::{Instruction, Instructions};

// ============================================
// Arithmetique rationnelle exacte
// ============================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Rational {
    numerator: i128,
    denominator: i128,
}

fn overflow() -> String {
    "Depassement de capacite rationnelle.".to_string()
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }

    a
}

impl Rational {
    pub(super) const ZERO: Self = Self {
        numerator: 0,
        denominator: 1,
    };

    pub(super) fn integer(value: i128) -> Self {
        Self {
            numerator: value,
            denominator: 1,
        }
    }

    pub(super) fn new(mut numerator: i128, mut denominator: i128) -> Result<Self, String> {
        if denominator == 0 {
            return Err("Division par zero.".to_string());
        }

        if numerator == 0 {
            return Ok(Self::ZERO);
        }

        let divisor = gcd(numerator.unsigned_abs(), denominator.unsigned_abs());

        // Le seul PGCD non representable en i128
        // correspond ici a MIN / MIN.
        if divisor == (1_u128 << 127) {
            return Ok(Self::integer(1));
        }

        let divisor = i128::try_from(divisor).map_err(|_| overflow())?;

        numerator /= divisor;
        denominator /= divisor;

        if denominator < 0 {
            numerator = numerator.checked_neg().ok_or_else(overflow)?;

            denominator = denominator.checked_neg().ok_or_else(overflow)?;
        }

        Ok(Self {
            numerator,
            denominator,
        })
    }

    pub(super) fn is_zero(self) -> bool {
        self.numerator == 0
    }

    pub(super) fn add(self, other: Self) -> Result<Self, String> {
        self.combine(other, false)
    }

    pub(super) fn sub(self, other: Self) -> Result<Self, String> {
        self.combine(other, true)
    }

    fn combine(self, other: Self, subtract: bool) -> Result<Self, String> {
        let divisor = gcd(self.denominator as u128, other.denominator as u128) as i128;

        let left_factor = other.denominator / divisor;
        let right_factor = self.denominator / divisor;

        let left = self
            .numerator
            .checked_mul(left_factor)
            .ok_or_else(overflow)?;

        let right = other
            .numerator
            .checked_mul(right_factor)
            .ok_or_else(overflow)?;

        let numerator = if subtract {
            left.checked_sub(right)
        } else {
            left.checked_add(right)
        }
        .ok_or_else(overflow)?;

        let denominator = self
            .denominator
            .checked_mul(left_factor)
            .ok_or_else(overflow)?;

        Self::new(numerator, denominator)
    }

    pub(super) fn mul(self, other: Self) -> Result<Self, String> {
        // Simplification croisee avant multiplication.
        let first = gcd(self.numerator.unsigned_abs(), other.denominator as u128) as i128;

        let second = gcd(other.numerator.unsigned_abs(), self.denominator as u128) as i128;

        let numerator = (self.numerator / first)
            .checked_mul(other.numerator / second)
            .ok_or_else(overflow)?;

        let denominator = (self.denominator / second)
            .checked_mul(other.denominator / first)
            .ok_or_else(overflow)?;

        Self::new(numerator, denominator)
    }

    pub(super) fn div(self, other: Self) -> Result<Self, String> {
        if other.is_zero() {
            return Err("Division par zero.".to_string());
        }

        let reciprocal = Self::new(other.denominator, other.numerator)?;

        self.mul(reciprocal)
    }

    pub(super) fn to_i64(self) -> Result<i64, String> {
        if self.denominator != 1 {
            return Err("Coordonnee finale non entiere.".to_string());
        }

        i64::try_from(self.numerator).map_err(|_| overflow())
    }
}

// ============================================
// Representation des equations
// ============================================

#[derive(Debug, Clone)]
pub(super) struct Equation {
    coefficients: BTreeMap<usize, Rational>,
    result: [Rational; 2],
}

impl Equation {
    pub(super) fn new(result: Point) -> Self {
        Self {
            coefficients: BTreeMap::new(),
            result: [
                Rational::integer(i128::from(result.0)),
                Rational::integer(i128::from(result.1)),
            ],
        }
    }

    pub(super) fn add_coefficient(
        &mut self,
        index: usize,
        coefficient: Rational,
    ) -> Result<(), String> {
        let previous = self
            .coefficients
            .get(&index)
            .copied()
            .unwrap_or(Rational::ZERO);

        let value = previous.add(coefficient)?;

        // Les coefficients nuls ne sont jamais stockes.
        if value.is_zero() {
            self.coefficients.remove(&index);
        } else {
            self.coefficients.insert(index, value);
        }

        Ok(())
    }

    pub(super) fn leading(&self) -> Option<(usize, Rational)> {
        self.coefficients
            .first_key_value()
            .map(|(&index, &value)| (index, value))
    }

    fn normalize(&mut self, divisor: Rational) -> Result<(), String> {
        for coefficient in self.coefficients.values_mut() {
            *coefficient = coefficient.div(divisor)?;
        }

        for value in &mut self.result {
            *value = value.div(divisor)?;
        }

        Ok(())
    }

    fn eliminate(&mut self, pivot: &Self, factor: Rational) -> Result<(), String> {
        for (&index, &coefficient) in &pivot.coefficients {
            let previous = self
                .coefficients
                .get(&index)
                .copied()
                .unwrap_or(Rational::ZERO);

            let value = previous.sub(coefficient.mul(factor)?)?;

            if value.is_zero() {
                self.coefficients.remove(&index);
            } else {
                self.coefficients.insert(index, value);
            }
        }

        for axis in 0..2 {
            self.result[axis] = self.result[axis].sub(pivot.result[axis].mul(factor)?)?;
        }

        Ok(())
    }

    fn is_contradiction(&self) -> bool {
        self.coefficients.is_empty() && self.result.iter().any(|value| !value.is_zero())
    }
}

// ============================================
// Indexation des variables
// ============================================

#[cfg(test)]
fn collect_variables(instructions: &Instructions) -> BTreeSet<&str> {
    let mut names = BTreeSet::new();

    for (name, definitions) in instructions {
        names.insert(name.as_str());

        for instruction in definitions {
            match instruction {
                Instruction::Absolute(_) => {}

                Instruction::Relative { reference, .. } => {
                    names.insert(reference.as_str());
                }

                Instruction::Between { first, second } => {
                    names.insert(first.as_str());
                    names.insert(second.as_str());
                }
            }
        }
    }

    names
}

#[cfg(test)]
fn build_equation(
    index: usize,
    instruction: &Instruction,
    indices: &HashMap<&str, usize>,
) -> Result<Equation, String> {
    match instruction {
        Instruction::Absolute(point) => {
            let mut equation = Equation::new(*point);

            equation.add_coefficient(index, Rational::integer(1))?;

            Ok(equation)
        }

        Instruction::Relative { offset, reference } => {
            let mut equation = Equation::new(*offset);

            equation.add_coefficient(index, Rational::integer(1))?;

            equation.add_coefficient(indices[reference.as_str()], Rational::integer(-1))?;

            Ok(equation)
        }

        Instruction::Between { first, second } => {
            let mut equation = Equation::new((0, 0));

            equation.add_coefficient(index, Rational::integer(2))?;

            equation.add_coefficient(indices[first.as_str()], Rational::integer(-1))?;

            equation.add_coefficient(indices[second.as_str()], Rational::integer(-1))?;

            Ok(equation)
        }
    }
}

// ============================================
// Elimination de Gauss creuse
// ============================================

struct LinearSystem {
    pivots: Vec<Option<Equation>>,
}

impl LinearSystem {
    fn new(variable_count: usize) -> Self {
        Self {
            pivots: vec![None; variable_count],
        }
    }

    fn insert(&mut self, mut equation: Equation) -> Result<(), String> {
        while let Some((index, coefficient)) = equation.leading() {
            if let Some(pivot) = &self.pivots[index] {
                equation.eliminate(pivot, coefficient)?;
            } else {
                // Chaque pivot est normalise a 1.
                equation.normalize(coefficient)?;

                self.pivots[index] = Some(equation);

                return Ok(());
            }
        }

        if equation.is_contradiction() {
            return Err("Systeme d'equations incompatible.".to_string());
        }

        // Une equation redondante peut etre ignoree.
        Ok(())
    }

    fn solve_last(&self) -> Result<Point, String> {
        let equation = self
            .pivots
            .last()
            .and_then(Option::as_ref)
            .ok_or_else(|| "Position recherchee indeterminee.".to_string())?;

        if equation.coefficients.len() != 1 {
            return Err("Position recherchee indeterminee.".to_string());
        }

        Ok((equation.result[0].to_i64()?, equation.result[1].to_i64()?))
    }
}

// ============================================
// Interface du moteur algebrique
// ============================================

#[cfg(test)]
pub(super) fn solve(instructions: &Instructions, target: &str) -> Result<Point, String> {
    let mut names = collect_variables(instructions);

    if !names.remove(target) {
        return Err(format!("Position recherchee inconnue : {target}"));
    }

    // La variable recherchee est placee en dernier.
    let mut ordered: Vec<&str> = names.into_iter().collect();

    ordered.push(target);

    let indices: HashMap<&str, usize> = ordered
        .iter()
        .enumerate()
        .map(|(index, &name)| (name, index))
        .collect();

    let mut system = LinearSystem::new(ordered.len());

    // Ordre deterministe pour rendre les benchmarks
    // et les resultats reproductibles.
    for &name in &ordered {
        if let Some(definitions) = instructions.get(name) {
            for instruction in definitions {
                let equation = build_equation(indices[name], instruction, &indices)?;

                system.insert(equation)?;
            }
        }
    }

    system.solve_last()
}

// ============================================
// V2 - Propagation des valeurs connues
// ============================================

#[cfg(test)]
fn propagate_known_v2(
    equations: &mut [Equation],
    variable_count: usize,
) -> Result<Vec<Option<[Rational; 2]>>, String> {
    use std::collections::VecDeque;

    let mut known = vec![None; variable_count];

    // Pour chaque variable, liste des equations
    // contenant initialement cette variable.
    let mut dependencies = vec![Vec::new(); variable_count];

    let mut queue = VecDeque::new();

    for (row, equation) in equations.iter().enumerate() {
        for &variable in equation.coefficients.keys() {
            dependencies[variable].push(row);
        }

        if equation.is_contradiction() {
            return Err("Systeme incompatible.".to_string());
        }

        if equation.coefficients.len() == 1 {
            queue.push_back(row);
        }
    }

    while let Some(row) = queue.pop_front() {
        let equation = &equations[row];

        if equation.is_contradiction() {
            return Err("Systeme incompatible.".to_string());
        }

        // L'equation peut avoir ete simplifiee
        // depuis son ajout dans la file.
        if equation.coefficients.len() != 1 {
            continue;
        }

        let (variable, coefficient) = equation.leading().unwrap();

        let value = [
            equation.result[0].div(coefficient)?,
            equation.result[1].div(coefficient)?,
        ];

        if let Some(previous) = known[variable] {
            if previous != value {
                return Err(format!("Valeurs contradictoires : {variable}"));
            }

            continue;
        }

        known[variable] = Some(value);

        // Substitution dans toutes les equations
        // qui contiennent cette variable.
        for &affected_row in &dependencies[variable] {
            let affected = &mut equations[affected_row];

            let Some(factor) = affected.coefficients.remove(&variable) else {
                continue;
            };

            for (result, coordinate) in affected.result.iter_mut().zip(value) {
                *result = result.sub(factor.mul(coordinate)?)?;
            }

            if affected.is_contradiction() {
                return Err("Systeme incompatible.".to_string());
            }

            if affected.coefficients.len() == 1 {
                queue.push_back(affected_row);
            }
        }
    }

    Ok(known)
}

// ============================================
// V2 - Solveur algebrique hybride
// ============================================

#[cfg(test)]
pub(super) fn solve_v2(instructions: &Instructions, target: &str) -> Result<Point, String> {
    let mut names = collect_variables(instructions);

    if !names.remove(target) {
        return Err(format!("Position recherchee inconnue : {target}"));
    }

    let mut ordered: Vec<&str> = names.into_iter().collect();

    ordered.push(target);

    let indices: HashMap<&str, usize> = ordered
        .iter()
        .enumerate()
        .map(|(index, &name)| (name, index))
        .collect();

    let mut equations = Vec::new();

    for &name in &ordered {
        if let Some(definitions) = instructions.get(name) {
            for instruction in definitions {
                equations.push(build_equation(indices[name], instruction, &indices)?);
            }
        }
    }

    // Premiere phase : propagation exacte.
    let known = propagate_known_v2(&mut equations, ordered.len())?;

    // Deuxieme phase : elimination des equations
    // qui n'ont pas pu etre resolues directement.
    let mut system = LinearSystem::new(ordered.len());

    for equation in equations {
        if !equation.coefficients.is_empty() {
            system.insert(equation)?;
        } else if equation.is_contradiction() {
            return Err("Systeme incompatible.".to_string());
        }
    }

    // Meme lorsque la cible est deja connue,
    // les equations restantes sont verifiees.
    let target_index = ordered.len() - 1;

    if let Some(value) = known[target_index] {
        return Ok((value[0].to_i64()?, value[1].to_i64()?));
    }

    system.solve_last()
}

// ============================================
// V3 - Construction directe des equations
// ============================================

use super::indexed::{IndexedInput, IndexedInstruction};

fn remap_index_v3(index: usize, target: usize, last: usize) -> usize {
    if index == target {
        last
    } else if index == last {
        target
    } else {
        index
    }
}

fn build_equation_v3(
    index: usize,
    instruction: IndexedInstruction,
    target: usize,
    last: usize,
) -> Result<Equation, String> {
    let remap = |value| remap_index_v3(value, target, last);

    let index = remap(index);

    match instruction {
        IndexedInstruction::Absolute(point) => {
            let mut equation = Equation::new(point);

            equation.add_coefficient(index, Rational::integer(1))?;

            Ok(equation)
        }

        IndexedInstruction::Relative { offset, reference } => {
            let mut equation = Equation::new(offset);

            equation.add_coefficient(index, Rational::integer(1))?;

            equation.add_coefficient(remap(reference), Rational::integer(-1))?;

            Ok(equation)
        }

        IndexedInstruction::Between { first, second } => {
            let mut equation = Equation::new((0, 0));

            equation.add_coefficient(index, Rational::integer(2))?;

            equation.add_coefficient(remap(first), Rational::integer(-1))?;

            equation.add_coefficient(remap(second), Rational::integer(-1))?;

            Ok(equation)
        }
    }
}

// ============================================
// V3 - Elimination directe indexee
// ============================================

pub(super) fn solve_v3(input: &IndexedInput<'_>, target: &str) -> Result<Point, String> {
    let target_index = input.index_of(target)?;
    let last = input.len() - 1;

    let mut system = LinearSystem::new(input.len());

    // Les positions absolues sont inserees en premier.
    // Elles fournissent des pivots simples et peu denses.
    for absolute_pass in [true, false] {
        for (index, definitions) in input.definitions.iter().enumerate() {
            for &instruction in definitions {
                let is_absolute = matches!(instruction, IndexedInstruction::Absolute(_));

                if is_absolute != absolute_pass {
                    continue;
                }

                let equation = build_equation_v3(index, instruction, target_index, last)?;

                system.insert(equation)?;
            }
        }
    }

    system.solve_last()
}
