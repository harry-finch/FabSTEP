"""Conical chamfers cut by flat sides, modelled and meshed by FreeCAD.

The dimensions are chosen here and never read by FabSTEP. Every triangle keeps
the index of the CAD face that produced it, so the tests can compare a whole
partition instead of face counts. See fixtures/trimmed_cones/README.md.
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
FAMILIES = {"GeomPlane": "plane", "GeomCylinder": "cylinder", "GeomCone": "cone"}
Z = Vector(0, 0, 1)


def prism(flats, height, turn=17.0, base=0.0):
    """Upright prism whose side i lies at flats[i] from the axis."""
    count = len(flats)
    angles = [math.radians(turn) + math.tau * i / count for i in range(count)]
    points = []
    for i in range(count):
        a, b = angles[i], angles[(i + 1) % count]
        d, e = flats[i], flats[(i + 1) % count]
        sine = math.sin(b - a)
        x = (d * math.sin(b) - e * math.sin(a)) / sine
        y = (e * math.cos(a) - d * math.cos(b)) / sine
        points.append(Vector(x, y, base))
    return Part.Face(Part.makePolygon(points + points[:1])).extrude(Z * height)


def chamfered(shape, radius, z, slope, down):
    """Keep what lies inside a cone of the given radius at height z."""
    reach = 20.0
    wide = radius + reach * slope
    if down:
        cone = Part.makeCone(wide, radius, reach, Vector(0, 0, z - reach))
    else:
        cone = Part.makeCone(radius, wide, reach, Vector(0, 0, z))
    return shape.common(cone)


def bored(shape, radius, height, size=0.6):
    bore = Part.makeCylinder(radius, height + 2, Vector(0, 0, -1))
    low = Part.makeCone(radius + size, radius, size)
    high = Part.makeCone(radius, radius + size, size, Vector(0, 0, height - size))
    return shape.cut(bore.fuse([low, high])).removeSplitter()


def nut(flats=(6.5,) * 6, height=6.5, ring=6.3):
    shape = chamfered(prism(flats, height), ring, height, math.sqrt(3), True)
    return bored(chamfered(shape, ring, 0, math.sqrt(3), False), 3.4, height)


def bolt():
    head = chamfered(prism((6.5,) * 6, 5.3, base=12.0), 6.2, 17.3, math.sqrt(3), True)
    shank = Part.makeCylinder(4, 11, Vector(0, 0, 1)).fuse(Part.makeCone(3.2, 4, 1))
    return head.fuse(shank).removeSplitter()


def socket():
    """A hexagonal recess entered through a 90 degree countersink."""
    body = Part.makeCylinder(6.5, 8)
    recess = prism((3.0,) * 6, 8.0, base=4.0)
    return body.cut(recess.fuse(Part.makeCone(1.7, 3.7, 2.0, Vector(0, 0, 6.0)))).removeSplitter()


def standoff():
    """Chamfered at both ends, with a blind hole drilled in the middle of a side."""
    shape = chamfered(prism((4.0,) * 6, 14.0), 3.9, 14.0, math.sqrt(3), True)
    shape = chamfered(shape, 3.9, 0, math.sqrt(3), False)
    out = Vector(math.cos(math.radians(17)), math.sin(math.radians(17)), 0)
    return shape.cut(Part.makeCylinder(1.2, 3.0, out * 2.0 + Z * 7, out)).removeSplitter()


def tilted(shape):
    """A pose along none of the file axes, so f32 rounds each vertex alone."""
    out = shape.copy()
    out.rotate(Vector(), Vector(1, 3, 2), math.degrees(0.89))
    out.translate(Vector(15, -7, 21))
    return out


def tapered(p):
    """Every side leans by 0.02 mm over the height: still flat, not upright."""
    k = 1 + 0.02 / 6.5 * p.z / 6.5
    return Vector(p.x * k, p.y * k, p.z)


def crowned(p):
    """Bend the straight chamfer of the bolt head by up to 0.02 mm."""
    r = math.hypot(p.x, p.y)
    if p.z < 16 or r < 6.21:
        return p
    t = min((r - 6.2) / (7.5 - 6.2), 1)
    return Vector(p.x, p.y, p.z + 0.08 * t * (1 - t))


CASES = {
    "nut": (nut, None),
    "nut-tilted": (lambda: tilted(nut()), None),
    "nut-uneven": (lambda: nut((6.5, 6.7, 6.4, 6.6, 6.5, 6.8)), None),
    "nut-square": (lambda: nut((6.5,) * 4), None),
    "bolt": (bolt, None),
    "bolt-tilted": (lambda: tilted(bolt()), None),
    "socket": (socket, None),
    "standoff": (standoff, None),
    # The CAD faces of these two only describe the part before it is bent.
    "nut-tapered": (nut, tapered),
    "bolt-crowned": (bolt, crowned),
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
        faces.append(row)
        start += len(ids)
    if start != mesh.CountFacets:
        raise ValueError(f"{name}: triangles claimed by no face or by several")
    (dest / f"{name}.stl").write_bytes(data)
    case = dict(kind="refused" if bend else "solid", triangles=start, faces=faces)
    if not bend:
        # The optimal box of OCCT misses the top of an oblique hyperbola. Every
        # face here is flat or ruled: its extreme points lie on its edges.
        points = [p for e in shape.Edges for p in e.discretize(Number=4001)]
        case["volume_mm3"] = round(shape.Volume, 9)
        case["bounds_mm"] = [
            [pick(p[i] for p in points) for i in range(3)] for pick in (min, max)
        ]
    return dict(case, sha256=hashlib.sha256(data).hexdigest())


def main():
    dest = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "fixtures/trimmed_cones"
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
