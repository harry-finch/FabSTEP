//! Cylindrical walls filleted at both ends, modelled and meshed by FreeCAD.
//! Each STEP face must own exactly the triangles of one CAD face.
use fabstep_app::{convert_document_with_provenance, InputFormat};
use fabstep_cad::ResultFaceFamily;
use fabstep_core::{Options, ReconstructionMode};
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
    #[serde(default)]
    volume_mm3: f64,
    #[serde(default)]
    bounds_mm: [[f64; 3]; 2],
    faces: Vec<Face>,
}

#[derive(Deserialize)]
struct Face {
    family: String,
    triangles: [usize; 2],
    radius_mm: Option<f64>,
}

fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/two_fillets")
        .join(name)
}

fn stl(name: &str) -> Vec<u8> {
    std::fs::read(path(&format!("{name}.stl"))).unwrap()
}

fn cases() -> BTreeMap<String, Case> {
    let manifest: Manifest =
        serde_json::from_slice(&std::fs::read(path("manifest.json")).unwrap()).unwrap();
    manifest.cases
}

fn options(reconstruction: ReconstructionMode) -> Options {
    Options {
        reconstruction,
        ..Options::default()
    }
}

fn check_every_face(name: &str) {
    let options = options(ReconstructionMode::Auto);
    let case = &cases()[name];
    assert_eq!(case.kind, "solid");
    let doc = convert_document_with_provenance(&stl(name), InputFormat::Stl, &options)
        .unwrap_or_else(|e| panic!("{name}: {e}"));
    let cad = &doc.report.cad;
    assert_eq!((cad.solids, cad.faces), (1, case.faces.len()), "{name}");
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
    let recognition = conversion.rounded_recognition.as_ref().unwrap();
    assert!(recognition.report.max_deviation_bound_mm <= options.max_deviation_mm);
    let mut radii: Vec<_> = recognition
        .model
        .tori
        .iter()
        .map(|t| t.minor_radius_mm)
        .collect();
    let mut expected: Vec<_> = case
        .faces
        .iter()
        .filter(|f| f.family == "torus")
        .map(|f| f.radius_mm.unwrap())
        .collect();
    radii.sort_by(f64::total_cmp);
    expected.sort_by(f64::total_cmp);
    assert_eq!(radii.len(), expected.len(), "{name}");
    for (actual, expected) in radii.iter().zip(&expected) {
        assert!((actual - expected).abs() < 1e-5, "{name}: {radii:?}");
    }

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
                ResultFaceFamily::Cone => "cone",
                ResultFaceFamily::Torus => "torus",
                _ => "other",
            };
            (ids, family)
        })
        .collect();
    let expected: BTreeSet<(Vec<usize>, &str)> = case
        .faces
        .iter()
        .map(|f| ((f.triangles[0]..f.triangles[1]).collect(), &*f.family))
        .collect();
    assert_eq!(
        expected.iter().map(|f| f.0.len()).sum::<usize>(),
        case.triangles
    );
    assert!(
        actual == expected,
        "{name}: STEP and CAD faces own different triangles"
    );
}

#[test]
fn a_boss_keeps_its_foot_and_its_head_fillets() {
    check_every_face("boss");
}

#[test]
fn a_tilted_boss_keeps_the_same_faces() {
    check_every_face("boss-tilted");
}

#[test]
fn a_foot_fillet_combines_with_a_chamfer() {
    check_every_face("boss-chamfered");
}

#[test]
fn a_through_hole_is_rounded_on_both_sides() {
    check_every_face("hole");
}

#[test]
fn a_counterbore_combines_its_rim_and_floor_fillets() {
    check_every_face("counterbore");
}

#[test]
fn a_stepped_shaft_keeps_three_walls_and_six_fillets() {
    check_every_face("shaft");
}

#[test]
fn every_fixture_is_checked_by_one_of_these_tests() {
    let solid = |kind: &str| cases().values().filter(|c| c.kind == kind).count();
    assert_eq!((solid("solid"), solid("refused")), (6, 2));
}

#[test]
fn bent_fillets_and_drafted_walls_keep_their_facets() {
    for (name, case) in cases() {
        if case.kind != "refused" {
            continue;
        }
        let surfaces = options(ReconstructionMode::Surfaces);
        let a = fabstep_core::analyze_stl(&stl(&name), &surfaces).unwrap();
        assert_eq!(a.mesh.triangles.len(), case.triangles);
        let refused = fabstep_core::recognize_rounded(&a, &surfaces).unwrap_err();
        assert_eq!(refused.code, "recognition.surface_unproven", "{name}");
        let auto = options(ReconstructionMode::Auto);
        let r = fabstep_core::recognize_automatic(&a, &auto).unwrap();
        assert_eq!((r.report.tori, r.report.cylinders), (0, 0), "{name}");
        assert!(r.model.revolved.mixed.planes.len() > case.faces.len());
    }
}
