# Day 03

https://adventofcode.com/2026/day/3

# Jour 03 — La forêt brumeuse

## Part One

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
## Partie 2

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