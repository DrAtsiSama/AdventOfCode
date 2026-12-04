# Jour 04 — Titre

[Énoncé officiel](https://adventofcode.com/2026/day/4)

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

## Bilan intermédiaire — Partie 1

### Résultats

| Données | Résultat |
|---|---:|
| Exemple officiel | 16 |
| Données personnelles | 8027 |

### V1 — Tableau dynamique de contraintes

Pour chaque code-barres, les périodes candidates sont testées
par ordre croissant.

Chaque couleur connue impose une contrainte à l'indice
correspondant à sa position modulo la période.

Une période est rejetée lorsque deux couleurs différentes
imposent une contrainte au même indice.

La première période valide est nécessairement minimale.

### Complexité

- Temps : O(N × L²)
- Mémoire auxiliaire : O(L)

N représente le nombre de codes-barres et L leur longueur maximale.

### Benchmark initial

| Mesure | Temps |
|---|---:|
| Minimum | 245,503 µs |
| Maximum | 351,281 µs |
| Moyenne | 284,427 µs |
| Médiane | 284,255 µs |
| Exécutions | 100 |


## Bilan intermédiaire — Partie 2

### Résultats

| Données | Résultat |
|---|---:|
| Exemple officiel | 16 |
| Données personnelles | 1696 |

### V1 — Réutilisation de la recherche de période

Les lignes sont concaténées afin de reconstruire un unique
code-barres de 20 000 caractères.

La recherche de période minimale utilise ensuite le même
algorithme que pour la première partie.

### Complexité

- Temps : O(n²)
- Mémoire auxiliaire : O(n)

n représente la longueur du code-barres concaténé.

### Limitation identifiée

La CLI V0.1 utilise un fichier example.txt commun aux deux
parties. Une évolution V0.2 permettra de sélectionner un
fichier d'exemple spécifique à chaque partie.

