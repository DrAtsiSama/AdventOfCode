# Jour 02 — Fulminating Farmland

> La ferme foudroyante

[Énoncé officiel](https://adventofcode.com/2026/day/2) | [Énoncé original](prompt.md)

## Progression

`████████████████████` **100 % — 10/10**

| Étape | Description | État |
|---|---|---|
| 1 | Préparation des fichiers | ✅ |
| 2 | Traduction française | ✅ |
| 3 | Analyse du problème | ✅ |
| 4 | Développement de la partie 1 | ✅ |
| 5 | Validation de la première étoile | ⭐ |
| 6 | Développement de la partie 2 | ✅ |
| 7 | Validation de la deuxième étoile | ⭐ |
| 8 | Benchmarks | ✅ |
| 9 | Optimisations | ✅ |
| 10 | Documentation finale | ✅ |

## Résultats

| Partie | Exemple commun | Données personnelles | Version finale |
|---|---:|---:|---|
| Partie 1 | 16 | 3270 ⭐ | V4 |
| Partie 2 | 25 | 5431 ⭐ | V4 |

**Étoiles obtenues : 2/2**

## 1. Énoncé traduit

### Partie 1 — La ferme foudroyante

Vous prenez le train jusqu'à son premier arrêt : une grande
ferme entourée de champs.

Les elfes vous expliquent que vous n'êtes pas réellement ici
pour ce que produit la ferme. Apparemment, cette ferme
collecte également le tonnerre des orages qui passent.

Cela explique les grondements étonnants provenant des
caisses chargées dans le train.

Pour vous éloigner du bruit, vous partez vous promener et
explorer une partie de la ferme. Après quelques minutes,
vous rencontrez des elfes qui bricolent un robot à
l'apparence intéressante.

Après une courte conversation, vous apprenez que le travail
du robot consiste à suivre une longue série de points de
passage colorés, en arrosant, fertilisant et désherbant
automatiquement sur son chemin.

Les elfes cherchent à déterminer jusqu'où le programme
actuel du robot lui permettra d'aller.

Les points de passage suivent un motif répétitif de six
couleurs :

- Rouge (`r`)
- Orange (`o`)
- Jaune (`y`)
- Vert (`g`)
- Bleu (`b`)
- Violet (`v`)

Le robot commence sur un point de passage rouge.

Les premiers points de passage ressemblent donc à ceci :

```text
roygbvroygbvroygbvroygbvroygbvroygbv...
```

Le robot possède un programme, correspondant aux données
de l'exercice, qui lui indique la couleur du prochain
point de passage à atteindre.

Il se déplace toujours jusqu'au tout prochain point de
passage de la couleur indiquée.

Ainsi, depuis un point rouge :

- Une instruction `o` provoque un déplacement de 1 unité.
- Une instruction `r` provoque un déplacement de 6 unités,
  jusqu'au prochain point rouge.

Prenons le programme `obbvb`.

Le symbole `^` indique la position actuelle du robot.

```text
roygbvroygbvroygbvroygbv
^ Position initiale

roygbvroygbvroygbvroygbv
 ^ Déplacement de 1 unité vers le prochain point orange

roygbvroygbvroygbvroygbv
    ^ Déplacement de 3 unités vers le prochain point bleu

roygbvroygbvroygbvroygbv
          ^ Déplacement de 6 unités vers le prochain point bleu

roygbvroygbvroygbvroygbv
           ^ Déplacement de 1 unité vers le prochain point violet

roygbvroygbvroygbvroygbv
                ^ Déplacement de 5 unités vers le prochain point bleu
```

Après ces instructions, le robot a parcouru une distance
totale de 16 unités.

Voici quelques exemples supplémentaires :

| Programme | Distance |
|---|---:|
| obbvb | 16 |
| roygbv | 11 |
| vbgyor | 30 |
| vvvvvv | 35 |

Cependant, le véritable programme du robot est beaucoup
plus long.

**En partant d'un point de passage rouge, quelle distance
le programme fera-t-il parcourir au robot ?**

### Partie 2

Malheureusement, vous avez confirmé les soupçons des
elfes : ce programme ne permettra tout simplement pas
au robot d'aller suffisamment loin.

Les elfes pourraient lui fournir un programme plus long,
mais certaines touches de leur clavier sont cassées.
Ils ne peuvent donc pas saisir les lettres nécessaires.

La seule chose qu'ils peuvent faire est de réorganiser
les couleurs du programme existant.

Ils connaissent cependant une astuce permettant au robot
de parcourir de longues distances.

Chaque fois que le robot s'apprête à se déplacer, il doit
recevoir l'instruction qui lui permettra de parcourir la
plus grande distance possible.

Par exemple, si le robot se trouve sur un point orange :

- La meilleure instruction serait `o`, pour une distance
  de 6 unités.
- S'il ne reste aucune instruction `o`, la meilleure
  instruction suivante serait `r`, pour une distance
  de 5 unités.
- Et ainsi de suite.

Votre travail consiste donc à réorganiser les couleurs
du programme afin que chaque instruction fasse avancer
le robot aussi loin que possible.

Prenons le programme initial `rybryb`.

1. Le robot commence sur un point rouge.
2. Les instructions disponibles sont `r` (6 unités),
   `y` (2 unités) et `b` (4 unités).
   Il choisit donc `r`.
3. Il choisit une nouvelle fois `r`, pour 6 unités.
4. Il ne reste plus d'instruction `r`.
   Il choisit `b`, pour 4 unités.
5. Il choisit une nouvelle fois `b`, pour 6 unités.
6. Il ne reste que les instructions `y`.
   Elles provoquent des déplacements de 4 puis 6 unités.

Le programme `rybryb` devient donc `rrbbyy`, pour une
distance totale de 32 unités.

Voici quelques exemples supplémentaires :

| Programme initial | Programme réorganisé | Distance |
|---|---|---:|
| rybryb | rrbbyy | 32 |
| vrvbvg | rvvvbg | 33 |
| groovyyoyo | — | 55 |
| roygbvroygbvroygbv | — | 103 |

Utilisez l'astuce des elfes pour réorganiser les
instructions du programme.

**En partant d'un point de passage rouge, quelle distance
le programme réorganisé fera-t-il parcourir au robot ?**

## 2. Analyse du problème

### Représentation des couleurs

Les couleurs sont représentées par des indices compris
entre 0 et 5.

| Couleur | Caractère | Indice |
|---|:---:|---:|
| Rouge | r | 0 |
| Orange | o | 1 |
| Jaune | y | 2 |
| Vert | g | 3 |
| Bleu | b | 4 |
| Violet | v | 5 |

Le cycle est représenté en Rust par un tableau fixe :

```rust
const COLORS: [u8; 6] = *b"roygbv";
```

Les instructions étant exclusivement ASCII, leur parcours
peut être effectué directement avec `bytes()`.

### Données personnelles

Le programme contient 906 instructions.

| Couleur | Occurrences |
|---|---:|
| Rouge | 160 |
| Orange | 113 |
| Jaune | 186 |
| Vert | 0 |
| Bleu | 187 |
| Violet | 260 |
| **Total** | **906** |

La distance maximale théorique est de :

```text
906 × 6 = 5436 unités
```

### Contraintes

- Le robot commence toujours sur un point rouge.
- Le robot avance obligatoirement à chaque instruction.
- Un déplacement est compris entre 1 et 6 unités.
- Les couleurs suivent un cycle fixe.
- La partie 2 conserve toutes les instructions initiales.
- Seul leur ordre peut être modifié.

## 3. Partie 1 — Résolution

### V1 — Simulation des déplacements

La première version reproduit directement le comportement
du robot.

Pour chaque instruction :

1. Convertir la couleur recherchée en indice.
2. Avancer d'une position dans le cycle.
3. Incrémenter la distance.
4. Répéter jusqu'à atteindre la couleur recherchée.

Cette méthode constitue notre implémentation de référence.

Elle est simple à comprendre, mais peut nécessiter jusqu'à
six itérations pour une seule instruction.

Fonction : `distance_v1()`.

### V2 — Arithmétique modulaire

Il n'est pas nécessaire de simuler chaque déplacement.

La distance peut être calculée directement avec la formule :

```text
distance = 1 + ((cible + 5 - position) modulo 6)
```

En Rust :

```rust
(1 + (target + COLORS.len() - 1 - current) % COLORS.len()) as u64
```

Cette formule garantit un déplacement compris entre 1 et 6,
y compris lorsque les deux couleurs sont identiques.

Fonctions : `forward_distance()` et `distance_v2()`.

### V3 — Lookup Table

Il existe seulement 36 déplacements possibles entre
les six couleurs.

Nous pouvons donc précalculer toutes les distances.

```rust
const DISTANCES: [[u8; 6]; 6] = [
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6],
];
```

La distance est obtenue directement avec :

```rust
DISTANCES[current][target]
```

Cette version remplace le calcul modulaire par une
consultation dans un tableau fixe.

Fonction : `distance_v3()`.

### V4 — Comptage des cycles

La quatrième version repose sur une observation
mathématique.

La position absolue du robot peut être décomposée en :

- Un nombre de cycles franchis.
- Un indice de couleur dans le cycle actuel.

Lorsque l'indice de la prochaine couleur est inférieur
ou égal à l'indice actuel, le robot doit franchir la
frontière du cycle.

Il suffit donc de compter ces franchissements.

```text
D = 6 × C + i
```

Avec :

- D : distance totale.
- C : nombre de frontières franchies.
- i : indice de la dernière couleur.

Pour le programme `obbvb` :

| Instruction | Indice | Frontière franchie |
|---|---:|:---:|
| o | 1 | Non |
| b | 4 | Non |
| b | 4 | Oui |
| v | 5 | Non |
| b | 4 | Oui |

```text
D = 6 × 2 + 4
D = 16
```

La boucle principale devient :

```rust
if target <= current {
    cycles += 1;
}

current = target;
```

Le calcul de la distance est effectué une seule fois,
après le parcours du programme.

Fonction : `distance_v4()`.

### Résultat final

```text
Distance parcourue : 3270
```

**Première étoile validée. ⭐**

## 4. Partie 2 — Résolution

### V1 — Algorithme glouton individuel

La première version applique directement la stratégie
décrite dans l'énoncé.

Les occurrences de chaque couleur sont conservées dans
un tableau fixe de six compteurs.

Pour chaque déplacement :

1. Examiner toutes les couleurs encore disponibles.
2. Calculer leur distance depuis la position actuelle.
3. Sélectionner la couleur permettant le plus grand
   déplacement.
4. Consommer une occurrence de cette couleur.
5. Mettre à jour la position et la distance.

Cette version effectue une recherche pour chaque
instruction du programme.

Fonction : `greedy_distance_v1()`.

### V2 — Algorithme glouton par groupes

Une fois une couleur sélectionnée, les instructions
de cette même couleur permettent toujours un déplacement
de six unités.

Elles seront donc nécessairement sélectionnées jusqu'à
épuisement de leurs occurrences.

Nous pouvons consommer directement le groupe entier.

```text
distance_groupe = premier_déplacement + 6 × (occurrences - 1)
```

Il n'est alors plus nécessaire de rechercher la meilleure
couleur pour chaque instruction.

Au maximum, six groupes sont traités après le comptage
initial des couleurs.

Fonction : `greedy_distance_v2()`.

### V3 — Parcours direct des groupes

Depuis un point rouge, l'ordre de consommation des
couleurs imposé par la stratégie gloutonne est toujours :

```text
Rouge → Violet → Bleu → Vert → Jaune → Orange
```

Les couleurs absentes sont ignorées.

Cet ordre peut être représenté directement :

```rust
const GREEDY_ORDER: [usize; 6] = [0, 5, 4, 3, 2, 1];
```

La recherche de la meilleure couleur devient inutile.

Après le comptage des occurrences, il suffit de parcourir
les groupes dans cet ordre et de calculer leur distance.

Fonction : `greedy_distance_v3()`.

### V4 — Formule mathématique directe

La dernière optimisation supprime également le comptage
des occurrences de chaque couleur.

#### Distance maximale théorique

Chaque instruction permet un déplacement maximal de
six unités.

Pour n instructions :

```text
Dmax = 6 × n
```

#### Perte liée aux changements de couleur

Les répétitions d'une même couleur ne provoquent
aucune perte par rapport à cette distance maximale.

En revanche, les changements de couleur entraînent
une perte comprise entre 1 et 5 unités.

Comme les couleurs sont consommées dans l'ordre inverse
du cycle, ces pertes se compensent dans une somme
télescopique.

Par exemple, avec les couleurs rouge, violet, bleu,
jaune et orange :

| Transition | Distance | Perte |
|---|---:|---:|
| Rouge → Violet | 5 | 1 |
| Violet → Bleu | 5 | 1 |
| Bleu → Jaune | 4 | 2 |
| Jaune → Orange | 5 | 1 |
| **Total** | | **5** |

La perte totale dépend uniquement de la dernière
couleur non rouge visitée.

Si m représente le plus petit indice non nul présent
dans le programme :

```text
D = 6 × n - (6 - m)
```

En l'absence de couleur non rouge, la perte est nulle.

L'implémentation utilise la valeur sentinelle 6 pour
représenter cette absence.

| Dernière couleur | Indice | Perte totale |
|---|---:|---:|
| Aucune couleur non rouge | 6 (sentinelle) | 0 |
| Violet | 5 | 1 |
| Bleu | 4 | 2 |
| Vert | 3 | 3 |
| Jaune | 2 | 4 |
| Orange | 1 | 5 |

La solution ne nécessite donc que deux informations :

- Le nombre total d'instructions.
- Le plus petit indice de couleur non rouge.

Le parcours du programme permet également de vérifier
la validité de toutes les instructions.

Le calcul final utilise un entier `u128` pour éviter
un dépassement intermédiaire, puis une conversion
vérifiée vers `u64`.

Fonction : `greedy_distance_v4()`.

### Application aux données personnelles

Le programme contient 906 instructions.

La couleur orange est présente. Son indice est 1.

```text
Distance maximale = 906 × 6
                  = 5436

Perte totale      = 6 - 1
                  = 5

Distance finale   = 5436 - 5
                  = 5431
```

La distance obtenue représente 99,91 % de la distance
maximale théorique.

**Deuxième étoile validée. ⭐**

## 5. Complexité algorithmique

Soit n le nombre d'instructions.

Le nombre de couleurs est constant et égal à six.

| Version | Temps P1 | Mémoire P1 | Temps P2 | Mémoire P2 |
|---|---|---|---|---|
| V1 | O(n) | O(1) | O(n) | O(1) |
| V2 | O(n) | O(1) | O(n) | O(1) |
| V3 | O(n) | O(1) | O(n) | O(1) |
| V4 | O(n) | O(1) | O(n) | O(1) |

La mémoire indiquée correspond à la mémoire auxiliaire,
hors données d'entrée et résultat.

Toutes les versions possèdent les mêmes complexités
asymptotiques.

Les optimisations réduisent principalement :

- Le nombre d'opérations par instruction.
- Les recherches répétées.
- Les calculs modulaires.
- Les accès aux structures intermédiaires.

La V4 nécessite toujours un parcours des données afin
de vérifier les instructions et d'extraire les
informations nécessaires.

## 6. Performances

### Environnement

- Rust 1.100.1.
- Édition Rust 2024.
- Exécution dans Docker.
- Compilation en mode Release.
- Bibliothèque standard uniquement.
- Programme personnel de 906 instructions.

### Benchmarks standards intermédiaires

100 exécutions par partie.

| Version | Médiane P1 | Médiane P2 |
|---|---:|---:|
| V1 | 2,114 µs | 11,205 µs |
| V2 | 1,341 µs | 3,649 µs |
| V4 | 0,792 µs | 2,623 µs |

Ces mesures incluent les fonctions publiques du runner.

Elles sont conservées à titre historique et ne sont
pas utilisées pour calculer les gains définitifs.

### Benchmark comparatif avancé

Le benchmark dédié compare directement les fonctions
numériques des quatre versions.

Méthodologie :

- Trois campagnes par partie.
- 100 préchauffages par version et par campagne.
- 1000 mesures par version et par campagne.
- Rotation de l'ordre de passage des versions.
- Utilisation de `black_box()`.
- Vérification des résultats hors chronométrage.
- Exclusion de la lecture des fichiers.
- Exclusion de la conversion finale en chaîne.
- Médiane des trois médianes comme temps de référence.

Cela représente 24 000 mesures chronométrées et
2400 préchauffages pour les deux parties.

Commande :

```sh
docker compose run --rm aoc cargo test \
    --release \
    benchmark_day02_versions \
    -- \
    --ignored \
    --nocapture \
    --test-threads=1
```

### Partie 1 — Résultats comparatifs

| Version | Campagne 1 | Campagne 2 | Campagne 3 | Médiane finale |
|---|---:|---:|---:|---:|
| V1 | 2,113 µs | 2,101 µs | 2,150 µs | 2,113 µs |
| V2 | 1,297 µs | 1,298 µs | 1,301 µs | 1,298 µs |
| V3 | 0,941 µs | 0,941 µs | 0,955 µs | 0,941 µs |
| V4 | 0,776 µs | 0,778 µs | 0,838 µs | 0,778 µs |

| Version | Réduction du temps / V1 | Accélération |
|---|---:|---:|
| V1 | 0 % | ×1,00 |
| V2 | 38,57 % | ×1,63 |
| V3 | 55,47 % | ×2,25 |
| **V4** | **63,18 %** | **×2,72** |

```text
V1  ████████████████████  2,113 µs
V2  ████████████          1,298 µs
V3  █████████             0,941 µs
V4  ███████               0,778 µs
```

### Partie 2 — Résultats comparatifs

| Version | Campagne 1 | Campagne 2 | Campagne 3 | Médiane finale |
|---|---:|---:|---:|---:|
| V1 | 11,152 µs | 11,088 µs | 11,149 µs | 11,149 µs |
| V2 | 3,019 µs | 3,081 µs | 3,080 µs | 3,080 µs |
| V3 | 2,933 µs | 3,041 µs | 2,956 µs | 2,956 µs |
| V4 | 2,061 µs | 2,111 µs | 2,055 µs | 2,061 µs |

| Version | Réduction du temps / V1 | Accélération |
|---|---:|---:|
| V1 | 0 % | ×1,00 |
| V2 | 72,37 % | ×3,62 |
| V3 | 73,49 % | ×3,77 |
| **V4** | **81,51 %** | **×5,41** |

```text
V1  ████████████████████  11,149 µs
V2  ██████                 3,080 µs
V3  █████                  2,956 µs
V4  ████                   2,061 µs
```

### Bilan cumulé

| Version | Partie 1 | Partie 2 | Somme des médianes |
|---|---:|---:|---:|
| V1 | 2,113 µs | 11,149 µs | 13,262 µs |
| V2 | 1,298 µs | 3,080 µs | 4,378 µs |
| V3 | 0,941 µs | 2,956 µs | 3,897 µs |
| **V4** | **0,778 µs** | **2,061 µs** | **2,839 µs** |

**Réduction cumulée : 78,59 %.**

**Accélération cumulée : ×4,67.**

La somme des médianes est un indicateur synthétique.
Elle ne représente pas une mesure directe du temps
d'exécution complet du programme.

### Choix définitif

La V4 est retenue pour les deux parties.

Les versions V1, V2 et V3 restent disponibles dans
les tests grâce à `#[cfg(test)]`.

Les temps de référence proviennent du dernier benchmark
comparatif validé.

Ces mesures restent dépendantes de la machine, de la
charge système et des conditions d'exécution.

## 7. Tests et robustesse

### Couverture fonctionnelle

Les tests vérifient notamment :

- Les exemples officiels des deux parties.
- Les résultats personnels.
- Les déplacements entre toutes les couleurs.
- Les 36 entrées de la table des distances.
- Les répétitions d'une même couleur.
- Les franchissements des frontières du cycle.
- Les programmes vides.
- Les espaces et retours à la ligne périphériques.
- Le rejet des instructions invalides.
- Le rejet des espaces internes.
- Le rejet des caractères non ASCII.
- Les programmes de 10 000 instructions.
- Les six valeurs possibles de perte en partie 2.
- Les 64 sous-ensembles de couleurs.

### Tests exhaustifs

Toutes les combinaisons de couleurs pour des programmes
de longueur comprise entre 0 et 6 sont générées.

```text
6⁰ + 6¹ + 6² + 6³ + 6⁴ + 6⁵ + 6⁶
= 55 987 programmes
```

Pour chaque programme, les résultats des versions
V2, V3 et V4 sont comparés à ceux de la V1,
pour les deux parties.

Ces tests permettent de vérifier systématiquement
l'équivalence des différentes implémentations sur
les programmes courts.

### Sécurité numérique

Les implémentations utilisent notamment :

- `checked_add()` pour les additions vérifiées.
- `checked_mul()` pour les multiplications vérifiées.
- `u64::try_from()` pour les conversions vérifiées.
- `u128` pour éviter un dépassement intermédiaire
  dans la formule finale de la partie 2.

### Bilan des tests

| Indicateur | Résultat |
|---|---:|
| Tests fonctionnels du jour 02 | 56/56 |
| Tests fonctionnels du projet | 109/109 |
| Tests échoués | 0 |
| Benchmarks facultatifs du projet | 2 |
| Avertissements Clippy | 0 |
| Dépendances externes | 0 |

## 8. Notions Rust découvertes ou approfondies

| Notion | Application |
|---|---|
| `bytes()` | Parcours efficace des instructions ASCII |
| Littéraux `b'r'` | Représentation des caractères ASCII |
| `match` | Conversion des couleurs en indices |
| Tableaux fixes | Représentation du cycle et des compteurs |
| Tableaux multidimensionnels | Table précalculée des distances |
| `Option<T>` | Représentation d'une couleur éventuellement absente |
| `let Some(...) else` | Gestion de la fin de la sélection gloutonne |
| `Result<T, E>` | Propagation des erreurs |
| `checked_add()` | Addition sécurisée |
| `checked_mul()` | Multiplication sécurisée |
| `u128` | Calcul intermédiaire de grande capacité |
| `try_from()` | Conversion numérique vérifiée |
| `min()` | Recherche du plus petit indice |
| `#[cfg(test)]` | Conservation des versions historiques |
| `#[ignore]` | Benchmarks facultatifs |
| Pointeurs de fonctions | Comparaison des implémentations |
| `black_box()` | Limitation de certaines optimisations du compilateur |
| `iter_mut()` | Modification des mesures |
| `map()` sur un tableau | Extraction des médianes |
| `Instant` et `Duration` | Mesures de performance |

## 9. Notions algorithmiques découvertes

- Simulation d'un système cyclique.
- Arithmétique modulaire.
- Tables de correspondance précalculées.
- Algorithmes gloutons.
- Regroupement des opérations identiques.
- Sommes télescopiques.
- Transformation d'une simulation en formule mathématique.
- Optimisation des constantes multiplicatives.
- Génération exhaustive de cas de test.

## 10. Pistes d'amélioration

Les performances actuelles sont largement suffisantes
pour les données de l'exercice.

Quelques pistes pourraient néanmoins être étudiées :

- Mutualiser la validation des instructions.
- Améliorer les messages d'erreur pour les caractères
  Unicode invalides.
- Comparer différentes méthodes de conversion ASCII.
- Étudier la vectorisation du parcours des données.
- Tester les performances sur des programmes beaucoup
  plus volumineux.
- Mutualiser certaines fonctions de benchmark avancé.
- Équilibrer davantage l'ordre de passage des versions
  en utilisant quatre campagnes.

Ces pistes ne sont pas nécessaires à la résolution
de l'exercice.

La priorité reste la lisibilité, la robustesse et
la compréhension des algorithmes.

## 11. Bilan final

| Indicateur | Résultat |
|---|---|
| Partie 1 | 3270 ⭐ |
| Partie 2 | 5431 ⭐ |
| Version finale P1 | V4 — Comptage des cycles |
| Version finale P2 | V4 — Formule directe |
| Performance P1 | 778 ns |
| Performance P2 | 2,061 µs |
| Accélération P1 | ×2,72 |
| Accélération P2 | ×5,41 |
| Complexité temporelle | O(n) |
| Complexité mémoire auxiliaire | O(1) |
| Tests fonctionnels | 56/56 |
| Programmes testés exhaustivement | 55 987 |
| Avertissements Clippy | 0 |
| Étoiles | 2/2 |

### Conclusion

Cette deuxième journée illustre l'intérêt de ne pas
se limiter à la première solution fonctionnelle.

L'étude des propriétés mathématiques du problème
a permis de remplacer les simulations initiales
par des calculs beaucoup plus directs.

Les deux solutions finales sont linéaires, utilisent
une quantité constante de mémoire auxiliaire et
conservent la validation des données.

Les anciennes implémentations restent disponibles
pour comprendre les différentes étapes de résolution,
vérifier leur équivalence et comparer leurs performances.

`████████████████████` **100 % — Journée terminée ⭐⭐**
