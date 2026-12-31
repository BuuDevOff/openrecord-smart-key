# OR Smart Key : guide d'utilisation

[English](guide.md)

Ajoutez le filtre à la source qui filme votre écran : ses filtres, puis
**OR Smart Key**. Il fonctionne tel quel sur un écran vert ou bleu mal éclairé,
et sur un mur uni d'une couleur franche, du vert-jaune au bleu. Placez la scène
voulue derrière cette source.

## Préréglages

| Préréglage | Pour |
|---|---|
| Lumière inégale | les réglages de départ du filtre : un coin sombre, un point chaud, une lumière en pente |
| Pièce sombre | peu de lumière et une image bruitée : plus de force, plus de nettoyage |
| Écran froissé | des plis : plus de force |
| Écran bleu | un écran bleu, quand le sujet porte du vert |
| Mur vert-jaune | un mur olive ou vert-jaune, quand la couleur automatique en choisit une autre |

## Réglages

**Couleur de l'écran.** *Automatique* apprend la couleur de l'image : celle que
la plus grande part de l'image partage, du vert-jaune au bleu. Il faut que
l'écran couvre au moins un huitième de l'image. Choisissez *Vert* ou *Bleu* s'il
se trompe ou n'en trouve pas, ce qui peut arriver quand le sujet remplit presque
toute l'image ou porte beaucoup d'une même couleur : ces deux choix prennent un
écran aussi petit soit-il. Choisissez *Une couleur que vous choisissez*
pour un écran d'une autre couleur, ou pour un mur, et donnez-la : seule sa
teinte compte, pas sa luminosité.

Quand l'image n'a pas d'écran, le filtre la laisse telle quelle. Un mur d'un
jaune, d'un vert ou d'un bleu franc est pris pour un écran, que vous le vouliez
ou non : éteignez le filtre sur une source sans écran.

**Force.** La facilité avec laquelle un pixel est pris pour l'écran. Montez-la
quand des parties de l'écran restent. Baissez-la quand des parties du sujet
disparaissent, ou quand les cheveux deviennent trop fins.

**Douceur des bords.** La largeur du passage entre le sujet et le vide. Plus
haut garde davantage les cheveux fins et donne des bords plus doux. Plus bas
donne un bord plus net et garde le sujet opaque plus près de son bord.

**Retrait des reflets de l'écran.** L'écran éclaire le sujet de sa propre
couleur, surtout sur ses bords et sur ce qui fait face à l'écran. À 100 cette
couleur est entièrement retirée et ce qu'elle éclairait devient neutre.
Baissez-le si une couleur du sujet proche de celle de l'écran devient grise.

**Garder les ombres.** Éteint, une ombre sur l'écran part avec l'écran, et les
plis aussi. Allumé, l'ombre du sujet reste, comme une ombre transparente sur
votre scène. Les plis restent aussi, puisqu'un pli est un écran plus sombre.

**Nettoyage des points et des trous.** Retire les points isolés qui restent de
l'écran et les trous isolés dans le sujet, et rend tout à fait transparent ou
opaque ce qui l'est presque. Il affine aussi les cheveux : mettez-en aussi peu
que l'image en demande.

**Afficher le masque.** Montre ce qui reste en blanc et ce qui part en noir, à la
place de l'image. Réglez avec le masque affiché :

1. L'écran doit être noir partout. Si des parties sont grises, montez la
   **Force**, puis le **Nettoyage**.
2. Le sujet doit être blanc partout. S'il a des parties grises, baissez la
   **Force**.
3. Regardez les cheveux, puis réglez la **Douceur des bords**.
4. Éteignez le masque et regardez les bords sur votre scène.

## Ce qui aide

Le filtre compense un mauvais éclairage, il ne remplace pas la lumière.

- Tenez-vous loin de l'écran : moins de sa couleur arrive sur vous, et votre
  ombre tombe plus bas.
- Ne portez pas la couleur de l'écran.
- Un écran si sombre qu'il paraît noir à l'image ne peut pas être retiré. Une
  lampe de plus sur l'écran, même médiocre, suffit.
- Une lampe si forte qu'une partie de l'écran paraît blanche a le même effet :
  éloignez-la ou tournez-la.
- Une vitesse d'obturation plus rapide donne moins de flou sur les mains qui
  bougent.
- Une webcam qui manque de lumière fait du grain. Le filtre le mesure et retire
  un mur sombre sans points, mais ce qui est fin devant lui, un câble, une
  boucle de cheveux, perd un tiers de ce qu'il couvre ou plus. C'est la lumière
  qui les ramène ; une **Douceur des bords** plus haute aide un peu.

## Ce qu'il ne sait pas faire

Voir [Limits](../README.md#limits) dans le README (en anglais) :

- Un sujet de la couleur de l'écran part avec lui.
- Un mur d'un jaune, d'un vert ou d'un bleu franc est pris pour un écran. Un mur
  pâle, gris, beige ou en bois est laissé tel quel.
- Un écran qui couvre moins d'un huitième de l'image n'est pas trouvé par la
  couleur automatique : choisissez *Vert*, *Bleu* ou sa couleur.
- Un écran sans couleur, noir ou blanc à l'image, ne peut pas être retiré.
- Le flou de mouvement laisse un bord en partie transparent, parfois une
  traînée légère.
- Les cheveux sombres très fins sont affinés.
- Dans une pièce sombre les bords scintillent encore : rien ne distingue d'un
  mouvement ce que le bruit d'une image sombre fait à un pixel à moitié cheveu
  et à moitié écran.
- Les câbles et les boucles de cheveux fins perdent un tiers de leur opacité ou
  plus dans une image qui a du grain.
- Le reflet de l'écran devient gris, il n'est pas remplacé par la couleur de ce
  qui l'entoure.
- Le filtre a été essayé sur des images dessinées seulement, jamais sur l'image
  d'une caméra, et sous Windows.
