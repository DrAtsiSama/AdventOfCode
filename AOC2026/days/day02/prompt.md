# Day 02 — Fulminating Farmland

https://adventofcode.com/2026/day/2

## Part One

# Jour 02 — La ferme foudroyante

## Partie 1

Tu voyages à bord du train jusqu'à son premier arrêt : une grande ferme entourée de champs. Les elfes t'expliquent que tu n'es pas réellement ici pour récupérer quoi que ce soit que la ferme cultive. Apparemment, cette ferme collecte également le *tonnerre* des orages qui passent à proximité. Cela explique les grondements étonnants provenant des caisses en cours de chargement dans le train.

Dans une tentative de t'éloigner du bruit, tu pars te promener et explorer une partie de la ferme. Après quelques minutes, tu rencontres des elfes en train de bricoler un *robot* à l'apparence intrigante.

Après une brève conversation, tu apprends que le travail du robot consiste à suivre une longue série de *points de passage* colorés, en arrosant, fertilisant et désherbant automatiquement sur son chemin. Les elfes essaient de déterminer quelle distance le programme actuel du robot lui fera parcourir.

Les points de passage apparaissent selon un motif répétitif de six couleurs : rouge (`r`), orange (`o`), jaune (`y`), vert (`g`), bleu (`b`) et violet (`v`).

Le robot commence sur un point de passage rouge. Les premiers points de passage ressemblent donc à ceci :

```text
roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv...
```

Le robot possède un *programme* (tes données d'entrée) qui lui indique la couleur du prochain point de passage à atteindre.

Le robot se dirige toujours vers le tout prochain point de passage de la couleur indiquée.

Ainsi, si le robot se trouvait sur un point de passage rouge, une instruction `o` lui ferait parcourir une distance de `1`, jusqu'au point de passage situé directement devant lui. En revanche, une instruction `r` lui ferait parcourir une distance de `6` avant de trouver le prochain point de passage rouge.

Par exemple, en utilisant `^` pour indiquer la position actuelle du robot, supposons que celui-ci possède le programme `obbvb` :

```text
roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
^ position initiale du robot

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
 ^ le robot parcourt une distance de 1 jusqu'au prochain point orange

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
    ^ le robot parcourt une distance de 3 jusqu'au prochain point bleu

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
          ^ le robot parcourt une distance de 6 jusqu'au prochain point bleu

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
           ^ le robot parcourt une distance de 1 jusqu'au prochain point violet

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
                ^ le robot parcourt une distance de 5 jusqu'au prochain point bleu
```

Après avoir exécuté ces instructions, le robot a parcouru une distance totale de **16**.

Voici quelques exemples supplémentaires :

- Un robot possédant le programme `roygbv` parcourrait une distance totale de **11**.
- Un robot possédant le programme `vbgyor` parcourrait une distance totale de **30**.
- Un robot possédant le programme `vvvvvv` parcourrait une distance totale de **35**.

Cependant, le véritable programme du robot est beaucoup plus long.

**En commençant sur un point de passage rouge, quelle distance le programme ferait-il parcourir au robot ?**

## Partie 2

Malheureusement, tu as confirmé les soupçons des elfes : ce programme ne permettra tout simplement pas au robot d'aller suffisamment loin.

Les elfes pourraient simplement donner un programme plus long au robot, mais certaines touches de leur clavier sont cassées. Ils ne peuvent donc pas saisir les lettres dont ils ont besoin. La seule chose qu'ils peuvent faire est de réorganiser les couleurs du programme existant.

Cependant, ils connaissent une astuce permettant au robot de parcourir de longues distances. Chaque fois que le robot est sur le point de se déplacer, il doit toujours recevoir l'instruction qui lui fera parcourir la plus grande distance possible.

Ainsi, si le robot se trouve sur un point de passage orange, la meilleure instruction suivante serait `o` (pour une distance de 6). S'il ne reste aucune instruction `o`, la deuxième meilleure instruction serait `r` (pour une distance de 5), et ainsi de suite.

Ton travail consiste donc à réorganiser les couleurs du programme du robot afin que chaque couleur lui fasse parcourir la plus grande distance possible.

Par exemple, supposons que le robot possède initialement le programme `rybryb` :

- Le robot commence sur un point de passage rouge.
- La première instruction du programme réorganisé pourrait être `r` (distance 6), `y` (distance 2) ou `b` (distance 4). La première instruction doit donc être `r`.
- L'instruction suivante pourrait de nouveau être `r` (distance 6), `y` (distance 2) ou `b` (distance 4). La prochaine instruction doit donc également être `r`.
- Il ne reste désormais plus aucune instruction `r`. Les possibilités sont `y` (distance 2) ou `b` (distance 4). La prochaine instruction doit donc être `b`.
- Les possibilités sont maintenant `b` (distance 6) ou `y` (distance 4). La prochaine instruction doit donc de nouveau être `b`.
- Enfin, les seules instructions restantes sont des `y`. Les deux dernières instructions seront donc toutes les deux `y` (distance 4, puis distance 6).

Le programme `rybryb` peut ainsi être réorganisé en `rrbbyy`, donnant une distance totale de **32**.

Voici quelques exemples supplémentaires :

- Le programme `vrvbvg` peut être réorganisé en `rvvvbg`, pour une distance totale de **33**.
- Le programme `groovyyoyo` peut être réorganisé pour obtenir une distance totale de **55**.
- Le programme `roygbvroygbvroygbv` peut être réorganisé pour obtenir une distance totale de **103**.

Utilise l'astuce des elfes pour réorganiser les instructions du programme.

**En commençant sur un point de passage rouge, quelle distance le programme réorganisé ferait-il parcourir au robot ?**