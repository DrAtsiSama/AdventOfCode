# Jour 02 — Titre

[Énoncé officiel](https://adventofcode.com/2026/day/2)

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

## Validation intermédiaire — Partie 1

### Résultats

| Données | Résultat |
|---|---:|
| Exemple officiel | 16 |
| Données personnelles | 3270 ⭐ |

### Implémentation V1

Simulation des déplacements du robot dans un cycle
de six couleurs.

Chaque instruction provoque un déplacement compris
entre une et six unités.

### Complexité

| Indicateur | Complexité |
|---|---|
| Temps | O(n) |
| Mémoire auxiliaire | O(1) |

### Benchmark initial

100 exécutions en mode Release.

| Minimum | Moyenne | Médiane | Maximum |
|---:|---:|---:|---:|
| 2,112 µs | 2,398 µs | 2,144 µs | 9,622 µs |

### Validation

- 15 tests fonctionnels du jour 02 réussis.
- 68 tests fonctionnels du projet réussis.
- Aucun avertissement Clippy.
- Première étoile obtenue.


## Validation intermédiaire — Partie 2

### Résultats

| Données | Résultat |
|---|---:|
| Exemple officiel rybryb | 32 |
| Exemple officiel vrvbvg | 33 |
| Exemple officiel groovyyoyo | 55 |
| Exemple officiel roygbvroygbvroygbv | 103 |
| Exemple commun obbvb | 25 |
| Données personnelles | 5431 ⭐ |

### Analyse des données personnelles

Le programme contient 906 instructions.

| Couleur | Instruction | Occurrences |
|---|---|---:|
| Rouge | r | 160 |
| Orange | o | 113 |
| Jaune | y | 186 |
| Vert | g | 0 |
| Bleu | b | 187 |
| Violet | v | 260 |
| Total | | 906 |

La distance maximale théorique est de 5436 unités.

### Implémentation V1

Utilisation d'un algorithme glouton sélectionnant,
à chaque étape, la couleur disponible permettant
le déplacement le plus important.

Les occurrences des couleurs sont conservées dans
un tableau fixe de six compteurs.

### Complexité

| Partie | Temps | Mémoire auxiliaire |
|---|---|---|
| Partie 1 | O(n) | O(1) |
| Partie 2 | O(n) | O(1) |

### Benchmark V1

100 exécutions par partie en mode Release.

| Partie | Minimum | Moyenne | Médiane | Maximum |
|---|---:|---:|---:|---:|
| Partie 1 | 2,090 µs | 2,300 µs | 2,114 µs | 8,308 µs |
| Partie 2 | 10,908 µs | 11,728 µs | 11,205 µs | 34,989 µs |

### Validation

- 31 tests fonctionnels du jour 02 réussis.
- 84 tests fonctionnels du projet réussis.
- Aucun avertissement Clippy.
- Deux étoiles obtenues.
- Optimisations et documentation finale à réaliser.

