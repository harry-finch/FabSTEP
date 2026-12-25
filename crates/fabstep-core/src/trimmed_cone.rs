//! Conical chamfers cut by flat faces parallel to their axis, as on a nut or
//! a hexagonal bolt head.
//!
//! Such a face runs all around its axis. One boundary is a circle shared with
//! a flat end, the other a closed chain of hyperbola arcs, one per side. No
//! curve is fitted: each hyperbola is where the measured cone and the measured
//! side meet, and must pass through every source vertex of its boundary.
//!
//! A side lying at an angle to the file axes carries the single-precision
//! rounding of each vertex. Its corners are therefore placed where the fitted
//! faces meet. The largest displacement is reported and charged to the bound.
use crate::math::*;
use crate::recognition::{fit_circle, Work};
use crate::{
    Analysis, CircularRing, Diagnostic, FabError, HyperbolicArc, MixedLoop, MixedModel, MixedPlane,
    MixedSegment, Options, RoundedFaceRef, RoundedRecognition, Severity, TrimmedCone,
};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{FRAC_PI_4, PI, TAU};

type Edge = (usize, usize);
/// Part of a rim along one side: the side, then its vertices in order.
type Run = (usize, Vec<usize>);

const MAX_CONES: usize = 64;
const MAX_SIDES: usize = 64;
/// Source facets of a chamfer face the same way as the cone they sample.
const FACET_DOT_MIN: f64 = 0.94;
/// A steeper or flatter cone has no reliable apex or slope.
const SLOPE: std::ops::RangeInclusive<f64> = 0.05..=20.;
/// Agreement required by faces sharing a vertex, below the native tolerance.
const JOINT_TOLERANCE_MM: f64 = 2e-8;

fn add(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] + b[i])
}
fn unit(a: V) -> Option<V> {
    let length = norm(a);
    (length.is_finite() && length > 0.).then(|| scale(a, 1. / length))
}
fn edge(a: usize, b: usize) -> Edge {
    (a.min(b), a.max(b))
}

/// Twice the signed area between the chord of an arc and the arc itself.
pub(crate) fn sector_excess(arc: &HyperbolicArc) -> f64 {
    let sweep = arc.parameters[1] - arc.parameters[0];
    // Stable value of t - sinh(t) on a short arc.
    let difference = if sweep.abs() < 1e-2 {
        -sweep.powi(3) * (1. / 6. + sweep.powi(2) / 120. + sweep.powi(4) / 5040.)
    } else {
        sweep - sweep.sinh()
    };
    arc.major_mm * arc.minor_mm * difference
}

/// Divergence flux of a trimmed cone. The part measured from its apex is zero,
/// so only the oriented area of its two boundaries remains.
pub(crate) fn flux(model: &MixedModel, cone: &TrimmedCone, reference: V) -> f64 {
    let ring = &model.rings[cone.ring];
    let axis = scale(
        sub(ring.center, cone.apex),
        1. / norm(sub(ring.center, cone.apex)),
    );
    let mut trim = [0.; 3];
    for &slot in &cone.arcs {
        let arc = &model.hyperbolic_arcs[slot];
        let [p, q] = arc.vertices.map(|v| sub(model.vertices[v], cone.apex));
        trim = add(trim, add(cross(p, q), scale(arc.axis, sector_excess(arc))));
    }
    // The outward area vector opposes the widening direction of the cone.
    let circle = PI * ring.radius_mm.powi(2);
    let widening = dot(trim, axis) * 0.5 > circle;
    let area = sub(scale(axis, circle), scale(trim, 0.5));
    let outward = scale(area, if widening { 1. } else { -1. });
    dot(sub(cone.apex, reference), outward) / 3. * if cone.inner { -1. } else { 1. }
}

/// One candidate, described by source triangles only.
struct Chamfer {
    /// A triangle of the flat end across the ring.
    cap: usize,
    ring: Vec<usize>,
    center: V,
    axis: V,
    radius: f64,
    /// Radius change per millimetre along `axis`.
    slope: f64,
    triangles: BTreeSet<usize>,
    /// Outer boundary, oriented by the source triangles of the cone.
    rim: Vec<usize>,
    inner: bool,
    radial: f64,
    chord: f64,
}

/// One flat side, possibly split in several source regions by its rounding.
struct Side {
    triangles: BTreeSet<usize>,
    normal: V,
    origin: V,
    /// Common direction of the cones it trims.
    axis: Option<V>,
    residual: f64,
}

struct Source<'a> {
    a: &'a Analysis,
    /// Vertices of the model before this step moved any of them.
    base: Vec<V>,
    o: &'a Options,
    adjacency: &'a [Vec<usize>],
    edges: BTreeMap<Edge, [usize; 2]>,
    vertex_triangles: Vec<Vec<usize>>,
    /// Largest distance explained by rounding or by the plane tolerance.
    flat: f64,
}

impl Source<'_> {
    fn point(&self, v: usize) -> V {
        self.a.mesh.vertices[v]
    }
    fn across(&self, triangle: usize, u: usize, v: usize) -> Option<usize> {
        let pair = self.edges.get(&edge(u, v))?;
        Some(if pair[0] == triangle {
            pair[1]
        } else {
            pair[0]
        })
    }
    fn normal(&self, triangle: usize) -> V {
        let [a, b, c] = self.a.mesh.triangles[triangle].map(|v| self.point(v));
        cross(sub(b, a), sub(c, a))
    }
}

/// Add every chamfer whose circle, facets, sides and corners are all witnessed.
/// Anything doubtful leaves the previous result untouched.
pub(crate) fn augment(
    a: &Analysis,
    result: &mut RoundedRecognition,
    o: &Options,
    adjacency: &[Vec<usize>],
) {
    let mut work = Work::default();
    // Running out of this optional budget keeps the facets.
    let _ = reconstruct(a, result, o, adjacency, &mut work);
}

fn reconstruct(
    a: &Analysis,
    result: &mut RoundedRecognition,
    o: &Options,
    adjacency: &[Vec<usize>],
    work: &mut Work,
) -> Result<(), FabError> {
    let model = &result.model.revolved.mixed;
    let rounds: Vec<_> = model
        .planes
        .iter()
        .flat_map(|p| {
            p.loops.iter().filter_map(move |lp| match lp {
                MixedLoop::Polygon { vertices } if vertices.len() >= 12 => Some((p, vertices)),
                _ => None,
            })
        })
        .filter_map(|(p, ids)| Some((ids, p.normal, circle(model, ids, p.normal, o)?)))
        .collect();
    if rounds.is_empty() || rounds.len() > MAX_CONES {
        return Ok(());
    }
    let mut edges = BTreeMap::new();
    let mut vertex_triangles = vec![Vec::new(); a.mesh.vertices.len()];
    for (t, &[i, j, k]) in a.mesh.triangles.iter().enumerate() {
        work.spend(3)?;
        for v in [i, j, k] {
            vertex_triangles[v].push(t);
        }
        for (u, v) in [(i, j), (j, k), (k, i)] {
            edges.entry(edge(u, v)).or_insert([t, t])[1] = t;
        }
    }
    let magnitude = a.mesh.vertices.iter().flatten();
    let magnitude = magnitude.fold(0_f64, |m, c| m.max(c.abs()));
    let source = Source {
        a,
        base: model.vertices.clone(),
        o,
        adjacency,
        edges,
        vertex_triangles,
        flat: o.plane_tolerance_mm.max(magnitude * 2_f64.powi(-22)),
    };
    let mut chamfers = Vec::new();
    for (ids, normal, fit) in rounds {
        if let Some(c) = chamfer(&source, result, ids, normal, fit, work)? {
            chamfers.push(c);
        }
    }
    let mut taken: BTreeSet<usize> = BTreeSet::new();
    chamfers.retain(|c| {
        let free = c.triangles.is_disjoint(&taken);
        taken.extend(&c.triangles);
        free
    });
    if chamfers.is_empty() {
        return Ok(());
    }
    let mut sides: Vec<Side> = Vec::new();
    let mut side_of = BTreeMap::new();
    let mut runs = Vec::new();
    for c in &mut chamfers {
        runs.push(trim(
            &source,
            result,
            c,
            &taken,
            &mut sides,
            &mut side_of,
            work,
        )?);
    }
    // Cones trimmed by the same sides are accepted together, or one by one.
    let mut pending: BTreeSet<usize> = (0..chamfers.len()).filter(|&i| runs[i].is_some()).collect();
    while let Some(first) = pending.pop_first() {
        let mut group = vec![first];
        let touches = |i: usize, j: usize| {
            let (a, b) = (runs[i].as_ref().unwrap(), runs[j].as_ref().unwrap());
            a.iter().any(|(s, _)| b.iter().any(|(t, _)| s == t))
        };
        while let Some(&next) = pending
            .iter()
            .find(|&&j| group.iter().any(|&i| touches(i, j)))
        {
            pending.remove(&next);
            group.push(next);
        }
        let attempt = |result: &RoundedRecognition, group: &[usize], work: &mut Work| {
            let cones: Vec<_> = group
                .iter()
                .map(|&i| (&chamfers[i], runs[i].as_deref().unwrap()))
                .collect();
            assemble(&source, result, &cones, &sides, &side_of, work)
        };
        if let Some(better) = attempt(result, &group, work)? {
            *result = better;
        } else if group.len() > 1 {
            for i in group {
                if let Some(better) = attempt(result, &[i], work)? {
                    *result = better;
                }
            }
        }
    }
    Ok(())
}

struct Fit {
    center: V,
    radius: f64,
    radial: f64,
}

fn frame(axis: V) -> [V; 2] {
    let least = (0..3)
        .min_by(|&i, &j| axis[i].abs().total_cmp(&axis[j].abs()))
        .unwrap();
    let mut helper = [0.; 3];
    helper[least] = 1.;
    let x = cross(helper, axis);
    let x = scale(x, 1. / norm(x));
    [x, cross(axis, x)]
}

fn circle(model: &MixedModel, ids: &[usize], normal: V, o: &Options) -> Option<Fit> {
    let [x, y] = frame(normal);
    let origin = model.vertices[ids[0]];
    let points: Vec<_> = ids
        .iter()
        .map(|&v| {
            let p = sub(model.vertices[v], origin);
            [dot(p, x), dot(p, y)]
        })
        .collect();
    let fit = fit_circle(&points, o.cylinder_fit_tolerance_mm)?;
    Some(Fit {
        center: add(
            origin,
            add(scale(x, fit.center[0]), scale(y, fit.center[1])),
        ),
        radius: fit.radius,
        radial: fit.radial,
    })
}

/// Height along the axis and radius around it.
fn polar(p: V, center: V, axis: V) -> (f64, f64) {
    let d = sub(p, center);
    let h = dot(d, axis);
    (h, norm(sub(d, scale(axis, h))))
}

/// Prove the facets between a circular boundary and an open rim.
fn chamfer(
    s: &Source,
    result: &RoundedRecognition,
    ids: &[usize],
    normal: V,
    fit: Fit,
    work: &mut Work,
) -> Result<Option<Chamfer>, FabError> {
    let tol = s.o.cylinder_fit_tolerance_mm;
    let Some(axis) = unit(normal) else {
        return Ok(None);
    };
    let ring: BTreeSet<usize> = ids.iter().copied().collect();
    let owner = |t: usize| match result.triangle_faces[t] {
        RoundedFaceRef::Plane { index } => Some(index),
        _ => None,
    };
    let first = s.edges[&edge(ids[0], ids[1])];
    let mixed = &result.model.revolved.mixed;
    let is_cap = |t: usize| {
        owner(t).is_some_and(|p| {
            mixed.planes[p].loops.iter().any(
                |lp| matches!(lp, MixedLoop::Polygon { vertices } if vertices.as_slice() == ids),
            )
        })
    };
    let Some(cap) = first.into_iter().find(|&t| is_cap(t)) else {
        return Ok(None);
    };
    let cap_plane = owner(cap);
    let mut seeds = Vec::with_capacity(ids.len());
    // The farthest vertex gives the best conditioned first slope.
    let mut far = (0_f64, 0_f64);
    for (i, &u) in ids.iter().enumerate() {
        work.spend(1)?;
        let v = ids[(i + 1) % ids.len()];
        let Some(t) = s.edges.get(&edge(u, v)).and_then(|pair| {
            let mut others = pair.iter().copied().filter(|&t| owner(t) != cap_plane);
            others.next()
        }) else {
            return Ok(None);
        };
        if owner(t).is_none() {
            return Ok(None);
        }
        for w in s.a.mesh.triangles[t] {
            if !ring.contains(&w) {
                let (h, r) = polar(s.point(w), fit.center, axis);
                if h.abs() > far.0.abs() {
                    far = (h, r);
                }
            }
        }
        seeds.push(t);
    }
    let (height, reach) = far;
    if height.abs() <= 8. * tol {
        return Ok(None);
    }
    let first_slope = (reach - fit.radius) / height;
    if !SLOPE.contains(&first_slope.abs()) {
        return Ok(None);
    }
    let cosine = 1. / first_slope.hypot(1.);
    // Outward direction of the ideal cone at the middle of a facet.
    let facing = |t: usize| {
        let points = s.a.mesh.triangles[t].map(|v| s.point(v));
        let middle = scale(points.into_iter().fold([0.; 3], add), 1. / 3.);
        let d = sub(middle, fit.center);
        let radial = unit(sub(d, scale(axis, dot(d, axis))))?;
        let ideal = scale(sub(radial, scale(axis, first_slope)), cosine);
        Some(dot(unit(s.normal(t))?, ideal))
    };
    let Some(sense) = facing(seeds[0]).map(f64::signum) else {
        return Ok(None);
    };
    let sampled = |t: usize| {
        s.a.mesh.triangles[t].iter().all(|&v| {
            let (h, r) = polar(s.point(v), fit.center, axis);
            h * height.signum() >= -tol
                && (r - fit.radius - first_slope * h).abs() * cosine <= 2. * tol
        }) && facing(t).is_some_and(|f| f * sense >= FACET_DOT_MIN)
    };
    let mut triangles = BTreeSet::new();
    let mut pending = seeds.clone();
    while let Some(t) = pending.pop() {
        work.spend(4)?;
        if triangles.contains(&t) || owner(t).is_none() || owner(t) == cap_plane || !sampled(t) {
            continue;
        }
        triangles.insert(t);
        pending.extend(s.adjacency[t].iter().copied());
    }
    if seeds.iter().any(|t| !triangles.contains(t)) {
        return Ok(None);
    }
    // One slope through the ring for every vertex of the patch.
    let vertices: BTreeSet<usize> = triangles
        .iter()
        .flat_map(|&t| s.a.mesh.triangles[t])
        .collect();
    work.spend(vertices.len())?;
    let mut numerator = Sum::default();
    let mut denominator = Sum::default();
    for &v in &vertices {
        let (h, r) = polar(s.point(v), fit.center, axis);
        numerator.add(h * (r - fit.radius));
        denominator.add(h * h);
    }
    let slope = numerator.get() / denominator.get();
    let cosine = 1. / slope.hypot(1.);
    let radial = vertices.iter().fold(fit.radial, |m, &v| {
        let (h, r) = polar(s.point(v), fit.center, axis);
        m.max((r - fit.radius - slope * h).abs() * cosine)
    });
    if radial.is_nan() || radial > tol {
        return Ok(None);
    }
    let Some(chord) = chord(s, &triangles, fit.center, axis, slope) else {
        return Ok(None);
    };
    let Ok(loops) = crate::planar::boundaries(&s.a.mesh, &triangles) else {
        return Ok(None);
    };
    let is_ring = |lp: &Vec<usize>| lp.len() == ids.len() && lp.iter().all(|v| ring.contains(v));
    let rim = match loops.as_slice() {
        [a, b] if is_ring(a) && b.iter().all(|v| !ring.contains(v)) => b.clone(),
        [a, b] if is_ring(b) && a.iter().all(|v| !ring.contains(v)) => a.clone(),
        _ => return Ok(None),
    };
    Ok(Some(Chamfer {
        cap,
        ring: ids.to_vec(),
        center: fit.center,
        axis,
        radius: fit.radius,
        slope,
        triangles,
        rim,
        inner: sense < 0.,
        radial,
        chord,
    }))
}

/// Largest axial distance between the facets and the cone they sample. Moving
/// along the axis never leaves a side, so it also bounds the trimmed edges.
fn chord(s: &Source, triangles: &BTreeSet<usize>, center: V, axis: V, slope: f64) -> Option<f64> {
    let [x, y] = frame(axis);
    let mut worst = 0_f64;
    for &t in triangles {
        let polar = s.a.mesh.triangles[t].map(|v| {
            let d = sub(s.point(v), center);
            let [p, q] = [dot(d, x), dot(d, y)];
            (q.atan2(p), p.hypot(q))
        });
        let turn = |angle: f64| angle - TAU * (angle / TAU).round();
        let offsets = polar.map(|(angle, _)| turn(angle - polar[0].0));
        let low = offsets.into_iter().fold(0_f64, f64::min);
        let high = offsets.into_iter().fold(0_f64, f64::max);
        if high - low > FRAC_PI_4 {
            return None;
        }
        // The radius of a facet point is at least its projection on the
        // middle direction, while the ideal radius is linear on the facet.
        let middle = (low + high) * 0.5;
        for (offset, (_, radius)) in offsets.into_iter().zip(polar) {
            worst = worst.max(2. * radius * ((offset - middle) * 0.5).sin().powi(2));
        }
    }
    Some(worst / slope.abs())
}

/// Attach every rim edge to a flat side, then list the runs around the axis.
/// Each run starts and ends on a corner shared with its neighbour.
fn trim(
    s: &Source,
    result: &RoundedRecognition,
    c: &mut Chamfer,
    cones: &BTreeSet<usize>,
    sides: &mut Vec<Side>,
    side_of: &mut BTreeMap<usize, usize>,
    work: &mut Work,
) -> Result<Option<Vec<Run>>, FabError> {
    let count = c.rim.len();
    let mut outer = Vec::with_capacity(count);
    for i in 0..count {
        work.spend(1)?;
        let (u, v) = (c.rim[i], c.rim[(i + 1) % count]);
        let Some(inside) = s.edges[&edge(u, v)]
            .into_iter()
            .find(|t| c.triangles.contains(t))
        else {
            return Ok(None);
        };
        let Some(t) = s.across(inside, u, v).filter(|t| !cones.contains(t)) else {
            return Ok(None);
        };
        outer.push(t);
    }
    let plane = |t: usize| match result.triangle_faces[t] {
        RoundedFaceRef::Plane { index } => Some(index),
        _ => None,
    };
    // Largest neighbouring regions first: they give the steadiest direction.
    let Some(mut order) = outer.iter().map(|&t| plane(t)).collect::<Option<Vec<_>>>() else {
        return Ok(None);
    };
    order.sort_unstable();
    order.dedup();
    let mut members: BTreeMap<usize, Vec<usize>> = order.iter().map(|&p| (p, vec![])).collect();
    work.spend(result.triangle_faces.len())?;
    for t in 0..result.triangle_faces.len() {
        if let Some(list) = plane(t).and_then(|p| members.get_mut(&p)) {
            list.push(t);
        }
    }
    let area = |p: usize| members[&p].iter().map(|&t| norm(s.normal(t))).sum::<f64>();
    let mut order: Vec<_> = order.into_iter().map(|p| (area(p), p)).collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    for (_, p) in order {
        if members[&p].iter().any(|t| side_of.contains_key(t)) {
            continue;
        }
        if sides.len() == MAX_SIDES * 2 {
            return Ok(None);
        }
        let Some(side) = side(s, result, &members[&p], cones, side_of, work)? else {
            return Ok(None);
        };
        side_of.extend(side.triangles.iter().map(|&t| (t, sides.len())));
        sides.push(side);
    }
    let Some(owners) = outer
        .iter()
        .map(|t| side_of.get(t).copied())
        .collect::<Option<Vec<usize>>>()
    else {
        return Ok(None);
    };
    let Some(start) = (0..count).find(|&i| owners[i] != owners[(i + count - 1) % count]) else {
        return Ok(None);
    };
    let mut runs: Vec<Run> = Vec::new();
    for k in 0..count {
        let i = (start + k) % count;
        if k == 0 || owners[i] != runs.last().unwrap().0 {
            runs.push((owners[i], vec![c.rim[i]]));
        }
        runs.last_mut().unwrap().1.push(c.rim[(i + 1) % count]);
    }
    let distinct: BTreeSet<_> = runs.iter().map(|r| r.0).collect();
    if !(3..=MAX_SIDES).contains(&runs.len()) || distinct.len() != runs.len() {
        return Ok(None);
    }
    // All cones sharing these sides use one direction exactly.
    let axis = distinct
        .iter()
        .find_map(|&i| sides[i].axis)
        .map_or(c.axis, |z| {
            if dot(z, c.axis) < 0. {
                scale(z, -1.)
            } else {
                z
            }
        });
    let same = |z: V| dot(z, axis).abs() == dot(axis, axis) && norm(cross(z, axis)) == 0.;
    if norm(cross(axis, c.axis)) * c.radius > JOINT_TOLERANCE_MM
        || distinct
            .iter()
            .any(|&i| sides[i].axis.is_some_and(|z| !same(z)))
    {
        return Ok(None);
    }
    c.axis = axis;
    for &i in &distinct {
        if sides[i].axis.is_none() && !upright(s, &mut sides[i], axis) {
            return Ok(None);
        }
    }
    Ok(Some(runs))
}

/// Grow one flat side from its largest source region. Whole regions only.
fn side(
    s: &Source,
    result: &RoundedRecognition,
    seed: &[usize],
    cones: &BTreeSet<usize>,
    side_of: &BTreeMap<usize, usize>,
    work: &mut Work,
) -> Result<Option<Side>, FabError> {
    let Some((origin, normal, _)) = flat(s, seed) else {
        return Ok(None);
    };
    let reach = 2. * s.flat;
    let belongs = |t: usize| {
        let corners = s.a.mesh.triangles[t];
        corners
            .iter()
            .all(|&v| dot(sub(s.point(v), origin), normal).abs() <= reach)
            && unit(s.normal(t)).is_some_and(|n| dot(n, normal) > 0.9)
    };
    let mut triangles: BTreeSet<usize> = BTreeSet::new();
    let mut pending = seed.to_vec();
    while let Some(t) = pending.pop() {
        work.spend(4)?;
        if triangles.contains(&t)
            || cones.contains(&t)
            || side_of.contains_key(&t)
            || !matches!(result.triangle_faces[t], RoundedFaceRef::Plane { .. })
            || !belongs(t)
        {
            continue;
        }
        triangles.insert(t);
        pending.extend(s.adjacency[t].iter().copied());
    }
    let regions: BTreeSet<usize> = triangles
        .iter()
        .filter_map(|&t| match result.triangle_faces[t] {
            RoundedFaceRef::Plane { index } => Some(index),
            _ => None,
        })
        .collect();
    work.spend(result.triangle_faces.len())?;
    if result.triangle_faces.iter().enumerate().any(|(t, f)| {
        matches!(f, RoundedFaceRef::Plane { index } if regions.contains(index))
            && !triangles.contains(&t)
    }) {
        return Ok(None);
    }
    let members: Vec<usize> = triangles.iter().copied().collect();
    Ok(flat(s, &members)
        .filter(|(_, _, residual)| *residual <= s.flat)
        .map(|(origin, normal, residual)| Side {
            triangles,
            normal,
            origin,
            axis: None,
            residual,
        }))
}

/// Least-squares plane of whole source triangles: a point, the outward normal
/// and the largest distance of a vertex.
fn flat(s: &Source, triangles: &[usize]) -> Option<(V, V, f64)> {
    let mut sum = [Sum::default(), Sum::default(), Sum::default()];
    for &t in triangles {
        let n = s.normal(t);
        for i in 0..3 {
            sum[i].add(n[i]);
        }
    }
    let rough = unit(sum.map(|x| x.get()))?;
    let vertices: BTreeSet<usize> = triangles
        .iter()
        .flat_map(|&t| s.a.mesh.triangles[t])
        .collect();
    let mut center = [Sum::default(), Sum::default(), Sum::default()];
    let base = s.point(*vertices.first()?);
    for &v in &vertices {
        let d = sub(s.point(v), base);
        for i in 0..3 {
            center[i].add(d[i]);
        }
    }
    let center = add(
        base,
        scale(center.map(|x| x.get()), 1. / vertices.len() as f64),
    );
    let [x, y] = frame(rough);
    let [mut uu, mut uv, mut vv, mut uw, mut vw] = std::array::from_fn(|_| Sum::default());
    for &v in &vertices {
        let d = sub(s.point(v), center);
        let (p, q, w) = (dot(d, x), dot(d, y), dot(d, rough));
        uu.add(p * p);
        uv.add(p * q);
        vv.add(q * q);
        uw.add(p * w);
        vw.add(q * w);
    }
    let (uu, uv, vv, uw, vw) = (uu.get(), uv.get(), vv.get(), uw.get(), vw.get());
    let determinant = uu * vv - uv * uv;
    if determinant <= (uu + vv).powi(2) * 1e-9 {
        return None;
    }
    let a = (vw * uv - uw * vv) / determinant;
    let b = (uw * uv - vw * uu) / determinant;
    let normal = unit(add(rough, add(scale(x, a), scale(y, b))))?;
    let residual = vertices.iter().fold(0_f64, |m, &v| {
        m.max(dot(sub(s.point(v), center), normal).abs())
    });
    residual.is_finite().then_some((center, normal, residual))
}

/// Keep a side only if a plane parallel to the axis explains all its vertices.
fn upright(s: &Source, side: &mut Side, axis: V) -> bool {
    let Some(normal) = unit(sub(side.normal, scale(axis, dot(side.normal, axis)))) else {
        return false;
    };
    let residual = side
        .triangles
        .iter()
        .flat_map(|&t| s.a.mesh.triangles[t])
        .fold(0_f64, |m, v| {
            m.max(dot(sub(s.point(v), side.origin), normal).abs())
        });
    if residual > s.flat {
        return false;
    }
    side.normal = normal;
    side.axis = Some(axis);
    side.residual = residual;
    true
}

/// Rebuild the model with these cones and all the sides they meet.
fn assemble(
    s: &Source,
    before: &RoundedRecognition,
    cones: &[(&Chamfer, &[Run])],
    sides: &[Side],
    side_of: &BTreeMap<usize, usize>,
    work: &mut Work,
) -> Result<Option<RoundedRecognition>, FabError> {
    let mut result = before.clone();
    let mut positions = BTreeMap::new();
    let mut arcs: BTreeMap<Vec<usize>, usize> = BTreeMap::new();
    let used: BTreeSet<usize> = cones
        .iter()
        .flat_map(|(_, runs)| runs.iter().map(|r| r.0))
        .collect();
    let cone_triangles: BTreeSet<usize> = cones
        .iter()
        .flat_map(|(c, _)| &c.triangles)
        .copied()
        .collect();
    let first_cone = result.model.trimmed_cones.len();
    for (offset, (c, runs)) in cones.iter().enumerate() {
        work.spend(runs.len() * 8)?;
        let Some(cone) = trimmed(
            s,
            c,
            runs,
            sides,
            side_of,
            &mut result.model.revolved.mixed,
            &mut positions,
            &mut arcs,
        ) else {
            return Ok(None);
        };
        let model = &mut result.model.revolved.mixed;
        let RoundedFaceRef::Plane { index } = before.triangle_faces[c.cap] else {
            return Ok(None);
        };
        let Some(lp) = model.planes[index]
            .loops
            .iter_mut()
            .find(|lp| matches!(lp, MixedLoop::Polygon { vertices } if *vertices == c.ring))
        else {
            return Ok(None);
        };
        *lp = MixedLoop::Circle { ring: cone.ring };
        result.model.trimmed_cones.push(cone);
        for &t in &c.triangles {
            result.triangle_faces[t] = RoundedFaceRef::TrimmedCone {
                index: first_cone + offset,
            };
        }
    }
    let consumed: BTreeSet<usize> = used
        .iter()
        .flat_map(|&i| &sides[i].triangles)
        .chain(&cone_triangles)
        .filter_map(|&t| match before.triangle_faces[t] {
            RoundedFaceRef::Plane { index } => Some(index),
            _ => None,
        })
        .collect();
    // The flat ends lose their right to be split back into facets.
    let caps: BTreeSet<usize> = cones
        .iter()
        .filter_map(|(c, _)| match before.triangle_faces[c.cap] {
            RoundedFaceRef::Plane { index } => Some(index),
            _ => None,
        })
        .collect();
    if !caps.is_disjoint(&consumed) {
        return Ok(None);
    }
    let mut faces = Vec::new();
    for &i in &used {
        let Some(loops) = side_loops(s, before, &sides[i], &consumed, &arcs, &result, work)? else {
            return Ok(None);
        };
        faces.push((i, loops));
    }
    let Some(displacement) = settle(
        s,
        &mut result,
        &faces,
        caps,
        sides,
        side_of,
        &cone_triangles,
        &mut positions,
        work,
    )?
    else {
        return Ok(None);
    };
    // Drop the consumed regions and number the rebuilt sides after the others.
    let model = &mut result.model.revolved.mixed;
    let mut mapping = vec![None; model.planes.len()];
    let mut kept = Vec::new();
    for (i, plane) in std::mem::take(&mut model.planes).into_iter().enumerate() {
        if !consumed.contains(&i) {
            mapping[i] = Some(kept.len());
            kept.push(plane);
        }
    }
    for owner in &mut result.triangle_faces {
        if let RoundedFaceRef::Plane { index } = owner {
            // Consumed owners are all replaced just below.
            *index = mapping[*index].unwrap_or(0);
        }
    }
    for (i, loops) in faces {
        for &t in &sides[i].triangles {
            result.triangle_faces[t] = RoundedFaceRef::Plane { index: kept.len() };
        }
        kept.push(MixedPlane {
            normal: sides[i].normal,
            loops,
        });
    }
    model.planes = kept;
    let max = |values: &mut dyn Iterator<Item = f64>| values.fold(0_f64, f64::max);
    let radial = max(&mut cones.iter().map(|(c, _)| c.radial));
    let chord = max(&mut cones.iter().map(|(c, _)| c.chord));
    let wall = max(&mut used.iter().map(|&i| sides[i].residual)) + displacement;
    let report = &mut result.report;
    report.max_radial_residual_mm = report.max_radial_residual_mm.max(radial);
    report.max_chord_error_mm = report.max_chord_error_mm.max(chord);
    report.max_wall_residual_mm = report.max_wall_residual_mm.max(wall);
    if s.o.weld_tolerance_mm
        + report.max_radial_residual_mm
        + report.max_chord_error_mm
        + report.max_wall_residual_mm
        > s.o.max_deviation_mm
    {
        return Ok(None);
    }
    report.cones += cones.len();
    merge(&mut report.diagnostics, "recognition.trimmed_cones_fitted", cones.len(), Severity::Warning,
        "Des chanfreins coniques coupés par des faces planes sont reconstruits à partir de leurs facettes ; l’intention analytique est déduite du maillage.".into());
    // Several groups can share this remark: it always describes all of them.
    let shifts = s.base.iter().zip(&result.model.revolved.mixed.vertices);
    let shifts: Vec<_> = shifts
        .filter(|(a, b)| a != b)
        .map(|(&a, &b)| norm(sub(b, a)))
        .collect();
    let adjusted = "recognition.trimmed_corners_adjusted";
    report.diagnostics.retain(|d| d.code != adjusted);
    if !shifts.is_empty() {
        let farthest = shifts.iter().fold(0_f64, |m, &d| m.max(d));
        report.diagnostics.push(Diagnostic {
            code: adjusted.into(),
            severity: Severity::Info,
            count: shifts.len(),
            message: format!("Des sommets sont placés à l’intersection exacte de leurs faces. Déplacement maximal : {farthest:.3e} mm, inclus dans la borne d’écart."),
        });
    }
    if crate::rounded::volume(&result.model).is_err() {
        return Ok(None);
    }
    Ok(Some(result))
}

fn merge(
    diagnostics: &mut Vec<Diagnostic>,
    code: &str,
    count: usize,
    severity: Severity,
    message: String,
) {
    if let Some(d) = diagnostics.iter_mut().find(|d| d.code == code) {
        d.count += count;
        d.message = message;
    } else {
        diagnostics.push(Diagnostic {
            code: code.into(),
            severity,
            count,
            message,
        });
    }
}

/// Exact cone, corners and hyperbola arcs of one chamfer.
#[allow(clippy::too_many_arguments)]
fn trimmed(
    s: &Source,
    c: &Chamfer,
    runs: &[Run],
    sides: &[Side],
    side_of: &BTreeMap<usize, usize>,
    model: &mut MixedModel,
    positions: &mut BTreeMap<usize, V>,
    slots: &mut BTreeMap<Vec<usize>, usize>,
) -> Option<TrimmedCone> {
    // Unit direction of increasing radius.
    let up = scale(c.axis, c.slope.signum());
    let slope = c.slope.abs();
    let apex = sub(c.center, scale(up, c.radius / slope));
    let outward = if c.inner { -1. } else { 1. };
    // Radial direction and distance of each side seen from the axis.
    let support = |i: usize| {
        let m = scale(sides[i].normal, outward);
        let d = dot(sub(sides[i].origin, apex), m);
        (d > c.radius * 1e-3).then_some((m, d))
    };
    let mut forward = runs.to_vec();
    if dot(cross(support(runs[0].0)?.0, support(runs[1].0)?.0), up) < 0. {
        forward.reverse();
        for run in &mut forward {
            run.1.reverse();
        }
    }
    let count = forward.len();
    // Position along each side of its two corners, by increasing azimuth.
    let mut corners = Vec::with_capacity(count);
    let mut total = 0.;
    for i in 0..count {
        let (run, next) = (&forward[i], &forward[(i + 1) % count]);
        let vertex = *run.1.last()?;
        if next.1[0] != vertex {
            return None;
        }
        let ((m, d), (n, e)) = (support(run.0)?, support(next.0)?);
        let (sine, cosine) = (dot(cross(m, n), up), dot(m, n));
        if sine <= 1e-6 {
            return None;
        }
        total += sine.atan2(cosine);
        // Offset of the common line along the first side, then the second.
        let along = [(e - d * cosine) / sine, (e * cosine - d) / sine];
        let reach = d.hypot(along[0]);
        let point = add(
            apex,
            add(
                add(scale(m, d), scale(cross(up, m), along[0])),
                scale(up, reach / slope),
            ),
        );
        let limit = s.o.cylinder_fit_tolerance_mm + s.flat;
        let own = |t: &usize| {
            c.triangles.contains(t) || side_of.get(t).is_some_and(|&i| i == run.0 || i == next.0)
        };
        if norm(sub(point, s.point(vertex))) > limit
            || !s.vertex_triangles[vertex].iter().all(own)
            || positions.insert(vertex, point).is_some()
        {
            return None;
        }
        corners.push((vertex, along));
    }
    if (total - TAU).abs() > 1e-6 {
        return None;
    }
    let ring = model.rings.len();
    // Distance along the axis between the circle and the nearest trim point.
    let clearance = |radius: f64| (radius - c.radius) * (c.slope * height_sign(s, c)).signum();
    let mut arcs = Vec::with_capacity(count);
    for i in 0..count {
        let (index, chain) = &forward[i];
        let (m, d) = support(*index)?;
        let (from, to) = (corners[(i + count - 1) % count], corners[i]);
        let (low, high) = (from.1[1], to.1[0]);
        let nearest = if low < 0. && high > 0. {
            d
        } else {
            d.hypot(low.abs().min(high.abs()))
        };
        let farthest = d.hypot(low.abs().max(high.abs()));
        let margin = 8. * s.o.cylinder_fit_tolerance_mm;
        if high - low <= margin || clearance(nearest).min(clearance(farthest)) / slope <= margin {
            return None;
        }
        // The sampled boundary advances along the side without turning back.
        let across = cross(up, m);
        let steps: Vec<f64> = chain
            .iter()
            .map(|&v| dot(sub(s.point(v), apex), across))
            .collect();
        if steps.windows(2).any(|w| w[1] <= w[0]) {
            return None;
        }
        let slot = model.hyperbolic_arcs.len();
        model.hyperbolic_arcs.push(HyperbolicArc {
            center: add(apex, scale(m, d)),
            axis: scale(m, -1.),
            major_direction: up,
            major_mm: d / slope,
            minor_mm: d,
            parameters: [(low / d).asinh(), (high / d).asinh()],
            vertices: [from.0, to.0],
        });
        slots.insert(chain.clone(), slot);
        arcs.push(slot);
    }
    model.rings.push(CircularRing {
        center: c.center,
        axis: up,
        radius_mm: c.radius,
    });
    Some(TrimmedCone {
        apex,
        ring,
        arcs,
        inner: c.inner,
    })
}

/// Side of the ring on which the facets lie, along the ring axis.
fn height_sign(s: &Source, c: &Chamfer) -> f64 {
    dot(sub(s.point(c.rim[0]), c.center), c.axis).signum()
}

/// Boundary of a rebuilt side: exact arcs, source edges elsewhere, and the
/// circles already proven inside it.
fn side_loops(
    s: &Source,
    before: &RoundedRecognition,
    side: &Side,
    consumed: &BTreeSet<usize>,
    arcs: &BTreeMap<Vec<usize>, usize>,
    result: &RoundedRecognition,
    work: &mut Work,
) -> Result<Option<Vec<MixedLoop>>, FabError> {
    let mixed = &before.model.revolved.mixed;
    let mut circles = Vec::new();
    for t in &side.triangles {
        if let RoundedFaceRef::Plane { index } = before.triangle_faces[*t] {
            if !consumed.contains(&index) {
                return Ok(None);
            }
            for lp in &mixed.planes[index].loops {
                match lp {
                    MixedLoop::Circle { ring } if !circles.contains(ring) => circles.push(*ring),
                    MixedLoop::Segments { .. } => return Ok(None),
                    _ => {}
                }
            }
        }
    }
    let Ok(boundaries) = crate::planar::boundaries(&s.a.mesh, &side.triangles) else {
        return Ok(None);
    };
    // Keyed by first edge, in both directions of travel.
    let mut starts = BTreeMap::new();
    for (chain, &slot) in arcs {
        let last = chain.len() - 1;
        starts.insert((chain[0], chain[1]), (chain.clone(), slot, false));
        let mut back = chain.clone();
        back.reverse();
        starts.insert((back[0], back[1]), (back, slot, true));
        work.spend(last)?;
    }
    let mut loops = Vec::new();
    let mut outer = None;
    for lp in boundaries {
        let count = lp.len();
        work.spend(count * 4)?;
        let at = |i: usize| lp[i % count];
        let on_ring = circles.iter().position(|&ring| {
            let ring = &mixed.rings[ring];
            lp.iter().all(|&v| {
                let (h, r) = polar(s.point(v), ring.center, ring.axis);
                h.abs() <= 2. * s.flat
                    && (r - ring.radius_mm).abs() <= 2. * s.o.cylinder_fit_tolerance_mm
            })
        });
        if let Some(found) = on_ring {
            loops.push(MixedLoop::Circle {
                ring: circles.swap_remove(found),
            });
            continue;
        }
        let Some(first) = (0..count).find(|&i| starts.contains_key(&(at(i), at(i + 1)))) else {
            loops.push(MixedLoop::Polygon { vertices: lp });
            continue;
        };
        let mut segments = Vec::new();
        let mut i = 0;
        while i < count {
            let pair = (at(first + i), at(first + i + 1));
            if let Some((chain, slot, reversed)) = starts.get(&pair) {
                if chain
                    .iter()
                    .enumerate()
                    .any(|(k, &v)| at(first + i + k) != v)
                {
                    return Ok(None);
                }
                segments.push(MixedSegment::HyperbolicArc {
                    arc: *slot,
                    reversed: *reversed,
                });
                i += chain.len() - 1;
            } else {
                segments.push(MixedSegment::Line {
                    vertices: [pair.0, pair.1],
                });
                i += 1;
            }
        }
        if i != count || outer.replace(loops.len()).is_some() {
            return Ok(None);
        }
        loops.push(MixedLoop::Segments { segments });
    }
    // The trimmed contour is the outer one, and every proven circle is used.
    let Some(outer) = outer.filter(|_| circles.is_empty()) else {
        return Ok(None);
    };
    loops.swap(0, outer);
    let MixedLoop::Segments { segments } = &loops[0] else {
        return Ok(None);
    };
    let area = crate::partial::segmented_area(&result.model.revolved.mixed, segments, side.normal);
    Ok((area > 0.).then_some(loops))
}

/// Place each remaining vertex of the rebuilt sides on all its flat faces.
/// Returns the largest displacement, or nothing when the faces do not meet.
#[allow(clippy::too_many_arguments)]
fn settle(
    s: &Source,
    result: &mut RoundedRecognition,
    faces: &[(usize, Vec<MixedLoop>)],
    // Flat faces kept as they are, whose boundary changes.
    mut touched: BTreeSet<usize>,
    sides: &[Side],
    side_of: &BTreeMap<usize, usize>,
    cone_triangles: &BTreeSet<usize>,
    positions: &mut BTreeMap<usize, V>,
    work: &mut Work,
) -> Result<Option<f64>, FabError> {
    let rebuilt: BTreeSet<usize> = faces.iter().map(|f| f.0).collect();
    let mut vertices = BTreeSet::new();
    for (_, loops) in faces {
        for lp in loops {
            match lp {
                MixedLoop::Polygon { vertices: ids } => vertices.extend(ids.iter().copied()),
                MixedLoop::Segments { segments } => {
                    for segment in segments {
                        if let MixedSegment::Line { vertices: ids } = segment {
                            vertices.extend(ids);
                        }
                    }
                }
                MixedLoop::Circle { .. } => {}
            }
        }
    }
    let model = &result.model.revolved.mixed;
    let limit = s.o.cylinder_fit_tolerance_mm + s.flat;
    for v in vertices {
        if positions.contains_key(&v) {
            continue;
        }
        let mut planes: Vec<(V, V)> = Vec::new();
        let mut others = BTreeSet::new();
        let mut own = BTreeSet::new();
        for &t in &s.vertex_triangles[v] {
            work.spend(1)?;
            if cone_triangles.contains(&t) {
                return Ok(None);
            }
            match side_of.get(&t).filter(|i| rebuilt.contains(i)) {
                Some(&i) => {
                    if own.insert(i) {
                        planes.push((sides[i].normal, sides[i].origin));
                    }
                }
                None => match result.triangle_faces[t] {
                    RoundedFaceRef::Plane { index } => {
                        others.insert(index);
                    }
                    _ => return Ok(None),
                },
            }
        }
        for &index in &others {
            let plane = &model.planes[index];
            planes.push((
                plane.normal,
                crate::partial::loop_origin(model, &plane.loops[0]),
            ));
        }
        let Some(p) = meet(s.point(v), &planes) else {
            return Ok(None);
        };
        if norm(sub(p, s.point(v))) > limit {
            return Ok(None);
        }
        if p != s.point(v) {
            touched.extend(others);
            positions.insert(v, p);
        }
    }
    let mut displacement = 0_f64;
    let model = &mut result.model.revolved.mixed;
    for (&v, &p) in positions.iter() {
        displacement = displacement.max(norm(sub(p, s.point(v))));
        model.vertices[v] = p;
    }
    // A neighbouring face must still contain its whole boundary.
    for index in touched {
        let plane = &model.planes[index];
        let origin = crate::partial::loop_origin(model, &plane.loops[0]);
        for lp in &plane.loops {
            let ids = match lp {
                MixedLoop::Polygon { vertices } => vertices,
                MixedLoop::Circle { .. } => continue,
                MixedLoop::Segments { .. } => return Ok(None),
            };
            work.spend(ids.len())?;
            if ids.iter().any(|&v| {
                dot(sub(model.vertices[v], origin), plane.normal).abs() > JOINT_TOLERANCE_MM
            }) {
                return Ok(None);
            }
        }
    }
    Ok(Some(displacement))
}

/// Nearest point lying on every plane, each given by its normal and a point.
fn meet(start: V, planes: &[(V, V)]) -> Option<V> {
    let mut basis: Vec<V> = Vec::new();
    let mut p = start;
    for &(normal, origin) in planes {
        let mut free = normal;
        for &b in &basis {
            free = sub(free, scale(b, dot(free, b)));
        }
        let length = norm(free);
        if length > 1e-3 {
            let direction = scale(free, 1. / length);
            p = add(p, scale(direction, dot(sub(origin, p), normal) / length));
            basis.push(direction);
        }
    }
    planes
        .iter()
        .all(|&(normal, origin)| dot(sub(p, origin), normal).abs() <= JOINT_TOLERANCE_MM)
        .then_some(p)
}
