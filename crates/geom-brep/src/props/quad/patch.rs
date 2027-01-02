//! **The NURBS-patch lane** over a whole UV rectangle
//! ([`nurbs_patch_face_rounds`]): the polynomial patch's exact per-span
//! Newton–Cotes rule ([`patch_flux_exact`]) with the composite rounds
//! behind it. A rational patch routes to [`super::rational`].

use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, cross, dot};
use geom_core::spline::KnotVector;
use geom_core::{Band, Decide};

use super::area::{
    AREA_CELLS_PER_SPAN, AreaCell, PERIMETER_CHORDS_PER_SPAN, area_midpoint_taylor,
    boundary_chord_perimeter_lo, cut_window, debug_assert_area_gauge,
};
use super::cells::{
    advance_block, cell_count, cell_midpoint, knot_aligned_cuts, remainder_cell_u,
    remainder_cell_v, round_cuts, span_cell_cuts,
};
use super::net::{
    Collapse, GridSlice, PatchGrid, PatchNet, PatchRect, clipped_spans, grid_slice, grid_slice_at,
    newton_cotes_weights, norm, norm_hi, normal_partials, range_spans, widen,
};
use super::rational::rational_patch;
use super::run::{
    Accept, CellLane, CellRead, CellRounds, CellsRun, FaceCutBounds, LaneEnd, LaneRun, LaneStop,
    RoundWindow, count_cell_rounds, drive_rounds, face_extent,
};
use crate::props::PropsError;
use crate::props::bracket::pt;

/// Weight of one cell of the integral patch lane's composite.
// work-bound: unspendable — no loop: what a cell is charged
const W_INTEGRAL_COMPOSITE: usize = 32;

/// **The exact per-span lane** (the primary flux path): on each
/// knot-span rectangle the integrand `f = S·(S_u×S_v)` is one
/// polynomial of degree ≤ 3p−1 per direction, so the tensor closed
/// Newton–Cotes rule of order `3p` integrates it EXACTLY — the whole
/// enclosure width is the nodes' and weights' outward rounding. `None`
/// when the rule order leaves the supported window (degree > 4 per
/// direction), in which case the caller runs the composite rounds.
pub(super) fn patch_flux_exact(
    s: &PatchGrid,
    su: Option<&PatchGrid>,
    sv: Option<&PatchGrid>,
    kv_u: &KnotVector,
    kv_v: &KnotVector,
    rect: (f64, f64, f64, f64),
) -> Option<Interval> {
    let (u0, u1, v0, v1) = rect;
    let (mu, mv) = (3 * kv_u.degree(), 3 * kv_v.degree());
    let (wu, wv) = (newton_cotes_weights(mu)?, newton_cotes_weights(mv)?);
    let grids = [Some(s), su, sv];
    let mut flux = Interval::zero();
    for &(au, bu, mid_u) in &clipped_spans(kv_u, u0, u1) {
        let su_scale = pt(bu) - pt(au);
        // Node enclosures for this span, u direction.
        #[allow(clippy::cast_precision_loss)]
        let nodes_u: Vec<Interval> = (0..=mu)
            .map(|j| pt(au) + su_scale * (pt(j as f64) / pt(mu as f64)))
            .collect();
        // One u collapse per node column, read by every v span.
        let columns: Vec<[Option<GridSlice<'_>>; 3]> = nodes_u
            .iter()
            .map(|t| grids.map(|g| grid_slice(g, Collapse::AtSpan { mid: mid_u, t })))
            .collect();
        for &(av, bv, mid_v) in &clipped_spans(kv_v, v0, v1) {
            let sv_scale = pt(bv) - pt(av);
            #[allow(clippy::cast_precision_loss)]
            let nodes_v: Vec<Interval> = (0..=mv)
                .map(|j| pt(av) + sv_scale * (pt(j as f64) / pt(mv as f64)))
                .collect();
            let scale = su_scale * sv_scale;
            let mut acc = Interval::zero();
            for (column, wu_i) in columns.iter().zip(&wu) {
                let mut row = Interval::zero();
                for (nv_j, wv_j) in nodes_v.iter().zip(&wv) {
                    let cv = Collapse::AtSpan {
                        mid: mid_v,
                        t: nv_j,
                    };
                    let [p, pu, pv] =
                        core::array::from_fn(|k| grid_slice_at(column[k].as_ref(), cv));
                    let fm = dot(&p, &cross(&pu, &pv));
                    row = row + *wv_j * fm;
                }
                acc = acc + *wu_i * row;
            }
            flux = flux + scale * acc;
        }
    }
    Some(flux)
}

/// The work of the composite arm's round `round` on `rect`: its cells
/// ([`round_cuts`]) at [`W_INTEGRAL_COMPOSITE`] each.
pub(super) fn composite_round_cost(
    rect: PatchRect,
    knots: (&[f64], &[f64]),
    round: usize,
) -> usize {
    W_INTEGRAL_COMPOSITE * cell_count(&round_cuts(rect, knots, round))
}

/// [`nurbs_patch_face_rounds`] over the whole schedule, within
/// [`KERNEL_QUESTION_WORK`](super::run::KERNEL_QUESTION_WORK): the lane rows' spelling of one of the
/// kernel's own questions on one face. No production walk reads a face
/// whole; `topo`'s walk reads its cells ([`nurbs_patch_face_cells`]).
///
/// # Errors
///
/// As [`nurbs_patch_face_rounds`].
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn nurbs_patch_face<T: Decide>(
    net: &PatchNet<'_>,
    rect: (f64, f64, f64, f64),
    perimeter: f64,
    boundary_defect: f64,
    band: Band,
    accept: &mut Accept<'_>,
) -> Result<LaneRun, PropsError> {
    nurbs_patch_face_rounds::<T>(
        net,
        rect,
        perimeter,
        boundary_defect,
        band,
        RoundWindow::schedule(super::run::KERNEL_QUESTION_WORK),
        accept,
    )
}

/// **Certified NURBS-patch contributions** (M6-3 Leg C): the
/// chart-normal volume flux `∫∫ S·(S_u×S_v) du dv` and the patch area
/// `∫∫ |S_u×S_v| du dv` of a patch over the exact UV
/// rectangle `rect = (u0, u1, v0, v1)` — the loft/sweep wall case,
/// where the face's stored iso-line pcurves pin the trim region to a
/// rectangle exactly.
///
/// The flux rides the 2-D midpoint composite with hull-bounded
/// second-derivative remainders per axis (module docs' rule, iterated:
/// `∫∫_cell f ∈ A·f(m) + hull(f_uu)·h_u³h_v/24 + hull(f_vv)·h_u h_v³/24`,
/// no cross term — the two 1-D remainders compose), with
///
/// ```text
/// f_uu = S_u·(S_uu×S_v) + S·(S_uuu×S_v) + 2·S·(S_uu×S_uv) + S·(S_u×S_uuv)
/// f_vv = S_v·(S_u×S_vv) + S·(S_uvv×S_v) + 2·S·(S_uv×S_vv) + S·(S_u×S_vvv)
/// ```
///
/// (the `S_u·(S_u×S_uv)`-shaped triples vanish identically). Cells
/// are cut ON the interior knots ([`knot_aligned_cuts`]), so each one
/// lies inside a single smooth piece and the Taylor remainder is the
/// whole error there. The area rides the
/// shared [`area_midpoint_taylor`] rule (midpoint + Lipschitz pad on
/// the same knot-aligned cells) — sound at every
/// resolution and O(h), because the +V gate meters `V/A` and needs an
/// honest denominator. A patch whose weights are not one constant
/// ([`constant_weight`](geom_core::spline::constant_weight)) routes to the rational arm ([`rational_patch`], M8-3), which certifies the same
/// two numbers through the quotient statement.
///
/// Honesty pads (both directions accounted): `boundary_defect` is the
/// caller's bound on the metric area between the true trim boundary and
/// the rectangle, `Σ (metric edge length)·(pcurve envelope)` along the
/// images and, at each joint, the stretch of the rectangle's side between
/// an image's end and the joint's point (`topo`'s rectangle certificate
/// states both); it widens the area directly and the flux through the
/// patch's position magnitude bound. A minted (exact-in-family) iso
/// pcurve's envelope is its map's own: zero where the map is the
/// carrier's parameter exactly, its rounding metred by the chart's
/// stretch otherwise.
///
/// The flux is signed by the CHART normal `S_u×S_v`; the caller owns
/// the loop-winding sign (S10: winding-derived end to end).
///
/// Over a [`RoundWindow`]: entered and left where the window says.
///
/// The exact per-span arm has no rounds at all: it answers once, at
/// its floor ([`LaneStop::Floor`]), and a window can neither start
/// after it nor ask it for a tighter enclosure.
///
/// `pub` for the same reason [`rotational_cut_face_rounds`](super::rotational::rotational_cut_face_rounds) is: its
/// consumer is `topo`'s `props::quad_lane`, across the crate
/// boundary.
///
/// # Errors
///
/// [`PropsError`] — `accept`'s own refusal, an escalated funnel
/// decision, a degenerate face, or the rational lane's own refusals.
pub fn nurbs_patch_face_rounds<T: Decide>(
    net: &PatchNet<'_>,
    rect: (f64, f64, f64, f64),
    perimeter: f64,
    boundary_defect: f64,
    band: Band,
    window: RoundWindow,
    accept: &mut Accept<'_>,
) -> Result<LaneRun, PropsError> {
    nurbs_patch::<T, _>(
        net,
        rect,
        perimeter,
        boundary_defect,
        band,
        |lane| match lane {
            PatchLane::Cells(lane) => drive_rounds(lane, window, accept),
            PatchLane::Exact { bounds, gate } => exact_face_rounds(bounds, gate, accept),
        },
    )
}

/// **A face whose one enclosure is all its lane has**, as a lane's
/// answer: the rule left no remainder for a round to remove, so its one
/// pass is at its floor. `gate` is asked where the caller accepts it.
fn exact_face_rounds(
    bounds: FaceCutBounds,
    gate: impl FnOnce() -> Result<(), PropsError>,
    accept: &mut Accept<'_>,
) -> Result<LaneRun, PropsError> {
    let accepted = accept(&bounds, LaneStop::Floor)?;
    if accepted {
        gate()?;
    }
    Ok(LaneRun {
        bounds,
        round: 0,
        rounds: 0,
        end: if accepted {
            LaneEnd::Accepted(LaneStop::Floor)
        } else {
            LaneEnd::Floor
        },
        spent: 0,
        first_cost: 0,
        next_cost: 0,
        removable: 0.0,
        held: None,
    })
}

/// The same answer as one cell at its floor.
fn exact_face_cells(bounds: FaceCutBounds, perimeter: f64) -> CellsRun {
    CellsRun {
        cells: vec![Some(CellRead {
            round: 0,
            flux: bounds.flux,
            removable: 0.0,
            spent: 0,
            next_cost: 0,
        })],
        rest: Interval::zero(),
        area: Some(bounds.area),
        perimeter,
    }
}

/// A rectangle of a chart, as `(u0, u1, v0, v1)`.
type ChartRectangle = (f64, f64, f64, f64);

/// **A rectangle of a screw's wall, measured from its flat section**
/// ([`crate::ScrewNet::measure`]): the numbers that
/// [`nurbs_patch_face_rounds`] would read off the net, under the same pads
/// for the boundary, at a cost that the turns do not set.
#[derive(Clone, Copy, Debug)]
pub struct ScrewPatch {
    bounds: FaceCutBounds,
    perimeter: f64,
}

impl ScrewPatch {
    /// The rectangle `(u0, u1, v0, v1)` of `net`'s chart, with its
    /// boundary's length and the area between it and the true trim, about
    /// `centre`. `None` where [`crate::ScrewNet::measure`]
    /// answers none.
    #[must_use]
    pub fn new(
        net: &crate::ScrewNet,
        (u0, u1, v0, v1): (f64, f64, f64, f64),
        perimeter: f64,
        boundary_defect: f64,
        centre: Option<geom_core::Point3<Interval>>,
    ) -> Option<Self> {
        let whole = [(true, (u0, u1, v0, v1))];
        Self::of_parts(net, &whole, perimeter, boundary_defect, centre)
    }

    /// [`Self::new`] for a region that is the sum of `parts`, each a
    /// rectangle taken (`true`) or given back.
    #[must_use]
    pub fn of_parts(
        net: &crate::ScrewNet,
        parts: &[(bool, ChartRectangle)],
        perimeter: f64,
        boundary_defect: f64,
        centre: Option<geom_core::Point3<Interval>>,
    ) -> Option<Self> {
        let (mut flux, mut area) = (Interval::zero(), Interval::zero());
        let mut reach = 0.0_f64;
        for &(taken, (u0, u1, v0, v1)) in parts {
            let read = net.measure((u0, u1), (v0, v1), centre)?;
            let signed = |x: Interval| if taken { x } else { -x };
            flux = flux + signed(read.flux);
            area = area + signed(read.area);
            reach = reach.max(read.reach);
        }
        Some(Self {
            bounds: FaceCutBounds {
                flux: widen(flux, boundary_defect * reach),
                area: widen(area, boundary_defect),
            },
            perimeter,
        })
    }

    /// The face as a lane answers it.
    ///
    /// # Errors
    ///
    /// [`PropsError`]: `accept`'s own refusal, or a degenerate face.
    pub fn rounds<T: Decide>(
        &self,
        band: Band,
        accept: &mut Accept<'_>,
    ) -> Result<LaneRun, PropsError> {
        exact_face_rounds(
            self.bounds,
            || face_extent::<T>(self.bounds.area, self.perimeter, band),
            accept,
        )
    }

    /// The face as one cell at its floor.
    #[must_use]
    pub fn cells(&self) -> CellsRun {
        exact_face_cells(self.bounds, self.perimeter)
    }
}

/// [`nurbs_patch_face_rounds`]'s knot-span cells, each at the round
/// `rounds` asks of it ([`CellsRun`]): a walk that spends one budget
/// over many faces refines the cells whose next round buys the most,
/// whichever face they lie on. The exact per-span arm has no rounds: it
/// answers as one cell at its floor. A face's first reading carries its
/// area ([`CellRounds::read_the_area`]); its extent gate is the caller's to ask
/// ([`super::run::cell_face_extent`]), where a resolution is met.
///
/// # Errors
///
/// As [`nurbs_patch_face_rounds`].
pub fn nurbs_patch_face_cells<T: Decide>(
    net: &PatchNet<'_>,
    rect: (f64, f64, f64, f64),
    perimeter: f64,
    boundary_defect: f64,
    band: Band,
    rounds: CellRounds<'_>,
) -> Result<CellsRun, PropsError> {
    nurbs_patch::<T, _>(
        net,
        rect,
        perimeter,
        boundary_defect,
        band,
        |lane| match lane {
            PatchLane::Cells(lane) => {
                let read = (lane.read)(rounds)?;
                count_cell_rounds(read.cells.iter().flatten().count());
                Ok(read)
            }
            PatchLane::Exact { bounds, .. } => Ok(exact_face_cells(bounds, perimeter)),
        },
    )
}

/// **A rectangle patch once set up**: its composite cells, or the exact
/// per-span rule's one answer and the gate it passes on acceptance.
enum PatchLane<'l> {
    Cells(&'l CellLane<'l>),
    Exact {
        bounds: FaceCutBounds,
        gate: &'l dyn Fn() -> Result<(), PropsError>,
    },
}

/// [`nurbs_patch_face_rounds`]' setup, then `drive` over the lane it
/// sets up: the rational lane's for a rational net.
#[allow(clippy::too_many_lines)] // one engine, kept whole like the cylinder lane
fn nurbs_patch<T: Decide, R>(
    net: &PatchNet<'_>,
    rect: (f64, f64, f64, f64),
    perimeter: f64,
    boundary_defect: f64,
    band: Band,
    drive: impl FnOnce(PatchLane<'_>) -> Result<R, PropsError>,
) -> Result<R, PropsError> {
    let rect = PatchRect::new(rect)?;
    let (u0, u1, v0, v1) = rect.corners();
    // M8-3: the rational patch is the SAME integrand over a polynomial
    // cube (`f = N/w³`), so it takes its own lane rather than refusing.
    if net.is_rational() {
        return rational_patch::<T, _>(net, rect, perimeter, boundary_defect, band, |lane| {
            drive(PatchLane::Cells(lane))
        });
    }
    // The derivative grids, built once (mixed partials commute on
    // spline nets exactly).
    let (kv_u, kv_v) = (net.knots_u(), net.knots_v());
    let s = PatchGrid::base(&net.positions());
    let su = s.deriv_u();
    let sv = s.deriv_v();
    let suu = su.as_ref().and_then(PatchGrid::deriv_u);
    let suv = su.as_ref().and_then(PatchGrid::deriv_v);
    let svv = sv.as_ref().and_then(PatchGrid::deriv_v);
    let suuu = suu.as_ref().and_then(PatchGrid::deriv_u);
    let suuv = suu.as_ref().and_then(PatchGrid::deriv_v);
    let suvv = suv.as_ref().and_then(PatchGrid::deriv_v);
    let svvv = svv.as_ref().and_then(PatchGrid::deriv_v);
    let (knots_u, knots_v) = (kv_u.knots(), kv_v.knots());
    // Position magnitude bound over the rectangle (the flux pad's
    // lever): a 1-norm over-bound of the 2-norm suffices — only an
    // upper bound is consumed.
    let s_hull = s.vec(Collapse::Over(rect.u), Collapse::Over(rect.v));
    let p_bound = s_hull[0].mag() + s_hull[1].mag() + s_hull[2].mag();

    // The knot span rectangles. A hull read off a net is span-granular
    // ([`PatchGrid::channel`]): over a cell it is the hull over the span
    // rectangle holding it, so each is read once a rectangle.
    let ends_u = knot_aligned_cuts(u0, u1, 1, knots_u);
    let ends_v = knot_aligned_cuts(v0, v1, 1, knots_v);
    let nsv = ends_v.len() - 1;
    // The second-derivative hulls, which bound the remainder
    // `hull(f_uu)·h³/24` of every cell in the rectangle, so a cell reads
    // three thin evals rather than ten grid hulls. The cells are cut on the
    // interior knots, so each one lies inside a single smooth piece and the
    // Taylor remainder is the whole error there.
    // The ten grids the remainder hulls read, sliced once per u span.
    let hull_grids = [
        Some(&s),
        su.as_ref(),
        sv.as_ref(),
        suu.as_ref(),
        suv.as_ref(),
        svv.as_ref(),
        suuu.as_ref(),
        suuv.as_ref(),
        suvv.as_ref(),
        svvv.as_ref(),
    ];
    let blocks = || -> Vec<(Interval, Interval)> {
        let mut out = Vec::with_capacity((ends_u.len() - 1) * nsv);
        for bu in 0..ends_u.len() - 1 {
            let ou = Collapse::Over(cut_window(ends_u[bu], ends_u[bu + 1]));
            let sl = hull_grids.map(|g| grid_slice(g, ou));
            for bv in 0..nsv {
                let ov = Collapse::Over(cut_window(ends_v[bv], ends_v[bv + 1]));
                let [
                    g_s,
                    g_su,
                    g_sv,
                    g_suu,
                    g_suv,
                    g_svv,
                    g_suuu,
                    g_suuv,
                    g_suvv,
                    g_svvv,
                ] = core::array::from_fn(|k| grid_slice_at(sl[k].as_ref(), ov));
                let f_uu = dot(&g_su, &cross(&g_suu, &g_sv))
                    + dot(&g_s, &cross(&g_suuu, &g_sv))
                    + pt(2.0) * dot(&g_s, &cross(&g_suu, &g_suv))
                    + dot(&g_s, &cross(&g_su, &g_suuv));
                let f_vv = dot(&g_sv, &cross(&g_su, &g_svv))
                    + dot(&g_s, &cross(&g_suvv, &g_sv))
                    + pt(2.0) * dot(&g_s, &cross(&g_suv, &g_svv))
                    + dot(&g_s, &cross(&g_su, &g_svvv));
                out.push((f_uu, f_vv));
            }
        }
        out
    };

    // AREA: the shared [`area_midpoint_taylor`] rule (#313's integral
    // half) with this lane's polynomial integrand `g = |S_u×S_v|` —
    // the rational lane's rule at `w ≡ 1`, where the quotient pad
    // collapses to `|∂_d (S_u×S_v)|` exactly. It replaces the plain
    // per-cell hull rule, which was span-granular and therefore did
    // not tighten at all: on the standard multi-arc form it returned
    // `area.lo() == 0` and the face was refused DegenerateFace.
    // The grids the area pass reads: `S_u`, `S_v` and their partials.
    let area_grids = [
        su.as_ref(),
        sv.as_ref(),
        suu.as_ref(),
        suv.as_ref(),
        svv.as_ref(),
    ];
    // The area pass, read only by a read of every cell
    // ([`CellsRun::area`]): a walk refining some cells keeps the area its
    // first reading read.
    let area_of = || {
        // The pads and the hull of `g`, a span rectangle each.
        let hulls: Vec<(f64, f64, Interval)> = ends_u
            .windows(2)
            .flat_map(|u| {
                let ou = Collapse::Over(cut_window(u[0], u[1]));
                let sl = area_grids.map(|g| grid_slice(g, ou));
                ends_v
                    .windows(2)
                    .map(|v| {
                        let ov = Collapse::Over(cut_window(v[0], v[1]));
                        let [h_su, h_sv, h_suu, h_suv, h_svv] =
                            core::array::from_fn(|k| grid_slice_at(sl[k].as_ref(), ov));
                        let (d_u, d_v) = normal_partials(&h_su, &h_sv, &h_suu, &h_suv, &h_svv);
                        (norm_hi(d_u), norm_hi(d_v), norm(cross(&h_su, &h_sv)))
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        let mut column: Option<(f64, [Option<GridSlice<'_>>; 2])> = None;
        let (mut iu, mut iv) = (0usize, 0usize);
        area_midpoint_taylor(
            rect,
            AREA_CELLS_PER_SPAN,
            boundary_defect,
            (knots_u, knots_v),
            |b| -> Result<AreaCell, PropsError> {
                // One u collapse per column: the pass walks `u` outermost,
                // and each column's cells `v` upward.
                if column.as_ref().is_none_or(|(u, _)| *u != b.umid) {
                    let m = Collapse::At(b.umid);
                    column = Some((
                        b.umid,
                        [grid_slice(area_grids[0], m), grid_slice(area_grids[1], m)],
                    ));
                    iv = 0;
                }
                let Some((_, sl)) = column.as_ref() else {
                    unreachable!("the column was just sliced")
                };
                let m = Collapse::At(b.vmid);
                let [at_su, at_sv] = core::array::from_fn(|k| grid_slice_at(sl[k].as_ref(), m));
                advance_block(&mut iu, b.u.start(), &ends_u);
                advance_block(&mut iv, b.v.start(), &ends_v);
                let (g_u, g_v, g_hull) = hulls[iu * nsv + iv];
                Ok(AreaCell {
                    g_mid: norm(cross(&at_su, &at_sv)),
                    g_u,
                    g_v,
                    g_hull,
                })
            },
        )
    };

    let perimeter_lo = || {
        boundary_chord_perimeter_lo(
            rect.corners(),
            PERIMETER_CHORDS_PER_SPAN,
            (knots_u, knots_v),
            |cu, cv| s.vec(Collapse::At(cu), Collapse::At(cv)),
        )
    };

    // ---- The exact per-span lane first (fn docs): one tensor
    // Newton–Cotes pass whose enclosure width is outward rounding only.
    // The composite rounds below are the fallback for degrees outside
    // the rule window (> 4 per direction). ----
    let gate = |area: Interval| {
        face_extent::<T>(area, perimeter, band)?;
        debug_assert_area_gauge(net, area, perimeter, &perimeter_lo);
        Ok(())
    };
    if let Some(exact) =
        patch_flux_exact(&s, su.as_ref(), sv.as_ref(), kv_u, kv_v, (u0, u1, v0, v1))
    {
        let flux = widen(exact, boundary_defect * p_bound);
        let area = area_of()?;
        return drive(PatchLane::Exact {
            bounds: FaceCutBounds { flux, area },
            gate: &move || gate(area),
        });
    }

    // Knot-aligned cells, for the reason [`knot_aligned_cuts`] gives:
    // this lane reaches the composite only where the exact rule cannot
    // run, and a cell holding an interior knot has no rule but the
    // smoothness-free hull — span-granular, and therefore a floor
    // rather than a remainder. One home for the cells and their cost.
    let cost = |round: usize| composite_round_cost(rect, (knots_u, knots_v), round);
    let blocks = blocks();
    // The grids a round's midpoint reads, sliced once per column.
    let flux_grids = [Some(&s), su.as_ref(), sv.as_ref()];
    let spans = (range_spans(knots_u, u0, u1), range_spans(knots_v, v0, v1));
    let rest = widen(Interval::zero(), boundary_defect * p_bound);
    let cell_cuts = |(su, sv): ((f64, f64), (f64, f64)), round: usize| {
        span_cell_cuts((su, sv), (knots_u, knots_v), round)
    };
    let read = |rounds: CellRounds<'_>| -> Result<CellsRun, PropsError> {
        let mut cells = vec![None; spans.0.len() * nsv];
        for (i, &su_span) in spans.0.iter().enumerate() {
            let mut asked: Vec<(usize, Vec<usize>)> = Vec::new();
            for j in 0..nsv {
                if let Some(round) = rounds.of(i * nsv + j) {
                    match asked.iter_mut().find(|(r, _)| *r == round) {
                        Some((_, js)) => js.push(j),
                        None => asked.push((round, vec![j])),
                    }
                }
            }
            for (round, js) in asked {
                let cuts: Vec<(Vec<f64>, Vec<f64>)> = js
                    .iter()
                    .map(|&j| cell_cuts((su_span, spans.1[j]), round))
                    .collect();
                let cuts_u = &cuts[0].0;
                let mut sums = vec![(Interval::zero(), 0.0_f64); js.len()];
                let mut bu = 0usize;
                for iu in 0..cuts_u.len() - 1 {
                    let (c_ulo, c_uhi) = (cuts_u[iu], cuts_u[iu + 1]);
                    advance_block(&mut bu, c_ulo, &ends_u);
                    let hu = pt(c_uhi) - pt(c_ulo);
                    let um = cell_midpoint(c_ulo, c_uhi);
                    let cu = Collapse::AtSpan {
                        mid: um.0,
                        t: &um.1,
                    };
                    let sl = flux_grids.map(|g| grid_slice(g, cu));
                    for (k, (_, cuts_v)) in cuts.iter().enumerate() {
                        let (flux, removable) = &mut sums[k];
                        let mut bv = 0usize;
                        for iv in 0..cuts_v.len() - 1 {
                            let (c_vlo, c_vhi) = (cuts_v[iv], cuts_v[iv + 1]);
                            advance_block(&mut bv, c_vlo, &ends_v);
                            let (g_f_uu, g_f_vv) = blocks[bu * nsv + bv];
                            let hv = pt(c_vhi) - pt(c_vlo);
                            let vm = cell_midpoint(c_vlo, c_vhi);
                            let cv = Collapse::AtSpan {
                                mid: vm.0,
                                t: &vm.1,
                            };
                            let [g_s, g_su, g_sv] =
                                core::array::from_fn(|k| grid_slice_at(sl[k].as_ref(), cv));
                            let fm = dot(&g_s, &cross(&g_su, &g_sv));
                            let r_uu = g_f_uu * remainder_cell_u(hu, hv);
                            let r_vv = g_f_vv * remainder_cell_v(hu, hv);
                            *removable += r_uu.width() + r_vv.width();
                            *flux = *flux + hu * hv * fm + r_uu + r_vv;
                        }
                    }
                }
                for ((&j, (flux, removable)), cut) in js.iter().zip(sums).zip(&cuts) {
                    let next = cell_cuts((su_span, spans.1[j]), round + 1);
                    cells[i * nsv + j] = Some(CellRead {
                        round,
                        flux,
                        removable,
                        spent: W_INTEGRAL_COMPOSITE * cell_count(cut),
                        next_cost: W_INTEGRAL_COMPOSITE * cell_count(&next),
                    });
                }
            }
        }
        let area = if rounds.read_the_area() {
            Some(area_of()?)
        } else {
            None
        };
        Ok(CellsRun {
            cells,
            rest,
            area,
            perimeter,
        })
    };
    drive(PatchLane::Cells(&CellLane {
        read: &read,
        cost: &cost,
        gate: &gate,
    }))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::super::net::{RVec3, lines_collapsed_by};
    use super::*;
    use crate::props::quad::test_target::{
        CALIBRATING_FACE_WORK, met, patch, raised_in_u, to_target,
    };

    use geom_core::Tol;
    use geom_core::test_support::RawEnds as _;

    /// The patch lane on the flat unit square at z = 1: `S = (u, v, 1)`
    /// has `f = S·(S_u×S_v) = 1` and `|S_u×S_v| = 1`, so flux = area
    /// = 1 exactly; then a genuinely warped bilinear patch is checked
    /// against a dense midpoint oracle (containment + tightness).
    #[test]
    fn nurbs_patch_flux_matches_flat_and_warped_oracles() {
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = Tol::witness().get().eps;
        let kv = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        let p = |x: f64, y: f64, z: f64| [pt(x), pt(y), pt(z)];
        // Row-major iu·nv+iv, nu = nv = 2: [(u0v0), (u0v1), (u1v0), (u1v1)].
        let flat = [
            p(0.0, 0.0, 1.0),
            p(0.0, 1.0, 1.0),
            p(1.0, 0.0, 1.0),
            p(1.0, 1.0, 1.0),
        ];
        let out = met(nurbs_patch_face::<f64>(
            &patch(&kv, &kv, &flat, &[1.0; 4]),
            (0.0, 1.0, 0.0, 1.0),
            4.0,
            0.0,
            band,
            &mut to_target(eps),
        ))
        .unwrap();
        assert!(out.flux.contains(1.0), "flat flux {:?}", out.flux);
        assert!(out.area.contains(1.0), "flat area {:?}", out.area);
        assert!(out.flux.width() < 1e-9, "flux width {}", out.flux.width());

        // Warped: corners lifted unevenly — a ruled quadric patch.
        let warped = [
            p(0.0, 0.0, 0.5),
            p(-0.2, 1.1, 1.0),
            p(1.3, 0.0, 0.8),
            p(1.0, 1.0, 2.0),
        ];
        let out = met(nurbs_patch_face::<f64>(
            &patch(&kv, &kv, &warped, &[1.0; 4]),
            (0.0, 1.0, 0.0, 1.0),
            6.0,
            0.0,
            band,
            &mut to_target(eps),
        ))
        .unwrap();
        // Dense midpoint oracle on the bilinear closed form.
        let sv = |u: f64, v: f64| -> [f64; 3] {
            core::array::from_fn(|k| {
                let c = [
                    warped[0][k].lo(),
                    warped[1][k].lo(),
                    warped[2][k].lo(),
                    warped[3][k].lo(),
                ];
                (1.0 - u) * ((1.0 - v) * c[0] + v * c[1]) + u * ((1.0 - v) * c[2] + v * c[3])
            })
        };
        let n = 400usize;
        let (mut oracle_flux, mut oracle_area) = (0.0f64, 0.0f64);
        let h = 1.0 / n as f64;
        for i in 0..n {
            for j in 0..n {
                let (u, v) = ((i as f64 + 0.5) * h, (j as f64 + 0.5) * h);
                let s = sv(u, v);
                let du = core::array::from_fn::<f64, 3, _>(|k| {
                    (sv(u + 1e-6, v)[k] - sv(u - 1e-6, v)[k]) / 2e-6
                });
                let dv = core::array::from_fn::<f64, 3, _>(|k| {
                    (sv(u, v + 1e-6)[k] - sv(u, v - 1e-6)[k]) / 2e-6
                });
                let cr = [
                    du[1] * dv[2] - du[2] * dv[1],
                    du[2] * dv[0] - du[0] * dv[2],
                    du[0] * dv[1] - du[1] * dv[0],
                ];
                oracle_flux += (s[0] * cr[0] + s[1] * cr[1] + s[2] * cr[2]) * h.powi(2);
                oracle_area += (cr[0].powi(2) + cr[1].powi(2) + cr[2].powi(2)).sqrt() * h.powi(2);
            }
        }
        assert!(
            out.flux.lo() - 1e-4 <= oracle_flux && oracle_flux <= out.flux.hi() + 1e-4,
            "flux {:?} vs oracle {oracle_flux}",
            out.flux
        );
        assert!(
            out.area.lo() - 1e-2 <= oracle_area && oracle_area <= out.area.hi() + 1e-2,
            "area {:?} vs oracle {oracle_area}",
            out.area
        );
    }

    /// **A polynomial face costs its span rectangles, whatever the net is
    /// beside them**, counted in lines collapsed. On a 2 × 3 net the flux
    /// rule takes each node column's `u` collapse once for every `v` span,
    /// and the area rule each midpoint column's; and a face of one span
    /// rectangle costs the same on a net of 16 spans in `u`, or in `v`, as on
    /// a net of its own. Red when a node, a hull or a slice collapses what
    /// it does not read, when either rule takes its `u` collapse again for
    /// each `v` span, or when a pad is read a cell and not a rectangle.
    #[test]
    fn a_polynomial_face_costs_its_span_rectangles() {
        let band = Band::linear(Tol::witness()).unwrap();
        let kv = |spans: usize| {
            let mut knots = vec![0.0; 3];
            knots.extend((0..=spans).map(|k| k as f64));
            knots.extend([spans as f64; 3]);
            KnotVector::clamped(knots, 3).unwrap()
        };
        // The lines of the flux rule, and of a face with its area.
        let cost = |spans: (usize, usize), covers: (usize, usize)| {
            let (ku, kw) = (kv(spans.0), kv(spans.1));
            let (nu, nv) = (ku.control_count(), kw.control_count());
            let points: Vec<RVec3> = (0..nu * nv)
                .map(|k| {
                    let (x, y) = ((k / nv) as f64, (k % nv) as f64);
                    [pt(x), pt(y), pt((0.3 * x + 0.2 * y).sin())]
                })
                .collect();
            let weights = vec![1.0; nu * nv];
            let net = patch(&ku, &kw, &points, &weights);
            let s = PatchGrid::base(&net.positions());
            let (su, sv) = (s.deriv_u(), s.deriv_v());
            let rect = (0.0, covers.0 as f64, 0.0, covers.1 as f64);
            let flux = lines_collapsed_by(|| {
                let flux = patch_flux_exact(&s, su.as_ref(), sv.as_ref(), &ku, &kw, rect);
                assert!(flux.is_some_and(|f| f.is_certified()));
            });
            let face = lines_collapsed_by(|| {
                let rounds = CellRounds::Every(0);
                let face = nurbs_patch_face_cells::<f64>(&net, rect, 1e3, 0.0, band, rounds);
                assert!(face.unwrap().area.unwrap().is_certified());
            });
            (flux, face)
        };

        // A column of three channels of `S`, `S_u` and `S_v` holds `nv`, `nv`
        // and `nv − 1` coefficients, and is read at each `v` node.
        let (across, along, nv) = (2, 3, 3 + 3);
        let (flux, face) = cost((across, along), (across, along));
        let at_nodes = across * 10 * 3 * (nv + nv + nv - 1 + along * 10 * 3);
        assert_eq!(flux, at_nodes, "the flux rule");
        let cells = AREA_CELLS_PER_SPAN;
        let at_midpoints = across * cells * 3 * (nv + nv - 1 + along * cells * 2);
        // The five partials' hulls over each rectangle, and the net's own.
        let hulls = across * 15 * (nv + along) + 3 * (across + 3 + 1);
        let read = at_nodes + at_midpoints;
        assert!(
            (read..=read + hulls).contains(&face),
            "the face read {face} lines, {read} at its points and at most {hulls} for its hulls"
        );

        let own = cost((1, 1), (1, 1));
        for net in [(16, 1), (1, 16)] {
            assert_eq!(cost(net, (1, 1)), own, "one rectangle of a net {net:?}");
        }
    }

    /// The quarter cylinder `x² + y² = 1`, `0 ≤ z ≤ 2` as ONE rational
    /// Bézier span by one linear span: one strip.
    fn one_span_quarter_cylinder() -> (KnotVector, KnotVector, Vec<RVec3>, Vec<f64>) {
        let kv_u = KnotVector::unit_segment(const { core::num::NonZeroUsize::new(2).unwrap() });
        let kv_v = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let mut net = Vec::new();
        let mut weights = Vec::new();
        for ([x, y], h) in [([1.0, 0.0], 1.0), ([1.0, 1.0], w), ([0.0, 1.0], 1.0)] {
            for z in [0.0, 2.0] {
                net.push([pt(x), pt(y), pt(z)]);
                weights.push(h);
            }
        }
        (kv_u, kv_v, net, weights)
    }

    /// **The budget is cumulative, at the lane.** Never accepted, the
    /// one-span quarter cylinder, raised past the high-order rule
    /// ([`raised_in_u`]) and one weight a rounding off its row so that
    /// its weights do not stand still along `v`, runs its composite arm to its
    /// budget, the calibrating face's work ([`CALIBRATING_FACE_WORK`]): rounds
    /// 0 to 6 spend 3.5e6 of the 1.425e7, round 7 takes 1.05e7 more, and round
    /// 8 would take it past.
    #[test]
    fn a_never_accepted_face_stops_at_its_cumulative_wall() {
        let (_, kv, net, w) = one_span_quarter_cylinder();
        let (ku, net, mut w) = raised_in_u(2, &net, &w);
        // The raising rounds a row's two weights alike.
        assert!(w.chunks(2).all(|row| row[0] == row[1]), "{w:?}");
        let run = |w: &[f64]| {
            nurbs_patch_face_rounds::<f64>(
                &patch(&ku, &kv, &net, w),
                (0.0, 1.0, 0.0, 1.0),
                2.0f64.mul_add(2.0, core::f64::consts::PI),
                0.0,
                Band::linear(Tol::witness()).unwrap(),
                RoundWindow::schedule(CALIBRATING_FACE_WORK),
                &mut |_, _| Ok(false),
            )
            .expect("the quarter cylinder has an enclosure")
        };
        // As it is stated it is read once, and stands at its floor.
        let once = run(&w);
        assert_eq!((once.end, once.rounds), (LaneEnd::Floor, 1), "{once:?}");
        assert!(once.bounds.flux.width() <= 1e-13, "{once:?}");
        w[2] = w[2].next_up();
        let rounds = run(&w);
        assert_eq!(
            (rounds.end, rounds.round, rounds.rounds),
            (LaneEnd::Wall, 7, 8),
            "{rounds:?}"
        );
    }

    /// **What the trim stands off the rectangle is charged however the wall is
    /// read**: the quarter cylinder, along its strips as it is stated and in
    /// rounds with one weight a rounding off its row, whose boundary encloses
    /// `defect` more or less than the rectangle. The area is that much wider to
    /// each side, and the flux by that much of the farthest point's distance
    /// from the origin, `√5`: read by whole rounds, and by cells and what they
    /// leave. Red where either pad is dropped on either reading.
    #[test]
    fn a_boundary_off_the_rectangle_is_charged_on_strips_and_in_rounds() {
        let (ku, kv, net, still) = one_span_quarter_cylinder();
        let mut moving = still.clone();
        moving[2] = moving[2].next_up();
        let perimeter = 2.0f64.mul_add(2.0, core::f64::consts::PI);
        let (rect, band) = ((0.0, 1.0, 0.0, 1.0), Band::linear(Tol::witness()).unwrap());
        let read = |w: &[f64], defect: f64| {
            let net = patch(&ku, &kv, &net, w);
            let window = RoundWindow {
                first: 0,
                last: 0,
                budget: CALIBRATING_FACE_WORK,
            };
            let whole = nurbs_patch_face_rounds::<f64>(
                &net,
                rect,
                perimeter,
                defect,
                band,
                window,
                &mut |_, _| Ok(false),
            )
            .unwrap()
            .bounds;
            let first = CellRounds::Every(0);
            let cells =
                nurbs_patch_face_cells::<f64>(&net, rect, perimeter, defect, band, first).unwrap();
            let by_cells = (cells.cells.iter().flatten()).fold(cells.rest, |sum, c| sum + c.flux);
            [
                whole.flux.width(),
                by_cells.width(),
                whole.area.width(),
                cells.area.unwrap().width(),
            ]
        };
        let defect = 1e-3;
        for (what, w) in [("still", &still), ("moving", &moving)] {
            let (at_none, at_some) = (read(w, 0.0), read(w, defect));
            let far = 5.0f64.sqrt();
            for ((none, some), reach) in at_none.iter().zip(at_some).zip([far, far, 1.0, 1.0]) {
                let grown = some - none;
                assert!(
                    grown >= 2.0 * defect * reach * (1.0 - 1e-9),
                    "{what}: {at_none:?} grew to {at_some:?}"
                );
            }
        }
    }
}
