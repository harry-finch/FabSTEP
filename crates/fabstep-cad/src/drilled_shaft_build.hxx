// Build the source-witnessed cylinders in the measured right-handed frame:
// a solid shaft bored through, or a tube bored through one wall only.
// Keep each branch off the periodic seams; replace its pcurves and 3D curve
// together and let the transfer verifier certify both complete loops.
extern "C" int fabstep_build_drilled_shaft(const DrilledShaftData *d, const size_t *tokens,
                                           StepOutput *output, char *error,
                                           size_t capacity) noexcept {
  if (!d) return missing_step_argument(output, error, capacity);
  FaceLabels labels;
  auto *tracked = tokens ? &labels : nullptr;
  const bool tube = d->inner_radius > 0.;
  const size_t faces_expected = tube ? 5 : 4;
  SurfaceCounts expected{2, tube ? 3u : 2u};
  return validated_step(
      [&] {
        const gp_Pnt origin = point_at(d->origin, 0);
        const gp_Dir z = direction(d->shaft), x = direction(d->bore), y = z.Crossed(x);
        const gp_Pnt middle = origin.Translated(gp_Vec(z) * d->level + gp_Vec(y) * d->offset);
        // Put the longitudinal seam of the shaft on the side between both mouths.
        const auto blank =
            BRepPrimAPI_MakeCylinder(gp_Ax2(origin, z, y), d->radius, d->height).Shape();
        // On a tube the tool starts on the central axis, inside the hole.
        const double back = tube ? 0. : 2 * d->radius;
        const auto tool =
            BRepPrimAPI_MakeCylinder(gp_Ax2(middle.Translated(-gp_Vec(x) * back), x, z),
                                     d->bore_radius, back + 2 * d->radius)
                .Shape();
        TopoDS_Shape stock = blank;
        if (tube) {
          BRepAlgoAPI_Cut hollow(
              blank, BRepPrimAPI_MakeCylinder(gp_Ax2(origin.Translated(-gp_Vec(z) * d->height), z, y),
                                              d->inner_radius, 3 * d->height)
                         .Shape());
          if (!hollow.IsDone() || hollow.HasErrors())
            throw CadFailure{invalid_model, "L’alésage du tube est hors du domaine certifié."};
          stock = hollow.Shape();
        }
        BRepAlgoAPI_Cut cut(stock, tool);
        const CadFailure invalid{invalid_model,
                                 "Le perçage transversal de l’arbre est hors du domaine certifié."};
        if (!cut.IsDone() || cut.HasErrors())
          throw invalid;
        TopTools_IndexedMapOfShape solids, faces;
        TopExp::MapShapes(cut.Shape(), TopAbs_SOLID, solids);
        if (solids.Extent() != 1)
          throw invalid;
        const auto solid = TopoDS::Solid(solids(1));
        TopExp::MapShapes(solid, TopAbs_FACE, faces);
        std::array<TopoDS_Face, 5> found;
        for (int i = 1; i <= faces.Extent(); ++i) {
          auto f = TopoDS::Face(faces(i));
          BRepAdaptor_Surface s(f);
          int slot = -1;
          if (s.GetType() == GeomAbs_Plane) {
            const auto pl = s.Plane();
            if (!pl.Axis().Direction().IsParallel(z, 1.e-9))
              throw invalid;
            const double h = gp_Vec(origin, pl.Location()).Dot(gp_Vec(z));
            if (std::abs(h) < 1.e-7)
              slot = 0;
            if (std::abs(h - d->height) < 1.e-7)
              slot = 1;
          } else if (s.GetType() == GeomAbs_Cylinder) {
            const auto cyl = s.Cylinder();
            if (std::abs(cyl.Radius() - d->radius) < 1.e-7 &&
                cyl.Axis().Direction().IsParallel(z, 1.e-9))
              slot = 2;
            if (std::abs(cyl.Radius() - d->bore_radius) < 1.e-7 &&
                cyl.Axis().Direction().IsParallel(x, 1.e-9))
              slot = 3;
            if (tube && std::abs(cyl.Radius() - d->inner_radius) < 1.e-7 &&
                cyl.Axis().Direction().IsParallel(z, 1.e-9))
              slot = 4;
          }
          if (slot < 0 || !found[slot].IsNull())
            throw invalid;
          found[slot] = f;
          if (tracked)
            labels.push_back({f, tokens[slot]});
        }
        for (size_t i = 0; i < faces_expected; ++i)
          if (found[i].IsNull())
            throw invalid;
        for (TopExp_Explorer it(found[3], TopAbs_EDGE); it.More(); it.Next()) {
          auto e = TopoDS::Edge(it.Current());
          const BRepAdaptor_Curve curve(e);
          if (curve.GetType() != GeomAbs_BSplineCurve)
            continue;
          const double reach = gp_Lin(origin, z).Distance(
              curve.Value((curve.FirstParameter() + curve.LastParameter()) / 2.));
          const bool inside =
              tube && std::abs(reach - d->inner_radius) < std::abs(reach - d->radius);
          // A tube accepts a bore closer to its radius. With the default spans
          // the certificate refuses the inner mouth of pin-limit.stl.
          set_cross_drill_junction(e, found[3], found[inside ? 4 : 2], middle, gp_Vec(z),
                                   -gp_Vec(y), gp_Vec(x), 1., 0., -d->offset, d->bore_radius,
                                   inside ? d->inner_radius : d->radius, invalid,
                                   tube ? .075 : .15);
        }
        return solid;
      },
      expected, output, error, capacity, nullptr, tracked, nullptr, nullptr, nullptr, nullptr,
      nullptr, nullptr, d);
}
