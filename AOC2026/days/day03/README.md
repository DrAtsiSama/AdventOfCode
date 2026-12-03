# Jour 03 — Titre

[Énoncé officiel](https://adventofcode.com/2026/day/3)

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

---

## Validation intermédiaire — Partie 1

### Caractéristiques des données personnelles

| Indicateur | Valeur |
|---|---:|
| Largeur | 141 |
| Hauteur | 141 |
| Nombre de cases | 19 881 |
| Nombre d'arbres | 1 466 |
| Nombre de cases vides | 18 415 |
| Densité d'arbres | 7,37 % |
| Carrés potentiels | 924 490 |

### V1 — Parcours exhaustif

Chaque carré est identifié par son sommet supérieur
gauche et la longueur de son côté.

Les quatre sommets sont vérifiés dans la grille.

Cette méthode garantit que chaque carré aligné sur
les axes est comptabilisé une seule fois.

### Résultats

| Données | Résultat | Validation |
|---|---:|---|
| Exemple commun | 5 | ✅ |
| Données personnelles | 329 | ⭐ |

### Complexité

Pour une grille de hauteur H et de largeur W :

- Temps : O(H × W × min(H, W)).
- Mémoire de représentation : O(H × W).
- Mémoire auxiliaire de recherche : O(1).

Pour une grille carrée de dimension n :

- Temps : O(n³).
- Mémoire de représentation : O(n²).

### Benchmark initial

100 exécutions en mode Release.

| Indicateur | Temps |
|---|---:|
| Minimum | 142,686 µs |
| Moyenne | 168,335 µs |
| Médiane | 153,994 µs |
| Maximum | 252,460 µs |

Ces résultats constituent notre référence avant
les futures optimisations.

### Qualité du code

| Indicateur | Résultat |
|---|---:|
| Exemples officiels | 10/10 |
| Tests fonctionnels du jour 03 | 29/29 |
| Tests fonctionnels du projet | 138/138 |
| Tests échoués | 0 |
| Benchmarks facultatifs | 2 |
| Avertissements Clippy | 0 |

### Optimisations envisagées

- V1 : parcours exhaustif.
- V2 : filtrage des sommets de départ.
- V3 : parcours des paires horizontales d'arbres.
- V4 : représentation binaire des lignes.
- V5 éventuelle : approche hybride.

Les optimisations seront étudiées après la résolution
des deux parties.
