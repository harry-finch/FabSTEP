// Check of the conical chamfers of a solid, before and after the STEP transfer.
namespace trimmed_cone {
struct Trim {
  TopoDS_Edge edge;
  TopoDS_Face wall, side;
};

struct Proof {
  TopTools_IndexedMapOfShape cones;
  std::vector<Trim> trims;
};

// Certify every hyperbola of a solid as the cut of a complete cone by a flat
// side parallel to its axis. Both surfaces must carry the edge.
Proof verify(const TopoDS_Shape& shape, Status stage) {
  constexpr double eps = 5.e-7;
  const auto need = [&](bool ok) {
    if (!ok) throw CadFailure{stage, "Un chanfrein conique coupé par des faces planes a changé."};
  };
  Proof proof;
  // Most solids have no such face: avoid the ancestor map of a faceted body.
  bool present = false;
  for (TopExp_Explorer f(shape, TopAbs_FACE); f.More() && !present; f.Next()) {
    if (BRepAdaptor_Surface(TopoDS::Face(f.Current()), false).GetType() != GeomAbs_Cone) continue;
    for (TopExp_Explorer e(f.Current(), TopAbs_EDGE); e.More() && !present; e.Next()) {
      const auto edge = TopoDS::Edge(e.Current());
      present = !BRep_Tool::Degenerated(edge) &&
                BRepAdaptor_Curve(edge).GetType() == GeomAbs_Hyperbola;
    }
  }
  if (!present) return proof;
  TopTools_IndexedDataMapOfShapeListOfShape owners;
  TopExp::MapShapesAndUniqueAncestors(shape, TopAbs_EDGE, TopAbs_FACE, owners);
  auto& cones = proof.cones;
  std::vector<size_t> trims;
  for (int i = 1; i <= owners.Extent(); ++i) {
    const auto edge = TopoDS::Edge(owners.FindKey(i));
    if (BRep_Tool::Degenerated(edge)) continue;
    const BRepAdaptor_Curve c(edge);
    if (c.GetType() != GeomAbs_Hyperbola) continue;
    const auto& pair = owners(i);
    need(pair.Extent() == 2 && BRep_Tool::Tolerance(edge) <= eps);
    auto wall = TopoDS::Face(pair.First()), side = TopoDS::Face(pair.Last());
    if (BRepAdaptor_Surface(wall, false).GetType() == GeomAbs_Plane) std::swap(wall, side);
    const BRepAdaptor_Surface conical(wall), flat(side, false);
    need(conical.GetType() == GeomAbs_Cone && flat.GetType() == GeomAbs_Plane &&
         conical.LastUParameter() - conical.FirstUParameter() > 2. * std::acos(-1.) - 1.e-9);
    const auto cone = conical.Cone();
    const auto plane = flat.Plane();
    const gp_Vec axis(cone.Axis().Direction());
    need(cone.Axis().Direction().IsNormal(plane.Axis().Direction(), 1.e-8));
    const double first = c.FirstParameter(), last = c.LastParameter();
    for (int k = 0; k <= 8; ++k) {
      const auto p = c.Value(first + (last - first) * k / 8.);
      const gp_Vec v(cone.Location(), p);
      const double h = v.Dot(axis);
      const double radius = cone.RefRadius() + h * std::tan(cone.SemiAngle());
      need(radius > eps && plane.Distance(p) < eps &&
           std::abs((v - axis * h).Magnitude() - radius) < eps);
    }
    oblique_lip::check_trace(wall, edge, stage, max_trace_poles);
    oblique_lip::check_trace(side, edge, stage);
    const auto slot = static_cast<size_t>(cones.Add(wall));
    if (trims.size() < slot) trims.resize(slot);
    ++trims[slot - 1];
    proof.trims.push_back({edge, wall, side});
  }
  for (int i = 1; i <= cones.Extent(); ++i) {
    // One circle, one seam met twice, and nothing but certified hyperbolas.
    size_t circles = 0, lines = 0, hyperbolas = 0, others = 0;
    for (TopExp_Explorer it(cones(i), TopAbs_EDGE); it.More(); it.Next()) {
      const auto edge = TopoDS::Edge(it.Current());
      need(!BRep_Tool::Degenerated(edge));
      const auto kind = BRepAdaptor_Curve(edge).GetType();
      if (kind == GeomAbs_Circle) ++circles;
      else if (kind == GeomAbs_Line) ++lines;
      else if (kind == GeomAbs_Hyperbola) ++hyperbolas;
      else ++others;
    }
    need(circles == 1 && lines == 2 && others == 0 && hyperbolas == trims[size_t(i) - 1] &&
         hyperbolas >= 3);
  }
  return proof;
}

// A side parallel to the axis cuts one nappe along a single branch, which is a
// graph over the direction across the side. When the whole side stays between
// the ends of the shared arc, both faces can only meet on that arc.
bool meets_only_on_edge(const Trim& trim) {
  constexpr double eps = 1.e-7;
  const BRepAdaptor_Curve arc(trim.edge);
  const auto conic = arc.Hyperbola();
  const gp_Vec across(conic.YAxis().Direction());
  const auto offset = [&](const gp_Pnt& p) { return gp_Vec(conic.Location(), p).Dot(across); };
  const double low = offset(arc.Value(arc.FirstParameter())) - eps,
               high = offset(arc.Value(arc.LastParameter())) + eps;
  for (TopExp_Explorer it(trim.side, TopAbs_EDGE); it.More(); it.Next()) {
    const BRepAdaptor_Curve c(TopoDS::Edge(it.Current()));
    double from = offset(c.Value(c.FirstParameter())), to = offset(c.Value(c.LastParameter()));
    if (from > to) std::swap(from, to);
    if (c.GetType() == GeomAbs_Circle) {
      from = offset(c.Circle().Location()) - c.Circle().Radius();
      to = offset(c.Circle().Location()) + c.Circle().Radius();
    } else if (c.GetType() == GeomAbs_Hyperbola) {
      if (!c.Hyperbola().YAxis().Direction().IsParallel(conic.YAxis().Direction(), 1.e-9))
        return false;
    } else if (c.GetType() != GeomAbs_Line) {
      return false;
    }
    if (from < low || to > high) return false;
  }
  return true;
}

// OCCT can keep a piece of section a few nanometres long at a corner of such
// an arc and report both faces. Accept that report only with the proof above.
bool interferes(BRepAlgoAPI_Check& check, const Proof& proof) {
  if (check.HasErrors()) return true;
  for (const auto& fault : check.Result()) {
    if (fault.GetCheckStatus() != BOPAlgo_SelfIntersect) return true;
    TopTools_IndexedMapOfShape shapes;
    for (const auto& x : fault.GetFaultyShapes1()) shapes.Add(x);
    for (const auto& x : fault.GetFaultyShapes2()) shapes.Add(x);
    if (shapes.Extent() != 2) return true;
    const bool harmless = std::any_of(proof.trims.begin(), proof.trims.end(), [&](const Trim& t) {
      return shapes.Contains(t.wall) && shapes.Contains(t.side) && meets_only_on_edge(t);
    });
    if (!harmless) return true;
  }
  return false;
}

// Ends and stationary points of each coordinate along an arc of hyperbola.
// OCCT 7.9 misses the latter when the conic is oblique to the axes.
void add_hyperbola(const BRepAdaptor_Curve& c, Bnd_Box& box) {
  const auto h = c.Hyperbola();
  const double first = c.FirstParameter(), last = c.LastParameter();
  box.Add(c.Value(first));
  box.Add(c.Value(last));
  for (int k = 1; k <= 3; ++k) {
    const double a = h.MajorRadius() * h.XAxis().Direction().Coord(k),
                 b = h.MinorRadius() * h.YAxis().Direction().Coord(k);
    if (std::abs(b) >= std::abs(a)) continue; // Monotone coordinate.
    const double t = std::atanh(-b / a);
    if (t > first && t < last) box.Add(c.Value(t));
  }
}

void add_hyperbolas(const TopoDS_Shape& shape, Bnd_Box& box) {
  for (TopExp_Explorer it(shape, TopAbs_EDGE); it.More(); it.Next()) {
    const auto edge = TopoDS::Edge(it.Current());
    if (BRep_Tool::Degenerated(edge)) continue;
    const BRepAdaptor_Curve c(edge);
    if (c.GetType() == GeomAbs_Hyperbola) add_hyperbola(c, box);
  }
}

// A cone is ruled, so its extreme points always lie on its boundary. OCCT
// bounds a trimmed cone by its whole parametric rectangle instead, where the
// corners would run all around. The adjoining faces own every trim and rim.
void add_bounds(const TopTools_IndexedMapOfShape& faces, const Proof& proof, Bnd_Box& box) {
  for (int i = 1; i <= faces.Extent(); ++i) {
    if (proof.cones.Contains(faces(i))) continue;
    if (BRepAdaptor_Surface(TopoDS::Face(faces(i)), false).GetType() != GeomAbs_Plane) {
      BRepBndLib::AddOptimal(faces(i), box, false, false);
      continue;
    }
    for (TopExp_Explorer it(faces(i), TopAbs_EDGE); it.More(); it.Next()) {
      const BRepAdaptor_Curve c(TopoDS::Edge(it.Current()));
      if (c.GetType() == GeomAbs_Hyperbola) add_hyperbola(c, box);
      else BRepBndLib::AddOptimal(it.Current(), box, false, false);
    }
  }
}
} // namespace trimmed_cone
