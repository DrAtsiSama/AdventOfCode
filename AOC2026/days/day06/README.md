# Jour 06 — Obscured Airfield

> L'aérodrome obscurci

## Informations

| Indicateur | Valeur |
|---|---|
| Langage | Rust |
| Partie 1 | ⭐ Validée |
| Partie 2 | ⭐ Validée |
| Version actuelle | V5 (P1 et P2) |
| Tests fonctionnels | 55 |
| Dépendances externes | 0 |
| Statut | Optimisations à venir |

## Énoncé original

Voir [prompt.md](prompt.md).

## Traduction française

### Partie 1

La visibilité est tellement mauvaise à cause des tempêtes
que vous ne remarquez même pas l'imposante tour de contrôle
avant d'être presque à côté.

Bien qu'aucun avion n'ait décollé ou atterri récemment,
une livraison entière de poussière de fée provenant
de l'un des derniers avions ayant réussi à atterrir
se trouve encore ici.

Comme cette substance n'est pas très sûre à manipuler,
les Elfes vous éloignent pendant qu'ils la transfèrent
dans le train.

Puisqu'aucun avion ne vole, le personnel de l'aérodrome
profite de cette occasion pour installer un tout nouveau
système de balisage lumineux.

Ce système est constitué d'une grande grille carrée
de lumières. Chaque lumière est reliée par des fils
aux lumières orthogonalement adjacentes, mais pas
à celles situées en diagonale.

Il n'y a qu'un seul problème : le système d'éclairage
est actuellement complètement emmêlé, et les Elfes
ont du mal à le démêler.

Heureusement, il est accompagné d'un manuel
d'instructions (votre entrée du puzzle) décrivant
quelles lumières sont connectées entre elles.

Par exemple :

```
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
```

Chaque ligne contient l'identifiant d'une lumière,
un tiret, puis une liste d'identifiants séparés
par des virgules.

La ligne `7-8` signifie que la lumière 7 est connectée
à la lumière 8.

La ligne `5-7,6,2` signifie que la lumière 5 est
connectée aux lumières 7, 6 et 2, mais ne donne
aucune indication sur les connexions entre ces dernières.

Les connexions ne sont pas directionnelles :
`1-2` signifie la même chose que `2-1`.

Visuellement, l'exemple se déploie ainsi :

```
4--9--2
|  |  |
1--6--5
|  |  |
3--8--7
```

Pour commencer, les Elfes souhaitent connaître
l'identifiant de la lumière située exactement
au centre de la grille.

Dans l'exemple, cette lumière porte l'identifiant 6.

Analysez les connexions décrites dans le manuel.

**Quel est l'identifiant de la lumière située
exactement au centre de la grille ?**

### Partie 2

Grâce à votre analyse, les Elfes commencent
à démêler la gigantesque grille de lumières et de fils.

Les lumières directement connectées sont toutes
séparées par la même distance, et les fils forment
soigneusement des carrés dont les lumières occupent
les sommets.

Cependant, ils réalisent rapidement qu'un nouveau
problème se présente : ils ne connaissent pas
l'orientation correcte de la grille.

Heureusement, le système d'éclairage dispose
également d'une méthode permettant de placer
la grille dans la bonne orientation en positionnant
les lumières 1, 2 et 3 à des coordonnées précises :

- Lumière 1 : (47,30).
- Lumière 2 : (29,59).
- Lumière 3 : (56,35).

Après avoir retourné et fait pivoter la grille
pour aligner ces lumières aux positions requises,
le système est correctement orienté.

Dans l'exemple précédent, si les lumières étaient
placées aux coordonnées suivantes :

- Lumière 1 : (11,20).
- Lumière 2 : (10,22).
- Lumière 3 : (12,20).

Alors la lumière 7 se retrouverait aux coordonnées
(12,22).

Les coordonnées de cet exemple sont plus petites
car la grille est beaucoup plus petite que celle
de votre entrée personnelle.

Pour votre entrée personnelle, utilisez les trois
coordonnées indiquées dans la première liste.

Une fois le système correctement positionné,
**quelles sont les coordonnées de la lumière 2026 ?**

## Résultats

| Données | Partie 1 | Partie 2 |
|---|---:|---|
| Exemple officiel | 6 | 12,22 |
| Input personnel | 1347 | 33,41 |

Les deux réponses personnelles ont été validées.

## Analyse des données

| Indicateur | Exemple | Input personnel |
|---|---:|---:|
| Lumières | 9 | 1681 |
| Connexions | 12 | 3280 |
| Dimensions | 3 × 3 | 41 × 41 |
| Coins | 4 | 4 |
| Lumières de bord hors coins | 4 | 156 |
| Lumières intérieures | 1 | 1521 |
| Distance coin-centre | 2 | 40 |

Les connexions constituent un graphe non orienté
et non pondéré.

Les identifiants ne sont pas nécessairement consécutifs.

## V1 — Partie 1

La première version utilise :

- HashMap pour représenter le graphe.
- HashSet pour représenter les voisins.
- VecDeque pour les parcours en largeur.
- Quatre BFS pour calculer les distances depuis les coins.

Dans une grille carrée impaire de côté N,
le centre se trouve à une distance N-1 de chacun
des quatre coins.

Pour l'input personnel :

```
N = 41
Distance = 40
Centre = 1347
```

## V1 — Partie 2

Deux coins adjacents permettent de reconstruire
les coordonnées relatives de chaque lumière.

Avec L = N-1 :

```
dA = x + y
dB = L - x + y

x = (dA - dB + L) / 2
y = (dA + dB - L) / 2
```

Les huit symétries du carré sont ensuite testées.

Une translation est calculée à partir de la première
lumière de référence.

Les deux autres références permettent de vérifier
la compatibilité de l'orientation.

La transformation retenue pour l'input personnel est :

```
X = 60 - y
Y = 66 - x
```

La lumière 2026 possède les coordonnées relatives
(25,27), soit les coordonnées finales (33,41).

## Complexités V1

Notations :

- V : nombre de sommets.
- E : nombre d'arêtes.

| Partie | Temps moyen | Mémoire |
|---|---|---|
| Partie 1 | O(V + E) | O(V + E) |
| Partie 2 | O(V + E) | O(V + E) |

Ces complexités supposent un coût moyen constant
pour les opérations de hachage.

## Tests V1

| Catégorie | Tests |
|---|---:|
| Partie 1 | 30 |
| Partie 2 | 25 |
| Total | 55 |

Validation globale :

- 569 tests fonctionnels réussis.
- 0 test en échec.
- 5 benchmarks facultatifs ignorés.
- 0 avertissement Clippy.

## Benchmarks intermédiaires V1

Mesures réalisées en mode release dans Docker.

Chaque campagne contient 100 exécutions par partie.

Toutes les valeurs sont exprimées en microsecondes.

| Campagne | Médiane P1 | Médiane P2 |
|---|---:|---:|
| 1 | 1519 | 1322 |
| 2 | 1513 | 1348 |
| 3 | 1513 | 1327 |
| Médiane consolidée | 1513 | 1327 |

Ces mesures constituent une référence intermédiaire.
Un benchmark comparatif sera réalisé après
le développement des versions optimisées.

## Limites de la V1

La structure du graphe est supposée correspondre
à une grille carrée complète, conformément à l'énoncé.

Les vérifications présentes ne constituent pas
une validation générale de tous les graphes possibles.

Le CLI ne transmet pas directement le mode exemple
au solveur. La partie 2 distingue donc les deux
jeux officiels par leur nombre de sommets.

Les fonctions internes acceptent des références
et une cible personnalisées.

## Optimisations prévues

| Version | Description | Statut |
|---|---|---|
| V1 | Graphe générique et BFS | Validée |
| V2 | Réduction des parcours et reconstruction ciblée | À faire |
| V3 | Indexation directe | À faire |
| V4 | Adjacence compacte et parsing optimisé | À faire |
| V5 | Spécialisation des parcours | À étudier |

## Exécution

Depuis le dossier AOC2026 :

```bash
./aoc -d 6
./aoc -d 6 -e
./aoc -d 6 -p 1
./aoc -d 6 -p 2
./aoc -d 6 -b
```

Tests spécifiques :

```bash
docker compose run --rm aoc cargo test days::day06::tests
```

---

## Bilan définitif des optimisations

### Caractéristiques des données personnelles

| Indicateur | Valeur |
|---|---:|
| Taille du fichier | 21 007 octets |
| Nombre de lignes | 1 558 |
| Nombre de lumières | 1 681 |
| Nombre de connexions | 3 280 |
| Dimensions de la grille | 41 × 41 |
| Coins | 4 |
| Lumières de bord hors coins | 156 |
| Lumières intérieures | 1 521 |
| Distance maximale au bord | 20 |

### Résultats validés

| Données | Partie 1 | Partie 2 |
|---|---:|---|
| Exemple officiel | 6 | 12,22 |
| Données personnelles | 1347 | 33,41 |

Les deux étoiles ont été obtenues.

### Évolution des versions

| Version | Approche | Optimisation principale |
|---|---|---|
| V1 | Graphe générique | HashMap, HashSet et parcours BFS |
| V2 | Reconstruction ciblée | Deux coins adjacents et quatre positions utiles |
| V3 | Graphe indexé | Indices numériques et tableaux de distances |
| V4 | Graphe compact | Adjacence fixe et indexation adaptative |
| V5 | Spécialisation géométrique | Parsing numérique, BFS multi-source et parcours limités |

### V1 — Implémentation de référence

Le graphe est représenté par une HashMap associant
chaque identifiant à un HashSet de voisins.

La partie 1 utilise quatre BFS depuis les coins.

La partie 2 utilise deux coins adjacents pour
reconstruire toutes les positions relatives, puis
teste les huit symétries possibles de la grille.

Cette version sert de référence fonctionnelle
et de référence pour les gains de performance.

### V2 — Réduction du travail nécessaire

Deux coins adjacents suffisent pour identifier
le centre de la grille.

Pour la partie 2, seules quatre positions sont
nécessaires : les trois références et la cible.

La reconstruction complète de la grille devient
donc inutile.

### V3 — Indexation numérique

Les identifiants sont associés à des indices
internes consécutifs.

Les parcours utilisent des tableaux plutôt que
des HashMap pour accéder aux distances.

Les accès mémoire deviennent plus directs et
le coût du hachage pendant les BFS disparaît.

### V4 — Adjacence compacte

Chaque sommet possède au maximum quatre voisins.

La liste dynamique est remplacée par un tableau
fixe de quatre indices u32 et un degré u8.

L'indexation utilise un tableau direct lorsque
les identifiants restent inférieurs ou égaux
à 65 535.

Une HashMap prend automatiquement le relais
si un identifiant dépasse cette limite.

Les files BFS utilisent un vecteur linéaire
avec un curseur de lecture.

Les quatre positions nécessaires à la partie 2
sont conservées dans un tableau fixe.

### V5 — Spécialisation géométrique

#### Parsing numérique

Les identifiants sont lus directement depuis
les octets du texte.

Les opérations arithmétiques vérifiées empêchent
les dépassements de capacité des u32.

Les formats particuliers, notamment les espaces
et les fins de ligne CRLF, utilisent le parseur
V4 comme solution de repli.

Les 1 558 lignes des données personnelles sont
compatibles avec le chemin rapide.

#### Partie 1 : BFS multi-source

Toutes les lumières de degré inférieur à quatre
appartiennent au bord de la grille.

Un BFS multi-source est initialisé depuis ces
lumières.

Chaque couche représente une distance minimale
supplémentaire par rapport au bord.

Pour une grille carrée de côté impair, la dernière
couche contient exactement une lumière : le centre.

Exemple pour une grille de côté 7 :

```text
0 0 0 0 0 0 0
0 1 1 1 1 1 0
0 1 2 2 2 1 0
0 1 2 3 2 1 0
0 1 2 2 2 1 0
0 1 1 1 1 1 0
0 0 0 0 0 0 0
```

Les distances ne sont pas stockées individuellement :
les couches sont représentées implicitement par
les limites successives de la file BFS.

#### Partie 2 : BFS avec arrêt anticipé

Soient A et B deux coins adjacents et L = N - 1.

Pour une lumière située aux coordonnées relatives
(x, y), les distances de Manhattan vérifient :

```text
dA = x + y
dB = L - x + y
```

Nous obtenons :

```text
x = (dA - dB + L) / 2
y = (dA + dB - L) / 2
```

Le premier BFS identifie un coin adjacent et
les distances vers les quatre lumières utiles.

Le second BFS s'arrête lorsque les quatre
distances nécessaires sont connues.

Pour les données personnelles, les positions
relatives obtenues sont :

| Identifiant | Position relative |
|---|---|
| 1 | (36, 13) |
| 2 | (7, 31) |
| 3 | (31, 4) |
| 2026 | (25, 27) |

Les huit symétries de la grille sont testées.

La transformation compatible avec les trois
références est :

```text
X = 60 - y
Y = 66 - x
```

Pour la lumière 2026 :

```text
X = 60 - 27 = 33
Y = 66 - 25 = 41
```

La réponse est donc `33,41`.

### Complexités algorithmiques

Notations :

- S : taille du texte d'entrée.
- V : nombre de lumières.
- E : nombre de connexions distinctes.
- R : taille du tableau d'indexation directe.

| Version | Temps moyen P1 | Temps moyen P2 | Mémoire auxiliaire |
|---|---|---|---|
| V1 | O(S + V + E) | O(S + V + E) | O(V + E) |
| V2 | O(S + V + E) | O(S + V + E) | O(V + E) |
| V3 | O(S + V + E) | O(S + V + E) | O(V + E) |
| V4 | O(S + V + E + R) | O(S + V + E + R) | O(V + E + R) |
| V5 | O(S + V + E + R) | O(S + V + E + R) | O(V + E + R) |

Les complexités temporelles utilisent le coût
moyen des opérations de hachage lorsqu'elles
sont nécessaires.

Le terme R est plafonné à 65 536 entrées.

Les parcours limités de la V5 peuvent visiter
moins de sommets, mais leur pire cas reste
linéaire dans la taille du graphe.

Pour une grille carrée, E est proportionnel à V.

Les améliorations portent principalement sur
les constantes d'exécution, les allocations,
le hachage et le nombre de parcours.

### Protocole des benchmarks définitifs

- Compilation Rust en mode release.
- Deux séries indépendantes.
- Trois campagnes par série.
- Cinq versions comparées pour chaque partie.
- 100 échauffements par version, partie et campagne.
- 1 000 mesures par version, partie et campagne.
- Rotation de l'ordre des versions.
- Alternance de l'ordre des parties.
- Utilisation de black_box.
- Validation des résultats hors chronométrage.
- Parsing et construction du graphe inclus.
- Lecture du fichier et conversion String exclues.
- Médiane finale des six médianes de campagne.

Au total :

- 6 000 échauffements.
- 60 000 mesures chronométrées.
- 66 000 résultats vérifiés.
- Aucun résultat incorrect.

### Benchmarks définitifs — Partie 1

Toutes les durées sont exprimées en microsecondes.

| Version | S1 C1 | S1 C2 | S1 C3 | S2 C1 | S2 C2 | S2 C3 | Médiane finale |
|---|---:|---:|---:|---:|---:|---:|---:|
| V1 | 1493,153 | 1683,102 | 1687,667 | 1539,640 | 1419,943 | 1423,845 | 1516,3965 |
| V2 | 1053,700 | 1204,034 | 1202,704 | 1088,692 | 999,282 | 997,154 | 1071,1960 |
| V3 | 419,335 | 506,564 | 462,471 | 434,515 | 406,378 | 398,973 | 426,9250 |
| V4 | 207,093 | 232,228 | 227,918 | 188,373 | 199,630 | 196,687 | 203,3615 |
| V5 | 94,638 | 105,905 | 107,272 | 86,483 | 90,257 | 89,112 | 92,4475 |

### Benchmarks définitifs — Partie 2

| Version | S1 C1 | S1 C2 | S1 C3 | S2 C1 | S2 C2 | S2 C3 | Médiane finale |
|---|---:|---:|---:|---:|---:|---:|---:|
| V1 | 1282,488 | 1511,858 | 1465,003 | 1214,282 | 1241,046 | 1250,387 | 1266,4375 |
| V2 | 1229,184 | 1187,154 | 1187,256 | 1028,445 | 996,596 | 1135,918 | 1161,5360 |
| V3 | 418,551 | 477,324 | 462,444 | 389,252 | 394,148 | 455,794 | 437,1725 |
| V4 | 202,641 | 249,270 | 238,862 | 190,495 | 193,608 | 220,810 | 211,7255 |
| V5 | 107,688 | 123,934 | 118,879 | 99,759 | 102,210 | 102,716 | 105,2020 |

### Comparaison consolidée

| Version | P1 (µs) | Gain P1 | P2 (µs) | Gain P2 | Total indicatif (µs) |
|---|---:|---:|---:|---:|---:|
| V1 | 1516,3965 | — | 1266,4375 | — | 2782,8340 |
| V2 | 1071,1960 | 29,36 % | 1161,5360 | 8,28 % | 2232,7320 |
| V3 | 426,9250 | 71,85 % | 437,1725 | 65,48 % | 864,0975 |
| V4 | 203,3615 | 86,59 % | 211,7255 | 83,28 % | 415,0870 |
| V5 | 92,4475 | 93,90 % | 105,2020 | 91,69 % | 197,6495 |

Le total indicatif correspond à la somme des
médianes des deux parties, et non à une mesure
directe de leur exécution combinée.

### Versions définitives retenues

- Partie 1 : V5.
- Partie 2 : V5.

La V5 est la meilleure version dans chacune
des six campagnes, pour les deux parties.

| Indicateur | Résultat |
|---|---:|
| Accélération P1 | ×16,40 |
| Accélération P2 | ×12,04 |
| Accélération globale indicative | ×14,08 |
| Réduction globale du temps | 92,90 % |
| Temps cumulé final indicatif | 197,6495 µs |

L'objectif de 100 µs par partie est atteint pour
la partie 1, mais légèrement dépassé pour la
partie 2 lors des benchmarks définitifs.

L'objectif cumulé de 200 µs est atteint.

Les différences de performances entre les deux
séries ne remettent pas en cause le classement
des versions. Leur cause exacte n'a pas été
isolée expérimentalement.

### Couverture des tests

| Version | Nouveaux tests | Cumul |
|---|---:|---:|
| V1 | 55 | 55 |
| V2 | 20 | 75 |
| V3 | 30 | 105 |
| V4 | 30 | 135 |
| V5 | 30 | 165 |

- 165 tests fonctionnels spécifiques.
- 1 benchmark comparatif facultatif.
- 679 tests fonctionnels globaux.
- 6 benchmarks facultatifs globaux.
- Aucun test en échec.
- Aucun avertissement Clippy.
- Aucune dépendance externe.

### Limites connues

Les solveurs supposent que le graphe fourni
représente une grille carrée complète de côté
impair, conformément aux données du puzzle.

Les vérifications présentes ne constituent pas
une validation exhaustive de graphes arbitraires.

La partie 2 distingue actuellement l'exemple
officiel des données personnelles en utilisant
le nombre de sommets.

Une future évolution de l'infrastructure pourra
transmettre explicitement le mode exemple au
solveur pour supprimer cette heuristique.

### Commandes d'exécution

```bash
./aoc -d 6
./aoc -d 6 -e
./aoc -d 6 -b
```

Tests fonctionnels :

```bash
docker compose run --rm aoc cargo test days::day06::tests
```

Benchmark comparatif :

```bash
docker compose run --rm aoc cargo test \
    --release \
    days::day06::tests::benchmark_day06_versions \
    -- \
    --ignored \
    --nocapture \
    --test-threads=1
```

### Statut final

Journée terminée.

- Deux étoiles obtenues.
- Cinq versions implémentées et validées.
- Deux séries comparatives terminées.
- V5 retenue pour les deux parties.
- Documentation des optimisations terminée.
