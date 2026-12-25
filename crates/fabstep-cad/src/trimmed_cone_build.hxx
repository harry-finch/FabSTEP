// Complete conical faces between one circle and flat sides parallel to the
// axis. Included inside the native unit's anonymous namespace.
namespace trimmed_cone {
// A wide side of a large part needs more cubic spans than a band edge.
constexpr int max_intervals = 512;
constexpr int max_trace_poles = 3 * max_intervals + 1;
const CadFailure invalid{
    invalid_model, "Le chanfrein conique ne rejoint pas son anneau, ses faces planes ou ses sommets."};

gp_Hypr curve(const HyperbolicArcData& arc) {
  const auto axis = direction(arc.axis), major = direction(arc.major_direction);
  if (std::abs(axis.Dot(major)) > 1.e-9 || !(arc.major > Precision::Confusion()) ||
      !(arc.minor > Precision::Confusion()))
    throw invalid;
  return gp_Hypr(gp_Ax2(point_at(arc.center, 0), axis, major), arc.major, arc.minor);
}

// The seam starts on a corner, so that every trim edge spans one whole side.
// Edges are built here, then reused as they are by the adjoining flat faces.
TopoDS_Face build(const TrimmedConeData& cone, const HyperbolicArcData* arcs,
                  const MixedRingData* rings, const double* points, IndexedWires& wires,
                  std::vector<TopoDS_Edge>& rims, std::vector<TopoDS_Edge>& shared,
                  size_t first_slot) {
  const double tol = Precision::Confusion(), turn = 2. * std::acos(-1.);
  const auto& ring = rings[cone.ring];
  const auto apex = point_at(cone.apex, 0), center = point_at(ring.center, 0);
  const auto up = direction(ring.axis);
  const gp_Vec z(up), rise(apex, center);
  const double height = rise.Dot(z);
  if (!(height > tol) || rise.Crossed(z).Magnitude() > tol || !(ring.radius > tol) ||
      cone.arc_count < 3 || !rims[cone.ring].IsNull())
    throw invalid;
  const double angle = std::atan2(ring.radius, height), cosine = std::cos(angle);
  const auto* trims = arcs + cone.first_arc;
  const gp_Vec first(center, point_at(points, trims[0].vertices[0]));
  const double axial = first.Dot(z);
  const gp_Dir start(first - z * axial);
  const gp_Ax3 frame(center, up, start);
  const Handle(Geom_ConicalSurface) support = new Geom_ConicalSurface(frame, angle, ring.radius);
  const bool above = axial > 0.;
  const double length = std::abs(axial) / cosine;
  if (!(length > tol)) throw invalid;

  BRep_Builder builder;
  TopoDS_Face face;
  builder.MakeFace(face, support, tol);
  const auto corner = [&](size_t index) {
    TopoDS_Vertex vertex;
    builder.MakeVertex(vertex, point_at(points, index), tol);
    return wires.canonical_vertex(index, vertex);
  };
  const gp_Circ circle(gp_Ax2(center, up, start), ring.radius);
  TopoDS_Vertex base;
  builder.MakeVertex(base, center.Translated(gp_Vec(start) * ring.radius), tol);
  const auto rim = BRepBuilderAPI_MakeEdge(new Geom_Circle(circle), base, base, 0., turn).Edge();
  builder.UpdateEdge(rim, new Geom2d_Line(gp_Pnt2d(0., 0.), gp_Dir2d(1., 0.)), face, tol);
  builder.Range(rim, face, 0., turn);

  const auto top = corner(trims[0].vertices[0]);
  const gp_Vec along(BRep_Tool::Pnt(base), BRep_Tool::Pnt(top));
  if (std::abs(along.Magnitude() - length) > tol) throw invalid;
  BRepBuilderAPI_MakeEdge make_seam(new Geom_Line(BRep_Tool::Pnt(base), gp_Dir(along)), base, top,
                                    0., along.Magnitude());
  if (!make_seam.IsDone()) throw invalid;
  const auto seam = make_seam.Edge();
  const gp_Dir2d travel(0., above ? 1. : -1.);
  const Handle(Geom2d_Curve) low = new Geom2d_Line(gp_Pnt2d(0., 0.), travel);
  const Handle(Geom2d_Curve) high = new Geom2d_Line(gp_Pnt2d(turn, 0.), travel);
  // First curve for the forward use of the seam, second for the reversed one.
  builder.UpdateEdge(seam, above ? high : low, above ? low : high, face, tol);
  builder.Range(seam, face, 0., along.Magnitude());

  double azimuth = 0.;
  std::vector<TopoDS_Edge> edges;
  for (size_t i = 0; i < cone.arc_count; ++i) {
    const auto& arc = trims[i];
    const auto& next = trims[(i + 1) % cone.arc_count];
    const auto conic = curve(arc);
    if (arc.vertices[1] != next.vertices[0] || !(arc.parameters[1] > arc.parameters[0]) ||
        !gp_Dir(arc.axis[0], arc.axis[1], arc.axis[2]).IsNormal(up, 1.e-9))
      throw invalid;
    const double middle = (arc.parameters[0] + arc.parameters[1]) * .5;
    // Three points fix the conic once its plane is parallel to the cone axis.
    for (const double t : {arc.parameters[0], middle, arc.parameters[1]}) {
      const gp_Vec p(apex, ElCLib::Value(t, conic));
      const double h = p.Dot(z);
      if (!(h > tol) || std::abs((p - z * h).Magnitude() - h * std::tan(angle)) * cosine > tol ||
          (gp_Vec(center, ElCLib::Value(t, conic)).Dot(z) > 0.) != above)
        throw invalid;
    }
    BRepBuilderAPI_MakeEdge make(new Geom_Hyperbola(conic), corner(arc.vertices[0]),
                                 corner(arc.vertices[1]), arc.parameters[0], arc.parameters[1]);
    if (!make.IsDone()) throw invalid;
    const auto edge = make.Edge();
    const auto azimuth_at = [&](double t) {
      const gp_Vec p(center, ElCLib::Value(t, conic));
      return std::atan2(p.Dot(gp_Vec(frame.YDirection())), p.Dot(gp_Vec(start)));
    };
    const double step = std::remainder(azimuth_at(arc.parameters[1]) - azimuth_at(arc.parameters[0]), turn);
    if (!(step > 0.)) throw invalid;
    set_elliptic_pcurve(face, edge, frame, cosine, azimuth + step * .5, 0., max_intervals);
    azimuth += step;
    shared[first_slot + cone.first_arc + i] = edge;
    edges.push_back(edge);
  }
  if (std::abs(azimuth - turn) > 1.e-9) throw invalid;

  TopoDS_Wire wire;
  builder.MakeWire(wire);
  const auto use = [&](const TopoDS_Edge& edge, bool forward) {
    builder.Add(wire, edge.Oriented(forward ? TopAbs_FORWARD : TopAbs_REVERSED));
  };
  if (above) {
    use(rim, true);
    use(seam, true);
    for (auto it = edges.rbegin(); it != edges.rend(); ++it) use(*it, false);
    use(seam, false);
  } else {
    for (const auto& edge : edges) use(edge, true);
    use(seam, false);
    use(rim, false);
    use(seam, true);
  }
  wire.Closed(true);
  builder.Add(face, wire);
  if (!BRepCheck_Analyzer(face, true, false, true).IsValid()) throw invalid;
  rims[cone.ring] = rim;
  return cone.inner ? TopoDS::Face(face.Reversed()) : face;
}

void require_in_plane(const gp_Pln& plane, const HyperbolicArcData& arc) {
  if (!plane.Axis().Direction().IsParallel(direction(arc.axis), 1.e-8) ||
      plane.Distance(point_at(arc.center, 0)) > Precision::Confusion())
    throw CadFailure{invalid_model, "L’arc d’hyperbole sort du plan de sa face."};
}
} // namespace trimmed_cone
