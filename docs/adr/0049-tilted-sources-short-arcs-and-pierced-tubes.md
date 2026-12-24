# ADR-0049 — Pièces inclinées, arcs courts et tubes percés

Statut : accepté et implémenté dans le build de développement
Date : 2026-12-25

Le corpus public R-122 comptait deux pièces entièrement facettisées par Auto, un circlip et une goupille, et une poulie dont 20 arcs restaient en facettes. Trois causes indépendantes ont été mesurées. Chacune reçoit un domaine distinct.

## Arrondi d’une pièce inclinée

Un STL binaire stocke des coordonnées f32. Sur une face parallèle aux axes du fichier, des coordonnées égales s’arrondissent de la même manière et restent égales. Sur une face inclinée, chaque sommet s’arrondit seul : les plans, les génératrices et les arcs correspondants diffèrent de quelques unités d’arrondi. Cet écart dépasse la tolérance de coïncidence du noyau natif. Incliner six pièces du corpus suffisait à leur faire perdre tous leurs cylindres. Sur le circlip, aucune tolérance de planéité entre 2·10⁻⁶ et 10⁻³ mm ne les retrouvait.

Auto peut reconnaître les surfaces sur une copie de travail :

- Le repère vient des faces planes de la pièce : la direction qui porte la plus grande aire, puis la meilleure direction perpendiculaire. Les deux sont affinées par moindres carrés.
- Sur chaque axe, les coordonnées regroupées dans une étendue de quatre unités d’arrondi sont remplacées par leur moyenne. L’unité vaut 2⁻²⁴ fois la plus grande coordonnée du fichier.
- Une pièce déjà alignée, sans face plane, ou dont un triangle se retournerait ne donne aucune copie.

La copie ne remplace jamais la source. L’audit de fidélité compare toujours le STEP réimporté au maillage lu dans le fichier. Le plus grand déplacement s’ajoute à la borne d’écart. Le diagnostic `auto.source_rounding_aligned` donne le nombre de sommets déplacés et ce maximum. `auto_adjustment.source_aligned` permet le rejeu à l’identique d’une sélection ou d’une correction guidée. Verrouiller une tolérance désactive cet essai comme les autres.

L’essai suit le mécanisme de R-133 : il doit gagner des triangles courbes et réduire le nombre de faces, puis passer l’unique construction native supplémentaire du document. Il dispose de son propre budget de 100 000 triangles cumulés par document. Les cinq essais de tolérance gardent le leur.

## Arcs du circlip et de la poulie

L’alésage d’un circlip couvre environ 340°. Le balayage maximal d’un arc passe donc de 330° à 350° dans tous les modes. Les autres exigences de l’[ADR-0004](0004-arcs-cylindriques-ouverts.md) sont inchangées.

En Auto seulement, une passe facultative lit ensuite les arêtes de contour qu’aucun candidat n’a réclamées. Le pas angulaire est limité à 15° et la flèche doit dépasser 64 fois la tolérance d’ajustement. Deux preuves sont admises :

- un arc libre d’au moins six points et 45°, ce qui laisse trois mesures redondantes ;
- un arc d’au moins quatre points tous à la même distance de l’axe d’une paroi déjà prouvée sur le même corps.

La preuve de la paroi complète est celle des arcs historiques. Deux intervalles maximaux qui se chevauchent sont ambigus et restent facettisés. Un échec de cette passe rend le résultat précédent au lieu de bloquer la conversion. Un polygone régulier assez fin reste indiscernable d’un arc : l’intention circulaire est signalée comme pour les autres cylindres.

## Tube percé d’un seul côté

L’arbre percé de l’[ADR-0047](0047-interrupted-walls-and-composed-bores.md) accepte un alésage coaxial traversant (`tube`). Le perçage transversal débouche alors dans l’alésage et laisse la paroi opposée intacte. Le solide a deux fonds annulaires, deux parois coaxiales et un perçage.

- Chaque triangle appartient à une seule des cinq surfaces. Les contacts autres que ceux du solide idéal sont refusés : perçage borgne, débouché des deux côtés ou trou oblong gardent leurs facettes.
- La borne d’une face combine l’écart normal des facettes et le glissement tangentiel de ses contours comme deux déplacements perpendiculaires.
- Le constructeur certifie les deux bouches, l’une sur la paroi extérieure et l’autre sur l’alésage. Leurs sens de parcours sont opposés. Une sonde vérifie le vide dans la paroi percée et la matière en face.
- Le volume attendu est encadré par arrondi dirigé, à partir des deux intégrales de l’arbre percé.
- Le rayon de l’alésage doit dépasser 1,25 fois la portée du perçage, rayon et décalage compris. L’arbre plein garde son rapport de 1,5. Ce rapport délimite le domaine publié ; le certificat borne la distance réelle entre les branches dans les deux cas.
- L’épaisseur de paroi et la distance entre le perçage et chaque fond doivent dépasser 0,1 mm. Le perçage est perpendiculaire à l’axe.
- Les bornes de l’arbre percé s’appliquent : rayon extérieur et hauteur de 32 mm au plus, 4 096 triangles par corps. Au-delà, Auto garde les facettes.
- Les courbes des deux bouches sont construites avec des portées deux fois plus courtes que sur l’arbre plein. Près du rapport limite, les portées d’origine dépassent la tolérance du certificat.

L’axe du perçage, déduit de deux facettes, pouvait manquer de précision sur des facettes étroites. Il est affiné par moindres carrés sur tous ses sommets quand cette première estimation est refusée. Le résultat doit respecter la même tolérance absolue.
