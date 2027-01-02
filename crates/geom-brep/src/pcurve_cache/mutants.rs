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
use geom_core::test_support::RawEnds as _;
use geom_core::{Held, Real, Vec3};

use super::{angle_rate, harmonic_sup, harmonic_sup_scalar, norm_gap};
use crate::pcurve_cache::FidelityLegs;

const NAME: Option<&str> = option_env!("PCERT_RADIAL_PAIR_MUTANT");

/// Every site this crate's hooks name.
pub(super) const SITES: [&str; 68] = [
    "class-circle",
    "beside-placed-as-stated",
    "fit-held-as-stated",
    "seam-fit-unpadded",
    "seam-fit-symmetric-pad",
    "seam-two-fits-as-one",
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
    "spline-one-slab",
    "spline-heights-from-origin",
    "spline-on-cut-short",
    "spline-shown-unread",
    "spline-refine-neighbour-run",
    "sampled-line-incidence",
    "arc-rim-weight-unpaid",
    "arc-rim-span-unpaid",
    "arc-row-knots-unpaid",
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
    "sector-nearest-edge-only",
    "spline-walk-past-a-met-foot",
    "feet-kept-on-a-certificate",
    "feet-dropped-on-a-refusal",
    "node-end-value-first",
    "node-end-unread",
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
pub(super) fn fidelity<T: Real>(slots: &[Held<T>]) -> Option<Held<T>> {
    on("fidelity").then(|| {
        slots
            .iter()
            .fold(Held::read(T::zero()), |sum, &term| sum + term)
    })
}

/// The cone's fidelity channels read as orthogonal.
pub(super) fn fidelity_legs<T: Real>(surface: &Surface<T>, legs: FidelityLegs) -> FidelityLegs {
    if matches!(surface, Surface::Cone(_)) && on("fidelity-cone") {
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

/// The envelope's refusal routed as a miss, not a bound on one.
pub(super) fn envelope_fit() -> bool {
    on("envelope-fit")
}

/// The variable names a site this crate or topo hooks.
#[test]
fn the_named_mutant_is_a_site() {
    assert!(
        NAME.is_none_or(|n| SITES.contains(&n) || n == "topo-gate"),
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

/// A spline chart's cells are walked past a foot that the brackets' middles
/// stand on (its row is
/// `spline_incidence::rows::a_foot_the_middles_stand_on_ends_the_read`).
pub(super) fn spline_walk_past_a_met_foot() -> bool {
    on("spline-walk-past-a-met-foot")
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

/// A wide arc row's knots off its arc's joints inside the band left out of
/// its envelope (its row is `weighted_row_rows`).
pub(super) fn arc_row_knots_unpaid() -> bool {
    on("arc-row-knots-unpaid")
}

/// An arc rim's weight lever read with `12/27` for `16/27`, under-reading
/// the tangential miss a short sub-arc's weight costs (its row is
/// `iso_arc_weight_rows::a_short_sub_arc_pays_its_tangential_miss`).
pub(super) fn arc_rim_tangent_under() -> bool {
    on("arc-rim-tangent-under")
}

/// A minted `General` image's refusal keyed on its carrier's class:
/// `Some(false)` for a carrier that is straight or a spline, whose
/// refusal then keeps its own term where the lane's gap ends it "not
/// yet" (`minted_refusal`), and `Some(true)` for any other. The site
/// is the refusal's relabelling alone: the image is one function of
/// the carrier whatever its class, with no class to key on (its rows
/// are `carrier_image_rows`).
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

/// Whether the feet that placed an image leave, `holds` whether its
/// certificate does (`carrier_image::Proposed::settle`): kept on a
/// certificate, or dropped on a refusal, at the site named (its rows are
/// `image_record_rows`).
pub(crate) fn feet_leave(holds: bool) -> bool {
    if holds {
        !on("feet-kept-on-a-certificate")
    } else {
        on("feet-dropped-on-a-refusal")
    }
}

/// A chain's end at a side of its wall asks `φ` whatever the distance of its
/// node (`ssi::node::end_at_side`; its rows are `ssi::node::member_rows`).
pub(crate) fn node_end_value_first() -> bool {
    on("node-end-value-first")
}

/// No chain's end is read as a node's (`ssi::node::node_end`): limb 3 then
/// reads each as an arc's, and refuses one at a node
/// (`pair_section::spline_implicit::rim_rows`, `ssi::node::member_rows`).
pub(crate) fn node_end_unread() -> bool {
    on("node-end-unread")
}

/// The NURBS pair lane enters chart A's fitted image for both charts
/// (`edge_nurbs::pair_limbs`; its rows are `edge_nurbs`'s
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

/// A seam between two fits' faces charges one of them
/// (`dihedral::classify_seam`; its row is `seam_rows`'
/// `a_seam_between_two_fits_carries_both_allowances`).
pub(crate) fn seam_two_fits_as_one() -> bool {
    on("seam-two-fits-as-one")
}

/// A fit moved to another sheet is placed there as a stated net, its
/// net moved, where it is read beside its deck element
/// (`LiftedImage::shifted`; its row is `fitted_arm_rows`'
/// `a_fit_moved_a_period_is_read_beside_its_stored_row`; review R1 and
/// R2's mutant (a)).
pub(crate) fn beside_placed_as_stated() -> bool {
    on("beside-placed-as-stated")
}

/// A spline end's sector is read on the domain edge nearest its foot
/// alone (`curve_face::spline_face`'s `Pair::sector`; its row is
/// `sector_rows::an_end_at_a_corner_of_the_chart_is_cleared_on_its_rim_edge`).
pub(crate) fn sector_nearest_edge_only() -> bool {
    on("sector-nearest-edge-only")
}

/// A spline chart cell's floor reads the slab about the cell's own plane
/// alone, not the one across its longer diagonal (its row is
/// `spline_incidence::rows::a_sample_on_a_sheared_chart_reads_on_it`).
pub(super) fn spline_one_slab() -> bool {
    on("spline-one-slab")
}

/// A spline chart cell's slab heights are taken from the net's origin, not
/// from the sample (its row is
/// `spline_incidence::rows::a_sample_on_a_sheared_chart_reads_on_it`, at
/// `Interval`).
pub(super) fn spline_heights_from_origin() -> bool {
    on("spline-heights-from-origin")
}
