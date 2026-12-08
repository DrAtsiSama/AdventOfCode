# Jour 08 — Word Pass

> Traduction française : Le mot de passe du col

## Informations générales

| Indicateur | Valeur |
|---|---|
| Événement | Advent of Code 2026 |
| Jour | 08 |
| Date | 8 décembre 2026 |
| Langage | Rust |
| Édition | 2024 |
| Environnement | Docker |
| Partie 1 | ⭐ Validée |
| Partie 2 | ⭐ Validée |
| Version initiale | V1 |
| Dépendances externes | 0 |

## Énoncé original

L'énoncé original des deux parties est disponible dans
[prompt.md](prompt.md).

## Traduction française

### Partie 1 — Le mot de passe du col

Ce col de montagne constitue l'unique entrée d'un immense
collecteur souterrain de neutrinos. Les Elfes ont donc pris
soin d'y installer une gare dédiée afin de faciliter leur
transport.

Pour accéder à l'installation, vous devez connaître un mot
spécial servant de mot de passe.

Le mot de passe du col était auparavant trop facile à deviner.
Les Elfes le génèrent désormais de manière anticryptographique
à partir d'une graine et de plusieurs paramètres
(vos données d'entrée).

Une fois le mot de passe généré, vous pouvez franchir le
contrôle en le transmettant au gardien de l'installation.

La graine est une petite chaîne de lettres servant de point
de départ à l'algorithme d'extension de chaîne.

Cet algorithme permet de générer une chaîne beaucoup plus
longue à partir de la graine.

Les paramètres indiquent quelles lettres de cette longue
chaîne constituent le véritable mot de passe.

L'algorithme étend la graine au cours d'une succession
d'étapes.

Chaque étape utilise la chaîne produite par l'étape
précédente et génère une nouvelle chaîne plus longue.

Lors de la première étape, la chaîne utilisée est directement
la graine.

À chaque étape N, en commençant par N = 1 :

1. Repérez la N-ième lettre de la chaîne.
2. Sélectionnez les N lettres commençant à cette position.
3. Copiez ces lettres dans l'ordre inverse.
4. Ajoutez-les à la fin de la chaîne.

Par exemple :

```text
Seed: abcde
Password start: 60
Password length: 8
```

Les premières étapes produisent les chaînes suivantes :

```text
Étape 0 : abcde
Étape 1 : abcdea
Étape 2 : abcdeacb
Étape 3 : abcdeacbedc
Étape 4 : abcdeacbedccaed
Étape 5 : abcdeacbedccaedebcae
Étape 6 : abcdeacbedccaedebcaecdebca
Étape 7 : abcdeacbedccaedebcaecdebcaaccdebc
Étape 8 : abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb
Étape 9 : abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde
Étape 10 : abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd
Étape 11 : abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
```

Une fois la chaîne suffisamment longue, le mot de passe peut
être extrait en utilisant les paramètres de position de départ
et de longueur.

Dans cet exemple, le mot de passe commence à la soixantième
lettre et contient huit caractères.

Le résultat est :

```text
dceacbed
```

En utilisant la graine et les paramètres fournis par les Elfes,
quel est le mot de passe ?

### Partie 2 — Nouveau protocole de sécurité

Le gardien de l'installation du col indique que le mot de
passe n'est pas accepté.

Les Elfes semblent inquiets un instant, avant de réaliser
qu'ils ont oublié de vous informer d'une récente modification
du protocole de sécurité.

Vous devez ajouter :

```text
100000000000000
```

à la valeur de `Password start`.

En reprenant le même exemple :

```text
Seed: abcde
Password start: 60
Password length: 8
```

La véritable position de départ devient :

```text
100000000000060
```

Après avoir exécuté l'algorithme d'extension suffisamment
longtemps, le mot de passe correspond aux huit lettres
commençant à cette nouvelle position.

Le résultat est :

```text
edebcaac
```

Ajoutez 100000000000000 à votre position de départ.

Quel est le nouveau mot de passe ?

## Données d'entrée

### Exemple

```text
Seed: abcde
Password start: 60
Password length: 8
```

### Données personnelles

```text
Seed: swbchgpd
Password start: 1267
Password length: 16
```

Les deux parties utilisent le même fichier d'entrée.

La modification de la position de départ en partie 2 est
effectuée directement par le solveur.

## Résultats

| Données | Partie 1 | Partie 2 |
|---|---|---|
| Exemple | `dceacbed` | `edebcaac` |
| Personnelles | `sdpbwhcbpghcssbw` | `dppcsdpghwbsdpgc` |

Les deux réponses personnelles ont été validées sur
Advent of Code.

## Analyse mathématique

### Longueur de la chaîne

Soit S la longueur initiale de la graine.

À chaque étape N, exactement N caractères sont ajoutés.

La longueur après N étapes est donc :

```text
L(N) = S + N × (N + 1) / 2
```

Le terme N × (N + 1) / 2 correspond au N-ième nombre
triangulaire.

Pour les données personnelles :

```text
S = 8

L(49) = 1233
L(50) = 1283
```

La partie 1 nécessite exactement 50 étapes.

### Conversion des indices

L'énoncé utilise des positions commençant à 1.

Les tableaux Rust utilisent des indices commençant à 0.

Pour une position P et une longueur L :

```text
start = P - 1
end   = start + L
```

La borne de départ est inclusive.

La borne de fin est exclusive.

Pour les données personnelles de la partie 1 :

```text
start = 1266
end   = 1282
```

### Difficulté de la partie 2

La position de départ devient :

```text
100000000001267
```

La dernière position nécessaire est :

```text
100000000001282
```

Construire intégralement cette chaîne nécessiterait environ
100 To de mémoire, à raison d'un octet par caractère.

Cette approche est donc irréalisable en pratique sur notre
environnement de développement.

Il faut retrouver les caractères recherchés sans construire
la chaîne.

## Solution V1 — Partie 1

### Principe

La première version utilise une construction complète de la
chaîne dans un Vec<u8>.

Pour chaque étape :

1. Calculer les bornes du bloc source.
2. Vérifier que les caractères sources existent.
3. Copier les caractères dans un vecteur temporaire.
4. Inverser leur ordre pendant la copie.
5. Ajouter le bloc au vecteur principal.
6. Recommencer jusqu'à atteindre la longueur nécessaire.

Une fois la chaîne générée, le mot de passe est extrait
à l'aide des bornes calculées précédemment.

### Exemple de génération

```text
Graine : abcde

Étape 1 :
abcde + a = abcdea

Étape 2 :
abcdea + cb = abcdeacb

Étape 3 :
abcdeacb + edc = abcdeacbedc
```

### Avantages

- Algorithme simple à comprendre.
- Implémentation proche de l'énoncé.
- Utilisation de caractères ASCII.
- Bonne solution de référence pour les tests.
- Vérification explicite des bornes.

### Limites

- Construction intégrale de la chaîne.
- Allocation temporaire à chaque étape.
- Génération éventuelle de caractères supplémentaires
  après la fin du mot de passe.
- Inadaptée aux positions de la partie 2.

## Solution V1 — Partie 2

### Principe de résolution inverse

Chaque caractère ajouté à la chaîne provient nécessairement
d'un caractère déjà existant.

Il est donc possible de retrouver son origine en remontant
les étapes jusqu'à la graine.

Soit i un indice commençant à zéro.

On recherche l'étape N telle que :

```text
L(N - 1) <= i < L(N)
```

Le décalage du caractère dans le bloc ajouté est :

```text
k = i - L(N - 1)
```

Le bloc ayant été copié dans l'ordre inverse, l'indice
source correspondant est :

```text
i' = 2 × N - 2 - k
```

On répète cette transformation tant que l'indice obtenu
n'appartient pas à la graine.

### Illustration

```text
Étape 3 :

Indices : 0 1 2 3 4 5 6 7 | 8 9 10
Chaîne  : a b c d e a c b | e d c

Indice 8  -> indice 4 -> e
Indice 9  -> indice 3 -> d
Indice 10 -> indice 2 -> c
```

La résolution inverse ne nécessite pas de connaître les
autres caractères de la chaîne.

### Recherche dichotomique

Pour retrouver l'étape correspondant à un indice :

1. Rechercher une borne haute par doublements successifs.
2. Effectuer une recherche dichotomique.
3. Identifier la première étape dont la longueur totale
   dépasse strictement l'indice recherché.

Cette méthode utilise uniquement des calculs entiers.

Les indices sont représentés par des u64.

Les produits triangulaires utilisent des u128 afin d'éviter
les débordements intermédiaires.

### Extraction du mot de passe

Chaque caractère du mot de passe est résolu indépendamment.

Seuls les caractères obtenus sont ajoutés au vecteur résultat.

La chaîne complète n'est jamais construite.

### Avantages

- Compatible avec des positions très éloignées.
- Consommation mémoire indépendante de la position.
- Absence de calcul flottant.
- Absence de récursion.
- Contrôle des débordements.
- Validation de la progression des indices.

### Limites

- Plusieurs recherches dichotomiques par caractère.
- Recalcul de certaines étapes pour des indices voisins.
- Absence de mutualisation entre caractères.
- Coût des opérations intermédiaires en u128.

## Complexités algorithmiques

### Notations

| Symbole | Signification |
|---|---|
| I | Taille du texte d'entrée |
| S | Longueur de la graine |
| P | Position de départ effective |
| L | Longueur du mot de passe |
| T | Dernière position nécessaire |
| N | Nombre d'étapes nécessaires |
| D | Nombre de remontées inverses |

### Partie 1

| Opération | Complexité |
|---|---|
| Parsing | O(I) |
| Nombre d'étapes | O(sqrt(T)) |
| Génération | O(S + T) |
| Extraction | O(L) |
| Temps global | O(I + T) |
| Mémoire auxiliaire | O(S + T) |

La longueur finale peut dépasser légèrement T, car la V1
termine entièrement la dernière étape.

### Partie 2

| Opération | Complexité |
|---|---|
| Parsing | O(I) |
| Recherche d'une étape | O(log T) |
| Nombre de remontées | O(log log T), asymptotiquement |
| Temps global | O(I + L × log(T + 1)) |
| Mémoire auxiliaire | O(S + L) |

À chaque remontée, l'indice est ramené vers une valeur
d'ordre racine carrée de l'indice précédent.

Les coûts logarithmiques des recherches successives forment
ainsi une somme géométriquement décroissante, à un coût
constant près.

Ces complexités supposent un coût constant pour les
opérations sur les entiers de taille fixe.

## Architecture des fichiers

```text
days/day08/
├── example.txt
├── input.txt
├── prompt.md
├── README.md
├── solution.rs
├── reverse.rs
└── tests.rs
```

| Fichier | Responsabilité |
|---|---|
| solution.rs | Parsing, génération directe et solveurs publics |
| reverse.rs | Calculs triangulaires et résolution inverse |
| tests.rs | Tests fonctionnels |
| prompt.md | Énoncé original |
| README.md | Traduction et documentation |
| example.txt | Données d'exemple |
| input.txt | Données personnelles |

## Tests fonctionnels — V1

### Partie 1

| Catégorie | Nombre |
|---|---:|
| Parsing | 20 |
| Génération | 15 |
| Bornes et extraction | 10 |
| Solveur complet | 5 |
| Total | 50 |

### Partie 2

| Catégorie | Nombre |
|---|---:|
| Longueurs triangulaires | 8 |
| Recherche dichotomique | 10 |
| Correspondance inverse | 8 |
| Résolution de caractères | 8 |
| Extraction inverse | 8 |
| Solveur complet | 8 |
| Total | 50 |

Les tests comprennent notamment :

- Les exemples officiels.
- Les données personnelles.
- Les paramètres manquants ou invalides.
- Les débordements numériques.
- Les graines de longueur minimale.
- Les graines contenant des lettres répétées.
- Les positions aux frontières des blocs.
- Les comparaisons entre génération directe et inverse.
- Les indices très éloignés.

Les comparaisons entre les deux approches vérifient plusieurs
milliers de caractères sur différentes graines.

### Résultats de validation

| Indicateur | Résultat |
|---|---|
| Tests fonctionnels J08 | 100/100 |
| Tests fonctionnels des journées | 948/948 |
| Tests de l'infrastructure | 31/31 |
| Tests fonctionnels globaux | 979/979 |
| Benchmarks facultatifs globaux | 7 |
| Tests en échec | 0 |
| Rustfmt | Conforme |
| Clippy | 0 avertissement |
| Dépendances externes | 0 |

## Benchmarks initiaux — V1

Les mesures sont effectuées en mode Release avec les données
personnelles.

Trois campagnes de 100 exécutions sont réalisées pour chaque
partie.

Le temps de lecture des fichiers est exclu des mesures.

Les temps incluent le parsing et la construction du résultat.

### Partie 1

| Campagne | Minimum | Maximum | Moyenne | Médiane |
|---|---:|---:|---:|---:|
| C1 | 1,066 µs | 6,227 µs | 1,180 µs | 1,098 µs |
| C2 | 1,042 µs | 7,638 µs | 1,284 µs | 1,114 µs |
| C3 | 1,073 µs | 6,809 µs | 1,368 µs | 1,103 µs |

### Partie 2

| Campagne | Minimum | Maximum | Moyenne | Médiane |
|---|---:|---:|---:|---:|
| C1 | 3,701 µs | 7,053 µs | 3,867 µs | 3,750 µs |
| C2 | 3,742 µs | 11,511 µs | 3,942 µs | 3,797 µs |
| C3 | 3,704 µs | 7,650 µs | 3,977 µs | 3,761 µs |

### Références provisoires

| Indicateur | Partie 1 | Partie 2 |
|---|---:|---:|
| Exécutions | 300 | 300 |
| Minimum absolu | 1,042 µs | 3,701 µs |
| Maximum absolu | 7,638 µs | 11,511 µs |
| Moyenne globale | 1,2773 µs | 3,9287 µs |
| Médiane des médianes | 1,103 µs | 3,761 µs |

Temps cumulé indicatif : 4,864 µs.

Nombre total de mesures : 600.

Ces références seront remplacées, pour les comparaisons
finales, par des mesures réalisées selon un protocole
commun à toutes les versions.

## Optimisations envisagées

| Version | Partie 1 | Partie 2 |
|---|---|---|
| V1 | Construction complète | Résolution inverse dichotomique |
| V2 | Suppression des copies temporaires | Racine carrée entière |
| V3 | Préallocation et génération partielle | Mutualisation des recherches |
| V4 | Résolution inverse directe | Résolution inverse par blocs |
| V5 | Optimisation des meilleures techniques | Résolution par blocs optimisée |

Ce programme reste prévisionnel.

Les versions définitives seront sélectionnées selon les
résultats des tests et des benchmarks comparatifs.

## Notions étudiées

- Manipulation des tableaux d'octets.
- Gestion des indices.
- Nombres triangulaires.
- Recherche dichotomique.
- Recherche exponentielle d'une borne.
- Résolution inverse.
- Calculs entiers de grande capacité.
- Prévention des débordements numériques.
- Complexité logarithmique.
- Réduction de la consommation mémoire.
- Tests différentiels entre algorithmes.

## Commandes

### Exécution

```sh
./aoc -d 8
```

### Exemples

```sh
./aoc -d 8 -e
```

### Partie 1

```sh
./aoc -d 8 -p 1
```

### Partie 2

```sh
./aoc -d 8 -p 2
```

### Benchmarks

```sh
./aoc -d 8 -b
```

### Tests du jour 08

```sh
docker compose run --rm aoc cargo test days::day08::tests
```

### Tests complets

```sh
docker compose run --rm test
```

### Vérification du formatage

```sh
docker compose run --rm aoc cargo fmt --check
```

### Analyse statique

```sh
docker compose run --rm aoc cargo clippy --all-targets -- -D warnings
```

## Bilan de la V1

Les deux parties sont résolues et validées sur Advent of Code.

La première partie utilise une approche directe permettant
de reproduire fidèlement l'algorithme décrit dans l'énoncé.

La seconde partie utilise une résolution inverse afin de
traiter des positions extrêmement éloignées sans générer
la chaîne complète.

Cette approche réduit la consommation mémoire de manière
considérable tout en conservant des temps de résolution
de quelques microsecondes.

La V1 constitue désormais notre référence fonctionnelle
avant le développement des versions optimisées.
