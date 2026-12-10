# Jour 10 - Icy Expanse

## Informations générales

- Calendrier : Advent of Code 2026.
- Langage : Rust.
- Énoncé : https://adventofcode.com/2026/day/10
- Partie 1 : validée.
- Partie 2 : validée.
- Étoiles obtenues : 2/2.
- Version actuelle : V1.
- Dépendances externes : aucune.

## Traduction française

### Partie 1

Les lutins traversent une étendue glacée sur laquelle
des robots récoltent des cristaux temporels.

Chaque région est représentée par une grille :

| Symbole | Signification |
|---|---|
| `#` | Cristal ou obstacle |
| `.` | Case accessible |
| `@` | Position initiale d'un robot |
| `S` | Abri |

Une instruction déplace un seul robot d'une case dans
une direction orthogonale.

Deux robots ne peuvent pas occuper simultanément
la même case.

Il faut déterminer le nombre minimal d'instructions
nécessaires pour placer tous les robots dans des abris.

Le résultat est le produit des minimums régionaux.

### Partie 2

Les instructions sont désormais diffusées simultanément
à tous les robots d'une région.

Chaque robot tente de suivre la direction demandée.
Lorsqu'un obstacle bloque son déplacement, il reste
sur sa position actuelle.

Un robot ayant atteint un abri peut en ressortir.

Il faut déterminer la plus courte séquence permettant
à tous les robots d'occuper simultanément des abris.

Le résultat est le produit des minimums régionaux.

## Exemples

| Région | Partie 1 | Partie 2 |
|---|---:|---:|
| 1 | 28 | 21 |
| 2 | 36 | 16 |
| 3 | 48 | 34 |
| Produit | 48384 | 11424 |

Les grilles officielles sont disponibles dans `example.txt`.

## Données personnelles

| Région | Dimensions | Robots | Cases accessibles | P1 | P2 |
|---|---|---:|---:|---:|---:|
| 1 | 33 × 9 | 4 | 124 | 52 | 31 |
| 2 | 73 × 7 | 12 | 204 | 124 | 28 |
| 3 | 41 × 9 | 5 | 155 | 72 | 32 |
| 4 | 49 × 17 | 3 | 381 | 140 | 72 |
| 5 | 97 × 49 | 2 | 2302 | 696 | 475 |
| Total | 6763 cases | 26 | 3166 | 1084 | 638 |

Les données contiennent 26 composantes indépendantes.
Chacune possède exactement un robot et un abri.

Toutes les composantes sont des arbres.

La diffusion collective réduit le nombre total
d'instructions de 446, soit environ 41,14 %.

## Solution V1 - Partie 1

### Algorithme

1. Parser les régions.
2. Identifier les composantes accessibles par BFS.
3. Identifier les robots et les abris.
4. Calculer les plus courts chemins par BFS.
5. Additionner les distances minimales de chaque région.
6. Multiplier les minimums régionaux.

### Justification

Les robots des données personnelles appartiennent à
des composantes indépendantes.

Ils ne peuvent donc pas entrer en collision.

Le BFS calcule une distance minimale sur un graphe
non pondéré.

La somme des distances individuelles constitue ainsi
le minimum exact de chaque région.

### Limites

La V1 P1 refuse les composantes contenant plusieurs
robots.

Elle accepte plusieurs abris accessibles pour un
robot isolé et sélectionne le plus proche.

## Solution V1 - Partie 2

### Modélisation

Chaque robot est représenté par un automate déterministe.

Une position possède quatre transitions correspondant
aux directions U, R, D et L.

Une transition bloquée conserve la position actuelle.

Un état collectif est un vecteur contenant la position
de chaque robot.

### Tables de distances par paires

Pour chaque paire de robots, un BFS inverse calcule
les distances exactes vers leur état final commun.

Les transitions inverses sont construites explicitement.

Une instruction peut posséder plusieurs prédécesseurs,
notamment lorsqu'un déplacement est bloqué.

### Recherche A*

L'heuristique correspond au maximum des distances
individuelles et des distances exactes par paires.

Cette heuristique est admissible : une séquence qui
résout tous les robots résout nécessairement chaque
sous-groupe de robots.

Elle est également consistante, puisque chaque
instruction collective possède un coût unitaire.

A* retourne donc une distance optimale.

Pour deux robots, la table de paire fournit directement
la réponse exacte, sans recherche A* supplémentaire.

### Limites

La V1 P2 suppose exactement un robot et un abri dans
chaque composante contenant un robot.

Cette propriété a été vérifiée sur les exemples et
les données personnelles.

### Diagnostic personnel

| Région | Minimum | États explorés A* | États découverts A* | Entrées PDB |
|---|---:|---:|---:|---:|
| 1 | 31 | 148 | 319 | 5766 |
| 2 | 28 | 319 | 857 | 19074 |
| 3 | 32 | 205 | 451 | 9610 |
| 4 | 72 | 72 | 184 | 48387 |
| 5 | 475 | 0 | 0 | 1324801 |
| Total | 638 | 744 | 1811 | 1407638 |

Les résultats et les statistiques d'exploration
correspondent au diagnostic Python indépendant.

La cinquième région représente environ 94 % du
temps du diagnostic Rust.

## Complexités algorithmiques - V1

Notations :

- N : nombre de cases.
- R : nombre de robots.
- P : nombre total d'entrées des tables par paires.
- A : nombre d'états développés par A*.
- K : nombre d'états collectifs découverts.

| Opération | Temps | Mémoire |
|---|---|---|
| P1 sur les données personnelles | O(N) en moyenne | O(N) |
| Construction des automates | O(N) en moyenne | O(N) |
| Tables par paires | O(P) | O(P) |
| Heuristique | O(R²) | O(1) supplémentaire |
| Recherche A* | O(A × (R² + R log K)) | O(K × R) |

La complexité de P1 suppose ici un robot et un abri
par composante.

Avec plusieurs abris, la V1 peut répéter les BFS.

La complexité de la recherche A* repose sur les
hypothèses usuelles de hachage moyen.

Le nombre d'états collectifs peut être exponentiel
dans le nombre de robots.

## Architecture

| Fichier | Responsabilité |
|---|---|
| solution.rs | Parsing et solveur V1 P1 |
| broadcast.rs | Automates, PDB et solveur V1 P2 |
| tests.rs | Tests fonctionnels P1 |
| broadcast_tests.rs | Tests P2 et diagnostic |
| prompt.md | Reformulation anglaise |
| README.md | Documentation française |
| example.txt | Exemples officiels |
| input.txt | Données personnelles |

## Tests fonctionnels - V1

| Catégorie | Nombre |
|---|---:|
| Partie 1 | 70 |
| Partie 2 | 80 |
| Total jour 10 | 150 |
| Tests globaux validés | 1470 |
| Tests facultatifs ignorés | 14 |
| Échecs | 0 |

Formatage et Clippy strict validés.

## Benchmarks initiaux - V1

### Partie 1

| Campagne | Médiane |
|---|---:|
| 1 | 698,721 µs |
| 2 | 589,435 µs |
| 3 | 597,381 µs |

### Partie 2

| Campagne | Exécutions | Médiane |
|---|---:|---:|
| 1 | 37 | 55,101 ms |
| 2 | 39 | 51,449 ms |
| 3 | 45 | 44,084 ms |

### Consolidation

| Version | Partie 1 | Partie 2 | Total |
|---|---:|---:|---:|
| V1 | 597,381 µs | 51,449 ms | 52,046381 ms |

La référence est la médiane des médianes des trois
campagnes.

Les benchmarks incluent le parsing et la conversion
du résultat, mais excluent la lecture du fichier.

## Programme initial d'optimisation

| Version | Partie 1 | Partie 2 |
|---|---|---|
| V1 | BFS classique | A* et PDB complètes |
| V2 | Grille linéaire | États et distances compactes |
| V3 | Parcours fusionnés | BFS inverse spécialisé |
| V4 | Grille bordée | Recherche bidirectionnelle |
| V5 | Parcours spécialisés | Stratégie hybride |

Les choix définitifs dépendront des mesures.

Les prochaines versions seront développées selon
une méthodologie accélérée, avec des benchmarks
comparatifs adaptatifs.

## Exécution

```bash
./aoc -d 10 -p 1 -e
./aoc -d 10 -p 2 -e
./aoc -d 10 -p 1
./aoc -d 10 -p 2
./aoc -d 10 -p 1 -b
./aoc -d 10 -p 2 -b
```

### Tests

```bash
docker compose run --rm aoc cargo test day10::
docker compose run --rm test
```

### Diagnostic personnel

```bash
docker compose run --rm aoc cargo test --release diagnostic_personal_broadcast -- --ignored --nocapture
```

### Qualité du code

```bash
docker compose run --rm aoc cargo fmt --check
docker compose run --rm aoc cargo clippy --all-targets -- -D warnings
```

## Résultats V1

| Données | Partie 1 | Partie 2 |
|---|---:|---:|
| Exemple | 48384 | 11424 |
| Personnelles | 45237104640 | 949939200 |

Les deux étoiles ont été validées sur Advent of Code.
