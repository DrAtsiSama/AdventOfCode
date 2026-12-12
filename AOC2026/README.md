# Advent of Code 2026 — Rust

> Résolution des exercices Advent of Code 2026 en Rust,
> dans un environnement Docker, avec documentation en français.

## Objectifs

- Découvrir le langage Rust.
- Approfondir les connaissances algorithmiques.
- Produire des solutions lisibles, commentées et documentées.
- Mesurer et optimiser les performances.
- Constituer une base de comparaison avec d'autres langages.
- Conserver un environnement reproductible avec Docker.

## Progression

### Environnement de développement — V0.1

`████████████████████` **100 % — 5/5**

| Étape | Description | État |
|---|---|---|
| 1/5 | Initialisation Rust | ✅ |
| 2/5 | Configuration Docker Compose | ✅ |
| 3/5 | Programme principal et CLI | ✅ |
| 4/5 | Outils communs et benchmarks | ✅ |
| 5/5 | Documentation et validation finale | ✅ |

### Environnement de développement — V0.2

`████████████████████` **100 % — 4/4**

| Étape | Description | État |
|---|---|---|
| 1/4 | Gestion des exemples spécifiques | ✅ |
| 2/4 | Adaptation du programme principal | ✅ |
| 3/4 | Tests et vérification des régressions | ✅ |
| 4/4 | Documentation et validation finale | ✅ |

### Calendrier 2026

**Étoiles obtenues : 24 / 24**

`████████████████████` **100 %**

| Jour | Exercice | Partie 1 | Partie 2 | Documentation |
|---|---|---|---|---|
| 01 | [Dusty Shed](days/day01/README.md) | ⭐ | ⭐ | ✅ |
| 02 | [Fulminating Farmland](days/day02/README.md) | ⭐ | ⭐ | ✅ |
| 03 | [Foggy Forest](days/day03/README.md) | ⭐ | ⭐ | ✅ |
| 04 | [Perilous Pier](days/day04/README.md) | ⭐ | ⭐ | ✅ |
| 05 | [Rhythmic Factory](days/day05/README.md) | ⭐ | ⭐ | ✅ |
| 06 | [Obscured Airfield](days/day06/README.md) | ⭐ | ⭐ | ✅ |
| 07 | [Lava Flows](days/day07/README.md) | ⭐ | ⭐ | ✅ |
| 08 | [Word Pass](days/day08/README.md) | ⭐ | ⭐ | ✅ |
| 09 | [Peaceful Parlor](days/day09/README.md) | ⭐ | ⭐ | ✅ |
| 10 | [Icy Expanse](days/day10/README.md) | ⭐ | ⭐ | ✅ |
| 11 | [Sprawling Warehouse](days/day11/README.md) | ⭐ | ⭐ | ✅ |
| 12 | [Unfathomable Workshop](days/day12/README.md) | ⭐ | ⭐ | ✅ |

### Légende

- ⬜ Non commencé
- 🔄 En cours
- ⭐ Réponse validée sur Advent of Code
- ✅ Documentation terminée

## Environnement technique

| Technologie | Version / Utilisation |
|---|---|
| Rust | 1.100.1 — Édition 2024 |
| Cargo | 1.100.1 |
| Docker | Environnement de développement |
| Docker Compose | Exécution des conteneurs |
| Rustfmt | Formatage du code |
| Clippy | Analyse statique |
| Bash | Automatisation des tâches |
| Markdown | Documentation |

Aucune installation locale de Rust n'est nécessaire.

Le projet privilégie la bibliothèque standard de Rust et ne
possède actuellement aucune dépendance externe.

## Architecture

```text
AOC2026/
├── days/
│   └── dayXX/
│       ├── example.txt
│       ├── example_part1.txt (facultatif)
│       ├── example_part2.txt (facultatif)
│       ├── input.txt
│       ├── prompt.md
│       ├── README.md
│       ├── solution.rs
│       └── tests.rs
├── scripts/
│   └── create-day.sh
├── src/
│   ├── utils/
│   │   ├── benchmark.rs
│   │   ├── input.rs
│   │   └── mod.rs
│   ├── cli.rs
│   ├── days.rs
│   └── main.rs
├── aoc
├── Cargo.lock
├── Cargo.toml
├── compose.yaml
├── Dockerfile
├── .dockerignore
├── .gitignore
└── README.md
```

## Installation

Depuis le dossier AOC2026 :

```sh
docker compose build
```

Initialiser les permissions du cache Cargo si nécessaire :

```sh
docker compose run --rm --user 0 aoc \
  chown -R "$(id -u):$(id -g)" /cargo
```

Vérifier le fonctionnement du programme :

```sh
./aoc --help
```

## Commandes disponibles

| Commande | Description |
|---|---|
| `./aoc` | Exécuter la dernière journée |
| `./aoc -d 1` | Exécuter le jour 1 |
| `./aoc -d 1 -p 1` | Exécuter la partie 1 |
| `./aoc -d 1 -p 2` | Exécuter la partie 2 |
| `./aoc -d 1 -e` | Utiliser les données d'exemple |
| `./aoc -d 1 -b` | Benchmark du jour 1 |
| `./aoc -a` | Exécuter toutes les journées |
| `./aoc -a -b` | Benchmark de toutes les journées |
| `./aoc -l` | Lister les journées disponibles |
| `./aoc -h` | Afficher l'aide |

Les arguments peuvent être combinés.

### Sélection des exemples — V0.2

En mode exemple, chaque partie utilise en priorité
son fichier spécifique lorsqu'il existe :

- Partie 1 : example_part1.txt.
- Partie 2 : example_part2.txt.
- En leur absence : example.txt.

En mode personnel, les deux parties utilisent input.txt.

Lorsque les deux parties utilisent le même fichier,
les données ne sont chargées qu'une seule fois.

Exemple : benchmark de la première partie du jour 1
avec les données d'exemple.

```sh
./aoc -d 1 -p 1 -e -b
```

## Créer une nouvelle journée

```sh
./scripts/create-day.sh 1
```

Le générateur crée les fichiers nécessaires sans écraser
les journées existantes.

La journée doit ensuite être enregistrée dans `src/days.rs`.

## Organisation d'une journée

| Fichier | Description |
|---|---|
| `prompt.md` | Énoncé original ou synthèse de l'énoncé |
| `README.md` | Traduction française, démarche et documentation |
| `input.txt` | Données personnelles |
| `example.txt` | Données d'exemple communes |
| `example_part1.txt` | Exemple spécifique P1 (facultatif) |
| `example_part2.txt` | Exemple spécifique P2 (facultatif) |
| `solution.rs` | Solutions Rust commentées |
| `tests.rs` | Tests unitaires |

Les énoncés et données sont destinés à un usage personnel.
Ils ne doivent pas être redistribués publiquement.

## Méthodologie quotidienne

1. Préparer les fichiers de la journée.
2. Traduire l'énoncé en français.
3. Analyser le problème et les données.
4. Développer et tester la première partie.
5. Valider la première réponse sur Advent of Code.
6. Développer et tester la deuxième partie.
7. Valider la deuxième réponse sur Advent of Code.
8. Mesurer les performances.
9. Optimiser les solutions si nécessaire.
10. Finaliser la documentation, effectuer le commit et le push.

## Tests et qualité du code

Exécuter les tests :

```sh
docker compose run --rm test
```

Formater le code :

```sh
docker compose run --rm aoc cargo fmt
```

Vérifier le formatage :

```sh
docker compose run --rm aoc cargo fmt --check
```

Analyser le code :

```sh
docker compose run --rm aoc cargo clippy --all-targets -- -D warnings
```

### Bilan initial

| Indicateur | Résultat |
|---|---|
| Tests unitaires | 22/22 |
| Avertissements Clippy | 0 |
| Dépendances externes | 0 |

### Bilan final — Advent of Code 2026 terminé

| Indicateur | Résultat |
|---|---|
| Tests de l'infrastructure | 31/31 |
| Tests fonctionnels des journées | 1614/1614 |
| Total des tests fonctionnels | 1645/1645 |
| Benchmarks facultatifs | 13 |
| Diagnostics facultatifs | 5 |
| Total des tests enregistrés | 1663 |
| Avertissements Clippy | 0 |
| Dépendances externes | 0 |
| Journées terminées | 12/12 |
| Étoiles obtenues | 24/24 |

## Performances

Les solutions sont exécutées en mode Release.

Le temps de compilation n'est pas inclus dans les mesures.

Le temps de lecture des fichiers est mesuré séparément.
Le temps de résolution inclut le traitement des données
effectué par chaque solution.

Le benchmark réalise jusqu'à 100 exécutions, avec un budget
indicatif de deux secondes par partie.

Il mesure :

- Le temps minimum.
- Le temps maximum.
- Le temps moyen.
- Le temps médian.
- Le nombre d'exécutions.
- La cohérence des résultats.

Le budget temporel ne constitue pas un timeout.

### Benchmarks comparatifs avancés

Certaines journées disposent également de benchmarks
comparatifs dédiés dans leurs tests.

Ces benchmarks permettent de comparer plusieurs versions
d'un même algorithme dans des conditions plus homogènes.

Ils peuvent utiliser des préchauffages, un nombre supérieur
de mesures et plusieurs campagnes indépendantes.

La méthodologie et les commandes correspondantes sont
documentées dans le README de chaque journée.

### Tableau des performances

Les temps de référence sont mesurés avec les données
personnelles, en mode Release.

Ils correspondent à la médiane du benchmark standard
ou à la médiane des médianes des campagnes comparatives.

La méthodologie exacte est documentée pour chaque journée.

| Jour | Partie 1 | Partie 2 | Complexité P1 | Complexité P2 |
|---|---|---|---|---|
| 01 | 31,940 µs | 31,591 µs | O(n)* | O(n)* |
| 02 | 778 ns | 2,061 µs | O(n) | O(n) |
| 03 | 46,716 µs | 1,565342 ms | O(n³)* | O(n⁴)* |
| 04 | 228,164 µs | 187,606 µs | O(N × L²)* | O(n + B × n log n)* |
| 05 | 3,312 µs | 440,744 µs | O(K × (C + log K))* | O(ceil(M/64) + U × B × C)* |
| 06 | 92,448 µs | 105,202 µs | O(S + V + E + R)* | O(S + V + E + R)* |
| 07 | 150,387 µs | 374,539 µs | O(S + N + E)* | O(S + M + K × W)* |
| 08 | 343 ns | 395 ns | O(I + L + K)* | O(I + L + K)* |
| 09 | 683,484 µs | 1,663845 ms | O(N) | O(N)* |
| 10 | 24,468 µs | 17,870691 ms | O(N) | O(N + P + A × (R² + R log K))* |
| 11 | 8,088 µs | 867,041 µs | O(L) | O(L + N × K)* |
| 12 | 24,575711 ms | Narrative | O(D × R × B²)* | Sans objet |

* Jour 01 : complexité O(n) lorsque le tableau fixe est
utilisé. En cas de repli vers la HashMap, la complexité
moyenne est O(n + k).

* Jour 03 : complexités maximales pour une grille carrée
entièrement remplie. Les bornes tenant compte du nombre
d'arbres sont détaillées dans le README de la journée.
Les versions retenues sont V5 pour P1 et V4 pour P2.

* Jour 04 : V5 retenue pour les deux parties.
  N représente le nombre de codes-barres, L leur longueur maximale,
  n la longueur concaténée et B = ceil(n / 64).
  La complexité P1 indiquée concerne les codes-barres de longueur <= 64.
  Les temps correspondent aux médianes des six médianes de campagne,
  obtenues lors de deux séries comparatives totalisant 60000 mesures.

* Jour 05 : V5 retenue pour les deux parties.
  K représente le nombre de transformations réalisées en P1,
  C le coût d'une transformation, B le nombre de boutons,
  U le nombre d'états accessibles et M = 10000.
  Les temps correspondent aux médianes des six médianes de campagne,
  obtenues lors de deux séries comparatives totalisant 60000 mesures.
  La mémoire des marqueurs de visite P2 est réduite de 87,44 %.

* Jour 06 : V5 retenue pour les deux parties.
  S représente la taille du texte, V le nombre de sommets,
  E le nombre de connexions et R la taille du tableau
  d'indexation directe, plafonnée à 65 536 entrées.
  Les complexités indiquées utilisent le coût moyen du hachage.
  Les temps correspondent aux médianes des six médianes de campagne,
  obtenues lors de deux séries comparatives totalisant 60000 mesures.
  Le gain global indicatif par rapport à V1 est de 92,90 %.

* Jour 07 : V5 retenue pour les deux parties.
  S représente la taille du texte, N le nombre de variables
  et E le nombre de dépendances.
  M représente le nombre d'équations, K le nombre
  d'opérations d'élimination et W leur largeur maximale.
  Les complexités sont exprimées en opérations arithmétiques,
  avec un coût moyen du hachage pour la partie 1.
  Les temps correspondent aux médianes des six médianes de campagne,
  obtenues lors de deux séries comparatives totalisant 60000 mesures.
  Le gain global indicatif par rapport à V1 est de 68,64 %.

* Jour 08 : V5 retenue pour P1 et V4 pour P2.
  I représente la taille du texte d'entrée,
  L la longueur du mot de passe et K le nombre total
  de traitements d'intervalles, remontées comprises.
  Les deux parties utilisent une résolution inverse
  sans construction de la chaîne complète.
  Les temps correspondent aux médianes des six médianes de campagne,
  obtenues lors de deux séries comparatives totalisant 60000 mesures.
  Le gain global indicatif par rapport à V1 est de 85,82 %.

* Jour 09 : V5 retenue pour P1 et V4 pour P2.
  N représente le nombre de cases de la grille.
  La partie 1 utilise une table de déduction précalculée
  et une propagation directe des contraintes.
  La partie 2 utilise la fusion incrémentale des chemins,
  sans reconstruction de l'Union-Find.
  La complexité P2 indiquée exclut le fallback avec
  backtracking, dont le coût peut être exponentiel.
  Aucun fallback n'a été nécessaire sur les données personnelles.
  Les temps correspondent aux médianes des six médianes de campagne,
  obtenues lors de deux séries comparatives totalisant 60000 mesures.
  Le gain global indicatif par rapport à V1 est de 77,56 %.

* Jour 10 : V5 retenue pour les deux parties.
  N représente le nombre de cases.
  P représente le nombre d'entrées des tables par paires,
  R le nombre de robots, A les états développés par A*
  et K les états collectifs découverts.
  Pour deux robots, la complexité moyenne est O(N + Q),
  où Q représente le produit des tailles des automates.
  La partie 1 exploite les arbres avec un repli BFS.
  La partie 2 utilise une recherche bidirectionnelle
  pour les paires et conserve A* pour les groupes plus grands.
  Les temps correspondent aux médianes de trois campagnes
  comparatives totalisant 4950 mesures.
  Le gain global indicatif par rapport à V1 est de 60,48 %.

* Jour 11 : V3 retenue pour la partie 1 et V5 pour la partie 2.
  L représente la taille du texte, N le nombre d'instructions
  et K le nombre maximal d'intervalles intermédiaires.
  La V5 supprime le tri général, transforme les intervalles
  inconditionnels en place et utilise des bornes i64 avec repli i128.
  Trois campagnes et 15450 mesures chronométrées.
  Temps cumulé indicatif : 875,129 µs.
  Réduction globale du temps : 91,85 %.

* Jour 12 : V5 retenue pour la partie 1.
  D représente le nombre d'assemblages récursifs,
  R le nombre de types de salles et B la largeur
  d'un modèle élémentaire.
  La complexité indiquée concerne la phase récursive
  lorsque les certificats restent valides.
  Le pire cas optimisé est O(D × R × B² log B),
  hors préparation initiale et repli générique.
  Le comparatif général comprend 1500 mesures.
  Le duel final V4/V5 comprend 600 mesures.
  La V5 remporte les trois campagnes du duel final,
  avec une médiane de 20,409561 ms.
  Le benchmark CLI final donne une médiane de 17,781 ms.
  La partie 2 est narrative et ne nécessite aucun calcul.

## Objectifs de performance

| Temps | Évaluation |
|---|---|
| Moins de 10 ms | Excellent |
| 10 à 100 ms | Très bon |
| 100 ms à 1 s | Correct |
| 1 à 15 s | À étudier |
| Plus de 15 s | À optimiser |

Ces seuils sont des objectifs internes au projet.
Ils ne constituent pas une mesure universelle de la qualité
d'un algorithme.

## Bilan algorithmique final

Les douze journées disposent chacune de cinq versions
algorithmiques comparées et validées.

`████████████████████` **100 % — 60/60 versions**

La seconde partie du jour 12 est narrative.
Elle ne nécessite pas d'optimisation algorithmique.

### Versions retenues

| Jour | Partie 1 | Partie 2 | Versions validées |
|---|---|---|---:|
| 01 | V4 | V4 | 5/5 |
| 02 | V4 | V4 | 5/5 |
| 03 | V5 | V4 | 5/5 |
| 04 | V5 | V5 | 5/5 |
| 05 | V5 | V5 | 5/5 |
| 06 | V5 | V5 | 5/5 |
| 07 | V5 | V5 | 5/5 |
| 08 | V5 | V4 | 5/5 |
| 09 | V5 | V4 | 5/5 |
| 10 | V5 | V5 | 5/5 |
| 11 | V3 | V5 | 5/5 |
| 12 | V5 | Narrative | 5/5 |
| **Total** | | | **60/60** |

### Répartition des versions sélectionnées

| Version | Parties algorithmiques | Proportion |
|---|---:|---:|
| V1 | 0 | 0 % |
| V2 | 0 | 0 % |
| V3 | 1 | 4,35 % |
| V4 | 7 | 30,43 % |
| V5 | 15 | 65,22 % |
| **Total** | **23** | **100 %** |

La dernière version développée n'est pas systématiquement
la meilleure. La sélection repose sur les mesures comparatives,
la validation fonctionnelle et les caractéristiques des algorithmes.

### Objectifs réalisés

| Objectif | Résultat |
|---|---|
| Découverte du langage Rust | Réalisé |
| Calendrier Advent of Code 2026 | 24/24 étoiles |
| Solutions Rust | 12/12 journées |
| Versions algorithmiques | 60/60 |
| Documentation quotidienne | 12/12 |
| Tests fonctionnels | 1645/1645 |
| Dépendances Rust externes | 0 |
| Environnement Docker reproductible | Réalisé |

Les temps de référence des 23 parties algorithmiques
sont tous inférieurs à 100 ms sur la machine de développement.

- 21 parties sont classées Excellent.
- 2 parties sont classées Très bon.
- Aucune partie ne dépasse 100 ms.

Ces résultats sont propres à la machine, aux données
personnelles et aux protocoles documentés.

## Conventions de développement

- Variables et fonctions en anglais.
- Commentaires et documentation en français.
- Solutions indépendantes pour chaque journée.
- Bibliothèque standard privilégiée.
- Tests des exemples et des cas particuliers.
- Complexité temporelle et mémoire documentée.
- Optimisations expliquées.
- Validation manuelle des réponses sur Advent of Code.

## Conventions Git

### Initialisation du projet

```text
AOC2026 V0.1 1/5 - Initialisation du projet Rust
AOC2026 V0.1 2/5 - Configuration Docker Compose
AOC2026 V0.1 3/5 - Programme principal et CLI
AOC2026 V0.1 4/5 - Outils communs et benchmarks
AOC2026 V0.1 5/5 - Documentation et validation finale
```

### Résolution quotidienne

```text
AOC2026 Day 01 - Part 1
AOC2026 Day 01 - Part 2
AOC2026 Day 01 - Optimisation et documentation
```

## Liens utiles

- [Advent of Code 2026](https://adventofcode.com/2026)
- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust Standard Library](https://doc.rust-lang.org/std/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
