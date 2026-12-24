//! Retaining rings and tubes pierced on one side, modelled and meshed by
//! FreeCAD. Each STEP face must own exactly the triangles of one CAD face.
use fabstep_app::{convert_document_with_provenance, InputFormat, ProvenancedDocumentConversion};
use fabstep_cad::ResultFaceFamily;
use fabstep_core::{Options, ReconstructionMode, RoundedModel};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Deserialize)]
struct Manifest {
    cases: BTreeMap<String, Case>,
}

#[derive(Deserialize)]
struct Case {
    kind: String,
    triangles: usize,
    volume_mm3: f64,
    bounds_mm: [[f64; 3]; 2],
    faces: Vec<Face>,
}

#[derive(Deserialize)]
struct Face {
    family: String,
    triangles: [usize; 2],
}

fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/ring_and_pin")
        .join(name)
}

fn stl(name: &str) -> Vec<u8> {
    std::fs::read(path(&format!("{name}.stl"))).unwrap()
}

fn cases(kind: &str) -> Vec<(String, Case)> {
    let manifest: Manifest =
        serde_json::from_slice(&std::fs::read(path("manifest.json")).unwrap()).unwrap();
    let found: Vec<_> = manifest
        .cases
        .into_iter()
        .filter(|(_, case)| case.kind == kind)
        .collect();
    assert!(!found.is_empty());
    found
}

fn auto() -> Options {
    Options {
        reconstruction: ReconstructionMode::Auto,
        ..Options::default()
    }
}

fn convert(bytes: &[u8], options: &Options) -> ProvenancedDocumentConversion {
    convert_document_with_provenance(bytes, InputFormat::Stl, options).unwrap()
}

/// Apply `f` to every vertex occurrence, so that shared vertices stay shared.
fn transformed(bytes: &[u8], f: impl Fn([f32; 3]) -> [f32; 3]) -> Vec<u8> {
    let mut out = bytes.to_vec();
    for record in out[84..].chunks_exact_mut(50) {
        for vertex in record[12..48].chunks_exact_mut(12) {
            let p = std::array::from_fn(|i| {
                f32::from_le_bytes(vertex[i * 4..i * 4 + 4].try_into().unwrap())
            });
            for (out, value) in vertex.chunks_exact_mut(4).zip(f(p)) {
                out.copy_from_slice(&value.to_le_bytes());
            }
        }
    }
    out
}

fn check_every_face(name: &str, case: &Case) {
    let options = auto();
    let doc = convert(&stl(name), &options);
    let cad = &doc.report.cad;
    let planes = case.faces.iter().filter(|f| f.family == "plane").count();
    assert_eq!(
        (
            cad.solids,
            cad.faces,
            cad.planar_faces,
            cad.cylindrical_faces
        ),
        (1, case.faces.len(), planes, case.faces.len() - planes),
        "{name}"
    );
    assert!(
        (cad.volume_mm3 - case.volume_mm3).abs() < 1e-6 * case.volume_mm3,
        "{name}: {} / {}",
        cad.volume_mm3,
        case.volume_mm3
    );
    for (actual, expected) in cad.bounds_mm.iter().zip(&case.bounds_mm) {
        for (a, e) in actual.iter().zip(expected) {
            assert!((a - e).abs() < 1e-3, "{name}: {a} / {e}");
        }
    }
    let conversion = &doc.report.bodies[0].conversion;
    let fidelity = conversion.fidelity.as_ref().unwrap();
    assert!(
        fidelity
            .source_to_result_mm
            .max(fidelity.result_to_source_mm)
            <= options.max_deviation_mm,
        "{name}"
    );
    let inspected = doc.step.result_faces().unwrap();
    let correspondence = &inspected.source_correspondence;
    assert_eq!(correspondence.status, "exact", "{name}");
    let actual: BTreeSet<(Vec<usize>, &str)> = correspondence
        .faces
        .iter()
        .map(|row| {
            let mut ids = row.source_triangle_ids.clone();
            ids.sort_unstable();
            let family = match inspected.result.faces[row.face_id].family {
                ResultFaceFamily::Plane => "plane",
                ResultFaceFamily::Cylinder => "cylinder",
                _ => "other",
            };
            (ids, family)
        })
        .collect();
    let expected: BTreeSet<(Vec<usize>, &str)> = case
        .faces
        .iter()
        .map(|f| {
            let [start, end] = f.triangles;
            ((start..end).collect(), f.family.as_str())
        })
        .collect();
    assert_eq!(expected.iter().map(|f| f.0.len()).sum::<usize>(), {
        case.triangles
    });
    assert!(
        actual == expected,
        "{name}: STEP and CAD faces own different triangles"
    );
}

#[test]
fn retaining_rings_recover_the_long_bore_and_the_short_outer_arcs() {
    for (name, case) in cases("ring") {
        check_every_face(&name, &case);
    }
}

#[test]
fn tubes_pierced_on_one_side_recover_five_faces() {
    for (name, case) in cases("pin") {
        check_every_face(&name, &case);
    }
}

#[test]
fn rounding_is_only_compensated_on_a_tilted_part_and_the_source_is_kept() {
    let aligned = |name: &str| {
        let doc = convert(&stl(name), &auto());
        let body = &doc.report.bodies[0].conversion;
        let read = fabstep_core::analyze_stl(&stl(name), &auto()).unwrap();
        assert_eq!(body.analysis.mesh.vertices, read.mesh.vertices);
        body.auto_adjustment.is_some_and(|a| a.source_aligned)
    };
    assert!(aligned("ring-coarse"));
    assert!(aligned("pin-tilted"));
    assert!(!aligned("ring-flat"));
    assert!(!aligned("pin-coarse"));
    // Without the automatic adjustment nothing is moved, nor reconstructed.
    let pinned = Options {
        auto_tune: false,
        ..auto()
    };
    let doc = convert(&stl("ring-coarse"), &pinned);
    assert_eq!(
        (doc.report.cad.solids, doc.report.cad.cylindrical_faces),
        (1, 0)
    );
}

#[test]
fn guidance_on_an_aligned_body_replays_the_same_working_copy() {
    let doc = convert(&stl("ring-coarse"), &auto());
    let before = doc.report.bodies[0].conversion.auto_adjustment.unwrap();
    assert!(before.source_aligned);
    // A short outer arc is only proven on the aligned copy.
    let display = doc.step.result_faces().unwrap();
    let arc = display
        .result
        .faces
        .iter()
        .filter(|f| f.family == ResultFaceFamily::Cylinder)
        .min_by_key(|f| f.triangle_count)
        .unwrap();
    let applied = doc
        .step
        .guided_surface(&[arc.id], fabstep_core::GuidanceFamily::Cylinder)
        .unwrap();
    let after = applied.report.bodies[0].conversion.auto_adjustment.unwrap();
    assert!(after.source_aligned);
    assert_eq!(after.plane_tolerance_mm, before.plane_tolerance_mm);
    let cad = &applied.report.cad;
    assert_eq!(
        (cad.solids, cad.planar_faces, cad.cylindrical_faces),
        (1, 4, 8)
    );
    let faces = applied.step.result_faces().unwrap();
    assert_eq!(faces.source_correspondence.status, "exact");
}

#[test]
fn other_openings_never_become_a_tube_pierced_on_one_side() {
    let options = auto();
    let is_tube = |bytes: &[u8]| {
        let a = fabstep_core::analyze_stl(bytes, &options).unwrap();
        fabstep_core::recognize_automatic(&a, &options)
            .unwrap()
            .model
            .drilled_shaft
            .is_some_and(|s| s.tube.is_some())
    };
    for (name, case) in cases("refused") {
        assert!(!is_tube(&stl(&name)), "{name}");
        // The part still converts, with its facets.
        let cad = convert(&stl(&name), &options).report.cad;
        assert_eq!(cad.solids, 1, "{name}");
        assert!(cad.faces > case.faces.len(), "{name}");
    }
    // One vertex of each mouth leaves its surface; the mesh stays closed.
    let source = stl("pin-coarse");
    let a = fabstep_core::analyze_stl(&source, &options).unwrap();
    let shaft = fabstep_core::recognize_automatic(&a, &options)
        .unwrap()
        .model
        .drilled_shaft
        .unwrap();
    for mouth in [2, 3] {
        let ids = &shaft.cycles[mouth];
        let moved = a.mesh.vertices[ids[ids.len() / 5]].map(|c| c as f32);
        let dented = transformed(&source, |p| {
            if p == moved {
                [p[0], p[1], p[2] + 0.02]
            } else {
                p
            }
        });
        assert!(!is_tube(&dented), "mouth {mouth}");
        let cad = convert(&dented, &options).report.cad;
        assert_eq!((cad.solids, cad.cylindrical_faces), (1, 0));
    }
    // A stricter fidelity request than the facets allow is never relaxed.
    let strict = Options {
        max_deviation_mm: 0.01,
        ..auto()
    };
    assert!(fabstep_core::recognize_automatic(&a, &strict)
        .is_ok_and(|r| r.model.drilled_shaft.is_none()));
}

#[test]
fn forged_tube_models_are_refused_by_the_native_builder() {
    let options = auto();
    let a = fabstep_core::analyze_stl(&stl("pin-coarse"), &options).unwrap();
    let model = fabstep_core::recognize_automatic(&a, &options)
        .unwrap()
        .model;
    let built = fabstep_cad::build_rounded_step(&model).unwrap();
    assert_eq!(built.report.cylindrical_faces, 3);
    type Forgery = fn(&mut RoundedModel);
    let forgeries: [(&str, Forgery); 9] = [
        ("solid shaft", |m| {
            m.drilled_shaft.as_mut().unwrap().tube = None;
        }),
        ("opposite wall", |m| {
            let s = m.drilled_shaft.as_mut().unwrap();
            s.bore_axis = s.bore_axis.map(|c| -c);
        }),
        ("inner radius", |m| tube(m).radius_mm += 0.01),
        ("not finite", |m| tube(m).radius_mm = f64::NAN),
        ("swapped rims", |m| tube(m).rims.swap(0, 1)),
        ("missing rim", |m| tube(m).rims[1].clear()),
        ("reversed rim", |m| tube(m).rims[0].reverse()),
        ("swapped mouths", |m| {
            m.drilled_shaft.as_mut().unwrap().cycles.swap(2, 3);
        }),
        ("missing cap contour", |m| {
            m.revolved.mixed.planes[0].loops.pop();
        }),
    ];
    for (name, forge) in forgeries {
        let mut forged = model.clone();
        forge(&mut forged);
        assert_eq!(
            fabstep_cad::build_rounded_step(&forged)
                .err()
                .unwrap_or_else(|| panic!("{name} was built"))
                .code,
            "cad.invalid_model",
            "{name}"
        );
    }
}

fn tube(m: &mut RoundedModel) -> &mut fabstep_core::TubeBore {
    m.drilled_shaft.as_mut().unwrap().tube.as_mut().unwrap()
}
