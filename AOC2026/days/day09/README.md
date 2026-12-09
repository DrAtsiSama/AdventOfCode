# Jour 09 - Peaceful Parlor

## Informations générales

| Indicateur | Valeur |
|---|---|
| Jour | 09 |
| Titre original | Peaceful Parlor |
| Titre français | Glacier paisible |
| Langage | Rust |
| Partie 1 | Validée |
| Partie 2 | Validée |
| Étoiles | 2/2 |
| Version initiale | V1 |
| Optimisations | À réaliser |
| Dépendances externes | Aucune |

## Traduction française

### Partie 1

Les Elfes n'ont besoin d'aucune livraison provenant de ce glacier.
Ils souhaitaient simplement s'arrêter pour manger une glace.

Malheureusement, la machine à glace à l'italienne est en panne.
En examinant sa carte électronique, vous découvrez que la plupart
des pistes conductrices sont endommagées.

La carte est représentée par une grille rectangulaire.

Chaque case contient un obstacle, une piste endommagée ou une piste
dont la forme est connue.

| Symbole | Description | Connexions |
|---|---|---|
| `#` | Obstacle | Aucune |
| `.` | Piste endommagée | Inconnues |
| `\|` | Piste verticale | Haut et bas |
| `-` | Piste horizontale | Gauche et droite |
| `F` | Coude | Bas et droite |
| `7` | Coude | Bas et gauche |
| `L` | Coude | Haut et droite |
| `J` | Coude | Haut et gauche |

Chaque piste doit posséder exactement deux connexions.

Les connexions doivent être réciproques : une piste orientée vers
une case voisine doit rencontrer une piste orientée vers elle.

En exploitant les obstacles, les limites de la grille et les pistes
déjà connues, il faut déterminer la forme d'autant de pistes
endommagées que possible.

Chaque forme possède un temps d'impression de base.

| Piste | Temps de base |
|---|---:|
| `\|` | 2 µs |
| `-` | 3 µs |
| `F` | 5 µs |
| `7` | 7 µs |
| `L` | 11 µs |
| `J` | 13 µs |

Pour une piste de coordonnées (x, y), en commençant à zéro :

    facteur = 1 + y + 1000 × x

    temps = coût de base × facteur

Il faut additionner les temps d'impression de toutes les pistes
connues ou déduites.

Les obstacles et les pistes encore indéterminées ne sont pas
comptabilisés.

### Partie 2

Après avoir examiné les composants situés de l'autre côté de la
carte électronique, vous découvrez une nouvelle contrainte.

La machine ne peut fonctionner que si toutes les pistes forment
un unique circuit connecté.

Il faut donc réparer intégralement les pistes endommagées afin
d'obtenir une seule boucle fermée passant par toutes les cases
qui ne sont pas des obstacles.

Le calcul du temps d'impression reste identique à celui de la
partie 1.

## Exemples

### Exemple principal

Grille initiale :

```text
...#..
......
F...F.
L..7..
......
...#..
```

Après propagation locale (partie 1) :

```text
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
```

Après réparation complète (partie 2) :

```text
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ
```

### Résultats

| Données | Partie 1 | Partie 2 |
|---|---:|---:|
| Exemple principal | 290 521 | 662 985 |
| Petit exemple | 50 104 | 50 104 |
| Grand exemple | 1 853 455 | 2 663 193 |
| Données personnelles | 7 948 364 570 | 8 651 487 363 |

Les deux résultats personnels ont été validés sur Advent of Code.

## Données personnelles

| Indicateur | Valeur |
|---|---:|
| Largeur | 140 |
| Hauteur | 140 |
| Cases totales | 19 600 |
| Obstacles | 600 |
| Pistes totales | 19 000 |
| Pistes connues initialement | 5 768 |
| Pistes endommagées initialement | 13 232 |

Les résultats nécessitent un entier de 64 bits non signé (`u64`).

## Solution V1 - Partie 1

### Représentation

La grille est représentée par un `Vec<Vec<u8>>`.

Chaque direction correspond à un bit.

| Direction | Masque |
|---|---:|
| Haut | 1 |
| Droite | 2 |
| Bas | 4 |
| Gauche | 8 |

Chaque forme de piste possède exactement deux bits actifs.

| Piste | Masque |
|---|---:|
| `\|` | 5 |
| `-` | 10 |
| `F` | 6 |
| `7` | 12 |
| `L` | 3 |
| `J` | 9 |

### Algorithme

1. Lire et valider la grille.
2. Parcourir les pistes endommagées.
3. Déterminer les connexions obligatoires et interdites.
4. Tester les six formes possibles.
5. Réparer la piste si une seule forme est compatible.
6. Répéter jusqu'à ce qu'aucune modification ne soit possible.
7. Calculer le temps d'impression.

### Explication

Une piste située dans le coin supérieur gauche ne peut se
connecter ni vers le haut ni vers la gauche.

Les deux seules directions disponibles sont donc le bas et la
droite, ce qui impose une forme F.

Cette nouvelle information peut ensuite contraindre les cases
voisines.

La propagation continue jusqu'à atteindre un point fixe.

La partie 1 ne réalise aucun choix arbitraire entre plusieurs
formes compatibles.

## Solution V1 - Partie 2

### Modélisation

La grille constitue un graphe orthogonal.

Chaque case non obstruée représente un sommet et chaque connexion
possible représente une arête.

Le problème consiste à construire un cycle hamiltonien respectant
les pistes initialement connues.

Chaque connexion possède trois états :

- UNKNOWN : indéterminée ;
- OPEN : obligatoire ;
- CLOSED : interdite.

Les deux extrémités d'une arête sont toujours mises à jour ensemble.

### Propagation locale

Pour chaque sommet :

- Si deux connexions sont obligatoires, les autres sont interdites.
- Si seulement deux connexions restent possibles, elles deviennent
  obligatoires.
- Si plus de deux connexions sont obligatoires, il y a contradiction.
- Si moins de deux connexions restent possibles, il y a contradiction.

### Propagation globale

Une structure Union-Find permet de regrouper les sommets reliés
par des connexions obligatoires.

Une connexion entre deux sommets d'une même composante est
interdite si elle ferme un circuit qui ne contient pas toutes
les pistes de la carte.

Cette règle empêche la formation de boucles isolées.

L'Union-Find utilise la compression des chemins et la fusion
par taille.

Dans la V1, les composantes sont reconstruites lors des parcours
de propagation.

### Recherche de secours

Si la propagation ne suffit pas :

1. Choisir une connexion encore indéterminée.
2. Essayer de l'ouvrir.
3. Propager les nouvelles contraintes.
4. Revenir en arrière en cas de contradiction.
5. Essayer de fermer la connexion.

Le solveur retourne le premier circuit complet compatible.

Il ne réalise pas de vérification générale de l'unicité de la
solution en cas de recours au backtracking.

### Diagnostic personnel

| Indicateur | Valeur |
|---|---:|
| Parcours de propagation | 17 |
| Branches explorées | 0 |
| Retours arrière | 0 |
| Profondeur maximale | 0 |
| Pistes connectées | 19 000 |
| Pistes encore endommagées | 0 |

La propagation suffit intégralement sur les données personnelles.

Aucune hypothèse ni recherche combinatoire n'est nécessaire.

## Complexités algorithmiques - V1

Notations :

- N : nombre total de cases.
- R : nombre de parcours de propagation.
- A : nombre d'arêtes possibles, avec A = O(N).
- alpha(N) : fonction inverse d'Ackermann.
- B : nombre de noeuds explorés pendant la recherche.
- D : profondeur maximale de recherche.

| Indicateur | Partie 1 | Partie 2 sans backtracking |
|---|---|---|
| Parsing | O(N) | O(N) |
| Propagation | O(R × N) | O(R × N × alpha(N)) |
| Calcul du résultat | O(N) | O(N) |
| Temps total | O(R × N) | O(R × N × alpha(N)) |
| Mémoire | O(N) | O(N) |

Dans le pire cas, la partie 1 peut nécessiter O(N) parcours,
soit une complexité temporelle O(N²).

Pour la partie 2, la recherche de secours peut entraîner une
complexité exponentielle.

Avec R_max le nombre maximal de parcours par noeud de recherche,
une borne est O(B × R_max × N × alpha(N)).

La mémoire de recherche est O(N × (D + 1)), car la V1 copie
le circuit avant chaque branchement.

## Architecture

| Fichier | Responsabilité |
|---|---|
| prompt.md | Énoncé anglais et exemples |
| README.md | Traduction, solution et performances |
| input.txt | Données personnelles |
| example.txt | Exemple principal |
| example_small.txt | Petit exemple |
| example_large.txt | Grand exemple |
| solution.rs | Solveurs publics et algorithme P1 |
| circuit.rs | Propagation globale et résolution P2 |
| tests.rs | Tests fonctionnels P1 |
| circuit_tests.rs | Tests fonctionnels P2 et diagnostic |

## Tests fonctionnels - V1

| Catégorie | Nombre |
|---|---:|
| Partie 1 | 50 |
| Partie 2 | 51 |
| Total jour 09 | 101 |
| Tests fonctionnels globaux | 1200 |
| Tests facultatifs globaux | 9 |

Les tests couvrent notamment :

- Le parsing et la validation des grilles.
- Les masques de directions.
- Les contraintes de voisinage.
- Les contradictions locales.
- La propagation jusqu'au point fixe.
- Les coûts d'impression.
- Les opérations Union-Find.
- Les circuits incomplets et disjoints.
- Les trois exemples officiels.
- Les deux résultats personnels.
- La résolution personnelle sans backtracking.

## Benchmarks initiaux - V1

Trois campagnes de 100 exécutions par partie.

Les temps sont exprimés en millisecondes.

### Partie 1

| Campagne | Minimum | Maximum | Moyenne | Médiane |
|---|---:|---:|---:|---:|
| C1 | 1,693 | 2,066 | 1,952 | 1,971 |
| C2 | 1,592 | 2,423 | 1,756 | 1,732 |
| C3 | 2,136 | 3,286 | 2,510 | 2,474 |

### Partie 2

| Campagne | Minimum | Maximum | Moyenne | Médiane |
|---|---:|---:|---:|---:|
| C1 | 6,511 | 10,152 | 7,349 | 7,175 |
| C2 | 8,160 | 12,620 | 8,715 | 8,535 |
| C3 | 7,688 | 13,543 | 8,685 | 8,370 |

### Consolidation

La référence retenue est la médiane des trois médianes.

| Indicateur | Temps |
|---|---:|
| Partie 1 | 1,971 ms |
| Partie 2 | 8,370 ms |
| Total indicatif | 10,341 ms |

Ces mesures constituent une référence historique.

La sélection finale des versions reposera sur des benchmarks
comparatifs réalisés dans un protocole commun.

## Programme initial d'optimisation

| Version | Partie 1 | Partie 2 |
|---|---|---|
| V1 | Parcours successifs | Union-Find reconstruit |
| V2 | Grille contiguë | États de connexion compacts |
| V3 | File de propagation | Union-Find incrémental |
| V4 | Déduction directe | Gestion des extrémités |
| V5 | Coûts constants réduits | Propagation compacte |

Les objectifs algorithmiques des versions futures restent
à confirmer par leur implémentation et leur validation.

## Exécution

```bash
./aoc -d 9 -e
./aoc -d 9
./aoc -d 9 -p 1 -b
./aoc -d 9 -p 2 -b
```

### Tests

```bash
docker compose run --rm aoc cargo test day09::
docker compose run --rm test
```

### Diagnostic personnel

```bash
docker compose run --rm aoc \
    cargo test --release diagnostic_personal_circuit \
    -- --ignored --nocapture --test-threads=1
```

### Qualité du code

```bash
docker compose run --rm aoc cargo fmt --check

docker compose run --rm aoc \
    cargo clippy --all-targets -- -D warnings
```
