# OR Smart Key : guide d'utilisation

[English](guide.md)

Ajoutez le filtre à la source qui filme votre écran vert ou bleu : ses filtres,
puis **OR Smart Key**. Il fonctionne tel quel sur un écran vert mal éclairé.
Placez la scène voulue derrière cette source.

## Préréglages

| Préréglage | Pour |
|---|---|
| Lumière inégale | les réglages de départ du filtre : un coin sombre, un point chaud, une lumière en pente |
| Pièce sombre | peu de lumière et une image bruitée : plus de force, plus de nettoyage |
| Écran froissé | des plis : plus de force |
| Écran bleu | un écran bleu, quand le sujet porte du vert |

## Réglages

**Couleur de l'écran.** *Automatique* regarde toute l'image et décide entre vert
et bleu. Choisissez *Vert* ou *Bleu* s'il se trompe, ce qui peut arriver quand le
sujet remplit presque toute l'image. Choisissez *Une couleur que vous
choisissez* pour un écran d'une autre couleur, et donnez-la : seule sa teinte
compte, pas sa luminosité.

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

## Ce qu'il ne sait pas faire

Voir [Limits](../README.md#limits) dans le README (en anglais) :

- Un sujet de la couleur de l'écran part avec lui.
- Un écran sans couleur, noir ou blanc à l'image, ne peut pas être retiré.
- Le flou de mouvement laisse un bord en partie transparent, parfois une
  traînée légère.
- Les cheveux sombres très fins sont affinés.
- Dans une pièce sombre le masque scintille encore : le bruit d'une image
  sombre fait des points que rien ne distingue d'un mouvement.
- Le reflet de l'écran devient gris, il n'est pas remplacé par la couleur de ce
  qui l'entoure.
- Le filtre a été essayé sur des images dessinées seulement, jamais sur l'image
  d'une caméra, et sous Windows.
