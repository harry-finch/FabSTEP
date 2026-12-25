---
id: R-138
titre: "Reconstruire les six-pans chanfreinés"
resume: "Écrous et têtes de vis : représenter le chanfrein conique coupé par les pans, aujourd’hui laissé en facettes."
statut: idee
jalon: post-v1
cree: 2026-12-25
maj: 2026-12-25
livree:
---
## But

Retrouver les 13 faces de l’écrou du corpus public, contre 231 et 379 aujourd’hui.

## Constats

- Le chanfrein est un cône bordé d’un cercle complet et de six arcs d’hyperbole. Le modèle n’a pas cette frontière.
- Les pans à 60° subissent l’arrondi f32 : quatre sur six sont redécoupés en triangles. La compensation de R-135 ne traite que les plans du repère principal.

## Piste retenue

- Étendre la copie de travail à toutes les grandes faces planes : projeter chaque sommet sur l’intersection de ses plans.
- Ajouter un cône borné par un anneau et une suite de coins. Chaque hyperbole se déduit du cône et du plan voisin, sans paramètre ajusté.
- Construire la couture depuis un coin et contrôler les arêtes à la relecture du STEP.

## Hors périmètre

Le chanfrein léger de l’accouplement, dont le cercle est coupé par les pans, et les filetages.
