//! Independently check the two cap rings and every source trim witness
//! before passing scalar dimensions to the OCCT cylinder/cylinder builder.
use super::*;

#[repr(C)]
struct NativeDrilledShaft {
    origin: [f64; 3],
    shaft: [f64; 3],
    bore: [f64; 3],
    height: f64,
    radius: f64,
    bore_radius: f64,
    offset: f64,
    level: f64,
    /// Zero for a solid shaft.
    inner_radius: f64,
}
unsafe extern "C" {
    fn fabstep_build_drilled_shaft(
        d: *const NativeDrilledShaft,
        tokens: *const usize,
        out: *mut NativeStep,
        error: *mut c_char,
        capacity: usize,
    ) -> i32;
}
pub(super) fn build(
    model: &RoundedModel,
    tokens: Option<SurfaceTokens<'_>>,
) -> Result<ValidatedStep, FabError> {
    let invalid = || {
        FabError::new(
            "cad.invalid_model",
            "Les faces ou les contours de l’arbre percé sont incohérents.",
        )
    };
    let s = model.drilled_shaft.as_deref().ok_or_else(invalid)?;
    let m = &model.revolved.mixed;
    // One coaxial wall for a shaft, two for a tube.
    let walls = 1 + usize::from(s.tube.is_some());
    if !m.arcs.is_empty()
        || !m.elliptic_arcs.is_empty()
        || !m.cylinders.is_empty()
        || !m.partial_cylinders.is_empty()
        || !model.revolved.cones.is_empty()
        || !model.partial_cones.is_empty()
        || !model.tori.is_empty()
        || !model.spheres.is_empty()
        || !model.octants.is_empty()
        || !model.torus_sectors.is_empty()
        || model.smooth_revolution.is_some()
        || model.cross_drill.is_some()
        || model.linear_blend.is_some()
        || model.unequal_pocket.is_some()
        || m.planes.len() != 2
        || m.rings.len() != 2 * walls
        || !s.valid_witnesses(&m.vertices)
    {
        return Err(invalid());
    }
    let radii = [
        s.radius_mm,
        s.tube.as_ref().map_or(s.radius_mm, |t| t.radius_mm),
    ];
    for (ring, r) in m.rings.iter().enumerate() {
        let (i, wall) = (ring % 2, ring / 2);
        let p = &m.planes[i];
        let sign = if i == 0 { -1. } else { 1. };
        let z = if i == 0 { 0. } else { s.height_mm };
        if p.loops.len() != walls
            || !matches!(p.loops[wall], MixedLoop::Circle { ring: found } if found == ring)
            || !r.radius_mm.is_finite()
            || (r.radius_mm - radii[wall]).abs() > 1e-8
            || (0..3).any(|j| {
                [
                    (r.center[j] - (s.origin[j] + s.shaft_axis[j] * z)).abs(),
                    (r.axis[j] - s.shaft_axis[j]).abs(),
                    (p.normal[j] - sign * s.shaft_axis[j]).abs(),
                ]
                .into_iter()
                .any(|v| !v.is_finite() || v > 1e-7)
            })
        {
            return Err(invalid());
        }
    }
    let native = NativeDrilledShaft {
        origin: s.origin,
        shaft: s.shaft_axis,
        bore: s.bore_axis,
        height: s.height_mm,
        radius: s.radius_mm,
        bore_radius: s.bore_radius_mm,
        offset: s.bore_offset_mm,
        level: s.bore_height_mm,
        inner_radius: s.tube.as_ref().map_or(0., |t| t.radius_mm),
    };
    let ids = tokens.map(|t| {
        [
            t.planes[0],
            t.planes[1],
            t.cylinders[0],
            t.cylinders[1],
            t.cylinders.get(2).copied().unwrap_or_default(),
        ]
    });
    native_step(|out, error, capacity| unsafe {
        fabstep_build_drilled_shaft(
            &native,
            ids.as_ref().map_or(std::ptr::null(), |a| a.as_ptr()),
            out,
            error,
            capacity,
        )
    })
}

#[cfg(test)]
mod ffi_tests {
    use super::*;
    use std::ptr::null;

    #[test]
    fn missing_geometry_returns_a_native_error() {
        let code = native_step(|output, error, capacity| unsafe {
            fabstep_build_drilled_shaft(null(), null(), output, error, capacity)
        })
        .err()
        .unwrap()
        .code;
        assert_eq!(code, "cad.invalid_model");
    }
}
