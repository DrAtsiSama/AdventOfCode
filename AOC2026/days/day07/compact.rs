use std::collections::HashMap;

use super::{BorrowedInstruction, Point, add_points, midpoint, parse_instruction_v2};

use super::indexed::IndexedInstruction;

// ============================================
// V4 - Encodage numerique des noms
// ============================================

pub(super) fn encode_name(name: &str) -> Option<u64> {
    if name.is_empty() {
        return None;
    }

    let mut result = 0_u64;

    for byte in name.bytes() {
        if !byte.is_ascii_uppercase() {
            return None;
        }

        result = result
            .checked_mul(27)?
            .checked_add(u64::from(byte - b'A' + 1))?;
    }

    Some(result)
}

// ============================================
// V4 - Instructions compactes
// ============================================

pub(super) struct CompactInput {
    indices: HashMap<u64, usize>,
    pub(super) definitions: Vec<Vec<IndexedInstruction>>,
}

impl CompactInput {
    fn new() -> Self {
        Self {
            indices: HashMap::new(),
            definitions: Vec::new(),
        }
    }

    fn intern(&mut self, name: u64) -> usize {
        if let Some(&index) = self.indices.get(&name) {
            return index;
        }

        let index = self.definitions.len();

        self.indices.insert(name, index);
        self.definitions.push(Vec::new());

        index
    }

    pub(super) fn index_of(&self, name: &str) -> Option<usize> {
        self.indices.get(&encode_name(name)?).copied()
    }

    pub(super) fn len(&self) -> usize {
        self.definitions.len()
    }
}

// None indique qu'un nom valide est trop long
// pour notre representation compacte.
pub(super) fn parse(input: &str) -> Result<Option<CompactInput>, String> {
    let mut compact = CompactInput::new();

    for (line_number, line) in input.lines().enumerate() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let (name, instruction) = parse_instruction_v2(line)
            .map_err(|error| format!("Ligne {} : {error}", line_number + 1))?;

        let Some(name) = encode_name(name) else {
            return Ok(None);
        };

        let index = compact.intern(name);

        let instruction = match instruction {
            BorrowedInstruction::Absolute(point) => IndexedInstruction::Absolute(point),

            BorrowedInstruction::Relative { offset, reference } => {
                let Some(reference) = encode_name(reference) else {
                    return Ok(None);
                };

                IndexedInstruction::Relative {
                    offset,
                    reference: compact.intern(reference),
                }
            }

            BorrowedInstruction::Between { first, second } => {
                let Some(first) = encode_name(first) else {
                    return Ok(None);
                };

                let Some(second) = encode_name(second) else {
                    return Ok(None);
                };

                IndexedInstruction::Between {
                    first: compact.intern(first),
                    second: compact.intern(second),
                }
            }
        };

        compact.definitions[index].push(instruction);
    }

    if compact.definitions.is_empty() {
        return Err("Aucune instruction.".to_string());
    }

    Ok(Some(compact))
}

// ============================================
// V4 - Cache et etats fusionnes
// ============================================

#[derive(Clone, Copy)]
enum State {
    Unknown,
    Visiting,
    Known(Point),
}

struct Resolver<'a> {
    definitions: &'a [Vec<IndexedInstruction>],
    states: Vec<State>,
}

impl<'a> Resolver<'a> {
    fn new(definitions: &'a [Vec<IndexedInstruction>]) -> Self {
        Self {
            definitions,
            states: vec![State::Unknown; definitions.len()],
        }
    }

    fn evaluate(&mut self, instruction: IndexedInstruction) -> Option<Point> {
        match instruction {
            IndexedInstruction::Absolute(point) => Some(point),

            IndexedInstruction::Relative { offset, reference } => {
                add_points(self.resolve(reference)?, offset).ok()
            }

            IndexedInstruction::Between { first, second } => {
                let first = self.resolve(first)?;
                let second = self.resolve(second)?;

                midpoint(first, second).ok()
            }
        }
    }

    fn resolve(&mut self, index: usize) -> Option<Point> {
        match self.states[index] {
            State::Known(point) => return Some(point),
            State::Visiting => return None,
            State::Unknown => {}
        }

        self.states[index] = State::Visiting;

        for &instruction in &self.definitions[index] {
            if let Some(point) = self.evaluate(instruction) {
                self.states[index] = State::Known(point);

                return Some(point);
            }
        }

        // Un echec peut etre temporaire, notamment
        // lorsqu'une dependance est en cours de resolution.
        self.states[index] = State::Unknown;

        None
    }
}

pub(super) fn solve(input: &CompactInput, target: &str) -> Result<Point, String> {
    let index = input
        .index_of(target)
        .ok_or_else(|| format!("Position inconnue : {target}"))?;

    Resolver::new(&input.definitions)
        .resolve(index)
        .ok_or_else(|| format!("Impossible de resoudre {target}."))
}

// ============================================
// V5 - Resolution indexee mutualisee
// ============================================

pub(super) fn solve_indexed(
    definitions: &[Vec<IndexedInstruction>],
    target: usize,
) -> Result<Point, String> {
    Resolver::new(definitions)
        .resolve(target)
        .ok_or_else(|| "Impossible de resoudre la position.".to_string())
}
