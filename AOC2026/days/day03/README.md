# Jour 03 — Foggy Forest

[Énoncé officiel](https://adventofcode.com/2026/day/3)

## Progression

- [x] Traduction
- [x] Partie 1
- [x] Partie 2
- [x] Tests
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

---

## Validation intermédiaire — Partie 2

### V1 — Rotation vectorielle

Chaque paire ordonnée d'arbres représente un côté
potentiel d'un carré.

À partir du vecteur directeur (dx, dy), une rotation
de 90 degrés donne le vecteur (-dy, dx).

Les coordonnées des deux autres sommets sont ensuite
calculées et vérifiées dans la grille.

Chaque carré est détecté exactement quatre fois.
Le nombre de détections est donc divisé par quatre.

### Résultats

| Données | Partie 1 | Partie 2 |
|---|---:|---:|
| Exemple commun | 5 | 6 |
| Données personnelles | 329 ⭐ | 1622 ⭐ |

### Analyse des résultats personnels

| Indicateur | Valeur |
|---|---:|
| Nombre d'arbres | 1 466 |
| Paires ordonnées distinctes | 2 147 690 |
| Carrés alignés | 329 |
| Carrés inclinés uniquement | 1 293 |
| Total des carrés | 1 622 |
| Détections avant division | 6 488 |
| Proportion de carrés inclinés | 79,72 % |

### Complexité

Soit H la hauteur, W la largeur et T le nombre d'arbres.

- Lecture et validation : O(H × W).
- Extraction des arbres : O(H × W).
- Recherche des carrés : O(T²).
- Temps total : O(H × W + T²).
- Mémoire : O(H × W + T).

Dans le pire cas d'une grille carrée entièrement
remplie, T = n² et la complexité temporelle est O(n⁴).

### Benchmark de référence — V1

100 exécutions par partie en mode Release.

| Indicateur | Partie 1 | Partie 2 |
|---|---:|---:|
| Minimum | 131,594 µs | 6,603 ms |
| Moyenne | 153,393 µs | 6,813 ms |
| Médiane | 153,065 µs | 6,789 ms |
| Maximum | 183,212 µs | 7,422 ms |

Ces mesures constituent notre référence commune
avant les optimisations des deux parties.

### Qualité du code

| Indicateur | Résultat attendu |
|---|---:|
| Exemples officiels P1 | 10/10 |
| Exemples officiels P2 | 8/8 |
| Tests fonctionnels du jour 03 | 56/56 |
| Tests fonctionnels du projet | 165/165 |
| Tests échoués | 0 |
| Benchmarks facultatifs | 2 |
| Avertissements Clippy | 0 |
| Étoiles obtenues | 2/2 |

### Optimisations envisagées

Partie 1 :

- V1 : parcours exhaustif.
- V2 : filtrage des sommets de départ.
- V3 : parcours des paires horizontales.
- V4 : représentation binaire des lignes.

Partie 2 :

- V1 : paires ordonnées et rotation vectorielle.
- V2 : sélection d'une orientation unique.
- V3 : recherche par diagonales ou filtrage géométrique.
- V4 : opérations binaires et intersections.

Les stratégies définitives seront sélectionnées
en fonction des résultats des benchmarks comparatifs.
