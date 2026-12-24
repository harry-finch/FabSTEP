//! A round tube whose wall is pierced on one side by a transverse bore, as on
//! a slotted pin or a set-screw collar. The bore opens in the central hole
//! and leaves the opposite wall untouched.
//!
//! Five charts own every triangle: two annular ends, two coaxial walls and
//! the bore. Contacts other than those of the ideal solid are refused, so a
//! blind bore, a second opening or a slot can never be completed by guess.
use super::*;

struct Annulus {
    axis: V,
    center: V,
    radius: f64,
    inner: f64,
}

fn annuli(mesh: &Mesh, adjacency: &[Vec<usize>], areas: &[V], tol: f64) -> Option<[Annulus; 2]> {
    let mut ends = Vec::new();
    for region in flat_regions(mesh, adjacency, areas, 2)? {
        let mut circles = Vec::new();
        for ids in &region.contours {
            let points: Vec<_> = ids.iter().map(|&v| mesh.vertices[v]).collect();
            circles.extend(circle(&points, region.axis, tol));
        }
        circles.sort_by(|a, b| b.1.total_cmp(&a.1));
        let [(center, radius), (other, inner)] = circles[..] else {
            continue;
        };
        if norm(sub(other, center)) > tol || !flat(mesh, &region, center, tol) {
            continue;
        }
        if ends.len() == 2 {
            return None;
        }
        ends.push(Annulus {
            axis: region.axis,
            center,
            radius,
            inner,
        });
    }
    ends.try_into().ok()
}

/// Contours in the order bottom, top and bore mouth, on each coaxial wall.
type Contours = [[Vec<(usize, usize)>; 3]; 2];

pub(crate) fn candidate(
    a: &Analysis,
    o: &Options,
    adjacency: &[Vec<usize>],
    work: &mut Work,
) -> Option<RoundedRecognition> {
    let mesh = &a.mesh;
    let areas = areas(a, work, 2)?;
    let tol = o.cylinder_fit_tolerance_mm.min(1e-5);
    let budget = o.max_deviation_mm.min(0.05);
    let [bottom, top] = annuli(mesh, adjacency, &areas, tol)?;
    let axis = unit(sub(top.center, bottom.center))?;
    let height = norm(sub(top.center, bottom.center));
    if (top.radius - bottom.radius).abs() > tol
        || (top.inner - bottom.inner).abs() > tol
        || dot(bottom.axis, axis) > -1. + 1e-10
        || dot(top.axis, axis) < 1. - 1e-10
    {
        return None;
    }
    let radius = (top.radius + bottom.radius) * 0.5;
    let inner = (top.inner + bottom.inner) * 0.5;
    // Whatever belongs to neither end nor coaxial wall can only nominate the
    // bore. The classification below checks these triangles again.
    let start = unit(radial([axis[1], axis[2], axis[0]], axis))
        .or_else(|| unit(radial([1., 0., 0.], axis)))?;
    let side = cross(axis, start);
    let unknown: Vec<_> = mesh
        .triangles
        .iter()
        .enumerate()
        .filter(|&(i, t)| {
            let tri = t.map(|v| {
                let p = sub(mesh.vertices[v], bottom.center);
                [dot(p, start), dot(p, side), dot(p, axis)]
            });
            let at = |z: f64| tri.iter().all(|p| (p[2] - z).abs() <= tol);
            !at(0.)
                && !at(height)
                && wall(tri, radius, 1., tol, norm(areas[i])).is_none()
                && wall(tri, inner, -1., tol, norm(areas[i])).is_none()
        })
        .map(|(i, _)| i)
        .collect();
    let samples: Vec<_> = unknown
        .iter()
        .flat_map(|&i| mesh.triangles[i])
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|v| mesh.vertices[v])
        .collect();
    let (mut bx, bore, bore_radius) = bore_support(&unknown, &areas, &samples, axis, tol)?;
    // The axis points towards the pierced wall.
    let reach = samples
        .iter()
        .map(|&p| dot(sub(p, bottom.center), bx))
        .sum::<f64>();
    if reach < 0. {
        bx = scale(bx, -1.);
    }
    let d = sub(bore, bottom.center);
    let mut model = DrilledShaft {
        origin: bottom.center,
        shaft_axis: axis,
        bore_axis: bx,
        height_mm: height,
        radius_mm: radius,
        bore_radius_mm: bore_radius,
        bore_offset_mm: dot(d, cross(axis, bx)),
        bore_height_mm: dot(d, axis),
        cycles: Default::default(),
        witness_tolerance_mm: tol,
        tube: Some(TubeBore {
            radius_mm: inner,
            rims: Default::default(),
        }),
    };
    let p: Vec<_> = mesh.vertices.iter().map(|&p| model.local(p)).collect();
    let mut owners = Vec::with_capacity(mesh.triangles.len());
    let mut bounds = [0_f64; 5];
    let mut radial_error = 0_f64;
    let mut borders: BTreeMap<(usize, usize), (usize, usize, usize)> = BTreeMap::new();
    let mut contours = Contours::default();
    for (i, t) in mesh.triangles.iter().enumerate() {
        let tri = t.map(|v| p[v]);
        let a3 = norm(areas[i]);
        let cap = |z: f64, sign: f64| {
            let err = tri.iter().map(|p| (p[2] - z).abs()).fold(0., f64::max);
            (err <= tol && sign * area(tri.map(|p| [p[0], p[1]])) > 1e-10_f64.max(a3 * 0.5))
                .then_some(err)
        };
        let across = tri.map(|p| {
            [
                p[1] - model.bore_offset_mm,
                p[2] - model.bore_height_mm,
                p[0],
            ]
        });
        let fits = [
            cap(0., -1.),
            cap(height, 1.),
            wall(tri, radius, 1., tol, a3),
            wall(across, bore_radius, -1., tol, a3),
            wall(tri, inner, -1., tol, a3),
        ];
        let mut valid = fits
            .into_iter()
            .enumerate()
            .filter_map(|(i, b)| Some((i, b?)))
            .filter(|(_, b)| *b <= budget);
        let (owner, b) = valid.next()?;
        if valid.next().is_some() {
            return None;
        }
        let from = |points: [V; 3], r: f64| {
            points
                .iter()
                .map(|p| (p[0].hypot(p[1]) - r).abs())
                .fold(0., f64::max)
        };
        let residual = match owner {
            2 => from(tri, radius),
            3 => from(across, bore_radius),
            4 => from(tri, inner),
            _ => 0.,
        };
        radial_error = radial_error.max(residual);
        bounds[owner] = bounds[owner].max(b - residual);
        owners.push(owner);
        for j in 0..3 {
            let (u, v) = (t[j], t[(j + 1) % 3]);
            let key = (u.min(v), u.max(v));
            let Some((other, c, e)) = borders.remove(&key) else {
                borders.insert(key, (owner, u, v));
                continue;
            };
            if (c, e) != (v, u) {
                return None;
            }
            if owner == other {
                continue;
            }
            // Only a coaxial wall meets another face, never the other wall.
            let (wall, face, edge) = match (owner, other) {
                (2 | 4, 0 | 1 | 3) => (owner, other, (u, v)),
                (0 | 1 | 3, 2 | 4) => (other, owner, (c, e)),
                _ => return None,
            };
            // Both mouths lie on the pierced side.
            if face == 3 && (p[u][0] <= 0. || p[v][0] <= 0.) {
                return None;
            }
            contours[usize::from(wall == 4)][face.min(2)].push(edge);
        }
    }
    if !borders.is_empty() {
        return None;
    }
    let [outside, inside] = &contours;
    model.cycles = [
        single_cycle(&outside[0])?,
        single_cycle(&outside[1])?,
        single_cycle(&outside[2])?,
        single_cycle(&inside[2])?,
    ];
    let rims = [single_cycle(&inside[0])?, single_cycle(&inside[1])?];
    model.tube = Some(TubeBore {
        radius_mm: inner,
        rims,
    });
    if !model.valid_witnesses(&mesh.vertices) {
        return None;
    }
    // Displacement of each contour seen from the wall and from its neighbour.
    let mut drift = [0_f64; 5];
    let mut charge = |wall: usize, face: usize, [on_wall, on_face]: [f64; 2]| {
        drift[wall] = drift[wall].max(on_wall);
        drift[face] = drift[face].max(on_face);
    };
    for (i, ids) in model.cycles.iter().enumerate() {
        let (wall, face) = [(2, 0), (2, 1), (2, 3), (4, 3)][i];
        charge(wall, face, model.rim(i, ids, &mesh.vertices)?);
    }
    for (i, ids) in model.tube.iter().flat_map(|t| t.rims.iter().enumerate()) {
        charge(4, i, model.rim_on(inner, i, true, ids, &mesh.vertices)?);
    }
    // A facet leaves its surface along the normal, by `bounds`; a contour moves
    // on that surface, by `drift`. At equal height, points of radii rho <= R
    // seen under an angle t are (R - rho)² + 2 rho R (1 - cos t) apart, at most
    // (R - rho)² + (R t)²: both displacements combine as orthogonal ones.
    let face_bound = (0..5).map(|i| bounds[i].hypot(drift[i])).fold(0., f64::max);
    let bound = radial_error + face_bound + NATIVE + o.weld_tolerance_mm;
    (bound <= budget).then(|| assemble(mesh, model, owners, [radial_error, face_bound, bound]))
}
