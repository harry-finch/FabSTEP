#pragma once
#include <TopoDS_Shape.hxx>
#include <TopoDS_Edge.hxx>
#include <utility>
#include <vector>

struct DrilledShaftData {
  double origin[3], shaft[3], bore[3], height, radius, bore_radius, offset, level;
  // Radius of the coaxial hole of a tube, zero for a solid shaft.
  double inner_radius;
};
struct DrilledShaftProof {
  std::vector<std::pair<TopoDS_Edge, double>> mesh_edges;
  DrilledShaftData domain;
  double volume_low, volume_high;
};
// Two planes, then two cylinders on a shaft or three on a tube.
bool drilled_shaft_faces(const TopoDS_Shape &);
DrilledShaftProof verify_drilled_shaft(const TopoDS_Shape &, double deflection);
bool same_shaft_geometry(const DrilledShaftData &, const DrilledShaftData &);
