# ADR-0051 — Chanfreins coniques coupés par des pans

Statut : accepté et implémenté dans le build de développement
Date : 2026-12-25

Un écrou, une tête de vis ou une entretoise à six pans porte un chanfrein conique que ses pans interrompent. La face est un cône complet, bordé d’un cercle d’un côté et d’une suite fermée d’arcs d’hyperbole de l’autre. Le modèle n’avait pas cette frontière : l’écrou du corpus public gardait 231 et 379 faces au lieu de 13.

## Décision

`RoundedModel.trimmed_cones` décrit un cône par son sommet, son anneau et ses arcs par azimut croissant. `MixedModel.hyperbolic_arcs` contient les arcs, partagés par le cône et le pan voisin. Les deux listes sont additives et absentes du JSON quand elles sont vides. `RoundedFaceRef::TrimmedCone` attribue les triangles source.

La reconnaissance est une passe facultative d’Auto, après les parois partielles :

- Elle part d’un contour circulaire d’au moins douze points sur une face plane. Les facettes sont acceptées de proche en proche tant qu’elles échantillonnent un même cône.
- Chaque pan est plan et parallèle à l’axe. Il en faut au moins trois, et leurs arêtes font le tour complet.
- Aucune courbe n’est ajustée. L’hyperbole est l’intersection du cône et du pan mesurés, et doit passer par tous les sommets source de sa frontière.
- Un pan incliné par rapport aux axes du fichier porte l’arrondi f32 de chaque sommet. Ses coins sont placés à l’intersection de leurs faces. Le nombre de sommets déplacés et le plus grand déplacement sont signalés par `recognition.trimmed_corners_adjusted`. Le déplacement est compté dans la borne d’écart.
- L’écart d’une facette au cône est mesuré le long de l’axe, ce qui majore aussi celui des arêtes coupées.

Un échec garde le résultat précédent. Les tolérances et le budget de 0,05 mm ne changent pas. L’intention conique est signalée par `recognition.trimmed_cones_fitted`.

## Construction native

La couture de la face part d’un coin, donc aucune hyperbole n’est scindée. Le cercle et les arcs sont construits une fois, puis réutilisés par les faces planes. Après écriture et relecture du STEP, chaque hyperbole est contrôlée contre ses deux surfaces. Le cône doit avoir un cercle, une couture et au moins trois hyperboles.

Deux comportements d’OCCT 7.9.3 ont demandé un traitement :

- `BRepBndLib::AddOptimal` majore la boîte d’un cône coupé par son rectangle paramétrique. Il ignore aussi le sommet d’une hyperbole oblique, ce qui raccourcissait la boîte de 0,09 mm sur une tête de vis inclinée. Un cône est réglé, donc ses points extrêmes sont sur ses bords. La boîte est calculée sur les arêtes, avec les extrêmes exacts des hyperboles. Le filtre des coupes utilise la même correction.
- Le contrôle d’auto-intersection signale parfois un cône et son pan pour un morceau de section de quelques nanomètres, au bord d’un arc. Un pan parallèle à l’axe coupe une nappe du cône suivant une seule branche. Quand le pan entier reste entre les deux extrémités de l’arc, les deux faces ne peuvent se rencontrer que sur cet arc. Le signalement est écarté uniquement si cette condition est vérifiée. Tout autre signalement reste un refus.

## Limites

- Auto seulement. Les autres modes gardent leurs refus.
- Un pan en dépouille, un chanfrein bombé, ou un chanfrein plus court que huit fois la tolérance d’ajustement restent en facettes.
- Le chanfrein léger dont le cercle est lui-même coupé par les pans, comme sur l’accouplement du corpus public, n’a pas d’anneau complet. Il reste en facettes.
- Un maillage dont une facette couvre plus de 45° autour de l’axe est refusé. C’est fréquent sur un chanfrein presque cylindrique.
- Le profil DXF d’un pan, ou une coupe décalée de l’axe, contient une hyperbole et garde le refus `dxf.unsupported_curve`.
