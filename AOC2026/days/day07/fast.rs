use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use super::{
    BorrowedInstruction, Point, compact, indexed::IndexedInstruction, integer, parse_instruction_v2,
};

// ============================================
// V5 - Hachage specialise pour les u64
// ============================================

#[derive(Default)]
pub(super) struct FastHasher(u64);

impl Hasher for FastHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        let mut hash = self.0;

        for &byte in bytes {
            hash = hash.rotate_left(5) ^ u64::from(byte);

            hash = hash.wrapping_mul(0x517cc1b727220a95);
        }

        self.0 = hash;
    }

    fn write_u64(&mut self, value: u64) {
        // Melange rapide des bits de l'identifiant.
        let mut value = value;

        value ^= value >> 30;
        value = value.wrapping_mul(0xbf58476d1ce4e5b9);

        value ^= value >> 27;
        value = value.wrapping_mul(0x94d049bb133111eb);

        self.0 = value ^ (value >> 31);
    }
}

type FastMap = HashMap<u64, usize, BuildHasherDefault<FastHasher>>;

// ============================================
// V5 - Representation preallouee
// ============================================

pub(super) struct FastInput {
    indices: FastMap,
    pub(super) definitions: Vec<Vec<IndexedInstruction>>,
}

impl FastInput {
    fn new(capacity: usize) -> Self {
        Self {
            indices: FastMap::with_capacity_and_hasher(capacity, BuildHasherDefault::default()),
            definitions: Vec::with_capacity(capacity),
        }
    }

    fn intern(&mut self, name: u64) -> usize {
        // Une seule recherche dans la table.
        let definitions = &mut self.definitions;

        *self.indices.entry(name).or_insert_with(|| {
            let index = definitions.len();

            definitions.push(Vec::new());

            index
        })
    }

    pub(super) fn index_of(&self, name: &str) -> Option<usize> {
        self.indices.get(&compact::encode_name(name)?).copied()
    }
}

// ============================================
// V5 - Parsing
// ============================================

pub(super) fn parse(input: &str) -> Result<Option<FastInput>, String> {
    // Estimation de capacite, sans second parcours.
    // La valeur est indicative et ne limite pas
    // le nombre de variables accepte.
    let capacity = (input.len() / 24).clamp(8, 65536);

    let mut fast = FastInput::new(capacity);

    for (line_number, line) in input.lines().enumerate() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let (name, instruction) = parse_instruction_v2(line)
            .map_err(|error| format!("Ligne {} : {error}", line_number + 1))?;

        let Some(name) = compact::encode_name(name) else {
            return Ok(None);
        };

        let index = fast.intern(name);

        let instruction = match instruction {
            BorrowedInstruction::Absolute(point) => IndexedInstruction::Absolute(point),

            BorrowedInstruction::Relative { offset, reference } => {
                let Some(reference) = compact::encode_name(reference) else {
                    return Ok(None);
                };

                IndexedInstruction::Relative {
                    offset,
                    reference: fast.intern(reference),
                }
            }

            BorrowedInstruction::Between { first, second } => {
                let Some(first) = compact::encode_name(first) else {
                    return Ok(None);
                };

                let Some(second) = compact::encode_name(second) else {
                    return Ok(None);
                };

                IndexedInstruction::Between {
                    first: fast.intern(first),
                    second: fast.intern(second),
                }
            }
        };

        fast.definitions[index].push(instruction);
    }

    if fast.definitions.is_empty() {
        return Err("Aucune instruction.".to_string());
    }

    Ok(Some(fast))
}

// ============================================
// V5 - Resolution
// ============================================

pub(super) fn solve_part1(input: &FastInput) -> Result<Point, String> {
    let target = input
        .index_of("SHOVEL")
        .ok_or_else(|| "Position SHOVEL inconnue.".to_string())?;

    compact::solve_indexed(&input.definitions, target)
}

pub(super) fn solve_part2(input: &FastInput) -> Result<Point, String> {
    let target = input
        .index_of("X")
        .ok_or_else(|| "Position X inconnue.".to_string())?;

    integer::solve_reused(&input.definitions, target)
}
