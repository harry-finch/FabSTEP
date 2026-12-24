"""Retaining rings and pierced tubes modelled and meshed by FreeCAD.

The dimensions are chosen here and never read by FabSTEP. Every triangle keeps
the index of the CAD face that produced it, so the tests can compare a whole
partition instead of face counts. See fixtures/ring_and_pin/README.md.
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
DENSITIES = {"coarse": (0.08, 0.44), "fine": (0.035, 0.30)}
FAMILIES = {"GeomPlane": "plane", "GeomCylinder": "cylinder"}
X, Y, Z = Vector(1, 0, 0), Vector(0, 1, 0), Vector(0, 0, 1)
O = Vector()

RING = dict(
    bore_radius_mm=7.0,
    outer_radius_mm=9.0,
    gap_mm=2.4,
    lug_radius_mm=1.9,
    lug_angle_deg=34.0,
    lug_hole_radius_mm=0.9,
    thickness_mm=1.2,
)
PIN = dict(radius_mm=5.0, inner_mm=3.6, bore_mm=2.6, height_mm=9.0, level_mm=4.2, offset_mm=0.0)
# Bore reach close to the smallest accepted ratio, 1.25.
LIMIT = dict(PIN, inner_mm=3.276)
OFFSET = dict(radius_mm=6.0, inner_mm=4.5, bore_mm=2.0, height_mm=10.0, level_mm=5.5, offset_mm=0.9)


def tilted(shape):
    """A pose along none of the file axes, so f32 rounds each vertex alone."""
    out = shape.copy()
    out.rotate(O, Vector(1, 3, 2), math.degrees(0.89))
    out.translate(Vector(15, -7, 21))
    return out


def ring():
    d = RING
    h = d["thickness_mm"]
    shape = Part.makeCylinder(d["outer_radius_mm"], h)
    lugs = []
    for side in (-1, 1):
        a = math.radians(side * d["lug_angle_deg"])
        lugs.append(Vector(math.cos(a), math.sin(a), 0) * d["outer_radius_mm"])
    for p in lugs:
        shape = shape.fuse(Part.makeCylinder(d["lug_radius_mm"], h, p))
    shape = shape.removeSplitter()
    for p in lugs:
        shape = shape.cut(Part.makeCylinder(d["lug_hole_radius_mm"], h, p))
    shape = shape.cut(Part.makeCylinder(d["bore_radius_mm"], h))
    gap = d["gap_mm"]
    return shape.cut(Part.makeBox(20, gap, h, Vector(0, -gap / 2, 0)))


def tube(d):
    outer = Part.makeCylinder(d["radius_mm"], d["height_mm"])
    return outer.cut(Part.makeCylinder(d["inner_mm"], d["height_mm"]))


def bore(d, start, length):
    at = Vector(start, d["offset_mm"], d["level_mm"])
    return Part.makeCylinder(d["bore_mm"], length, at, X)


def pin(d):
    return tube(d).cut(bore(d, 0, 2 * d["radius_mm"]))


def pin_through():
    """Both walls pierced: six faces, and no single pierced side."""
    return tube(PIN).cut(bore(PIN, -2 * PIN["radius_mm"], 4 * PIN["radius_mm"]))


def pin_blind():
    """The bore stops inside the wall on its own flat floor."""
    d = dict(PIN, bore_mm=1.2)
    return tube(d).cut(bore(d, 4.3, 10))


def pin_slot():
    """Two half cylinders joined by two planes, close to a round bore."""
    low, high = dict(PIN, level_mm=4.0), dict(PIN, level_mm=4.4)
    cut = bore(low, 0, 10).fuse(bore(high, 0, 10))
    b = PIN["bore_mm"]
    cut = cut.fuse(Part.makeBox(10, 2 * b, 0.4, Vector(0, -b, 4.0)))
    return tube(PIN).cut(cut.removeSplitter())


def exact_volume(d, slices=20_000):
    """Tube minus one pierced wall, by the midpoint rule over the bore width.

    CAD mass properties integrate the approximated intersection curves: they
    are only good to about 1e-5 of the volume, less than the tests require.
    """
    big, small, r = d["radius_mm"], d["inner_mm"], d["bore_mm"]
    removed = 0.0
    for i in range(slices):
        t = math.pi * ((i + 0.5) / slices - 0.5)
        y = d["offset_mm"] + r * math.sin(t)
        wall = math.sqrt(big * big - y * y) - math.sqrt(small * small - y * y)
        removed += 2 * (r * math.cos(t)) ** 2 * wall
    ring = math.pi * (big * big - small * small) * d["height_mm"]
    return ring - removed * math.pi / slices


EXACT = {"pin-coarse": PIN, "pin-fine": PIN, "pin-tilted": PIN, "pin-limit": LIMIT, "pin-offset": OFFSET}

CASES = {
    "ring-coarse": (lambda: tilted(ring()), "coarse", "ring"),
    "ring-fine": (lambda: tilted(ring()), "fine", "ring"),
    "ring-flat": (ring, "coarse", "ring"),
    "pin-coarse": (lambda: pin(PIN), "coarse", "pin"),
    "pin-fine": (lambda: pin(PIN), "fine", "pin"),
    "pin-tilted": (lambda: tilted(pin(PIN)), "fine", "pin"),
    "pin-limit": (lambda: pin(LIMIT), "fine", "pin"),
    "pin-offset": (lambda: pin(OFFSET), "fine", "pin"),
    "pin-through": (pin_through, "coarse", "refused"),
    "pin-blind": (pin_blind, "coarse", "refused"),
    "pin-slot": (pin_slot, "coarse", "refused"),
}


def write(name, shape, density, dest):
    solids = shape.Solids
    if len(solids) != 1 or not solids[0].isClosed() or not shape.isValid():
        raise ValueError(f"{name}: expected one valid closed solid")
    linear, angular = DENSITIES[density]
    mesh = MeshPart.meshFromShape(
        Shape=shape,
        LinearDeflection=linear,
        AngularDeflection=angular,
        Relative=False,
        Segments=True,
    )
    if mesh.countSegments() != len(shape.Faces):
        raise ValueError(f"{name}: missing face segments")
    # Group the file by CAD face, in the order of the CAD model.
    data = bytearray(80) + struct.pack("<I", mesh.CountFacets)
    facets = mesh.Facets
    faces, start = [], 0
    for i, face in enumerate(shape.Faces):
        ids = mesh.getSegment(i)
        for idx in ids:
            a, b, c = [Vector(*p) for p in facets[idx].Points]
            data.extend(struct.pack("<12fH", *facets[idx].Normal, *a, *b, *c, 0))
        family = FAMILIES[face.Surface.TypeId.split("::")[-1]]
        row = dict(family=family, triangles=[start, start + len(ids)])
        if family == "cylinder":
            row["radius_mm"] = round(face.Surface.Radius, 9)
        faces.append(row)
        start += len(ids)
    if start != mesh.CountFacets:
        raise ValueError(f"{name}: triangles claimed by no face or by several")
    (dest / f"{name}.stl").write_bytes(data)
    # The plain bounding box would read the triangulation made just above.
    box = shape.optimalBoundingBox(False)
    return dict(
        triangles=start,
        volume_mm3=round(shape.Volume, 9),
        bounds_mm=[
            [box.XMin, box.YMin, box.ZMin],
            [box.XMax, box.YMax, box.ZMax],
        ],
        faces=faces,
        sha256=hashlib.sha256(data).hexdigest(),
    )


def main():
    dest = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "fixtures/ring_and_pin"
    dest.mkdir(parents=True, exist_ok=True)
    cases = {}
    for name, (build, density, kind) in CASES.items():
        case = dict(kind=kind, density=density, **write(name, build(), density, dest))
        if name in EXACT:
            exact = exact_volume(EXACT[name])
            if abs(exact - case["volume_mm3"]) > 2e-5 * exact:
                raise ValueError(f"{name}: volume differs from the CAD model")
            case["cad_volume_mm3"], case["volume_mm3"] = case["volume_mm3"], round(exact, 9)
        cases[name] = case
        families = [f["family"] for f in cases[name]["faces"]]
        print(name, cases[name]["triangles"], families.count("plane"), families.count("cylinder"))
    manifest = dict(
        unit="mm",
        freecad=".".join(FreeCAD.Version()[:3]),
        occ=Part.OCC_VERSION,
        densities=DENSITIES,
        ring=RING,
        pin=PIN,
        pin_limit=LIMIT,
        pin_offset=OFFSET,
        cases=cases,
    )
    (dest / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n")


if __name__ == "__main__":
    main()
