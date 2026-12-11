# Jour 11 - Sprawling Warehouse

## Informations générales

- Calendrier : Advent of Code 2026.
- Langage : Rust.
- Énoncé : https://adventofcode.com/2026/day/11
- Partie 1 : validée.
- Partie 2 : validée.
- Étoiles obtenues : 2/2.
- Version actuelle : V3 (P1) / V5 (P2).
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

---

## Optimisations finales V2 à V5

### Partie 1

#### V2 - Parsing et execution fusionnes

Suppression du vecteur intermediaire d'instructions.

Chaque ligne est analysee puis executee immediatement.

#### V3 - Parsing par tokens

Utilisation de split_ascii_whitespace pour identifier
les operations, les operandes et les conditions.

Aucune allocation de vecteur d'instructions.

Cette version est retenue pour la partie 1.

#### V4 - Interpreteur specialise

Analyse directe des expressions et conditions selon
la structure du format officiel.

#### V5 - Parsing numerique par octets

Remplacement du parsing numerique standard par
une accumulation negative avec verification des
depassements arithmetiques.

Cette approche permet notamment de representer
correctement i128::MIN.

Le benchmark montre cependant que le parsing standard
par tokens de la V3 est plus performant.

### Partie 2

#### V2 - Reutilisation des buffers

Deux vecteurs sont conserves entre les iterations.

Le tri general reste necessaire.

Les mesures montrent une regression de performance
par rapport a la V1.

#### V3 - Construction ordonnee sans tri

Pour une condition acc < Y :

- La branche executee contient uniquement des valeurs < Y.
- La branche ignoree contient uniquement des valeurs >= Y.

Pour une condition acc > Y :

- La branche ignoree contient uniquement des valeurs <= Y.
- La branche executee contient uniquement des valeurs > Y.

Les deux branches peuvent donc etre concatenees dans
leur ordre naturel.

Une addition inverse conserve l'ordre des intervalles.

Une reflexion inverse renverse cet ordre.

Le parcours adapte permet de supprimer le tri general.

Les intervalles adjacents sont fusionnes pendant
leur construction.

#### V4 - Transformations inconditionnelles en place

Les instructions inconditionnelles sont bijectives.

Elles conservent la separation entre les intervalles.

Leurs transformations peuvent donc etre effectuees
directement dans le vecteur courant.

Une reflexion est suivie d'un renversement du vecteur.

Les allocations et les fusions inutiles sont evitees.

#### V5 - Intervalles compacts

Utilisation de bornes i64 lorsque les calculs peuvent
etre effectues sans risque de depassement.

La borne conservative est :

B = |cible| + somme(|operandes|).

Chaque operation inverse augmente au maximum la valeur
absolue d'une borne de la valeur absolue de son operande.

Les seuils conditionnels sont verifies separement.

Si les conditions de securite ne sont pas satisfaites,
le solveur utilise automatiquement les bornes i128.

Cette version est retenue pour la partie 2.

| Representation | Taille par intervalle |
|---|---:|
| i128 | 32 octets |
| i64 | 16 octets |

Pour les 78956 intervalles finaux :

- i128 : environ 2,41 Mio.
- i64 : environ 1,20 Mio.

Ces valeurs excluent les buffers auxiliaires,
leurs capacites supplementaires et les instructions.

## Complexites finales

Notations :

- L : taille du texte d'entree.
- N : nombre d'instructions.
- K : nombre maximal d'intervalles intermediaires.

| Version | Temps P1 | Memoire P1 | Temps P2 | Memoire P2 |
|---|---|---|---|---|
| V1 | O(L) | O(N) | O(L + N x K log(K+1)) | O(N + K) |
| V2 | O(L) | O(1) | O(L + N x K log(K+1)) | O(N + K) |
| V3 | O(L) | O(1) | O(L + N x K) | O(N + K) |
| V4 | O(L) | O(1) | O(L + N x K) | O(N + K) |
| V5 | O(L) | O(1) | O(L + N x K) | O(N + K) |

Les complexites memoire P1 excluent le texte d'entree
et concernent les programmes valides.

La V5 P2 reduit la taille des intervalles sans
modifier la complexite asymptotique.

Le nombre d'intervalles peut rester exponentiel
dans le pire cas.

## Architecture finale

| Fichier | Responsabilite |
|---|---|
| solution.rs | Interface publique et interpreteur historique |
| reverse.rs | Resolution inverse historique |
| optimized.rs | Versions optimisees P1 |
| reverse_optimized.rs | Versions optimisees P2 |
| tests.rs | Tests fonctionnels P1 |
| reverse_tests.rs | Tests fonctionnels P2 |
| benchmark.rs | Comparaisons et benchmarks V1 a V5 |

## Protocole comparatif

- Trois campagnes.
- Cinq versions par partie.
- Rotation de l'ordre des versions.
- Echauffements P1 : 10 par version et campagne.
- Echauffements P2 : 3 par version et campagne.
- Mesures P1 : 1000 par version et campagne.
- Mesures P2 : 30 par version et campagne.
- Mesures chronometrees : 15450.
- Echauffements : 195.
- Validation de chaque resultat hors chronometrage.
- Utilisation de black_box.
- Parsing inclus.
- Lecture du fichier exclue.
- Conversion finale en String exclue.

La valeur consolidee est la mediane des trois
medianes de campagne.

## Campagnes comparatives

### Partie 1 - Medianes en microsecondes

| Version | Campagne 1 | Campagne 2 | Campagne 3 | Consolidee |
|---|---:|---:|---:|---:|
| V1 | 11,997 | 11,574 | 11,410 | 11,574 |
| V2 | 9,878 | 9,404 | 9,599 | 9,599 |
| V3 | 7,776 | 8,187 | 8,088 | 8,088 |
| V4 | 9,104 | 9,258 | 9,302 | 9,258 |
| V5 | 11,048 | 11,060 | 11,150 | 11,060 |

### Partie 2 - Medianes en microsecondes

| Version | Campagne 1 | Campagne 2 | Campagne 3 | Consolidee |
|---|---:|---:|---:|---:|
| V1 | 10722,852 | 10774,734 | 10725,725 | 10725,725 |
| V2 | 11228,801 | 11280,999 | 11335,682 | 11280,999 |
| V3 | 4165,027 | 4135,935 | 4142,100 | 4142,100 |
| V4 | 2622,072 | 2616,738 | 2603,615 | 2616,738 |
| V5 | 889,245 | 862,942 | 867,041 | 867,041 |

## Resultats consolides

Toutes les valeurs temporelles sont exprimees
en microsecondes.

| Version | P1 | P2 | Total | Gain global |
|---|---:|---:|---:|---:|
| V1 | 11,574 | 10725,725 | 10737,299 | Reference |
| V2 | 9,599 | 11280,999 | 11290,598 | -5,15 % |
| V3 | 8,088 | 4142,100 | 4150,188 | 61,35 % |
| V4 | 9,258 | 2616,738 | 2625,996 | 75,54 % |
| V5 | 11,060 | 867,041 | 878,101 | 91,82 % |
| Hybride V3/V5 | 8,088 | 867,041 | 875,129 | 91,85 % |

Le total correspond a la somme des medianes
consolidees des deux parties.

Il ne constitue pas une mesure directe de leur
execution combinee.

## Selection finale

| Indicateur | Partie 1 | Partie 2 |
|---|---|---|
| Version retenue | V3 | V5 |
| Mediane | 8,088 us | 867,041 us |
| Reduction du temps | 30,12 % | 91,92 % |
| Acceleration | x1,43 | x12,37 |
| Campagnes remportees | 3/3 | 3/3 |
| Niveau | Platine | Diamant |

Temps cumule hybride : 875,129 us.

Acceleration globale : x12,27.

Reduction globale du temps : 91,85 %.

Niveau global : Diamant.

## Validation finale

| Indicateur | Resultat |
|---|---:|
| Versions | 5 |
| Solveurs | 10 |
| Tests fonctionnels historiques | 40 |
| Tests comparatifs supplementaires | 9 |
| Tests fonctionnels jour 11 | 49 |
| Benchmark facultatif jour 11 | 1 |
| Tests fonctionnels globaux | 1528 |
| Tests facultatifs globaux | 16 |
| Total des tests enregistres | 1544 |

Les cinq versions produisent les memes resultats
pour les exemples et les donnees personnelles.

Les tests comparatifs couvrent egalement les
programmes generes, les valeurs signees, les
conditions strictes et le repli vers i128.

La V3 P1 accepte certains espacements supplementaires
par rapport au parseur historique.

Les solveurs restent limites aux representations
numeriques disponibles en Rust.

## Relancer le benchmark comparatif

```bash
docker compose run --rm aoc \
    cargo test --release benchmark_day11_versions \
    -- --ignored --nocapture --test-threads=1
```

## Resultats definitifs

| Donnees | Partie 1 - V3 | Partie 2 - V5 |
|---|---:|---:|
| Exemple | 3545 | 40 |
| Personnelles | 9104620 | 165945186121400 |

Deux etoiles obtenues.

Journee terminee.
