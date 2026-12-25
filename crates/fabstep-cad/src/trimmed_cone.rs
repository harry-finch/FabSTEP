//! Input contract of the conical chamfers cut by flat sides. The core proves the
//! source coverage; every index, orientation and incidence is checked again here.
use super::{
    unit_direction, FabError, MixedModel, NativeHyperbolicArc, NativeMixedRing, NativeTrimmedCone,
    RoundedModel, TrimmedCone,
};

pub(super) fn invalid() -> FabError {
    FabError::new(
        "cad.invalid_model",
        "Un chanfrein conique doit relier un anneau plan et une chaîne fermée de faces planes.",
    )
}

/// These cones only join ordinary flat and complete surfaces.
pub(super) fn admits(model: &RoundedModel) -> bool {
    model.unequal_pocket.is_none()
        && model.torus_sectors.is_empty()
        && model.octants.is_empty()
        && model.linear_blend.is_none()
        && model.cross_drill.is_none()
        && model.drilled_shaft.is_none()
        && model.smooth_revolution.is_none()
        && model.spheres.iter().all(|s| s.rings.is_some())
        && model.tori.iter().all(|t| t.rings.is_some())
}

/// Arcs renumbered cone after cone, in the order of their chains.
pub(super) struct Trims {
    pub cones: Vec<NativeTrimmedCone>,
    pub arcs: Vec<NativeHyperbolicArc>,
    slots: Vec<usize>,
    /// Whether the cone of each native arc bounds a recess.
    inner: Vec<bool>,
}

impl Trims {
    pub fn new(
        model: &MixedModel,
        cones: &[TrimmedCone],
        rings: &[NativeMixedRing],
        ring_walls: &mut [u8],
    ) -> Result<Self, FabError> {
        let source = &model.hyperbolic_arcs;
        let mut slots = vec![usize::MAX; source.len()];
        let mut out = Self {
            cones: Vec::with_capacity(cones.len()),
            arcs: Vec::with_capacity(source.len()),
            slots: Vec::new(),
            inner: Vec::with_capacity(source.len()),
        };
        for cone in cones {
            let walls = ring_walls.get_mut(cone.ring).ok_or_else(invalid)?;
            if *walls != 0
                || rings[cone.ring].radius == 0.
                || cone.apex.iter().any(|v| !v.is_finite())
                || cone.arcs.len() < 3
            {
                return Err(invalid());
            }
            *walls = 1;
            out.cones.push(NativeTrimmedCone {
                apex: cone.apex,
                ring: cone.ring,
                first_arc: out.arcs.len(),
                arc_count: cone.arcs.len(),
                inner: i32::from(cone.inner),
            });
            for (i, &index) in cone.arcs.iter().enumerate() {
                let arc = source.get(index).ok_or_else(invalid)?;
                let next = source
                    .get(cone.arcs[(i + 1) % cone.arcs.len()])
                    .ok_or_else(invalid)?;
                let [from, to] = arc.parameters;
                if slots[index] != usize::MAX
                    || arc.vertices[1] != next.vertices[0]
                    || arc.vertices[0] == arc.vertices[1]
                    || arc.vertices.iter().any(|&v| v >= model.vertices.len())
                    || arc.center.iter().any(|v| !v.is_finite())
                    || !unit_direction(&arc.axis)
                    || !unit_direction(&arc.major_direction)
                    || [arc.major_mm, arc.minor_mm]
                        .iter()
                        .any(|v| !v.is_finite() || *v <= 0.)
                    || !from.is_finite()
                    || !to.is_finite()
                    || to <= from
                    || from.abs().max(to.abs()) > 20.
                {
                    return Err(invalid());
                }
                slots[index] = out.arcs.len();
                out.inner.push(cone.inner);
                out.arcs.push(NativeHyperbolicArc {
                    center: arc.center,
                    axis: arc.axis,
                    major_direction: arc.major_direction,
                    major: arc.major_mm,
                    minor: arc.minor_mm,
                    parameters: arc.parameters,
                    vertices: arc.vertices,
                });
            }
        }
        if slots.contains(&usize::MAX) {
            return Err(invalid());
        }
        out.slots = slots;
        Ok(out)
    }

    /// Native slot, directed end points and twice the area between the chord
    /// and the arc, for the only flat face using this arc.
    pub fn side(
        &self,
        index: usize,
        reversed: bool,
        normal: [f64; 3],
        used: &mut [bool],
    ) -> Result<(usize, [usize; 2], f64), FabError> {
        let slot = *self.slots.get(index).ok_or_else(invalid)?;
        if std::mem::replace(&mut used[slot], true) {
            return Err(invalid());
        }
        let arc = &self.arcs[slot];
        let along: f64 = arc.axis.iter().zip(normal).map(|(a, b)| a * b).sum();
        // Sewing would silently turn a face around: the material side of the
        // cone must agree with its flat neighbours here.
        let expected = if self.inner[slot] { 1. } else { -1. };
        if (along - expected).abs() > 1e-9 {
            return Err(invalid());
        }
        let sweep = arc.parameters[1] - arc.parameters[0];
        let area = along * arc.major * arc.minor * (sweep - sweep.sinh());
        let [a, b] = arc.vertices;
        Ok(if reversed {
            (slot, [b, a], -area)
        } else {
            (slot, [a, b], area)
        })
    }
}
