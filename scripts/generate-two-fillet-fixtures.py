"""Cylindrical walls filleted at both ends, modelled and meshed by FreeCAD.

The dimensions are chosen here and never read by FabSTEP. Every triangle keeps
the index of the CAD face that produced it, so the tests can compare a whole
partition instead of face counts. See fixtures/two_fillets/README.md.
"""

import hashlib
import json
import math
import struct
import sys
from pathlib import Path

import FreeCAD
import MeshPart
import Part
from FreeCAD import Vector

ROOT = Path(__file__).resolve().parents[1]
DEFLECTION = (0.03, 0.5)
FAMILIES = {
    "GeomPlane": "plane",
    "GeomCylinder": "cylinder",
    "GeomCone": "cone",
    "GeomToroid": "torus",
}
SIDE, THICK = 14.0, 4.0
Z = Vector(0, 0, 1)


def plate():
    return Part.makeBox(SIDE, SIDE, THICK, Vector(-SIDE / 2, -SIDE / 2, 0))


def circles(shape, z, radius):
    found = [
        e
        for e in shape.Edges
        if isinstance(e.Curve, Part.Circle)
        and abs(e.Curve.Center.z - z) < 1e-6
        and abs(e.Curve.Radius - radius) < 1e-6
    ]
    if not found:
        raise ValueError(f"no circle of radius {radius} at {z}")
    return found


def fillet(shape, size, z, radius):
    return shape.makeFillet(size, circles(shape, z, radius))


def boss(foot=0.8, head=0.5, radius=4.0, height=5.0):
    shape = plate().fuse(Part.makeCylinder(radius, height, Vector(0, 0, THICK)))
    shape = fillet(shape.removeSplitter(), foot, THICK, radius)
    return fillet(shape, head, THICK + height, radius) if head else shape


def boss_chamfered():
    shape = boss(head=0)
    return shape.makeChamfer(0.6, circles(shape, THICK + 5.0, 4.0))


def hole(top=0.5, bottom=0.8, radius=3.0):
    shape = plate().cut(Part.makeCylinder(radius, 3 * THICK, Vector(0, 0, -THICK)))
    return fillet(fillet(shape, top, THICK, radius), bottom, 0, radius)


def counterbore(rim=0.6, floor=0.4, radius=4.0, depth=2.5):
    shape = plate().cut(Part.makeCylinder(radius, depth, Vector(0, 0, THICK - depth)))
    return fillet(fillet(shape, floor, THICK - depth, radius), rim, THICK, radius)


def shaft():
    """Three steps: two walls run between opposite fillets, one between equal ones."""
    steps = [(6.0, 0.0, 4.0), (4.0, 4.0, 5.0), (2.5, 9.0, 4.0)]
    shape = None
    for radius, z, height in steps:
        part = Part.makeCylinder(radius, height, Vector(0, 0, z))
        shape = part if shape is None else shape.fuse(part)
    shape = shape.removeSplitter()
    for size, z, radius in [
        (0.6, 4.0, 4.0),
        (0.4, 9.0, 2.5),
        (0.5, 0.0, 6.0),
        (0.5, 4.0, 6.0),
        (0.7, 9.0, 4.0),
        (0.3, 13.0, 2.5),
    ]:
        shape = fillet(shape, size, z, radius)
    return shape


def tilted(shape):
    """A pose along none of the file axes, so f32 rounds each vertex alone."""
    out = shape.copy()
    out.rotate(Vector(), Vector(1, 3, 2), math.degrees(0.89))
    out.translate(Vector(15, -7, 21))
    return out


def elliptic(p):
    """Stretch the foot axially: its quarter circle becomes a quarter ellipse."""
    low, high, by = THICK, THICK + 0.8, 1.04
    z = p.z + (by - 1) * min(max(p.z - low, 0), high - low)
    return Vector(p.x, p.y, z)


def drafted(p):
    """Taper the wall by 0.03 mm between fillets that keep their own circles."""
    low, high = THICK + 0.8, THICK + 4.5
    k = 1 - 0.03 / 4.0 * min(max((p.z - low) / (high - low), 0), 1)
    return Vector(p.x * k, p.y * k, p.z) if math.hypot(p.x, p.y) < 5 else p


CASES = {
    "boss": (boss, None),
    "boss-tilted": (lambda: tilted(boss()), None),
    "boss-chamfered": (boss_chamfered, None),
    "hole": (hole, None),
    "counterbore": (counterbore, None),
    "shaft": (shaft, None),
    # The CAD faces of these two only describe the part before it is bent.
    "boss-elliptic": (boss, elliptic),
    "boss-drafted": (boss, drafted),
}


def write(name, shape, bend, dest):
    solids = shape.Solids
    if len(solids) != 1 or not solids[0].isClosed() or not shape.isValid():
        raise ValueError(f"{name}: expected one valid closed solid")
    mesh = MeshPart.meshFromShape(
        Shape=shape,
        LinearDeflection=DEFLECTION[0],
        AngularDeflection=DEFLECTION[1],
        Relative=False,
        Segments=True,
    )
    if mesh.countSegments() != len(shape.Faces):
        raise ValueError(f"{name}: missing face segments")
    data = bytearray(80) + struct.pack("<I", mesh.CountFacets)
    facets = mesh.Facets
    faces, start = [], 0
    for i, face in enumerate(shape.Faces):
        ids = mesh.getSegment(i)
        for idx in ids:
            points = [Vector(*p) for p in facets[idx].Points]
            normal = Vector(*facets[idx].Normal)
            if bend:
                points, normal = [bend(p) for p in points], Vector()
            data.extend(struct.pack("<12fH", *normal, *points[0], *points[1], *points[2], 0))
        family = FAMILIES[face.Surface.TypeId.split("::")[-1]]
        row = dict(family=family, triangles=[start, start + len(ids)])
        if family == "cylinder":
            row["radius_mm"] = round(face.Surface.Radius, 9)
        elif family == "torus":
            row["radius_mm"] = round(face.Surface.MinorRadius, 9)
        faces.append(row)
        start += len(ids)
    if start != mesh.CountFacets:
        raise ValueError(f"{name}: triangles claimed by no face or by several")
    (dest / f"{name}.stl").write_bytes(data)
    case = dict(kind="refused" if bend else "solid", triangles=start, faces=faces)
    if not bend:
        # The plain bounding box would read the triangulation made just above.
        box = shape.optimalBoundingBox(False)
        case["volume_mm3"] = round(shape.Volume, 9)
        case["bounds_mm"] = [
            [box.XMin, box.YMin, box.ZMin],
            [box.XMax, box.YMax, box.ZMax],
        ]
    return dict(case, sha256=hashlib.sha256(data).hexdigest())


def main():
    dest = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "fixtures/two_fillets"
    dest.mkdir(parents=True, exist_ok=True)
    cases = {}
    for name, (build, bend) in CASES.items():
        cases[name] = write(name, build(), bend, dest)
        families = [f["family"] for f in cases[name]["faces"]]
        print(name, cases[name]["triangles"], {f: families.count(f) for f in sorted(set(families))})
    manifest = dict(
        unit="mm",
        freecad=".".join(FreeCAD.Version()[:3]),
        occ=Part.OCC_VERSION,
        deflection=DEFLECTION,
        cases=cases,
    )
    (dest / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n")


if __name__ == "__main__":
    main()
