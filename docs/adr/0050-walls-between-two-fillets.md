# ADR-0050 — Parois entre deux congés

Statut : accepté et implémenté dans le build de développement
Date : 2026-12-25

L’[ADR-0033](0033-double-toroidal-fillet.md) limitait la chaîne tore–cylindre–tore à deux arrondis extérieurs, et demandait deux anneaux source au milieu du cylindre. Un maillage exporté d’une CAO n’a pas ces anneaux. Un bossage avec congé en pied et arrondi en tête restait donc en facettes, comme un lamage ou un trou arrondi des deux côtés.

## Décision

- Chaque congé s’ouvre ou se referme, à chaque bout, sur une paroi extérieure ou intérieure. Un congé en pied peut aussi rejoindre un chanfrein.
- Les anneaux intermédiaires ne sont plus demandés. Chaque quart de cercle doit avoir la même étendue axiale et radiale, à deux fois la tolérance d’ajustement près, et tous ses sommets sont contrôlés. Un profil bombé dont deux anneaux encadrent l’équateur ne remplit pas cette condition. Une portée plus courte que huit fois la tolérance reste refusée.
- Un triangle peut couvrir 60° de la méridienne d’un congé, contre 45° avant. Les mailleurs sautent parfois des points intérieurs. Il faut toujours quatre niveaux distincts par congé.
- Quand la borne d’écart d’un triangle torique dépasse la moitié du budget, elle est recalculée sur une subdivision en quatre. Le reste de Taylor est alors divisé par seize. La borne reste un majorant et le budget de 0,05 mm ne change pas.

Aucune nouvelle surface, ABI ou dépendance.

## Limites

Un STL dont les congés s’écartent de plus de 0,05 mm du tore reste en facettes. C’est le cas de la bride du corpus public : l’écart réel mesuré atteint 0,17 mm en densité fine et 0,31 mm en densité grossière. Une paroi conique entre deux congés et les cavités fermées restent hors domaine.
