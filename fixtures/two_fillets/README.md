# Parois à deux congés

Pièces modélisées et maillées par FreeCAD, avec des cotes choisies pour ce corpus. FabSTEP ne lit ni ces cotes ni les modèles CAO.

| Fichier | Géométrie |
| --- | --- |
| `boss.stl` | Bossage sur une plaque, congé en pied et arrondi en tête. |
| `boss-tilted.stl` | Même pièce, inclinée par rapport aux trois axes. |
| `boss-chamfered.stl` | Congé en pied et chanfrein en tête. |
| `hole.stl` | Trou traversant arrondi des deux côtés. |
| `counterbore.stl` | Lamage avec congé de fond et bord arrondi. |
| `shaft.stl` | Arbre à trois étages, six congés. |
| `boss-elliptic.stl` | Le congé en pied est étiré en quart d’ellipse. À refuser. |
| `boss-drafted.stl` | La paroi a 0,03 mm de dépouille entre ses deux congés. À refuser. |

`manifest.json` donne le volume, les bornes et, pour chaque face CAO, l’intervalle de ses triangles dans le fichier (début inclus, fin exclue).

Régénération depuis la racine du dépôt, avec FreeCAD 1.1.1 :

```sh
PYTHONPATH=/Applications/FreeCAD.app/Contents/Resources/lib \
  /Applications/FreeCAD.app/Contents/Resources/bin/python scripts/generate-two-fillet-fixtures.py
```
