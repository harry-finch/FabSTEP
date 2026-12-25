import type { ConversionBody, Diagnostic, RecognitionReport } from './types.ts';

// These known remarks explain the explicitly chosen reconstruction and settings.
// Geometry changes and unknown codes remain visible, regardless of severity.
const technicalRemarks = new Set([
  'precision.custom_tolerances',
  'recognition.circular_intent_assumed',
  'recognition.conic_intent_assumed',
  'recognition.rounded_intent_assumed',
  'recognition.double_oblique_pocket_fitted',
  'recognition.oblique_pocket_fitted',
  'recognition.adjacent_pocket_fitted',
  'recognition.trimmed_tori_fitted',
  'recognition.trimmed_cones_fitted',
  'recognition.u_pocket_fitted',
  'recognition.closed_pocket_fitted',
  'recognition.unequal_pocket_fitted',
  'recognition.rounded_box_intent_assumed',
  'recognition.height_patch_fitted',
  'recognition.oblique_band_fitted',
  'recognition.rolling_bore_fitted',
  'recognition.oblique_lip_fitted',
  'recognition.cubic_extrusion_assumed',
  'recognition.unequal_corner_fitted',
]);
const routineInfo = new Set([
  'auto.faceted_base',
  'auto.planar_regions_split',
  'auto.regions_faceted',
  'guidance.auto_applied',
  'guidance.torus_applied',
  'guidance.sphere_applied',
  'validation.native_required',
  'recognition.rounded_box_coverage',
  'recognition.rounded_coverage',
  'recognition.revolved_coverage',
  'recognition.mixed_coverage',
  'recognition.bound_scope',
  'document.separate_bodies',
  'document.product_names_adapted',
  'guidance.cylinder_applied',
  'guidance.cone_applied',
  'guidance.plane_applied',
  'guidance.plane_verified',
  'guidance.complete_cylinder_verified',
  'guidance.complete_cone_verified',
]);

export function visibleDiagnostic(diagnostic: Diagnostic): boolean {
  if (diagnostic.severity !== 'info' && diagnostic.severity !== 'warning') return true;
  return !technicalRemarks.has(diagnostic.code)
    && !(diagnostic.severity === 'info' && routineInfo.has(diagnostic.code));
}


/** Counts are only available for the native STL limit diagnostic with a full count. */
export function triangleLimitCounts(code:unknown, message:unknown):{count:number;limit:number}|null {
  if (code !== 'input.too_many_triangles' || typeof message !== 'string') return null;
  const match = /^STL : ([0-9]+) triangles ; limite : ([0-9]+)\.$/.exec(message);
  if (!match) return null;
  const count = Number(match[1]), limit = Number(match[2]);
  return Number.isSafeInteger(count) && Number.isSafeInteger(limit) && limit > 0 && count > limit
    ? {count,limit} : null;
}


/** Full bodies and the worker's compact summaries expose the same certified measurements. */
export function recognitionReport(body: ConversionBody | null): RecognitionReport | null {
  if (!body) return null;
  return body.recognition?.report ?? body.mixed_recognition?.report ?? body.revolved_recognition?.report
    ?? body.rounded_recognition?.report ?? body.rounded_box_recognition?.report
    ?? ('cubic_prism_recognition' in body ? body.cubic_prism_recognition?.report : null)
    ?? ('oblique_lip_recognition' in body ? body.oblique_lip_recognition?.report : null)
    ?? ('oblique_band_recognition' in body ? body.oblique_band_recognition?.report : null)
    ?? null;
}
