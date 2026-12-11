# Jour 11 - Sprawling Warehouse

## Informations générales

- Calendrier : Advent of Code 2026.
- Langage : Rust.
- Énoncé : https://adventofcode.com/2026/day/11
- Partie 1 : validée.
- Partie 2 : validée.
- Étoiles obtenues : 2/2.
- Version actuelle : V1.
- Dépendances externes : aucune.

## Traduction française

### Partie 1

Les lutins arrivent dans un immense entrepôt afin de
récupérer l'exemplaire papier officiel du nombre pi.

Le logiciel logistique fonctionne avec un unique
registre appelé accumulateur.

Deux opérations sont disponibles :

| Instruction | Signification |
|---|---|
| acc = acc + X | Addition de X |
| acc = X - acc | Soustraction inversée |

Chaque instruction peut posséder une condition facultative.

| Condition | Signification |
|---|---|
| Aucune | Exécution systématique |
| if acc < Y | Accumulateur strictement inférieur à Y |
| if acc > Y | Accumulateur strictement supérieur à Y |

L'accumulateur est initialisé à 2026.

Il faut déterminer sa valeur après exécution du programme.

### Partie 2

Le logiciel associe en réalité les identifiants
d'emplacement aux numéros d'article.

Les identifiants sont des entiers sans borne spécifiée
et peuvent être négatifs.

Il faut compter tous les identifiants initiaux
produisant la valeur finale 2026.

## Analyse des données

| Indicateur | Exemple | Personnel |
|---|---:|---:|
| Instructions | 12 | 171 |
| Additions | 6 | 93 |
| Réflexions | 6 | 78 |
| Instructions conditionnelles | 8 | 87 |
| Instructions inconditionnelles | 4 | 84 |
| Intervalles finaux P2 | 19 | 78956 |
| Identifiants valides P2 | 40 | 165945186121400 |

Les identifiants personnels valides sont compris entre
-19486779539921 et 164792273167041.

## Solution V1 - Partie 1

Le programme est représenté par un vecteur d'instructions.

Chaque instruction contient une opération et une condition.

L'accumulateur est initialisé à 2026.

Les instructions sont exécutées dans leur ordre original.

Les conditions sont évaluées sur la valeur courante
de l'accumulateur.

Les calculs utilisent des entiers signés i128 avec
vérification des dépassements arithmétiques.

## Solution V1 - Partie 2

### Inversion des instructions

| Opération directe | Opération inverse |
|---|---|
| y = x + X | x = y - X |
| y = X - x | x = X - y |

Une instruction conditionnelle peut avoir deux branches :

- L'opération a été exécutée.
- L'opération a été ignorée.

Chaque antécédent potentiel doit respecter la condition
correspondant à sa branche.

### Représentation par intervalles

Les identifiants possibles sont représentés par des
intervalles inclusifs d'entiers.

| Opération | Transformation inverse de [a, b] |
|---|---|
| Addition | [a - X, b - X] |
| Réflexion | [X - b, X - a] |

Les conditions sont appliquées par intersection avec
les demi-droites correspondantes.

Après chaque instruction inversée, les intervalles
sont triés puis fusionnés.

Les intervalles adjacents sont également fusionnés.

Le résultat final est la somme des cardinalités :

cardinalité([a, b]) = b - a + 1.

### Justification

Chaque opération est une bijection lorsqu'elle est
considérée indépendamment de sa condition.

La résolution inverse calcule exactement l'union
des antécédents des branches exécutée et ignorée.

Par récurrence sur les instructions inversées,
l'ensemble final contient exactement les identifiants
produisant la valeur cible.

### Diagnostic indépendant

| Étape inverse | Intervalles | Identifiants |
|---:|---:|---:|
| 0 | 1 | 1 |
| 20 | 1 | 16 |
| 40 | 1 | 1024 |
| 60 | 1 | 65536 |
| 80 | 1 | 2933107 |
| 100 | 1 | 274643333 |
| 110 | 2 | 3432578570 |
| 120 | 24 | 49867467864 |
| 130 | 79 | 166013484163 |
| 140 | 507 | 1065331097531 |
| 150 | 3450 | 7251358596342 |
| 160 | 11007 | 23133008507763 |
| 171 | 78956 | 165945186121400 |

Le diagnostic Python indépendant a obtenu le même
résultat en 169,135 ms.

Les 40 identifiants officiels ont été vérifiés
individuellement.

Les données brutes des intervalles finaux Rust
représentent environ 2,41 Mio, hors buffers auxiliaires.

## Complexités V1

Notations :

- L : taille du texte d'entrée.
- N : nombre d'instructions.
- K : nombre maximal d'intervalles intermédiaires.

| Partie | Temps | Mémoire |
|---|---|---|
| P1 | O(L + N) | O(N) |
| P2 | O(L + N × K log(K+1)) | O(N + K) |

Le nombre d'intervalles peut croître exponentiellement
dans le pire cas.

## Limites

Les identifiants mathématiques ne sont pas bornés.

L'implémentation Rust utilise néanmoins des i128 pour
les bornes et des u128 pour les cardinalités.

Les dépassements arithmétiques sont signalés.

Certains cas extrêmes peuvent être rejetés avant
application des restrictions conditionnelles.

Ces limites n'affectent ni les exemples ni les données
personnelles validées.

## Architecture

| Fichier | Responsabilité |
|---|---|
| solution.rs | Parsing et interpréteur P1 |
| reverse.rs | Résolution inverse P2 |
| tests.rs | Tests fonctionnels P1 |
| reverse_tests.rs | Tests fonctionnels P2 |
| prompt.md | Reformulation anglaise |
| README.md | Documentation française |
| example.txt | Exemple officiel |
| input.txt | Données personnelles |

## Tests fonctionnels V1

| Indicateur | Nombre |
|---|---:|
| Tests P1 | 20 |
| Tests P2 | 20 |
| Tests jour 11 | 40 |
| Programmes générés | 512 |
| Comparaisons inverse/brute force | 5632 |
| Exécutions directes de vérification | 343552 |
| Tests fonctionnels globaux | 1519 |
| Tests facultatifs ignorés | 15 |
| Échecs | 0 |

Formatage et Clippy strict validés.

## Benchmarks initiaux V1

| Indicateur | Partie 1 | Partie 2 |
|---|---:|---:|
| Exécutions | 100 | 100 |
| Minimum | 12,295 µs | 13,074 ms |
| Maximum | 27,552 µs | 20,317 ms |
| Moyenne | 12,952 µs | 13,599 ms |
| Médiane | 12,423 µs | 13,337 ms |

Temps cumulé indicatif : 13,349423 ms.

Le parsing et la conversion finale du résultat
sont inclus. La lecture du fichier est exclue.

## Programme d'optimisation

| Version | Partie 1 | Partie 2 |
|---|---|---|
| V1 | Interpréteur structuré | Tri et fusion |
| V2 | Parsing et exécution fusionnés | Buffers réutilisables |
| V3 | Parsing par tokens | Branches ordonnées |
| V4 | Parsing spécialisé | Transformations inconditionnelles en place |
| V5 | Parsing numérique spécialisé | Intervalles compacts |

## Exécution

```bash
./aoc -d 11 -p 1 -e
./aoc -d 11 -p 2 -e
./aoc -d 11 -p 1
./aoc -d 11 -p 2
./aoc -d 11 -p 1 -b
./aoc -d 11 -p 2 -b
```

## Résultats V1

| Données | Partie 1 | Partie 2 |
|---|---:|---:|
| Exemple | 3545 | 40 |
| Personnelles | 9104620 | 165945186121400 |

Les deux étoiles ont été validées sur Advent of Code.
