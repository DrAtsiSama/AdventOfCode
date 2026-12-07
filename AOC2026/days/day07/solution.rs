use std::collections::{HashMap, HashSet};

#[path = "linear.rs"]
mod linear;

// ============================================
// Types et structures
// ============================================

type Point = (i64, i64);
type Instructions = HashMap<String, Vec<Instruction>>;

#[derive(Debug, Clone, PartialEq, Eq)]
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

struct Resolver<'a> {
    instructions: &'a Instructions,

    // Positions deja calculees.
    cache: HashMap<String, Point>,

    // Positions en cours de resolution.
    visiting: HashSet<String>,
}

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

fn solve_part1_v1(input: &str) -> Result<Point, String> {
    let instructions = parse_input(input)?;
    let mut resolver = Resolver::new(&instructions);

    resolver.resolve("SHOVEL")
}

// ============================================
// Solveurs publics
// ============================================

pub fn part1(input: &str) -> Result<String, String> {
    let (x, y) = solve_part1_v1(input)?;

    Ok(format!("{x},{y}"))
}

fn solve_part2_v1(input: &str) -> Result<Point, String> {
    let instructions = parse_input(input)?;

    linear::solve(&instructions, "X")
}

pub fn part2(input: &str) -> Result<String, String> {
    let (x, y) = solve_part2_v1(input)?;

    Ok(format!("{x},{y}"))
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
