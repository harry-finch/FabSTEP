//! Remove the single-precision rounding of a part lying at an angle to the
//! file axes, on a working copy and in the frame of its own flat faces.
//!
//! A binary STL stores f32 coordinates. On faces parallel to the file axes,
//! equal coordinates round equally and stay equal. On any other face every
//! vertex is rounded on its own, so planes, parallel generators and matching
//! arc samples differ by a few rounding units. That is above the coincidence
//! tolerance of the native kernel, whose shared vertices cannot be relaxed.
//!
//! Coordinates measured along the three axes of the part are grouped when
//! they differ by no more than that rounding, then replaced by their mean. The
//! source mesh is left untouched: it remains the reference of every audit, and
//! the largest displacement is charged to the deviation bound by the caller.
use crate::math::*;
use crate::Mesh;

/// Largest rounding error of one coordinate, relative to its magnitude.
const ROUNDING: f64 = 1. / (1_u64 << 24) as f64;
/// Extent of one group, in rounding units. Projecting three rounding errors
/// on a unit axis spreads equal coordinates by at most 2√3 units.
const GROUP_SPAN: f64 = 4.;
/// Heights gathered on one face before its direction is refined.
const FACE_SPAN: f64 = 64.;
const MAX_SEEDS: usize = 48;
/// A longer run of nearly equal values describes a curve, not one plane.
const MAX_RUN: usize = 2_048;

pub(crate) struct Aligned {
    /// Same triangles and vertex indices as the source.
    pub mesh: Mesh,
    pub moved: usize,
    pub displacement_mm: f64,
}

struct Facet {
    normal: V,
    area: f64,
}

/// `None` when the part already follows the file axes, when no flat face
/// gives a direction, or when a triangle would not survive the adjustment.
pub(crate) fn align(mesh: &Mesh) -> Option<Aligned> {
    let magnitude = mesh
        .vertices
        .iter()
        .flatten()
        .fold(0_f64, |m, c| m.max(c.abs()));
    let unit = magnitude * ROUNDING;
    if !unit.is_finite() || unit <= 0. {
        return None;
    }
    let facets = facets(mesh)?;
    let frame = frame(mesh, &facets, unit)?;
    let [low, high] = bounds(&mesh.vertices);
    let extent = norm(sub(high, low));
    // A tilt that moves no vertex by one rounding unit leaves equal
    // coordinates equal in the file: there is nothing to undo.
    if frame.iter().all(|axis| {
        let main = axis.iter().fold(0_f64, |m, c| m.max(c.abs()));
        (1. - main * main).max(0.).sqrt() * extent <= unit
    }) {
        return None;
    }
    let mut delta = vec![[0_f64; 3]; mesh.vertices.len()];
    for axis in frame {
        let mut values: Vec<(f64, usize)> = mesh
            .vertices
            .iter()
            .enumerate()
            .map(|(i, &p)| (dot(p, axis), i))
            .collect();
        values.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for group in groups(&values, GROUP_SPAN * unit) {
            let mean = mean(group.iter().map(|v| v.0));
            for &(value, i) in group {
                delta[i] = add(delta[i], scale(axis, mean - value));
            }
        }
    }
    let mut vertices = mesh.vertices.clone();
    let mut moved = 0;
    let mut displacement_mm = 0_f64;
    for (p, d) in vertices.iter_mut().zip(&delta) {
        let adjusted = add(*p, *d);
        if adjusted != *p {
            moved += 1;
            displacement_mm = displacement_mm.max(norm(sub(adjusted, *p)));
            *p = adjusted;
        }
    }
    let intact = mesh.triangles.iter().zip(&facets).all(|(t, facet)| {
        let [p, q, r] = t.map(|v| vertices[v]);
        dot(cross(sub(q, p), sub(r, p)), facet.normal) > 0.
    });
    (moved > 0 && intact).then_some(Aligned {
        mesh: Mesh {
            vertices,
            triangles: mesh.triangles.clone(),
        },
        moved,
        displacement_mm,
    })
}

fn add(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] + b[i])
}

fn unit_vector(a: V) -> Option<V> {
    let length = norm(a);
    (length.is_finite() && length > 0.).then(|| scale(a, 1. / length))
}

fn mean(values: impl ExactSizeIterator<Item = f64>) -> f64 {
    let count = values.len() as f64;
    let mut sum = Sum::default();
    for v in values {
        sum.add(v);
    }
    sum.get() / count
}

fn facets(mesh: &Mesh) -> Option<Vec<Facet>> {
    mesh.triangles
        .iter()
        .map(|t| {
            let [p, q, r] = t.map(|v| mesh.vertices[v]);
            let n = cross(sub(q, p), sub(r, p));
            Some(Facet {
                normal: unit_vector(n)?,
                area: norm(n) * 0.5,
            })
        })
        .collect()
}

/// The direction carrying the most flat area, then the best one across it.
fn frame(mesh: &Mesh, facets: &[Facet], unit: f64) -> Option<[V; 3]> {
    let mut order: Vec<usize> = (0..facets.len()).collect();
    order.sort_unstable_by(|&i, &j| facets[j].area.total_cmp(&facets[i].area).then(i.cmp(&j)));
    let mut axis = direction(facets, &order, None)?;
    for _ in 0..2 {
        axis = refine_axis(mesh, facets, axis, unit)?;
    }
    let mut x = match direction(facets, &order, Some(axis)) {
        Some(x) => across(x, axis)?,
        None => {
            let least = (0..3)
                .min_by(|&i, &j| axis[i].abs().total_cmp(&axis[j].abs()))
                .unwrap();
            let mut helper = [0.; 3];
            helper[least] = 1.;
            across(helper, axis)?
        }
    };
    for _ in 0..2 {
        x = refine_rotation(mesh, facets, axis, x, unit)?;
    }
    Some([axis, x, cross(axis, x)])
}

fn across(v: V, axis: V) -> Option<V> {
    unit_vector(sub(v, scale(axis, dot(v, axis))))
}

fn direction(facets: &[Facet], order: &[usize], across: Option<V>) -> Option<V> {
    let mut seeds: Vec<V> = Vec::new();
    let mut best: Option<(f64, V)> = None;
    for &i in order {
        let seed = facets[i].normal;
        if across.is_some_and(|axis| dot(axis, seed).abs() > 1e-4)
            || seeds.iter().any(|s| dot(*s, seed).abs() > 1. - 1e-6)
        {
            continue;
        }
        if seeds.len() == MAX_SEEDS {
            break;
        }
        seeds.push(seed);
        let mut area = Sum::default();
        let mut sum = [0.; 3];
        for facet in facets {
            let cosine = dot(facet.normal, seed);
            if cosine.abs() > 1. - 1e-8 {
                area.add(facet.area);
                sum = add(sum, scale(facet.normal, facet.area * cosine.signum()));
            }
        }
        if best.is_none_or(|(previous, _)| area.get() > previous) {
            best = Some((area.get(), unit_vector(sum)?));
        }
    }
    best.map(|(_, direction)| direction)
}

/// Vertices of the faces normal to `axis`, sorted along it.
fn face_vertices(mesh: &Mesh, facets: &[Facet], axis: V) -> Vec<(f64, usize)> {
    let mut used = vec![false; mesh.vertices.len()];
    for (t, facet) in mesh.triangles.iter().zip(facets) {
        if dot(facet.normal, axis).abs() > 1. - 1e-8 {
            for &v in t {
                used[v] = true;
            }
        }
    }
    let mut values: Vec<_> = used
        .iter()
        .enumerate()
        .filter(|(_, &used)| used)
        .map(|(i, _)| (dot(mesh.vertices[i], axis), i))
        .collect();
    values.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    values
}

/// Least-squares normal shared by all parallel faces, each at its own height.
fn refine_axis(mesh: &Mesh, facets: &[Facet], axis: V, unit: f64) -> Option<V> {
    let least = (0..3)
        .min_by(|&i, &j| axis[i].abs().total_cmp(&axis[j].abs()))
        .unwrap();
    let mut helper = [0.; 3];
    helper[least] = 1.;
    let x = across(helper, axis)?;
    let y = cross(axis, x);
    let [mut xx, mut xy, mut yy, mut xz, mut yz] = std::array::from_fn(|_| Sum::default());
    let values = face_vertices(mesh, facets, axis);
    for face in runs(&values, FACE_SPAN * unit) {
        let center = scale(
            face.iter()
                .fold([0.; 3], |s, &(_, i)| add(s, mesh.vertices[i])),
            1. / face.len() as f64,
        );
        for &(_, i) in face {
            let d = sub(mesh.vertices[i], center);
            let (u, v, w) = (dot(d, x), dot(d, y), dot(d, axis));
            xx.add(u * u);
            xy.add(u * v);
            yy.add(v * v);
            xz.add(u * w);
            yz.add(v * w);
        }
    }
    let (xx, xy, yy, xz, yz) = (xx.get(), xy.get(), yy.get(), xz.get(), yz.get());
    let determinant = xx * yy - xy * xy;
    if determinant <= (xx + yy).powi(2) * 1e-9 {
        return Some(axis);
    }
    let a = (yz * xy - xz * yy) / determinant;
    let b = (xz * xy - yz * xx) / determinant;
    unit_vector(add(axis, add(scale(x, a), scale(y, b))))
}

/// Rotation about the axis that best flattens the faces normal to x and y.
fn refine_rotation(mesh: &Mesh, facets: &[Facet], axis: V, x: V, unit: f64) -> Option<V> {
    let y = cross(axis, x);
    let mut moment = Sum::default();
    let mut inertia = Sum::default();
    for (normal, along, sense) in [(x, y, -1.), (y, x, 1.)] {
        let values = face_vertices(mesh, facets, normal);
        for face in runs(&values, FACE_SPAN * unit) {
            let height = mean(face.iter().map(|v| v.0));
            let middle = mean(face.iter().map(|v| dot(mesh.vertices[v.1], along)));
            for &(value, i) in face {
                let d = dot(mesh.vertices[i], along) - middle;
                moment.add(sense * (value - height) * d);
                inertia.add(d * d);
            }
        }
    }
    if inertia.get() <= 0. {
        return Some(x);
    }
    unit_vector(add(x, scale(y, moment.get() / inertia.get())))
}

/// Split sorted values wherever two neighbours differ by more than `gap`.
fn runs(values: &[(f64, usize)], gap: f64) -> impl Iterator<Item = &[(f64, usize)]> {
    values.chunk_by(move |a, b| b.0 - a.0 <= gap)
}

/// Runs no longer than `span`. Longer ones are separated at their widest gap,
/// so a few values met by chance do not hide the group they touch.
fn groups(values: &[(f64, usize)], span: f64) -> Vec<&[(f64, usize)]> {
    let mut result = Vec::new();
    for run in runs(values, span) {
        let mut pending = vec![run];
        while let Some(part) = pending.pop() {
            if part.len() < 2 {
                continue;
            }
            if part[part.len() - 1].0 - part[0].0 <= span {
                result.push(part);
            } else if part.len() <= MAX_RUN {
                let cut = (1..part.len())
                    .max_by(|&i, &j| {
                        let gap = |k: usize| part[k].0 - part[k - 1].0;
                        gap(i).total_cmp(&gap(j)).then(j.cmp(&i))
                    })
                    .unwrap();
                let (left, right) = part.split_at(cut);
                pending.push(right);
                pending.push(left);
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Block with a stepped top. Its nominal coordinates are known, so the
    /// distance left after the adjustment can be measured.
    fn block(pose: impl Fn(V) -> V) -> Mesh {
        const STEPS: usize = 12;
        let profile: Vec<[f64; 2]> = [[0., 0.], [31.7, 0.]]
            .into_iter()
            .chain((0..=STEPS).rev().map(|i| {
                let x = 31.7 * i as f64 / STEPS as f64;
                [x, if i % 2 == 0 { 12.3 } else { 9.1 }]
            }))
            .collect();
        let n = profile.len();
        let vertices = [0., 8.9]
            .into_iter()
            .flat_map(|y| profile.iter().map(move |&[x, z]| [x, y, z]))
            .map(pose)
            .collect();
        let mut triangles = Vec::new();
        for i in 0..n {
            let j = (i + 1) % n;
            triangles.extend([[i, j, n + j], [i, n + j, n + i]]);
        }
        Mesh {
            vertices,
            triangles,
        }
    }

    fn tilt([x, y, z]: V) -> V {
        let (s, c) = 0.007_f64.sin_cos();
        let [x, y, z] = [c * x - s * y, s * x + c * y, z];
        let (s, c) = 0.19_f64.sin_cos();
        [x + 3., c * y - s * z - 11., s * y + c * z + 5.]
    }

    fn stored(p: V) -> V {
        p.map(|c| f64::from(c as f32))
    }

    #[test]
    fn a_tilted_part_loses_its_file_rounding_and_the_displacement_is_bounded() {
        let nominal = block(tilt);
        let source = block(|p| stored(tilt(p)));
        let before = source.clone();
        let aligned = align(&source).unwrap();
        assert_eq!(source.vertices, before.vertices);
        assert_eq!(aligned.mesh.triangles, source.triangles);
        assert!(aligned.moved > 0);
        let gap = |a: &Mesh, b: &Mesh| {
            let gaps = a.vertices.iter().zip(&b.vertices);
            gaps.map(|(&p, &q)| norm(sub(p, q))).fold(0., f64::max)
        };
        let moved = gap(&aligned.mesh, &source);
        assert_eq!(moved, aligned.displacement_mm);
        // Three groups move a vertex by at most four rounding units each.
        let unit = 40. * ROUNDING;
        assert!(moved <= 4. * unit * 3_f64.sqrt(), "{moved:e}");
        // The two triangles of the base are coplanar again. The pose itself
        // is only known from the rounded coordinates.
        let fold = |mesh: &Mesh| {
            let [p, q, r] = mesh.triangles[0].map(|v| mesh.vertices[v]);
            let normal = unit_vector(cross(sub(q, p), sub(r, p))).unwrap();
            dot(sub(mesh.vertices[mesh.triangles[1][2]], p), normal).abs()
        };
        assert!(fold(&source) > 1e-8, "{:e}", fold(&source));
        assert!(fold(&aligned.mesh) < 1e-12, "{:e}", fold(&aligned.mesh));
        assert!(gap(&nominal, &aligned.mesh) < 6. * unit);
    }

    #[test]
    fn a_part_along_the_file_axes_is_left_alone() {
        assert!(align(&block(stored)).is_none());
        assert!(align(&block(|[x, y, z]| stored([z + 0.1, x - 7.3, y + 101.7]))).is_none());
    }

    #[test]
    fn a_detail_larger_than_the_rounding_is_kept() {
        // Ten times the span of a group, still far below a printable detail.
        let step = 10. * GROUP_SPAN * 40. * ROUNDING;
        let mut source = block(|p| stored(tilt(p)));
        let [p, q] = [source.vertices[3], source.vertices[5]];
        source.vertices[3][2] += step;
        let aligned = align(&source).unwrap();
        let kept = sub(aligned.mesh.vertices[3], aligned.mesh.vertices[5]);
        let height = sub(kept, sub(p, q))[2];
        assert!((height - step).abs() < 0.3 * step, "{height:e} / {step:e}");
    }

    #[test]
    fn degenerate_inputs_are_refused_without_a_copy() {
        let mut flat = block(|p| stored(tilt(p)));
        flat.vertices[1] = flat.vertices[0];
        assert!(align(&flat).is_none());
        let mut broken = block(tilt);
        broken.vertices[0][0] = f64::NAN;
        assert!(align(&broken).is_none());
        assert!(align(&Mesh {
            vertices: vec![],
            triangles: vec![]
        })
        .is_none());
    }

    #[test]
    fn long_runs_are_curves_and_short_ones_split_at_their_widest_gap() {
        let values = |list: &[f64]| -> Vec<(f64, usize)> {
            list.iter().enumerate().map(|(i, &v)| (v, i)).collect()
        };
        let lengths = |list: &[f64]| -> Vec<usize> {
            groups(&values(list), 1.).iter().map(|g| g.len()).collect()
        };
        assert_eq!(lengths(&[0., 0.4, 5., 5.2, 5.3, 9.]), [2, 3]);
        assert_eq!(lengths(&[0., 0.3, 1.2, 1.4]), [2, 2]);
        let curve: Vec<f64> = (0..=MAX_RUN).map(|i| i as f64 * 0.5).collect();
        assert!(lengths(&curve).is_empty());
    }
}
