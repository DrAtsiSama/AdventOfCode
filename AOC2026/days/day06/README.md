# Jour 06 — Obscured Airfield

> L'aérodrome obscurci

## Informations

| Indicateur | Valeur |
|---|---|
| Langage | Rust |
| Partie 1 | ⭐ Validée |
| Partie 2 | ⭐ Validée |
| Version actuelle | V1 |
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
