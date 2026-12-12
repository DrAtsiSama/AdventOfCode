# Day 12 - Unfathomable Workshop

## Statut

- Partie 1 : validee sur Advent of Code.
- Partie 2 : validee sur Advent of Code.
- Version actuelle : V5 pour la partie 1.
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


---

## Comparatif final V1 a V5

### Versions implementees

| Version | Strategie |
|---|---|
| V1 | Graphes generiques et compression recursive |
| V2 | Matrices de distances entre quatre portes |
| V3 | Materialisation des poids dans des graphes indexes |
| V4 | Precompilation et reutilisation des reseaux |
| V5 | Reutilisation et certification des arbres de plus courts chemins |

### V2 - Matrices de distances

Chaque salle est representee par une matrice de distances
entre ses quatre portes.

Les six distances utiles correspondent aux connexions
NE, NS, NW, ES, EW et SW.

Les modeles sont indexes numeriquement.

Les reseaux sont reconstruits a chaque niveau, puis les
distances sont calculees avec Dijkstra.

La representation est utilisee uniquement lorsque les
conditions de centrage des portes utiles sont satisfaites.

### V3 - Materialisation des poids

Les poids des connexions sont calcules avant Dijkstra.

Les connexions impossibles sont exclues des listes
d'adjacence ponderees.

Cette strategie augmente cependant le cout des allocations
et des reconstructions.

Sur les donnees personnelles, elle est moins performante
que les autres versions.

### V4 - Precompilation des reseaux

Les reseaux de transition sont construits une seule fois
pour chaque type de salle.

Les poids sont actualises a partir des matrices du
niveau precedent.

Une signature de connectivite permet de ne pas repeter
la verification du centrage lorsque les connexions
accessibles restent identiques.

Cette version apporte le principal gain algorithmique
du comparatif.

### V5 - Certification des plus courts chemins

La V5 reutilise les arbres de predecesseurs obtenus
lors des executions precedentes de Dijkstra.

Pour chaque nouvelle matrice de poids :

1. Recalculer les distances le long de l'arbre memorise.
2. Verifier que les connexions utilisees restent accessibles.
3. Verifier les inegalites de Bellman.
4. Reutiliser les distances si le certificat est valide.
5. Sinon, reconstruire le certificat avec Dijkstra.

Cette methode ne suppose pas que le plus court chemin
reste systematiquement identique.

Elle verifie son optimalite avec les poids courants.

La V5 ne constitue pas une recurrence matricielle pure :
elle conserve un parcours des reseaux pour la certification.

### Mecanisme de repli

Les versions V2 a V5 utilisent la V1 generique lorsque
les conditions necessaires a la representation optimisee
ne sont pas satisfaites.

La V1 reste donc disponible dans le code de production.

### Complexite des versions optimisees

Notations :

- L : taille de l'entree.
- R : nombre de types de salles.
- B : largeur d'un modele elementaire.
- D : nombre d'assemblages recursifs.
- V : nombre de sommets par reseau, soit 4 x B².
- E : nombre d'aretes par reseau, en O(B²).

La construction des matrices initiales utilise les graphes
ordinaires et leur compression.

Pour les reseaux recursifs :

| Version | Temps | Memoire auxiliaire |
|---|---|---|
| V2 | O(D x R x B² log B) | O(R + B²) |
| V3 | O(D x R x B² log B) | O(R + B²) |
| V4 | O(D x R x B² log B) | O(R x B²) |
| V5, certificats valides | O(D x R x B²) | O(R x B²) |
| V5, pire cas | O(D x R x B² log B) | O(R x B²) |

Ces estimations concernent la phase recursive et excluent
la lecture, les modeles stockes et la preparation initiale
des graphes ordinaires.

Les modeles stockes occupent O(L) en memoire.

En cas de repli, la complexite de la V1 s'applique.

### Benchmark comparatif general

Protocole :

- Compilation Rust en mode release.
- Donnees personnelles.
- Lecture du fichier exclue.
- Analyse des donnees incluse.
- Conversion finale en chaine de caracteres exclue.
- Utilisation de black_box.
- Verification des resultats hors chronometrage.
- Trois campagnes.
- Cinq echauffements par version et campagne.
- Cent mesures par version et campagne.
- Rotation de l'ordre des versions entre les campagnes.
- Mediane des medianes comme indicateur principal.

| Version | Campagne 1 (us) | Campagne 2 (us) | Campagne 3 (us) |
|---|---:|---:|---:|
| V1 | 46561,285 | 56944,109 | 56069,626 |
| V2 | 44787,930 | 45353,125 | 53438,654 |
| V3 | 64144,541 | 64760,951 | 77299,602 |
| V4 | 24754,095 | 24640,274 | 29072,673 |
| V5 | 21194,511 | 25143,540 | 24575,711 |

### Medianes consolidees

| Version | Mediane (us) | Gain / V1 | Acceleration |
|---|---:|---:|---:|
| V1 | 56069,626 | 0,00 % | x1,00 |
| V2 | 45353,125 | 19,11 % | x1,24 |
| V3 | 64760,951 | -15,50 % | x0,87 |
| V4 | 24754,095 | 55,85 % | x2,27 |
| V5 | 24575,711 | 56,17 % | x2,28 |

L'ecart initial entre V4 et V5 etant inferieur a 1 %,
un benchmark complementaire a ete realise.

### Duel final V4 contre V5

Le protocole alterne l'ordre des deux versions a chaque
iteration afin de limiter les variations de charge.

| Version | Campagne 1 (us) | Campagne 2 (us) | Campagne 3 (us) |
|---|---:|---:|---:|
| V4 | 25314,699 | 25601,611 | 25935,570 |
| V5 | 20091,611 | 20409,561 | 20627,216 |

| Version | Mediane (us) | Victoires |
|---|---:|---:|
| V4 | 25601,611 | 0/3 |
| V5 | 20409,561 | 3/3 |

- Ecart absolu : 5192,050 us.
- Gain relatif de V5 : 20,280 %.
- Version retenue : V5.

### Bilan des mesures

| Indicateur | Comparatif | Duel | Total |
|---|---:|---:|---:|
| Campagnes | 3 | 3 | 6 |
| Mesures | 1500 | 600 | 2100 |
| Echauffements | 75 | 30 | 105 |
| Reponses incorrectes | 0 | 0 | 0 |

Les deux protocoles sont conserves separement.

Le tableau general du projet utilise la mediane V5
du comparatif des cinq versions : 24,575711 ms.

Le duel final confirme la selection de V5 avec
une mediane de 20,409561 ms.

### Validation fonctionnelle finale

| Groupe | Tests |
|---|---:|
| V1 et interfaces publiques | 39 |
| Comparaisons V2 a V5 | 72 |
| Cas particuliers et replis | 6 |
| Total fonctionnel jour 12 | 117 |
| Benchmarks ignores | 2 |
| Total jour 12 | 119 |

### Bilan final

- Partie 1 : V5.
- Partie 2 : conclusion narrative.
- Resultat personnel : 1014643972861384.
- Gain comparatif V5 / V1 : 56,17 %.
- Acceleration comparative : x2,28.
- Evaluation : Tres bon.
- Etoiles obtenues : 2/2.
- Edition Advent of Code 2026 : 24/24.

L'objectif previsionnel de passer sous une milliseconde
n'a pas ete atteint.

Les cinq versions sont conservees pour permettre la
reproduction des tests et des benchmarks.

## Benchmark CLI de la version finale

La V5 est activee dans l'interface publique de la partie 1.

| Indicateur | Valeur |
|---|---:|
| Executions | 100 |
| Minimum | 17,418 ms |
| Maximum | 24,869 ms |
| Moyenne | 18,545 ms |
| Mediane | 17,781 ms |

Ce benchmark standard inclut la conversion finale du resultat
en chaine de caracteres, contrairement aux benchmarks comparatifs.

Les mesures restent distinctes :

- Comparatif V1 a V5 : 24,575711 ms.
- Duel final V4/V5 : 20,409561 ms.
- Benchmark CLI final : 17,781 ms.

Validation finale du projet apres activation de la V5 :

- 1645 tests fonctionnels reussis.
- 0 echec.
- 18 tests ignores.
- 1663 tests enregistres.
