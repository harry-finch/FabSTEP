// Uses the same continuous Hermite/pcurve and degree-one cycle certificates
// as cross_drill, with a convex outer wall and a concave bore between mouths.
// A tube adds a coaxial concave wall: the bore then joins the two walls on one
// side, instead of both sides of the outer one.
#include "drilled_shaft.hxx"
#include "drilled_shaft_volume.hxx"
bool drilled_shaft_faces(const TopoDS_Shape &shape) {
  TopTools_IndexedMapOfShape faces;
  TopExp::MapShapes(shape, TopAbs_FACE, faces);
  if (faces.Extent() != 4 && faces.Extent() != 5)
    return false;
  int planes = 0, cylinders = 0;
  for (int i = 1; i <= faces.Extent(); ++i) {
    const auto type = BRepAdaptor_Surface(TopoDS::Face(faces(i))).GetType();
    planes += type == GeomAbs_Plane;
    cylinders += type == GeomAbs_Cylinder;
  }
  return planes == 2 && planes + cylinders == faces.Extent();
}

DrilledShaftProof verify_drilled_shaft(const TopoDS_Shape &shape, double deflection) {
  constexpr double tol = 1.e-7;
  const char *bad =
      "Les deux supports, les bouchons ou les branches de l’arbre percé sont incohérents.";
  TopTools_IndexedMapOfShape faces;
  TopExp::MapShapes(shape, TopAbs_FACE, faces);
  require(drilled_shaft_faces(shape), bad);
  const bool tube = faces.Extent() == 5;
  TopoDS_Face shaft, bore, hollow;
  std::vector<TopoDS_Face> concave;
  std::vector<TopoDS_Face> caps;
  for (int i = 1; i <= faces.Extent(); ++i) {
    const auto f = TopoDS::Face(faces(i));
    const BRepAdaptor_Surface s(f);
    if (s.GetType() == GeomAbs_Plane) {
      caps.push_back(f);
      continue;
    }
    require(s.GetType() == GeomAbs_Cylinder, bad);
    if (!exterior_cylinder(f, s)) {
      concave.push_back(f);
      continue;
    }
    require(shaft.IsNull(), bad);
    shaft = f;
  }
  require(caps.size() == 2 && !shaft.IsNull() && concave.size() == (tube ? 2 : 1), bad);
  // The coaxial hole follows the shaft axis, the bore crosses it.
  for (const auto &f : concave) {
    const bool coaxial = tube && BRepAdaptor_Surface(f).Cylinder().Axis().Direction().IsParallel(
                                     BRepAdaptor_Surface(shaft).Cylinder().Axis().Direction(), 1.e-9);
    auto &target = coaxial ? hollow : bore;
    require(target.IsNull(), bad);
    target = f;
  }
  require(!bore.IsNull() && hollow.IsNull() == !tube, bad);
  const auto outer = BRepAdaptor_Surface(shaft).Cylinder(),
             inner = BRepAdaptor_Surface(bore).Cylinder();
  const double R = outer.Radius(), r = inner.Radius();
  const auto x = outer.Axis().Direction(), z = inner.Axis().Direction();
  require(R <= 32. + tol && r > 0.1 && std::abs(x.Dot(z)) < 1.e-9, bad);
  const auto y = z.Crossed(x);
  const gp_Vec v(outer.Location(), inner.Location());
  const double offset = v.Dot(gp_Vec(y));
  const auto middle =
      outer.Location().Translated(gp_Vec(x) * v.Dot(gp_Vec(x)) + gp_Vec(y) * offset);
  // The certificate bounds the actual gap between both branches; this ratio
  // only delimits the published domain.
  const double ratio = tube ? 1.25 : 1.5;
  double Ri = 0.;
  if (tube) {
    const auto wall = BRepAdaptor_Surface(hollow).Cylinder();
    Ri = wall.Radius();
    require(gp_Lin(outer.Axis()).Distance(wall.Location()) < tol && R - Ri > 0.1 - tol, bad);
  }
  require((tube ? Ri : R) > ratio * (std::abs(offset) + r), bad);
  std::vector<double> levels;
  for (const auto &f : caps) {
    const auto p = BRepAdaptor_Surface(f).Plane();
    require(x.IsParallel(p.Axis().Direction(), 1.e-9), bad);
    int outside = 0, inside = 0;
    double level = 0.;
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next()) {
      const auto edge = TopoDS::Edge(e.Current());
      const BRepAdaptor_Curve c(edge);
      require(c.GetType() == GeomAbs_Circle && BRep_Tool::IsClosed(edge), bad);
      const auto ring = c.Circle();
      const bool large = std::abs(ring.Radius() - R) < tol;
      require((large || (tube && std::abs(ring.Radius() - Ri) < tol)) &&
                  ring.Axis().Direction().IsParallel(x, 1.e-9) &&
                  gp_Lin(outer.Axis()).Distance(ring.Location()) < tol &&
                  p.Distance(ring.Location()) < tol,
              bad);
      ++(large ? outside : inside);
      level = gp_Vec(middle, ring.Location()).Dot(gp_Vec(x));
    }
    require(outside == 1 && inside == int(tube), bad);
    levels.push_back(level);
  }
  std::sort(levels.begin(), levels.end());
  const double height = levels[1] - levels[0];
  require(levels[0] < -r - 0.1 + tol && levels[1] > r + 0.1 - tol && height <= 32. + tol, bad);
  using namespace cross_drill_lab::certificate_detail;
  size_t remaining = 10000000, leaves = 16384;
  Counter framing{0, remaining};
  Scope frame_scope(framing);
  double cp[3], ax[3], az[3];
  store(cp, middle.XYZ());
  store(ax, x.XYZ());
  store(az, z.XYZ());
  LocalFrame frame(cp, ax, az);
  remaining -= framing.work;
  DrilledShaftProof result{};
  // Mouths on the outer wall, then on the coaxial hole.
  std::array<std::vector<CycleArc>, 2> links;
  std::array<std::vector<cross_drill_lab::Certificate>, 2> certs;
  TopTools_IndexedMapOfShape vertices;
  TopTools_IndexedDataMapOfShapeListOfShape incidence;
  TopExp::MapShapesAndUniqueAncestors(shape, TopAbs_EDGE, TopAbs_FACE, incidence);
  require(incidence.Extent() <= 32, bad);
  for (int j = 1; j <= incidence.Extent(); ++j) {
    const auto edge = TopoDS::Edge(incidence.FindKey(j));
    const auto &adj = incidence.FindFromIndex(j);
    const auto a = TopoDS::Face(adj.First()), b = TopoDS::Face(adj.Last());
    const BRepAdaptor_Curve c(edge);
    if (adj.Extent() == 1) {
      require(BRep_Tool::IsClosed(edge, a) && c.GetType() == GeomAbs_Line, bad);
      continue;
    }
    require(adj.Extent() == 2 &&
                occurrence(edge, a).Orientation() != occurrence(edge, b).Orientation(),
            bad);
    if (a.IsSame(caps[0]) || a.IsSame(caps[1]) || b.IsSame(caps[0]) || b.IsSame(caps[1])) {
      const auto &side = a.IsSame(caps[0]) || a.IsSame(caps[1]) ? b : a;
      require((side.IsSame(shaft) || (tube && side.IsSame(hollow))) &&
                  c.GetType() == GeomAbs_Circle,
              bad);
      continue;
    }
    require(a.IsSame(bore) != b.IsSame(bore), bad);
    const auto &wall = a.IsSame(bore) ? b : a;
    const bool inside = tube && wall.IsSame(hollow);
    require(inside || wall.IsSame(shaft), bad);
    cross_drill_lab::Budget budget;
    budget.tolerance_mm = tol;
    budget.max_work = remaining;
    budget.max_leaves = leaves;
    budget.mesh_deflection_mm = deflection;
    auto cert = cross_drill_lab::certifyEdge(edge, bore, wall, r, inside ? Ri : R, budget, &frame,
                                             offset, true, ratio);
    if (!cert.ok)
      throw std::runtime_error("Arbre percé, certificat d’intersection : " + cert.reason);
    remaining -= cert.work;
    leaves -= cert.leaves;
    const auto use = occurrence(edge, bore);
    const bool forward = use.Orientation() == TopAbs_FORWARD;
    // The bore runs from the inner mouth to the outer one, so the two
    // contours of a tube turn in opposite directions around its axis.
    require(cert.phase_direction * (forward ? 1 : -1) == (inside ? -cert.sign : cert.sign), bad);
    TopoDS_Vertex from, to;
    TopExp::Vertices(use, from, to, true);
    links[inside].push_back({vertices.Add(from), vertices.Add(to), cert.sign, forward});
    result.mesh_edges.push_back({edge, cert.mesh_segments});
    certs[inside].push_back(std::move(cert));
  }
  const auto covered = [&](int wall, int sign) {
    const auto coverage = budgetedBranch(certs[wall], links[wall], sign, tol, remaining, r,
                                         wall ? Ri : R, offset, 0.);
    if (!coverage.ok)
      throw std::runtime_error("Arbre percé, couverture cyclique : " + coverage.reason);
  };
  // Side of the pierced wall along the bore axis; a shaft is open on both.
  int side = 1;
  if (tube) {
    require(!links[0].empty() && !links[1].empty(), bad);
    side = links[0].front().branch;
    for (const auto &group : links)
      for (const auto &link : group)
        require(link.branch == side, bad);
    covered(0, side);
    covered(1, side);
  } else {
    covered(0, -1);
    covered(0, 1);
  }
  BRepClass3d_SolidClassifier classifier(shape);
  const auto probe = [&](const gp_Pnt &p, TopAbs_State state) {
    classifier.Perform(p, tol);
    require(classifier.State() == state, bad);
  };
  probe(middle, TopAbs_OUT);
  if (tube) {
    // Void across the pierced wall, material in the opposite one.
    const gp_Vec through = gp_Vec(z) * (side * (R + Ri) * 0.5);
    probe(middle.Translated(through), TopAbs_OUT);
    probe(middle.Translated(-through - gp_Vec(y) * offset), TopAbs_IN);
  } else {
    probe(middle.Translated(gp_Vec(x) * (levels[1] + r) * 0.5), TopAbs_IN);
  }
  Counter volume_work{0, remaining};
  Scope volume_scope(volume_work);
  auto volume = cross_drill_lab::shaft_volume(height, R, r, offset);
  if (tube) {
    // Half of each through bore is removed: the mean of the bored and the
    // plain cylinder on both radii.
    const auto pierced = [&](double radius) {
      return (cross_drill_lab::shaft_volume(height, radius, r, offset) +
              pi() * square(I(radius)) * I(height)) / I(2.);
    };
    volume = pierced(R) - pierced(Ri);
  }
  const gp_Pnt start = middle.Translated(gp_Vec(x) * levels[0] - gp_Vec(y) * offset);
  auto &d = result.domain;
  store(d.origin, start.XYZ());
  store(d.shaft, x.XYZ());
  store(d.bore, z.XYZ() * side);
  d.radius = R;
  d.bore_radius = r;
  d.height = height;
  d.level = -levels[0];
  d.offset = -side * offset;
  d.inner_radius = Ri;
  result.volume_low = volume.lo;
  result.volume_high = volume.hi;
  return result;
}

// A change of parameter signs leaves the same physical axes and both cap
// centers. An axial shift of the bore preserves the volume and outer bounds
// but changes the two piercing locations.
bool same_shaft_geometry(const DrilledShaftData &a, const DrilledShaftData &b) {
  constexpr double tol = 1.e-7;
  if (std::abs(a.height - b.height) > tol || std::abs(a.radius - b.radius) > tol ||
      std::abs(a.bore_radius - b.bore_radius) > tol ||
      std::abs(a.inner_radius - b.inner_radius) > tol ||
      // A through bore has no sense, but a tube is pierced on one side.
      (a.inner_radius > 0. && dir(a.bore).Dot(dir(b.bore)) <= 0.) ||
      !dir(a.shaft).IsParallel(dir(b.shaft), 1.e-9) || !dir(a.bore).IsParallel(dir(b.bore), 1.e-9))
    return false;
  const auto caps = [](const DrilledShaftData &d) {
    const auto p = point(d.origin);
    return std::array<gp_Pnt, 2>{p, p.Translated(gp_Vec(dir(d.shaft)) * d.height)};
  };
  const auto left = caps(a), right = caps(b);
  if (!((left[0].Distance(right[0]) <= tol && left[1].Distance(right[1]) <= tol) ||
        (left[0].Distance(right[1]) <= tol && left[1].Distance(right[0]) <= tol)))
    return false;
  const auto bore_center = [](const DrilledShaftData &d) {
    const auto z = dir(d.shaft), x = dir(d.bore);
    return point(d.origin).Translated(gp_Vec(z) * d.level + gp_Vec(z.Crossed(x)) * d.offset);
  };
  return bore_center(a).Distance(bore_center(b)) <= tol;
}
