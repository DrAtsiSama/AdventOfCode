# Day 04

https://adventofcode.com/2026/day/4

# Jour 04 — Le quai périlleux

## Partie 1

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

## Partie 2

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