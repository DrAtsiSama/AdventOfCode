# Jour 07 — Lava Flows

> Advent of Code 2026 — Rust
>
> Traduction : Coulées de lave

## État de la journée

| Élément | Statut |
|---|---|
| Partie 1 | Solution fonctionnelle |
| Partie 2 | Solution fonctionnelle |
| Version de référence | V1 |
| Tests fonctionnels | 90/90 |
| Optimisations | À venir |
| Dépendances externes | 0 |

---

## Traduction française

### Partie 1

Les elfes arrêtent le train au pied d'un immense volcan.
Un tonneau entier d'incertitude quantique a été enterré
ici sous les cendres et les roches volcaniques pour des
raisons de sécurité.

Pour des raisons de sécurité supplémentaires (et
certainement pas parce que l'elfe chargé d'apporter
la pelle a oublié de l'apporter), les elfes n'ont pas
pris de pelle.

Heureusement, une pelle de secours se trouve à proximité.
Elle peut être retrouvée en suivant les très pratiques
instructions de localisation de la pelle de secours
(les données d'entrée), qu'un des elfes conserve en
permanence, collées à l'intérieur de son chapeau.

Les instructions décrivent un ensemble de positions
en deux dimensions, chacune identifiée par une suite
unique de lettres majuscules.

Les positions sont décrites de trois manières :

- `X is at 123,456` signifie que X se trouve aux
  coordonnées (123,456).
- `Y is -2,+8 from X` signifie que Y se trouve à
  un déplacement (-2,+8) depuis X. Si X se trouve
  en (123,456), Y se trouve en (121,464).
- `Z is between X and Y` signifie que Z se trouve
  exactement à mi-chemin entre X et Y. Avec les
  coordonnées précédentes, Z se trouve en (122,460).

### Exemple officiel

```text
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
```

Pour retrouver la pelle :

1. SHOVEL est entre F et C. F est connue, mais C
   reste inconnue.
2. C dépend de D, dont la position est inconnue.
3. D se trouve entre E et B. E est connue, mais B
   reste inconnue.
4. B dépend de A, qui se trouve en (10606,13707).
   B se trouve donc en (10623,13546).
5. D est le milieu de E et B : (10501,13717).
6. C se trouve alors en (10410,13777).
7. SHOVEL est le milieu de F et C : (10185,13797).

La pelle se trouve donc aux coordonnées :

```text
10185,13797
```

En remettant le document qu'il conservait dans son
chapeau, l'elfe avertit qu'il contient de nombreuses
instructions supplémentaires sans rapport avec la pelle.

**Quelles sont les coordonnées de SHOVEL ?**

### Partie 2

Les elfes retrouvent avec enthousiasme la pelle sous
un tas d'excellentes roches métamorphiques !
Malheureusement, un autre problème survient.

Comme mesure de sécurité supplémentaire, les elfes
ne savent pas non plus où le tonneau d'incertitude
quantique a été enterré.

Heureusement, l'elfe qui a fourni les instructions
se souvient d'un détail important : ils l'ont enterré
sous un gigantesque X.

Consulte de nouveau les instructions de localisation.

**Quelles sont les coordonnées de X ?**

---

## Caractéristiques des données personnelles

| Indicateur | Valeur |
|---|---:|
| Instructions | 834 |
| Positions définies | 650 |
| Variables distinctes, références incluses | 941 |
| Positions absolues | 121 |
| Déplacements relatifs | 353 |
| Calculs de milieux | 360 |
| Positions avec une définition | 473 |
| Positions avec deux définitions | 170 |
| Positions avec trois définitions | 7 |

Certaines positions possèdent plusieurs définitions.
D'autres sont uniquement mentionnées comme références.

Il est donc nécessaire de conserver toutes les
instructions, sans écraser les définitions précédentes.

---

## Partie 1 — Résolution des dépendances

### Principe

Chaque instruction appartient à l'une des trois
variantes suivantes :

```rust
enum Instruction {
    Absolute(Point),
    Relative {
        offset: Point,
        reference: String,
    },
    Between {
        first: String,
        second: String,
    },
}
```

Les instructions sont stockées dans :

```rust
HashMap<String, Vec<Instruction>>
```

Le solveur commence directement par la position SHOVEL
et résout récursivement les positions nécessaires.

### Mémoïsation

Un cache conserve les coordonnées déjà calculées :

```rust
HashMap<String, Point>
```

Un ensemble permet de détecter les dépendances
circulaires :

```rust
HashSet<String>
```

Lorsqu'une définition ne peut pas être résolue,
le moteur essaie les définitions alternatives.

### Calculs

Position absolue :

```text
A = (x,y)
```

Déplacement relatif :

```text
B = A + (dx,dy)
```

Milieu :

```text
C = (A + B) / 2
```

Les additions sont vérifiées et les milieux utilisent
des valeurs intermédiaires i128 pour éviter les
dépassements lors de l'addition de deux i64.

### Complexité

Soit :

- S : taille du texte d'entrée ;
- V : nombre de positions ;
- E : nombre de dépendances ;
- I : nombre d'instructions.

Le parsing possède une complexité moyenne O(S).

Lorsque chaque dépendance est parcourue sans tentatives
infructueuses répétées, la résolution est de complexité
moyenne O(V + E).

La présence de définitions alternatives et de cycles
peut augmenter ce coût, car les échecs ne sont pas
mémorisés définitivement.

La mémoire utilisée est principalement liée au stockage
des instructions, au cache et à la pile de récursion.

### Résultat personnel

```text
16477,15111
```

---

## Partie 2 — Système d'équations linéaires

### Difficulté supplémentaire

La position X ne possède pas de définition directe.

Une résolution récursive classique ne suffit donc pas.

Les instructions doivent être considérées comme des
équations utilisables dans les deux sens.

### Conversion des instructions

Position absolue :

```text
A = (10,20)
```

Déplacement relatif :

```text
B = A + (3,4)

B - A = (3,4)
```

Milieu :

```text
C = (A + B) / 2

2C - A - B = (0,0)
```

Les coefficients sont identiques pour les deux axes.
Les deux coordonnées peuvent donc être calculées
simultanément.

### Exemple personnalisé

L'énoncé de la partie 2 ne fournit pas de nouvel
exemple officiel.

Le fichier example_part2.txt contient donc un exemple
créé pour tester la résolution algébrique :

```text
A is at 10,20
B is between A and X
B is +2,+4 from X
```

Le système correspondant est :

```text
A = (10,20)
2B - A - X = (0,0)
B - X = (2,4)
```

En remplaçant B :

```text
2(X + (2,4)) = A + X

X = A - (4,8)

X = (6,12)
```

### Arithmétique rationnelle exacte

Le moteur algébrique est implémenté dans linear.rs.

Les fractions sont représentées par :

```rust
struct Rational {
    numerator: i128,
    denominator: i128,
}
```

Chaque fraction est simplifiée par le PGCD.

Les opérations sont protégées contre les dépassements
de capacité et les divisions par zéro.

Aucune approximation flottante n'est utilisée.

### Élimination de Gauss creuse

Les équations sont représentées par :

```rust
struct Equation {
    coefficients: BTreeMap<usize, Rational>,
    result: [Rational; 2],
}
```

Seuls les coefficients non nuls sont stockés.

Les équations sont progressivement réduites par
élimination de Gauss.

La variable recherchée est placée en dernière colonne.
Si elle possède un pivot après élimination, sa valeur
est directement déterminée, sans substitution arrière
complète.

Les autres variables peuvent rester indéterminées.

### Complexité

Soit N le nombre de variables et M le nombre
d'équations.

Dans le cas dense, l'élimination de Gauss nécessite
jusqu'à O(M × N²) opérations arithmétiques.

La représentation creuse évite de traiter les
coefficients nuls, mais les équations peuvent se
densifier pendant l'élimination.

Les opérations sur les BTreeMap et les fractions
ajoutent également un coût supplémentaire.

La mémoire peut atteindre O(M × N) dans le cas dense,
mais dépend en pratique du nombre de coefficients
non nuls conservés.

### Résultat personnel

```text
15797,15050
```

---

## Résultats V1

| Données | Partie 1 | Partie 2 |
|---|---|---|
| Exemple | 10185,13797 | 6,12 |
| Personnelles | 16477,15111 | 15797,15050 |

L'exemple P2 est un exemple personnalisé et non un
exemple officiel d'Advent of Code.

---

## Benchmarks intermédiaires V1

Trois campagnes de 100 exécutions ont été réalisées
pour chaque partie avec le CLI en mode release.

Les mesures incluent le parsing et la résolution,
ainsi que la conversion du résultat en String.
La lecture du fichier est exclue.

### Partie 1

Durées en microsecondes.

| Campagne | Minimum | Maximum | Moyenne | Médiane |
|---|---:|---:|---:|---:|
| 1 | 226,914 | 363,796 | 282,324 | 278,689 |
| 2 | 250,505 | 445,155 | 290,122 | 278,851 |
| 3 | 243,812 | 412,064 | 280,914 | 274,338 |

### Partie 2

Durées en millisecondes.

| Campagne | Minimum | Maximum | Moyenne | Médiane |
|---|---:|---:|---:|---:|
| 1 | 1,224 | 2,700 | 1,537 | 1,425 |
| 2 | 1,243 | 1,602 | 1,423 | 1,438 |
| 3 | 1,170 | 1,819 | 1,282 | 1,239 |

### Référence consolidée

Les références correspondent aux médianes des trois
médianes de campagne.

| Version | Partie 1 | Partie 2 | Total indicatif |
|---|---:|---:|---:|
| V1 | 278,689 µs | 1 425 µs | 1 703,689 µs |

Nombre total d'exécutions chronométrées : 600.

---

## Tests fonctionnels

| Catégorie | Tests |
|---|---:|
| Validation des noms | 4 |
| Parsing des coordonnées | 6 |
| Parsing des instructions | 8 |
| Parsing du document | 6 |
| Opérations mathématiques | 8 |
| Résolution récursive | 14 |
| Résultats P1 | 4 |
| Arithmétique rationnelle | 16 |
| Représentation des équations | 4 |
| Résolution algébrique | 14 |
| Résultats P2 et non-régression | 6 |
| Total jour 07 | 90 |

### Validation globale

| Indicateur | Valeur |
|---|---:|
| Tests du jour 07 | 90/90 |
| Tests des journées | 738/738 |
| Tests infrastructure | 31/31 |
| Tests fonctionnels globaux | 769/769 |
| Benchmarks facultatifs | 6 |
| Tests en échec | 0 |
| Avertissements Clippy | 0 |

---

## Limites de la V1

- La partie 1 conserve la première définition résoluble.
- Les contradictions entre définitions alternatives
  ne sont pas systématiquement vérifiées en partie 1.
- Le DFS utilise une pile de récursion.
- Les échecs de résolution peuvent être recalculés.
- La partie 2 vérifie la cohérence du système entier,
  y compris les équations indépendantes de la cible.
- Les fractions i128 possèdent une capacité limitée.
- Les opérations rationnelles peuvent signaler un
  dépassement sur des systèmes plus complexes.
- Les coordonnées finales non entières sont rejetées.
- Les performances dépendent de la densification
  des équations pendant l'élimination.

---

## Optimisations envisagées

| Version | Partie 1 | Partie 2 |
|---|---|---|
| V1 | DFS et mémoïsation | Gauss rationnel creux |
| V2 | Réduction des allocations | Propagation des valeurs connues |
| V3 | Indexation numérique | Équations indexées |
| V4 | Structures compactes | Réduction du système utile |
| V5 | Parsing spécialisé | Élimination optimisée |

Ce plan pourra évoluer selon les résultats des
benchmarks intermédiaires.

---

## Commandes

Depuis le dossier AOC2026 :

```bash
# Exemples
./aoc -d 7 -e

# Données personnelles
./aoc -d 7

# Partie 1
./aoc -d 7 -p 1

# Partie 2
./aoc -d 7 -p 2

# Benchmarks
./aoc -d 7 -p 1 -b
./aoc -d 7 -p 2 -b

# Tests spécifiques
docker compose run --rm aoc cargo test days::day07::tests

# Tests globaux
docker compose run --rm test

# Formatage
docker compose run --rm aoc cargo fmt --check

# Analyse statique
docker compose run --rm aoc cargo clippy --all-targets -- -D warnings
```
