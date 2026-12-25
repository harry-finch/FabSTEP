//! Conical chamfers cut by flat sides, modelled and meshed by FreeCAD.
//! Each STEP face must own exactly the triangles of one CAD face.
use fabstep_app::{convert_document_with_provenance, InputFormat};
use fabstep_cad::ResultFaceFamily;
use fabstep_core::{
    GuidanceFamily, Options, ProfileFrame, ProfileSegment, ReconstructionMode, RoundedFaceRef,
    SectionRequest,
};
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
}

fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/trimmed_cones")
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
    let cones = recognition.model.trimmed_cones.len();
    let has = |code: &str| {
        let diagnostics = &recognition.report.diagnostics;
        diagnostics.iter().find(|d| d.code == code).map(|d| d.count)
    };
    assert!(cones > 0, "{name}");
    assert_eq!(has("recognition.trimmed_cones_fitted"), Some(cones));
    // The report counts the vertices which really differ from the source. A
    // compensated part is compared with its working copy, which is not kept.
    let adjusted = conversion.auto_adjustment.as_ref();
    if !adjusted.is_some_and(|a| a.source_aligned) {
        let source = &conversion.analysis.mesh.vertices;
        let model = &recognition.model.revolved.mixed.vertices;
        let moved = source.iter().zip(model).filter(|(a, b)| a != b).count();
        assert_eq!(
            has("recognition.trimmed_corners_adjusted").unwrap_or(0),
            moved,
            "{name}"
        );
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
fn a_nut_keeps_six_sides_and_four_cones() {
    check_every_face("nut");
}

#[test]
fn a_tilted_nut_keeps_the_same_faces() {
    check_every_face("nut-tilted");
}

#[test]
fn sides_need_not_lie_at_the_same_distance() {
    check_every_face("nut-uneven");
}

#[test]
fn a_square_nut_has_wide_arcs() {
    check_every_face("nut-square");
}

#[test]
fn a_bolt_head_combines_with_its_shank() {
    check_every_face("bolt");
}

#[test]
fn a_tilted_bolt_keeps_the_same_faces() {
    check_every_face("bolt-tilted");
}

#[test]
fn a_hexagonal_recess_is_entered_through_an_inner_cone() {
    check_every_face("socket");
}

#[test]
fn a_standoff_keeps_the_hole_drilled_in_its_side() {
    check_every_face("standoff");
}

#[test]
fn every_fixture_is_checked_by_one_of_these_tests() {
    let solid = |kind: &str| cases().values().filter(|c| c.kind == kind).count();
    assert_eq!((solid("solid"), solid("refused")), (8, 2));
}

#[test]
fn leaning_sides_and_crowned_chamfers_keep_their_facets() {
    for (name, case) in cases() {
        if case.kind != "refused" {
            continue;
        }
        let doc = convert_document_with_provenance(
            &stl(&name),
            InputFormat::Stl,
            &options(ReconstructionMode::Auto),
        )
        .unwrap();
        let recognition = &doc.report.bodies[0].conversion.rounded_recognition;
        let model = &recognition.as_ref().unwrap().model;
        assert!(model.trimmed_cones.is_empty(), "{name}");
        assert!(model.revolved.mixed.hyperbolic_arcs.is_empty(), "{name}");
        assert!(doc.report.cad.faces > 10 * case.faces.len(), "{name}");
    }
}

#[test]
fn only_auto_rebuilds_these_chamfers() {
    // The other modes keep their documented domain and stable refusals.
    let surfaces = options(ReconstructionMode::Surfaces);
    let a = fabstep_core::analyze_stl(&stl("bolt"), &surfaces).unwrap();
    let error = fabstep_core::recognize_rounded(&a, &surfaces).unwrap_err();
    assert_eq!(error.code, "recognition.surface_unproven");
}

#[test]
fn older_reports_read_without_the_new_lists() {
    let options = options(ReconstructionMode::Auto);
    let a = fabstep_core::analyze_stl(&stl("bolt"), &options).unwrap();
    let model = fabstep_core::recognize_automatic(&a, &options)
        .unwrap()
        .model;
    let mut value = serde_json::to_value(&model).unwrap();
    assert_eq!(value["trimmed_cones"].as_array().unwrap().len(), 1);
    value.as_object_mut().unwrap().remove("trimmed_cones");
    let mixed = value["revolved"]["mixed"].as_object_mut().unwrap();
    assert_eq!(
        mixed
            .remove("hyperbolic_arcs")
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        6
    );
    let old: fabstep_core::RoundedModel = serde_json::from_value(value).unwrap();
    assert!(old.trimmed_cones.is_empty() && old.revolved.mixed.hyperbolic_arcs.is_empty());
    let again = serde_json::to_value(&old).unwrap();
    assert!(again.get("trimmed_cones").is_none());
    assert!(again["revolved"]["mixed"].get("hyperbolic_arcs").is_none());
}

#[test]
fn a_chamfer_is_corrected_and_selected_as_one_cone() {
    let options = options(ReconstructionMode::Auto);
    let a = fabstep_core::analyze_stl(&stl("bolt"), &options).unwrap();
    let r = fabstep_core::recognize_automatic(&a, &options).unwrap();
    let owned: Vec<_> = (0..r.triangle_faces.len())
        .filter(|&t| matches!(r.triangle_faces[t], RoundedFaceRef::TrimmedCone { .. }))
        .collect();
    let selected = [owned[owned.len() / 2]];
    for family in [GuidanceFamily::Cone, GuidanceFamily::Auto] {
        let region = fabstep_core::guided_rounded_region(&r, family, &selected).unwrap();
        assert_eq!(region, owned);
        let requests = [(family, selected.to_vec())];
        let guided = fabstep_core::recognize_automatic_guided(&a, &options, &requests).unwrap();
        assert_eq!(guided.model.trimmed_cones.len(), 1);
    }
    for family in [GuidanceFamily::Cylinder, GuidanceFamily::Plane] {
        let error = fabstep_core::guided_rounded_region(&r, family, &selected).unwrap_err();
        assert_eq!(error.code, "guidance.family_unproven");
    }
}

#[test]
fn sections_cross_the_chamfer_exactly_or_name_what_they_cannot_draw() {
    let doc = convert_document_with_provenance(
        &stl("bolt"),
        InputFormat::Stl,
        &options(ReconstructionMode::Auto),
    )
    .unwrap();
    let section = |origin_mm: [f64; 3], x_axis: [f64; 3], y_axis: [f64; 3], normal: [f64; 3]| {
        doc.step.section_profile(&SectionRequest {
            frame: ProfileFrame {
                origin_mm,
                x_axis,
                y_axis,
                normal,
            },
            solid_ids: vec![0],
        })
    };
    let (x, y, z) = ([1., 0., 0.], [0., 1., 0.], [0., 0., 1.]);
    // Half a millimetre below the top: flat sides joined by arcs of the cone.
    let level = section([0., 0., 16.8], x, y, z).unwrap();
    let segments = &level.bodies[0].loops[0].segments;
    let radius = 6.2 + 0.5 * 3_f64.sqrt();
    let turn: Vec<_> = segments
        .iter()
        .filter_map(|s| match s {
            ProfileSegment::Arc {
                radius_mm,
                sweep_angle_rad,
                ..
            } => {
                assert!((radius_mm - radius).abs() < 1e-5);
                Some(sweep_angle_rad.abs())
            }
            _ => None,
        })
        .collect();
    // One of the six arcs is split where the conical face closes on itself.
    assert_eq!((segments.len(), turn.len()), (13, 7));
    let expected = 12. * (std::f64::consts::FRAC_PI_6 - (6.5 / radius).acos());
    assert!((turn.iter().sum::<f64>() - expected).abs() < 1e-5);
    // Like for any cone, a plane through the apex is refused; elsewhere along
    // the axis the section is a hyperbola, which a profile cannot hold.
    for (offset, code) in [(0., "dxf.section_tangent"), (2., "dxf.unsupported_curve")] {
        let error = section([0., offset, 0.], x, z, [0., -1., 0.]).unwrap_err();
        assert_eq!(error.code, code);
    }
}

#[test]
fn a_nut_and_a_bolt_stay_two_bodies() {
    let (mut bytes, bolt) = (stl("nut"), stl("bolt"));
    let count = |stl: &[u8]| u32::from_le_bytes(stl[80..84].try_into().unwrap());
    let total = count(&bytes) + count(&bolt);
    bytes[80..84].copy_from_slice(&total.to_le_bytes());
    for facet in bolt[84..].chunks_exact(50) {
        let mut facet = facet.to_vec();
        for x in [12, 24, 36] {
            let value = f32::from_le_bytes(facet[x..x + 4].try_into().unwrap()) + 32.;
            facet[x..x + 4].copy_from_slice(&value.to_le_bytes());
        }
        bytes.extend(facet);
    }
    let options = options(ReconstructionMode::Auto);
    let doc = convert_document_with_provenance(&bytes, InputFormat::Stl, &options).unwrap();
    let cad = &doc.report.cad;
    assert_eq!((cad.solids, cad.faces, cad.conical_faces), (2, 25, 6));
    let inspected = doc.step.result_faces().unwrap();
    assert_eq!(inspected.source_correspondence.status, "exact");
}
