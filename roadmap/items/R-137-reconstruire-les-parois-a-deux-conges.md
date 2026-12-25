---
id: R-137
titre: "Reconstruire les parois à deux congés"
resume: "Bossages avec congé en pied et arrondi en tête, lamages et trous arrondis des deux côtés retrouvent leurs vraies faces au lieu de milliers de facettes."
statut: a-tester
jalon: post-v1
cree: 2026-12-25
maj: 2026-12-25
livree:
---
## But

Reconstruire en Auto et en Surfaces une paroi cylindrique qui porte un congé à chaque bout, telle qu’un modeleur CAO l’exporte.

## Inclus

- Congés ouverts ou refermés, sur une paroi extérieure ou intérieure, et congé en pied suivi d’un chanfrein.
- Maillages sans anneau intermédiaire sur le cylindre.
- Borne d’écart plus précise sur les congés, à budget constant.
- Corpus FreeCAD indépendant avec deux contre-exemples.

## Hors périmètre

Paroi conique entre deux congés, cavité fermée, STL dont les congés dépassent le budget d’écart.

## Dépendances

Chaîne tore–cylindre–tore de R-061, compensation de l’arrondi de R-135.

## Critères d'acceptation

- Chaque face du STEP possède exactement les triangles d’une face CAO sur les six pièces du corpus.
- Le congé elliptique et la paroi en dépouille restent en facettes.
- Les refus de R-061 sans rapport avec les anneaux intermédiaires sont conservés.

## Vérifications de l'utilisateur

- Convertir un bossage à deux congés en Automatique et contrôler les faces dans Fusion.
