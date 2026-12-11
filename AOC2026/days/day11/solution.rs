#[path = "reverse.rs"]
mod reverse;

/// Operation appliquee a l'accumulateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operation {
    Add(i128),
    Reflect(i128),
}

/// Condition facultative d'execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Condition {
    Always,
    LessThan(i128),
    GreaterThan(i128),
}

impl Condition {
    fn matches(self, acc: i128) -> bool {
        match self {
            Self::Always => true,
            Self::LessThan(value) => acc < value,
            Self::GreaterThan(value) => acc > value,
        }
    }
}

/// Instruction complete du programme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Instruction {
    operation: Operation,
    condition: Condition,
}

impl Instruction {
    fn execute(self, acc: i128) -> Result<i128, String> {
        if !self.condition.matches(acc) {
            return Ok(acc);
        }

        match self.operation {
            Operation::Add(value) => acc.checked_add(value),
            Operation::Reflect(value) => value.checked_sub(acc),
        }
        .ok_or_else(|| "Depassement arithmetique".into())
    }
}

fn parse_number(value: &str) -> Result<i128, String> {
    value
        .parse::<i128>()
        .map_err(|_| format!("Nombre invalide : {value}"))
}

/// Parse une instruction et sa condition eventuelle.
fn parse_instruction(line: &str) -> Result<Instruction, String> {
    let (expression, condition) = match line.split_once(" if ") {
        Some((expression, condition)) => {
            let condition = if let Some(value) = condition.strip_prefix("acc < ") {
                Condition::LessThan(parse_number(value)?)
            } else if let Some(value) = condition.strip_prefix("acc > ") {
                Condition::GreaterThan(parse_number(value)?)
            } else {
                return Err(format!("Condition invalide : {condition}"));
            };

            (expression, condition)
        }
        None => (line, Condition::Always),
    };

    let expression = expression
        .strip_prefix("acc = ")
        .ok_or_else(|| format!("Instruction invalide : {line}"))?;

    let operation = if let Some(value) = expression.strip_prefix("acc + ") {
        Operation::Add(parse_number(value)?)
    } else if let Some(value) = expression.strip_suffix(" - acc") {
        Operation::Reflect(parse_number(value)?)
    } else {
        return Err(format!("Operation inconnue : {expression}"));
    };

    Ok(Instruction {
        operation,
        condition,
    })
}

/// Parse le programme complet.
fn parse_input(input: &str) -> Result<Vec<Instruction>, String> {
    input
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            parse_instruction(line.trim()).map_err(|error| format!("Ligne {} : {error}", index + 1))
        })
        .collect()
}

/// Execute un programme depuis une valeur initiale.
#[cfg(test)]
fn execute_program(instructions: &[Instruction], initial: i128) -> Result<i128, String> {
    instructions
        .iter()
        .try_fold(initial, |acc, instruction| instruction.execute(acc))
}

/// V1 : parsing complet puis interpretation.
#[cfg(test)]
fn solve_part1_v1(input: &str) -> Result<i128, String> {
    let instructions = parse_input(input)?;
    execute_program(&instructions, 2026)
}

pub fn part1(input: &str) -> Result<String, String> {
    optimized::solve(input, 3).map(|result| result.to_string())
}

#[cfg(test)]
fn solve_part2_v1(input: &str) -> Result<u128, String> {
    reverse::solve(input)
}

pub fn part2(input: &str) -> Result<String, String> {
    reverse::optimized::solve(input, 5).map(|result| result.to_string())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[path = "optimized.rs"]
mod optimized;

#[cfg(test)]
#[path = "benchmark.rs"]
mod benchmark;
