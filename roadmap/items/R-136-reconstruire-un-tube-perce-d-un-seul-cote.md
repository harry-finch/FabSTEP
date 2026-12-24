---
id: R-136
titre: "Reconstruire un tube percé d’un seul côté"
resume: "Reconnaître une goupille creuse dont une seule paroi est percée : deux plans et trois cylindres, avec preuve des deux bouches du perçage."
statut: a-tester
jalon: post-v1
cree: 2026-12-25
maj: 2026-12-25
livree:
---
## But

La goupille creuse du corpus public, un tube dont une seule paroi est percée, restait entièrement en facettes. La reconstruire avec cinq faces et une preuve continue des deux bouches du perçage.

## Inclus

- Alésage coaxial facultatif dans le domaine de l’arbre percé de R-113.
- Attribution de chaque triangle à une des cinq surfaces, volume encadré et certificat des deux bouches à la construction et à la relecture.
- Perçage décalé, pièce inclinée et deux densités.
- Axe du perçage affiné sur tous ses sommets lorsque deux facettes étroites ne suffisent pas.
- Contre-exemples : perçage borgne, deux parois percées, trou oblong, bouche déformée et modèles falsifiés.

## Hors périmètre

Perçage incliné, plusieurs perçages, chanfreins, rapport entre l’alésage et la portée du perçage inférieur à 1,25, paroi de 0,1 mm ou moins.

## Dépendances

R-113 pour l’arbre percé. R-135 pour les goupilles inclinées.

## Critères d'acceptation

- La goupille publique donne deux plans et trois cylindres aux deux densités, comme son STEP de référence.
- Chaque face du STEP possède exactement les triangles d’une face CAO sur les goupilles du corpus. Le volume est exact à 10⁻⁶ près.
- Les contre-exemples restent un solide valide en facettes.

## Vérifications de l'utilisateur

- Convertir une goupille creuse percée en Automatique et contrôler les faces dans Fusion.
