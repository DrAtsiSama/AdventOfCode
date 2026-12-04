#!/usr/bin/env bash

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

# Vérification du nombre d'arguments.
if [[ $# -ne 1 ]]; then
    echo "Utilisation : $0 <jour>"
    exit 1
fi

# Vérification du format du numéro.
if [[ ! "$1" =~ ^[0-9]{1,2}$ ]]; then
    echo "Numéro de journée invalide."
    exit 1
fi

# Forcer la lecture en base 10, même pour 08 ou 09.
day=$((10#$1))

if (( day < 1 || day > 25 )); then
    echo "La journée doit être comprise entre 1 et 25."
    exit 1
fi

printf -v day_number "%02d" "$day"

directory="days/day${day_number}"

# Ne jamais écraser une journée existante.
if [[ -e "$directory" ]]; then
    echo "Le dossier $directory existe déjà."
    exit 1
fi

mkdir -p "$directory"

touch "$directory/input.txt"
touch "$directory/example.txt"

# Les exemples spécifiques sont facultatifs.
# Créer example_part1.txt ou example_part2.txt
# uniquement lorsque l'énoncé le nécessite.


# Énoncé original.
cat > "$directory/prompt.md" <<PROMPT
# Day ${day_number}

https://adventofcode.com/2026/day/${day}

## Part One

## Part Two
PROMPT

# Solution Rust.
cat > "$directory/solution.rs" <<'RUST'
/// Résolution de la première partie.
pub fn part1(_input: &str) -> Result<String, String> {
    Err("Partie 1 non implémentée.".to_string())
}

/// Résolution de la deuxième partie.
pub fn part2(_input: &str) -> Result<String, String> {
    Err("Partie 2 non implémentée.".to_string())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
RUST

# Tests unitaires.
cat > "$directory/tests.rs" <<'RUST'
// Les tests seront ajoutés pendant la résolution
// des deux parties de l'exercice.
RUST

# Documentation française.
cat > "$directory/README.md" <<README
# Jour ${day_number} — Titre

[Énoncé officiel](https://adventofcode.com/2026/day/${day})

## Progression

- [ ] Traduction
- [ ] Partie 1
- [ ] Partie 2
- [ ] Tests
- [ ] Benchmark
- [ ] Documentation

## 1. Énoncé traduit

### Partie 1

### Partie 2

## 2. Analyse des données

## 3. Partie 1

### Démarche

### Algorithme

### Solution

## 4. Partie 2

### Démarche

### Algorithme

### Solution

## 5. Complexité algorithmique

| Partie | Temps | Mémoire |
|---|---|---|
| Partie 1 | — | — |
| Partie 2 | — | — |

## 6. Performances

| Partie | Minimum | Moyenne | Médiane | Maximum |
|---|---|---|---|---|
| Partie 1 | — | — | — | — |
| Partie 2 | — | — | — | — |

## 7. Notions Rust découvertes

## 8. Pistes d'amélioration
README

echo "========================================"
echo "Jour ${day_number} créé avec succès."
echo "========================================"
echo
echo "Dossier : $directory"
echo
echo "Fichiers créés :"

ls -1 "$directory"

echo
echo "Il reste à enregistrer la journée dans src/days.rs."
