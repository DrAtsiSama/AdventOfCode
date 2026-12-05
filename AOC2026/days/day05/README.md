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
---

## Bilan technique final

| Indicateur | Valeur |
|---|---|
| Jour | 05 |
| Titre original | Rhythmic Factory |
| Titre français | L'usine rythmique |
| Langage | Rust |
| Partie 1 | ⭐ Validée |
| Partie 2 | ⭐ Validée |
| Versions développées | 5 |
| Version finale P1 | V5 |
| Version finale P2 | V5 |
| Tests fonctionnels | 148 |
| Benchmark facultatif | 1 |
| Dépendances externes | 0 |

## Résultats

| Données | Partie 1 | Partie 2 |
|---|---:|---:|
| Exemple officiel | 4268 | 35332647 |
| Input personnel | 18787 | 41068008 |

Les deux réponses personnelles ont été validées.

## Analyse des données

### Boutons disponibles

L'écran commence à zéro. Chaque bouton représente une
transformation déterministe de la valeur affichée.

| Bouton | Transformation |
|---|---|
| `[A]` | Concaténation décimale |
| `[*A]` | Multiplication |
| `[/A]` | Division entière |
| `[A->B]` | Remplacement des occurrences |
| `[oct]` | Conversion en représentation octale |
| `[bksp]` | Suppression du dernier chiffre |

Input personnel :

```text
[9] [bksp] [*9] [/2] [*5] [oct] [1->9] [0->2] [3]
```

### Partie 1

La partie 1 limite l'exploration à trois pressions.

L'état initial zéro est inclus dans les valeurs accessibles.

| Profondeur maximale | Valeurs distinctes cumulées | Somme |
|---:|---:|---:|
| 0 | 1 | 0 |
| 1 | 4 | 14 |
| 2 | 19 | 542 |
| 3 | 91 | 18787 |

Avec neuf boutons, le nombre théorique de séquences,
séquence vide comprise, est :

```text
1 + 9 + 9² + 9³ = 820
```

La déduplication permet d'éviter une partie importante
des explorations redondantes.

### Partie 2

La partie 2 autorise un nombre illimité de pressions,
mais limite l'affichage aux valeurs comprises entre
0 et 9999.

Une transformation dépassant cette limite laisse
la valeur affichée inchangée.

Le problème devient un parcours de graphe fini :

- Un sommet représente une valeur affichable.
- Une arête représente l'application d'un bouton.
- Le sommet initial est zéro.
- Chaque sommet accessible doit être comptabilisé une seule fois.

| Indicateur | Exemple | Input personnel |
|---|---:|---:|
| États possibles | 10000 | 10000 |
| États accessibles | 8040 | 8823 |
| États inaccessibles | 1960 | 1177 |
| Taux d'accessibilité | 80,40 % | 88,23 % |
| Transitions explorées | 48240 | 79407 |
| Distance minimale maximale | 15 | 12 |
| Somme des états accessibles | 35332647 | 41068008 |

La somme maximale théorique de tous les états est :

```text
9999 × 10000 / 2 = 49995000
```

## Évolution algorithmique

### V1 — Exploration de référence

Partie 1 :

- Exploration récursive de toutes les séquences.
- Stockage des valeurs distinctes dans un HashSet.
- Calcul final de la somme.

Partie 2 :

- Parcours en largeur avec VecDeque.
- Déduplication avec HashSet.
- Application des transformations avec des chaînes de caractères.

Cette version constitue la référence fonctionnelle
utilisée pour vérifier les optimisations suivantes.

### V2 — Déduplication et accès direct

Partie 1 :

- Exploration par niveaux.
- Déduplication des valeurs de chaque niveau.

Partie 2 :

- Remplacement du HashSet par un tableau de 10000 booléens.
- Accès direct aux marqueurs de visite.
- Conservation de la file VecDeque.

### V3 — Frontière minimale et file compacte

Partie 1 :

- Exploration exclusive des nouveaux états découverts.
- Réutilisation des vecteurs de frontière.
- Réduction des transformations redondantes.

Partie 2 :

- Remplacement de VecDeque par Vec<u16>.
- Utilisation d'un curseur de lecture.
- Calcul incrémental de la somme.

### V4 — Transformations arithmétiques

Les transformations courantes sont réalisées
directement sur les entiers.

- Concaténation par multiplication et addition.
- Remplacement des chiffres par extraction décimale.
- Conversion octale par divisions et restes.
- Utilisation de u128 pour sécuriser les calculs intermédiaires.
- Conservation du traitement textuel pour les remplacements complexes.

Cette version réduit fortement les allocations
et les conversions de chaînes de caractères.

### V5 — Spécialisation finale

Partie 1 :

- Remplacement du HashSet par des vecteurs.
- Tri avec sort_unstable().
- Déduplication avec dedup().
- Conservation des transformations arithmétiques V4.

Partie 2 :

- Représentation des états avec u16.
- Calculs spécialisés avec u32.
- Remplacement du tableau de booléens par un bitset.
- Conversion octale spécialisée.
- Conservation de la file compacte et de la somme incrémentale.
- Repli vers V4 pour les opérations non spécialisées.

## Complexités algorithmiques

Notations :

- B : nombre de boutons.
- D : nombre maximal de pressions.
- U : nombre total d'états accessibles.
- C : coût d'une transformation.
- F_i : nombre d'états distincts au niveau i.
- N_i : nombre de nouveaux états au niveau i.
- K : nombre total de transformations réalisées par V5 en P1.
- M : nombre maximal d'états possibles en P2, soit 10000.

### Partie 1

| Version | Temps | Mémoire auxiliaire |
|---|---|---|
| V1 | O(B^D × C), pour B >= 2 | O(U + D) |
| V2 | O(B × C × ΣF_i), en moyenne | O(U) |
| V3 | O(B × C × ΣN_i), en moyenne | O(U) |
| V4 | O(B × C × ΣN_i), en moyenne | O(U) |
| V5 | O(K × (C + log K)) | O(K + 1) |

Les complexités utilisant HashSet supposent
un coût moyen constant pour les opérations de hachage.

V5 privilégie la faible taille des collections
et leur disposition contiguë en mémoire.

Son intérêt est expérimental plutôt qu'asymptotique.

### Partie 2

| Version | Temps | Mémoire auxiliaire |
|---|---|---|
| V1 | O(U × B × C), en moyenne | O(U) |
| V2 | O(M + U × B × C) | O(M + U) |
| V3 | O(M + U × B × C) | O(M + U) |
| V4 | O(M + U × B × C) | O(M + U) |
| V5 | O(ceil(M/64) + U × B × C) | O(ceil(M/64) + U) |

La mémoire du bitset est exprimée en mots de 64 bits.

Pour V5, les transformations spécialisées sur quatre
chiffres ont un coût borné. Les remplacements complexes
conservent un traitement générique.

## Optimisation de la mémoire

### Marqueurs de visite

| Structure | Taille |
|---|---:|
| Tableau de booléens V4 | 10000 octets |
| Bitset V5 | 1256 octets |
| Économie | 8744 octets |
| Réduction | 87,44 % |

Le bitset utilise 157 mots de 64 bits :

```text
ceil(10000 / 64) = 157
157 × 8 = 1256 octets
```

### File et marqueurs combinés

Pour les 8823 états accessibles de l'input personnel :

| Structure | V4 | V5 |
|---|---:|---:|
| Marqueurs | 10000 octets | 1256 octets |
| Données utiles de la file | 17646 octets | 17646 octets |
| Total utile | 27646 octets | 18902 octets |

Ces valeurs excluent la capacité inutilisée des vecteurs,
leurs métadonnées et les autres allocations.

## Benchmarks intermédiaires

Mesures réalisées avec le CLI en mode release.

Les temps sont exprimés en microsecondes.

| Version | Partie 1 | Partie 2 |
|---|---:|---:|
| V1 | 32,840 | 3559,000 |
| V2 | 13,775 | 2892,000 |
| V3 | 9,147 | 2459,000 |
| V4 | 4,586 | 528,959 |
| V5 | 3,364 | 324,781 |

Ces mesures ont été réalisées à différents moments.
Elles servent au suivi du développement, mais ne constituent
pas notre référence comparative définitive.

## Benchmarks comparatifs définitifs

### Environnement

- Rust 1.100.1.
- Cargo 1.100.1.
- Compilation release.
- Exécution dans Docker.
- Ordinateur Dell Inspiron 5402.
- Aucune dépendance externe.

### Protocole

| Paramètre | Valeur |
|---|---:|
| Versions | 5 |
| Parties | 2 |
| Séries | 2 |
| Campagnes par série | 3 |
| Préchauffages par version et partie | 100 |
| Mesures par version et partie | 1000 |
| Total des préchauffages | 6000 |
| Total des mesures | 60000 |

Le protocole utilise black_box(), une rotation
de l'ordre des versions et une vérification des résultats
hors chronométrage.

Les mesures incluent l'analyse des boutons,
l'initialisation des structures, l'exploration
et le calcul de la somme.

Elles excluent la lecture du fichier et la conversion
finale du résultat en String.

### Partie 1 — Six campagnes

Toutes les valeurs sont exprimées en microsecondes.

| Version | S1-C1 | S1-C2 | S1-C3 | S2-C1 | S2-C2 | S2-C3 |
|---|---:|---:|---:|---:|---:|---:|
| V1 | 34,321 | 34,035 | 34,435 | 32,060 | 32,787 | 32,801 |
| V2 | 13,880 | 14,302 | 14,132 | 13,393 | 13,497 | 13,656 |
| V3 | 9,626 | 9,643 | 9,576 | 8,974 | 9,217 | 9,233 |
| V4 | 4,564 | 4,551 | 4,206 | 4,170 | 4,276 | 4,330 |
| V5 | 3,412 | 3,375 | 3,418 | 3,184 | 3,221 | 3,248 |

### Partie 2 — Six campagnes

Toutes les valeurs sont exprimées en microsecondes.

| Version | S1-C1 | S1-C2 | S1-C3 | S2-C1 | S2-C2 | S2-C3 |
|---|---:|---:|---:|---:|---:|---:|
| V1 | 4333,015 | 4329,968 | 4339,562 | 3959,563 | 4415,351 | 4378,988 |
| V2 | 3188,904 | 3210,158 | 3265,000 | 2873,129 | 3280,326 | 3258,874 |
| V3 | 3210,941 | 3241,720 | 3266,601 | 3098,742 | 3290,612 | 3288,114 |
| V4 | 707,167 | 710,938 | 719,083 | 726,238 | 730,792 | 725,914 |
| V5 | 436,069 | 438,609 | 440,319 | 441,169 | 442,033 | 443,023 |

### Résultats consolidés

Les valeurs finales correspondent aux médianes
des six médianes de campagne.

| Version | Partie 1 (µs) | Partie 2 (µs) |
|---|---:|---:|
| V1 | 33,4180 | 4336,2885 |
| V2 | 13,7680 | 3234,5160 |
| V3 | 9,4045 | 3254,1605 |
| V4 | 4,3030 | 722,4985 |
| **V5** | **3,3115** | **440,7440** |

### Gains définitifs

| Indicateur | Partie 1 | Partie 2 |
|---|---:|---:|
| Version retenue | V5 | V5 |
| Réduction depuis V1 | 90,09 % | 89,84 % |
| Accélération | ×10,09 | ×9,84 |
| Campagnes remportées | 6/6 | 6/6 |
| Objectif | < 5 µs | < 500 µs |
| Objectif atteint | Oui | Oui |

Somme indicative des médianes :

```text
V1 : 4369,7065 µs
V5 :  444,0555 µs

Réduction : 89,84 %
Accélération : ×9,84
```

Cette somme n'est pas une mesure directe
de l'exécution combinée des deux parties.

### Durée des séries

| Série | Durée |
|---|---:|
| Série 1 | 40,072 s |
| Série 2 | 39,587 s |
| Total | 79,659 s |

### Analyse des résultats

V5 remporte les six campagnes pour les deux parties.

V3 est légèrement moins rapide que V2 en partie 2
lors du benchmark comparatif, contrairement aux mesures
intermédiaires.

Cette différence limitée rappelle qu'une optimisation
doit être évaluée expérimentalement et ne peut pas
être considérée comme meilleure sur sa seule conception.

Le gain majeur de la partie 2 provient de la suppression
des transformations textuelles en V4, puis de la
spécialisation numérique en V5.

## Tests et robustesse

| Version | Nouveaux tests | Cumul |
|---|---:|---:|
| V1 | 74 | 74 |
| V2 | 16 | 90 |
| V3 | 18 | 108 |
| V4 | 20 | 128 |
| V5 | 20 | 148 |

Les tests couvrent notamment :

- L'analyse syntaxique des boutons.
- Les six catégories de transformations.
- Les divisions par zéro.
- Les dépassements numériques.
- Les limites de l'affichage.
- Les remplacements complexes.
- Les frontières du bitset.
- L'exploration de tous les états possibles.
- L'équivalence des ensembles accessibles entre versions.
- Les exemples officiels et les données personnelles.

Les tests exhaustifs V4 et V5 réalisent au total
2280000 comparaisons de transformations.

Un benchmark comparatif supplémentaire est disponible
sous la forme d'un test ignoré par défaut.

## Notions Rust abordées

| Notion | Application |
|---|---|
| enum | Représentation des boutons |
| Result | Gestion des erreurs |
| HashSet | Déduplication |
| VecDeque | Parcours en largeur |
| Vec | Frontières et file compacte |
| u16 | Stockage compact des états |
| u32 | Calculs spécialisés |
| u64 | Valeurs et sommes |
| u128 | Calculs intermédiaires |
| checked_mul | Multiplication sécurisée |
| checked_add | Addition sécurisée |
| sort_unstable | Tri des valeurs |
| dedup | Suppression des doublons |
| div_ceil | Dimensionnement du bitset |
| Opérations binaires | Marqueurs de visite |
| black_box | Benchmark |
| Instant | Mesure des durées |
| cfg(test) | Conservation des versions historiques |

## Exécution

Depuis le dossier AOC2026 :

```bash
./aoc -d 5
./aoc -d 5 -e
./aoc -d 5 -p 1
./aoc -d 5 -p 2
./aoc -d 5 -b
```

Tests spécifiques :

```bash
docker compose run --rm aoc cargo test days::day05::tests
```

Benchmark comparatif :

```bash
docker compose run --rm aoc \
    cargo test --release benchmark_day05_versions \
    -- --ignored --nocapture --test-threads=1
```

## Conclusion

Cette journée illustre l'importance de la représentation
des données, de la déduplication et de la spécialisation
des opérations en fonction des contraintes du problème.

La V5 est retenue pour les deux parties.

Les cinq versions sont conservées pour leur intérêt
pédagogique, les tests de non-régression et la
reproductibilité des benchmarks.

**Statut technique : terminé.**
