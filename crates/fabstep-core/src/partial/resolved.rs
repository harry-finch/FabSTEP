//! Optional automatic pass for finely stepped arcs below the historical
//! minimum of eight points. It only reads contour edges that no historical
//! candidate claimed, and its failures never reject an already proven wall.
//!
//! Two kinds of evidence are accepted. A free arc needs six points over at
//! least 45°, which leaves three redundant measurements on a well conditioned
//! circle. A shorter arc needs an independent center: every point must lie at
//! one distance from the axis of a wall proven on the same body.
use super::*;

const FREE_POINTS: usize = 6;
const COAXIAL_POINTS: usize = 4;
const MAX_CANDIDATES: usize = 256;

pub(super) struct Axis {
    pub origin: V,
    pub direction: V,
}

/// Axes of complete cylinders and of the open walls proven so far.
pub(super) fn axes(model: &MixedModel, patches: &[Proven]) -> Vec<Axis> {
    model
        .cylinders
        .iter()
        .filter_map(|c| model.rings.get(c.rings[0]))
        .map(|r| (r.center, r.axis))
        .chain(patches.iter().map(|p| (p.arcs[0].center, p.arcs[0].axis)))
        .map(|(origin, axis)| Axis {
            origin,
            direction: scale(axis, 1. / norm(axis)),
        })
        .collect()
}

pub(super) fn candidates(
    model: &MixedModel,
    claimed: &[Candidate],
    axes: &[Axis],
    o: &Options,
    work: &mut Work,
) -> Result<Vec<Candidate>, FabError> {
    let mut used: BTreeSet<(usize, Edge)> = BTreeSet::new();
    for c in claimed {
        work.spend(c.chain.len())?;
        used.extend(c.chain.windows(2).map(|p| (c.plane, edge(p[0], p[1]))));
    }
    let mut result = Vec::new();
    for (plane, face) in model.planes.iter().enumerate() {
        let normal = scale(face.normal, 1. / norm(face.normal));
        for (loop_index, lp) in face.loops.iter().enumerate() {
            let MixedLoop::Polygon { vertices } = lp else {
                continue;
            };
            let n = vertices.len();
            if n <= COAXIAL_POINTS {
                continue;
            }
            work.spend(n)?;
            let free: Vec<bool> = (0..n)
                .map(|i| !used.contains(&(plane, edge(vertices[i], vertices[(i + 1) % n]))))
                .collect();
            let frame = Frame::new(model.vertices[vertices[0]], normal);
            let points: Vec<P2> = vertices
                .iter()
                .map(|&v| frame.project(model.vertices[v]).0)
                .collect();
            // Distance to each parallel axis, shared by every interval.
            let centers: Vec<P2> = axes
                .iter()
                .filter(|a| dot(a.direction, normal).abs() > 1. - 1e-10)
                .map(|a| frame.project(a.origin).0)
                .collect();
            let mut found: Vec<(usize, usize, Fit)> = Vec::new();
            for start in 0..n {
                let mut best = None;
                let mut chain = vec![points[start]];
                for length in 2..n {
                    if !free[(start + length - 2) % n] {
                        break;
                    }
                    chain.push(points[(start + length - 1) % n]);
                    if length < COAXIAL_POINTS {
                        continue;
                    }
                    work.spend(length)?;
                    let Some(f) = fit(&chain, o.cylinder_fit_tolerance_mm) else {
                        break;
                    };
                    if f.step > MAX_STEP || f.sweep.abs() > MAX_SWEEP {
                        break;
                    }
                    best = Some((length, f));
                }
                if let Some((length, f)) = best {
                    found.push((start, length, f));
                }
            }
            // An interval inside a longer one is not separate evidence. Two
            // overlapping maximal intervals are ambiguous: keep neither.
            let edges = |&(start, length, _): &(usize, usize, Fit)| {
                (0..length - 1)
                    .map(|k| (start + k) % n)
                    .collect::<BTreeSet<_>>()
            };
            let sets: Vec<_> = found.iter().map(edges).collect();
            work.spend(found.len().saturating_mul(found.len()))?;
            let maximal: Vec<usize> = (0..found.len())
                .filter(|&i| {
                    !(0..found.len()).any(|j| {
                        i != j
                            && sets[i].is_subset(&sets[j])
                            && (sets[i].len() < sets[j].len() || j < i)
                    })
                })
                .collect();
            for &i in &maximal {
                if maximal
                    .iter()
                    .any(|&j| i != j && !sets[i].is_disjoint(&sets[j]))
                {
                    continue;
                }
                let (start, length, f) = &found[i];
                let chain: Vec<P2> = (0..*length).map(|k| points[(start + k) % n]).collect();
                if !resolved(&chain, f, &centers, o.cylinder_fit_tolerance_mm) {
                    continue;
                }
                if result.len() == MAX_CANDIDATES {
                    return Ok(Vec::new());
                }
                result.push(Candidate {
                    plane,
                    loop_index,
                    chain: (0..*length).map(|k| vertices[(start + k) % n]).collect(),
                    center: frame.lift(f.center),
                    normal,
                    radius: f.radius,
                });
            }
        }
    }
    Ok(result)
}

fn resolved(chain: &[P2], f: &Fit, centers: &[P2], tolerance: f64) -> bool {
    // The bulge over the chord must stand well clear of the fit tolerance:
    // a slightly bent straight edge is not an arc.
    let bulge = 2. * f.radius * (f.sweep / 4.).sin().powi(2);
    if bulge <= 64. * tolerance {
        return false;
    }
    if chain.len() >= FREE_POINTS && f.sweep.abs() >= PI / 4. {
        return true;
    }
    centers.iter().any(|c| {
        let distance = |p: &P2| (p[0] - c[0]).hypot(p[1] - c[1]);
        let radius = distance(&chain[0]);
        chain
            .iter()
            .all(|p| (distance(p) - radius).abs() <= tolerance)
            && (radius - f.radius).abs() <= radius * 1e-3
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plate outline whose upper edge is an arc of `points` vertices.
    fn plate(points: usize, sweep: f64, radius: f64) -> MixedModel {
        let half = radius * (sweep / 2.).sin();
        let mut outline: Vec<V> = (0..points)
            .map(|i| {
                let a = (PI - sweep) / 2. + sweep * i as f64 / (points - 1) as f64;
                [radius * a.cos(), radius * a.sin(), 0.]
            })
            .collect();
        outline.extend([[-half, -3., 0.], [half, -3., 0.]]);
        MixedModel {
            planes: vec![crate::MixedPlane {
                normal: [0., 0., 1.],
                loops: vec![MixedLoop::Polygon {
                    vertices: (0..outline.len()).collect(),
                }],
            }],
            vertices: outline,
            rings: vec![],
            cylinders: vec![],
            arcs: vec![],
            elliptic_arcs: vec![],
            hyperbolic_arcs: vec![],
            partial_cylinders: vec![],
        }
    }

    fn found(model: &MixedModel, axes: &[Axis]) -> Vec<Candidate> {
        let options = Options::default();
        candidates(model, &[], axes, &options, &mut Work::default()).unwrap()
    }

    fn axis_at(origin: V) -> Axis {
        Axis {
            origin,
            direction: [0., 0., 1.],
        }
    }

    #[test]
    fn a_free_arc_needs_six_points_and_forty_five_degrees() {
        let arc = found(&plate(7, 1.2, 1.5), &[]);
        assert_eq!(arc.len(), 1);
        assert_eq!(arc[0].chain, (0..7).collect::<Vec<_>>());
        assert!((arc[0].radius - 1.5).abs() < 1e-9 && norm(arc[0].center) < 1e-9);
        assert!(found(&plate(5, 0.9, 1.5), &[]).is_empty());
        assert!(found(&plate(7, 0.7, 1.5), &[]).is_empty());
        // Steps above fifteen degrees describe a polygon.
        assert!(found(&plate(7, 1.7, 1.5), &[]).is_empty());
    }

    #[test]
    fn a_short_arc_needs_the_axis_of_a_proven_wall() {
        let model = plate(4, 0.32, 8.);
        assert!(found(&model, &[]).is_empty());
        let coaxial = axis_at([0., 0., 41.]);
        assert_eq!(found(&model, &[coaxial]).len(), 1);
        assert!(found(&model, &[axis_at([1e-3, 0., 0.])]).is_empty());
        assert!(found(&model, &[axis_at([0., 16., 0.])]).is_empty());
        let crossing = Axis {
            origin: [0.; 3],
            direction: [0., 1., 0.],
        };
        assert!(found(&model, &[crossing]).is_empty());
        // Three points always lie on some circle.
        let sparse = plate(3, 0.32, 8.);
        assert!(found(&sparse, &[axis_at([0.; 3])]).is_empty());
    }

    #[test]
    fn a_slightly_bent_edge_or_a_moved_vertex_is_not_an_arc() {
        // The bulge is only 0.2 mm over 1000 mm of radius times the angle.
        let bent = plate(6, 2e-3, 1000.);
        assert!(found(&bent, &[axis_at([0.; 3])]).is_empty());
        let mut dented = plate(7, 1.2, 1.5);
        dented.vertices[3][1] += 1e-3;
        assert!(found(&dented, &[]).is_empty());
    }

    #[test]
    fn claimed_edges_are_not_measured_twice_and_the_budget_applies() {
        let model = plate(7, 1.2, 1.5);
        let options = Options::default();
        let claimed = found(&model, &[]);
        let again = candidates(&model, &claimed, &[], &options, &mut Work::default()).unwrap();
        assert!(again.is_empty());
        let mut work = Work::default();
        work.spend(10_000_000).unwrap();
        assert_eq!(
            candidates(&model, &[], &[], &options, &mut work)
                .err()
                .unwrap()
                .code,
            "recognition.too_complex"
        );
    }
}
