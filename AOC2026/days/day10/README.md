# Jour 10 - Icy Expanse

## Informations générales

- Calendrier : Advent of Code 2026.
- Langage : Rust.
- Énoncé : https://adventofcode.com/2026/day/10
- Partie 1 : validée.
- Partie 2 : validée.
- Étoiles obtenues : 2/2.
- Version actuelle : V5 pour les deux parties.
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
| optimized.rs | Solveurs P1 V2 à V5 |
| broadcast_optimized.rs | Solveurs P2 V2 à V5 |
| benchmark.rs | Tests comparatifs et benchmarks |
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


## Optimisations V2 à V5

### V2 — Représentation indexée

Partie 1 :

- Conversion des grilles en tableaux linéaires.
- Remplacement des HashSet par des tableaux indexés.
- Réutilisation des structures de parcours.
- Recherche BFS du plus proche abri.

Partie 2 :

- Prédécesseurs représentés par des tableaux fixes.
- Deux prédécesseurs au maximum par direction.
- Suppression des allocations dynamiques dans les
  listes compactes utilisées par le BFS des paires.
- Conservation du BFS inverse complet.

### V3 — Fusion des parcours et distances compactes

Partie 1 :

- Fusion de l'identification des composantes et
  du calcul des distances.
- Utilisation d'une file linéaire avec index de lecture.
- Un seul BFS par composante contenant un robot.

Partie 2 :

- Distances stockées sur 16 bits.
- Utilisation d'une file linéaire.
- Réduction de 75 % de la mémoire de la table
  de distances par rapport aux usize sur 64 bits.
- Repli vers V2 si la capacité des u16 est dépassée.

### V4 — Bordures sentinelles et arrêt anticipé

Partie 1 :

- Ajout d'une bordure d'obstacles autour de la grille.
- Calcul direct des quatre indices voisins.
- Suppression des vérifications explicites de bordure.

Partie 2 :

- Conservation des distances compactes.
- Arrêt du BFS inverse lorsque l'état initial
  est extrait de la file.
- Suppression de l'exploration restante inutile.

### V5 — Arbres et recherche bidirectionnelle

Partie 1 :

- Exploitation de la structure arborescente
  des labyrinthes personnels.
- Parcours DFS itératif.
- Calcul des distances depuis chaque robot.
- Détection des cycles.
- Repli vers le BFS V4 lorsqu'un cycle est détecté.

Dans un arbre, le chemin entre deux sommets est unique.
La profondeur du parcours depuis le robot correspond
donc à la distance minimale vers chaque abri.

Partie 2 :

- Recherche BFS bidirectionnelle pour deux robots.
- Transitions directes depuis l'état initial.
- Véritables prédécesseurs depuis l'état final.
- Développement de couches complètes.
- Sélection de la frontière contenant le moins d'états.
- Conservation de la meilleure distance de rencontre.
- Arrêt lorsque les profondeurs explorées garantissent
  qu'aucune solution plus courte ne peut être trouvée.

Les groupes contenant plus de deux robots conservent
la recherche A* et les tables de distances historiques.

Les optimisations P2 ciblent principalement les régions
contenant exactement deux robots.

La cinquième région constituait environ 94 % du coût
du diagnostic initial.

## Complexités algorithmiques finales

Notations :

- N : nombre de cases de la région.
- R : nombre de robots.
- Q : produit des tailles des deux automates.
- P : nombre total d'entrées des tables par paires.
- A : nombre d'états développés par A*.
- K : nombre d'états collectifs découverts.

| Solveur | Temps | Mémoire |
|---|---|---|
| P1 V5 | O(N) | O(N) |
| P2 V5, un robot | O(N) en moyenne | O(N) |
| P2 V5, deux robots | O(N + Q) en moyenne | O(N + Q) |
| P2 V5, plus de deux robots | O(N + P + A × (R² + R log K)) en moyenne | O(N + P + K × R) |

La construction des automates conserve le coût moyen
du hachage de la V1.

Le BFS bidirectionnel réduit le nombre d'états
effectivement explorés, sans modifier la borne maximale
O(Q) du graphe collectif à deux robots.

Les deux tables u16 de la recherche bidirectionnelle
occupent ensemble quatre octets par état, contre huit
octets pour la table usize de V1 sur une architecture
64 bits, hors files et structures auxiliaires.

La recherche A* peut conserver une complexité
exponentielle dans le nombre de robots.

Les restrictions structurelles de la V1 restent
applicables aux versions optimisées.

## Protocole de benchmark comparatif

Le jour 10 inaugure un protocole accéléré.

| Paramètre | Partie 1 | Partie 2 |
|---|---:|---:|
| Versions | 5 | 5 |
| Campagnes | 3 | 3 |
| Échauffements par version et campagne | 10 | 3 |
| Mesures par version et campagne | 300 | 30 |
| Mesures totales | 4500 | 450 |

Bilan :

- 4950 mesures chronométrées.
- 195 échauffements.
- Rotation de l'ordre des versions entre les campagnes.
- Utilisation de black_box.
- Vérification des résultats hors chronométrage.
- Parsing inclus.
- Lecture des fichiers exclue.
- Conversion finale en String exclue.
- Consolidation par médiane des médianes.

Le nombre de mesures est réduit de 91,75 % par rapport
au protocole précédent de 60000 mesures.

Les résultats initiaux du benchmark CLI sont conservés
à titre historique, mais les gains définitifs utilisent
la V1 mesurée dans les mêmes conditions comparatives.

## Résultats des benchmarks comparatifs

| Version | P1 (µs) | P2 (µs) | Total (µs) | Gain global |
|---|---:|---:|---:|---:|
| V1 | 644,878 | 44633,615 | 45278,493 | — |
| V2 | 70,934 | 42246,305 | 42317,239 | 6,54 % |
| V3 | 43,607 | 39396,408 | 39440,015 | 12,89 % |
| V4 | 35,389 | 29529,167 | 29564,556 | 34,71 % |
| V5 | 24,468 | 17870,691 | 17895,159 | 60,48 % |

### Représentation graphique

```text
Temps cumulé

V1  ██████████████████████████████  45,278 ms
V2  ████████████████████████████    42,317 ms
V3  ██████████████████████████      39,440 ms
V4  ████████████████████            29,565 ms
V5  ████████████                    17,895 ms
```

## Sélection des solveurs définitifs

| Indicateur | Partie 1 | Partie 2 | Total |
|---|---:|---:|---:|
| Version retenue | V5 | V5 | V5 |
| Campagnes remportées | 3/3 | 3/3 | 3/3 |
| Réduction du temps | 96,21 % | 59,96 % | 60,48 % |
| Accélération | ×26,36 | ×2,50 | ×2,53 |

Une seule série comparative a été retenue,
les deux V5 ayant remporté les trois campagnes.

### Objectifs de performance

| Niveau | Objectif P1 | Objectif P2 | P1 | P2 | Total |
|---|---:|---:|:---:|:---:|:---:|
| Bronze | < 500 µs | < 100 ms | Oui | Oui | Oui |
| Argent | < 200 µs | < 50 ms | Oui | Oui | Oui |
| Or | < 100 µs | < 20 ms | Oui | Oui | Oui |
| Platine | < 50 µs | < 10 ms | Oui | Non | Non |
| Diamant | < 25 µs | < 5 ms | Oui | Non | Non |

Le niveau global utilise la somme des seuils
des deux parties.

Bilan : Diamant en P1, Or en P2 et Or au total.

## Tests fonctionnels finaux

| Catégorie | Nombre |
|---|---:|
| Tests historiques P1 | 70 |
| Tests historiques P2 | 80 |
| Nouveaux tests comparatifs | 9 |
| Configurations de paires générées | 256 |
| Tests fonctionnels jour 10 | 159 |
| Tests fonctionnels globaux | 1479 |
| Benchmarks facultatifs globaux | 10 |
| Diagnostics facultatifs globaux | 5 |
| Total des tests enregistrés | 1494 |
| Échecs | 0 |
| Avertissements Clippy | 0 |

Les configurations générées sont intégrées aux tests
comparatifs et ne constituent pas des tests Rust
indépendants supplémentaires.

## Reproduire les benchmarks

```bash
docker compose run --rm aoc cargo test --release benchmark_day10_versions -- --ignored --nocapture
```

## Résultats définitifs

| Données | Partie 1 | Partie 2 |
|---|---:|---:|
| Exemple | 48384 | 11424 |
| Personnelles | 45237104640 | 949939200 |

| Indicateur | Résultat |
|---|---|
| Étoiles | 2/2 |
| Version finale P1 | V5 |
| Version finale P2 | V5 |
| Temps médian P1 | 24,468 µs |
| Temps médian P2 | 17,870691 ms |
| Temps cumulé | 17,895159 ms |
| Gain global | 60,48 % |
| Tests | 159/159 |
| Dépendances externes | 0 |
| Statut | Terminé |

Les deux étoiles ont été validées sur Advent of Code.
Les versions historiques restent disponibles pour
les tests et les benchmarks comparatifs.
