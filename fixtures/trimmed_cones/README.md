# Chanfreins coniques coupés par des pans

Pièces modélisées et maillées par FreeCAD, avec des cotes choisies pour ce corpus. FabSTEP ne lit ni ces cotes ni les modèles CAO.

| Fichier | Géométrie |
| --- | --- |
| `nut.stl` | Écrou à six pans, chanfreiné des deux côtés, alésage chanfreiné. |
| `nut-tilted.stl` | Même pièce, inclinée par rapport aux trois axes. |
| `nut-uneven.stl` | Six pans à des distances différentes de l’axe. |
| `nut-square.stl` | Écrou carré : arcs de 90°. |
| `bolt.stl` | Tête de vis à six pans et fût chanfreiné. |
| `bolt-tilted.stl` | Même pièce, inclinée. |
| `socket.stl` | Empreinte à six pans, ouverte par une fraisure conique intérieure. |
| `standoff.stl` | Entretoise chanfreinée des deux côtés, percée au milieu d’un pan. |
| `nut-tapered.stl` | Les pans penchent de 0,02 mm sur la hauteur. À garder en facettes. |
| `bolt-crowned.stl` | Le chanfrein est bombé de 0,02 mm. À garder en facettes. |

`manifest.json` donne le volume, les bornes et, pour chaque face CAO, l’intervalle de ses triangles dans le fichier (début inclus, fin exclue). Les bornes sont relevées sur des points des arêtes : la boîte optimale d’OCCT manque le sommet d’une hyperbole oblique.

Régénération depuis la racine du dépôt, avec FreeCAD 1.1.1 :

```sh
PYTHONPATH=/Applications/FreeCAD.app/Contents/Resources/lib \
  /Applications/FreeCAD.app/Contents/Resources/bin/python scripts/generate-trimmed-cone-fixtures.py
```
