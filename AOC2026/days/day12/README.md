# Day 12 - Unfathomable Workshop

## Statut

- Partie 1 : validee sur Advent of Code.
- Partie 2 : validee sur Advent of Code.
- Version actuelle : V1.
- Etoiles : 2/2.
- Edition Advent of Code 2026 : 24/24 etoiles.

## Resultats

| Partie | Exemple | Donnees personnelles |
|---|---:|---:|
| Partie 1 | 19472200 | 1014643972861384 |
| Partie 2 | Narrative | Livraison des fournitures |

## Analyse des donnees

| Indicateur | Exemple | Personnel |
|---|---:|---:|
| Types de salles | 4 | 36 |
| Dimensions elementaires | 5 x 5 | 19 x 19 |
| Salles ordinaires connexes | 1 | 3 |
| Salles avec portes centrees | 4 | 36 |
| Assemblages recursifs | 9 | 9 |
| Largeur finale | 9765625 | 6131066257801 |
| Nombre theorique de cases | 95367431640625 | 37589973457545958193355601 |

## Strategie V1

La grille finale est trop grande pour etre construite explicitement.

La solution utilise une representation hierarchique sous forme de
graphes ponderes.

Pour chaque type de salle :

1. Construire le graphe de sa representation ordinaire.
2. Identifier les portes exterieures.
3. Supprimer les impasses internes.
4. Supprimer les composantes ne reliant pas deux sommets terminaux.
5. Contracter les chaines internes de degre deux.
6. Renumeroter les sommets restants.

A chaque niveau, les graphes compresses sont assembles en suivant
les modeles recursifs.

Les portes adjacentes ayant des coordonnees compatibles sont reliees
par des aretes de poids un.

La compression est ensuite appliquee de nouveau.

Un algorithme de Dijkstra multisource permet finalement de calculer
la distance minimale entre les bords ouest et est de la salle T.

Les distances et les coordonnees utilisent des entiers u128.

## Organisation

| Fichier | Responsabilite |
|---|---|
| solution.rs | Interface publique |
| parser.rs | Lecture et validation des salles |
| graph.rs | Graphes, compression et Dijkstra |
| recursive.rs | Assemblage hierarchique |
| tests.rs | Tests fonctionnels |
| diagnostic.py | Prototype Python de reference |
| prompt.md | Synthese francaise de l'enonce |

## Resultats intermediaires

| Expansion | Exemple | Personnel |
|---:|---:|---:|
| 0 | 40 | 1294 |
| 1 | 222 | 40770 |
| 2 | 1168 | 1246900 |
| 3 | 6006 | 38099454 |
| 4 | 30520 | 1164316338 |
| 5 | 154062 | 35575001850 |
| 6 | 774688 | 1086935277380 |
| 7 | 3886566 | 33209253830054 |
| 8 | 19472200 | 1014643972861384 |

## Stabilite observee

Sur les donnees personnelles, apres compression, chaque niveau conserve :

- 102 sommets cumules pour les 36 types de salles.
- 84 portes utiles.
- Au maximum 6 sommets par salle.
- 2 sommets pour la salle principale T.

Cette stabilite numerique ne constitue pas encore une preuve de
stabilite topologique.

Elle represente une piste d'optimisation pour les versions suivantes.

## Complexite

Notations :

- L : taille de l'entree.
- R : nombre de types de salles.
- B : largeur d'un modele elementaire.
- D : nombre d'assemblages recursifs.
- K : nombre maximal de sommets et d'aretes conserves par sous-salle.
- M = B² x K : taille maximale d'un graphe avant compression.

La construction et la compression utilisent des collections ordonnees.

Une estimation du cout est :

- Temps : O(L + D x R x M log(M)).
- Memoire : O(L + R x K + M).

Cette estimation suppose une taille bornee des graphes compresses
et un nombre borne d'aretes par sommet avant contraction.

Dans le cas general, K peut augmenter avec la profondeur.

La complexite ne depend pas directement du nombre de cases de la
grille physique finale.

## Tests

- 39 tests fonctionnels valides.
- 18 comparaisons de distances intermediaires avec Python.
- 4 comparaisons independantes avec un BFS physique.
- Tests du parseur.
- Tests de compression et de plus courts chemins.
- Tests des interfaces publiques.
- Test de la conclusion narrative.

Validation globale du projet :

- 1567 tests fonctionnels reussis.
- 0 echec.
- 16 tests ignores.

## Benchmark initial V1

Mesures realisees en mode release avec Docker sur les donnees personnelles.

| Indicateur | Valeur |
|---|---:|
| Executions | 46 |
| Minimum | 42,377 ms |
| Maximum | 48,340 ms |
| Moyenne | 43,555 ms |
| Mediane | 43,331 ms |

Evaluation selon les seuils du projet : Tres bon.

Prototype Python : 533,125 ms, affichage des diagnostics inclus.

La comparaison Python/Rust est indicative, les protocoles etant differents.

## Optimisations envisagees

- V2 : indexation numerique et representation dense.
- V3 : graphes compacts et reduction des allocations.
- V4 : precompilation des connexions hierarchiques.
- V5 : recurrence arithmetique des poids si la topologie le permet.

La partie 2 etant narrative, elle ne necessite pas cinq versions
algorithmiques distinctes.

## Execution

```bash
./aoc -d 12 -p 1 -e
./aoc -d 12 -p 1
./aoc -d 12 -p 2
./aoc -d 12 -p 1 -b
```

## Validation

```bash
docker compose run --rm aoc cargo fmt --check
docker compose run --rm test
docker compose run --rm aoc cargo clippy --all-targets -- -D warnings
```
