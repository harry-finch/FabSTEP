# Circlips et goupilles creuses

Pièces modélisées et maillées par FreeCAD, avec des cotes choisies pour ce corpus. FabSTEP ne lit ni ces cotes ni les modèles CAO. Le circlip a un alésage de 340°, deux oreilles percées et des restes d’arc courts de chaque côté de l’ouverture. La goupille est un tube dont une seule paroi est percée.

| Fichier | Géométrie et maillage |
| --- | --- |
| `ring-coarse.stl`, `ring-fine.stl` | Circlip incliné par rapport aux trois axes, à deux densités. Quatre plans et huit cylindres. |
| `ring-flat.stl` | Même circlip posé sur les axes du fichier. |
| `pin-coarse.stl`, `pin-fine.stl` | Tube 10 × 7,2 mm percé à 5,2 mm, à deux densités. Deux plans et trois cylindres. |
| `pin-tilted.stl` | Même tube incliné, densité fine. |
| `pin-limit.stl` | Alésage de 6,552 mm pour un perçage de 5,2 mm, soit un rapport de 1,26 pour un minimum admis de 1,25. |
| `pin-offset.stl` | Tube 12 × 9 mm, perçage de 4 mm décalé de 0,9 mm. |
| `pin-through.stl` | Les deux parois sont percées. À refuser comme tube percé d’un seul côté. |
| `pin-blind.stl` | Le perçage s’arrête dans la paroi. À refuser. |
| `pin-slot.stl` | Trou oblong de 0,4 mm entre centres. À refuser. |

`manifest.json` donne pour chaque pièce le volume, les bornes et, pour chaque face CAO, l’intervalle de ses triangles dans le fichier (début inclus, fin exclue). Le volume des goupilles vient d’une intégration indépendante, car celui de FreeCAD n’est exact qu’à 1,2·10⁻⁵ près sur ces faces ; il figure sous `cad_volume_mm3`.

Régénération depuis la racine du dépôt, avec FreeCAD 1.1.1 (un chemin en argument change le dossier de sortie) :

```sh
PYTHONPATH=/Applications/FreeCAD.app/Contents/Resources/lib \
  /Applications/FreeCAD.app/Contents/Resources/bin/python scripts/generate-ring-and-pin-fixtures.py
```
