# Deux arrondis toriques et une portée — R-061, R-137

Corpus en millimètres généré indépendamment par `python3 fixtures/generate_double_torus.py`. Le manifeste fixe les paramètres analytiques et les empreintes avant reconnaissance.

`nominal.stl` : rayon extérieur 8 mm, congés inférieur 1,5 mm et supérieur 2 mm, portée cylindrique de hauteur 5 mm ; hauteur totale 8,5 mm. Résultat attendu : deux plans, un cylindre et deux tores. L’intégrale de volume est la somme du cylindre et des deux quarts de méridienne ; formule dans le générateur. Les variantes couvrent rayons égaux, rotation, échantillonnages non appariés, densité, binaire f32 et un faible écart des cercles terminaux compté dans les résidus. `instances.3mf` contient deux corps séparés, dont un en miroir.

`no_witness.stl` et `one_witness.stl` ont zéro ou un anneau source entre les deux arrondis. `concave.stl` place la même paroi dans un cylindre de rayon 12 mm : six faces, dont deux cylindres. Ces trois cas étaient refusés avant R-137.

Portée absente ou non résolue, portée conique, méridienne déformée et échantillonnage insuffisant restent des négatifs. `touching.3mf` est refusé au budget de séparation dans le parcours testé, sans prétendre avoir qualifié une détection directe du contact.

Utiliser Automatique ou Surfaces arrondies. Contrôles exécutés et limites dans V-1186 et V-1295 de `docs/VALIDATION.md` ; les essais utilisateur et Fusion restent distincts.
