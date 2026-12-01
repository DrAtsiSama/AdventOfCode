# Jour 01 — Dusty Shed (Le hangar poussiéreux)

[Énoncé officiel](https://adventofcode.com/2026/day/1)

## Progression

- [x] Traduction de la partie 1
- [x] Partie 1 validée
- [x] Partie 2 validée
- [x] Tests
- [x] Benchmark
- [ ] Optimisation
- [ ] Documentation finale

## 1. Énoncé traduit

### Partie 1

Identifier les trois identifiants les plus fréquents dans
une liste de nombres entiers, puis calculer leur produit.

### Partie 2

Identifier les trois identifiants les moins fréquents
dans la liste, puis calculer leur produit.

Seuls les identifiants présents dans les données
doivent être pris en compte.

## 2. Analyse des données

Les données contiennent un identifiant numérique par ligne.
Chaque identifiant représente un type d'objet.

### Exemple officiel

| Identifiant | Occurrences |
|---:|---:|
| 57 | 6 |
| 43 | 5 |
| 76 | 4 |
| 78 | 3 |
| 45 | 2 |
| 55 | 1 |

Résultat attendu :

57 × 43 × 76 = 186276

## 3. Partie 1

### Démarche

1. Lire les identifiants.
2. Compter leurs occurrences avec une HashMap.
3. Transformer les occurrences en vecteur.
4. Trier les identifiants par fréquence décroissante.
5. Sélectionner les trois premiers identifiants.
6. Calculer leur produit.

### Algorithme

```text
frequencies = table vide

pour chaque identifiant :
    frequencies[identifiant] += 1

trier frequencies par occurrences décroissantes

retourner le produit des trois premiers identifiants
```

### Solution

Voir [solution.rs](solution.rs).

### Résultats

| Données | Résultat |
|---|---:|
| Exemple officiel | 186276 |
| Données personnelles | 33712536 ⭐ |

## 4. Partie 2

### Démarche

La deuxième partie reprend le même algorithme que la
première, mais utilise un tri croissant des occurrences.

La logique commune est mutualisée dans la fonction
multiply_ranked_ids.

Le critère de sélection est défini par l'énumération
FrequencyOrder.

### Résultats

| Données | Résultat |
|---|---:|
| Exemple officiel | 193050 |
| Données personnelles | 39373224 ⭐ |


## 5. Complexité algorithmique

Soit n le nombre total d'identifiants et k le nombre
d'identifiants distincts.

| Partie | Temps | Mémoire auxiliaire |
|---|---|---|
| Partie 1 | O(n + k log k) en moyenne | O(k) |
| Partie 2 | O(n + k log k) en moyenne | O(k) |

## 6. Performances

### Version initiale — HashMap et tri

| Partie | Minimum | Moyenne | Médiane | Maximum |
|---|---|---|---|---|
| Partie 1 | 63,152 µs | 64,902 µs | 64,386 µs | 91,599 µs |
| Partie 2 | O(n + k log k) en moyenne | O(k) | — | — |

### Version V2 — HashMap et tri mutualisé

| Partie | Minimum | Moyenne | Médiane | Maximum |
|---|---|---|---|---|
| Partie 1 | 63,160 µs | 64,865 µs | 64,014 µs | 91,817 µs |
| Partie 2 | 62,894 µs | 64,263 µs | 63,804 µs | 89,753 µs |

100 exécutions par partie.

## 7. Notions Rust découvertes

- HashMap
- Vec
- Types numériques u64 et usize
- Références mutables
- Déréférencement
- Ownership
- entry et or_insert
- into_iter et collect
- Tri personnalisé
- Closures
- Tuples
- try_fold
- checked_mul
- Macro include_str!
- Énumérations (enum)
- Pattern matching (match)
- Mutualisation du code

## 8. Pistes d'amélioration

- Éviter le tri complet en sélectionnant directement
  les trois identifiants les plus fréquents.
- Étudier une solution utilisant un tableau de fréquences.
- Comparer les temps d'exécution des différentes approches.
- Étudier les différences de consommation mémoire.

