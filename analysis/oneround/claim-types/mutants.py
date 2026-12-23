#!/usr/bin/env python3
"""Plants each mutant of the claim doors in turn, runs `claim::rows`, and
restores the file. The reviewers' mutants of PR 9004 that still apply
after its fix pass (their names kept), and the fix pass's own (F*).
Usage: mutants.py [name...]  (CARGO_TARGET_DIR must be set)"""
import os
import subprocess
import sys
ROOT = subprocess.run(['git', 'rev-parse', '--show-toplevel'], capture_output=True, text=True).stdout.strip()
F = {'claim': 'crates/geom-brep/src/claim.rs', 'extent': 'crates/geom-brep/src/extent.rs',
     'readings': 'crates/geom/src/cover/readings.rs', 'kstats': 'crates/geom-core/src/k_stats.rs'}
M = {
    # The first round's, re-planted on the current code.
    'R2_floor_as_ceiling': ('claim', "floor: near.abs(),", "floor: range.0.abs().max(range.1.abs()),"),
    'R3_containment_always': ('claim', ".is_some_and(|part| within(range, part))", ".is_some_and(|_| true)"),
    'R4_at_any_point': ('claim', "listed(&self.reach, point).then(|| SomeNonzero {", "(listed(&self.reach, point) || true).then(|| SomeNonzero {"),
    'R5_some_unlisted': ('claim', "if !listed(reach, point) {", "if false && !listed(reach, point) {"),
    'O2_cone_bounds_swapped': ('readings', "(rho_lo * cos - h_most * sin, rho_hi * cos - h_least * sin)", "(rho_lo * cos - h_least * sin, rho_hi * cos - h_most * sin)"),
    'O3a_far_row_is_the_high_end_only': ('kstats', "Margin::of(lo.abs().max(hi.abs()))", "Margin::of(hi)"),
    'O3b_far_row_at_half_the_swing': ('kstats', "Margin::of(lo.abs().max(hi.abs()))", "Margin::of(lo.abs().max(hi.abs()) * T::from_f64(0.5))"),
    'O5_spline_floor_from_above': ('readings', "distance_range(&super::Site::Point(p)).0)", "distance_range(&super::Site::Point(p)).1)"),
    'O7_no_hull_with_known': ('extent', "Some(at) => cover.hull(at),", "Some(_) => cover,"),
    'O10_cone_h_least_no_straddle': ('readings', "let h_least = geom_core::nearest_to_zero(h_lo, h_hi).abs();", "let h_least = h_lo.abs().min(h_hi.abs());"),
    'O12_torus_minor_not_subtracted_hi': ('readings', "                ring.minor_radius(),\n", "                ring.minor_radius() * T::from_f64(1.0001),\n"),
    'O14_some_floor_doubled': ('claim', "floor: value.abs(),", "floor: value.abs() * T::from_f64(2.0),"),
    'O15_span_middle_past_the_span': ('extent', "[t0, geom_core::mid_param(t0, t1), t1]", "[t0, t1 + (t1 - t0), t1]"),
    'F1_within_checks_the_low_end_only': ('claim', "at_least(a, lo) && at_least(hi, b)", "at_least(a, lo)"),
    'F2_some_floor_halved': ('claim', "floor: value.abs(),", "floor: value.abs() * T::from_f64(0.5),"),
    'F3_margin_of_the_far_row': ('claim', "        floor: near.abs(),\n        margin,\n", "        floor: near.abs(),\n        margin: decided.margin,\n"),
    'F4_unsigned_zero_read_as_signed': ('claim', "(Sign::Zero, false) => return Err(SomeRefused::NothingShown(decided.margin)),", "(Sign::Zero, false) => return Err(SomeRefused::Zero(decided.margin)),"),
    'F5_containment_with_a_rounding_band': ('claim', "let read = difference.sign_within(Band::least());", "let read = difference.sign_within(Band::rounding());"),
    # The second round's.
    'D1_allnonzero_holds_another_band': ('claim', "        band,\n        range,\n        side,", "        band: Band::rounding(),\n        range,\n        side,"),
    'D2_at_hands_on_another_band': ('claim', "            band: self.band,\n            side: Some(self.side),", "            band: Band::rounding(),\n            side: Some(self.side),"),
    'D3_over_keeps_the_old_reach': ('claim', "    /// **The claim over `part`**, as [`AllZero::over`].\n    #[must_use]\n    pub fn over(&self, part: &Arc<Reach<T>>) -> Option<Self> {\n        ranged_within(&self.against, self.range, part).then(|| Self {\n            reach: Arc::clone(part),\n            ..self.clone()\n        })", "    /// **The claim over `part`**, as [`AllZero::over`].\n    #[must_use]\n    pub fn over(&self, part: &Arc<Reach<T>>) -> Option<Self> {\n        ranged_within(&self.against, self.range, part).then(|| self.clone())"),
    'D4_containment_strict_at_the_ends': ('claim', "read.is_ok_and(|d| d.sign != Sign::Negative)", "read.is_ok_and(|d| d.sign == Sign::Positive)"),
    'D5_face_region_drops_edge_points': ('extent', ".chain(edges.iter().flat_map(|&(c, span)| points_in_span(c, span)))", ".chain(edges.iter().take(0).flat_map(|&(c, span)| points_in_span(c, span)))"),
    'D7_some_holds_another_band': ('claim', "        against: against.clone(),\n        band,\n        side: signed.then_some(side),", "        against: against.clone(),\n        band: Band::rounding(),\n        side: signed.then_some(side),"),
    'D8_allzero_range_reversed': ('claim', "                band,\n                range,\n                margin: decided.margin,", "                band,\n                range: (range.1, range.0),\n                margin: decided.margin,"),
    'dN5_an_uncertain_comparison_passes': ('claim', "read.is_ok_and(|d| d.sign != Sign::Negative)", "read.map_or(true, |d| d.sign != Sign::Negative)"),
    # This pass's.
    'F6_floor_through_the_middle_and_half_width': ('kstats', "    let near = crate::nearest_to_zero(lo, hi);\n    let Decided { sign, margin } =\n        classify_quoting(far, Margin::of(lo.abs().max(hi.abs())), band, |source| {", "    let (mid, half) = ((lo + hi) * T::from_f64(0.5), (hi - lo) * T::from_f64(0.5));\n    let near = crate::nearest_to_zero(mid - half, mid + half);\n    let Decided { sign, margin } =\n        classify_quoting(far, Margin::of(lo.abs().max(hi.abs())), band, |source| {"),
    'F7_a_non_finite_vertex_placed': ('extent', "        if let Some(bad) = known.iter().find(|k| !finite(k.0)) {", "        if let Some(bad) = known.iter().find(|k| !finite(k.0) && false) {"),
    'F8_against_held_wrong': ('claim', "    let (reach, against) = (Arc::clone(reach), against.clone());", "    let (reach, against) = (Arc::clone(reach), Surface::Plane { frame: geom::Frame::new(geom_core::Point3::origin(), geom_core::Vec3::new(T::zero(), T::zero(), T::one()), geom_core::Vec3::new(T::one(), T::zero(), T::zero())) });"),
}
for n in sys.argv[1:] or list(M):
    k, a, b = M[n]
    path = os.path.join(ROOT, F[k])
    src = open(path).read()
    assert src.count(a) == 1, (n, src.count(a))
    open(path, 'w').write(src.replace(a, b))
    try:
        r = subprocess.run(['cargo', 'nextest', 'run', '-p', 'geom-brep', '--lib', 'claim::rows', '--no-fail-fast'],
                           cwd=ROOT, capture_output=True, text=True, timeout=570)
        out = r.stdout + r.stderr
        fails = sorted({line.split('claim::rows::')[1].strip() for line in out.splitlines()
                        if ' FAIL ' in line and 'claim::rows::' in line})
        broken = 'error[' in out
        print(n, '|', 'BROKEN' if broken else ('RED' if fails else 'SURVIVED'), fails, flush=True)
    finally:
        open(path, 'w').write(src)
