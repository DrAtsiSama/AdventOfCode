use std::collections::HashMap;

use super::{BorrowedInstruction, Point, add_points, midpoint, parse_instruction_v2};

// ============================================
// V3 - Instructions indexees
// ============================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum IndexedInstruction {
    Absolute(Point),

    Relative { offset: Point, reference: usize },

    Between { first: usize, second: usize },
}

pub(super) struct IndexedInput<'a> {
    pub(super) indices: HashMap<&'a str, usize>,
    pub(super) definitions: Vec<Vec<IndexedInstruction>>,
}

impl<'a> IndexedInput<'a> {
    fn new() -> Self {
        Self {
            indices: HashMap::new(),
            definitions: Vec::new(),
        }
    }

    fn intern(&mut self, name: &'a str) -> usize {
        if let Some(&index) = self.indices.get(name) {
            return index;
        }

        let index = self.definitions.len();

        self.indices.insert(name, index);
        self.definitions.push(Vec::new());

        index
    }

    pub(super) fn index_of(&self, name: &str) -> Result<usize, String> {
        self.indices
            .get(name)
            .copied()
            .ok_or_else(|| format!("Position inconnue : {name}"))
    }

    pub(super) fn len(&self) -> usize {
        self.definitions.len()
    }
}

// ============================================
// V3 - Parsing commun
// ============================================

pub(super) fn parse(input: &str) -> Result<IndexedInput<'_>, String> {
    let mut indexed = IndexedInput::new();

    for (line_number, line) in input.lines().enumerate() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let (name, instruction) = parse_instruction_v2(line)
            .map_err(|error| format!("Ligne {} : {error}", line_number + 1))?;

        let index = indexed.intern(name);

        let instruction = match instruction {
            BorrowedInstruction::Absolute(point) => IndexedInstruction::Absolute(point),

            BorrowedInstruction::Relative { offset, reference } => IndexedInstruction::Relative {
                offset,
                reference: indexed.intern(reference),
            },

            BorrowedInstruction::Between { first, second } => IndexedInstruction::Between {
                first: indexed.intern(first),
                second: indexed.intern(second),
            },
        };

        indexed.definitions[index].push(instruction);
    }

    if indexed.definitions.is_empty() {
        return Err("Aucune instruction.".to_string());
    }

    Ok(indexed)
}

// ============================================
// V3 - Resolveur DFS indexe
// ============================================

struct IndexedResolver<'a> {
    definitions: &'a [Vec<IndexedInstruction>],
    cache: Vec<Option<Point>>,
    visiting: Vec<bool>,
}

impl<'a> IndexedResolver<'a> {
    fn new(definitions: &'a [Vec<IndexedInstruction>]) -> Self {
        Self {
            definitions,
            cache: vec![None; definitions.len()],
            visiting: vec![false; definitions.len()],
        }
    }

    fn evaluate(&mut self, instruction: IndexedInstruction) -> Result<Point, String> {
        match instruction {
            IndexedInstruction::Absolute(point) => Ok(point),

            IndexedInstruction::Relative { offset, reference } => {
                add_points(self.resolve(reference)?, offset)
            }

            IndexedInstruction::Between { first, second } => {
                let first = self.resolve(first)?;
                let second = self.resolve(second)?;

                midpoint(first, second)
            }
        }
    }

    fn resolve(&mut self, index: usize) -> Result<Point, String> {
        if let Some(point) = self.cache[index] {
            return Ok(point);
        }

        if self.visiting[index] {
            return Err("Dependance circulaire.".to_string());
        }

        self.visiting[index] = true;

        let result = self.resolve_uncached(index);

        self.visiting[index] = false;

        if let Ok(point) = result {
            self.cache[index] = Some(point);
        }

        result
    }

    fn resolve_uncached(&mut self, index: usize) -> Result<Point, String> {
        let mut last_error = None;

        for &instruction in &self.definitions[index] {
            match self.evaluate(instruction) {
                Ok(point) => return Ok(point),
                Err(error) => last_error = Some(error),
            }
        }

        Err(last_error.unwrap_or_else(|| format!("Position non definie : {index}")))
    }
}

pub(super) fn solve(input: &IndexedInput<'_>, target: &str) -> Result<Point, String> {
    let target_index = input.index_of(target)?;

    let mut resolver = IndexedResolver::new(&input.definitions);

    resolver.resolve(target_index)
}
