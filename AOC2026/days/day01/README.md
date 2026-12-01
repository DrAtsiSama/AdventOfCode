# Jour 01 — Dusty Shed (Le hangar poussiéreux)

> Advent of Code 2026 — Rust

[Énoncé officiel](https://adventofcode.com/2026/day/1)

## Progression

`████████████████████` **100 % — 10/10**

- [x] Préparation des fichiers
- [x] Traduction intégrale de l'énoncé
- [x] Analyse du problème
- [x] Développement de la partie 1
- [x] Première étoile
- [x] Développement de la partie 2
- [x] Deuxième étoile
- [x] Benchmarks initiaux
- [x] Optimisation et robustesse
- [x] Documentation finale

## Résumé

| Indicateur | Résultat |
|---|---:|
| Étoiles | ⭐⭐ |
| Partie 1 | 33712536 |
| Partie 2 | 39373224 |
| Temps médian P1 | 31,940 µs |
| Temps médian P2 | 31,591 µs |
| Solution finale | V4 |
| Tests propres au jour 01 | 31/31 |
| Tests fonctionnels du projet | 53/53 |
| Dépendances externes | 0 |

## 1. Énoncé traduit

### Partie 1

« Alors, tu sais à quel point nous avons eu mauvais temps
ces derniers temps ? »

Le bonnet de l'elfe manque de s'envoler alors qu'elle te
conduit toujours plus loin vers la périphérie du complexe
du pôle Nord.

« Les avions n'ont pas pu voler depuis un certain temps,
ce qui signifie que nos réserves commencent à sérieusement
diminuer. Si nous ne recevons pas rapidement de nouvelles
pièces, nous n'aurons pas le temps de fabriquer tous les
cadeaux pour Noël ! »

Elle te fait contourner un bâtiment et te conduit vers
un autre dans lequel tu n'es jamais entré.

« Bien sûr, nous n'avons pas toujours utilisé des avions. »

Tu manques de trébucher sur une longue pièce métallique
alors qu'elle ouvre lentement une porte rouillée sur le
côté du bâtiment.

Il faut quelques instants à tes yeux pour s'habituer à
l'obscurité. Au début, tu ne distingues que de la poussière
et des toiles d'araignée.

« Cela nous amène à notre plan de secours. »

Tu parviens finalement à distinguer la grande machine
située au milieu de la pièce : c'est un gigantesque
train de Noël !

Les elfes s'affairent à nettoyer, organiser, charger et
préparer le train pour un départ immédiat.

L'elfe te guide prudemment à travers cette agitation.

« Il existe un ancien réseau ferroviaire qui dessert
suffisamment d'installations importantes dans les environs
pour nous permettre de récupérer ce dont nous avons besoin,
si tu es rapide. »

De toute évidence, les elfes ont déjà décidé que tu
participerais à cette mission.

Pour sauver Noël, les elfes ont besoin que tu reviennes
avec les fournitures nécessaires au plus tard le 12 décembre.

Collecte des étoiles en résolvant des énigmes.
Deux énigmes seront disponibles chaque jour ; la seconde
sera débloquée lorsque tu auras terminé la première.
Chaque énigme rapporte une étoile. Bonne chance !

Il ne reste que six types d'objets que les elfes doivent
trouver et charger dans le train avant son départ.

Toutes les caisses, citernes, boîtes et bacs portent
le numéro d'identification du type d'objet qu'ils
contiennent.

Les elfes ont même retrouvé une liste des identifiants
de chaque contenant, correspondant à tes données d'entrée,
afin que tu puisses t'y référer.

Malheureusement, bien qu'un système rigoureux de gestion
des stocks ait manifestement existé autrefois, les
registres semblent avoir été perdus.

Personne ne se souvient donc de la signification réelle
de chaque identifiant.

Tu t'approches d'un groupe d'elfes à la recherche de
mécanismes, de gadgets et d'appareils.

Ils n'ont pas eu de chance en fouillant parmi les centaines
de caisses, mais l'un des elfes semble se souvenir qu'ils
possédaient autrefois beaucoup d'appareils, de gadgets
et de mécanismes.

Il existe peut-être une méthode plus rapide pour trouver
ce qu'ils recherchent : identifier les trois identifiants
les plus fréquents dans la liste.

Par exemple :

```text
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
```

Dans cette liste, les trois identifiants les plus fréquents
sont 76, 57 et 43.

Il s'agit certainement des identifiants des gadgets,
des mécanismes et des appareils !

Le produit de ces trois identifiants donne 186276.

**Analyse ta liste d'identifiants. Quel résultat obtiens-tu
en multipliant les trois identifiants qui apparaissent
le plus souvent ?**

### Partie 2

Cela a parfaitement fonctionné !

Les elfes trouvent rapidement tous les mécanismes,
appareils et gadgets dont ils ont besoin.

Pendant qu'ils sont chargés dans le train, tu pars aider
les elfes à rechercher les trois types d'objets restants :
les bidules, les machins et les vis.

L'une des elfes se souvient vaguement que son grand-père
se plaignait de devoir traverser tout le hangar chaque
fois qu'il avait besoin d'un machin, d'un bidule ou d'une
vis, car il existait toujours très peu de contenants
pour chacun de ces objets.

Cette fois, tu dois identifier les trois identifiants
les moins fréquents dans la liste.

Dans l'exemple précédent, les trois identifiants les
moins fréquents sont 45, 78 et 55.

Le produit de ces identifiants donne 193050.

**Analyse de nouveau ta liste d'identifiants.
Quel résultat obtiens-tu en multipliant les trois
identifiants qui apparaissent le moins souvent ?**

## 2. Analyse des données

### Format

Chaque ligne contient un identifiant numérique représentant
un type d'objet.

Un même identifiant peut apparaître plusieurs fois.

Le problème consiste à compter les occurrences de chaque
identifiant, puis à sélectionner trois identifiants selon
leur fréquence.

Attention : le résultat correspond au produit des
identifiants, et non au produit de leurs occurrences.

### Exemple officiel

| Identifiant | Occurrences |
|---:|---:|
| 57 | 6 |
| 43 | 5 |
| 76 | 4 |
| 78 | 3 |
| 45 | 2 |
| 55 | 1 |

Nombre total d'identifiants : 21.

Nombre d'identifiants distincts : 6.

Partie 1 :

```text
57 × 43 × 76 = 186276
```

Partie 2 :

```text
55 × 45 × 78 = 193050
```

### Données personnelles

Le fichier personnel contient 2024 lignes.

La solution utilise des identifiants de type u64 et des
compteurs de type usize.

Le tableau optimisé couvre les identifiants de 0 à 999.

Cette limite constitue un choix d'optimisation et non
une contrainte imposée par l'énoncé.

Les identifiants plus grands sont traités avec une HashMap.

## 3. Partie 1

### Objectif

Identifier les trois identifiants les plus fréquents,
puis calculer leur produit.

### Démarche initiale

1. Lire les identifiants.
2. Compter leurs occurrences avec une HashMap.
3. Transformer les occurrences en vecteur.
4. Trier les identifiants par fréquence décroissante.
5. Sélectionner les trois premiers.
6. Calculer leur produit.

### Démarche finale

1. Compter les occurrences dans un tableau fixe.
2. Utiliser une HashMap si un identifiant dépasse 999.
3. Parcourir les fréquences.
4. Conserver uniquement les quatre meilleurs candidats.
5. Vérifier l'absence d'égalité entre les rangs 3 et 4.
6. Multiplier les trois identifiants retenus.

Le quatrième candidat sert uniquement à détecter une
éventuelle ambiguïté dans le classement.

### Pseudo-code

```text
frequencies = compter les occurrences

best = tableau de quatre candidats

pour chaque identifiant présent :
    insérer le candidat dans best
    selon sa fréquence décroissante

vérifier que trois candidats existent

vérifier que les rangs 3 et 4 ne sont pas à égalité

si un identifiant sélectionné vaut zéro :
    retourner zéro

retourner le produit vérifié des trois premiers IDs
```

### Implémentation

La fonction part1 utilise FrequencyOrder::MostCommon
et appelle multiply_ranked_ids_v4.

Voir [solution.rs](solution.rs).

### Résultats

| Données | Résultat |
|---|---:|
| Exemple officiel | 186276 |
| Données personnelles | 33712536 ⭐ |

## 4. Partie 2

### Objectif

Identifier les trois identifiants les moins fréquents,
puis calculer leur produit.

### Démarche

La deuxième partie utilise le même algorithme que la
première, mais sélectionne les candidats par fréquence
croissante.

Les identifiants absents des données ne doivent jamais
être sélectionnés, même si leur compteur vaut zéro.

La logique commune est mutualisée dans les fonctions
multiply_ranked_ids_v4 et select_ranked_ids.

Le critère de sélection est défini par l'énumération
FrequencyOrder.

### Pseudo-code

```text
frequencies = compter les occurrences

best = tableau de quatre candidats

pour chaque identifiant présent :
    ignorer les compteurs égaux à zéro

    insérer le candidat dans best
    selon sa fréquence croissante

vérifier que trois candidats existent

vérifier que les rangs 3 et 4 ne sont pas à égalité

si un identifiant sélectionné vaut zéro :
    retourner zéro

retourner le produit vérifié des trois premiers IDs
```

### Implémentation

La fonction part2 utilise FrequencyOrder::LeastCommon
et appelle multiply_ranked_ids_v4.

Voir [solution.rs](solution.rs).

### Résultats

| Données | Résultat |
|---|---:|
| Exemple officiel | 193050 |
| Données personnelles | 39373224 ⭐ |

## 5. Évolution des implémentations

### V1 — HashMap et tri complet

Première solution fonctionnelle, développée pour la
partie 1.

Les occurrences sont stockées dans une HashMap, puis
converties en vecteur afin d'être triées.

Cette version est conservée dans l'historique Git.

### V2 — Mutualisation

La logique de comptage, de tri et de multiplication est
partagée entre les deux parties.

Une énumération définit le sens du classement :

- MostCommon : fréquences décroissantes.
- LeastCommon : fréquences croissantes.

Cette version est conservée pour les tests comparatifs.

### V3 — Sélection directe

Le tri complet est remplacé par un tableau fixe contenant
les quatre meilleurs candidats.

Chaque candidat est comparé aux candidats déjà retenus.

Cette approche évite de créer un vecteur de classement
et de trier l'ensemble des identifiants.

La HashMap reste utilisée pour compter les occurrences.

### V4 — Tableau de fréquences

Les occurrences sont stockées dans un tableau fixe
de 1000 compteurs.

La valeur de chaque identifiant est directement utilisée
comme indice.

Le classement est effectué avec la même fonction de
sélection que la V3.

Si un identifiant est supérieur ou égal à 1000,
l'algorithme revient automatiquement à la V3 et
recommence le comptage avec une HashMap.

Cette version est retenue comme solution finale.

### Comparaison

| Version | Comptage | Classement | Statut |
|---|---|---|---|
| V1 | HashMap | Tri complet | Historique |
| V2 | HashMap | Tri mutualisé | Tests |
| V3 | HashMap | Sélection directe | Repli |
| V4 | Tableau fixe | Sélection directe | Finale |

### Architecture finale

```text
Données d'entrée
       |
       v
Comptage dans un tableau
       |
       v
Identifiant >= 1000 ?
       |
       +-- Oui --> Comptage HashMap
       |
       v
Sélection des quatre meilleurs candidats
       |
       v
Vérification du classement
       |
       v
Multiplication vérifiée
       |
       v
Résultat
```

## 6. Complexité algorithmique

### Définitions

- n : nombre total d'identifiants.
- k : nombre d'identifiants distincts.
- R : capacité du tableau de fréquences.

### Comparaison

| Version | Temps moyen | Mémoire auxiliaire |
|---|---|---|
| V1 | O(n + k log k) | O(k) |
| V2 | O(n + k log k) | O(k) |
| V3 | O(n + k) | O(k) |
| V4 — Tableau | O(n + R) | O(R) |
| V4 — Repli | O(n + k + R) | O(k + R) |

La V3 utilise un tableau de quatre candidats.

La mémoire auxiliaire du classement est donc constante,
contrairement au vecteur utilisé dans la V2.

Pour la V4, R est une constante égale à 1000.

Lorsque tous les identifiants appartiennent à cette plage,
la complexité peut être simplifiée :

- Temps : O(n).
- Mémoire auxiliaire : O(1).

En cas de repli vers la HashMap, la complexité moyenne
redevient O(n + k), puisque R est constant.

### Mémoire

Sur une architecture 64 bits, un compteur usize occupe
8 octets.

Le tableau de fréquences occupe donc :

```text
1000 × 8 = 8000 octets
```

Soit environ 7,81 Kio.

Cette valeur concerne uniquement le tableau de fréquences,
et non la mémoire totale du programme.

La consommation mémoire réelle des différentes versions
n'a pas été mesurée.

## 7. Performances

### 7.1 — Benchmarks historiques

Ces mesures ont été réalisées séparément avec le
benchmark standard de la CLI.

100 exécutions par partie.

| Version | Partie | Minimum | Moyenne | Médiane | Maximum |
|---|---|---:|---:|---:|---:|
| V1 | P1 | 63,152 µs | 64,902 µs | 64,386 µs | 91,599 µs |
| V1 | P2 | — | — | — | — |
| V2 | P1 | 63,160 µs | 64,865 µs | 64,014 µs | 91,817 µs |
| V2 | P2 | 62,894 µs | 64,263 µs | 63,804 µs | 89,753 µs |
| V3 | P1 | 62,503 µs | 66,165 µs | 63,848 µs | 92,406 µs |
| V3 | P2 | 62,280 µs | 64,097 µs | 63,531 µs | 84,494 µs |
| V4 | P1 | 30,148 µs | 33,040 µs | 32,701 µs | 60,605 µs |
| V4 | P2 | 32,374 µs | 55,236 µs | 61,784 µs | 84,475 µs |

Les benchmarks historiques ne constituent pas une
comparaison parfaitement homogène.

Les conditions d'exécution peuvent varier entre les
différentes campagnes.

### 7.2 — Méthodologie comparative finale

Date : 1er décembre 2026.

Environnement :

- Ubuntu.
- Docker Compose.
- Rust 1.100.1.
- Compilation Release.
- Données personnelles de 2024 lignes.

Protocole :

- Trois versions comparées dans un même processus.
- Deux parties.
- Trois campagnes indépendantes.
- 100 préchauffages par version et par partie.
- 1000 mesures par version et par partie.
- Alternance de l'ordre des algorithmes.
- Utilisation de std::hint::black_box.
- Vérification de chaque résultat.

Total :

- 1800 préchauffages.
- 18000 mesures chronométrées.

Le temps de lecture du fichier et le temps de compilation
ne sont pas inclus.

Le traitement des données et la construction du résultat
sont inclus dans les mesures.

La valeur de référence retenue correspond à la médiane
des trois médianes de chaque version et de chaque partie.

### 7.3 — Résultats définitifs : partie 1

| Version | Campagne 1 | Campagne 2 | Campagne 3 | Référence |
|---|---:|---:|---:|---:|
| V2 | 75,575 µs | 79,761 µs | 80,082 µs | 79,761 µs |
| V3 | 68,467 µs | 72,360 µs | 72,731 µs | 72,360 µs |
| V4 | 30,124 µs | 31,940 µs | 31,973 µs | 31,940 µs |

### 7.4 — Résultats définitifs : partie 2

| Version | Campagne 1 | Campagne 2 | Campagne 3 | Référence |
|---|---:|---:|---:|---:|
| V2 | 72,387 µs | 79,436 µs | 78,732 µs | 78,732 µs |
| V3 | 65,679 µs | 72,123 µs | 71,562 µs | 71,562 µs |
| V4 | 29,154 µs | 31,847 µs | 31,591 µs | 31,591 µs |

### 7.5 — Gains de performances

| Optimisation | Partie 1 | Partie 2 |
|---|---:|---:|
| V2 vers V3 | 9,28 % | 9,11 % |
| V3 vers V4 | 55,86 % | 55,85 % |
| V2 vers V4 | 59,96 % | 59,88 % |
| Accélération V2 vers V4 | x2,50 | x2,49 |

### 7.6 — Visualisation

```text
PARTIE 1

V2  █████████████████████████  79,761 µs
V3  ███████████████████████    72,360 µs
V4  ██████████                 31,940 µs

PARTIE 2

V2  █████████████████████████  78,732 µs
V3  ███████████████████████    71,562 µs
V4  ██████████                 31,591 µs
```

### 7.7 — Analyse

La suppression du tri complet apporte une amélioration
d'environ 9 %.

Le remplacement de la HashMap par un tableau fixe
apporte le gain le plus important sur ces données.

La solution finale réduit le temps de résolution
d'environ 60 % par rapport à la V2.

Les résultats restent propres à cet environnement,
à ces données et à cette méthodologie de mesure.

## 8. Robustesse et gestion des erreurs

La solution prend en charge les situations suivantes :

| Situation | Comportement |
|---|---|
| Ligne vide | Ignorée |
| Identifiant invalide | Erreur explicite |
| Moins de trois IDs distincts | Erreur explicite |
| Égalité entre les rangs 3 et 4 | Erreur explicite |
| Identifiant absent | Exclu du classement |
| Identifiant égal à zéro | Accepté |
| Identifiant supérieur à 999 | Repli vers la HashMap |
| Dépassement numérique | Erreur explicite |
| Produit contenant zéro | Résultat nul |

### Gestion du zéro

Un produit contenant zéro est mathématiquement nul.

La présence d'un zéro parmi les trois identifiants
sélectionnés est vérifiée avant les multiplications.

Cela évite de signaler un dépassement numérique
intermédiaire alors que le résultat final vaut zéro.

### Gestion des dépassements

La multiplication utilise checked_mul afin de détecter
les dépassements de la capacité du type u64.

Aucune multiplication non vérifiée n'est utilisée
pour construire le résultat final.

## 9. Tests unitaires

Voir [tests.rs](tests.rs).

| Catégorie | Nombre |
|---|---:|
| Tests initiaux de la partie 1 | 9 |
| Tests de la partie 2 | 8 |
| Comparaison V2 et V3 | 3 |
| Validation V4 | 8 |
| Robustesse numérique | 3 |
| Total des tests du jour 01 | 31 |
| Benchmark comparatif facultatif | 1 |
| Tests de l'infrastructure | 22 |
| Total des tests fonctionnels | 53 |

Bilan final :

```text
53 passed
0 failed
1 ignored
```

Le test ignoré correspond au benchmark comparatif.

Il est exécuté explicitement en mode Release.

Les trois campagnes finales ont réussi.

Le formatage Rustfmt est conforme et Clippy ne signale
aucun avertissement.

## 10. Notions Rust découvertes

### Types et structures de données

| Notion | Utilisation |
|---|---|
| u64 | Stockage des identifiants |
| usize | Compteurs et indices |
| HashMap | Comptage générique |
| Vec | Classement initial et mesures |
| Tuples | Association identifiant et fréquence |
| Tableaux fixes | Comptage et sélection |
| Option | Présence ou absence d'un candidat |
| Result | Gestion des erreurs |
| enum | Choix du classement |

### Gestion de la mémoire

| Notion | Utilisation |
|---|---|
| Ownership | Gestion de la propriété des données |
| Borrowing | Lecture des données sans transfert |
| Références mutables | Modification des compteurs |
| Déréférencement | Accès à la valeur référencée |
| Allocation dynamique | HashMap et Vec |
| Mémoire fixe | Tableau de fréquences |

### Fonctions et itérateurs

| Notion | Utilisation |
|---|---|
| entry | Accès à une entrée de HashMap |
| or_insert | Initialisation d'un compteur |
| into_iter | Parcours avec consommation |
| iter | Parcours par référence |
| collect | Construction d'une collection |
| enumerate | Association indice et valeur |
| map | Transformation des éléments |
| flatten | Extraction des candidats présents |
| take | Limitation aux premiers éléments |
| rev | Parcours inversé |
| any | Recherche d'un identifiant nul |
| try_fold | Accumulation avec gestion d'erreur |
| checked_mul | Multiplication vérifiée |
| Closures | Comparaisons et transformations |

### Abstraction et contrôle

| Notion | Utilisation |
|---|---|
| const | Taille du tableau de fréquences |
| as | Conversion de types |
| match | Sélection du sens du classement |
| Pattern matching | Manipulation des valeurs Option |
| Let chains | Conditions combinées |
| IntoIterator | Sélection générique |
| Généricité | Mutualisation entre les structures |
| Monomorphisation | Spécialisation à la compilation |
| Évaluation paresseuse | Parcours sans vecteur intermédiaire |
| Pointeurs de fonctions | Comparaison des algorithmes |

### Tests et performances

| Notion | Utilisation |
|---|---|
| #[test] | Déclaration d'un test |
| #[cfg(test)] | Compilation conditionnelle |
| #[ignore] | Benchmark facultatif |
| include_str! | Chargement des données de test |
| assert_eq! | Vérification des résultats |
| Instant | Chronométrage |
| Duration | Représentation d'une durée |
| black_box | Limitation de certaines optimisations |
| std::array::from_fn | Initialisation des mesures |

## 11. Commandes utiles

Depuis le dossier AOC2026.

### Exécuter les deux parties

```bash
./aoc -d 1
```

### Exécuter les exemples

```bash
./aoc -d 1 -e
```

### Exécuter une seule partie

```bash
./aoc -d 1 -p 1
./aoc -d 1 -p 2
```

### Benchmark standard

```bash
./aoc -d 1 -b
```

### Benchmark comparatif

```bash
docker compose run --rm aoc cargo test \
    --release \
    benchmark_day01_versions \
    -- --ignored --nocapture
```

### Trois campagnes comparatives

```bash
for run in 1 2 3; do
    echo "BENCHMARK - EXECUTION $run"

    docker compose run --rm aoc cargo test \
        --release \
        benchmark_day01_versions \
        -- --ignored --nocapture || break
done
```

### Vérification du code

```bash
docker compose run --rm aoc cargo fmt --check
docker compose run --rm test
docker compose run --rm aoc cargo clippy --all-targets -- -D warnings
```

## 12. Conclusion et bilan

Le jour 01 a permis de découvrir les principales
structures de données de Rust, la gestion des erreurs,
les itérateurs et les fonctions génériques.

Quatre versions ont été étudiées, depuis une solution
simple utilisant une HashMap et un tri complet jusqu'à
une solution hybride optimisée.

La V4 est retenue pour les deux parties.

Elle combine :

- Un tableau de fréquences.
- Une sélection directe des candidats.
- Un repli générique vers la HashMap.
- Une gestion explicite des erreurs.
- Une multiplication vérifiée.
- Une absence de dépendances externes.

Les performances ont été améliorées d'environ 60 %
par rapport à la V2.

Aucune optimisation supplémentaire n'est nécessaire
pour les objectifs actuels du projet.

Une mesure réelle de la consommation mémoire pourrait
constituer une piste d'étude ultérieure, mais elle
n'est pas nécessaire pour clôturer cette journée.

### Bilan final

| Indicateur | Résultat |
|---|---|
| Partie 1 | ⭐ Validée |
| Partie 2 | ⭐ Validée |
| Solution finale | V4 |
| Complexité avec tableau | O(n) |
| Mémoire auxiliaire avec tableau | O(1) |
| Temps médian P1 | 31,940 µs |
| Temps médian P2 | 31,591 µs |
| Tests fonctionnels du projet | 53/53 |
| Benchmark comparatif | Validé |
| Clippy | 0 avertissement |
| Documentation | Terminée |

`████████████████████` **100 %**

