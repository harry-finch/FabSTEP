---
id: R-138
titre: "Reconstruire les six-pans chanfreinés"
resume: "Écrous, têtes de vis et empreintes à pans : le chanfrein conique coupé par les pans devient une vraie face au lieu de facettes."
statut: a-tester
jalon: post-v1
cree: 2026-12-25
maj: 2026-12-25
livree:
---
## But

Retrouver les 13 faces de l’écrou du corpus public, contre 231 et 379 auparavant.

## Inclus

- Cône complet bordé d’un cercle et d’une suite fermée d’arcs d’hyperbole, un par pan parallèle à l’axe.
- Trois pans ou plus, à des distances égales ou non, chanfrein extérieur ou fraisure intérieure.
- Pièces inclinées par rapport aux axes du fichier, coins replacés à l’intersection de leurs faces et comptés.
- Combinaison avec un alésage chanfreiné, un fût et un perçage dans un pan.
- Corpus FreeCAD indépendant avec deux contre-exemples.

## Hors périmètre

Le chanfrein léger de l’accouplement, dont le cercle est lui-même coupé par les pans. Les filetages. Le profil DXF d’un pan à hyperbole.

## Dépendances

Compensation de l’arrondi de R-135.

## Critères d'acceptation

- L’écrou public donne 8 plans, 1 cylindre et 4 cônes aux deux densités, comme son STEP de référence.
- Chaque face du STEP possède exactement les triangles d’une face CAO sur les huit pièces du corpus.
- Les pans en dépouille et le chanfrein bombé restent en facettes.
- Les autres pièces du corpus public sont inchangées.

## Vérifications de l'utilisateur

- Convertir un écrou et une tête de vis en Automatique et contrôler les faces dans Fusion.
