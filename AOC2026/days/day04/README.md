# Jour 04 — Perilous Pier

> Le quai périlleux — Recherche de périodes minimales
> dans des codes-barres partiellement illisibles.

[Énoncé officiel](https://adventofcode.com/2026/day/4)

## Progression

`████████████████████` **100 %**

- [x] Traduction
- [x] Analyse des données
- [x] Partie 1
- [x] Partie 2
- [x] Tests
- [x] Optimisation
- [x] Benchmarks comparatifs
- [x] Documentation

## Résumé

| Indicateur | Partie 1 | Partie 2 |
|---|---:|---:|
| Exemple officiel | 16 | 16 |
| Réponse personnelle | 8027 | 1696 |
| Version retenue | V5 | V5 |
| Médiane comparative consolidée | 227,862 µs | 187,606 µs |
| Médiane du benchmark CLI final | 194,031 µs | 172,576 µs |

Les deux parties utilisent un solveur hybride spécialisé
selon la longueur du code-barres.

## 1. Énoncé traduit

### Partie 1

Le train, qui ne cesse de s'agrandir, ralentit progressivement jusqu'à s'arrêter près d'un ensemble de conteneurs maritimes dans le port top secret du pôle Nord. Bien que ces conteneurs renferment certainement de nombreuses choses utiles, les Elfes recherchent spécifiquement une cargaison de paraboles.

Les conteneurs sont habituellement bien organisés, mais les récentes conditions météorologiques ont quelque peu perturbé leur rangement. Même leurs codes-barres ont été trop endommagés pour être correctement lus !

Tu vas devoir réparer les codes-barres des conteneurs avant de pouvoir retrouver les paraboles. Alors que tu t'apprêtes à dresser la liste de tous les codes-barres existants, l'un des Elfes semble avoir anticipé la situation et a déjà préparé cette liste pour toi : ce sont tes données d'entrée.

Chaque ligne de texte représente un code-barres. Les codes-barres sont constitués d'une liste ordonnée de six couleurs possibles :

- Rouge (`r`)
- Orange (`o`)
- Jaune (`y`)
- Vert (`g`)
- Bleu (`b`)
- Violet (`v`)

Cependant, aucun des codes-barres n'est en bon état et certaines parties sont complètement illisibles. Lorsqu'une couleur ne peut pas être déterminée, elle est remplacée par un point d'interrogation (`?`).

Par exemple :

```
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
```

En raison des dégâts, tous les codes-barres doivent être réimprimés. Une imprimante de codes-barres est disponible, mais son utilisation est payante à cause d'un contrat de licence dont personne ne se souvient vraiment.

Étrangement, l'imprimante facture chaque instruction, et non la longueur du code-barres imprimé.

Chaque instruction correspond à une couleur. Lorsque tu appuies sur « Imprimer », l'imprimante répète la liste des instructions jusqu'à obtenir un code-barres de la longueur souhaitée.

Une fois le code-barres imprimé, la mémoire de l'imprimante est automatiquement effacée. Il est donc impossible de réutiliser les instructions entre plusieurs codes-barres.

Pour produire le code-barres `rgbrgbrgbr`, tu pourrais fournir les instructions `rgbrgbrgbr`, mais cela serait inutilement coûteux.

Il faut plutôt fournir la séquence d'instructions la plus courte possible.

En fournissant uniquement `rgb`, l'imprimante répétera cette séquence jusqu'à atteindre la longueur souhaitée, produisant exactement `rgbrgbrgbr`. Les couleurs supplémentaires seront automatiquement tronquées.

Le nombre minimal d'instructions est donc de **3**.

Le code-barres suivant, `?rv`, contient une couleur illisible. Ces couleurs n'étaient probablement pas importantes, tu peux donc demander à l'imprimante de produire n'importe quelle couleur à ces positions.

Bien que les instructions `orv` permettent de respecter les deux couleurs connues, il est possible de faire mieux : les instructions `vr` ne coûtent que **2** et produisent `vrv`.

Le code-barres `o??v???y` nécessite au minimum **5** instructions, par exemple `ovyvo`, produisant `ovyvoovy`.

Le code-barres `??bg?v??` nécessite au minimum **4** instructions. Une solution possible est `bvbg`, produisant `bvbgbvbg`.

Le code-barres `??b?????` nécessite une seule instruction, `b`, produisant `bbbbbbbb`.

Le code-barres entièrement illisible `???` peut être remplacé par n'importe quelle couleur. Le nombre minimal d'instructions est donc de **1**, par exemple `r`, produisant `rrr`.

Dans cet exemple, le nombre total d'instructions nécessaires pour reproduire tous les codes-barres est donc de **16** :

3 + 2 + 5 + 4 + 1 + 1 = 16.

Détermine le nombre minimal d'instructions nécessaires pour réimprimer chaque code-barres de la liste.

**Quel est le nombre total d'instructions nécessaires ?**

### Partie 2

Tu transmets les instructions de l'imprimante de codes-barres aux Elfes, mais il semble qu'il y ait eu un malentendu.

Le document qu'ils t'ont donné n'était pas une liste de codes-barres : il s'agissait d'un seul et unique code-barres !

Ils ne savent pas vraiment comment tous ces retours à la ligne aléatoires se sont retrouvés dans le document.

Commence par supprimer tous les retours à la ligne du document. Tu obtiendras ainsi le véritable code-barres, particulièrement long, qui doit être réimprimé.

Par exemple, supposons que le document initial soit le suivant :

```
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
```

En supprimant les espaces superflus et les retours à la ligne, tu obtiens ce long code-barres :

```
rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r
```

Tu dois toujours trouver la séquence d'instructions la plus courte permettant à l'imprimante de reproduire le code-barres.

Dans cet exemple, cela nécessite un minimum de **16 instructions**, telles que :

```
rrovbrgogryybvro
```

**Quel est le nombre minimal d'instructions nécessaires pour réimprimer cet unique code-barres gigantesque ?**

## 2. Analyse des données

### 2.1 — Caractéristiques du fichier personnel

| Indicateur | Valeur |
|---|---:|
| Nombre de codes-barres | 4053 |
| Nombre total de caractères | 20000 |
| Couleurs connues | 6667 |
| Couleurs inconnues | 13333 |
| Proportion inconnue | 66,665 % |
| Longueur minimale | 2 |
| Longueur maximale | 8 |
| Longueur moyenne | 4,93 |
| Nombre de couleurs possibles | 6 |

### 2.2 — Distribution des longueurs

| Longueur | Nombre de codes-barres |
|---:|---:|
| 2 | 608 |
| 3 | 606 |
| 4 | 569 |
| 5 | 598 |
| 6 | 547 |
| 7 | 582 |
| 8 | 543 |
| **Total** | **4053** |

### 2.3 — Distribution des couleurs

| Couleur | Caractère | Occurrences |
|---|---|---:|
| Rouge | r | 1128 |
| Orange | o | 1094 |
| Jaune | y | 1167 |
| Vert | g | 1074 |
| Bleu | b | 1071 |
| Violet | v | 1133 |
| Inconnue | ? | 13333 |
| **Total** | | **20000** |

Ces données suggèrent deux stratégies différentes :

- Partie 1 : traiter efficacement de nombreux petits codes-barres.
- Partie 2 : traiter efficacement un unique code-barres très long.

## 3. Modélisation mathématique

### 3.1 — Définition d'une période

Soit un code-barres de longueur n et une période candidate p.

Chaque position i correspond à l'instruction :

```text
i modulo p
```

Deux couleurs connues situées aux positions i et j doivent
être identiques si :

```text
i modulo p = j modulo p
```

Ce qui équivaut à :

```text
(j - i) modulo p = 0
```

### 3.2 — Gestion des couleurs inconnues

Le caractère `?` n'impose aucune contrainte.

Il peut être remplacé par n'importe quelle couleur compatible
avec les autres positions associées à la même instruction.

Cependant, une couleur inconnue ne supprime pas une contrainte
déjà imposée par une couleur connue.

Exemple :

```text
r?b
```

- Période 1 : invalide.
- Période 2 : invalide, car r et b partagent une instruction.
- Période 3 : valide.

La période minimale est donc 3.

### 3.3 — Distances incompatibles

Lorsque deux couleurs connues différentes sont séparées
par une distance d, toutes les périodes divisant d sont invalides.

Exemple :

```text
r?????b
```

La distance entre r et b est 6.

Les périodes interdites sont les diviseurs de 6 :

```text
1, 2, 3, 6
```

La première période autorisée est 4.

Cette propriété constitue la base des versions V3, V4 et V5.

### 3.4 — Garantie de minimalité

Les périodes candidates sont examinées dans l'ordre croissant,
ou représentées dans un masque de périodes interdites.

La première période compatible est nécessairement minimale.

Une période égale à la longueur du code-barres est toujours
possible pour une entrée non vide et valide.

La période ne doit pas nécessairement diviser la longueur totale :
l'imprimante peut tronquer la dernière répétition.

## 4. Partie 1 — Codes-barres indépendants

### Démarche

Chaque ligne non vide est traitée indépendamment.

Pour chaque code-barres :

1. Valider les caractères.
2. Déterminer les périodes incompatibles.
3. Identifier la plus petite période valide.
4. Ajouter cette période au résultat global.

### Exemple officiel

| Code-barres | Instructions minimales |
|---|---:|
| rgbrgbrgbr | 3 |
| ?rv | 2 |
| o??v???y | 5 |
| ??bg?v?? | 4 |
| ??b????? | 1 |
| ??? | 1 |
| **Total** | **16** |

### Distribution des périodes personnelles

| Période minimale | Occurrences | Contribution |
|---:|---:|---:|
| 1 | 2246 | 2246 |
| 2 | 655 | 1310 |
| 3 | 578 | 1734 |
| 4 | 286 | 1144 |
| 5 | 189 | 945 |
| 6 | 55 | 330 |
| 7 | 34 | 238 |
| 8 | 10 | 80 |
| **Total** | **4053** | **8027** |

### Solution définitive

```rust
pub fn part1(input: &str) -> Result<String, String> {
    total_instructions_v5(input).map(|result| result.to_string())
}
```

La V5 utilise un solveur spécialisé pour les codes-barres
de longueur inférieure ou égale à 64 caractères.

Toutes les lignes du fichier personnel bénéficient donc
de cette spécialisation.

**Résultat personnel : 8027.**

## 5. Partie 2 — Code-barres unique

### Démarche

Les retours à la ligne et les espaces périphériques sont supprimés.

Les lignes sont concaténées pour former un unique code-barres.

Les contraintes peuvent désormais traverser les anciennes
frontières entre les lignes.

Le problème mathématique reste identique à celui de la partie 1,
mais la taille des données impose une autre stratégie.

### Exemple officiel

| Indicateur | Valeur |
|---|---:|
| Longueur concaténée | 70 |
| Période minimale | 16 |

Une séquence compatible est :

```text
rrovbrgogryybvro
```

### Données personnelles

| Indicateur | Valeur |
|---|---:|
| Longueur concaténée | 20000 |
| Période minimale | 1696 |
| Instructions économisées | 18304 |
| Réduction du nombre d'instructions | 91,52 % |

### Solution définitive

```rust
pub fn part2(input: &str) -> Result<String, String> {
    giant_barcode_v5(input).map(|result| result.to_string())
}
```

La longueur dépasse 64 caractères.

La V5 sélectionne donc son solveur utilisant des masques binaires
répartis sur plusieurs mots de 64 bits.

**Résultat personnel : 1696.**

## 6. Évolution des algorithmes

### V1 — Tableau dynamique de contraintes

Pour chaque période candidate, un tableau représente
les instructions de l'imprimante.

Chaque couleur connue impose une valeur à l'indice i modulo p.

Une contradiction entraîne le rejet immédiat de la période.

Avantages :

- Algorithme simple à comprendre.
- Bonne solution de référence.
- Validation directe des contraintes.

Limites :

- Allocations répétées.
- Parcours répétés des caractères inconnus.
- Coût croissant pour les codes-barres longs.

### V2 — Contraintes et marqueurs de génération

Les positions connues sont extraites une seule fois.

Un tableau de contraintes réutilisable est associé à des
marqueurs de génération permettant d'éviter sa réinitialisation
complète à chaque période.

Avantages :

- Ignore les caractères inconnus pendant la recherche.
- Réduit les allocations répétées.
- Améliore sensiblement la partie 2.

Limites :

- Calculs modulo répétés.
- Initialisation peu rentable pour les petits codes-barres.

### V3 — Distances incompatibles

Toutes les paires de couleurs connues différentes sont examinées.

Leurs distances sont enregistrées dans un tableau booléen.

Une période est valide si aucun de ses multiples ne correspond
à une distance incompatible.

Avantages :

- Exploitation directe de la propriété mathématique.
- Séparation entre les conflits et la recherche de période.

Limites :

- Nombre quadratique de paires.
- 22221111 paires potentielles pour 6667 couleurs connues.
- Performances nettement inférieures sur la partie 2.

Cette version reste intéressante comme expérimentation
algorithmique, malgré ses performances.

### V4 — Masques binaires et cache des distances

Le code-barres est représenté par quatre ensembles de bits :

- Un masque indiquant les positions connues.
- Trois plans binaires encodant les six couleurs.

| Couleur | Code binaire |
|---|---|
| Rouge | 000 |
| Orange | 001 |
| Jaune | 010 |
| Vert | 011 |
| Bleu | 100 |
| Violet | 101 |

Pour une distance donnée :

1. Décaler les masques.
2. Identifier les positions connues communes.
3. Comparer les trois plans de couleurs avec XOR.
4. Détecter les différences sur les positions connues.

Le résultat est mémorisé dans un cache :

| État | Signification |
|---:|---|
| 0 | Distance non évaluée |
| 1 | Distance compatible |
| 2 | Distance incompatible |

Avantages :

- Comparaison de plusieurs positions simultanément.
- Évite de recalculer une distance déjà évaluée.
- Excellentes performances pour les codes-barres longs.

Limites :

- Coût d'initialisation important pour les petits codes-barres.
- Allocation supplémentaire pour le cache.

### V5 — Solveur hybride spécialisé

La V5 sélectionne une stratégie selon la longueur du code-barres.

#### Petits codes-barres : longueur <= 64

Un masque u64 représente les périodes interdites.

Le bit p - 1 représente la période p.

Une table de masques de diviseurs est précalculée à la compilation.

Pour chaque paire de couleurs incompatibles, les périodes
divisant leur distance sont ajoutées au masque des interdictions.

La première période non interdite est obtenue grâce
aux opérations binaires et à trailing_zeros().

Cette stratégie évite les allocations dynamiques nécessaires
aux versions précédentes pour la recherche de période.

#### Grands codes-barres : longueur > 64

La représentation binaire de la V4 est conservée.

La recherche est effectuée sans le tableau de cache des distances.

Ce choix réduit la mémoire auxiliaire, mais peut entraîner
des recalculs dans certaines configurations.

#### Sélection définitive

| Partie | Version retenue |
|---|---|
| Partie 1 | V5 |
| Partie 2 | V5 |

Les versions V1 à V4 sont conservées sous #[cfg(test)]
pour les comparaisons et les tests de non-régression.

## 7. Complexité algorithmique

### Notations

- n : longueur d'un code-barres.
- N : nombre de codes-barres.
- L : longueur maximale d'un code-barres.
- k : nombre de couleurs connues.
- p : période minimale.
- B : nombre de mots de 64 bits, ceil(n / 64).
- D : nombre de distances distinctes évaluées.

### Complexités par code-barres

| Version | Temps — borne supérieure | Mémoire auxiliaire |
|---|---|---|
| V1 | O(n × p) | O(n) |
| V2 | O(n + k × p) | O(n + k) |
| V3 | O(n + k² + n log n) | O(n + k) |
| V4 | O(n + D × B + n log n) | O(n + B) |
| V5 courte | O(n²) | O(1) |
| V5 longue | O(n + B × n log n) | O(B) |

Les bornes indiquées sont des majorants.

Les rejets anticipés réduisent souvent considérablement
le nombre réel d'opérations.

Pour la V5 courte, n est limité à 64 caractères.
La table précalculée possède une taille constante.

### Complexité des solutions définitives

| Partie | Temps | Mémoire auxiliaire |
|---|---|---|
| Partie 1, lignes <= 64 | O(N × L²) | O(1) |
| Partie 2, code-barres long | O(n + B × n log n) | O(n + B) |

La mémoire de la partie 2 inclut ici la chaîne concaténée.

Pour des lignes dépassant 64 caractères en partie 1,
la V5 utilise également son solveur long.

### Comparaison mémoire V4 / V5

Pour le code-barres personnel de 20000 caractères :

```text
B = ceil(20000 / 64) = 313 mots
```

| Structure | V4 | V5 |
|---|---:|---:|
| Quatre masques binaires | 10016 octets | 10016 octets |
| Cache des distances | 20000 octets | 0 octet |
| **Total principal** | **30016 octets** | **10016 octets** |

Ces valeurs représentent les tableaux principaux du solveur,
hors chaîne concaténée, métadonnées et autres allocations.

La suppression du cache réduit leur taille de 66,63 %.

La V4 conserve toutefois un avantage théorique dans le pire cas,
puisqu'une distance déjà calculée n'est pas réévaluée.

## 8. Performances

### 8.1 — Benchmark initial V1

Partie 1, 100 exécutions :

| Mesure | Temps |
|---|---:|
| Minimum | 245,503 µs |
| Moyenne | 284,427 µs |
| Médiane | 284,255 µs |
| Maximum | 351,281 µs |

Ce benchmark initial est conservé comme référence historique.

### 8.2 — Méthodologie comparative

Les cinq versions sont comparées en mode Release,
avec les données personnelles.

Chaque série comprend :

- 3 campagnes par partie.
- 100 échauffements par version et par campagne.
- 1000 mesures par version et par campagne.
- Rotation de l'ordre des versions.
- Utilisation de std::hint::black_box.
- Vérification de la cohérence des résultats.
- Calcul des statistiques et des médianes.

Deux séries complètes ont été réalisées.

| Indicateur | Valeur |
|---|---:|
| Versions | 5 |
| Parties | 2 |
| Séries | 2 |
| Campagnes par partie | 6 |
| Mesures chronométrées | 60000 |
| Échauffements | 6000 |
| Durée série 1 | 115,55 s |
| Durée série 2 | 110,14 s |
| Durée totale | 225,69 s |

Commande :

```bash
docker compose run --rm aoc cargo test --release benchmark_day04_versions -- --ignored --nocapture --test-threads=1
```

### 8.3 — Première série

Médianes des trois campagnes, en microsecondes.

| Version | Partie 1 | Partie 2 |
|---|---:|---:|
| V1 | 368,057 | 1658,116 |
| V2 | 369,864 | 961,826 |
| V3 | 405,491 | 29462,925 |
| V4 | 981,088 | 188,272 |
| V5 | **233,310** | 188,717 |

La V5 remporte les trois campagnes de la partie 1.

La V4 remporte deux campagnes sur trois en partie 2,
avec un avantage médian inférieur à 1 %.

### 8.4 — Deuxième série

| Version | Partie 1 | Partie 2 |
|---|---:|---:|
| V1 | 345,582 | 1536,685 |
| V2 | 335,631 | 893,742 |
| V3 | 381,559 | 28014,834 |
| V4 | 921,553 | 187,753 |
| V5 | **219,172** | **186,655** |

La V5 remporte les trois campagnes des deux parties.

### 8.5 — Résultats consolidés

Les valeurs de référence sont les médianes des six médianes
de campagne, et non les médianes des 6000 mesures regroupées.

| Version | Partie 1 (µs) | Partie 2 (µs) |
|---|---:|---:|
| V1 | 347,502 | 1641,186 |
| V2 | 335,939 | 941,474 |
| V3 | 383,855 | 29064,397 |
| V4 | 949,438 | 188,166 |
| V5 | **228,164** | **187,606** |

### 8.6 — Gains de la V5

| Indicateur | Partie 1 | Partie 2 |
|---|---:|---:|
| Référence V1 | 347,503 µs | 1641,186 µs |
| Version V5 | 227,862 µs | 187,606 µs |
| Réduction du temps | 34,43 % | 88,57 % |
| Accélération | ×1,53 | ×8,75 |

Bilan indicatif combiné :

| Indicateur | Valeur |
|---|---:|
| Somme des médianes V1 | 1988,689 µs |
| Somme des médianes V5 | 415,468 µs |
| Réduction globale | 79,11 % |
| Accélération globale | ×4,79 |

La somme des médianes ne constitue pas une mesure directe
de l'exécution combinée des deux parties.

### 8.7 — Justification du choix final

En partie 1, la V5 remporte les six campagnes.

En partie 2 :

- V4 : deux campagnes remportées.
- V5 : quatre campagnes remportées.
- Écart consolidé : environ 560 ns, soit 0,30 %.

Cet écart ne permet pas de démontrer une supériorité
statistiquement significative de la V5.

La V5 est retenue pour sa spécialisation selon la longueur,
ses performances comparables et sa mémoire auxiliaire réduite.

### 8.8 — Benchmark standard final

Commande :

```bash
./aoc -d 4 -b
```

| Mesure | Partie 1 | Partie 2 |
|---|---:|---:|
| Exécutions | 100 | 100 |
| Minimum | 162,780 µs | 148,770 µs |
| Moyenne | 196,338 µs | 177,841 µs |
| Médiane | 194,031 µs | 172,576 µs |
| Maximum | 264,439 µs | 240,366 µs |

Temps de lecture du fichier : 16,712 µs.

Les performances des deux parties sont classées excellentes
selon les objectifs internes du projet.

Les valeurs du benchmark CLI et du benchmark comparatif
sont conservées séparément.

## 9. Tests et robustesse

### Couverture

| Catégorie | Tests fonctionnels |
|---|---:|
| Infrastructure | 31 |
| Jour 01 | 31 |
| Jour 02 | 56 |
| Jour 03 | 119 |
| Jour 04 | 129 |
| **Total** | **366** |

Quatre benchmarks facultatifs sont également enregistrés.

### Comparaisons exhaustives

Les cinq versions sont comparées sur tous les codes-barres
possibles de longueur 1 à 6, avec un alphabet de sept caractères.

```text
7¹ + 7² + 7³ + 7⁴ + 7⁵ + 7⁶ = 137256
```

Cette comparaison complète les tests des exemples officiels
et des données personnelles.

### Cas particuliers vérifiés

- Code-barres vide.
- Entrée vide ou composée de lignes blanches.
- Caractères invalides et non ASCII.
- Couleurs inconnues.
- Couleurs identiques.
- Couleurs incompatibles.
- Périodes ne divisant pas la longueur.
- Contraintes traversant les retours à la ligne.
- Fins de ligne Windows.
- Frontières des mots de 64 bits.
- Longueurs proches de 64 et 65 caractères.
- Codes-barres longs.
- Cohérence des cinq versions.

### Validation finale

| Vérification | Résultat |
|---|---|
| Tests fonctionnels | 366/366 |
| Tests échoués | 0 |
| Benchmarks facultatifs | 4 |
| Durée des tests classiques | 2,24 s |
| Rustfmt | OK |
| Clippy | OK |
| Dépendances externes | 0 |

## 10. Notions Rust découvertes ou approfondies

| Notion | Application |
|---|---|
| u64 | Représentation compacte de 64 bits |
| Opérateur AND (&) | Intersection des masques |
| Opérateur OR | Accumulation des contraintes |
| Opérateur XOR (^) | Détection des différences |
| Opérateur NOT (!) | Inversion des périodes interdites |
| Décalages binaires | Comparaison des positions distantes |
| trailing_zeros() | Recherche du premier bit disponible |
| const fn | Précalcul à la compilation |
| div_ceil() | Calcul du nombre de mots nécessaires |
| std::array::from_fn | Initialisation des plans binaires |
| Vec | Stockage dynamique des grands masques |
| checked_add() | Protection contre les dépassements |
| Result | Propagation des erreurs |
| cfg(test) | Isolation des versions expérimentales |
| black_box() | Limitation des optimisations du benchmark |

## 11. Évolution de l'infrastructure — V0.2

Le jour 04 a révélé une limitation de la CLI initiale.

Les deux parties possèdent des exemples officiels différents.

La V0.2 introduit la sélection automatique des fichiers
d'exemple spécifiques à chaque partie.

| Partie | Fichier utilisé |
|---|---|
| Partie 1 | example.txt |
| Partie 2 | example_part2.txt |
| Données personnelles | input.txt |

Cette évolution bénéficie également aux futures journées.

Elle est indépendante des optimisations algorithmiques
du jour 04.

## 12. Enseignements

- Un algorithme plus complexe n'est pas nécessairement plus rapide.
- Les allocations peuvent dominer le coût des petits problèmes.
- Les caractéristiques des données influencent le choix du solveur.
- Une propriété mathématique peut permettre plusieurs implémentations.
- Les opérations binaires sont particulièrement adaptées
  aux comparaisons simultanées de nombreuses positions.
- Les benchmarks doivent être répétés avant de départager
  des versions aux performances très proches.
- La mémoire et la maintenabilité constituent également
  des critères de sélection.

## 13. Pistes d'amélioration

- Étudier une spécialisation supplémentaire pour les longueurs <= 8.
- Comparer différents seuils de sélection du solveur hybride.
- Étudier les instructions SIMD sur les grands codes-barres.
- Évaluer un cache partiel des distances incompatibles.
- Comparer les performances sur des données synthétiques
  présentant différentes densités de couleurs connues.
- Comparer ultérieurement les solutions Rust avec Go
  et d'autres langages.

Ces pistes ne sont pas nécessaires pour atteindre les objectifs
actuels du projet.

## Conclusion

Le jour 04 a permis d'expérimenter cinq versions algorithmiques,
depuis la recherche directe de contraintes jusqu'à un solveur
hybride utilisant des opérations binaires.

La V5 est retenue pour les deux parties.

Les réponses personnelles sont 8027 et 1696.

L'optimisation représente une réduction indicative de 79,11 %
de la somme des temps médians par rapport à la première version.

**Statut : développement, tests, optimisation et documentation terminés.**
