# Jour 03 — Foggy Forest

> La forêt brumeuse

[Énoncé officiel](https://adventofcode.com/2026/day/3)

## Progression

`████████████████████` **100 %**

- [x] Traduction
- [x] Partie 1
- [x] Partie 2
- [x] Tests
- [x] Benchmarks
- [x] Optimisations
- [x] Documentation

## Résumé

| Partie | Réponse | Version retenue | Temps de référence |
|---|---:|---|---:|
| Partie 1 | 329 ⭐ | V5 | 46,716 µs |
| Partie 2 | 1622 ⭐ | V4 | 1,565342 ms |

## 1. Énoncé traduit

### Partie 1

Le train s'arrête dans une grande forêt enveloppée de brume. Les elfes sont ici pour récolter du *pétrichor* et ils ont besoin d'un pétrichor de la meilleure qualité possible.

Le meilleur pétrichor provient des forêts naturelles, mais les elfes ont du mal à se souvenir si cette partie de la forêt est naturelle ou artificielle.

Les protocoles locaux de boisement prévoient que les arbres des forêts artificielles soient espacés de manière relativement régulière, ce qui les fait parfois apparaître selon des configurations prévisibles.

Même si la forêt a été laissée sans entretien pendant un certain temps, ces configurations prévisibles peuvent parfois encore être détectées.

C'est là que vous intervenez. Les elfes vous remettent une carte de tous les arbres de la zone, correspondant aux données de votre exercice.

La carte est une grille dans laquelle chaque position contient soit un arbre (`#`), soit simplement du sol (`.`).

Votre travail consiste à compter le nombre de fois où quatre arbres se trouvent exactement aux quatre sommets d'un carré dont les côtés sont parallèles aux axes de la grille.

Par exemple, chacune de ces petites cartes contient un carré :

```
#...#
.....
.....
.....
#...#
```

```
.#..#
.....
.....
.#..#
.....
```

```
.....
.....
.##..
.##..
.....
```

```
#.###
.##.#
##.##
.#.#.
.##.#
```

Chacune des cartes suivantes contient deux carrés :

```
#..#
.##.
.##.
#..#
```

```
#...#
.....
..#.#
.....
#.#.#
```

```
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
```

```
.##..
.##.#
.....
#.##.
..##.
```

Cette carte contient **5 carrés** : quatre petits et un grand.

```
#.#.#
.....
#.#.#
.....
#.#.#
```

Cette carte contient **30 carrés** :

```
#####
#####
#####
#####
#####
```

Analysez votre carte de tous les arbres présents dans la zone.

**Combien de carrés la carte contient-elle ?**
### Partie 2

Alors que vous terminez votre analyse, l'un des elfes vous fait remarquer que les protocoles locaux de boisement n'exigent pas réellement que les arbres soient plantés de manière alignée sur la grille.

Les carrés ainsi formés pourraient être **inclinés** !

Votre travail consiste une nouvelle fois à compter les carrés, mais vous devez désormais inclure les carrés de toutes les orientations.

Par exemple, chacune de ces cartes contient un carré :

```
#...#
.....
.....
.....
#...#
```

```
.#...
....#
.....
#....
...#.
```

```
..#..
.....
#...#
.....
..#..
```

```
....#..
.......
#......
.......
......#
.......
..#....
```

Chacune des cartes suivantes contient **6 carrés** : quatre petits carrés, un carré moyen et un grand carré.

```
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
```

```
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
```

Cette carte contient **5 carrés** :

```
#.###
.##.#
##.##
.#.#.
.##.#
```

Cette carte contient **196 carrés** :

```
#######
#######
#######
#######
#######
#######
#######
```

Analysez une nouvelle fois votre carte.

**En autorisant les carrés inclinés, combien de carrés la carte contient-elle ?**

## 2. Analyse des données

La forêt est représentée par une grille de caractères :

- `#` : présence d'un arbre.
- `.` : absence d'arbre.

Quatre arbres forment un carré lorsque leurs positions
correspondent exactement aux quatre sommets de celui-ci.

La présence d'autres arbres à l'intérieur ou sur les côtés
du carré n'empêche pas sa comptabilisation.

### Caractéristiques des données personnelles

| Indicateur | Valeur |
|---|---:|
| Largeur | 141 |
| Hauteur | 141 |
| Nombre de cases | 19 881 |
| Nombre d'arbres | 1 466 |
| Nombre de cases vides | 18 415 |
| Densité d'arbres | 7,37 % |
| Carrés alignés potentiels | 924 490 |
| Paires ordonnées d'arbres distincts | 2 147 690 |
| Paires non ordonnées d'arbres distincts | 1 073 845 |

La faible densité d'arbres encourage une recherche
fondée sur leurs positions plutôt que sur l'ensemble
des cases de la grille.

## 3. Partie 1 — Carrés alignés

### Démarche

Un carré aligné est entièrement déterminé par son
sommet supérieur gauche (x, y) et la longueur d
de son côté.

Ses quatre sommets sont :

- A = (x, y)
- B = (x + d, y)
- C = (x + d, y + d)
- D = (x, y + d)

Il suffit de vérifier la présence d'un arbre à chacune
de ces quatre positions.

### Illustration

```text
A . . B
. . . .
. . . .
D . . C
```

### V1 — Parcours exhaustif

La première version parcourt toutes les positions
et toutes les longueurs de côté possibles.

Chaque carré est détecté une seule fois grâce
au choix de son sommet supérieur gauche.

Cette version sert de référence pour les tests
et les benchmarks.

### V2 — Filtrage des sommets de départ

Les positions ne contenant pas d'arbre sont
immédiatement ignorées.

Cette optimisation réduit le nombre de longueurs
de côté examinées sans modifier la méthode générale.

### V3 — Paires horizontales

Deux arbres situés sur une même ligne définissent
le côté supérieur d'un carré potentiel.

Leur différence de coordonnées horizontales
détermine la longueur du côté.

Il reste alors à vérifier les deux sommets inférieurs.

Cette méthode exploite directement la faible densité
d'arbres de la forêt.

### V4 — Représentation binaire

Les lignes de la grille sont représentées par
des mots binaires de type `u64`.

Les opérations binaires permettent de manipuler
plusieurs positions simultanément.

Cette représentation nécessite de gérer correctement
les frontières entre les mots de 64 bits.

Sur nos données, elle ne surpasse pas la V3.

### V5 — Grille plate

La grille est représentée dans un espace mémoire
linéaire plutôt que par une succession de lignes
indépendantes.

Une position (x, y) correspond à l'indice :

```text
index = y * width + x
```

Cette représentation favorise la simplicité
des accès et la localité mémoire.

Associée à la recherche des paires horizontales,
elle obtient les meilleures performances mesurées.

### Solution définitive

La V5 est retenue pour la partie 1.

```rust
pub fn part1(input: &str) -> Result<String, String> {
    count_squares_v5(input).map(|result| result.to_string())
}
```

### Résultats

| Données | Résultat |
|---|---:|
| Exemple commun | 5 |
| Données personnelles | 329 ⭐ |

## 4. Partie 2 — Carrés de toutes orientations

### Démarche géométrique

Deux arbres A et B peuvent définir un côté
d'un carré incliné.

Soient :

```text
A = (ax, ay)
B = (bx, by)

dx = bx - ax
dy = by - ay
```

Une rotation de 90 degrés du vecteur (dx, dy)
donne le vecteur (-dy, dx).

Les deux autres sommets sont alors :

```text
C = (bx - dy, by + dx)
D = (ax - dy, ay + dx)
```

Les quatre positions forment un carré puisque
les côtés ont la même longueur et sont perpendiculaires.

Il reste à vérifier que C et D appartiennent
à la grille et contiennent chacun un arbre.

### Illustration

```text
. A . . .
. . . . B
. . . . .
D . . . .
. . . C .
```

### V1 — Rotation vectorielle

Toutes les paires ordonnées d'arbres distincts
sont examinées.

Pour chaque paire, les deux autres sommets sont
calculés à l'aide d'une rotation vectorielle.

Chaque carré est détecté quatre fois, une fois
pour chacun de ses côtés orientés dans le même sens.

Le résultat final est donc divisé par quatre.

### V2 — Orientation unique

Nous imposons une orientation canonique au côté
utilisé pour construire le carré.

Le vecteur directeur respecte :

```text
dx > 0
dy >= 0
```

Parmi les quatre côtés orientés d'un carré,
un seul satisfait simultanément ces conditions.

Cette propriété évite les détections multiples
et la division finale.

### V3 — Filtrage géométrique

Les contraintes géométriques de la grille
permettent d'écarter des candidats avant
la vérification des sommets.

L'objectif est de réduire le nombre de calculs
et d'accès inutiles.

### V4 — Représentation binaire

La structure `BitGrid` représente la présence
des arbres à l'aide de mots binaires.

Un mot `u64` peut représenter 64 positions.

La présence d'un arbre peut être vérifiée
à l'aide d'un masque binaire.

Pour une largeur de 141 cases, une ligne nécessite
trois mots de 64 bits.

Cette représentation est associée à la recherche
géométrique des carrés.

Elle obtient les meilleures performances lors
des six campagnes comparatives.

### V5 — Recherche par diagonales

Une autre approche consiste à partir de deux
sommets opposés A et C.

Le milieu de la diagonale est également
le centre du carré.

Les deux autres sommets peuvent être calculés
par rotation autour de ce centre :

```text
dx = cx - ax
dy = cy - ay

B = ((ax + cx + dy) / 2,
     (ay + cy - dx) / 2)

D = ((ax + cx - dy) / 2,
     (ay + cy + dx) / 2)
```

Les coordonnées doivent être entières.

Cela nécessite notamment que dx et dy
possèdent la même parité.

Cette approche fournit les bonnes réponses,
mais elle est moins performante que la V4
sur nos données personnelles.

### Solution définitive

La V4 est retenue pour la partie 2.

```rust
pub fn part2(input: &str) -> Result<String, String> {
    count_all_squares_v4(input).map(|result| result.to_string())
}
```

### Résultats

| Données | Partie 1 | Partie 2 |
|---|---:|---:|
| Exemple commun | 5 | 6 |
| Données personnelles | 329 ⭐ | 1622 ⭐ |

### Analyse des résultats personnels

| Type de carré | Nombre | Proportion |
|---|---:|---:|
| Alignés | 329 | 20,28 % |
| Inclinés uniquement | 1 293 | 79,72 % |
| Total | 1 622 | 100 % |

La deuxième partie inclut tous les carrés
comptabilisés dans la première.

## 5. Complexité algorithmique

### Notations

- H : hauteur de la grille.
- W : largeur de la grille.
- T : nombre total d'arbres.
- R_y : nombre d'arbres sur la ligne y.
- n : dimension d'une grille carrée.

### Partie 1 — V5

La lecture et la représentation de la grille
nécessitent un parcours de ses H × W cases.

La recherche fondée sur les paires horizontales
dépend du nombre d'arbres de chaque ligne.

Borne temporelle :

```text
O(H × W + somme(R_y²))
```

Cette borne peut également être exprimée par :

```text
O(H × W + T × W)
```

Dans le pire cas d'une grille carrée entièrement
remplie, la complexité temporelle est O(n³).

La représentation de la grille et des positions
des arbres nécessite au plus O(H × W + T) mémoire.

### Partie 2 — V4

La recherche géométrique examine des paires
d'arbres avec filtrage des candidats.

Une borne supérieure temporelle est :

```text
O(H × W + T²)
```

Dans le pire cas d'une grille carrée entièrement
remplie, T = n², soit O(n⁴).

La représentation binaire nécessite
H × ceil(W / 64) mots de 64 bits.

Le stockage des positions d'arbres nécessite O(T).

### Synthèse

| Partie | Temps maximal | Mémoire maximale |
|---|---|---|
| P1 — V5 | O(H × W + T × W) | O(H × W + T) |
| P2 — V4 | O(H × W + T²) | O(H × ceil(W/64) + T) |

Les optimisations réduisent principalement
le travail réellement effectué et le coût
des accès mémoire.

Elles ne modifient pas nécessairement la classe
de complexité asymptotique dans le pire cas.

## 6. Performances

### 6.1. Environnement

- Rust 1.100.1.
- Édition 2024.
- Exécution dans Docker.
- Compilation en mode Release.
- Données personnelles.
- Aucune dépendance externe.

Le temps de compilation et la lecture du fichier
ne sont pas inclus dans les temps de résolution.

### 6.2. Benchmark initial — V1

100 exécutions par partie.

| Indicateur | Partie 1 | Partie 2 |
|---|---:|---:|
| Minimum | 131,594 µs | 6,603 ms |
| Moyenne | 153,393 µs | 6,813 ms |
| Médiane | 153,065 µs | 6,789 ms |
| Maximum | 183,212 µs | 7,422 ms |

### 6.3. Protocole comparatif

Deux séries de benchmarks ont été réalisées.

Chaque série comprend :

- 3 campagnes.
- 5 versions par partie.
- 100 exécutions de préchauffage.
- 1 000 mesures par version et par campagne.
- Rotation de l'ordre de passage des versions.
- Vérification des résultats.

Le temps de référence correspond à la médiane
des trois médianes de campagne.

La première série est conservée comme référence
historique du projet.

La deuxième série confirme le classement après
la correction Clippy du benchmark.

### 6.4. Première série — Partie 1

Toutes les durées sont exprimées en microsecondes.

| Version | Campagne 1 | Campagne 2 | Campagne 3 | Médiane | Gain | Facteur |
|---|---:|---:|---:|---:|---:|---:|
| V1 | 152,414 | 150,868 | 142,955 | 150,868 | — | ×1,00 |
| V2 | 147,431 | 130,155 | 134,853 | 134,853 | 10,62 % | ×1,12 |
| V3 | 73,897 | 71,564 | 72,998 | 72,998 | 51,61 % | ×2,07 |
| V4 | 102,298 | 102,083 | 104,177 | 102,298 | 32,19 % | ×1,47 |
| **V5** | **46,565** | **46,716** | **47,807** | **46,716** | **69,04 %** | **×3,23** |

```text
V1  ████████████████████ 150,868 µs
V2  ██████████████████   134,853 µs
V3  ██████████            72,998 µs
V4  ██████████████       102,298 µs
V5  ██████                46,716 µs
```

### 6.5. Première série — Partie 2

Toutes les durées sont exprimées en millisecondes.

| Version | Campagne 1 | Campagne 2 | Campagne 3 | Médiane | Gain | Facteur |
|---|---:|---:|---:|---:|---:|---:|
| V1 | 7,994264 | 7,411414 | 8,269570 | 7,994264 | — | ×1,00 |
| V2 | 2,503568 | 2,536698 | 2,879759 | 2,536698 | 68,27 % | ×3,15 |
| V3 | 1,630680 | 1,652189 | 1,856852 | 1,652189 | 79,33 % | ×4,84 |
| **V4** | **1,559609** | **1,565342** | **1,766977** | **1,565342** | **80,42 %** | **×5,11** |
| V5 | 3,672344 | 3,677621 | 4,265098 | 3,677621 | 54,00 % | ×2,17 |

```text
V1  ████████████████████ 7,994 ms
V2  ██████               2,537 ms
V3  ████                 1,652 ms
V4  ████                 1,565 ms
V5  █████████            3,678 ms
```

### 6.6. Deuxième série — Confirmation

| Version | Médiane P1 | Gain P1 | Médiane P2 | Gain P2 |
|---|---:|---:|---:|---:|
| V1 | 154,159 µs | — | 7,876584 ms | — |
| V2 | 148,600 µs | 3,61 % | 2,817497 ms | 64,23 % |
| V3 | 81,277 µs | 47,28 % | 1,726313 ms | 78,08 % |
| V4 | 112,745 µs | 26,86 % | **1,650025 ms** | **79,05 %** |
| V5 | **53,906 µs** | **65,03 %** | 4,147748 ms | 47,34 % |

Les versions V5 P1 et V4 P2 remportent
chacune les six campagnes.

### 6.7. Benchmark standard final

Commande :

```sh
./aoc -d 3 -b
```

| Indicateur | Partie 1 — V5 | Partie 2 — V4 |
|---|---:|---:|
| Minimum | 44,208 µs | 1,373 ms |
| Moyenne | 52,152 µs | 1,450 ms |
| Médiane | 51,153 µs | 1,443 ms |
| Maximum | 89,401 µs | 1,693 ms |
| Exécutions | 100 | 100 |

### 6.8. Bilan des optimisations

| Indicateur | Partie 1 | Partie 2 |
|---|---:|---:|
| Version initiale | V1 | V1 |
| Version définitive | V5 | V4 |
| Temps initial comparatif | 150,868 µs | 7,994264 ms |
| Temps optimisé comparatif | 46,716 µs | 1,565342 ms |
| Réduction | 69,04 % | 80,42 % |
| Accélération | ×3,23 | ×5,11 |

Somme des médianes individuelles :

| Indicateur | Valeur |
|---|---:|
| Temps initial | 8,145132 ms |
| Temps optimisé | 1,612058 ms |
| Temps économisé | 6,533074 ms |
| Réduction indicative | 80,21 % |
| Accélération indicative | ×5,05 |

Cette somme ne constitue pas un chronométrage
direct des deux parties réunies.

### 6.9. Reproduire les benchmarks

Benchmark standard :

```sh
./aoc -d 3 -b
```

Benchmark comparatif avancé :

```sh
docker compose run --rm aoc cargo test --release \
    benchmark_day03_versions -- \
    --ignored --nocapture --test-threads=1
```

Les deux séries représentent 60 000 mesures
chronométrées et 6 000 préchauffages.

Leur durée cumulée est de 123,48 secondes.

## 7. Tests et qualité du code

| Indicateur | Résultat |
|---|---:|
| Exemples officiels P1 | 10/10 |
| Exemples officiels P2 | 8/8 |
| Tests fonctionnels jour 03 | 119/119 |
| Tests fonctionnels du projet | 228/228 |
| Tests échoués | 0 |
| Benchmarks facultatifs du projet | 3 |
| Avertissements Clippy | 0 |
| Dépendances externes | 0 |

### Validation exhaustive

Les différentes implémentations sont comparées
sur toutes les configurations de plusieurs
petites grilles.

| Dimensions | Configurations |
|---|---:|
| 2 × 2 | 16 |
| 3 × 3 | 512 |
| 3 × 4 | 4 096 |
| 4 × 3 | 4 096 |
| 4 × 4 | 65 536 |
| Total | 74 256 |

Ces tests vérifient notamment :

- L'équivalence des différentes implémentations.
- Les grilles vides et rectangulaires.
- Les caractères invalides.
- Les carrés inclinés.
- Les coordonnées hors limites.
- Les frontières entre mots binaires.
- Les résultats sur les données personnelles.

### Validation mathématique

Pour une grille carrée entièrement remplie,
le nombre de carrés alignés est :

```text
n(n - 1)(2n - 1) / 6
```

Le nombre de carrés de toutes orientations est :

```text
n²(n² - 1) / 12
```

Ces formules fournissent des références
indépendantes des algorithmes de recherche.

## 8. Notions Rust découvertes ou approfondies

| Notion | Utilisation |
|---|---|
| `struct` et `impl` | Représentations de la grille |
| `Vec` | Stockage dynamique des données |
| `Vec<Vec<bool>>` | Représentation par lignes |
| Grille plate | Indexation linéaire et localité mémoire |
| `usize` | Indices et dimensions |
| `isize` | Coordonnées et déplacements signés |
| `u64` | Mots binaires et comptage |
| Opérateurs binaires | Masques et accès aux bits |
| Décalages binaires | Manipulation des positions |
| `count_ones()` | Comptage des bits actifs |
| `checked_add()` | Protection contre les débordements |
| `Result` | Gestion des erreurs |
| `Option` | Représentation d'une valeur facultative |
| `iter_mut()` | Parcours mutable |
| `enumerate()` | Parcours avec indice |
| `#[cfg(test)]` | Conservation des versions historiques |
| `#[ignore]` | Benchmarks facultatifs |
| `include_str!()` | Chargement des données de test |
| `black_box()` | Limitation des optimisations du benchmark |
| `Instant` et `Duration` | Mesure des performances |

## 9. Enseignements

Une représentation mémoire plus compacte
ne garantit pas systématiquement une
amélioration des performances.

La V4 est moins rapide que la V5 pour
la première partie, mais plus rapide pour
la deuxième.

Deux parties d'un même problème peuvent donc
nécessiter des structures de données différentes.

La dernière version développée n'est pas
nécessairement la meilleure.

Les résultats expérimentaux dépendent également
de la taille, de la densité des données et
de l'environnement matériel.

## 10. Pistes d'amélioration

Les solutions retenues sont suffisamment rapides
pour les données personnelles.

D'autres pistes pourraient néanmoins être
étudiées dans un contexte expérimental :

- Générer des forêts de tailles et densités variées.
- Identifier les seuils où les bitsets deviennent
  plus intéressants que les grilles plates.
- Sélectionner dynamiquement une implémentation.
- Mutualiser certaines étapes de lecture et d'analyse.
- Étudier la vectorisation SIMD.
- Mesurer séparément le parsing et la recherche.
- Comparer les résultats avec d'autres langages.
- Étudier les allocations et les accès au cache CPU.

Ces pistes ne sont pas nécessaires à la validation
de la journée et n'ont pas été implémentées.

## Conclusion

Les deux étoiles sont obtenues.

Les versions définitives sont :

- Partie 1 : V5 — Grille plate.
- Partie 2 : V4 — Représentation binaire.

Les versions historiques restent disponibles
pour les tests et les benchmarks comparatifs.

**Jour 03 terminé — 100 %.**
