//! Conical chamfers cut by flat sides: what must not change the result, and
//! what must bring the facets back.
use fabstep_core::{
    analyze_stl, recognize_automatic, Options, ReconstructionMode, RoundedFaceRef,
    RoundedRecognition,
};

type Facet = [[f32; 3]; 3];

fn facets(name: &str) -> Vec<Facet> {
    let path = format!(
        "{}/../../fixtures/trimmed_cones/{name}.stl",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(path).unwrap();
    bytes[84..]
        .chunks_exact(50)
        .map(|facet| {
            std::array::from_fn(|v| {
                std::array::from_fn(|k| {
                    let at = 12 + 12 * v + 4 * k;
                    f32::from_le_bytes(facet[at..at + 4].try_into().unwrap())
                })
            })
        })
        .collect()
}

fn stl(facets: &[Facet]) -> Vec<u8> {
    let mut bytes = vec![0; 80];
    bytes.extend((facets.len() as u32).to_le_bytes());
    for facet in facets {
        bytes.extend([0; 12]);
        for value in facet.iter().flatten() {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend([0; 2]);
    }
    bytes
}

fn options() -> Options {
    Options {
        reconstruction: ReconstructionMode::Auto,
        ..Options::default()
    }
}

fn recognize(facets: &[Facet], options: &Options) -> RoundedRecognition {
    let analysis = analyze_stl(&stl(facets), options).unwrap();
    recognize_automatic(&analysis, options).unwrap()
}

/// Flat faces, cylinders, whole cones and trimmed cones.
fn faces(r: &RoundedRecognition) -> [usize; 4] {
    let revolved = &r.model.revolved;
    [
        revolved.mixed.planes.len(),
        revolved.mixed.cylinders.len(),
        revolved.cones.len(),
        r.model.trimmed_cones.len(),
    ]
}

#[test]
fn facet_order_and_mirroring_change_nothing() {
    let source = facets("nut");
    let expected = recognize(&source, &options());
    assert_eq!(faces(&expected), [8, 1, 2, 2]);
    let count = source.len();
    // 389 is coprime to the facet count, so every facet appears once.
    let shuffled: Vec<Facet> = (0..count)
        .map(|i| {
            let [a, b, c] = source[i * 389 % count];
            [b, c, a]
        })
        .collect();
    let mirrored: Vec<Facet> = source
        .iter()
        .map(|&[a, b, c]| [a, c, b].map(|p| [-p[0], p[1], p[2]]))
        .collect();
    for variant in [shuffled, mirrored] {
        let actual = recognize(&variant, &options());
        assert_eq!(faces(&actual), faces(&expected));
        let (a, b) = (&actual.report, &expected.report);
        assert!((a.expected_volume_mm3 - b.expected_volume_mm3).abs() < 1e-6);
        // The fits start from another vertex, itself rounded by the file.
        assert!((a.max_deviation_bound_mm - b.max_deviation_bound_mm).abs() < 1e-6);
    }
}

#[test]
fn the_same_source_gives_the_same_model() {
    let source = facets("bolt");
    let read = || format!("{:?}", recognize(&source, &options()).model);
    assert_eq!(read(), read());
}

#[test]
fn the_deviation_budget_is_never_exceeded() {
    let source = facets("bolt");
    let bound = recognize(&source, &options()).report.max_deviation_bound_mm;
    assert!(bound > 0.02 && bound <= options().max_deviation_mm);
    // First the shank no longer fits, then the chamfer itself.
    for (share, kept) in [(0.99, 1), (0.5, 0)] {
        let tight = Options {
            max_deviation_mm: bound * share,
            ..options()
        };
        let r = recognize(&source, &tight);
        assert_eq!(faces(&r)[1..], [0, 0, kept]);
        assert!(r.report.max_deviation_bound_mm <= tight.max_deviation_mm);
    }
}

/// Move every copy of the vertices accepted by `select`.
fn moved(source: &[Facet], select: impl Fn([f32; 3]) -> bool, by: [f32; 3]) -> Vec<Facet> {
    source
        .iter()
        .map(|facet| {
            facet.map(|p| {
                if select(p) {
                    std::array::from_fn(|k| p[k] + by[k])
                } else {
                    p
                }
            })
        })
        .collect()
}

#[test]
fn a_displaced_corner_or_boundary_point_keeps_the_facets() {
    let source = facets("bolt");
    let r = recognize(&source, &options());
    let model = &r.model.revolved.mixed;
    let arc = &model.hyperbolic_arcs[0];
    let corner = model.vertices[arc.vertices[0]];
    let near = |p: [f32; 3], q: [f64; 3]| (0..3).all(|k| (f64::from(p[k]) - q[k]).abs() < 1e-4);
    // Along the axis: the side stays flat, only the cone loses its corner.
    let off_corner = moved(&source, |p| near(p, corner), [0., 0., -2e-3]);
    assert!(recognize(&off_corner, &options())
        .model
        .trimmed_cones
        .is_empty());

    // A point inside the arc belongs to the cone and to one side only.
    let analysis = analyze_stl(&stl(&source), &options()).unwrap();
    let inside = r
        .triangle_faces
        .iter()
        .zip(&analysis.mesh.triangles)
        .filter(|(face, _)| matches!(face, RoundedFaceRef::TrimmedCone { .. }))
        .flat_map(|(_, triangle)| triangle)
        .map(|&v| analysis.mesh.vertices[v])
        .find(|p| {
            let d: f64 = (0..3)
                .map(|k| (p[k] - arc.center[k]) * arc.axis[k])
                .sum::<f64>()
                .abs();
            d < 1e-5 && !near(p.map(|v| v as f32), corner) && {
                let [_, end] = arc.vertices.map(|v| model.vertices[v]);
                !near(p.map(|v| v as f32), end)
            }
        })
        .unwrap();
    let off_arc = moved(&source, |p| near(p, inside), [0., 0., -2e-3]);
    assert!(recognize(&off_arc, &options())
        .model
        .trimmed_cones
        .is_empty());
}
