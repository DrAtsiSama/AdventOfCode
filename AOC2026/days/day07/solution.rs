#[cfg(test)]
use std::collections::{HashMap, HashSet};

#[path = "linear.rs"]
mod linear;

#[path = "indexed.rs"]
mod indexed;

#[path = "compact.rs"]
mod compact;

#[path = "integer.rs"]
mod integer;

#[path = "fast.rs"]
mod fast;

// ============================================
// Types et structures
// ============================================

type Point = (i64, i64);
#[cfg(test)]
type Instructions = HashMap<String, Vec<Instruction>>;

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(test)]
enum Instruction {
    Absolute(Point),

    Relative { offset: Point, reference: String },

    Between { first: String, second: String },
}

// ============================================
// Parsing V1
// ============================================

fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() || !name.bytes().all(|byte| byte.is_ascii_uppercase()) {
        return Err(format!("Nom de position invalide : {name}"));
    }

    Ok(())
}

fn parse_point(value: &str) -> Result<Point, String> {
    let (x, y) = value
        .split_once(',')
        .ok_or_else(|| format!("Coordonnees invalides : {value}"))?;

    let x = x
        .trim()
        .parse::<i64>()
        .map_err(|_| format!("Coordonnee X invalide : {x}"))?;

    let y = y
        .trim()
        .parse::<i64>()
        .map_err(|_| format!("Coordonnee Y invalide : {y}"))?;

    Ok((x, y))
}

#[cfg(test)]
fn parse_instruction(line: &str) -> Result<(String, Instruction), String> {
    let (name, description) = line
        .split_once(" is ")
        .ok_or_else(|| format!("Instruction invalide : {line}"))?;

    let name = name.trim();
    let description = description.trim();

    validate_name(name)?;

    // Position absolue.
    let instruction = if let Some(value) = description.strip_prefix("at ") {
        Instruction::Absolute(parse_point(value)?)

    // Milieu entre deux positions.
    } else if let Some(value) = description.strip_prefix("between ") {
        let (first, second) = value
            .split_once(" and ")
            .ok_or_else(|| format!("Instruction de milieu invalide : {line}"))?;

        validate_name(first)?;
        validate_name(second)?;

        Instruction::Between {
            first: first.to_string(),
            second: second.to_string(),
        }

    // Deplacement relatif.
    } else if let Some((offset, reference)) = description.split_once(" from ") {
        validate_name(reference)?;

        Instruction::Relative {
            offset: parse_point(offset)?,
            reference: reference.to_string(),
        }
    } else {
        return Err(format!("Type d'instruction inconnu : {line}"));
    };

    Ok((name.to_string(), instruction))
}

#[cfg(test)]
fn parse_input(input: &str) -> Result<Instructions, String> {
    let mut instructions = Instructions::new();

    for (index, line) in input.lines().enumerate() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let (name, instruction) =
            parse_instruction(line).map_err(|error| format!("Ligne {} : {error}", index + 1))?;

        // Toutes les definitions sont conservees.
        instructions.entry(name).or_default().push(instruction);
    }

    if instructions.is_empty() {
        return Err("Aucune instruction.".to_string());
    }

    Ok(instructions)
}

// ============================================
// Operations mathematiques
// ============================================

fn add_points(first: Point, second: Point) -> Result<Point, String> {
    let x = first
        .0
        .checked_add(second.0)
        .ok_or_else(|| "Depassement sur X.".to_string())?;

    let y = first
        .1
        .checked_add(second.1)
        .ok_or_else(|| "Depassement sur Y.".to_string())?;

    Ok((x, y))
}

fn midpoint(first: Point, second: Point) -> Result<Point, String> {
    // i128 evite un depassement lors de l'addition
    // de deux coordonnees i64 valides.
    let sum_x = i128::from(first.0) + i128::from(second.0);
    let sum_y = i128::from(first.1) + i128::from(second.1);

    if sum_x % 2 != 0 || sum_y % 2 != 0 {
        return Err("Milieu non entier.".to_string());
    }

    // Le milieu de deux i64 reste representable en i64.
    Ok(((sum_x / 2) as i64, (sum_y / 2) as i64))
}

// ============================================
// Moteur de resolution V1
// ============================================

#[cfg(test)]
struct Resolver<'a> {
    instructions: &'a Instructions,

    // Positions deja calculees.
    cache: HashMap<String, Point>,

    // Positions en cours de resolution.
    visiting: HashSet<String>,
}

#[cfg(test)]
impl<'a> Resolver<'a> {
    fn new(instructions: &'a Instructions) -> Self {
        Self {
            instructions,
            cache: HashMap::new(),
            visiting: HashSet::new(),
        }
    }

    fn evaluate(&mut self, instruction: &Instruction) -> Result<Point, String> {
        match instruction {
            Instruction::Absolute(point) => Ok(*point),

            Instruction::Relative { offset, reference } => {
                let origin = self.resolve(reference)?;
                add_points(origin, *offset)
            }

            Instruction::Between { first, second } => {
                let first = self.resolve(first)?;
                let second = self.resolve(second)?;

                midpoint(first, second)
            }
        }
    }

    fn resolve(&mut self, name: &str) -> Result<Point, String> {
        // Une position connue ne doit pas etre recalculee.
        if let Some(&point) = self.cache.get(name) {
            return Ok(point);
        }

        // Une position deja presente dans la pile
        // indique une dependance circulaire.
        if !self.visiting.insert(name.to_string()) {
            return Err(format!("Dependance circulaire : {name}"));
        }

        let result = self.resolve_uncached(name);

        // Nettoyage obligatoire, meme en cas d'erreur.
        self.visiting.remove(name);

        // Seules les resolutions reussies sont memorisees.
        if let Ok(point) = result {
            self.cache.insert(name.to_string(), point);
        }

        result
    }

    fn resolve_uncached(&mut self, name: &str) -> Result<Point, String> {
        let definitions = self
            .instructions
            .get(name)
            .ok_or_else(|| format!("Position inconnue : {name}"))?;

        let mut errors = Vec::new();

        // Plusieurs definitions peuvent exister.
        // On essaie chacune jusqu'a obtenir une solution.
        for instruction in definitions {
            match self.evaluate(instruction) {
                Ok(point) => return Ok(point),
                Err(error) => errors.push(error),
            }
        }

        Err(format!(
            "Impossible de resoudre {name} : {}",
            errors.join(" | ")
        ))
    }
}

// ============================================
// Solveur V1
// ============================================

#[cfg(test)]
fn solve_part1_v1(input: &str) -> Result<Point, String> {
    let instructions = parse_input(input)?;
    let mut resolver = Resolver::new(&instructions);

    resolver.resolve("SHOVEL")
}

// ============================================
// Solveurs publics
// ============================================

// ============================================
// V2 - Instructions sans allocation des noms
// ============================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BorrowedInstruction<'a> {
    Absolute(Point),

    Relative { offset: Point, reference: &'a str },

    Between { first: &'a str, second: &'a str },
}

#[cfg(test)]
type BorrowedInstructions<'a> = HashMap<&'a str, Vec<BorrowedInstruction<'a>>>;

fn parse_instruction_v2(line: &str) -> Result<(&str, BorrowedInstruction<'_>), String> {
    let (name, description) = line
        .split_once(" is ")
        .ok_or_else(|| format!("Instruction invalide : {line}"))?;

    let name = name.trim();
    let description = description.trim();

    validate_name(name)?;

    let instruction = if let Some(value) = description.strip_prefix("at ") {
        BorrowedInstruction::Absolute(parse_point(value)?)
    } else if let Some(value) = description.strip_prefix("between ") {
        let (first, second) = value
            .split_once(" and ")
            .ok_or_else(|| format!("Milieu invalide : {line}"))?;

        validate_name(first)?;
        validate_name(second)?;

        BorrowedInstruction::Between { first, second }
    } else if let Some((offset, reference)) = description.split_once(" from ") {
        validate_name(reference)?;

        BorrowedInstruction::Relative {
            offset: parse_point(offset)?,
            reference,
        }
    } else {
        return Err(format!("Instruction inconnue : {line}"));
    };

    Ok((name, instruction))
}

#[cfg(test)]
fn parse_input_v2(input: &str) -> Result<BorrowedInstructions<'_>, String> {
    let mut instructions = BorrowedInstructions::new();

    for (index, line) in input.lines().enumerate() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let (name, instruction) =
            parse_instruction_v2(line).map_err(|error| format!("Ligne {} : {error}", index + 1))?;

        instructions.entry(name).or_default().push(instruction);
    }

    if instructions.is_empty() {
        return Err("Aucune instruction.".to_string());
    }

    Ok(instructions)
}

// ============================================
// V2 - Resolution avec references empruntees
// ============================================

#[cfg(test)]
struct ResolverV2<'a, 'b> {
    instructions: &'b BorrowedInstructions<'a>,
    cache: HashMap<&'a str, Point>,
    visiting: HashSet<&'a str>,
}

#[cfg(test)]
impl<'a, 'b> ResolverV2<'a, 'b> {
    fn new(instructions: &'b BorrowedInstructions<'a>) -> Self {
        Self {
            instructions,
            cache: HashMap::new(),
            visiting: HashSet::new(),
        }
    }

    fn evaluate(&mut self, instruction: BorrowedInstruction<'a>) -> Result<Point, String> {
        match instruction {
            BorrowedInstruction::Absolute(point) => Ok(point),

            BorrowedInstruction::Relative { offset, reference } => {
                add_points(self.resolve(reference)?, offset)
            }

            BorrowedInstruction::Between { first, second } => {
                let first = self.resolve(first)?;
                let second = self.resolve(second)?;

                midpoint(first, second)
            }
        }
    }

    fn resolve(&mut self, name: &'a str) -> Result<Point, String> {
        if let Some(&point) = self.cache.get(name) {
            return Ok(point);
        }

        if !self.visiting.insert(name) {
            return Err(format!("Dependance circulaire : {name}"));
        }

        let result = self.resolve_uncached(name);

        self.visiting.remove(name);

        if let Ok(point) = result {
            self.cache.insert(name, point);
        }

        result
    }

    fn resolve_uncached(&mut self, name: &'a str) -> Result<Point, String> {
        let definitions = self
            .instructions
            .get(name)
            .ok_or_else(|| format!("Position inconnue : {name}"))?;

        // Pas de stockage de tous les messages d'erreur.
        // On conserve uniquement la derniere erreur.
        let mut last_error = None;

        for &instruction in definitions {
            match self.evaluate(instruction) {
                Ok(point) => return Ok(point),
                Err(error) => last_error = Some(error),
            }
        }

        Err(last_error.unwrap_or_else(|| format!("Impossible de resoudre {name}.")))
    }
}

#[cfg(test)]
fn solve_part1_v2(input: &str) -> Result<Point, String> {
    let instructions = parse_input_v2(input)?;
    let mut resolver = ResolverV2::new(&instructions);

    resolver.resolve("SHOVEL")
}

// ============================================
// V3 - Solveurs indexes
// ============================================

fn solve_part1_v3(input: &str) -> Result<Point, String> {
    let instructions = indexed::parse(input)?;

    indexed::solve(&instructions, "SHOVEL")
}

fn solve_part2_v3(input: &str) -> Result<Point, String> {
    let instructions = indexed::parse(input)?;

    linear::solve_v3(&instructions, "X")
}

// ============================================
// V4 - Solveurs compacts et entiers
// ============================================

fn solve_part1_v4(input: &str) -> Result<Point, String> {
    let Some(instructions) = compact::parse(input)? else {
        return solve_part1_v3(input);
    };

    compact::solve(&instructions, "SHOVEL")
}

fn solve_part2_v4(input: &str) -> Result<Point, String> {
    let Some(instructions) = compact::parse(input)? else {
        return solve_part2_v3(input);
    };

    let target = instructions
        .index_of("X")
        .ok_or_else(|| "Position X inconnue.".to_string())?;

    debug_assert_eq!(instructions.len(), instructions.definitions.len());

    match integer::solve(&instructions.definitions, target) {
        Err(error) if error.starts_with("Depassement entier") => solve_part2_v3(input),

        result => result,
    }
}

// ============================================
// V5 - Solveurs specialises
// ============================================

fn solve_part1_v5(input: &str) -> Result<Point, String> {
    let Some(instructions) = fast::parse(input)? else {
        return solve_part1_v4(input);
    };

    fast::solve_part1(&instructions)
}

fn solve_part2_v5(input: &str) -> Result<Point, String> {
    let Some(instructions) = fast::parse(input)? else {
        return solve_part2_v4(input);
    };

    match fast::solve_part2(&instructions) {
        Err(error) if error.starts_with("Depassement entier") => solve_part2_v4(input),

        result => result,
    }
}

pub fn part1(input: &str) -> Result<String, String> {
    let (x, y) = solve_part1_v5(input)?;

    Ok(format!("{x},{y}"))
}

#[cfg(test)]
fn solve_part2_v1(input: &str) -> Result<Point, String> {
    let instructions = parse_input(input)?;

    linear::solve(&instructions, "X")
}

#[cfg(test)]
fn solve_part2_v2(input: &str) -> Result<Point, String> {
    let instructions = parse_input(input)?;

    linear::solve_v2(&instructions, "X")
}

pub fn part2(input: &str) -> Result<String, String> {
    let (x, y) = solve_part2_v5(input)?;

    Ok(format!("{x},{y}"))
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
