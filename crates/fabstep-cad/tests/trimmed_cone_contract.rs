//! Conical chamfers cut by flat sides, specified independently of the recognizer.
use fabstep_cad::{
    build_rounded_step, build_rounded_step_with_token_groups, planar_face_profile, result_faces,
    tessellate_step, ResultFaceFamily,
};
use fabstep_core::{
    CircularRing, HyperbolicArc, MixedLoop, MixedModel, MixedPlane, MixedSegment, RevolvedModel,
    RoundedModel, TrimmedCone,
};
use std::f64::consts::PI;

type V = [f64; 3];

/// Upright prism with one chamfer on its top end.
struct Prism {
    sides: usize,
    flat: f64,
    height: f64,
    ring: f64,
    /// Radius gained per millimetre below the top end.
    slope: f64,
}

const HEAD: Prism = Prism {
    sides: 6,
    flat: 6.5,
    height: 5.3,
    ring: 6.2,
    slope: 1.7320508075688772,
};

impl Prism {
    fn half_turn(&self) -> f64 {
        PI / self.sides as f64
    }

    fn volume(&self) -> f64 {
        let (n, d, r, a) = (self.sides as f64, self.flat, self.ring, self.half_turn());
        let area = n * d * d * a.tan();
        // Integral of the distance to the axis over the polygon.
        let moment = n * d.powi(3) / 3. * (a.tan() / a.cos() + a.tan().asinh());
        let ring_area = PI * r * r;
        let cut = (moment - 2. * PI * r.powi(3) / 3. - r * (area - ring_area)) / self.slope;
        area * self.height - cut
    }

    /// The model under a rigid placement given by its axes and origin.
    fn model(&self, axes: [V; 3], origin: V) -> RoundedModel {
        let (n, d) = (self.sides, self.flat);
        let turn = |v: V| -> V { std::array::from_fn(|k| (0..3).map(|i| v[i] * axes[i][k]).sum()) };
        let place = |v: V| -> V {
            let p = turn(v);
            std::array::from_fn(|k| p[k] + origin[k])
        };
        let a = self.half_turn();
        let corner = d / a.cos();
        let azimuth = |i: usize| (2 * i) as f64 * a;
        let mut vertices = vec![];
        for z in [0., self.height - (corner - self.ring) / self.slope] {
            for i in 0..n {
                let t = azimuth(i) + a;
                vertices.push(place([corner * t.cos(), corner * t.sin(), z]));
            }
        }
        let top = [0., 0., self.height];
        let apex = [0., 0., self.height + self.ring / self.slope];
        let mut planes = vec![
            MixedPlane {
                normal: turn([0., 0., -1.]),
                loops: vec![MixedLoop::Polygon {
                    vertices: (0..n).rev().collect(),
                }],
            },
            MixedPlane {
                normal: turn([0., 0., 1.]),
                loops: vec![MixedLoop::Circle { ring: 0 }],
            },
        ];
        // Side i runs from corner i-1 to corner i. The axis points down from
        // the apex, so azimuths around it decrease with i.
        let mut arcs = vec![];
        let line = |from, to| MixedSegment::Line {
            vertices: [from, to],
        };
        for i in 0..n {
            let (from, to) = ((i + n - 1) % n, i);
            let m = [azimuth(i).cos(), azimuth(i).sin(), 0.];
            arcs.push(HyperbolicArc {
                center: place([d * m[0], d * m[1], apex[2]]),
                axis: turn([-m[0], -m[1], 0.]),
                major_direction: turn([0., 0., -1.]),
                major_mm: d / self.slope,
                minor_mm: d,
                parameters: [(-a.tan()).asinh(), a.tan().asinh()],
                vertices: [n + to, n + from],
            });
            planes.push(MixedPlane {
                normal: turn(m),
                loops: vec![MixedLoop::Segments {
                    segments: vec![
                        line(from, to),
                        line(to, n + to),
                        MixedSegment::HyperbolicArc {
                            arc: i,
                            reversed: false,
                        },
                        line(n + from, from),
                    ],
                }],
            });
        }
        RoundedModel {
            trimmed_cones: vec![TrimmedCone {
                apex: place(apex),
                ring: 0,
                arcs: (0..n).rev().collect(),
                inner: false,
            }],
            torus_sectors: vec![],
            smooth_revolution: None,
            unequal_pocket: None,
            drilled_shaft: None,
            cross_drill: None,
            linear_blend: None,
            octants: vec![],
            partial_cones: vec![],
            revolved: RevolvedModel {
                mixed: MixedModel {
                    vertices,
                    rings: vec![CircularRing {
                        center: place(top),
                        axis: turn([0., 0., -1.]),
                        radius_mm: self.ring,
                    }],
                    planes,
                    cylinders: vec![],
                    arcs: vec![],
                    elliptic_arcs: vec![],
                    hyperbolic_arcs: arcs,
                    partial_cylinders: vec![],
                },
                cones: vec![],
            },
            spheres: vec![],
            tori: vec![],
        }
    }
}

const UPRIGHT: [V; 3] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];

/// Rotation about (1, 3, 2) by 0.89 rad.
fn tilted() -> [V; 3] {
    let k = [1., 3., 2.].map(|v: f64| v / 14_f64.sqrt());
    let (s, c) = 0.89_f64.sin_cos();
    std::array::from_fn(|i| {
        let mut e = [0.; 3];
        e[i] = 1.;
        let cross = [
            k[1] * e[2] - k[2] * e[1],
            k[2] * e[0] - k[0] * e[2],
            k[0] * e[1] - k[1] * e[0],
        ];
        std::array::from_fn(|j| e[j] * c + cross[j] * s + k[j] * k[i] * (1. - c))
    })
}

#[test]
fn volumes_match_the_closed_form_in_any_pose() {
    let wide = Prism {
        sides: 4,
        ring: 6.3,
        ..HEAD
    };
    let triangular = Prism {
        sides: 3,
        height: 9.,
        ..HEAD
    };
    let many = Prism {
        sides: 12,
        flat: 40.,
        ring: 39.,
        slope: 1.,
        height: 20.,
    };
    for prism in [HEAD, wide, triangular, many] {
        for (axes, origin) in [(UPRIGHT, [0.; 3]), (tilted(), [15., -7., 21.])] {
            let step = build_rounded_step(&prism.model(axes, origin)).unwrap();
            let volume = prism.volume();
            assert!(
                (step.report.volume_mm3 - volume).abs() < 1e-8 * volume,
                "{} sides: {} / {volume}",
                prism.sides,
                step.report.volume_mm3
            );
            assert_eq!(
                (step.report.faces, step.report.conical_faces),
                (prism.sides + 3, 1)
            );
        }
    }
}

// OCCT 7.9 alone reports a box 0.09 mm too short here: the highest point of an
// oblique hyperbola lies between its ends.
#[test]
fn bounds_include_the_top_of_an_oblique_hyperbola() {
    let model = HEAD.model(tilted(), [15., -7., 21.]);
    let step = build_rounded_step(&model).unwrap();
    let mut low = [f64::INFINITY; 3];
    let mut high = [f64::NEG_INFINITY; 3];
    let mut include = |p: V| {
        for k in 0..3 {
            low[k] = low[k].min(p[k]);
            high[k] = high[k].max(p[k]);
        }
    };
    let mixed = &model.revolved.mixed;
    mixed.vertices.iter().for_each(|&p| include(p));
    for arc in &mixed.hyperbolic_arcs {
        let (a, x) = (arc.axis, arc.major_direction);
        let y = [
            a[1] * x[2] - a[2] * x[1],
            a[2] * x[0] - a[0] * x[2],
            a[0] * x[1] - a[1] * x[0],
        ];
        let [from, to] = arc.parameters;
        for i in 0..=20_000 {
            let t = from + (to - from) * i as f64 / 20_000.;
            include(std::array::from_fn(|k| {
                arc.center[k] + arc.major_mm * t.cosh() * x[k] + arc.minor_mm * t.sinh() * y[k]
            }));
        }
    }
    let ring = &mixed.rings[0];
    for k in 0..3 {
        let reach = ring.radius_mm * (1. - ring.axis[k].powi(2)).sqrt();
        low[k] = low[k].min(ring.center[k] - reach);
        high[k] = high[k].max(ring.center[k] + reach);
    }
    for (actual, expected) in step.report.bounds_mm.iter().zip([low, high]) {
        for (a, e) in actual.iter().zip(expected) {
            assert!((a - e).abs() < 1e-6, "{a} / {e}");
        }
    }
}

#[test]
fn each_face_keeps_its_token_and_its_neighbours() {
    let model = HEAD.model(tilted(), [0.; 3]);
    let planes: Vec<_> = (11..19).collect();
    let step = build_rounded_step_with_token_groups(
        &model,
        [
            &planes,
            &[],
            &[],
            &[],
            &[],
            &[],
            &[42],
            &[],
            &[],
            &[],
            &[],
            &[],
        ],
    )
    .unwrap();
    let result = result_faces(&step.bytes).unwrap();
    assert_eq!(result.faces.len(), 9);
    let cone = result
        .faces
        .iter()
        .position(|f| f.family == ResultFaceFamily::Cone)
        .unwrap();
    assert_eq!(result.faces[cone].source_face_token, Some(42));
    let mut tokens: Vec<_> = result
        .faces
        .iter()
        .map(|f| f.source_face_token.unwrap())
        .collect();
    tokens.sort_unstable();
    assert_eq!(tokens, [11, 12, 13, 14, 15, 16, 17, 18, 42]);
}

#[test]
fn display_triangles_stay_on_the_solid() {
    let step = build_rounded_step(&HEAD.model(UPRIGHT, [0.; 3])).unwrap();
    let deflection = 0.005;
    let mesh = tessellate_step(&step.bytes, deflection).unwrap();
    let mut six = 0.;
    for t in &mesh.triangles {
        let [a, b, c] = t.map(|v| mesh.vertices[v]);
        six += a[0] * (b[1] * c[2] - b[2] * c[1])
            + a[1] * (b[2] * c[0] - b[0] * c[2])
            + a[2] * (b[0] * c[1] - b[1] * c[0]);
        // Above the chamfer line, no point of a facet rises over the cone.
        let p: V = std::array::from_fn(|k| (a[k] + b[k] + c[k]) / 3.);
        let ceiling = HEAD.height - (p[0].hypot(p[1]) - HEAD.ring).max(0.) / HEAD.slope;
        assert!(p[2] < ceiling + 2. * deflection, "{p:?}");
    }
    let volume = HEAD.volume();
    assert!((six / 6. - volume).abs() < 2e-3 * volume);
}

#[test]
fn a_side_with_an_arc_has_no_dxf_profile_but_its_end_does() {
    let step = build_rounded_step(&HEAD.model(UPRIGHT, [0.; 3])).unwrap();
    let result = result_faces(&step.bytes).unwrap();
    let mut refused = 0;
    for (id, face) in result.faces.iter().enumerate() {
        if face.family != ResultFaceFamily::Plane {
            continue;
        }
        match planar_face_profile(&step.bytes, id) {
            Ok(_) => {}
            Err(e) => {
                assert_eq!(e.code, "dxf.unsupported_curve");
                refused += 1;
            }
        }
    }
    assert_eq!(refused, HEAD.sides);
}

type Change = fn(&mut RoundedModel);

#[test]
fn inconsistent_models_are_refused_with_a_stable_code() {
    let changes: [(&str, Change); 19] = [
        ("missing cone", |m| m.trimmed_cones.clear()),
        ("unknown ring", |m| m.trimmed_cones[0].ring = 1),
        ("two cones on one ring", |m| {
            let copy = m.trimmed_cones[0].clone();
            m.trimmed_cones.push(copy);
        }),
        ("unused arc", |m| {
            m.trimmed_cones[0].arcs.pop();
        }),
        ("unknown arc", |m| m.trimmed_cones[0].arcs[0] = 6),
        ("arc used twice", |m| m.trimmed_cones[0].arcs[0] = 0),
        ("reversed chain", |m| m.trimmed_cones[0].arcs.reverse()),
        ("moved apex", |m| m.trimmed_cones[0].apex[2] += 1e-3),
        ("apex off the axis", |m| m.trimmed_cones[0].apex[0] += 1e-3),
        ("apex at infinity", |m| {
            m.trimmed_cones[0].apex[2] = f64::INFINITY
        }),
        ("inner instead of outer", |m| {
            m.trimmed_cones[0].inner = true
        }),
        ("larger ring", |m| {
            m.revolved.mixed.rings[0].radius_mm += 1e-3
        }),
        ("steeper arc", |m| {
            m.revolved.mixed.hyperbolic_arcs[2].major_mm *= 1.001
        }),
        ("shifted arc", |m| {
            m.revolved.mixed.hyperbolic_arcs[2].center[2] += 1e-3
        }),
        ("arc past its corner", |m| {
            m.revolved.mixed.hyperbolic_arcs[2].parameters[1] += 1e-3
        }),
        ("empty arc", |m| {
            m.revolved.mixed.hyperbolic_arcs[2].parameters = [0.1, 0.1]
        }),
        ("wrong corner", |m| {
            m.revolved.mixed.hyperbolic_arcs[2].vertices[0] = 0
        }),
        ("arc missing from its side", |m| {
            let MixedLoop::Segments { segments } = &mut m.revolved.mixed.planes[4].loops[0] else {
                unreachable!()
            };
            let MixedSegment::HyperbolicArc { arc, .. } = segments[2] else {
                unreachable!()
            };
            let [from, to] = m.revolved.mixed.hyperbolic_arcs[arc].vertices;
            segments[2] = MixedSegment::Line {
                vertices: [from, to],
            };
        }),
        ("arc travelled backwards", |m| {
            let MixedLoop::Segments { segments } = &mut m.revolved.mixed.planes[4].loops[0] else {
                unreachable!()
            };
            segments[2] = MixedSegment::HyperbolicArc {
                arc: 2,
                reversed: true,
            };
        }),
    ];
    for (name, change) in changes {
        let mut model = HEAD.model(UPRIGHT, [0.; 3]);
        change(&mut model);
        let error = build_rounded_step(&model)
            .err()
            .unwrap_or_else(|| panic!("{name}: accepted"));
        assert!(
            ["cad.invalid_model", "cad.invalid_solid"].contains(&&*error.code),
            "{name}: {} {}",
            error.code,
            error.message
        );
    }
}
