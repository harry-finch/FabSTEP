export type Options = { auto_tune?: boolean; input_unit: 'mm' | 'inch'; weld_tolerance_mm: number; plane_tolerance_mm: number; reconstruction: 'auto' | 'planar' | 'cylinders' | 'primitives' | 'surfaces' | 'height_patch'; cylinder_fit_tolerance_mm: number; max_deviation_mm: number };
export type ProfileLoop = { kind: 'polygon'; points: number[][] } | { kind: 'circle'; center: number[]; radius_mm: number };
export type Diagnostic = { code: string; severity: 'info' | 'warning'; message: string; count: number };
export type RecognitionReport = { cylinders: number; cones: number; spheres: number; tori: number; revolutions?: number; toroidal_fillets: number; max_radial_residual_mm: number; max_chord_error_mm: number; max_wall_residual_mm: number; max_deviation_bound_mm: number; expected_volume_mm3: number; diagnostics: Diagnostic[] };
export type MixedSegment = { kind: 'line'; vertices: [number, number] } | { kind: 'arc' | 'elliptic_arc'; arc: number; reversed: boolean };
export type MixedLoop = { kind: 'polygon'; vertices: number[] } | { kind: 'circle'; ring: number } | { kind: 'segments'; segments: MixedSegment[] };
export type EllipticArc = { center:number[]; axis:number[]; major_direction:number[]; major_mm:number; minor_mm:number; start_rad:number; sweep_rad:number; vertices:[number,number] };
export type MixedModel = { elliptic_arcs?: EllipticArc[]; vertices: number[][]; rings: { center: number[]; axis: number[]; radius_mm: number }[]; planes: { normal: number[]; loops: MixedLoop[] }[]; cylinders: { rings: [number, number]; inner: boolean }[]; arcs: { center: number[]; axis: number[]; radius_mm: number; sweep_rad: number; vertices: [number, number] }[]; partial_cylinders: { arcs: [number, number]; inner: boolean; elliptic_end?: boolean }[] };
export type RevolvedModel = { mixed: MixedModel; cones: { rings: [number, number]; inner: boolean }[] };
export type TorusSector = {
  center:number[]; axis:number[]; start_direction:number[]; major_radius_mm:number; minor_radius_mm:number;
  height_mm:number; inner_radius_mm:number; sweep_rad:number; arc_uses:[number,boolean][]; inner:boolean;
};
export type DrilledShaft = {
  origin:number[]; shaft_axis:number[]; bore_axis:number[]; height_mm:number; radius_mm:number;
  bore_radius_mm:number; bore_offset_mm:number; bore_height_mm:number;
  cycles:[number[],number[],number[],number[]]; witness_tolerance_mm:number;
  /** Coaxial hole of a tube pierced on one side; absent on a solid shaft. */
  tube?:{ radius_mm:number; rims:[number[],number[]] };
};
export type RoundedModel = { drilled_shaft?: DrilledShaft | null; unequal_pocket?: { origin:number[]; axes:number[][]; outer_min:number[]; outer_max:number[]; pocket_spans:[number,number]; radii:[number,number] } | null; torus_sectors?: TorusSector[]; smooth_revolution?: { origin:number[]; axis:number[]; height_mm:number; radii_mm:[number,number,number,number]; rings:[number,number]; witness_tolerance_mm:number } | null; cross_drill?: { stock_fillet?: {radius_mm:number; y_sign:-1|1; z_sign:-1|1} | null; center:number[]; axes:number[][]; half_lengths:number[]; radii:[number,number]; rims:number[]; branches:number[][]; witness_tolerance_mm:number } | null; linear_blend?: { apex:number[]; axis:number[]; semi_angle_rad:number; arcs:[number,number]; rails:[number,number][] } | null; octants?: { center: number[]; radius_mm: number; directions: number[][]; arc_uses: [number, boolean][]; inner: boolean }[]; revolved: RevolvedModel; partial_cones?: { arcs: [number, number]; inner: boolean }[]; trimmed_cones?: { apex:number[]; ring:number; arcs:number[]; inner:boolean }[]; spheres: { rings: [number, number] | null; center: number[]; radius_mm: number; inner: boolean }[]; tori: { rings: [number, number] | null; axis?: number[]; center: number[]; major_radius_mm: number; minor_radius_mm: number; meridian_rad: [number, number]; inner: boolean }[] };
export type RoundedBoxFace = { kind:'plane'; axis:number; positive:boolean } | { kind:'cylinder'; axis:number; positive:[boolean, boolean] } | { kind:'sphere'; positive:[boolean, boolean, boolean] };
export type RoundedBoxRecognition = { model:{ vertices:number[][]; center:number[]; axes:number[][]; core_half_extents:number[]; radius_mm:number }; report:RecognitionReport; triangle_faces:RoundedBoxFace[] };
export type Fidelity = { source_to_result_mm: number; result_to_source_mm: number; source_samples: number; result_samples: number; tessellation_deflection_mm: number };
export type Mesh = { vertices: number[][]; triangles: number[][] };
export type Source = { format: 'stl' | '3mf'; unit: string; unit_origin: 'selected' | 'declared' | 'default' };
export type BodyProvenance = { generated_name?: boolean; model_path?: string | null; object_id?: number | null; build_item?: number | null; instance_path?: unknown; component_index?: number };
export type DocumentPreview = { request_id: number; source: Source; bodies: { id: string; name: string; provenance?: BodyProvenance; mesh: Mesh }[]; diagnostics: Diagnostic[] };
export type HeightPatchRecognition = { model: { origin: number[]; size: number[]; heights: number[][] }; triangle_faces: number[]; report: RecognitionReport };
type AnalysisReport = { input_triangles: number; vertices: number; planar_faces: number; welded_vertices: number; volume_mm3: number; bounds_mm: number[][]; diagnostics: Diagnostic[] };
type CadReport = { solids: number; faces: number; planar_faces: number; cylindrical_faces: number; conical_faces: number; spherical_faces: number; toroidal_faces: number; revolution_faces?: number; volume_mm3: number; bounds_mm: number[][]; kernel: string };
export type AutoAdjustment = { requested_plane_tolerance_mm:number; requested_cylinder_fit_tolerance_mm:number; plane_tolerance_mm:number; cylinder_fit_tolerance_mm:number; source_aligned?:boolean };
type BodyOverview = { auto_adjustment?: AutoAdjustment | null; id: string; name: string; provenance: BodyProvenance; cad: CadReport; fidelity?: Fidelity | null };
export type BodyResult = BodyOverview & { analysis: { mesh: Mesh; model: { vertices: number[][]; faces: { loops: number[][]; normal: number[] }[] }; report: AnalysisReport }; recognition: { extrusion: { origin: number[]; axis: number[]; x_axis: number[]; height_mm: number; outer: ProfileLoop; holes: ProfileLoop[] }; report: RecognitionReport } | null; oblique_lip_recognition?: {triangle_faces:number[]; report:RecognitionReport} | null; oblique_band_recognition?: {model:{family:"cone" | "sphere"}; triangle_faces:number[]; report:RecognitionReport} | null; cubic_prism_recognition?: { model:{ bore:number[] | null }; triangle_faces:number[]; report:RecognitionReport } | null; height_patch_recognition?: HeightPatchRecognition | null; rounded_box_recognition?: RoundedBoxRecognition | null; rounded_recognition: { model: RoundedModel; report: RecognitionReport; triangle_faces: { kind: 'plane' | 'cylinder' | 'partial_cylinder' | 'partial_cone' | 'trimmed_cone' | 'cone' | 'sphere' | 'spherical_octant' | 'linear_blend' | 'cross_drill' | 'shaft_wall' | 'smooth_revolution' | 'torus_sector' | 'torus'; index: number }[] } | null; revolved_recognition: { model: RevolvedModel; report: RecognitionReport; triangle_faces: { kind: 'plane' | 'cylinder' | 'cone'; index: number }[] } | null; mixed_recognition?: { model: MixedModel; report: RecognitionReport; triangle_faces: { kind: 'plane' | 'cylinder' | 'partial_cylinder'; index: number }[] } | null };

export type GuidanceHistory = { undo:boolean; redo:boolean };
export type GuidedFamily = 'sphere'|'auto'|'plane'|'cylinder'|'cone'|'torus';
export type GuidedReport = { hint_id:number; family:GuidedFamily; selected_face_ids:number[]; preview_body_id:string; analysis_body_id:string; selected_source_triangle_ids:number[]; reconstructed_source_triangle_ids:number[] };
type ResultOverview = { guidance_hints: GuidedReport[]; settings: Omit<Options, 'input_unit'>; request_id: number; source: Source; cad: CadReport; diagnostics: Diagnostic[] };
export type Result = ResultOverview & { report_version?: 1; guidance_history?: GuidanceHistory; guidance?: GuidedReport | null; bodies: BodyResult[] };

/** The supervised large-STL worker transports measurements and diagnostics only. */
type RecognitionSummary = { report: RecognitionReport };
type RecognitionWithPlanes = RecognitionSummary & { planar_faces: number };
type DenseBodyResult = BodyOverview & {
  settings: ResultOverview['settings'];
  analysis: { report: AnalysisReport };
  recognition: RecognitionSummary | null;
  mixed_recognition: RecognitionWithPlanes | null;
  revolved_recognition: RecognitionWithPlanes | null;
  rounded_recognition: RecognitionWithPlanes | null;
  rounded_box_recognition: RecognitionSummary | null;
  height_patch_recognition: RecognitionSummary | null;
};
export type DenseResult = ResultOverview & { report_version: 2; guidance_hints: []; bodies: DenseBodyResult[] };
export type ConversionResult = Result | DenseResult;
export type ConversionBody = BodyResult | DenseBodyResult;

/** Provenance topologique exacte ; chaque voisin est un indice du maillage source placé. */
export type SelectionTopology = { request_id:number; source_id:number; components:{ preview_body_id:string; analysis_body_id:string; analysis_to_source_triangles:number[]; source_triangle_neighbors:number[][] }[] };

/** Identités natives valables uniquement pour cette révision du STEP réimporté. */
export type StepFamily = 'plane'|'cylinder'|'cone'|'sphere'|'torus'|'revolution'|'extrusion'|'height_patch'|'other';
export type StepSourceCorrespondence = { status:'exact'; faces:{ face_id:number; preview_body_id:string; analysis_body_id:string; source_triangle_ids:number[] }[] } | { status:'unavailable'; reason:string };
export type ResultFaces = { request_id:number; source_id:number; mesh:Mesh; faces:{ id:number; solid_id:number; family:StepFamily; triangle_start:number; triangle_count:number; adjacent_face_ids:number[] }[]; deflection_mm:number; source_correspondence:StepSourceCorrespondence };

/** Contours natifs d’une seule face plane, dans un repère orthonormé en millimètres. */
export type FaceProfileSegment = { kind:'line'; start_mm:[number,number]; end_mm:[number,number] } | { kind:'arc'; center_mm:[number,number]; radius_mm:number; start_angle_rad:number; sweep_angle_rad:number } | { kind:'circle'; center_mm:[number,number]; radius_mm:number } | {kind:'ellipse';center_mm:[number,number];major_axis_mm:[number,number];ratio:number;start_param_rad:number;sweep_param_rad:number};
export type ProfileFrame = { origin_mm:[number,number,number]; x_axis:[number,number,number]; y_axis:[number,number,number]; normal:[number,number,number] };
export type NativeProfileLoop = { is_outer:boolean; segments:FaceProfileSegment[] };
export type PlanarFaceProfile = { face_id:number; solid_id:number; frame:ProfileFrame; loops:NativeProfileLoop[] };
export type FaceProfileResponse = { request_id:number; source_id:number; selection_id:number; profile:PlanarFaceProfile };
export type SectionInput = { basis:'xy'|'xz'|'yz'|'face'|'custom'; face_id:number|null; offset_mm:number; solid_ids:number[]; custom_frame?:ProfileFrame|null;target?:'step'|'source';preparation_id?:number|null };
export type SectionProfile = { frame:ProfileFrame; bodies:{ solid_id:number; loops:(NativeProfileLoop & {component_id:number})[] }[] };
export type SectionContextResponse = { request_id:number; source_id:number; section_id:number; frame:ProfileFrame|null;target:'step'|'source';preparation_id:number|null };
export type SectionResponse = { request_id:number; source_id:number; section_id:number; profile:SectionProfile;target:'step'|'source';preparation_id:number|null };
export type SourceSectionMetadata={source:Source;settings:Omit<Options,'input_unit'>;bounds_mm:number[][];bodies:{solid_id:number;analysis_body_id:string;name:string;provenance:BodyProvenance;bounds_mm:number[][];triangles:number;input_triangles:number;welded_vertices:number;volume_mm3:number;diagnostics:Diagnostic[]}[];diagnostics:Diagnostic[]};
export type SourceSectionPreparationResponse={request_id:number;source_id:number;preparation_id:number;metadata:SourceSectionMetadata|null};
