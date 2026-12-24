---
id: R-135
titre: "Reconstruire les circlips et les pièces inclinées"
resume: "Compenser l’arrondi des pièces inclinées et reconnaître les arcs de 340° et les arcs courts. Le circlip et la poulie du corpus public retrouvent toutes leurs faces."
statut: a-tester
jalon: post-v1
cree: 2026-12-25
maj: 2026-12-25
livree:
---
## But

Auto laissait le circlip du corpus public entièrement en facettes et 20 parois de la poulie. Les reconstruire avec les mêmes preuves que les autres cylindres, y compris quand la pièce est inclinée dans le fichier.

## Inclus

- Compensation de l’arrondi f32 des pièces inclinées, sur une copie de travail dans le repère de leurs faces planes. Le maillage source reste la référence de l’audit.
- Arcs jusqu’à 350° dans tous les modes.
- En Auto, arcs libres d’au moins six points et 45°, ou de quatre points coaxiaux à une paroi déjà prouvée.
- Diagnostic compté `auto.source_rounding_aligned`, champ `source_aligned` du rapport et affichage FR/EN dans les détails du résultat.
- Corpus indépendant de circlips à deux densités, incliné et droit.

## Hors périmètre

Pièces sans face plane, arcs de moins de quatre points, filets de l’accouplement et de l’écrou, modes explicites pour les arcs courts, profil gros STL au-delà du budget d’essai.

## Dépendances

Mécanisme de proposition automatique de R-133.

## Critères d'acceptation

- Le circlip public donne six plans et huit cylindres aux deux densités, comme son STEP de référence. La poulie donne quatre plans, 43 cylindres et deux cônes.
- Chaque face du STEP possède exactement les triangles d’une face CAO sur les trois circlips du corpus.
- Une pièce alignée sur les axes n’est pas modifiée. Un arc déformé ou trop court reste en facettes.
- Les autres pièces du corpus public gardent leurs familles de faces.

## Vérifications de l'utilisateur

- Convertir un circlip incliné en Automatique et contrôler les faces dans Fusion.
