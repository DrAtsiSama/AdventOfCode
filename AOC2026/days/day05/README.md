# Jour 05 — Titre

[Énoncé officiel](https://adventofcode.com/2026/day/5)

## Progression

- [ ] Traduction
- [ ] Partie 1
- [ ] Partie 2
- [ ] Tests
- [ ] Benchmark
- [ ] Documentation

## 1. Énoncé traduit

### Partie 1
# Jour 05 — L'usine rythmique

## Partie 1

Vous quittez le col de montagne et, au détour d'un virage, vous arrivez devant ce qui semble être une vaste usine de fabrication. Bien que cette installation produise une grande variété de composants utiles, vous êtes ici aujourd'hui pour récupérer plusieurs grandes cuves de **fumée magique**.

Les elfes n'ont pas besoin d'aide pour charger la fumée magique à bord du train. Vous consacrez donc quelques minutes à explorer les intéressantes machines de l'usine. Dans une pièce, un groupe d'elfes éprouve des difficultés à utiliser ce qui semble être un four à micro-ondes ordinaire.

En vous approchant, vous découvrez que les elfes essaient simplement de comprendre comment saisir le temps de cuisson approprié pour leur déjeuner. Dès que vous êtes suffisamment proche pour lire les inscriptions sur les boutons, vous comprenez immédiatement le problème : il ne s'agit pas d'un micro-ondes ordinaire, mais d'un **micro-ondes sophistiqué**.

Les micro-ondes sophistiqués ressemblent aux micro-ondes classiques. Ils possèdent un écran capable d'afficher des chiffres et des boutons permettant de saisir le temps de cuisson. Cependant, une différence importante réside dans leurs boutons inhabituels, apparemment destinés à optimiser l'ergonomie de l'expérience utilisateur.

L'écran affiche initialement la valeur `0`. Les boutons disponibles (vos données d'entrée) peuvent être de différents types, où `A` et `B` représentent des nombres :

- **`[A]`** : ajoute `A` à la droite de la valeur affichée. Si la valeur affichée est `0`, elle est remplacée par `A`. Par exemple, appuyer une première fois sur `[3]` affiche `3`, puis une seconde fois affiche `33`.
- **`[*A]`** : multiplie la valeur affichée par `A`. Si l'écran affiche `0`, appuyer sur `[*11]` laisse la valeur à `0`. Si l'écran affiche `123`, le résultat devient `1353`.
- **`[/A]`** : divise la valeur affichée par `A`, en arrondissant à l'entier inférieur. Si l'écran affiche `118`, appuyer sur `[/7]` donne `16`. Appuyer de nouveau donne `2`.
- **`[A->B]`** : remplace toutes les occurrences de `A` dans la valeur affichée par `B`. Si l'écran affiche `101`, appuyer sur `[1->8]` donne `808`. Si l'écran affiche `0`, appuyer sur `[0->8]` donne `8`.
- **`[oct]`** : remplace la valeur affichée par les chiffres de sa représentation octale. Si l'écran affiche `123`, appuyer sur `[oct]` donne `173`. Appuyer une seconde fois donne `255`.
- **`[bksp]`** : supprime le chiffre situé le plus à droite. Si la valeur affichée ne possède qu'un seul chiffre, elle devient `0`. Si l'écran affiche `26`, appuyer sur `[bksp]` donne `2`, puis `0`. Les pressions suivantes laissent la valeur à `0`.

Plutôt que de vous appeler chaque fois qu'ils souhaitent faire cuire quelque chose au micro-ondes, les elfes aimeraient connaître **tous les nombres qu'ils peuvent atteindre en appuyant au maximum trois fois sur les boutons**, en partant de la valeur initiale `0`.

Par exemple, supposons que le micro-ondes sophistiqué possède les boutons suivants :

```
[9] [*9] [/2] [1->9] [oct] [bksp]
```

En partant de `0`, il est possible d'obtenir les nombres suivants en utilisant au maximum trois pressions :

```
0: (aucune pression)
1: [9][oct][bksp]
2: [9][/2][/2]
4: [9][/2]
5: [9][oct][/2]
8: [9][*9][bksp]
9: [9]
11: [9][oct]
13: [9][oct][oct]
36: [9][/2][*9]
40: [9][*9][/2]
49: [9][9][/2]
81: [9][*9]
89: [9][*9][1->9]
99: [9][9]
119: [9][oct][9]
121: [9][*9][oct]
143: [9][9][oct]
729: [9][*9][*9]
819: [9][*9][9]
891: [9][9][*9]
999: [9][9][9]
```

La somme de tous ces nombres, en ne comptant chaque valeur distincte qu'une seule fois, est **4268**.

En considérant uniquement les boutons disponibles sur le micro-ondes sophistiqué des elfes, **quelle est la somme de tous les nombres accessibles en utilisant au maximum trois pressions ?**

### Partie 2
## Partie 2

Parfois, pendant que leur code compile, les elfes ont le temps d'appuyer plus de trois fois sur les boutons. Ils aimeraient connaître **tous les nombres qu'ils peuvent obtenir** en utilisant les boutons du micro-ondes sophistiqué.

Bien entendu, même les micro-ondes sophistiqués ont leurs limites, quoi que les vendeurs spécialisés veuillent vous faire croire. Dans ce cas, l'écran du micro-ondes ne peut afficher que **quatre chiffres au maximum**.

Par mesure de sécurité, si une pression sur un bouton devait produire une valeur comportant plus de quatre chiffres, ce bouton ne produit alors aucun effet.

Ainsi, si la valeur affichée était `4096`, appuyer sur `[*2]` ferait passer la valeur à `8192`. Cependant, appuyer sur `[*2]` lorsque l'écran affiche `8192` n'aurait aucun effet, laissant la valeur affichée à `8192`.

Reprenons l'exemple précédent. En partant de `0`, il est possible d'obtenir de nombreux nombres différents en appuyant autant de fois que souhaité sur les boutons.

La somme de toutes les valeurs distinctes accessibles est **35332647**.

**Quelle est la somme de tous les nombres accessibles en utilisant un nombre quelconque de pressions sur les boutons ?**

## 2. Analyse des données

## 3. Partie 1

### Démarche

### Algorithme

### Solution

## 4. Partie 2

### Démarche

### Algorithme

### Solution

## 5. Complexité algorithmique

| Partie | Temps | Mémoire |
|---|---|---|
| Partie 1 | — | — |
| Partie 2 | — | — |

## 6. Performances

| Partie | Minimum | Moyenne | Médiane | Maximum |
|---|---|---|---|---|
| Partie 1 | — | — | — | — |
| Partie 2 | — | — | — | — |

## 7. Notions Rust découvertes

## 8. Pistes d'amélioration
