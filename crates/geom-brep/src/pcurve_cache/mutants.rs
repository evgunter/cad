//! Check 4 read wrong again, one site at a time: a test build takes the
//! old reading at the site `PCERT_RADIAL_PAIR_MUTANT` names at compile
//! time ([`SITES`]). Two kinds of site:
//! - **sums**: an exact norm read as the sum of its parts (the rows
//!   that refuse each are in `radial_pair_rows`); `fidelity-cone` reads
//!   the cone's two fidelity channels as orthogonal, and
//!   `pole-start-under` under-reads the pole start;
//! - **routing**: `envelope-fit` routes the envelope's refusal as a
//!   miss rather than a bound on one (its row is
//!   `a_refused_envelope_reads_as_a_bound_at_rest`).
//!
//! Each production site keeps a one-line hook that asks its own
//! function here, which answers nothing unless its site is named.
//! `option_env!` because `scripts/gates/no-ambient-env.sh` forbids a
//! runtime read in `crates/*/src`.

use geom::Surface;
use geom_core::{Real, Vec3};

use super::{angle_rate, harmonic_sup, harmonic_sup_scalar, norm_gap};
use crate::pcurve_cache::FidelityLegs;

const NAME: Option<&str> = option_env!("PCERT_RADIAL_PAIR_MUTANT");

/// Every site this crate's hooks name. topo's `chord_join` declares its
/// own one (`topo-v-var`) under the same variable.
pub(super) const SITES: [&str; 64] = [
    "class-circle",
    "described-fit-admitted",
    "beside-placed-as-stated",
    "earned-refuses-a-fit",
    "fit-held-as-stated",
    "split-child-unchecked",
    "seam-fit-unpadded",
    "seam-fit-symmetric-pad",
    "zero-winding",
    "torus-parallel",
    "torus-parallel-constant",
    "torus-meridian",
    "torus-meridian-centre",
    "sphere-meridian",
    "pole-start",
    "pole-start-under",
    "fidelity",
    "fidelity-cone",
    "cone-drift",
    "radial-amplitude",
    "frame",
    "envelope-fit",
    "skip-incidence",
    "radial-fold",
    "segment-form-ends",
    "circle-incidence",
    "lane-envelope-bound",
    "ruling-per-parameter",
    "cone-ruling-gate",
    "ruling-unplaced",
    "meridian-standoff-unread",
    "spline-floor-net",
    "spline-charge-dropped",
    "spline-cut-uncharged",
    "spline-on-cut-short",
    "spline-shown-unread",
    "spline-refine-neighbour-run",
    "sampled-line-incidence",
    "arc-rim-weight-unpaid",
    "arc-rim-span-unpaid",
    "arc-rim-tangent-under",
    "closed-image-sampled",
    "stated-station-computed",
    "stated-station-mirrored",
    "patch-remainder-dropped",
    "focal-floor-single",
    "spiric-floor-major",
    "spiric-copy-divisor-high",
    "closed-sup-half-span",
    "stated-image-sampled",
    "net-bound-sampled",
    "general-image-class-gate",
    "analytic-image-sampled",
    "by-turn-sampled",
    "first-reading-spliced",
    "first-reading-dropped",
    "first-reading-sym-discarded-on-pass",
    "across-once",
    "sphere-meridian-unprojected",
    "distance-raw-norm",
    "ruling-azimuth-unscaled",
    "net-entry-unchecked",
    "pair-enters-one-image",
    "exact-tube-unrefused",
];

fn on(site: &str) -> bool {
    debug_assert!(SITES.contains(&site), "an unlisted mutant site: {site}");
    NAME == Some(site)
}

/// `class_circle`: the radius gap, the orientation defect and the plane's
/// tilt, three slots.
pub(super) fn class_circle<T: Real>(
    (rho, rho_sq): (T, T),
    a_r: Vec3<T>,
    b_r: Vec3<T>,
    turn: Vec3<T>,
    (aa, bb): (T, T),
) -> Option<T> {
    on("class-circle")
        .then(|| norm_gap(rho, rho_sq, a_r) + (b_r - turn).norm() + harmonic_sup_scalar(aa, bb))
}

/// A still class's drift: its radial and axial halves.
pub(super) fn zero_winding<T: Real>(a_r: Vec3<T>, b_r: Vec3<T>, (aa, bb): (T, T)) -> Option<T> {
    on("zero-winding").then(|| harmonic_sup(a_r, b_r) + harmonic_sup_scalar(aa, bb))
}

/// The torus parallel: centre, tube gap, orientation defect and tilt.
pub(super) fn torus_parallel<T: Real>(
    w_r: Vec3<T>,
    tube: T,
    b_r: Vec3<T>,
    turn: Vec3<T>,
    (aa, bb): (T, T),
) -> Option<T> {
    on("torus-parallel")
        .then(|| w_r.norm() + tube + (b_r - turn).norm() + harmonic_sup_scalar(aa, bb))
}

/// The torus parallel's constant and pair read by the triangle
/// inequality, `‖C‖ + σ(A, B)`.
pub(super) fn torus_parallel_constant<T: Real>(c: Vec3<T>, a: Vec3<T>, b: Vec3<T>) -> Option<T> {
    on("torus-parallel-constant").then(|| c.norm() + harmonic_sup(a, b))
}

/// The torus meridian: tube gap, tilt out of the meridian plane and
/// orientation defect.
pub(super) fn torus_meridian<T: Real>(
    (minor, minor_sq): (T, T),
    (n, n_sq): (T, T),
    tilt: Vec3<T>,
    turn_defect: Vec3<T>,
) -> Option<T> {
    on("torus-meridian")
        .then(|| (minor_sq - n_sq).abs() / (minor + n) + tilt.norm() + turn_defect.norm())
}

/// The torus meridian's centre: its radial and axial parts.
pub(super) fn torus_meridian_centre<T: Real>(spine: T, h: T) -> Option<T> {
    on("torus-meridian-centre").then(|| spine + h.abs())
}

/// The sphere meridian: the radius gap and the orientation defect, and
/// at a pole start the drift `3·‖a_r‖` and the orientation's axial and
/// radial parts.
pub(super) fn sphere_meridian<T: Real>(
    pole: bool,
    radius: T,
    (a, b): (Vec3<T>, Vec3<T>),
    (a_r, b_r): (Vec3<T>, Vec3<T>),
    (aa, bb): (T, T),
    sigma: i32,
    jb: Vec3<T>,
) -> Option<T> {
    let gap = || norm_gap(radius, radius.powi(2), a);
    if pole {
        on("pole-start").then(|| {
            gap()
                + a_r.norm() * T::from_f64(3.0)
                + bb.abs()
                + (aa * angle_rate::<T>(sigma) + b_r.norm()).abs()
        })
    } else {
        on("sphere-meridian").then(|| gap() + (jb - b).norm())
    }
}

/// An under-read, not a sum: the pole start's `cos t` difference read
/// as `a·k`, the non-pole meridian's, dropping `a′ − a`. The
/// off-circle sweep (`envelope_lemma_fuzz`) is what refuses it.
pub(super) fn pole_start_under<T: Real>(a: Vec3<T>, k: T) -> Option<Vec3<T>> {
    on("pole-start-under").then(|| a * k)
}

/// The two fidelity channels added.
pub(super) fn fidelity<T: Real>(slots: &[T]) -> Option<T> {
    on("fidelity").then(|| slots.iter().fold(T::zero(), |sum, &term| sum + term))
}

/// The cone's fidelity channels read as orthogonal.
pub(super) fn fidelity_legs<T: Real>(surface: &Surface<T>, legs: FidelityLegs) -> FidelityLegs {
    if matches!(surface, Surface::Cone { .. }) && on("fidelity-cone") {
        FidelityLegs::Orthogonal
    } else {
        legs
    }
}

/// The projected cone's slant drift: its radial and axial components.
pub(super) fn cone_drift<T: Real>(d_sin: T, d_cos: T) -> Option<T> {
    on("cone-drift").then(|| d_sin.abs() + d_cos.abs())
}

/// The cylinder class selector: the radial pair's coefficients added.
pub(super) fn radial_amplitude<T: Real>(a_r: Vec3<T>, b_r: Vec3<T>) -> Option<T> {
    on("radial-amplitude").then(|| a_r.norm() + b_r.norm())
}

/// The sphere's and the torus tube's frame defects: radial and axial
/// added.
pub(super) fn frame<T: Real>(d_radial: T, d_axis: T) -> Option<T> {
    on("frame").then(|| d_radial + d_axis)
}

/// The envelope's refusal routed as a miss, not a bound on one.
pub(super) fn envelope_fit() -> bool {
    on("envelope-fit")
}

/// The variable names a site this crate or topo's `chord_join` hooks.
#[test]
fn the_named_mutant_is_a_site() {
    assert!(
        NAME.is_none_or(|n| SITES.contains(&n) || matches!(n, "topo-gate" | "topo-v-var")),
        "PCERT_RADIAL_PAIR_MUTANT names no site: {NAME:?}"
    );
}

/// `incidence::incident_as`: the incidence test skipped, so a carrier off
/// the chart reaches the general lane and a class reading's "not yet"
/// (its rows are `off_chart_class_rows`).
pub(super) fn skip_incidence() -> bool {
    on("skip-incidence")
}

/// A spline chart's floor read as the nearest control point's distance,
/// with no hull: a sample between control points reads off a patch it
/// lies on (its rows are `spline_incidence_rows`).
pub(super) fn spline_floor_net() -> bool {
    on("spline-floor-net")
}

/// A spline chart's floor read at `f64` with no rounding charge at all:
/// a sample a band past a far or large patch reads off a patch it lies
/// within the band of (its rows are `spline_incidence_rows`).
pub(super) fn spline_charge_dropped() -> bool {
    on("spline-charge-dropped")
}

/// A spline chart's floor charged the read's rounding but not the cut's
/// (its rows are `spline_incidence_rows`).
pub(super) fn spline_cut_uncharged() -> bool {
    on("spline-cut-uncharged")
}

/// A spline chart's walk stopped four cells past its first point read in
/// band, before it reaches a point within the zero band (its row is
/// `spline_incidence_rows`'s on-chart row).
pub(super) fn spline_on_cut_short() -> bool {
    on("spline-on-cut-short")
}

/// `read_shown`'s spline arm, and the point read's, passing every
/// carrier and point unread: a carrier off its wall ends as its image's
/// bound at the certificate doors (its rows are `spline_door_rows`).
pub(super) fn spline_shown_unread() -> bool {
    on("spline-shown-unread")
}

/// `spline_incidence::Held::at`: a knot's held value read from the run
/// after its own (its row is
/// `a_refined_row_is_the_scanned_rows_bit_for_bit`).
pub(super) fn spline_refine_neighbour_run() -> bool {
    on("spline-refine-neighbour-run")
}

/// The cylinder arm's ruling reading folded again: an in-band reading
/// takes the meridian form rather than the general lane (its rows are
/// `cylinder_line_rows`).
pub(super) fn radial_fold() -> bool {
    on("radial-fold")
}

/// A line's ruling reading per unit of its parameter, the span unread
/// (its rows are `ruling_reading_rows`).
pub(super) fn ruling_per_parameter() -> bool {
    on("ruling-per-parameter")
}

/// A line's ruling reading metered over the span's length from its
/// origin, where the span lies unread: on a cylinder from the ruling
/// through the span's start, on a cone the origin's distance plus the
/// rate over the length (its rows are `ruling_reading_rows`).
pub(super) fn ruling_unplaced() -> bool {
    on("ruling-unplaced")
}

/// The cylinder arm's line class read on its lean alone, the origin's
/// radial standoff unread (its row is `ruling_reading_rows`).
pub(super) fn meridian_standoff_unread() -> bool {
    on("meridian-standoff-unread")
}

/// A point's distance from a cylinder or sphere read as its measured
/// norm less the radius (its rows are `radial_reader_rows`).
pub(super) fn distance_raw_norm() -> bool {
    on("distance-raw-norm")
}

/// A cylinder ruling's azimuth read off its radial offset at its
/// length (its rows are `radial_reader_rows`).
pub(super) fn ruling_azimuth_unscaled() -> bool {
    on("ruling-azimuth-unscaled")
}

/// A line's incidence read at the sampled schedule again, its critical
/// points unread (its rows are `ruling_reading_rows`).
pub(super) fn sampled_line_incidence() -> bool {
    on("sampled-line-incidence")
}

/// The cone arm images a line as the ruling at its anchor's azimuth
/// with no ruling reading (its rows are `ruling_reading_rows`).
pub(super) fn cone_ruling_gate() -> bool {
    on("cone-ruling-gate")
}

/// The sphere meridian's azimuth direction read off its radial part as
/// it is, its error across the carrier's plane kept, at the derivation
/// and in the incidence lemma alike (its rows are `closed_image_rows`'
/// pole-start meridians and the far-shown azimuths' sphere).
pub(super) fn sphere_meridian_unprojected() -> bool {
    on("sphere-meridian-unprojected")
}

/// A line's chart form read at the segment's two ends only, dropping
/// the middle Bernstein coefficient: the sup misses a chord that dips
/// toward the axis (its rows are `cylinder_line_rows` and
/// `cone_line_rows`).
pub(super) fn segment_form_ends<T: Real>(f0: T, f1: T, _middle: T) -> Option<T> {
    on("segment-form-ends").then(|| f0.abs().max(f1.abs()))
}

/// A circle's distance from a cylinder, cone or torus dropped from its
/// projected envelope: the envelope misses a circle off the chart (its
/// rows are `circle_lane_rows`).
pub(super) fn circle_incidence<T: Real>(surface: &Surface<T>) -> Option<T> {
    (on("circle-incidence") && !matches!(surface, Surface::Sphere { .. })).then(T::zero)
}

/// The edge certificate's stated chart image metered at its schedule's
/// samples again rather than bounded over the span through its pcurve
/// certificate (its rows are `pcurve_cache::stated_image_rows`).
pub(crate) fn stated_image_sampled() -> bool {
    on("stated-image-sampled")
}

/// A spline net stated on an analytic chart read at its samples alone
/// again, not bounded over the span (its rows are
/// `pcurve_cache::analytic_net_rows`).
pub(super) fn net_bound_sampled() -> bool {
    on("net-bound-sampled")
}

/// The edge certificate's stated chart image on an analytic chart
/// metered at its schedule's samples again, whatever its class (its
/// rows are `pcurve_cache::analytic_image_rows`).
pub(crate) fn analytic_image_sampled() -> bool {
    on("analytic-image-sampled")
}

/// A closed-form image stated on an analytic chart metered at the edge
/// certificate's samples again, not bounded by its residual's
/// coefficients (its rows are `pcurve_cache::closed_image_rows`).
pub(crate) fn closed_image_sampled() -> bool {
    on("closed-image-sampled")
}

/// A stated image's schedule read at stations computed at the scalar,
/// not held (its row is `analytic_image_rows::a_cone_image_at_a_steep_sample_certifies`).
pub(crate) fn stated_station_computed() -> bool {
    on("stated-station-computed")
}

/// A stated image's held schedule run backwards over its outer ends
/// (its row is `analytic_image_rows::a_stated_images_stations_are_the_schedules_at_f64`).
pub(crate) fn stated_station_mirrored() -> bool {
    on("stated-station-mirrored")
}

/// The enclosing patch's controls without their Lagrange remainder (its
/// row is `closed_image_rows::an_enclosing_patch_holds_its_chart`).
pub(super) fn patch_remainder_dropped() -> bool {
    on("patch-remainder-dropped")
}

/// A focal section's multiplier floor read `1 − |β|`, not its square
/// (`closed_image_rows::each_floor_is_its_multipliers_least_value`).
pub(super) fn focal_floor_single() -> bool {
    on("focal-floor-single")
}

/// A spiric wall's multiplier floor read `R`, not `R − r` (the same row).
pub(super) fn spiric_floor_major() -> bool {
    on("spiric-floor-major")
}

/// A spiric copy's `f_i − f_c` divisor read `2·sup f_c`, not
/// `inf f_i + inf f_c` (the same row, and
/// `closed_image_rows::a_spiric_copy_moved_in_band_is_certified_only_within_it`).
pub(super) fn spiric_copy_divisor_high() -> bool {
    on("spiric-copy-divisor-high")
}

/// The rows' frames squared once, not twice
/// (`closed_image_rows::a_frame_drawn_near_its_axis_is_square_to_rounding`).
pub(super) fn across_once() -> bool {
    on("across-once")
}

/// A closed form's coefficient bound read over half its span
/// (`closed_image_rows::a_closed_forms_bound_holds_its_dense_miss`).
pub(super) fn closed_sup_half_span() -> bool {
    on("closed-sup-half-span")
}

/// A lane choice's envelope refusal left as the envelope's own (a bound
/// on a miss, a tolerance offer) rather than the lane's gap (its rows
/// are `circle_lane_rows`).
pub(crate) fn lane_envelope_bound() -> bool {
    on("lane-envelope-bound")
}

/// An arc rim's decided weight margins left out of its envelope: the
/// envelope misses a column whose weight is off `cos(h/2)` inside the
/// band (its rows are `iso_arc_weight_miss` and its search).
pub(super) fn arc_rim_weight_unpaid() -> bool {
    on("arc-rim-weight-unpaid")
}

/// An arc rim's in-band overshoot past its image's arc left out of its
/// envelope: the envelope misses the chord the clamped map leaves (its
/// row is `iso_arc_weight_rows::a_span_past_the_arc_pays_its_overshoot`).
pub(super) fn arc_rim_span_unpaid() -> bool {
    on("arc-rim-span-unpaid")
}

/// An arc rim's weight lever read with `12/27` for `16/27`, under-reading
/// the tangential miss a short sub-arc's weight costs (its row is
/// `iso_arc_weight_rows::a_short_sub_arc_pays_its_tangential_miss`).
pub(super) fn arc_rim_tangent_under() -> bool {
    on("arc-rim-tangent-under")
}

/// The mint's `General` image keyed on its carrier's class rather than
/// its measured miss: `Some(false)` for a carrier that is straight or a
/// spline, which takes the degree-1 image unclimbed and whose refusal
/// keeps its own term, and `Some(true)` for any other (its rows are
/// `general_climb_rows`).
pub(crate) fn general_image_class_gate<T: Real>(carrier: &geom::Curve3<T>) -> Option<bool> {
    on("general-image-class-gate")
        .then(|| carrier.is_curved() && !matches!(carrier, geom::Curve3::Nurbs(_)))
}

/// A part read in the parts its turn needs (`Parts::ByTurn`) bounds
/// `|f|` by its values at its two ends alone, a sampled read: check 4's
/// first reading and limb 2's then under-read a part whose distance from
/// the chart peaks inside it.
pub(super) fn by_turn_sampled(
    parts: super::Parts,
    (a, b): (geom_core::Interval, geom_core::Interval),
) -> Option<f64> {
    use geom_core::Bounds;
    (on("by-turn-sampled") && parts == super::Parts::ByTurn).then(|| a.abs().hi().max(b.abs().hi()))
}

/// Whether check 4 keeps its first reading's recording: `first-reading-spliced`
/// keeps a dropped reading's, and `first-reading-dropped` drops a passing
/// reading's (`projected::run_projected_checks`).
pub(super) fn first_reading_kept(kept: bool) -> Option<bool> {
    if on("first-reading-spliced") && !kept {
        Some(true)
    } else if on("first-reading-dropped") && kept {
        Some(false)
    } else {
        None
    }
}

/// Whether check 4 discards a passing first reading's `Sym` decision logs
/// (`first-reading-sym-discarded-on-pass`) where it keeps them.
pub(super) fn first_reading_sym_discarded_on_pass() -> bool {
    on("first-reading-sym-discarded-on-pass")
}

/// The plane × NURBS incidence lane admits its fitted chart image with
/// the certificate's limbs read as zero, its check not run
/// (`edge_nurbs::plane_nurbs_incidence`; its rows are `edge_nurbs`'s
/// `net_entry_rows`).
pub(crate) fn net_entry_unchecked() -> bool {
    on("net-entry-unchecked")
}

/// The NURBS pair lane enters chart A's fitted image for both charts
/// (`edge_nurbs::nurbs_pair_limbs`; its rows are `edge_nurbs`'s
/// `net_entry_rows`).
pub(crate) fn pair_enters_one_image() -> bool {
    on("pair-enters-one-image")
}

/// The NURBS pair lane returns a tube proved about an exact chart's
/// polyline as its bound, the refusal dropped (`edge_nurbs`'s
/// `tube_about_admitted`; its row is `net_entry_rows`'
/// `a_tube_about_an_exact_charts_polyline_is_refused_by_name`).
pub(crate) fn exact_tube_unrefused() -> bool {
    on("exact-tube-unrefused")
}

/// The fitted lane's door stores the fit it admitted as a stated net
/// (`PcurveCache::admit_fit`), its `General` arm in place of
/// `Fitted` (its rows are `fitted_arm_rows`).
pub(crate) fn fit_held_as_stated() -> bool {
    on("fit-held-as-stated")
}

/// A split child's held fit is checked, and its row stored, over the
/// fit's whole knot domain instead of the child's own sub-span
/// (`PcurveCache::certify_stated_image`; its rows are `fitted_arm_rows`).
pub(crate) fn split_child_unchecked() -> bool {
    on("split-child-unchecked")
}

/// The seam's dihedral reads a point a fit placed at the caller's band,
/// unpadded (`dihedral::classify_seam`; its rows are `fitted_arm_rows`).
pub(crate) fn seam_fit_unpadded() -> bool {
    on("seam-fit-unpadded")
}

/// The seam reads a fit's point at the symmetric pad (`Band::padded`),
/// smooth and transverse alike, where it decides transverse past the
/// escalation plus the allowance and refuses smooth
/// (`dihedral::classify_seam`; its rows are `seam_rows`' fit rows).
pub(crate) fn seam_fit_symmetric_pad() -> bool {
    on("seam-fit-symmetric-pad")
}

/// A fit moved to another sheet is placed there as a stated net, its
/// net moved, where it is read beside its deck element
/// (`LiftedImage::shifted`; its row is `fitted_arm_rows`'
/// `a_fit_moved_a_period_is_read_beside_its_stored_row`; review R1 and
/// R2's mutant (a)).
pub(crate) fn beside_placed_as_stated() -> bool {
    on("beside-placed-as-stated")
}

/// A description stating a fit taken through the description door as a
/// stated image, where the door refuses it (`certify::canonical_of`; its
/// row is topo `pcurves::fitted_arm_rows`'
/// `a_described_fit_is_refused_at_the_description_door`; review R1).
pub(crate) fn described_fit_admitted() -> bool {
    on("described-fit-admitted")
}

/// A row crossed as no image (a fit) refused at the target where its lane
/// would fit its own (`RowImage::earned`; its row is topo
/// `pcurves::fitted_arm_rows`' `a_fit_crossed_is_fitted_again_at_the_target`;
/// review R1).
pub(crate) fn earned_refuses_a_fit() -> bool {
    on("earned-refuses-a-fit")
}
