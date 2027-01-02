//! **The trimmed-region lane** ([`trimmed_patch_face_rounds`]): Green's
//! theorem on the trim loops' own chart images — their chords, lunes and
//! pads, and the chord polygons' exact and composite rules. A ring is more
//! chords of the same sum.

use geom::NurbsCurve2;
use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_hi, certified_lo, cross, dot};
use geom_core::spline::algebra;
use geom_core::spline::{KnotVector, Knots, ParamRange, RingRefinement, constant_weight};
use geom_core::{Band, Bounds, Decide, Point2};

use super::cells::{
    HULL_BLOCKS_PER_SPAN, MeasureCells, cell_locator, cell_spread, knot_aligned_cuts, span_cells,
};
use super::curve::{Arc, Columns, Sups};
use super::net::{
    Collapse, PatchGrid, PatchNet, PatchRect, RVec3, certified_box, grid_column, grid_slice,
    grid_slice_at, grid_vec, knots_inside, newton_cotes_weights, norm, norm_hi, normal_partial,
    normal_partials, range_spans, refused_vec, rv_add, widen,
};
use super::run::{
    Accept, AreaRounds, FaceCutBounds, HeldFace, LaneRun, RoundWindow, Run, face_extent,
};
use super::series;
use super::strip::{SpanPart, Strip, cell_of};
use crate::props::PropsError;
use crate::props::bracket::{AbsEnclosure, lo_or_refuse, mid, pt};

/// Weight of one chord cell of the trimmed lane's exact arm, by the
/// chart's bidegree `(p_u, p_v)`, read at face entry. A cell is one nested
/// Newton–Cotes pass of `(3p_u + 3p_v)·(3p_v)` chart evaluations, so its
/// cost follows the bidegree and not the chart's shape: a flat and a
/// curved bilinear chart cost the same (0.20 ms a cell, measured), a
/// bicubic-in-v one fifty times that. Measured on this box in release
/// (a timing probe, reverted), rounds 5 and 6 of one arc trim, twice:
/// the dearest of the four readings, over a rational composite cell's
/// 9.1 µs (the unit's ten). The readings vary by up to 1.6× run to run,
/// so the dearest is taken, as for every other lane. The exact arm
/// runs only inside its window, `p_u + p_v ≤ 4`.
///
/// | `(p_u, p_v)` | ms / cell | weight |
/// |---|---|---|
/// | (1, 1) | 0.471 | 520 |
/// | (2, 1) | 1.100 | 1 210 |
/// | (3, 1) | 2.971 | 3 300 |
/// | (1, 2) | 3.905 | 4 300 |
/// | (2, 2) | 6.064 | 6 700 |
/// | (1, 3) | 10.59 | 11 700 |
const fn w_trimmed(p_u: usize, p_v: usize) -> usize {
    match (p_u, p_v) {
        (1, 1) => 520,
        (2, 1) => 1_210,
        (3, 1) => 3_300,
        (1, 2) => 4_300,
        (2, 2) => 6_700,
        _ => 11_700,
    }
}

/// Weight of one piece of the trimmed lane's composite arm, by the
/// chart's bidegree: a piece is one inner Newton–Cotes column of `f`
/// at its midpoint, one of `f_uu` over it, and one read of `f_u` and
/// `f_v`. Measured as [`w_trimmed`] was, in release on this box (a
/// timing probe, reverted), rounds 5 and 6 of the iso triangle on the
/// curved chart of each bidegree (one interior knot each way), twice:
/// the dearest of the four readings. The same probe re-read the exact
/// arm's cells at 0.56–0.94 of that table's times, so a reading here is
/// taken to that table's scale by the factor 1.5, a little above the
/// readings' median ratio `1/0.70`, at 1 104 weight a millisecond. A
/// bidegree the table does not list takes `64·(p_u + 1)·(p_v + 1)²`,
/// never below the dearest listed weight:
/// the formula is above every listed weight at that weight's own
/// bidegree, so it is meant to dominate a measured reading the table
/// lacks, and the floor keeps an unlisted bidegree from costing less
/// than a listed one it outranks.
///
/// | `(p_u, p_v)` | ms / piece | weight |
/// |---|---|---|
/// | (4, 1) | 0.424 | 700 |
/// | (5, 1) | 0.427 | 710 |
/// | (3, 2) | 0.616 | 1 020 |
/// | (4, 2) | 0.982 | 1 630 |
/// | (2, 3) | 1.070 | 1 780 |
/// | (3, 3) | 1.580 | 2 620 |
/// | (4, 3) | 2.295 | 3 810 |
/// | (1, 4) | 1.833 | 3 040 |
/// | (2, 4) | 2.351 | 3 900 |
/// | (3, 4) | 3.378 | 5 610 |
/// | (4, 4) | 4.207 | 6 980 |
const fn w_trimmed_composite(p_u: usize, p_v: usize) -> usize {
    match (p_u, p_v) {
        (4, 1) => 700,
        (5, 1) => 710,
        (3, 2) => 1_020,
        (4, 2) => 1_630,
        (2, 3) => 1_780,
        (3, 3) => 2_620,
        (4, 3) => 3_810,
        (1, 4) => 3_040,
        (2, 4) => 3_900,
        (3, 4) => 5_610,
        (4, 4) => 6_980,
        _ => {
            let formula = 64 * (p_u + 1) * (p_v + 1) * (p_v + 1);
            if formula > 6_980 { formula } else { 6_980 }
        }
    }
}

/// Weight of one piece of the trimmed lane's rational arm, by the
/// chart's bidegree: [`w_trimmed_composite`]'s piece on the quotient
/// ([`QuotientIntegrand`]), whose inner rule reads `N`, `N_u` and `N_uu`
/// where the polynomial piece reads `f_uu`, and whose box reads are taken
/// span by span. Measured in release on this box (a timing probe,
/// reverted): rounds 3 and 4 of the iso triangle on the curved chart of
/// each bidegree (one interior knot each way) with weights constant along
/// `v` and varying along `u`, twice, the dearest of the four readings.
/// The same probe re-read the polynomial composite piece at
/// 593–1 392 of [`w_trimmed_composite`]'s weight a millisecond, median
/// 977, so a reading here is taken to that table's scale at 1 000
/// weight a millisecond. The rational piece cost 2.2–2.5 times the
/// polynomial one IN THAT PROBE, at every bidegree both read; against
/// [`w_trimmed_composite`]'s table the two weights stand 1.57 times apart
/// at (1, 4) and 4.0 times at (5, 1), because that table's own readings
/// spread over 593–1 392 weight a millisecond on this re-read. The two
/// tables were measured in different probes, and re-measuring both in one
/// is `quad/the-trimmed-lanes-composite-and-rational-weights-are-priced-in-two-probes`.
/// A bidegree the table
/// does not list takes `160·(p_u + 1)·(p_v + 1)²`, never below the
/// dearest listed weight, as [`w_trimmed_composite`]'s fallback is
/// stated.
///
/// | `(p_u, p_v)` | ms / piece | weight |
/// |---|---|---|
/// | (1, 1) | 0.386 | 390 |
/// | (2, 1) | 0.829 | 830 |
/// | (3, 1) | 1.254 | 1 250 |
/// | (4, 1) | 1.977 | 1 980 |
/// | (5, 1) | 2.844 | 2 840 |
/// | (1, 2) | 1.315 | 1 310 |
/// | (2, 2) | 2.088 | 2 090 |
/// | (3, 2) | 3.171 | 3 170 |
/// | (4, 2) | 4.463 | 4 460 |
/// | (1, 3) | 2.755 | 2 760 |
/// | (2, 3) | 4.499 | 4 500 |
/// | (3, 3) | 6.758 | 6 760 |
/// | (4, 3) | 8.615 | 8 620 |
/// | (1, 4) | 4.757 | 4 760 |
/// | (2, 4) | 8.079 | 8 080 |
/// | (3, 4) | 10.92 | 10 920 |
/// | (4, 4) | 14.78 | 14 780 |
pub(super) const fn w_trimmed_rational(p_u: usize, p_v: usize) -> usize {
    match (p_u, p_v) {
        (1, 1) => 390,
        (2, 1) => 830,
        (3, 1) => 1_250,
        (4, 1) => 1_980,
        (5, 1) => 2_840,
        (1, 2) => 1_310,
        (2, 2) => 2_090,
        (3, 2) => 3_170,
        (4, 2) => 4_460,
        (1, 3) => 2_760,
        (2, 3) => 4_500,
        (3, 3) => 6_760,
        (4, 3) => 8_620,
        (1, 4) => 4_760,
        (2, 4) => 8_080,
        (3, 4) => 10_920,
        (4, 4) => 14_780,
        _ => {
            let formula = 160 * (p_u + 1) * (p_v + 1) * (p_v + 1);
            if formula > 14_780 { formula } else { 14_780 }
        }
    }
}

/// Weight of one cell of the trimmed lane's area pass
/// ([`chord_polygon_area`]), by the chart's bidegree: one hull read of
/// `g` and its slopes over the cell and one point read of `g` at its
/// middle. Measured for PR 9425 (2026-12-15) in release on a shared
/// four-core box at load 5 to 6, by a timing probe since reverted: the
/// pass under a 64-chord arc on the curved chart of each bidegree (one
/// interior knot each way), polynomial and with weights varying along
/// `u`, at the rational table's 1 000 weight a millisecond. The lofted
/// cylinder's rational (2, 1) wall in the sweep census read 15.5–17 µs a
/// cell at that load, and 5.3–6.0 µs at load 1 (PR 9425's review),
/// against its weight 24. The weight is `2·(p_u + 1)·(p_v + 1)²`, above
/// every reading at its own bidegree, so the time it prices is over-
/// rather than under-stated, by up to 4× on an idle box. It is a price,
/// not a decision, so no row holds it: a time read on a shared runner
/// cannot be guarded. Re-measuring it in one probe with the lane's other
/// weights is
/// `quad/the-trimmed-lanes-composite-and-rational-weights-are-priced-in-two-probes`.
///
/// | `(p_u, p_v)` | µs / cell, polynomial | rational | weight |
/// |---|---|---|---|
/// | (1, 1) | 7.5 | 7.7 | 16 |
/// | (2, 2) | 30.7 | 23.1 | 54 |
/// | (3, 3) | 66.3 | 35.8 | 128 |
/// | (4, 4) | 122.9 | 76.7 | 250 |
/// | (2, 5) | 117.2 | 115.4 | 216 |
const fn w_trimmed_area(p_u: usize, p_v: usize) -> usize {
    2 * (p_u + 1) * (p_v + 1) * (p_v + 1)
}

/// Weight of one cell of the rational arm's composite INNER rule, by the
/// chart's bidegree: `f` at the cell's midpoint and `f_vv` and `f_uu`
/// over it ([`column_midpoint`], [`column_mean`]), each a quotient read
/// of `N` and its partials and of `w` and its partials. A piece on this
/// arm is priced [`w_trimmed_rational`] plus this weight per inner cell,
/// which over-prices it by the exact column that arm's weight carries
/// and this arm does not run. Measured in release on this box (a timing
/// probe, reverted), rounds 5 and 6 of the iso triangle on the curved
/// chart of each bidegree (one interior knot each way) with weights
/// varying both ways, twice: the dearest reading's rule time over its
/// inner cell count (the cells outnumber the pieces 128 to 1 at round
/// 5), taken to [`w_trimmed_rational`]'s scale by that bidegree's own
/// ratio of its table weight to the same probe's exact-arm reading
/// (1.7–4.8; this box ran that arm faster than its table did). A
/// bidegree the table does not list takes `8·(p_u + 1)·(p_v + 1)²`,
/// never below the dearest listed weight, as [`w_trimmed_composite`]'s
/// fallback is stated.
///
/// | `(p_u, p_v)` | µs / cell | weight |
/// |---|---|---|
/// | (1, 1) | 5.86 | 30 |
/// | (2, 1) | 6.79 | 35 |
/// | (3, 1) | 7.35 | 30 |
/// | (4, 1) | 7.91 | 30 |
/// | (1, 2) | 13.94 | 55 |
/// | (2, 2) | 16.17 | 50 |
/// | (3, 2) | 17.93 | 50 |
/// | (4, 2) | 18.64 | 50 |
/// | (1, 3) | 28.54 | 75 |
/// | (2, 3) | 32.97 | 80 |
/// | (3, 3) | 35.45 | 90 |
/// | (4, 3) | 36.43 | 85 |
/// | (1, 4) | 46.92 | 90 |
/// | (2, 4) | 59.29 | 115 |
/// | (3, 4) | 59.00 | 105 |
/// | (4, 4) | 60.51 | 120 |
const fn w_trimmed_rational_inner(p_u: usize, p_v: usize) -> usize {
    match (p_u, p_v) {
        (1 | 3 | 4, 1) => 30,
        (2, 1) => 35,
        (1, 2) => 55,
        (2..=4, 2) => 50,
        (1, 3) => 75,
        (2, 3) => 80,
        (3, 3) => 90,
        (4, 3) => 85,
        (1, 4) => 90,
        (2, 4) => 115,
        (3, 4) => 105,
        (4, 4) => 120,
        _ => {
            let formula = 8 * (p_u + 1) * (p_v + 1) * (p_v + 1);
            if formula > 120 { formula } else { 120 }
        }
    }
}

/// **A few roundings of a parameter**, as a share of the chart's domain along
/// it. A polygon's end may stand that far past a side of the chart, beyond its
/// own bracket, and be held to it ([`TrimCell::held_to`]); and the two ends of
/// a chord that far apart are ones between which the parameter stands still
/// ([`OuterRule::along`]). Both are charged for, and no round narrows the
/// charge, so it has to be a rounding of the flux.
const ROUNDED: f64 = 1.0 / (1u64 << 48) as f64;

/// The exact inner rule's closed Newton–Cotes weights on a chart of
/// `v`-degree `p_v`, whose chord integrand has `v`-degree `3p_v − 1`;
/// `None` past their window ([`TRIM_NC_WINDOW`]).
pub(super) fn exact_inner(p_v: usize) -> Option<Vec<Interval>> {
    (3 * p_v).checked_sub(1).and_then(newton_cotes_weights)
}

/// **Whether the trimmed lane has a rule for `wall` at all**, whatever trims
/// it: a polynomial wall's inner rule is exact or none ([`TRIM_NC_WINDOW`]),
/// and a rational one has the composite. Known of the wall alone, so a caller
/// that will need the face measured can ask before it builds the face.
#[must_use]
pub fn trimmed_lane_reads(wall: &geom::NurbsSurface<f64>) -> bool {
    wall.constant_weight().is_none() || exact_inner(wall.knot_values_v().degree()).is_some()
}

/// Pieces per `General` image at round 0, doubling per round — the
/// lever of the lune pad, which is `O(h²)` in the piece length.
// work-bound: unspendable — every piece is read, and where the rounds start from turns on how many
const IMAGE_INIT_PIECES: usize = 8;
/// Cells per leg of the composite inner `v` rule at round 0, doubling
/// per round with the outer pieces, so that the inner remainder narrows
/// at the outer one's order ([`column_midpoint`]).
// work-bound: unspendable — every cell is read, and where the rounds start from turns on how many
const INNER_INIT_PIECES: usize = 2;
/// Cells per axis of the trimmed lane's AREA rule: up each column in
/// `v`, and in `u` under each chord at most: its share of them across the
/// trim region's `u` reach first, and the whole count under every chord
/// where that share's area does not settle ([`area_settled`],
/// [`chord_area_cuts`], [`chord_u_pieces`]).
///
/// The rule under each chord is the rectangle lane's own cell rule
/// ([`chord_polygon_area`]), so its pad is `½h_u·sup|∂_u g| +
/// `½h_v·sup|∂_v g|` per cell and the resolution is what sets the
/// area's honest width, exactly as it does there. A lower count was
/// tried and is what a curved chart cannot afford: at 16 the pad on an
/// ordinary bidegree-(2,2) chart is the size of the face's own area,
/// `area.lo()` goes negative and the extent gate cannot pass the face
/// (it escalates the straddle).
// work-bound: unspendable — every cell is read, and how wide the area is turns on how many
const CHORD_AREA_CELLS: usize = 64;

/// The bands a region's density is read over, each on its own range
/// ([`AreaRule::by_density`]): enough that an ordinary chart's density
/// spreads little over a band of a thin region, and few beside the
/// reading they stand in for.
// work-bound: unspendable — every band is read, and how wide the area is turns on how many
const DENSITY_BANDS: usize = 64;

/// **The share's area is enough**: `area`, the face's enclosure read at
/// each chord's share of the `u` cells ([`chord_u_pieces`] at scale 1),
/// is the answer the whole count's would be used for. The area is read
/// for two things, and the share settles only where it gives both:
///
/// - the extent gate's own decision ([`face_extent`]), steered by here
///   and not asked: the face's mean width, its low end over the
///   perimeter, clears the band's escalation threshold. An area this
///   passes the gate accepts; any other is read at the whole count, as
///   the layout of 64 cells a chord always read it, so no face is refused
///   for the share. It is a choice of what to read, so it records no
///   verdict: a face that measures records the gate's one, on the area
///   it answers with;
/// - the convergence meter's lever, the area's middle
///   ([`mean_boundary_displacement`](super::run::mean_boundary_displacement)):
///   the share settles only where `hi ≤ 3·lo`, so its middle is within a
///   factor 2 of the true area (`lo ≤ A ≤ hi`), and the meter reads the
///   resolution within that factor. The whole count makes no such
///   promise of its own; the factor bounds what the share may move it.
///
/// A share that misses either is read again at the whole count, and that
/// reading is the level's ([`climb_area`]). A (2, 1) rational
/// chart with weights 1 : 7 : 1 along `u`, above `v = 0.3`, misses at the
/// share and settles at 64 a chord.
fn area_settled(area: Interval, perimeter: f64, band: Band) -> bool {
    lever_met(area) && lo_or_refuse(area) > band.escalate() * perimeter
}

/// A chart-space point bracket (`(u, v)`).
type RPt2 = (Interval, Interval);

/// The bracketed control net of one trim edge's **`General` chart
/// image**, on the carrier's own parameter.
///
/// Non-rational by construction: `general_image_lane` interpolates its
/// foot samples with unit weights, and the piece boxes below are the
/// POLYNOMIAL convex-hull fact. A net whose weights are not one
/// constant ([`constant_weight`]) refuses typed rather than reading the
/// hull of a quotient.
#[derive(Clone, Debug)]
pub struct TrimPiece {
    knots: KnotVector,
    control: Vec<RPt2>,
    weights: Vec<f64>,
}

impl TrimPiece {
    /// The image with knot vector `knots`, bracketed control polygon
    /// `control` (one `(u, v)` pair per point) and `weights` (all
    /// `1.0`, or the door refuses).
    ///
    /// # Errors
    ///
    /// [`PropsError::QuadratureUnsupported`] when `control` is not
    /// `knots`' count, or `weights` not one per point.
    pub fn new(
        knots: KnotVector,
        control: Vec<RPt2>,
        weights: Vec<f64>,
    ) -> Result<Self, PropsError> {
        if control.len() != knots.control_count() || weights.len() != control.len() {
            return Err(PropsError::QuadratureUnsupported {
                what: "a trim image whose control polygon is not its knot vector's count, \
                       or whose weights are not one per control point",
            });
        }
        Ok(Self {
            knots,
            control,
            weights,
        })
    }

    /// **The image over `[t0, t1]` alone**, a part of its knot domain: the
    /// piece the engine subdivides whole, for an edge that spans part of its
    /// stored image. The image is split at each end strictly inside its
    /// domain, in certification arithmetic, so the piece's polygon encloses
    /// the split's rounding. The image's own domain is the image.
    ///
    /// # Errors
    ///
    /// [`PropsError::QuadratureUnsupported`] for a range that is no part of
    /// the domain, and for a part of an image whose weights vary, whose split
    /// weights are no `f64`s.
    pub fn over(self, (t0, t1): (f64, f64)) -> Result<Self, PropsError> {
        let refuse = |what| PropsError::QuadratureUnsupported { what };
        let (d0, d1) = self.knots.domain();
        if (t0, t1) == (d0, d1) {
            return Ok(self);
        }
        if !(d0 <= t0 && t0 < t1 && t1 <= d1) {
            return Err(refuse(
                "a net trim image whose carrier interval is not part of its own knot \
                 domain — past it the image is no chart the face bounds",
            ));
        }
        if self.weights.windows(2).any(|w| w[0] != w[1]) {
            return Err(refuse(
                "a net trim image with varying weights whose carrier interval is part of \
                 its knot domain — the trimmed lane holds a piece's weights exactly, and \
                 a split's are rounded",
            ));
        }
        let split = || -> Option<NurbsCurve2<Interval>> {
            let knots = Knots::from(self.knots.clone()).map(Interval::point).ok()?;
            let points = self.control.iter().map(|&(u, v)| Point2::new(u, v));
            let ones = vec![Interval::point(1.0); self.control.len()];
            let mut image = NurbsCurve2::new(knots, points.collect(), ones).ok()?;
            if t0 > d0 {
                image = image.split_at(t0).ok()?.1;
            }
            if t1 < d1 {
                image = image.split_at(t1).ok()?.0;
            }
            Some(image)
        };
        let part = split().and_then(|part| {
            let runs = super::cover::runs(part.knot_values())?;
            let knots = (runs.into_iter())
                .flat_map(|(k, m)| core::iter::repeat_n(k, m))
                .collect();
            let knots = KnotVector::clamped(knots, self.knots.degree()).ok()?;
            Some((knots, part))
        });
        let (knots, part) = part.ok_or(refuse(
            "a net trim image that does not split at its carrier interval's ends",
        ))?;
        let control: Vec<RPt2> = part.control().iter().map(|p| (p.x, p.y)).collect();
        let weights = vec![1.0; control.len()];
        Self::new(knots, control, weights)
    }

    /// The image's knot vector.
    #[must_use]
    pub fn knots(&self) -> &KnotVector {
        &self.knots
    }

    /// The bracketed control polygon.
    #[must_use]
    pub fn control(&self) -> &[RPt2] {
        &self.control
    }

    /// The image's weights.
    #[must_use]
    pub fn weights(&self) -> &[f64] {
        &self.weights
    }
}

/// One trim-loop EDGE of the trimmed lane, fully bracketed by the
/// caller (key-free, like [`TrimEdgeQ`](super::rotational::TrimEdgeQ)).
///
/// An iso image is one exact chord and carries no `piece`: its
/// endpoints are structure (`p0 → p0 + pd`), so there is no arc to
/// bound and no box to pad. A `General` image carries its net, and the
/// engine subdivides it per round — the chords are the lane's lever,
/// so they are not the caller's to fix.
#[derive(Clone, Debug)]
pub struct TrimChord {
    /// The traversal-start chart point.
    pub a: RPt2,
    /// The traversal-end chart point.
    pub b: RPt2,
    /// The `General` image, when the edge carries one.
    pub piece: Option<TrimPiece>,
    /// Whether the image's parameter INCREASES along the traversal —
    /// read only when `piece` is `Some` (an iso chord states its own
    /// traversal in `a`/`b`).
    pub forward: bool,
    /// The stored certificate's envelope: metres, through the map.
    ///
    /// The edge's metric LENGTH, which the envelope pad multiplies, is
    /// NOT a caller's field: the door already holds the chord (and, for
    /// a `General`, its whole control polygon) and the chart, so it
    /// derives the length itself ([`polygon_variation`] crossed by the
    /// chart's metric rate). A lane that took a caller's perimeter is
    /// `work/quad/quad-face-extent-trusts-caller-perimeter.md` (#1368,
    /// open), and this one does not open a second instance of it.
    pub env: Interval,
}

impl TrimChord {
    /// The same edge on the transposed chart ([`PatchNet::transposed`]):
    /// every chart point's `(u, v)` exchanged.
    fn transposed(&self) -> Self {
        let swap = |p: RPt2| (p.1, p.0);
        Self {
            a: swap(self.a),
            b: swap(self.b),
            piece: self.piece.as_ref().map(|img| TrimPiece {
                knots: img.knots.clone(),
                control: img.control.iter().copied().map(swap).collect(),
                weights: img.weights.clone(),
            }),
            forward: self.forward,
            env: self.env,
        }
    }
}

/// Midpoint of a bracket pair — the chord polygon's vertex.
///
/// The polygon is built on f64 vertices deliberately: every structural
/// decision below (which knot cell a sub-chord lies in, where it
/// crosses a `v`-knot) is exact structure, and the distance from the
/// bracket midpoint to the true image endpoint is repaid by the VERTEX
/// PAD, never assumed away.
fn vertex(p: RPt2) -> (f64, f64) {
    (mid(p.0), mid(p.1))
}

/// The half-width of a chart-point bracket, as a chart-space radius
/// (the 1-norm over-bounds the 2-norm; only an upper bound is read).
fn vertex_slack(p: RPt2) -> f64 {
    0.5 * (p.0.width() + p.1.width())
}

/// Why [`image_pieces`] refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PieceRefusal {
    /// The weights are not one constant: the pieces' hulls would not be
    /// the polynomial convex-hull fact.
    Rational,
    /// A zero degree, or a refusing knot algebra.
    Malformed,
}

/// **The round's cuts of an image**: `m − 1` of them, one in each cell
/// about an interior `m`th of its domain, placed by how the image runs
/// there. A cut stands on the `m`th itself, or on an interior knot within
/// [`algebra::grid_clearance`] of it, so no sliver span carries the
/// insertion's rounding; and it moves onto a corner in its cell that turns
/// the image at least as much as the rest of the cell does
/// ([`leading_corners`]). A piece that runs through a corner has a lune as
/// large as the corner is sharp, and one that ends there has none for it.
///
/// Any cuts are sound, and the count is the round's alone, so what a
/// measurement spends never follows how finely a trim curve was fitted
/// (`docs/DESIGN.md` `[tolerance.measure]`). The image's own knots are no
/// cuts: where the curve turns smoothly, storing it with more of them moves
/// a cut within that clearance and no further. A fine fit by chords turns a
/// little at each of its knots, and none of them leads a cell that holds
/// three alike; once the cells are as short as the chords one may, and the
/// cuts stand on the fit's own corners.
fn image_cuts(img: &TrimPiece, m: usize) -> Vec<f64> {
    let kv = &img.knots;
    let (lo, hi) = kv.domain();
    let knots: Vec<f64> = kv.interior_knots().map(|(k, _)| k).collect();
    let clearance = algebra::grid_clearance(lo, hi, m);
    let grid = algebra::range_grid_points(lo, hi, m, &[]);
    let corners = leading_corners(img, &grid, clearance);
    grid.into_iter()
        .zip(corners)
        .map(|(t, corner)| {
            corner.unwrap_or_else(|| {
                let after = knots.partition_point(|k| *k < t);
                knots[after.saturating_sub(1)..(after + 1).min(knots.len())]
                    .iter()
                    .copied()
                    .min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs()))
                    .filter(|k| (k - t).abs() <= clearance)
                    .unwrap_or(t)
            })
        })
        .collect()
}

/// How far the direction turns from `s` to `t`, `0` straight on, `1` at a
/// right angle and `2` straight back: `1 − cos/(|sin| + |cos|)`, which
/// rises with the angle and is the angle itself to first order. `0` where
/// a leg has no length.
fn turning(s: (f64, f64), t: (f64, f64)) -> f64 {
    let sin = (s.0 * t.1 - s.1 * t.0).abs();
    let cos = s.0 * t.0 + s.1 * t.1;
    let whole = sin + cos.abs();
    if whole == 0.0 {
        0.0
    } else if cos > 0.0 {
        sin / whole
    } else {
        1.0 - cos / whole
    }
}

/// For each of the ascending cuts `grid`, **the corner that leads its
/// cell**: the interior knot of multiplicity `degree` whose control point
/// turns the polygon at least as much as the image turns in the rest of
/// the cell. `None` where no knot does, and the first of two alike.
///
/// A cell runs halfway to the cuts beside it, and the first and the last
/// to the domain's ends, less `clearance` there. A corner turns the image
/// at its knot. Any other control point's turn is spread evenly over the
/// knots under it, as a quadratic's is, so a knot that joins two smooth
/// arcs has their turning beside its own, which is rounding. On a straight
/// run nothing else turns, and a corner of rounding's size may lead: the
/// pieces either side of it are as straight. The turns are read off the
/// brackets' middles in chart coordinates: they choose where to cut, and
/// prove nothing.
fn leading_corners(img: &TrimPiece, grid: &[f64], clearance: f64) -> Vec<Option<f64>> {
    let kv = &img.knots;
    let (p, knots) = (kv.degree(), kv.knots());
    let (lo, hi) = kv.domain();
    let walls: Vec<f64> = grid
        .windows(2)
        .map(|w| geom::mid_param(w[0], w[1]))
        .collect();
    let cell_of = |at: f64| walls.partition_point(|w| *w <= at);
    // Per cell: the turning in it, and its sharpest corner's (turn, knot).
    let mut cells = vec![(0.0f64, None::<(f64, f64)>); grid.len()];
    for (i, w) in img.control.windows(3).enumerate() {
        let [a, b, c] = [vertex(w[0]), vertex(w[1]), vertex(w[2])];
        let turn = turning((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1));
        // The knots under the control point `i + 1`: all one where it
        // stands at a corner.
        let (from, to) = (knots[i + 2], knots[i + 1 + p]);
        if to > from {
            for k in cell_of(from)..(cell_of(to) + 1).min(grid.len()) {
                let start = if k == 0 { from } else { from.max(walls[k - 1]) };
                let end = walls.get(k).map_or(to, |w| to.min(*w));
                cells[k].0 += turn * ((end - start) / (to - from));
            }
        } else if let Some(cell) = cells.get_mut(cell_of(from)) {
            cell.0 += turn;
            let inside = from - lo > clearance && hi - from > clearance;
            if inside && cell.1.is_none_or(|(sharpest, _)| turn > sharpest) {
                cell.1 = Some((turn, from));
            }
        }
    }
    cells
        .into_iter()
        .map(|(turning, sharpest)| {
            sharpest
                .filter(|(turn, _)| *turn > 0.0 && 2.0 * turn >= turning)
                .map(|(_, at)| at)
        })
        .collect()
}

/// **A bracketed image net split into its `m` pieces** at the round's
/// cuts ([`image_cuts`]): every cut is raised to multiplicity `degree`,
/// so the refined polygon splits into one control polygon per piece,
/// whose first and last points ARE the arc's endpoints there (the
/// clamped-end fact) and whose hull holds the piece (the convex-hull
/// property). A piece spanning several of the image's knots keeps their
/// control points. Knot insertion is exact in ℝ, so a piece is a
/// statement about the same arc.
///
/// The net's weights must be one constant ([`constant_weight`]): that
/// makes each axis its own polynomial channel below, and the pieces'
/// hulls the polynomial convex-hull fact. A rational net refuses
/// ([`PieceRefusal::Rational`]), as does a malformed one: a zero
/// degree, or a knot algebra that refuses ([`PieceRefusal::Malformed`]).
fn image_pieces(img: &TrimPiece, m: usize) -> Result<Vec<ImagePiece>, PieceRefusal> {
    let kv = &img.knots;
    let p = kv.degree();
    if p == 0 {
        return Err(PieceRefusal::Malformed);
    }
    if constant_weight(&img.weights).is_none() {
        return Err(PieceRefusal::Rational);
    }
    let cuts = image_cuts(img, m);
    // A constant weight makes the chart net its own polynomial form, so
    // each axis refines as a channel in the certification ring.
    //
    // **One insertion at a time, on the knots it reads.** The cuts go in
    // ascending, and a cut at full multiplicity ends the net to its left:
    // that is a piece, which no later cut moves, so it is taken off. An
    // insertion reads no knot past the `p`th after its cut and moves only
    // the control points of its own span, so it runs on the net up to that
    // knot, clamped there by repeating it, and the image's later knots and
    // points join when a cut comes to them. The numbers are those of one
    // refinement of the whole net at every cut, and a piece costs its own
    // insertions and its own knots, whatever stands behind it or ahead.
    let stored = kv.knots();
    let mut knots: Vec<f64> = Vec::new();
    let (mut cu, mut cv): (Vec<Interval>, Vec<Interval>) = (Vec::new(), Vec::new());
    let mut joined = (0, 0);
    let mut join = |knots: &mut Vec<f64>, cu: &mut Vec<_>, cv: &mut Vec<_>, to: usize| {
        if to > joined.0 {
            knots.extend_from_slice(&stored[joined.0..to]);
            joined.0 = to;
        }
        // Repeated here, the last knot stands `p + 1` times, and the net
        // up to it has a point for every knot but those.
        let last = knots.last().copied();
        let times = knots.iter().rev().take_while(|k| Some(**k) == last).count();
        let repeats = (p + 1).saturating_sub(times);
        let points = (knots.len() + repeats).saturating_sub(p + 1);
        for q in &img.control
            [joined.1..(joined.1 + points.saturating_sub(cu.len())).min(img.control.len())]
        {
            cu.push(q.0);
            cv.push(q.1);
            joined.1 += 1;
        }
        repeats
    };
    // The piece of the net's first points up to the cut `end`, `held` the
    // net's knots.
    let piece = |cu: &[Interval], cv: &[Interval], held: &[f64], end: f64| {
        let points: Vec<RPt2> = cu.iter().copied().zip(cv.iter().copied()).collect();
        let mut knots = held.get(..points.len()).unwrap_or_default().to_vec();
        knots.extend(core::iter::repeat_n(end, p + 1));
        (points.len() > p)
            .then(|| ImagePiece::on(points, &knots, p))
            .ok_or(PieceRefusal::Malformed)
    };
    let mut pieces = Vec::with_capacity(cuts.len() + 1);
    for cut in &cuts {
        let after = stored.partition_point(|k| k <= cut);
        let mult = after - stored.partition_point(|k| k < cut);
        let to = (after + p).min(stored.len());
        let repeats = join(&mut knots, &mut cu, &mut cv, to);
        let mut window = knots.clone();
        window.extend(core::iter::repeat_n(stored[to - 1], repeats));
        let mut net = KnotVector::clamped(window, p).map_err(|_| PieceRefusal::Malformed)?;
        for _ in mult..p {
            let one = RingRefinement::new(&net, core::slice::from_ref(cut))
                .map_err(|_| PieceRefusal::Malformed)?;
            cu = one.refine(&cu);
            cv = one.refine(&cv);
            net = one.knots().clone();
        }
        // The control point at a cut of multiplicity `degree` stands one
        // before the cut's first knot.
        let at = net
            .knots()
            .partition_point(|k| k < cut)
            .checked_sub(1)
            .filter(|at| *at < cu.len())
            .ok_or(PieceRefusal::Malformed)?;
        pieces.push(piece(&cu[..=at], &cv[..=at], net.knots(), *cut)?);
        cu.drain(..at);
        cv.drain(..at);
        knots.drain(..knots.partition_point(|k| k <= cut));
        knots.splice(..0, core::iter::repeat_n(*cut, p + 1));
    }
    join(&mut knots, &mut cu, &mut cv, stored.len());
    pieces.push(piece(&cu, &cv, &knots, stored[stored.len() - 1])?);
    Ok(pieces)
}

/// **One piece of a POLYNOMIAL trim image between two of the round's
/// cuts**: the bracketed control polygon of its clamped B-spline, which
/// may span several knots. Minted only by [`image_pieces`], which refuses
/// a rational net ([`PieceRefusal::Rational`]), so the arc lies in its
/// polygon's hull and crosses no line more often than the polygon does,
/// which is what [`ImagePiece::lune_winding`] reads.
#[derive(Debug)]
struct ImagePiece {
    points: Vec<RPt2>,
    /// The polynomial beside it, where one is put.
    arc: Option<Arc>,
    /// How far each point's basis function reaches along the arc's
    /// parameter: `degree + 1` spans.
    reach: Vec<Interval>,
    /// How far the `degree` spans that each leg of the polygon is the
    /// slope over reach, one fewer than the points.
    legs: Vec<Interval>,
    degree: usize,
}

impl core::ops::Deref for ImagePiece {
    type Target = [RPt2];

    fn deref(&self) -> &[RPt2] {
        &self.points
    }
}

impl ImagePiece {
    /// The arc of `points` on `knots`, clamped, `degree + 1` more of them
    /// than points.
    fn on(points: Vec<RPt2>, knots: &[f64], degree: usize) -> Self {
        let over = |by: usize, from: usize, n: usize| {
            (0..n)
                .map(|i| pt(knots[i + from + by]) - pt(knots[i + from]))
                .collect()
        };
        Self {
            arc: Arc::beside(knots, &points),
            reach: over(degree + 1, 0, points.len()),
            legs: over(degree, 1, points.len().saturating_sub(1)),
            points,
            degree,
        }
    }

    /// The same arc walked the other way.
    fn reverse(&mut self) {
        self.points.reverse();
        self.reach.reverse();
        self.legs.reverse();
        self.arc = self.arc.take().map(Arc::reversed);
    }

    /// **The chart area the lune between the arc and the chord from `a` to
    /// `b` winds, each point as often as it is wound**, bounded from above
    /// by `∮ |y| |dx|` round it, `x` along the chord and `y` across.
    ///
    /// On the line square to the chord at `x`, the lune winds a point on
    /// either side of the chord at most as often as it crosses the line
    /// beyond it, so what it winds there comes to at most the sum of `|y|`
    /// over its crossings. Along the arc `|y|` is at most `Σ |yᵢ| Bᵢ`, whose
    /// integral is the mean of the `|yᵢ|` by their knots' reach, and `|x′|`
    /// at most its own control points' greatest: an arc a parabola's shape
    /// reads its own area, where its polygon's box reads `3/2` of it over
    /// many knots and more over few. The steps from the chord's ends to the
    /// arc's own, inside their brackets, are walked too.
    ///
    /// `∞` where the chord has no length or a point is not certified.
    #[allow(clippy::cast_precision_loss)]
    fn lune_swept(&self, a: (f64, f64), b: (f64, f64)) -> f64 {
        let (cu, cv) = (b.0 - a.0, b.1 - a.1);
        let len = (cu.powi(2) + cv.powi(2)).sqrt();
        let certified = |q: &RPt2| q.0.is_certified() && q.1.is_certified();
        if len <= 0.0 || !len.is_finite() || !self.iter().all(certified) {
            return f64::INFINITY;
        }
        let (du, dv) = (pt(cu / len), pt(cv / len));
        let off = |q: RPt2| {
            let (u, v) = (q.0 - pt(a.0), q.1 - pt(a.1));
            (u * du + v * dv, pt((v * du - u * dv).mag()))
        };
        let (x, y): (Vec<Interval>, Vec<Interval>) = self.iter().map(|&q| off(q)).unzip();
        let p = self.degree;
        let rate = (x.windows(2).zip(&self.legs))
            .map(|(w, &leg)| ((w[1] - w[0]) * pt(p as f64) / leg).mag())
            .fold(0.0, geom_core::interval::max_bound);
        let across = (y.iter().zip(&self.reach))
            .fold(Interval::zero(), |sum, (&y, &reach)| sum + y * reach)
            / pt((p + 1) as f64);
        let end = off((pt(b.0), pt(b.1)));
        let last = x.len() - 1;
        let steps = y[0] * x[0].abs_enclosure()
            + (y[last] + end.1) * (x[last] - end.0).abs_enclosure()
            + end.1 * end.0.abs_enclosure();
        // `(du, dv)` is a direction to rounding, so areas read about it
        // are its square times the chart's.
        let area = certified_hi((pt(rate) * across + steps) / (du.sqr() + dv.sqr()));
        if area.is_nan() { f64::INFINITY } else { area }
    }

    /// **The most times the lune between the arc and its chord winds a
    /// point**: `⌈R/2⌉`, `R` a bound on the runs in which the control
    /// points move one way along the chord ([`one_way_runs`]).
    ///
    /// Take a point off the lune's boundary and the line through it
    /// perpendicular to the chord. The winding number does not change on
    /// a small move of the point, so the line can be taken through no
    /// control point and no end of the chord. Each run crosses it at most
    /// once, so the control polygon crosses it at most `R` times, and so
    /// does the arc (variation diminishing); the chord crosses it at most
    /// once. So the closed lune crosses it at most `R + 1` times. The
    /// point's winding number is the signed count of the crossings on
    /// either side of it along the line, and the side with the fewer
    /// holds at most `⌊(R + 1)/2⌋ = ⌈R/2⌉`.
    ///
    /// - **One-way** (`R = 1`): the lune winds a point at most once.
    /// - **Never past the legs**: a run holds a leg at least, so `R` is at
    ///   most the piece's control legs, whatever the unsigned ones add. A
    ///   piece inside one span has `p` of them and a factor of at most
    ///   `⌈p/2⌉`. A piece over several spans has more, and can wind a
    ///   point more than `⌈p/2⌉` times: its legs cap it, not its degree.
    /// - **No chord** (its length is zero): the argument holds for lines
    ///   across any fixed direction, so `u` stands in for the chord's.
    ///   Where the ends are one exact point the arc is closed by itself,
    ///   no chord crosses, and the factor is `⌊R/2⌋`. Two brackets with
    ///   one middle do not show that: the arc's own ends can stand apart
    ///   inside them, the segment joining them crosses once more, and the
    ///   factor stays `⌈R/2⌉`.
    ///
    /// The direction is an `f64` pair near the chord's own; the argument
    /// asks only that it is one fixed direction.
    fn lune_winding(&self) -> f64 {
        let (first, last) = (self[0], self[self.len() - 1]);
        let (a, b) = (vertex(first), vertex(last));
        let (cu, cv) = (b.0 - a.0, b.1 - a.1);
        let len = (cu.powi(2) + cv.powi(2)).sqrt();
        let along = if len > 0.0 && len.is_finite() {
            (cu / len, cv / len)
        } else {
            (1.0, 0.0)
        };
        let closed = a == b && vertex_slack(first) == 0.0 && vertex_slack(last) == 0.0;
        let runs = one_way_runs(self, along);
        let winding = if closed { runs / 2 } else { runs.div_ceil(2) };
        #[allow(clippy::cast_precision_loss)]
        let winding = winding as f64;
        winding
    }
}

/// **The most runs in which a bracketed control polygon moves one way
/// along the direction `(du, dv)`**: the runs of the legs whose advance
/// has a certified sign, and two more for each leg whose advance has none
/// (whichever way it goes, it splits one run into three at most), never
/// more than the legs, since a run holds one at least.
fn one_way_runs(points: &[RPt2], (du, dv): (f64, f64)) -> usize {
    let (mut runs, mut unsigned) = (0usize, 0usize);
    let mut last = None;
    for w in points.windows(2) {
        let advance = (w[1].0 - w[0].0) * pt(du) + (w[1].1 - w[0].1) * pt(dv);
        let forward = if lo_or_refuse(advance) > 0.0 {
            Some(true)
        } else if certified_hi(advance) < 0.0 {
            Some(false)
        } else {
            unsigned += 1;
            continue;
        };
        if forward != last {
            runs += 1;
            last = forward;
        }
    }
    (runs + 2 * unsigned).min(points.len().saturating_sub(1))
}

/// The axis-aligned chart box of a bracketed control polygon — the
/// convex-hull property, read per axis.
fn block_box(block: &[RPt2]) -> (Interval, Interval) {
    let mut bu = block[0].0;
    let mut bv = block[0].1;
    for q in &block[1..] {
        bu = Interval::hull(bu, q.0);
        bv = Interval::hull(bv, q.1);
    }
    (bu, bv)
}

/// One piece of the chord polygon: its chord, and — for a `General`
/// arc — the lune between arc and chord, as the region the integrand
/// sups are read over and the chart AREA that region's lune occupies.
struct TrimCell {
    /// Which [`TrimChord`] of the loop this cell came from — the
    /// envelope pad is stated per EDGE and this lane's chords are the
    /// edges' pieces.
    edge: usize,
    a: (f64, f64),
    b: (f64, f64),
    /// The axis-aligned chart hull of the piece's control polygon —
    /// where `sup|f|` and `sup g` are read. `None` for an exact chord
    /// (an iso image, or a piece of two control points, which IS its chord).
    hull: Option<(Interval, Interval)>,
    /// The chart area the lune's pad is levered by, `0` for an exact
    /// chord: the box below times the most times the lune winds a point
    /// ([`ImagePiece::lune_winding`]).
    ///
    /// **The box is the chord's own frame's, not the axes'.** The lune
    /// lies inside the control polygon's hull, and that hull's
    /// OBLIQUE box — the extent along the chord by the extent across
    /// it — is `h × sagitta = O(h³)` for a smooth arc, so the sum over
    /// `L/h` pieces is `O(L³κ/m²)`, second order in the round's lever.
    /// The AXIS-ALIGNED box is `O(h²)` on a chord that is neither
    /// horizontal nor vertical, whose sum is first order and never
    /// leaves the round window.
    lune_pad: f64,
    /// The cell's own chart-space VARIATION, `(Σ|Δu|, Σ|Δv|)` over its
    /// control polygon — an upper bound on the arc's, by the
    /// variation-diminishing property. Crossed to metres by the
    /// chart's own rate it gives the cell's metric length, which is
    /// what the envelope pad and the extent gate's perimeter are built
    /// from. The door computes it here rather than taking a caller's
    /// number: `work/quad/quad-face-extent-trusts-caller-perimeter.md`
    /// (#1368) is the class a trusted perimeter lands in.
    var: (f64, f64),
    /// The chart-space radius of the wider of the two endpoint
    /// brackets — the vertex pad's lever.
    slack: f64,
    /// Whether the cell is an iso edge's one exact chord, which no level
    /// of the area splits ([`climb_area`]).
    iso: bool,
    /// The piece itself, as the walk runs it; `None` for an iso edge's chord.
    piece: Option<ImagePiece>,
    /// The lune's area times `sup|f|` over its box, which a flux read along
    /// the chord pays: without end until [`Polygon::at`] reads it.
    lune_f: f64,
}

impl TrimCell {
    /// The one cell of edge `edge`, whose chord `c` is exact.
    fn straight(edge: usize, c: &TrimChord) -> Self {
        Self {
            edge,
            a: vertex(c.a),
            b: vertex(c.b),
            hull: None,
            lune_pad: 0.0,
            var: polygon_variation(&[c.a, c.b]),
            slack: vertex_slack(c.a).max(vertex_slack(c.b)),
            iso: true,
            piece: None,
            lune_f: 0.0,
        }
    }

    /// **The cell with its ends held to the chart** `du × dv`, where an end
    /// stands off a side by no more than its own bracket and a rounding of the
    /// domain ([`ROUNDED`]): a fitted image ends at `−1e-17` on a chart that
    /// starts at zero, and nothing is read off the chart. How far an end moved
    /// joins the cell's slack, so what the move sweeps is paid with the
    /// connectors from the brackets' middles to the true ends
    /// ([`Polygon::vertex_pad`]), in the flux and in the area. An end that
    /// stands further off is left there, and what is read there refuses.
    fn held_to(self, du: (f64, f64), dv: (f64, f64)) -> Self {
        let held = |x: f64, (lo, hi): (f64, f64)| {
            let at = x.clamp(lo, hi);
            let off = (pt(x) - pt(at)).mag();
            if off <= self.slack + ROUNDED * (hi - lo) {
                (at, off)
            } else {
                (x, 0.0)
            }
        };
        let end = |(u, v): (f64, f64)| {
            let ((u, off_u), (v, off_v)) = (held(u, du), held(v, dv));
            ((u, v), certified_hi(pt(off_u) + pt(off_v)))
        };
        let ((a, off_a), (b, off_b)) = (end(self.a), end(self.b));
        let off = off_a.max(off_b);
        let slack = if off > 0.0 {
            certified_hi(pt(self.slack) + pt(off))
        } else {
            self.slack
        };
        Self {
            a,
            b,
            slack,
            ..self
        }
    }
}

/// The total variation of a bracketed control polygon per axis, taken
/// outward off the brackets: an upper bound on the arc's own, by the
/// variation-diminishing property of the B-spline basis.
fn polygon_variation(block: &[RPt2]) -> (f64, f64) {
    let mut du = 0.0f64;
    let mut dv = 0.0f64;
    for w in block.windows(2) {
        du += (w[1].0 - w[0].0).mag();
        dv += (w[1].1 - w[0].1).mag();
    }
    (du, dv)
}

/// The lune's chart area for one bracketed control polygon over its own
/// chord: the extent ALONG the chord times the extent ACROSS it, both
/// taken outward off the brackets. Exactly zero for a two-point
/// polygon: that arc IS its chord, so there is no lune at all.
fn lune_area(block: &[RPt2], a: (f64, f64), b: (f64, f64)) -> f64 {
    let (cu, cv) = (b.0 - a.0, b.1 - a.1);
    let len = (cu.powi(2) + cv.powi(2)).sqrt();
    if block.len() <= 2 {
        return 0.0;
    }
    if len <= 0.0 || !len.is_finite() {
        // No chord direction to resolve the hull in: fall back to the
        // axis-aligned box, which contains the oblique one.
        let (bu, bv) = block_box(block);
        return bu.width() * bv.width();
    }
    let (du, dv) = (pt(cu / len), pt(cv / len));
    let project = |k: fn(RPt2, Interval, Interval) -> Interval| -> f64 {
        let mut acc = k(block[0], du, dv);
        for q in &block[1..] {
            acc = Interval::hull(acc, k(*q, du, dv));
        }
        acc.width()
    };
    let along = project(|q, du, dv| q.0 * du + q.1 * dv);
    let across = project(|q, du, dv| q.1 * du - q.0 * dv);
    along * across
}

/// The typed refusal a caller's chord list that does not CLOSE earns.
///
/// Green's theorem is a statement about a closed curve; an open walk
/// has no winding number and the lane's answer for one would be a
/// certified number for no region at all. The rectangle certificate
/// refuses the analogous shape (`topo`'s `trim_rectangle` reads the
/// loop's lift as a whole loop that closes in its chart and whose four
/// sides walk a rectangle), and this is that guard for a polygon whose
/// vertices are brackets: consecutive chords must meet inside their
/// own brackets, and the in-bracket disagreement is PADDED rather
/// than assumed away.
const TRIM_OPEN_WALK: &str = "the trim loop's chord walk does not close — some chord's end \
                              lies outside the bracket of the next chord's start, and \
                              Green's theorem has no winding number for an open curve; a \
                              loop assembled from one face's half-edges always closes, so \
                              this is a caller handing the door a walk it did not walk";

/// The typed refusal of a loop that bounds no region.
const TRIM_NO_REGION: &str = "a trim loop of fewer than three straight sides — a region with \
                              no interior for Green's theorem to bound";

/// **A face's loops as the engine reads them**: every loop's chords in one
/// list, the outer loop's first, and where each loop's run lies in it.
struct Trim {
    chords: Vec<TrimChord>,
    loops: Vec<core::ops::Range<usize>>,
}

impl Trim {
    fn of(loops: &[&[TrimChord]]) -> Self {
        let mut trim = Self {
            chords: Vec::new(),
            loops: Vec::with_capacity(loops.len()),
        };
        for l in loops {
            let start = trim.chords.len();
            trim.chords.extend_from_slice(l);
            trim.loops.push(start..trim.chords.len());
        }
        trim
    }

    /// The same loops on the transposed chart ([`TrimChord::transposed`]).
    fn transposed(&self) -> Self {
        Self {
            chords: self.chords.iter().map(TrimChord::transposed).collect(),
            loops: self.loops.clone(),
        }
    }

    /// `cells` loop by loop: the runs of cells whose edges are each loop's.
    /// [`trim_cells`] keeps the chords' order.
    fn runs<'c>(&self, cells: &'c [TrimCell]) -> Vec<&'c [TrimCell]> {
        let at = |edge: usize| cells.partition_point(|c| c.edge < edge);
        (self.loops.iter())
            .map(|l| &cells[at(l.start)..at(l.end)])
            .collect()
    }
}

/// The typed refusal a chart outside the INNER rule's node window
/// earns. The outer rule has a composite arm past its own window; the
/// inner one has none.
const TRIM_NC_WINDOW: &str = "trimmed lane's inner Newton–Cotes window — the chord integrand \
                              has v-degree 3·p_v − 1 and the exact closed rule's INTERVAL \
                              count tops out at 12 (13 nodes), so the inner rule certifies \
                              p_v ≤ 4; the composite arm is the OUTER rule's only";

/// The round's chord polygon: one exact chord per iso edge, and per
/// `General` edge the `m` pieces of its image ([`image_pieces`]), each
/// piece's lune padded by the lesser of two bounds on what it winds: its
/// box by the most it can wind a point ([`ImagePiece::lune_winding`]), and
/// what its arc sweeps ([`ImagePiece::lune_swept`]).
fn trim_cells(chords: &[TrimChord], m: usize) -> Result<Vec<TrimCell>, PropsError> {
    let mut out: Vec<TrimCell> = Vec::new();
    for (edge, c) in chords.iter().enumerate() {
        let Some(img) = &c.piece else {
            out.push(TrimCell::straight(edge, c));
            continue;
        };
        let mut pieces = image_pieces(img, m).map_err(|refusal| match refusal {
            PieceRefusal::Rational => PropsError::QuadratureUnsupported {
                what: "a RATIONAL General trim image reached the trimmed lane — the piece \
                       boxes and the lune's winding bound are the polynomial arc's, and no \
                       shipped producer mints one (general_image_lane interpolates with \
                       unit weights)",
            },
            PieceRefusal::Malformed => PropsError::QuadratureUnsupported {
                what: "a General trim image whose knot algebra refused its Bézier \
                       extraction — a malformed stored net",
            },
        })?;
        // The traversal, not the storage: a half-edge walked backwards
        // presents its image's pieces in reverse and each piece's own
        // polygon reversed, so the polygon below is one closed walk.
        if !c.forward {
            pieces.reverse();
            for piece in &mut pieces {
                piece.reverse();
            }
        }
        // The polygon's SHARED vertices are the caller's `a`/`b`, not
        // the extraction's clamped ends: the two are the same point up
        // to the refinement's rounding, and hulling them together
        // enlarges a hull that already contains the arc (so the
        // convex-hull fact survives) while giving the closure check one
        // bracket per vertex instead of two readings of it.
        let hull2 =
            |x: RPt2, y: RPt2| -> RPt2 { (Interval::hull(x.0, y.0), Interval::hull(x.1, y.1)) };
        if let Some(first) = pieces.first_mut() {
            first.points[0] = hull2(first.points[0], c.a);
        }
        if let Some(last) = pieces.last_mut() {
            let n = last.points.len() - 1;
            last.points[n] = hull2(last.points[n], c.b);
        }
        for piece in pieces {
            let points = &*piece;
            let (a, b) = (vertex(points[0]), vertex(points[points.len() - 1]));
            let boxed = lune_area(points, a, b) * piece.lune_winding();
            let pad = geom_core::interval::min_bound(boxed, piece.lune_swept(a, b));
            out.push(TrimCell {
                edge,
                a,
                b,
                hull: (pad > 0.0).then(|| block_box(points)),
                lune_pad: pad,
                var: polygon_variation(points),
                slack: vertex_slack(points[0]).max(vertex_slack(points[points.len() - 1])),
                iso: false,
                piece: Some(piece),
                lune_f: if pad == 0.0 { 0.0 } else { f64::INFINITY },
            });
        }
    }
    Ok(out)
}

/// The chart integrand `f = ⟨S, S_u×S_v⟩` at one collapse pair.
fn flux_at(
    s: &PatchGrid,
    su: Option<&PatchGrid>,
    sv: Option<&PatchGrid>,
    cu: Collapse<'_>,
    cv: Collapse<'_>,
) -> Interval {
    dot(
        &s.vec(cu, cv),
        &cross(&grid_vec(su, cu, cv), &grid_vec(sv, cu, cv)),
    )
}

/// The area integrand `g = |S_u×S_v|` at one collapse pair.
fn area_at(
    su: Option<&PatchGrid>,
    sv: Option<&PatchGrid>,
    cu: Collapse<'_>,
    cv: Collapse<'_>,
) -> Interval {
    let c = cross(&grid_vec(su, cu, cv), &grid_vec(sv, cu, cv));
    norm(c)
}

/// The area integrand's CELL reading over one chart rectangle: the
/// hull of `g = |S_u×S_v|` and upper bounds on its two partials, all
/// three read over the SAME extent the caller is about to pad with.
///
/// This is [`area_midpoint_taylor`](super::area::area_midpoint_taylor)'s `AreaCell` closure, written for
/// a lane whose cells are not a tensor grid: the rectangle lane hands
/// its rule an `AreaBox` and the rule calls back; the trimmed lane's
/// outer variable is a chord parameter and its inner extent depends on
/// the outer node, so the two cannot share the loop. They share this
/// reading, which is the part the discipline lives in —
/// `|∂_d |c|| ≤ |∂_d c|` is the Lipschitz constant, and a hull over a
/// larger extent is a LOOSER one, never a wrong one.
fn area_cell(
    su: Option<&PatchGrid>,
    sv: Option<&PatchGrid>,
    suu: Option<&PatchGrid>,
    suv: Option<&PatchGrid>,
    svv: Option<&PatchGrid>,
    u: Collapse<'_>,
    v: Collapse<'_>,
) -> (Interval, f64, f64) {
    let h_su = grid_vec(su, u, v);
    let h_sv = grid_vec(sv, u, v);
    let c = cross(&h_su, &h_sv);
    let (d_u, d_v) = normal_partials(
        &h_su,
        &h_sv,
        &grid_vec(suu, u, v),
        &grid_vec(suv, u, v),
        &grid_vec(svv, u, v),
    );
    (norm(c), norm_hi(d_u), norm_hi(d_v))
}

/// **The chart the lane reads**, as everything outside the flux rules
/// reads it: the point, the two tangents, the normal `S_u×S_v` and the
/// flux integrand `f = ⟨S, S_u×S_v⟩` at one collapse pair. Every global
/// sup, lune and gap lever is one of these.
enum Chart {
    Polynomial(Box<PolyChart>),
    Rational(Box<Quotient>),
}

/// A polynomial chart's position grid and its derivative ladder to the
/// second order.
pub(super) struct PolyChart {
    /// The domains of `u` and of `v`.
    domain: [(f64, f64); 2],
    s: PatchGrid,
    su: Option<PatchGrid>,
    sv: Option<PatchGrid>,
    suu: Option<PatchGrid>,
    suv: Option<PatchGrid>,
    svv: Option<PatchGrid>,
}

impl PolyChart {
    /// Its flux integrand.
    pub(super) fn integrand(&self) -> PolyIntegrand<'_> {
        PolyIntegrand::of(
            &self.s,
            [
                self.su.as_ref(),
                self.sv.as_ref(),
                self.suu.as_ref(),
                self.suv.as_ref(),
                self.svv.as_ref(),
            ],
        )
    }

    pub(super) fn of(net: &PatchNet<'_>) -> Self {
        let s = PatchGrid::base(&net.positions());
        let su = s.deriv_u();
        let sv = s.deriv_v();
        let suu = su.as_ref().and_then(PatchGrid::deriv_u);
        let suv = su.as_ref().and_then(PatchGrid::deriv_v);
        let svv = sv.as_ref().and_then(PatchGrid::deriv_v);
        Self {
            domain: [net.knots_u().domain(), net.knots_v().domain()],
            s,
            su,
            sv,
            suu,
            suv,
            svv,
        }
    }
}

/// Whether a call on a face reads its area ([`climb_area`]).
#[derive(Clone, Copy)]
pub(super) enum AreaReads {
    Asked,
    /// The caller hands back a settled one ([`HeldFace`]).
    Held,
}

/// **A rational chart as the rational patch lane states it**
/// ([`rational_patch`](super::rational::rational_patch)):
/// `S = A/w` over the homogeneous net `A = w·P` and the weight net `w`,
/// both polynomial, and `f = N/w³`, `N = ⟨A, A_u×A_v⟩`, whatever the
/// weights. Where `w` is constant along `v` (`exact_v`), `f` is a
/// polynomial in `v` over a function of `u` alone, and the inner rule
/// stays exact on `N`; elsewhere the inner rule is composite
/// ([`QuotientIntegrand`]).
///
/// The area element's range and slopes are the rational lane's own
/// statement of them ([`MeasureCells`]), read per hull block
/// ([`QuotientBlocks`]); the flux rule's reads ([`QuotientIntegrand`])
/// and the point, tangent and normal reads below are the quotient rule
/// over interval enclosures of `A`, `w` and their partials, sound over
/// any collapse because each is a pointwise identity.
pub(super) struct Quotient {
    a: PatchGrid,
    au: Option<PatchGrid>,
    av: Option<PatchGrid>,
    w: PatchGrid,
    auu: Option<PatchGrid>,
    auv: Option<PatchGrid>,
    avv: Option<PatchGrid>,
    auvv: Option<PatchGrid>,
    avvv: Option<PatchGrid>,
    wu: Option<PatchGrid>,
    wuu: Option<PatchGrid>,
    wv: Option<PatchGrid>,
    wvv: Option<PatchGrid>,
    /// Whether the weights are constant along every `v` row
    /// ([`PatchNet::weights_constant_along_v`]), the exact inner rule's
    /// hypothesis, and the rule's window holds the chart's `v`-degree.
    exact_v: bool,
    /// The `v` spans the trim column `[v₀, top of the trim box]` meets:
    /// the legs of a column, at most.
    column_spans: usize,
    breaks: (Vec<f64>, Vec<f64>),
    /// The domains of `u` and of `v`.
    domain: [(f64, f64); 2],
    /// The area rule's reads; `None` where the caller holds the area.
    blocks: Option<QuotientBlocks>,
}

impl Quotient {
    /// The quotient statement of `net` over the column the trim box
    /// `tb_u × tb_v` stands on (the chart's lowest `v` up to the box).
    pub(super) fn of(
        net: &PatchNet<'_>,
        tb_u: Interval,
        tb_v: Interval,
        reads: AreaReads,
    ) -> Result<Self, PropsError> {
        // Exact `f64` structure (C6), as the rational patch lane reads
        // it: the hull facts need strictly positive weights, and the
        // exact inner rule needs them constant along every `v` row; a
        // net whose weights are equal along `v` only to rounding takes
        // the composite inner rule.
        net.weights_positive()?;
        let exact_v =
            net.weights_constant_along_v() && exact_inner(net.knots_v().degree()).is_some();
        let a = PatchGrid::base(&net.homogeneous());
        let w = PatchGrid::base(&net.weight_net());
        let (du, dv) = (net.knots_u().domain(), net.knots_v().domain());
        // The trim box's ends only choose where the blocks lie: each
        // block is read over its own cell, and a region the blocks do not
        // cover reads refused (`QuotientBlocks::area_over`), so a refused
        // box covers the chart whole, and moves nothing a block encloses.
        let rect = PatchRect::new((
            certified_lo(tb_u).max(du.0),
            certified_hi(tb_u).min(du.1),
            dv.0,
            certified_hi(tb_v).min(dv.1),
        ))?;
        let (au, av) = (a.deriv_u(), a.deriv_v());
        let (wu, wv) = (w.deriv_u(), w.deriv_v());
        let auv = au.as_ref().and_then(PatchGrid::deriv_v);
        let avv = av.as_ref().and_then(PatchGrid::deriv_v);
        // The composite inner rule's `f_vv` reads `N_vv`, and with it
        // the third `v` partials of `A`; the exact rule reads none.
        let (auvv, avvv) = if exact_v {
            (None, None)
        } else {
            (
                auv.as_ref().and_then(PatchGrid::deriv_v),
                avv.as_ref().and_then(PatchGrid::deriv_v),
            )
        };
        Ok(Self {
            auu: au.as_ref().and_then(PatchGrid::deriv_u),
            wuu: wu.as_ref().and_then(PatchGrid::deriv_u),
            wvv: wv.as_ref().and_then(PatchGrid::deriv_v),
            auv,
            avv,
            auvv,
            avvv,
            au,
            av,
            wu,
            wv,
            exact_v,
            column_spans: column_spans(net.knots_v(), tb_v),
            a,
            w,
            domain: [du, dv],
            breaks: (
                net.knots_u().breakpoints().collect(),
                net.knots_v().breakpoints().collect(),
            ),
            blocks: match reads {
                AreaReads::Asked => Some(QuotientBlocks::build(net, rect)?),
                AreaReads::Held => None,
            },
        })
    }

    fn weight(&self, u: Collapse<'_>, v: Collapse<'_>) -> Interval {
        self.w.channel(0, u, v)
    }

    /// [`QuotientBlocks::area_over`].
    fn area_over(&self, u: ParamRange, v: ParamRange) -> (Interval, f64, f64) {
        let Some(blocks) = &self.blocks else {
            unreachable!("the area of a face that holds it is not read")
        };
        blocks.area_over(u, v)
    }

    /// `|S_u×S_v|` along the column at `u`, as [`Chart::normal`] reads
    /// it at a point, with the u collapse taken once per column: every
    /// point the area rule reads under one sub-chord shares its `u`.
    fn area_column(&self, u: f64) -> impl Fn(f64) -> Interval + '_ {
        let grids = [
            Some(&self.a),
            self.au.as_ref(),
            self.av.as_ref(),
            Some(&self.w),
            self.wu.as_ref(),
            self.wv.as_ref(),
        ];
        let at = grid_column(grids, Collapse::At(u));
        move |v| {
            let [a, au, av, w, wu, wv] = at(Collapse::At(v));
            let (w, wu, wv) = (w[0], wu[0], wv[0]);
            let (base, ta, tb) = (cross(&au, &av), cross(&au, &a), cross(&a, &av));
            let w3 = w.powi(3);
            let n: RVec3 = core::array::from_fn(|k| (w * base[k] - wv * ta[k] - wu * tb[k]) / w3);
            norm(n)
        }
    }

    /// `N = ⟨A, A_u×A_v⟩`, the flux numerator over `w³`.
    fn numerator(&self, u: Collapse<'_>, v: Collapse<'_>) -> Interval {
        flux_at(&self.a, self.au.as_ref(), self.av.as_ref(), u, v)
    }

    /// Its flux integrand, the quotient rule over the homogeneous net's.
    pub(super) fn integrand(&self) -> QuotientIntegrand<'_> {
        QuotientIntegrand {
            homogeneous: PolyIntegrand::of(
                &self.a,
                [
                    self.au.as_ref(),
                    self.av.as_ref(),
                    self.auu.as_ref(),
                    self.auv.as_ref(),
                    self.avv.as_ref(),
                ],
            ),
            q: self,
            v0: self.breaks.1[0],
        }
    }

    /// `f = N/w³` ([`Self::over`]).
    fn flux(&self, u: Collapse<'_>, v: Collapse<'_>) -> Interval {
        self.over(u, v, |u, v| {
            [self.numerator(u, v) / self.weight(u, v).powi(3)]
        })[0]
    }

    /// `A`, `A_u`, `A_v`, `w` and `(w_u, w_v)` at one collapse pair.
    fn jet(
        &self,
        u: Collapse<'_>,
        v: Collapse<'_>,
    ) -> (RVec3, RVec3, RVec3, Interval, (Interval, Interval)) {
        (
            self.a.vec(u, v),
            grid_vec(self.au.as_ref(), u, v),
            grid_vec(self.av.as_ref(), u, v),
            self.weight(u, v),
            (
                grid_vec(self.wu.as_ref(), u, v)[0],
                grid_vec(self.wv.as_ref(), u, v)[0],
            ),
        )
    }

    /// `read` at `u × v`, each `Over` side read span by span at its
    /// enclosed parameter ([`Collapse::AtSpan`]) and the readings
    /// hulled. A range hull is the control net's, span-granular, and the
    /// quotient rule's dependency widens it past use; the de Boor
    /// enclosure at an interval narrows with the interval.
    fn over<const N: usize>(
        &self,
        u: Collapse<'_>,
        v: Collapse<'_>,
        read: impl Fn(Collapse<'_>, Collapse<'_>) -> [Interval; N],
    ) -> [Interval; N] {
        let (us, vs) = (span_reads(&self.breaks.0, u), span_reads(&self.breaks.1, v));
        let mut out: Option<[Interval; N]> = None;
        for su in &us {
            for sv in &vs {
                let got = read(su.collapse(), sv.collapse());
                out = Some(match out {
                    None => got,
                    Some(h) => core::array::from_fn(|k| Interval::hull(h[k], got[k])),
                });
            }
        }
        out.unwrap_or([Interval::refused(); N])
    }
}

/// One side of a [`Quotient::over`] read: the collapse as given, or one
/// span's part of an `Over` range.
enum SpanRead<'a> {
    Given(Collapse<'a>),
    Span { mid: f64, t: Interval },
}

impl SpanRead<'_> {
    fn collapse(&self) -> Collapse<'_> {
        match self {
            Self::Given(c) => *c,
            Self::Span { mid, t } => Collapse::AtSpan { mid: *mid, t },
        }
    }
}

/// An `Over` range, clamped to the domain, cut at the interior
/// breakpoints of `breaks` into one read per span it meets (a point range on a breakpoint reads both
/// spans beside it); any other collapse as given.
fn span_reads<'a>(breaks: &[f64], c: Collapse<'a>) -> Vec<SpanRead<'a>> {
    let Collapse::Over(range) = c else {
        return vec![SpanRead::Given(c)];
    };
    let n = breaks.len();
    // The range on the domain: the chart is the span polynomials there
    // and nothing past it, as a range hull reads it (a band an ulp past
    // the domain's end is the rounding of a chord's own reading).
    let hi = range.end().clamp(breaks[0], breaks[n - 1]);
    let lo = range.start().clamp(breaks[0], hi);
    let mut cuts = vec![lo];
    cuts.extend(
        breaks[1..n - 1]
            .iter()
            .copied()
            .filter(|&k| lo < k && k < hi),
    );
    cuts.push(hi);
    let mut out = Vec::new();
    for w in cuts.windows(2) {
        if w[0] < w[1] {
            out.push(SpanRead::Span {
                mid: cell_locator(w[0], w[1]),
                t: Interval::from_bounds(w[0], w[1]),
            });
        }
    }
    if out.is_empty() {
        for w in breaks.windows(2) {
            if w[0] <= lo && lo <= w[1] {
                out.push(SpanRead::Span {
                    mid: geom::mid_param(w[0], w[1]),
                    t: pt(lo),
                });
            }
        }
    }
    out
}

impl Chart {
    fn of(
        net: &PatchNet<'_>,
        (tb_u, tb_v): (Interval, Interval),
        reads: AreaReads,
    ) -> Result<Self, PropsError> {
        if net.is_rational() {
            Ok(Self::Rational(Box::new(Quotient::of(
                net, tb_u, tb_v, reads,
            )?)))
        } else {
            Ok(Self::Polynomial(Box::new(PolyChart::of(net))))
        }
    }

    /// The chart's two domains, `u`'s and `v`'s.
    fn domain(&self) -> [(f64, f64); 2] {
        match self {
            Self::Polynomial(c) => c.domain,
            Self::Rational(q) => q.domain,
        }
    }

    fn point(&self, u: Collapse<'_>, v: Collapse<'_>) -> RVec3 {
        match self {
            Self::Polynomial(c) => c.s.vec(u, v),
            Self::Rational(q) => q.over(u, v, |u, v| {
                let (a, _, _, w, _) = q.jet(u, v);
                a.map(|x| x / w)
            }),
        }
    }

    /// `(S_u, S_v)`; on the rational chart `S_u = (A_u − S·w_u)/w` and
    /// `S_v = (A_v − S·w_v)/w`.
    fn tangents(&self, u: Collapse<'_>, v: Collapse<'_>) -> (RVec3, RVec3) {
        match self {
            Self::Polynomial(c) => (grid_vec(c.su.as_ref(), u, v), grid_vec(c.sv.as_ref(), u, v)),
            Self::Rational(q) => {
                let t: [Interval; 6] = q.over(u, v, |u, v| {
                    let (a, au, av, w, (wu, wv)) = q.jet(u, v);
                    core::array::from_fn(|k| {
                        if k < 3 {
                            (au[k] - a[k] / w * wu) / w
                        } else {
                            (av[k - 3] - a[k - 3] / w * wv) / w
                        }
                    })
                });
                ([t[0], t[1], t[2]], [t[3], t[4], t[5]])
            }
        }
    }

    /// `S_u×S_v`; on the rational chart
    /// `(w·A_u×A_v − w_v·A_u×A − w_u·A×A_v)/w³`.
    fn normal(&self, u: Collapse<'_>, v: Collapse<'_>) -> RVec3 {
        match self {
            Self::Polynomial(c) => cross(
                &grid_vec(c.su.as_ref(), u, v),
                &grid_vec(c.sv.as_ref(), u, v),
            ),
            Self::Rational(q) => q.over(u, v, |u, v| {
                let (a, au, av, w, (wu, wv)) = q.jet(u, v);
                let (base, ta, tb) = (cross(&au, &av), cross(&au, &a), cross(&a, &av));
                let w3 = w.powi(3);
                core::array::from_fn(|k| (w * base[k] - wv * ta[k] - wu * tb[k]) / w3)
            }),
        }
    }

    /// `f = ⟨S, S_u×S_v⟩`; on the rational chart `N/w³`.
    fn flux(&self, u: Collapse<'_>, v: Collapse<'_>) -> Interval {
        match self {
            Self::Polynomial(c) => flux_at(&c.s, c.su.as_ref(), c.sv.as_ref(), u, v),
            Self::Rational(q) => q.flux(u, v),
        }
    }
}

/// **The quotient statement's area reads** over the trim column: the
/// area element's range and slope bounds on the knot-aligned hull blocks ([`HULL_BLOCKS_PER_SPAN`] per span, as the
/// rational patch lane takes them), read once at face entry. A read over
/// a region hulls every block the region meets; a region outside the
/// blocks has no reading.
struct QuotientBlocks {
    edges_u: Vec<f64>,
    edges_v: Vec<f64>,
    /// `(sup|∂_u(S_u×S_v)|, sup|∂_v(S_u×S_v)|, hull|S_u×S_v|)` per block.
    area: Vec<(f64, f64, Interval)>,
}

impl QuotientBlocks {
    fn build(net: &PatchNet<'_>, rect: PatchRect) -> Result<Self, PropsError> {
        let (u0, u1, v0, v1) = rect.corners();
        let (kv_u, kv_v) = (net.knots_u(), net.knots_v());
        let measure = MeasureCells::build(net, rect)?;
        let edges_u = knot_aligned_cuts(u0, u1, HULL_BLOCKS_PER_SPAN, kv_u.knots());
        let edges_v = knot_aligned_cuts(v0, v1, HULL_BLOCKS_PER_SPAN, kv_v.knots());
        let (cells_u, cells_v) = (span_cells(kv_u, &edges_u)?, span_cells(kv_v, &edges_v)?);
        let area = measure.area_bounds(&cells_u, &cells_v)?;
        Ok(Self {
            edges_u,
            edges_v,
            area,
        })
    }

    /// The blocks of `edges` that `[lo, hi]` meets, closed at both
    /// ends; `None` when the range leaves the blocks.
    fn meeting(edges: &[f64], lo: f64, hi: f64) -> Option<core::ops::Range<usize>> {
        let n = edges.len() - 1;
        if !(lo >= edges[0] && hi <= edges[n] && lo <= hi) {
            return None;
        }
        let first = (0..n).find(|&i| edges[i + 1] >= lo)?;
        let last = (first..n).rev().find(|&i| edges[i] <= hi)?;
        Some(first..last + 1)
    }

    /// The area element's reading over the region `u × v`, as
    /// [`area_cell`] answers it: `hull|S_u×S_v|` and the two slope
    /// bounds, over every block the region meets.
    fn area_over(&self, u: ParamRange, v: ParamRange) -> (Interval, f64, f64) {
        let nbv = self.edges_v.len() - 1;
        let (Some(us), Some(vs)) = (
            Self::meeting(&self.edges_u, u.start(), u.end()),
            Self::meeting(&self.edges_v, v.start(), v.end()),
        ) else {
            return (Interval::refused(), f64::INFINITY, f64::INFINITY);
        };
        let mut out: Option<(Interval, f64, f64)> = None;
        for i in us {
            for j in vs.clone() {
                let (g_u, g_v, g) = self.area[i * nbv + j];
                out = Some(match out {
                    None => (g, g_u, g_v),
                    Some((h, a, b)) => (Interval::hull(h, g), a.max(g_u), b.max(g_v)),
                });
            }
        }
        out.unwrap_or((Interval::refused(), f64::INFINITY, f64::INFINITY))
    }
}

/// One chord `v = ℓ(u)` of the polygon, as both outer rules read it: a
/// chord with `u_a = u_b` carries no `du` and is no chord here.
struct Chord {
    a: (f64, f64),
    b: (f64, f64),
    slope: Interval,
}

/// How a chord's cuts meet a crossing of a `v`-knot, whose `u` is a
/// certified bracket.
#[derive(Clone, Copy)]
enum CrossingCut {
    /// One cut at the bracket's midpoint; the triangle the definite cut
    /// leaves between the knot and `ℓ` is the SLIVER pad's.
    Midpoint,
    /// Cuts at both ends of the bracket, which then lies between them as
    /// a GAP: outside it `ℓ` provably stays in one span.
    Bracket,
}

/// A chord's cut list, ascending, and the brackets its crossings left.
struct ChordCuts {
    cuts: Vec<f64>,
    /// The crossing brackets cut at both ends.
    gaps: Vec<(f64, f64)>,
}

impl Chord {
    fn of(c: &TrimCell) -> Option<Self> {
        Self::between(c.a, c.b)
    }

    /// The chord from `a` to `b`, `None` where it carries no `du`.
    fn between(a: (f64, f64), b: (f64, f64)) -> Option<Self> {
        let ((ua, va), (ub, vb)) = (a, b);
        (ua != ub).then(|| Self {
            a,
            b,
            slope: (pt(vb) - pt(va)) / (pt(ub) - pt(ua)),
        })
    }

    /// Whether the chord is the line `v = v₀` itself: both its ends exactly
    /// there. An end off it by any rounding is another chord.
    fn stands_on(&self, v0: f64) -> bool {
        self.a.1 == v0 && self.b.1 == v0
    }

    fn ell(&self, u: Interval) -> Interval {
        pt(self.a.1) + (u - pt(self.a.0)) * self.slope
    }

    /// `∫_{u_a}^{u_b}` from the integral over the ascending cuts.
    fn oriented(&self, ascending: Interval) -> Interval {
        if self.b.0 > self.a.0 {
            ascending
        } else {
            -ascending
        }
    }

    /// **The cuts**: the chord's own ends, the chart's `u`-knots, `n − 1`
    /// evenly spaced points, and its `v`-knot crossings under `policy`.
    /// `None` when a crossing's bracket does not certify under
    /// [`CrossingCut::Bracket`].
    ///
    /// A cut is what makes either rule's argument true: between cuts the
    /// chart is one polynomial in `u` AND `ℓ(u)` stays in one `v` span
    /// (up to a midpoint cut's sliver), so `G_f(u, ℓ(u))` is one
    /// polynomial of degree `3p_u + 3p_v − 1`.
    ///
    /// EVERY knot and crossing cut is mandatory, and nothing may drop
    /// one: a dropped cut leaves a piece straddling a knot by the width
    /// of whatever guard dropped it, with no term paying for it. That is
    /// the invariant [`knot_aligned_cuts`] states in capitals for its own
    /// mandatory set; this list applies none of that function's SLIVER
    /// guard. A hairline piece is the safe outcome, and a piece of zero
    /// width is removed by the dedup.
    fn cuts(
        &self,
        ubreaks: &[f64],
        vbreaks: &[f64],
        n: usize,
        policy: CrossingCut,
    ) -> Option<ChordCuts> {
        let (ua, ub) = (self.a.0, self.b.0);
        let (lo, hi) = (ua.min(ub), ua.max(ub));
        let mut cuts = vec![lo, hi];
        let mut gaps = Vec::new();
        cuts.extend(knots_inside(ubreaks, lo, hi));
        for j in 1..n {
            #[allow(clippy::cast_precision_loss)]
            let t = lo + (hi - lo) * (j as f64 / n as f64);
            if t > lo && t < hi {
                cuts.push(t);
            }
        }
        for us in self.crossings(vbreaks) {
            match policy {
                CrossingCut::Midpoint => {
                    let m = mid(us);
                    if m > lo && m < hi {
                        cuts.push(m);
                    }
                }
                CrossingCut::Bracket => {
                    let us = us.ends()?;
                    let (g0, g1) = (us.lo().max(lo), us.hi().min(hi));
                    if g0 <= g1 {
                        cuts.extend([g0, g1]);
                        gaps.push((g0, g1));
                    }
                }
            }
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        Some(ChordCuts { cuts, gaps })
    }

    /// The `u` bracket where the chord crosses each `v`-knot strictly
    /// between its ends.
    fn crossings<'b>(&self, vbreaks: &'b [f64]) -> impl Iterator<Item = Interval> + 'b {
        let ((ua, va), (ub, vb)) = (self.a, self.b);
        let (du, dv) = (pt(ub) - pt(ua), pt(vb) - pt(va));
        vbreaks
            .iter()
            .copied()
            .filter(move |&k| k > va.min(vb) && k < va.max(vb))
            .map(move |k| pt(ua) + (pt(k) - pt(va)) * du / dv)
    }

    /// `Σ w²·|ℓ′|` over the midpoint cuts, what a definite cut leaves
    /// unread: the mismatch at each is the triangle
    /// `{u ∈ bracket, v between the knot and ℓ(u)}`, of chart area at
    /// most `½·w²·|ℓ′|` on each side of the cut. Zero under
    /// [`CrossingCut::Bracket`], which cuts at both ends of the bracket.
    fn sliver(&self, vbreaks: &[f64], policy: CrossingCut) -> f64 {
        let ((ua, va), (ub, vb)) = (self.a, self.b);
        let (lo, hi) = (ua.min(ub), ua.max(ub));
        match policy {
            CrossingCut::Bracket => 0.0,
            CrossingCut::Midpoint => {
                let slope = ((pt(vb) - pt(va)) / (pt(ub) - pt(ua))).mag();
                self.crossings(vbreaks)
                    .filter(|us| {
                        let m = mid(*us);
                        m > lo && m < hi
                    })
                    .map(|us| us.width().powi(2) * slope)
                    .sum()
            }
        }
    }
}

/// The `v` cells one piece's column crosses: the complete spans `below`
/// the located cell `[v_k, v_{k+1}]`, each `(lo, hi, locator)`, and the
/// located cell's own start and locator.
struct Column {
    below: Vec<(f64, f64, f64)>,
    vk: f64,
    mid_v: f64,
}

impl Column {
    fn under(vbreaks: &[f64], (vk, vk1): (f64, f64)) -> Self {
        Self {
            below: vbreaks
                .windows(2)
                .filter(|b| b[1] > b[0] && b[1] <= vk)
                .map(|b| (b[0], b[1], cell_locator(b[0], b[1])))
                .collect(),
            vk,
            mid_v: cell_locator(vk, vk1),
        }
    }
}

/// `∫_{v₀}^{top} g(s) ds` for an integrand read through a `v` collapse,
/// by the inner closed Newton–Cotes rule `wv`: the column's complete
/// spans, then `[v_k, top]` on the located cell's polynomial. Exact per
/// span for a polynomial of degree `≤ m_v` there (`f` and its
/// `u`-partials have `v`-degree `3p_v − 1`), so at a point parameter the
/// enclosure's width is the ring's, and at an enclosed one it holds the
/// integral for every parameter and top in their brackets.
fn column_integral(
    wv: &[Interval],
    column: &Column,
    top: Interval,
    integrand: &dyn Fn(Collapse<'_>) -> Interval,
) -> Interval {
    column_integrals(wv, column, top, &|cv| [integrand(cv)])[0]
}

/// [`column_integral`] of several integrands read at the same nodes.
fn column_integrals<const N: usize>(
    wv: &[Interval],
    column: &Column,
    top: Interval,
    integrand: &dyn Fn(Collapse<'_>) -> [Interval; N],
) -> [Interval; N] {
    let mv = wv.len() - 1;
    let mut inner = [Interval::zero(); N];
    let mut leg = |lo: Interval, hi: Interval, locator: f64| {
        let sc = hi - lo;
        let mut row = [Interval::zero(); N];
        for (k, wv_k) in wv.iter().enumerate() {
            #[allow(clippy::cast_precision_loss)]
            let v_k = lo + sc * (pt(k as f64) / pt(mv as f64));
            let cv = Collapse::AtSpan {
                mid: locator,
                t: &v_k,
            };
            let read = integrand(cv);
            for (r, x) in row.iter_mut().zip(read) {
                *r = *r + *wv_k * x;
            }
        }
        for (i, r) in inner.iter_mut().zip(row) {
            *i = *i + sc * r;
        }
    };
    for (lo, hi, locator) in column_legs(column, top) {
        leg(lo, hi, locator);
    }
    inner
}

/// **The inner `v` rule** a round reads its columns with: the closed
/// Newton–Cotes weights `nc`, exact per span on a polynomial column
/// ([`column_integral`]), and the pieces per span of the composite rule
/// a quotient whose weights vary along `v` takes instead
/// ([`column_midpoint`]), where `nc` is empty.
struct InnerRule<'a> {
    nc: &'a [Interval],
    pieces: usize,
}

/// The column's legs, `(lo, hi, locator)`: its complete spans, then
/// `[v_k, top]` on the located cell's polynomial.
fn column_legs(column: &Column, top: Interval) -> impl Iterator<Item = (Interval, Interval, f64)> {
    column
        .below
        .iter()
        .map(|&(c0, c1, cm)| (pt(c0), pt(c1), cm))
        .chain(core::iter::once((pt(column.vk), top, column.mid_v)))
}

/// Each leg of the column cut into `pieces` equal cells, `read` handed
/// a cell's width `h`, its midpoint and its extent, each as a collapse on
/// the leg's polynomial, and the readings summed. A leg's ends are
/// brackets (a chord's top), so every cell's are too, and each reading
/// holds for every top in its bracket.
fn column_cells<const N: usize>(
    column: &Column,
    top: Interval,
    pieces: usize,
    read: &dyn Fn(Interval, Collapse<'_>, Collapse<'_>) -> [Interval; N],
) -> [Interval; N] {
    let mut out = [Interval::zero(); N];
    #[allow(clippy::cast_precision_loss)]
    let n = pt(pieces as f64);
    for (lo, hi, locator) in column_legs(column, top) {
        let sc = hi - lo;
        let h = sc / n;
        for k in 0..pieces {
            #[allow(clippy::cast_precision_loss)]
            let at = |x: f64| lo + sc * (pt(x) / n);
            #[allow(clippy::cast_precision_loss)]
            let (a, b, m) = (at(k as f64), at((k + 1) as f64), at(k as f64 + 0.5));
            let extent = Interval::hull(a, b);
            let got = read(
                h,
                Collapse::AtSpan {
                    mid: locator,
                    t: &m,
                },
                Collapse::AtSpan {
                    mid: locator,
                    t: &extent,
                },
            );
            for (o, g) in out.iter_mut().zip(got) {
                *o = *o + g;
            }
        }
    }
    out
}

/// `∫_{v₀}^{top} g` by the **composite midpoint rule** on each leg's
/// `pieces` cells, `(Σ h·g(m), Σ (h³/24)·g_vv)`: per cell
/// `∫ g = h·g(m) + (h³/24)·g_vv(η)` for some `η` in the cell, the
/// midpoint rule's Peano kernel being non-negative, so the second
/// reading over the cell's extent encloses the remainder. `g` is smooth
/// on a cell, every leg lying in one `v` span.
fn column_midpoint(
    column: &Column,
    top: Interval,
    pieces: usize,
    g: &dyn Fn(Collapse<'_>) -> Interval,
    g_vv: &dyn Fn(Collapse<'_>) -> Interval,
) -> (Interval, Interval) {
    let [value, remainder] = column_cells(column, top, pieces, &|h, m, cell| {
        [h * g(m), h.sqr() * h / pt(24.0) * g_vv(cell)]
    });
    (value, remainder)
}

/// An enclosure of `∫_{v₀}^{top} g` by the mean value on each cell,
/// `Σ h·hull(g)` over the cell's extent.
fn column_mean(
    column: &Column,
    top: Interval,
    pieces: usize,
    g: &dyn Fn(Collapse<'_>) -> Interval,
) -> Interval {
    column_cells(column, top, pieces, &|h, _, cell| [h * g(cell)])[0]
}

/// The grids the composite rule's remainder reads beyond the
/// integrand's: the chart's second partials, and the two third partials
/// `f_uu` needs, derived here so that every `None` is [`PatchGrid`]'s
/// own "identically zero away from knots" and never "not built".
pub(super) struct Curvature<'g> {
    suu: Option<&'g PatchGrid>,
    suv: Option<&'g PatchGrid>,
    svv: Option<&'g PatchGrid>,
    suuu: Option<PatchGrid>,
    suuv: Option<PatchGrid>,
}

impl<'g> Curvature<'g> {
    pub(super) fn of(
        suu: Option<&'g PatchGrid>,
        suv: Option<&'g PatchGrid>,
        svv: Option<&'g PatchGrid>,
    ) -> Self {
        Self {
            suu,
            suv,
            svv,
            suuu: suu.and_then(PatchGrid::deriv_u),
            suuv: suu.and_then(PatchGrid::deriv_v),
        }
    }
}

/// **The trimmed lane's outer `u` rule**, chosen once at face entry: the
/// rational arm on a rational chart, and otherwise by whether the exact
/// rule's weights exist for the chord integrand's degree
/// `3p_u + 3p_v − 1`.
pub(super) enum OuterRule<'g> {
    /// Closed Newton–Cotes weights of that order, on the chart they
    /// integrate: exact on a piece.
    Exact(Vec<Interval>, &'g PolyChart),
    /// The composite midpoint rule with its certified remainder.
    Composite(Box<PolyIntegrand<'g>>),
    /// The composite midpoint rule on a rational chart's quotient.
    Rational(Box<QuotientIntegrand<'g>>),
}

impl OuterRule<'_> {
    /// Weight of one cell of this rule at round `round`, in
    /// [`KERNEL_QUESTION_WORK`](super::run::KERNEL_QUESTION_WORK)'s unit:
    /// on a quotient whose weights vary along `v`, the composite inner
    /// rule's cells ([`Self::inner_pieces`] per leg, a leg per `v` span
    /// the trim column meets) at [`w_trimmed_rational_inner`] each, on top
    /// of the piece's own reads.
    fn weight(&self, (p_u, p_v): (usize, usize), round: usize) -> usize {
        match self {
            Self::Exact(..) => w_trimmed(p_u, p_v),
            Self::Composite(_) => w_trimmed_composite(p_u, p_v),
            Self::Rational(q) if q.q.exact_v => w_trimmed_rational(p_u, p_v),
            Self::Rational(q) => {
                w_trimmed_rational(p_u, p_v)
                    + w_trimmed_rational_inner(p_u, p_v)
                        * q.q.column_spans
                        * self.inner_pieces(round)
            }
        }
    }

    /// The composite inner rule's cells per leg at round `round`
    /// ([`INNER_INIT_PIECES`], doubling per round); one on an arm whose
    /// inner rule is exact.
    fn inner_pieces(&self, round: usize) -> usize {
        match self {
            Self::Rational(q) if !q.q.exact_v => INNER_INIT_PIECES << round,
            _ => 1,
        }
    }

    /// The pieces a straight chord left to the rounds ([`Along`]) is
    /// integrated in at a round of `pieces` pieces per `General` image: one
    /// exact chord, or as many as an image has.
    fn iso_pieces(&self, pieces: usize) -> usize {
        match self {
            Self::Exact(..) => 1,
            Self::Composite(_) | Self::Rational(_) => pieces,
        }
    }

    /// The work of round `round` on a chart of bidegree `(p_u, p_v)`
    /// whose loop has `images` `General` images and leaves the rounds `isos`
    /// straight chords, at
    /// the rule's weight. An image costs the round's pieces, however many
    /// knots it is stored with ([`image_cuts`]), and an iso chord its own
    /// ([`Self::iso_pieces`]).
    pub(super) fn round_cost(
        &self,
        degrees: (usize, usize),
        images: usize,
        isos: usize,
        round: usize,
    ) -> usize {
        let pieces = IMAGE_INIT_PIECES << round;
        self.weight(degrees, round) * (images * pieces + isos * self.iso_pieces(pieces))
    }

    /// **The integral along a chord on which `v` stands still**, from its
    /// lower `u` to its higher: `G_f(u, v) = ∫_{v₀}^{v} f(u, s) ds` is then a
    /// function of `u` alone, on each `u` span the polynomial `∫ N ds` over
    /// `w(u)³` (over one on a polynomial chart). Its Bernstein row is formed
    /// by products of the chart's own rows and integrated by its
    /// series ([`Strip`]), so the reading is the same at every
    /// round, and what it is wide by is the rows' rounding.
    ///
    /// **Ends that differ in `v` by rounding** ([`ROUNDED`]), as a corner
    /// clipped a float off a rim leaves them, are read at the first one's
    /// `v`, and the sliver between that line and the chord is charged by the
    /// first-order bound, its area times `sup|f|` over the box that holds it.
    ///
    /// **Ends that differ in `u` by no more** are a side on which `u` stands
    /// still, tilted by a rounding, whose integral is bounded by its `du`
    /// times the tallest column's height times `sup|f|`.
    ///
    /// `None` where this does not hold or does not settle, and the chord
    /// takes the round's pieces: on the exact arm, which has a rule of its
    /// own; on weights that vary along `v`; on a chord that rises by more;
    /// and where the series refuses or a box of `f` does. Beside the answer,
    /// the work that finding it took, spent either way: a span's rows at a
    /// piece of the round's rule, near which they come (a third to 1.6 of
    /// it, measured in release, bidegrees (1, 1) to (9, 3)), and the panels of
    /// its series.
    fn along(
        &self,
        (kv_u, kv_v): (&KnotVector, &KnotVector),
        chord: &Chord,
    ) -> (Option<Interval>, usize) {
        let mut spent = 0;
        let read = self.read_along((kv_u, kv_v), chord, &mut spent);
        (read, spent)
    }

    /// [`Self::along`], what it takes counted in `spent`.
    fn read_along(
        &self,
        (kv_u, kv_v): (&KnotVector, &KnotVector),
        chord: &Chord,
        spent: &mut usize,
    ) -> Option<Interval> {
        let f: &dyn PieceIntegrand = match self {
            Self::Exact(..) => return None,
            Self::Composite(f) => &**f,
            Self::Rational(f) => &**f,
        };
        let (v, end) = (chord.a.1, chord.b.1);
        let (v_lo, v_hi) = kv_v.domain();
        // How far apart `a` and `b` are, where that is a rounding.
        let still = |a: f64, b: f64, (lo, hi): (f64, f64)| {
            let apart = (pt(b) - pt(a)).mag();
            (apart <= ROUNDED * (hi - lo)).then_some(apart)
        };
        let most = |u: ParamRange, v: ParamRange| f.f(Collapse::Over(u), Collapse::Over(v)).mag();
        if let Some(du) = still(chord.a.0, chord.b.0, kv_u.domain()) {
            *spent += self.weight((kv_u.degree(), kv_v.degree()), 0);
            // The columns run from `v₀`, which an end may stand below.
            let (low, top) = (v_lo.min(v).min(end), v_lo.max(v).max(end));
            let column = ParamRange::new(low, top)?;
            let across = ParamRange::spanning(chord.a.0, chord.b.0)?;
            let height = certified_hi(pt(top) - pt(low));
            let bound = widen(Interval::zero(), du * height * most(across, column));
            return bound.is_certified().then_some(bound);
        }
        let rise = still(v, end, (v_lo, v_hi))?;
        let sliver = ParamRange::spanning(v, end)?;
        let (poly, quotient) = match self {
            Self::Exact(..) => return None,
            Self::Composite(f) => (&**f, None),
            Self::Rational(f) if f.q.exact_v => (&f.homogeneous, Some(f)),
            Self::Rational(_) => return None,
        };
        let nc = exact_inner(kv_v.degree())?;
        let vbreaks: Vec<f64> = kv_v.breakpoints().collect();
        if chord.stands_on(vbreaks[0]) {
            return Some(Interval::zero());
        }
        let column = Column::under(&vbreaks, cell_of(&vbreaks, v));
        let ends = (chord.a.0.min(chord.b.0), chord.a.0.max(chord.b.0));
        let ubreaks: Vec<f64> = kv_u.breakpoints().collect();
        let spans: Vec<SpanPart> = range_spans(kv_u.knots(), ends.0, ends.1)
            .into_iter()
            // By its low end: a part one float long has no middle, and the
            // one that ends on a knot would be given the span above it.
            .map(|part| SpanPart {
                span: cell_of(&ubreaks, part.0),
                part,
            })
            .collect();
        let whole = (spans.first()?.span.0, spans.last()?.span.1);
        *spent += spans.len() * self.weight((kv_u.degree(), kv_v.degree()), 0);
        let strip = Strip {
            position: poly.s,
            slope_v: poly.sv,
            weight: quotient.map(|f| (&f.q.w, f.v0)),
        };
        let mut panels = 0;
        let read = strip.integrals(
            (whole, &spans),
            &nc,
            column_legs(&column, pt(v)),
            &mut panels,
        );
        *spent += panels * series::W_PANEL;
        let mut total = Interval::zero();
        for (s, read) in spans.iter().zip(read?) {
            let (p, q) = s.part;
            total = total + read;
            if rise > 0.0 {
                let most = most(ParamRange::new(p, q)?, sliver);
                total = widen(total, certified_hi(pt(q) - pt(p)) * rise * most);
            }
        }
        total.is_certified().then_some(total)
    }

    /// Whether the pieces of the trim's images are read along arcs beside them
    /// ([`Columns`]): on the composite rule, and on a rational chart whose
    /// weights stand still along `v`. The exact rule reads their chords.
    fn reads_arcs(&self) -> bool {
        match self {
            Self::Exact(..) => false,
            Self::Composite(_) => true,
            Self::Rational(q) => q.q.exact_v,
        }
    }

    fn crossing_cut(&self) -> CrossingCut {
        match self {
            Self::Exact(..) => CrossingCut::Midpoint,
            Self::Composite(_) | Self::Rational(_) => CrossingCut::Bracket,
        }
    }
}

/// Enclosure of `f_uu = ⟨S_u, S_uu×S_v⟩ + ⟨S, S_uuu×S_v + 2·S_uu×S_uv +
/// S_u×S_uuv⟩` (`⟨S_u, S_u×S_uv⟩` vanishes) from the chart's vectors `[S,
/// S_u, S_v, S_uu, S_uv, S_uuu, S_uuv]` at a point; with `u` and `v`
/// exchanged in both the vectors and the result's sign, `f_vv` (the
/// exchange negates `S_u×S_v`).
fn flux_uu_of([s, su, sv, suu, suv, suuu, suuv]: [RVec3; 7]) -> Interval {
    let twice = cross(&suu, &suv).map(|c| c + c);
    dot(&su, &cross(&suu, &sv))
        + dot(
            &s,
            &rv_add(rv_add(cross(&suuu, &sv), twice), cross(&su, &suuv)),
        )
}

/// `S_u×S_v`, and `sup|f|`, over the columns that stand under the trim box
/// from the chart's lowest `v`.
fn column_sups(chart: &Chart, (tb_u, tb_v): (Interval, Interval)) -> (RVec3, f64) {
    let [_, (v0, _)] = chart.domain();
    match certified_box(tb_u, Interval::hull(pt(v0), tb_v)) {
        Some(over) => (
            chart.normal(over.0, over.1),
            chart.flux(over.0, over.1).mag(),
        ),
        None => (refused_vec(), Interval::refused().mag()),
    }
}

/// **The trim's straight chords read along themselves** ([`OuterRule::along`]),
/// by edge: each the same at every round, so a call reads them once.
///
/// Where every one was read their sum is the face's, like its area, and a
/// caller resuming the face hands it back ([`HeldFace`]).
struct Along {
    read: Vec<Option<Interval>>,
    /// The straight chords that carry a `du` and are left to the rounds.
    left: usize,
    /// The sum over the straight chords, each the way it runs, where every
    /// one of them was read.
    whole: Option<Interval>,
    /// What the readings took, answered or not, in
    /// [`KERNEL_QUESTION_WORK`](super::run::KERNEL_QUESTION_WORK)'s unit.
    work: usize,
}

impl Along {
    fn of_trim(
        rule: &OuterRule<'_>,
        knots: (&KnotVector, &KnotVector),
        chords: &[TrimChord],
    ) -> Self {
        let mut out = Self {
            read: Vec::with_capacity(chords.len()),
            left: 0,
            whole: None,
            work: 0,
        };
        let mut sum = Interval::zero();
        let (du, dv) = (knots.0.domain(), knots.1.domain());
        for (edge, c) in chords.iter().enumerate() {
            // Between the ends that the polygon has it between.
            let chord = (c.piece.is_none())
                .then(|| Chord::of(&TrimCell::straight(edge, c).held_to(du, dv)))
                .flatten();
            let read = chord.and_then(|chord| {
                let (read, spent) = rule.along(knots, &chord);
                out.work += spent;
                out.left += usize::from(read.is_none());
                sum = sum + chord.oriented(read.unwrap_or(Interval::zero()));
                read
            });
            out.read.push(read);
        }
        out.whole = (out.left == 0).then_some(sum);
        out
    }

    /// No chord read: each left to the rounds.
    #[cfg(test)]
    fn none() -> Self {
        Self {
            read: Vec::new(),
            left: 0,
            whole: None,
            work: 0,
        }
    }

    /// The chords' sum `rims`, held from an earlier call on the face.
    fn held(rims: Interval) -> Self {
        Self {
            read: Vec::new(),
            left: 0,
            whole: Some(rims),
            work: 0,
        }
    }

    /// The reading of the straight chord that `c` is.
    fn of(&self, c: &TrimCell) -> Option<Interval> {
        self.read.get(c.edge).copied().flatten().filter(|_| c.iso)
    }
}

/// **The pieces of the trim's images read along arcs beside them**
/// ([`Columns`]), by cell of a round's polygon.
struct Arcs {
    /// `∫ G_f du` along a cell's arc, the way the walk runs; `None` where the
    /// cell is no image's, or its arc has no answer.
    read: Vec<Option<Interval>>,
    /// What lies between the arcs read and their pieces, each area times
    /// `sup|f|` over a box that holds both.
    beside: f64,
    /// The part of that which finer pieces narrow ([`Arc::rounding`]).
    narrows: f64,
    /// The work past what the round was priced at ([`PieceWeights`]).
    past: usize,
}

/// **What reading one piece of an image weighs**, by what reads it: the one
/// statement of it, which a round is priced by and its pieces are charged by.
#[derive(Clone, Copy)]
struct PieceWeights {
    /// Along the arc beside it ([`Columns::w_arc`]).
    arc: usize,
    /// Along its chord ([`OuterRule::weight`]).
    chord: usize,
}

/// **Which of the trim's chords are images that arcs are put beside**, by
/// edge: those of a degree that has one ([`Arc::serves`]). Every other image's
/// pieces take their chords.
struct ByArcs(Vec<bool>);

impl ByArcs {
    fn of(chords: &[TrimChord], columns: Option<&Columns<'_>>) -> Self {
        let served = |c: &TrimChord| {
            columns.is_some()
                && (c.piece.as_ref()).is_some_and(|img| Arc::serves(img.knots.degree()))
        };
        Self(chords.iter().map(served).collect())
    }

    fn count(&self) -> usize {
        self.0.iter().filter(|by| **by).count()
    }
}

impl Arcs {
    /// No cell read: each takes its chord.
    fn none() -> Self {
        Self {
            read: Vec::new(),
            beside: 0.0,
            narrows: 0.0,
            past: 0,
        }
    }

    /// The arcs beside the cells that `by` reads along them, each between its
    /// cell's ends and with a box that holds it and its piece: an arc can leave
    /// its piece's box, and the trim's.
    fn placed(cells: &[TrimCell], by: &ByArcs) -> Vec<Option<(Arc, (Interval, Interval))>> {
        (cells.iter())
            .map(|c| {
                let piece = c.piece.as_ref().filter(|_| by.0[c.edge])?;
                let arc = piece.arc.as_ref()?.between(c.a, c.b);
                let (bu, bv) = block_box(piece);
                let hull = |b, row: &[f64]| row.iter().fold(b, |b, &x| Interval::hull(b, pt(x)));
                let over = (hull(bu, &arc.u), hull(bv, &arc.v));
                Some((arc, over))
            })
            .collect()
    }

    /// `|f|` and `|G_f|` over the columns under them all; `None` where there
    /// is none.
    fn sups(chart: &Chart, arcs: &[Option<(Arc, (Interval, Interval))>]) -> Option<Sups> {
        let all = (arcs.iter().flatten().map(|(_, over)| *over))
            .reduce(|a, b| (Interval::hull(a.0, b.0), Interval::hull(a.1, b.1)))?;
        let [_, (v0, v1)] = chart.domain();
        let (_, f) = column_sups(chart, all);
        let reach = certified_hi(pt(f) * (pt(v1) - pt(v0)));
        Some(Sups { reach, f })
    }

    /// The pieces of the images that `by` reads along arcs, each weighing `w`.
    fn of(
        columns: &Columns<'_>,
        chart: &Chart,
        cells: &[TrimCell],
        by: &ByArcs,
        w: PieceWeights,
    ) -> Self {
        let mut out = Self::none();
        let arcs = Self::placed(cells, by);
        let sups = Self::sups(chart, &arcs);
        for (c, arc) in cells.iter().zip(arcs) {
            let mut spent = 0;
            let read = arc.zip(sups).and_then(|((arc, over), sups)| {
                let (read, work) = columns.along(&arc, sups);
                spent = work;
                let read = read?;
                let over = certified_box(over.0, over.1)?;
                let beside = arc.beside * chart.flux(over.0, over.1).mag();
                beside.is_finite().then(|| {
                    out.beside += beside;
                    if !arc.rounding {
                        out.narrows += beside;
                    }
                    read
                })
            });
            if c.piece.is_some() && by.0[c.edge] {
                if read.is_none() {
                    spent += w.chord;
                }
                out.past += spent.saturating_sub(w.arc);
            }
            out.read.push(read);
        }
        out
    }

    /// The reading of the cell `k`.
    fn of_cell(&self, k: usize) -> Option<Interval> {
        self.read.get(k).copied().flatten()
    }

    /// What the flux pays between the pieces and what was read for them: the
    /// arcs', and the lunes of the cells that took their chords; and the part
    /// of it that finer pieces narrow.
    fn lunes(&self, cells: &[TrimCell]) -> (f64, f64) {
        let lunes = (cells.iter().enumerate())
            .filter(|(k, _)| self.of_cell(*k).is_none())
            .fold(0.0, |sum, (_, c)| sum + c.lune_f);
        (self.beside + lunes, self.narrows + lunes)
    }
}

/// What [`chord_polygon_flux`] answers.
struct ChordFlux {
    /// The polygon's flux, the composite rule's column pads included.
    flux: Interval,
    /// The summed width of the composite rule's remainders, the part of
    /// `flux`'s width a finer round removes.
    removable: f64,
}

/// **The chord polygon's flux** — `∫∫ f·w_chord` by Green's theorem on
/// `G_f(u, v) = ∫_{v₀}^{v} f(u, s) ds`, one chord at a time
/// (`∫∫ f·w = −∮ G_f du`), each cut ([`Chord::cuts`]) so that a piece
/// sees one chart cell, and the inner `v` integral by the exact closed
/// Newton–Cotes rule ([`column_integral`]). `pieces(cell)` is how many
/// even pieces a cell's chord is cut into before its mandatory cuts.
///
/// **The outer rule is `rule`'s.**
///
/// - [`OuterRule::Exact`]: the closed Newton–Cotes rule of order
///   `3p_u + 3p_v − 1` integrates a piece's polynomial EXACTLY, so the
///   enclosure width is the nodes' and weights' ring rounding and
///   nothing else. Crossings are cut at their bracket's midpoint, the
///   sliver paid by the polygon's pad ([`Polygon`]).
/// - [`OuterRule::Composite`] and [`OuterRule::Rational`]: the midpoint
///   rule on a piece `[p, q]` ([`composite_piece`], reading its
///   integrand through [`PieceIntegrand`]),
///
///   ```text
///   ∫_p^q φ = h·φ(m) + (h³/24)·φ''(η),   φ'' = G_uu + 2ℓ′·f_u + ℓ′²·f_v,
///   ```
///
///   for some `η` in the piece, `φ(u) = G_f(u, ℓ(u))` — the midpoint
///   rule's Peano kernel is non-negative. The remainder is that formula
///   over enclosures of its terms on the box `[p, q] × ℓ([p, q])`, each
///   read on the located cells' polynomials at the piece's brackets
///   (`G_uu = ∫_{v₀}^{ℓ} f_uu` by the same inner rule), so `φ''`'s
///   enclosure narrows with the piece and the remainder's width with
///   it, at `O(h⁴)` a piece. Crossings are cut at both bracket ends, so
///   outside a bracket `ℓ` provably stays in one span. A piece inside a
///   bracket, or one along which `ℓ` runs on a knot to within its
///   rounding, is read to the nearest knot `k`, and the strip between by
///   the first-order bound `h·|ℓ − k|·sup|f|`; a piece too narrow to
///   locate its `u` span takes that bound from `v₀`.
///
/// A straight chord that `along` holds a reading of takes that instead
/// ([`OuterRule::along`]): the rounds' pieces are for the trim's images, and
/// for the chords that no reading is of. A cell that `arcs` holds a reading of
/// takes that.
///
/// Nodes read through [`Collapse::AtSpan`], the piece's own midpoint
/// pinning the cell, exactly as [`patch_flux_exact`](super::patch::patch_flux_exact) does.
#[allow(clippy::too_many_arguments)]
fn chord_polygon_flux(
    rule: &OuterRule<'_>,
    kv_u: &KnotVector,
    kv_v: &KnotVector,
    cells: &[TrimCell],
    pieces: &dyn Fn(&TrimCell) -> usize,
    inner: &InnerRule<'_>,
    (along, arcs): (&Along, &Arcs),
) -> ChordFlux {
    let refused = ChordFlux {
        flux: Interval::refused(),
        removable: 0.0,
    };
    let ubreaks: Vec<f64> = kv_u.breakpoints().collect();
    let vbreaks: Vec<f64> = kv_v.breakpoints().collect();
    let mut total = along.whole.unwrap_or(Interval::zero());
    let mut removable = 0.0f64;
    // The composite rule's first-order bounds: for a piece an ulp wide, and
    // for the strip between `ℓ` and the knot it runs along, which is as
    // tall as the chord is off the knot. What a piece is charged has a row
    // (`a_piece_past_a_knot_is_charged_for_the_whole_strip`); that this sum
    // is widened by it has none, since on a face the strips are a rounding
    // tall.
    let mut column_pad = 0.0f64;
    for (k, c) in cells.iter().enumerate() {
        if let Some(read) = arcs.of_cell(k) {
            total = total + read;
            continue;
        }
        let Some(chord) = Chord::of(c) else {
            continue;
        };
        // Its columns run from `v₀` to `v₀`, so it bounds nothing: what its
        // image does off that line is the envelope's and the vertices' to
        // pay ([`Polygon`]).
        if chord.stands_on(vbreaks[0]) {
            continue;
        }
        if c.iso && along.whole.is_some() {
            continue;
        }
        if let Some(read) = along.of(c) {
            total = total + chord.oriented(read);
            continue;
        }
        let Some(cut) = chord.cuts(&ubreaks, &vbreaks, pieces(c), rule.crossing_cut()) else {
            return refused;
        };
        let mut acc = Interval::zero();
        for w in cut.cuts.windows(2) {
            let (p, q) = (w[0], w[1]);
            let read = match rule {
                OuterRule::Exact(wu, c) => {
                    let (su, sv) = (c.su.as_ref(), c.sv.as_ref());
                    acc = acc + exact_piece(&c.s, su, sv, wu, inner.nc, &vbreaks, &chord, p, q);
                    continue;
                }
                OuterRule::Composite(integrand) => {
                    composite_piece(&**integrand, inner, &vbreaks, &chord, &cut.gaps, p, q)
                }
                OuterRule::Rational(integrand) => {
                    composite_piece(&**integrand, inner, &vbreaks, &chord, &cut.gaps, p, q)
                }
            };
            match read {
                Some(Piece {
                    value,
                    remainder,
                    pad,
                }) => {
                    removable += remainder.width();
                    acc = acc + value + remainder;
                    column_pad += pad;
                }
                None => return refused,
            }
        }
        total = total + chord.oriented(acc);
    }
    ChordFlux {
        flux: widen(-total, column_pad),
        removable,
    }
}

/// One piece by the exact rule: `∫_p^q G_f(u, ℓ(u)) du`.
#[allow(clippy::too_many_arguments)]
fn exact_piece(
    s: &PatchGrid,
    su: Option<&PatchGrid>,
    sv: Option<&PatchGrid>,
    wu: &[Interval],
    wv: &[Interval],
    vbreaks: &[f64],
    chord: &Chord,
    p: f64,
    q: f64,
) -> Interval {
    let mu = wu.len() - 1;
    let mid_u = cell_locator(p, q);
    let column = Column::under(vbreaks, cell_of(vbreaks, mid(chord.ell(pt(mid_u)))));
    let scale_u = pt(q) - pt(p);
    let mut acc = Interval::zero();
    for (j, wu_j) in wu.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let u_j = pt(p) + scale_u * (pt(j as f64) / pt(mu as f64));
        let cu = Collapse::AtSpan {
            mid: mid_u,
            t: &u_j,
        };
        acc = acc + *wu_j * flux_column([Some(s), su, sv], cu, wv, &column, chord.ell(u_j));
    }
    scale_u * acc
}

/// `∫_{v₀}^{top} f` at `u` by the inner rule `wv` ([`column_integral`]),
/// `f = ⟨S, S_u×S_v⟩` over the grids `[S, S_u, S_v]`, each collapsed in
/// `u` once for the column ([`grid_column`]).
fn flux_column(
    grids: [Option<&PatchGrid>; 3],
    u: Collapse<'_>,
    wv: &[Interval],
    column: &Column,
    top: Interval,
) -> Interval {
    let at = grid_column(grids, u);
    column_integral(wv, column, top, &|cv| {
        let [s, su, sv] = at(cv);
        dot(&s, &cross(&su, &sv))
    })
}

/// A composite piece's reading.
struct Piece {
    /// `h·φ(m)`.
    value: Interval,
    /// `(h³/24)·φ''`, with the inner rule's own remainder on `φ(m)`
    /// where it has one.
    remainder: Interval,
    /// The first-order bound on what the rule does not read.
    pad: f64,
}

/// **What the composite rule reads of its integrand** on a piece:
/// `f` itself, the inner rule's `G_f` and `∫ f_uu`, and `(f_u, f_v)`.
/// Every read is an enclosure over the collapses it is handed, so the
/// rule's argument ([`chord_polygon_flux`]'s docs) holds for any
/// integrand these answer for.
trait PieceIntegrand {
    /// `f` at one collapse pair.
    fn f(&self, u: Collapse<'_>, v: Collapse<'_>) -> Interval;
    /// `G_f = ∫_{v₀}^{top} f` at `u` by the inner rule, as its value and
    /// its remainder (zero where the inner rule is exact).
    fn column(
        &self,
        inner: &InnerRule<'_>,
        column: &Column,
        u: Collapse<'_>,
        top: Interval,
    ) -> (Interval, Interval);
    /// An enclosure of `∫_{v₀}^{top} f_uu` at `u`.
    fn column_uu(
        &self,
        inner: &InnerRule<'_>,
        column: &Column,
        u: Collapse<'_>,
        top: Interval,
    ) -> Interval;
    /// `(f_u, f_v)` at one collapse pair.
    fn slopes(&self, u: Collapse<'_>, v: Collapse<'_>) -> (Interval, Interval);
}

/// A polynomial chart's integrand `f = ⟨S, S_u×S_v⟩`, with the
/// curvature its remainder reads.
pub(super) struct PolyIntegrand<'a> {
    s: &'a PatchGrid,
    su: Option<&'a PatchGrid>,
    sv: Option<&'a PatchGrid>,
    k: Curvature<'a>,
}

impl<'a> PolyIntegrand<'a> {
    /// The integrand of the position grid `s` and its derivative ladder.
    fn of(s: &'a PatchGrid, [su, sv, suu, suv, svv]: [Option<&'a PatchGrid>; 5]) -> Self {
        Self {
            s,
            su,
            sv,
            k: Curvature::of(suu, suv, svv),
        }
    }

    /// `(∫ f, ∫ f_u, ∫ f_uu)` over `[v₀, top]` at `u` by the inner rule
    /// `wv`, each grid read once at a node ([`Self::uu_vectors`]).
    fn column_partials(
        &self,
        u: Collapse<'_>,
        wv: &[Interval],
        column: &Column,
        top: Interval,
    ) -> [Interval; 3] {
        column_integrals(wv, column, top, &|cv| {
            let vecs = self.uu_vectors(u, cv);
            let [s, su, sv, suu, suv, ..] = vecs;
            [
                dot(&s, &cross(&su, &sv)),
                dot(&s, &normal_partial([&su, &sv], [&suu, &suv])),
                flux_uu_of(vecs),
            ]
        })
    }

    /// `(f, (f_u, f_v))` at one collapse pair, each grid read once:
    /// `f_u = ⟨S, ∂_u(S_u×S_v)⟩` and `f_v = ⟨S, ∂_v(S_u×S_v)⟩` (the
    /// `⟨S_u, S_u×S_v⟩` and `⟨S_v, S_u×S_v⟩` terms vanish).
    fn flux_and_slopes(
        &self,
        u: Collapse<'_>,
        v: Collapse<'_>,
    ) -> (Interval, (Interval, Interval)) {
        let k = &self.k;
        let s = self.s.vec(u, v);
        let [su, sv, suu, suv, svv] =
            [self.su, self.sv, k.suu, k.suv, k.svv].map(|g| grid_vec(g, u, v));
        let (d_u, d_v) = normal_partials(&su, &sv, &suu, &suv, &svv);
        (dot(&s, &cross(&su, &sv)), (dot(&s, &d_u), dot(&s, &d_v)))
    }

    /// What [`flux_uu_of`] reads, `[S, S_u, S_v, S_uu, S_uv, S_uuu,
    /// S_uuv]`, at one collapse pair, `v` first: a remainder reads it with
    /// `u` a piece's box, and a box collapsed in `u` first
    /// ([`grid_column`]) gives each column of the net a width of its own,
    /// which the `v` collapse adds up, where the rows collapsed in `v`
    /// first meet the box once.
    fn uu_vectors(&self, u: Collapse<'_>, v: Collapse<'_>) -> [RVec3; 7] {
        let k = &self.k;
        [
            Some(self.s),
            self.su,
            self.sv,
            k.suu,
            k.suv,
            k.suuu.as_ref(),
            k.suuv.as_ref(),
        ]
        .map(|g| grid_vec(g, u, v))
    }
}

impl PieceIntegrand for PolyIntegrand<'_> {
    fn f(&self, u: Collapse<'_>, v: Collapse<'_>) -> Interval {
        flux_at(self.s, self.su, self.sv, u, v)
    }

    fn column(
        &self,
        inner: &InnerRule<'_>,
        column: &Column,
        u: Collapse<'_>,
        top: Interval,
    ) -> (Interval, Interval) {
        let grids = [Some(self.s), self.su, self.sv];
        (
            flux_column(grids, u, inner.nc, column, top),
            Interval::zero(),
        )
    }

    fn column_uu(
        &self,
        inner: &InnerRule<'_>,
        column: &Column,
        u: Collapse<'_>,
        top: Interval,
    ) -> Interval {
        column_integral(inner.nc, column, top, &|cv| {
            flux_uu_of(self.uu_vectors(u, cv))
        })
    }

    fn slopes(&self, u: Collapse<'_>, v: Collapse<'_>) -> (Interval, Interval) {
        self.flux_and_slopes(u, v).1
    }
}

/// A rational chart's integrand `f = N/w³` ([`Quotient`]): the
/// numerator `N = ⟨A, A_u×A_v⟩` and its partials are the polynomial
/// integrand's reads on the homogeneous net, and the
/// quotient rule carries them through `w`,
///
/// ```text
/// f_u  = (N_u·w − 3N·w_u)/w⁴,    f_v = (N_v·w − 3N·w_v)/w⁴,
/// f_uu = (N_uu·w² − 6N_u·w_u·w − 3N·w_uu·w + 12N·w_u²)/w⁵,
/// ```
///
/// and `f_vv` the same with `v` for `u` — the quotient
/// [`geom_core::spline::cell_measure_quotients`] states over a block,
/// read pointwise so it narrows with the piece.
///
/// **The inner rule, by the weights.** Where `w` is constant along `v`
/// (`exact_v`), `w` leaves every `v` integral, `w_v` is zero, and the
/// inner rule integrates `N`, `N_u` and `N_uu` exactly. Elsewhere `f` is
/// no polynomial in `v`: `G_f` takes the composite midpoint rule on the
/// round's cells of each leg with its `(h³/24)·f_vv` remainder
/// ([`column_midpoint`]), the rational patch lane's composite arm on the
/// column, and `∫ f_uu` its mean-value enclosure ([`column_mean`]).
pub(super) struct QuotientIntegrand<'a> {
    homogeneous: PolyIntegrand<'a>,
    q: &'a Quotient,
    /// A `v` the weight is read at on the exact arm: any, `w` being
    /// constant along `v` there.
    v0: f64,
}

impl QuotientIntegrand<'_> {
    /// `(w, w_u, w_uu)` at `u`, on the exact arm.
    fn weight(&self, u: Collapse<'_>) -> [Interval; 3] {
        let v = Collapse::At(self.v0);
        [
            self.q.weight(u, v),
            grid_vec(self.q.wu.as_ref(), u, v)[0],
            grid_vec(self.q.wuu.as_ref(), u, v)[0],
        ]
    }

    /// `(N_dd·w² − 6N_d·w_d·w − 3N·w_dd·w + 12N·w_d²)/w⁵`, the quotient
    /// rule's second partial in one direction `d`.
    fn second(n: Interval, [nd, ndd]: [Interval; 2], [w, wd, wdd]: [Interval; 3]) -> Interval {
        (w.sqr() * ndd - pt(6.0) * w * wd * nd - pt(3.0) * w * wdd * n + pt(12.0) * wd.sqr() * n)
            / w.powi(5)
    }

    /// **`G_f` by the composite inner rule** at `u` ([`column_midpoint`]):
    /// `f = N/w³` at each cell's midpoint and
    /// `f_vv = (N_vv·w² − 6N_v·w_v·w − 3N·w_vv·w + 12N·w_v²)/w⁵` over it,
    /// every grid collapsed in `u` once for the column
    /// ([`grid_slice`]) and each cell read in `v` alone.
    fn column_composite(
        &self,
        pieces: usize,
        column: &Column,
        u: Collapse<'_>,
        top: Interval,
    ) -> (Interval, Interval) {
        let q = self.q;
        let grids = [
            Some(&q.a),
            q.au.as_ref(),
            q.av.as_ref(),
            q.auv.as_ref(),
            q.avv.as_ref(),
            q.auvv.as_ref(),
            q.avvv.as_ref(),
            Some(&q.w),
            q.wv.as_ref(),
            q.wvv.as_ref(),
        ];
        let slices = grids.map(|g| grid_slice(g, u));
        let at = |k: usize, v: Collapse<'_>| grid_slice_at(slices[k].as_ref(), v);
        column_midpoint(
            column,
            top,
            pieces,
            &|v| dot(&at(0, v), &cross(&at(1, v), &at(2, v))) / at(7, v)[0].powi(3),
            &|v| {
                let [a, au, av, auv, avv, auvv, avvv] = core::array::from_fn(|k| at(k, v));
                let n = dot(&a, &cross(&au, &av));
                let nv = dot(&a, &normal_partial([&au, &av], [&auv, &avv]));
                let nvv = -flux_uu_of([a, av, au, avv, auv, avvv, auvv]);
                Self::second(n, [nv, nvv], [at(7, v)[0], at(8, v)[0], at(9, v)[0]])
            },
        )
    }

    /// **`∫ f_uu` by its mean on each cell** at `u` ([`column_mean`]),
    /// `f_uu` the quotient rule over `N`, `N_u`, `N_uu` and `w`, `w_u`,
    /// `w_uu`, read as [`Self::column_composite`] reads: `u` first, though it
    /// is a piece's box here. On most charts `v` first reads no narrower, and
    /// it collapses `u` again for every cell.
    fn column_uu_composite(
        &self,
        pieces: usize,
        column: &Column,
        u: Collapse<'_>,
        top: Interval,
    ) -> Interval {
        let (q, k) = (self.q, &self.homogeneous.k);
        let grids = [
            Some(&q.a),
            q.au.as_ref(),
            q.av.as_ref(),
            q.auu.as_ref(),
            q.auv.as_ref(),
            k.suuu.as_ref(),
            k.suuv.as_ref(),
            Some(&q.w),
            q.wu.as_ref(),
            q.wuu.as_ref(),
        ];
        let slices = grids.map(|g| grid_slice(g, u));
        let at = |k: usize, v: Collapse<'_>| grid_slice_at(slices[k].as_ref(), v);
        column_mean(column, top, pieces, &|v| {
            let vecs: [RVec3; 7] = core::array::from_fn(|k| at(k, v));
            let [a, au, av, auu, auv, ..] = vecs;
            let n = dot(&a, &cross(&au, &av));
            let nu = dot(&a, &normal_partial([&au, &av], [&auu, &auv]));
            Self::second(
                n,
                [nu, flux_uu_of(vecs)],
                [at(7, v)[0], at(8, v)[0], at(9, v)[0]],
            )
        })
    }
}

impl PieceIntegrand for QuotientIntegrand<'_> {
    fn f(&self, u: Collapse<'_>, v: Collapse<'_>) -> Interval {
        self.q.flux(u, v)
    }

    fn column(
        &self,
        inner: &InnerRule<'_>,
        column: &Column,
        u: Collapse<'_>,
        top: Interval,
    ) -> (Interval, Interval) {
        if self.q.exact_v {
            let [w, _, _] = self.weight(u);
            let (g, _) = self.homogeneous.column(inner, column, u, top);
            return (g / w.powi(3), Interval::zero());
        }
        self.column_composite(inner.pieces, column, u, top)
    }

    fn column_uu(
        &self,
        inner: &InnerRule<'_>,
        column: &Column,
        u: Collapse<'_>,
        top: Interval,
    ) -> Interval {
        if !self.q.exact_v {
            return self.column_uu_composite(inner.pieces, column, u, top);
        }
        let [w, wu, wuu] = self.weight(u);
        let [g, gu, guu] = self.homogeneous.column_partials(u, inner.nc, column, top);
        Self::second(g, [gu, guu], [w, wu, wuu])
    }

    fn slopes(&self, u: Collapse<'_>, v: Collapse<'_>) -> (Interval, Interval) {
        let (n, (nu, nv)) = self.homogeneous.flux_and_slopes(u, v);
        if self.q.exact_v {
            let [w, wu, _] = self.weight(u);
            return ((nu * w - pt(3.0) * n * wu) / w.powi(4), nv / w.powi(3));
        }
        let q = self.q;
        let (w, wu) = (q.weight(u, v), grid_vec(q.wu.as_ref(), u, v)[0]);
        let wv = grid_vec(q.wv.as_ref(), u, v)[0];
        let w4 = w.powi(4);
        (
            (nu * w - pt(3.0) * n * wu) / w4,
            (nv * w - pt(3.0) * n * wv) / w4,
        )
    }
}

/// One piece by the composite rule ([`chord_polygon_flux`]'s docs);
/// `None` where a window does not certify.
#[allow(clippy::too_many_arguments)]
fn composite_piece(
    integrand: &dyn PieceIntegrand,
    inner: &InnerRule<'_>,
    vbreaks: &[f64],
    chord: &Chord,
    gaps: &[(f64, f64)],
    p: f64,
    q: f64,
) -> Option<Piece> {
    let v0 = pt(vbreaks[0]);
    let (pi, qi) = (pt(p), pt(q));
    let h = qi - pi;
    let ends = [chord.ell(pi), chord.ell(qi)];
    let m = geom::mid_param(p, q);
    let in_gap = gaps.iter().any(|&(g0, g1)| p >= g0 && q <= g1);
    // The span `ℓ` stays in over the piece, and its band there.
    // [`Chord::cuts`] cuts at both ends of every crossing's bracket, so
    // `ℓ` takes no knot's value inside a piece outside them all: the span
    // it is in at the middle holds it to both ends. What an end's
    // enclosure has past that span is then its rounding, and is dropped,
    // since a span's polynomial reads far wider an ulp outside the span
    // than in it. An end whose enclosure misses the span would say the
    // cuts are wrong, and the piece is read as in no one span.
    let located = (p < m && m < q && !in_gap)
        .then(|| {
            let lm = chord.ell(pt(m)).ends()?;
            let cell = cell_of(vbreaks, geom::mid_param(lm.lo(), lm.hi()));
            let within = |x: Interval| {
                let x = x.ends()?;
                let (lo, hi) = (x.lo().max(cell.0), x.hi().min(cell.1));
                (lo <= hi).then(|| Interval::from_bounds(lo, hi))
            };
            let band = Interval::hull(within(ends[0])?, within(ends[1])?);
            (lm.lo() >= cell.0 && lm.hi() <= cell.1).then_some((cell, band))
        })
        .flatten();
    let mi = geom::mid_param(pi, qi);
    let cu = Collapse::AtSpan { mid: m, t: &mi };
    // `φ''` over the piece, every term read on the located cells'
    // polynomials at the piece's own brackets, so its enclosure narrows
    // with the piece.
    let piece = Interval::hull(pi, qi);
    let cu_piece = Collapse::AtSpan { mid: m, t: &piece };
    let Some((cell, band)) = located else {
        let band = Interval::hull(ends[0], ends[1]);
        // `ℓ` in no one span: the column is read to the knot nearest it,
        // and only the strip between them by the first-order bound. A
        // piece with no middle has no `u` span to read a column in.
        let below = |b: &&[f64]| p < m && m < q && b[1] > b[0];
        let nearest = (vbreaks.windows(2).filter(below)).min_by(|a, b| {
            let off = |w: &[f64]| (w[1] - mid(band)).abs();
            off(a).total_cmp(&off(b))
        });
        let (knot, value, remainder) = match nearest {
            Some(w) if (w[1] - mid(band)).abs() < (vbreaks[0] - mid(band)).abs() => {
                let (column, knot) = (Column::under(vbreaks, (w[0], w[1])), pt(w[1]));
                let (g, inner_rem) = integrand.column(inner, &column, cu, knot);
                let g_uu = integrand.column_uu(inner, &column, cu_piece, knot);
                let remainder = h.sqr() * h / pt(24.0) * g_uu + h * inner_rem;
                (knot, h * g, remainder)
            }
            _ => (v0, Interval::zero(), Interval::zero()),
        };
        let over_u = Collapse::Over(ParamRange::certified(piece)?);
        let strip = Collapse::Over(ParamRange::certified(Interval::hull(knot, band))?);
        let f = integrand.f(over_u, strip);
        return Some(Piece {
            value,
            remainder,
            pad: certified_hi(h) * ((band - knot) * f).mag(),
        });
    };
    let column = Column::under(vbreaks, cell);
    let (g, inner_rem) = integrand.column(inner, &column, cu, chord.ell(mi));
    let g_uu = integrand.column_uu(inner, &column, cu_piece, band);
    let cv_band = Collapse::AtSpan {
        mid: column.mid_v,
        t: &band,
    };
    let (fu, fv) = integrand.slopes(cu_piece, cv_band);
    let slope = chord.slope;
    let phi2 = g_uu + pt(2.0) * slope * fu + slope.sqr() * fv;
    Some(Piece {
        value: h * g,
        remainder: h.sqr() * h / pt(24.0) * phi2 + h * inner_rem,
        pad: 0.0,
    })
}

/// **The cut list under one chord** in one direction: the range's ends,
/// the chart's knots inside it, and the range's own `pieces`-piece
/// grid, a grid point within [`algebra::grid_clearance`] of a knot
/// dropped. Uniform over the RANGE, not per knot span: a chord's column
/// runs from the chart's lowest `v` and may cross every span beneath
/// it, and a per-span count there would multiply the pass by the spans
/// crossed
/// (`work/quad/the-trimmed-lanes-chord-area-is-laid-per-range-not-per-span.md`).
fn chord_area_cuts(lo: f64, hi: f64, knots: &[f64], pieces: usize) -> Vec<f64> {
    let mut cuts = vec![lo, hi];
    cuts.extend(knots_inside(knots, lo, hi));
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    let mandatory = cuts.clone();
    cuts.extend(algebra::range_grid_points(lo, hi, pieces, &mandatory));
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    cuts
}

/// The `u` cells a chord `width` wide takes of [`CHORD_AREA_CELLS`]
/// across a trim region `reach` wide at `scale`: `scale` times its
/// share, rounded up, at least one and at most the whole count. The lane
/// reads at scale 1, and at `∞` (the whole count under every chord) where
/// that does not settle ([`area_settled`]). A reach that is not a positive number,
/// or a share that is not a number, gives the chord the whole count.
fn chord_u_pieces(width: f64, reach: f64, scale: f64) -> usize {
    if reach.partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater) {
        return CHORD_AREA_CELLS;
    }
    #[allow(clippy::cast_precision_loss)]
    let share = (CHORD_AREA_CELLS as f64 * scale * width / reach).ceil();
    if share.partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater) {
        return if share.is_nan() { CHORD_AREA_CELLS } else { 1 };
    }
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    let share = share.min(CHORD_AREA_CELLS as f64) as usize;
    share.clamp(1, CHORD_AREA_CELLS)
}

/// **The chord polygon's area**, the same Green decomposition with
/// `G_g(u, v) = ∫_{v₀}^{v} g` — `g = |S_u×S_v|` is not polynomial, so
/// it cannot be the exact rule the flux takes.
///
/// `v₀` is the polygon's own lowest `v`: a closed loop's sum is the same
/// from any `v₀`, and a column's cells and pads follow its length, so
/// chart below the region would widen the area and add nothing to it.
///
/// **What runs instead is [`area_midpoint_taylor`](super::area::area_midpoint_taylor)'s OWN cell rule**,
/// per sub-chord: `ℓ` is affine, so `∫_p^q G_g(u, ℓ(u)) du` is the
/// integral of `g` over the trapezoid under the sub-chord, and that
/// trapezoid has exactly the area of the rectangle
/// `[p,q] × [v₀, ℓ(u_m)]` — the midpoint is exact for an affine
/// boundary. So the rule sums the rectangle's cells with the rectangle
/// lane's own `½h_u·G_u + ½h_v·G_v` pad and pays a separate, second
/// order term for the trapezoid-versus-rectangle mismatch.
///
/// **It is a COPY of that rule, not a call of it, and this is where
/// the discipline was once lost.** The rule there runs over a tensor
/// grid with a callback; here the v extent depends on the sub-chord,
/// so the loops cannot be shared — what they DO share is
/// [`area_cell`], every hull read over exactly the cell it pads. A
/// first version wrote a NESTED rule instead (an outer midpoint over a
/// column integral) and read one hull over the whole trim box for all
/// of it. Both halves of that were wrong in the same direction: the
/// whole-box hull does not shrink with the cell, and a column
/// integral's Lipschitz constant carries the column's HEIGHT, so the
/// outer pad was `O(h_u · height)` where the cell rule's is `O(h)`.
/// On an ordinary bidegree-(2,2) chart that drove `area.lo()` below
/// zero and the extent gate answered `DegenerateFace` for a face of
/// area ≈ 0.6. Track R's consolidation (#723) owns unifying the two;
/// this unit owes the reading.
///
/// First order and fixed resolution, exactly as the rectangle's area
/// is: the area is a DENOMINATOR (the convergence meter's lever) and a
/// GAUGE (the extent gate), never the meter itself. At `scale` a chord's `u` cells are `scale` times its share of
/// [`CHORD_AREA_CELLS`] across the polygon's `u` reach
/// ([`chord_u_pieces`]): at scale 1 the pass reads about
/// `CHORD_AREA_CELLS·(CHORD_AREA_CELLS·k + n)` cells for a boundary of
/// `n` chords that crosses the reach `k` times, which grows with `n`
/// (every chord keeps a column) and is linear in it once `n` passes
/// `CHORD_AREA_CELLS·k`; at `∞` it reads `CHORD_AREA_CELLS²·n`.
/// It answers the cells it read, which the lane charges to the face's
/// entry at [`w_trimmed_area`] each, whether every chord took the
/// whole count (a larger scale reads the same cells), and the half-width
/// of the `General` chords' `u` pads and trapezoid mismatches, which a
/// polygon of twice the pieces halves or better.
#[allow(clippy::too_many_arguments)]
fn chord_polygon_area<'g>(
    cell_reading: &dyn Fn(ParamRange, ParamRange) -> (Interval, f64, f64),
    g_column: &dyn Fn(f64) -> Box<dyn Fn(f64) -> Interval + 'g>,
    kv_u: &KnotVector,
    kv_v: &KnotVector,
    cells: &[TrimCell],
    scale: f64,
) -> (Interval, usize, bool, f64) {
    let ku: Vec<f64> = kv_u.breakpoints().collect();
    let kvb: Vec<f64> = kv_v.breakpoints().collect();
    let v0 = (cells.iter()).fold(f64::INFINITY, |lo, c| lo.min(c.a.1).min(c.b.1));
    let (lo_u, hi_u) = cells
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), c| {
            (lo.min(c.a.0).min(c.b.0), hi.max(c.a.0).max(c.b.0))
        });
    let reach_u = hi_u - lo_u;
    let mut total = Interval::zero();
    let mut read = 0usize;
    let mut whole = true;
    let mut halved = 0.0f64;
    for c in cells {
        let ((ua, va), (ub, vb)) = (c.a, c.b);
        if ua == ub {
            continue;
        }
        // `spanning`, not `min`/`max`: those drop a NaN end and would
        // mint the chord's window from the other end alone.
        let Some(span_u) = ParamRange::spanning(ua, ub) else {
            return (Interval::refused(), read, whole, f64::NAN);
        };
        let Some(rise) = ParamRange::spanning(va, vb) else {
            return (Interval::refused(), read, whole, f64::NAN);
        };
        let slope = (vb - va) / (ub - ua);
        // `ℓ` is affine, so over a cut inside the chord's own `u` range it
        // lies between the chord's two ends. Read along a near-vertical
        // chord the extrapolation rounds past them by the slope's
        // rounding (a chord `1.1e-28` wide and `0.35` high reads
        // `−5.6e-17` at its low end, below the chart), and a hull asked
        // there refuses.
        let ell = |u: f64| (va + (u - ua) * slope).clamp(rise.start(), rise.end());
        let mut chord = Interval::zero();
        let mut u_pads = 0.0f64;
        let pieces_u = chord_u_pieces(span_u.end() - span_u.start(), reach_u, scale);
        whole &= pieces_u == CHORD_AREA_CELLS;
        for w in chord_area_cuts(span_u.start(), span_u.end(), &ku, pieces_u).windows(2) {
            let (p, q) = (w[0], w[1]);
            // Adjacent cuts of a sorted list are ordered; a pair that is
            // not (an infinite end cuts to NaN) names no region, and the
            // area refuses.
            let Some(sub) = ParamRange::new(p, q) else {
                return (Interval::refused(), read, whole, f64::NAN);
            };
            let hu = q - p;
            let top = ell(geom::mid_param(p, q));
            let Some(column) = ParamRange::spanning(v0, top) else {
                return (Interval::refused(), read, whole, f64::NAN);
            };
            // The COLUMN under this sub-chord's midpoint, cell by cell
            // — and each cell's pad is the rectangle lane's own,
            // `½h_u·G_u + ½h_v·G_v`, with both hulls read over the
            // 2-D cell. There is no outer Lipschitz constant here to
            // bound or to mis-read: the `(q − p)` factor below turns
            // this column into the rectangle `[p,q] × [v₀, ℓ(u_m)]`,
            // and the cell rule pads that rectangle directly.
            let g_at = g_column(cell_locator(p, q));
            let mut col = Interval::zero();
            for wc in
                chord_area_cuts(column.start(), column.end(), &kvb, CHORD_AREA_CELLS).windows(2)
            {
                let (c0, c1) = (wc[0], wc[1]);
                let Some(cell_v) = ParamRange::new(c0, c1) else {
                    return (Interval::refused(), read, whole, f64::NAN);
                };
                let hv = c1 - c0;
                read += 1;
                let (cell_g, cell_gu, cell_gv) = cell_reading(sub, cell_v);
                let pad = cell_spread((p, q), (c0, c1), (cell_gu, cell_gv));
                let mean = widen(g_at(cell_locator(c0, c1)), pad)
                    .clamped_to(lo_or_refuse(cell_g), certified_hi(cell_g));
                col = col + (pt(c1) - pt(c0)) * mean;
                u_pads += 0.5 * hu.powi(2) * cell_gu * hv;
            }
            // **The trapezoid the chord really bounds, against the
            // rectangle just integrated.** `ℓ` is affine, so the two
            // have EXACTLY the same area and the difference sees only
            // `g`'s oscillation over the band `ℓ` sweeps:
            // `|∫_p^q ∫_{ℓ(u_m)}^{ℓ(u)} g| ≤ |ℓ′|·h_u²·width(g)/8`,
            // the constant term of `g` integrating to zero against
            // `∫(u − u_m) du`.
            let Some(band) = ParamRange::spanning(ell(p), ell(q)) else {
                return (Interval::refused(), read, whole, f64::NAN);
            };
            let (band_g, _, _) = cell_reading(sub, band);
            read += 1;
            let mismatch = 0.125 * slope.abs() * hu.powi(2) * band_g.width();
            u_pads += mismatch;
            chord = chord + widen((pt(q) - pt(p)) * col, mismatch);
        }
        if !c.iso {
            // Summed before each cell's clamp to its own hull, so the
            // pads can pass what the chord reads. A `NaN` on either side
            // is kept, so no level is worth taking for it.
            halved += least(u_pads, 0.5 * chord.width());
        }
        total = total + if ub > ua { chord } else { -chord };
    }
    (-total, read, whole, halved)
}

/// The chart box every global hull below is taken over: the hull of
/// every chord endpoint bracket and every stored image net. An OUTER
/// enclosure of the trim region, so a hull over it contains every
/// cell's own.
fn trim_box(chords: &[TrimChord]) -> (Interval, Interval) {
    let mut bu = Interval::refused();
    let mut bv = Interval::refused();
    let mut seeded = false;
    let mut take = |p: RPt2| {
        if seeded {
            bu = Interval::hull(bu, p.0);
            bv = Interval::hull(bv, p.1);
        } else {
            bu = p.0;
            bv = p.1;
            seeded = true;
        }
    };
    for c in chords {
        take(c.a);
        take(c.b);
        if let Some(img) = &c.piece {
            for p in &img.control {
                take(*p);
            }
        }
    }
    (bu, bv)
}

/// **Which way the loop's own images wind**, proved: `Some(true)` for
/// counterclockwise (`+`), `None` where a level's cells do not prove it.
///
/// Green's answer is `w`-weighted, `w = ±1` the loop's winding: the flux
/// takes it as it stands and the area is its magnitude ([`Winding::area`]).
/// The sign is the images', so it is read off the enclosure of the images'
/// signed chart area: the chord polygon's, widened by every lune and by
/// what closes it (`vertex_pad`, and `gap_u` over the polygon's height).
/// The polygon's own area shows nothing alone, since a coarse chord can
/// fold it over a region that lies the other way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Winding(Option<bool>);

impl Winding {
    fn of(cells: &[TrimCell], vertex_pad: f64, gap_u: f64) -> Self {
        let ends = || cells.iter().flat_map(|c| [c.a.1, c.b.1]);
        let low = ends().fold(f64::INFINITY, f64::min);
        let high = ends().fold(f64::NEG_INFINITY, f64::max);
        // `−∮ (v − low) du`, from the polygon's own lowest point, so a thin
        // region far along its chart keeps its digits.
        let (mut polygon, mut lunes) = (pt(0.0), 0.0f64);
        for c in cells {
            let heights = (pt(c.a.1) - pt(low)) + (pt(c.b.1) - pt(low));
            polygon = polygon + (pt(c.a.0) - pt(c.b.0)) * heights * pt(0.5);
            lunes += c.lune_pad;
        }
        let area = widen(polygon, lunes + vertex_pad + gap_u * (high - low));
        Self(if lo_or_refuse(area) > 0.0 {
            Some(true)
        } else if certified_hi(area) < 0.0 {
            Some(false)
        } else {
            None
        })
    }

    /// The area whose Green's sum `signed` encloses: turned the way the
    /// loop winds where that is proved, and `|signed|` where it is not,
    /// which holds the area whichever way it winds.
    fn area(self, signed: Interval) -> Interval {
        match self.0 {
            Some(true) => signed,
            Some(false) => -signed,
            None => signed.abs_enclosure(),
        }
    }
}

/// **The trimmed-region quadrature** (TRIM-2): certified flux and area
/// of a described NURBS face whose trim region is what its loop's
/// chart image bounds, rather than an axis-aligned rectangle.
///
/// Three certified steps, each a widening: the image's CHORDS (uniform
/// at the round's lever), the LUNES between arc
/// and chord (`A(B_k)·sup|f|` on the piece box, times the most times
/// the lune winds a point), and the chord polygon by Green's
/// `G_f`: its inner `v` rule exact, its outer `u` rule exact while
/// `p_u + p_v ≤ 4` and the composite midpoint rule with its certified
/// remainder past that (both [`chord_polygon_flux`]'s, by
/// [`OuterRule`]). On the composite arms a chord on which a parameter stands
/// still is read along itself, once ([`OuterRule::along`]), and the round's
/// lever cuts any other straight one into as many pieces as a `General`
/// image has. Both arms
/// are one engine: the cells, lunes, pads, area and stop are shared,
/// and the composite arm's remainders join the lunes as the width a
/// later round removes. The envelope pad is the rectangle lane's,
/// unchanged in kind.
///
/// Direction of every rounding: boxes are outer enclosures, sups are
/// hulls, a lune not certified one-way along its chord is padded at the
/// most its control polygon lets it wind, the `v`-knot crossing's definite cut
/// carries its own sliver pad, the refinement's rounded `λ` is paid
/// for in [`image_pieces`], and the walk's in-bracket closure gap is
/// paid at `|Δu|·sup|G_f|`. No path runs from an imprecise input to a
/// narrower enclosure.
///
/// **One clause of that paragraph no row can go red on**: the
/// Newton–Cotes weights are built as exact `i128` fractions and
/// bracketed by ONE outward ring division
/// ([`newton_cotes_weights`]), and a mutant that pushes the rounded
/// quotient instead moves every enclosure here by less than its own
/// ring width — there is no fixture at which a one-ulp weight bias is
/// visible, because the rule it belongs to is exact and its answer's
/// width IS that rounding. Recorded rather than claimed guarded.
///
/// **A rational chart** ([`Quotient`]) takes the composite rule on its
/// quotient integrand `f = N/w³` at every bidegree, no closed rule being
/// exact on a quotient ([`QuotientIntegrand`]). Its inner rule is exact
/// on `N` where the weights are constant along `v`; a chart whose
/// weights are constant along `u` instead is read transposed, on the
/// same exact arm; and a chart whose weights vary both ways (or are
/// equal along `v` only to rounding, the test being exact `f64`
/// structure) takes the composite inner rule with its `f_vv` remainder.
/// Its lunes, sups, rates and gap levers read the quotient over each box
/// span by span ([`Quotient::over`]), and its area pads are the
/// rational patch lane's quotient statement per hull block
/// ([`QuotientBlocks`]).
///
/// **`loops` is the face's outer loop and then its rings**, each in its
/// traversal's order. Green's sum runs over every chord of every loop, so a
/// ring, walked against the outer loop, takes its region off the outer
/// loop's. **That the loops bound one region is the caller's to have
/// shown**, and nothing here asks it: no two of them meet, and each ring
/// winds against the outer loop, inside it and inside no other ring.
///
/// `held` is the face's area as an earlier call on it left it
/// ([`LaneRun::held`]), `None` on the face's first call: the area is the
/// face's state, not the window's ([`HeldFace`]).
///
/// # Errors
///
/// [`PropsError`] — `accept`'s own refusal, an escalated funnel
/// decision, a degenerate face, and the typed refusals of a rational
/// chart whose weights are not positive, the rational image and the
/// inner Newton–Cotes window.
pub fn trimmed_patch_face_rounds<T: Decide>(
    net: &PatchNet<'_>,
    loops: &[&[TrimChord]],
    band: Band,
    window: RoundWindow,
    held: Option<HeldFace>,
    accept: &mut Accept<'_>,
) -> Result<LaneRun, PropsError> {
    // One or two net images bound a region (a disc, a lens); one or two
    // straight ones do not.
    let bounds = |l: &&[TrimChord]| l.len() >= 3 || l.iter().any(|c| c.piece.is_some());
    if loops.is_empty() || !loops.iter().all(bounds) {
        return Err(PropsError::QuadratureUnsupported {
            what: TRIM_NO_REGION,
        });
    }
    let trim = Trim::of(loops);
    if reads_transposed(net, &trim.chords) {
        let trim = trim.transposed();
        trimmed_rounds::<T>(&net.transposed(), &trim, band, window, held, accept)
    } else {
        trimmed_rounds::<T>(net, &trim, band, window, held, accept)
    }
}

/// **Whether the lane reads a rational chart transposed**: Green's
/// theorem on the transposed net and chords ([`PatchNet::transposed`],
/// [`TrimChord::transposed`]), whose normal and winding both flip, so
/// neither the flux nor the signed area does. A chart whose weights are
/// constant along `v` is read as given, on the exact inner rule. One
/// whose weights are constant along `u` instead is read transposed, on
/// that same exact rule. One whose weights vary both ways takes the
/// composite inner rule either way, and is read in the direction whose
/// column meets fewer knot spans ([`column_spans`]): a column's cost is
/// its spans' cells, and its remainder is paid on each.
fn reads_transposed(net: &PatchNet<'_>, chords: &[TrimChord]) -> bool {
    if !net.is_rational() || net.weights_constant_along_v() {
        return false;
    }
    if net.weights_constant_along_u() && exact_inner(net.knots_u().degree()).is_some() {
        return true;
    }
    let (tb_u, tb_v) = trim_box(chords);
    column_spans(net.knots_u(), tb_u) < column_spans(net.knots_v(), tb_v)
}

/// The knot spans of `kv` a column meets under the trim box's extent
/// `tb` along it: from the domain's start, where every column starts, to
/// the box's far end.
fn column_spans(kv: &KnotVector, tb: Interval) -> usize {
    let (lo, hi) = kv.domain();
    range_spans(kv.knots(), lo, certified_hi(tb).clamp(lo, hi)).len()
}

/// [`trimmed_patch_face_rounds`] on the chart it reads.
#[allow(clippy::too_many_lines)] // one engine, kept whole like the cylinder lane
fn trimmed_rounds<T: Decide>(
    net: &PatchNet<'_>,
    trim: &Trim,
    band: Band,
    window: RoundWindow,
    held: Option<HeldFace>,
    accept: &mut Accept<'_>,
) -> Result<LaneRun, PropsError> {
    let chords = &trim.chords[..];
    let (kv_u, kv_v) = (net.knots_u(), net.knots_v());
    let (p_u, p_v) = (kv_u.degree(), kv_v.degree());
    let (tb_u, tb_v) = trim_box(chords);
    let reads = match held {
        Some(face) if face.settled => AreaReads::Held,
        _ => AreaReads::Asked,
    };
    let chart = Chart::of(net, (tb_u, tb_v), reads)?;
    let wv = match (exact_inner(p_v), &chart) {
        (Some(wv), _) => wv,
        // The composite inner rule reads no closed weights.
        (None, Chart::Rational(q)) if !q.exact_v => Vec::new(),
        (None, _) => {
            return Err(PropsError::QuadratureUnsupported {
                what: TRIM_NC_WINDOW,
            });
        }
    };
    // A rational chart's integrand is a quotient, which no closed rule
    // integrates exactly: it takes the composite rule on the quotient.
    let rule = match &chart {
        Chart::Rational(quotient) => OuterRule::Rational(Box::new(quotient.integrand())),
        Chart::Polynomial(c) => match (3 * p_u + 3 * p_v)
            .checked_sub(1)
            .and_then(newton_cotes_weights)
        {
            Some(wu) => OuterRule::Exact(wu, c),
            None => OuterRule::Composite(Box::new(c.integrand())),
        },
    };
    let (s_hull, (h_su, h_sv), normal, sup_f) = match certified_box(tb_u, tb_v) {
        Some(over) => (
            chart.point(over.0, over.1),
            chart.tangents(over.0, over.1),
            chart.normal(over.0, over.1),
            chart.flux(over.0, over.1).mag(),
        ),
        None => (
            refused_vec(),
            (refused_vec(), refused_vec()),
            refused_vec(),
            Interval::refused().mag(),
        ),
    };
    let p_bound = s_hull[0].mag() + s_hull[1].mag() + s_hull[2].mag();
    // Whole-box `sup|f|` and `sup g` are the PADS' levers only — the
    // vertex connectors and the sliver; the gap's is the column's,
    // below. The area RULE reads its own per-cell hulls ([`area_cell`]):
    // a whole-box hull inside a fixed-resolution midpoint rule is a pad
    // that does not shrink with the cell, which is how an ordinary
    // curved chart came out `DegenerateFace`.
    let sup_g = norm(normal);
    // The chart's own metric RATE, bounded above over the trim box:
    // the door crosses each cell's chart variation to metres with it
    // rather than taking a caller's length (`TrimChord`'s docs, and
    // #1368 for what a trusted perimeter costs). An UPPER bound is the
    // refusing direction in both consumers — it widens the envelope
    // pad, and it shrinks `area/perimeter` at the extent gate.
    let (rate_u, rate_v) = (norm_hi(h_su), norm_hi(h_sv));
    // `|G_f| ≤ sup|f|·(v extent)` and `|G_g| ≤ sup g·(v extent)`: the
    // lever the closure gap is paid at, `G` being what Green integrates
    // along `du`. The sups are over the column from the DOMAIN's `v₀` up,
    // which the flux's `G` integrates and which holds the area's, whose
    // columns start at the region's own lowest `v`.
    let v_reach = (kv_v.domain().1 - kv_v.domain().0).abs();
    let (col_normal, col_f) = column_sups(&chart, (tb_u, tb_v));
    let col_g = norm(col_normal).mag();
    // `cost` does not count the pieces an iso chord's knot and crossing
    // cuts add, in either rule (the exact rule's cells have always been
    // counted so). The area's reads are charged to the call's entry by
    // the cells they read ([`Run::charge_entry`], [`climb_area`]).
    let images = chords.iter().filter(|c| c.piece.is_some()).count();
    let along = match held.and_then(|face| face.rims) {
        Some(rims) => Along::held(rims),
        None => Along::of_trim(&rule, (kv_u, kv_v), chords),
    };
    let straight = match rule {
        OuterRule::Exact(..) => chords.len() - images,
        OuterRule::Composite(_) | OuterRule::Rational(_) => along.left,
    };
    let columns = (rule.reads_arcs()).then(|| Columns::of(net)).flatten();
    let by_arcs = ByArcs::of(chords, columns.as_ref());
    let piece_weights = |round: usize| PieceWeights {
        arc: columns.as_ref().map_or(0, Columns::w_arc),
        chord: rule.weight((p_u, p_v), round),
    };
    let cost = |round: usize| {
        let arcs = by_arcs.count();
        rule.round_cost((p_u, p_v), images - arcs, straight, round)
            + piece_weights(round).arc * arcs * (IMAGE_INIT_PIECES << round)
    };
    let mut run = Run::enter(window, &cost);
    run.charge_entry(along.work);
    let mut round = run.first();
    let mut pieces = IMAGE_INIT_PIECES << round;
    let vbreaks: Vec<f64> = kv_v.breakpoints().collect();
    let polygon = |m: usize| {
        Polygon::at(
            trim,
            m,
            &chart,
            (rate_u, rate_v),
            &vbreaks,
            rule.crossing_cut(),
        )
    };
    let area_rule = AreaRule {
        chart: &chart,
        net,
        trim_box: (tb_u, tb_v),
        sup_g: sup_g.mag(),
        col_g,
        v_reach,
        weight: w_trimmed_area(p_u, p_v),
    };
    // **The AREA is the face's, not the call's** ([`HeldFace`]): read on
    // entering the call where the face holds none that settled, then the
    // same for every round of the call ([`climb_area`]).
    let mut held = held;
    let mut entered = false;
    loop {
        let poly = polygon(pieces)?;
        let per_cell = |c: &TrimCell| {
            if chords[c.edge].piece.is_none() {
                rule.iso_pieces(pieces)
            } else {
                1
            }
        };
        let arcs = match &columns {
            Some(columns) => {
                let weights = piece_weights(round);
                Arcs::of(columns, &chart, &poly.cells, &by_arcs, weights)
            }
            None => Arcs::none(),
        };
        run.charge_entry(arcs.past);
        let ChordFlux {
            flux: flux_raw,
            removable: remainder,
        } = chord_polygon_flux(
            &rule,
            kv_u,
            kv_v,
            &poly.cells,
            &per_cell,
            &InnerRule {
                nc: &wv,
                pieces: rule.inner_pieces(round),
            },
            (&along, &arcs),
        );
        let (lune_f, narrows) = arcs.lunes(&poly.cells);
        // **Two of the terms below and one inside `chord_polygon_flux`
        // are not independently guarded, and saying so is cheaper than
        // implying they are.** The GAP term is guarded where its lever
        // is the column's (Q17: a chart whose integrand vanishes on the
        // trim box); where it is not, inside the closure check's
        // admitted region (`|Δ| ≤ the two brackets' slacks`) the VERTEX
        // pad bounds a displacement of the same size, so one covers the
        // other. They are kept apart because they bound different
        // things in general — the vertex pad pays for a connector from
        // a bracket's midpoint to a point inside THAT bracket, the gap
        // for a disagreement between two different brackets' midpoints
        // — and neither subsumes the other for arbitrary slacks.
        // Halving the SLIVER constant reds nothing: the `v`-crossing
        // bracket is thin at `f64` (measured `1.49e-30` on Q7's chart),
        // so the term is structurally right and numerically invisible
        // until the interval lane instantiates the door. The composite
        // rule's crossing-bracket COLUMN bound is unguarded for the same
        // reason (its site says so).
        //
        // §1(iii)'s constant, written whole: the mismatch sliver is
        // `½·w²·|ℓ′|` on EACH side of the definite cut and the
        // integrand over it is bounded by `sup|f|`, so the pad is
        // `w²·|ℓ′|·sup|f|` — [`Chord::sliver`] accumulates `w²·|ℓ′|` and
        // this multiplies it. An earlier spelling halved it; still ≥
        // the triangle it bounds, but not the ratified letter.
        let pad_f = lune_f
            + (poly.vertex_pad + poly.sliver) * sup_f
            + poly.gap_u * col_f * v_reach
            + poly.boundary_defect * p_bound;
        let flux = widen(flux_raw, pad_f);
        if !entered {
            entered = true;
            held = Some(climb_area(
                &mut run,
                &area_rule,
                held,
                (along.whole, along.work),
                (&poly, pieces),
                &polygon,
                band,
            )?);
        }
        let Some(face_area) = held else {
            unreachable!("the call's first round reads or holds the area")
        };
        let area = face_area.area;
        let bounds = FaceCutBounds { flux, area };
        // The lunes and what lies beside the arcs, each widening the flux both
        // ways, and the composite
        // arm's remainders are the part of its width a later round
        // removes; the vertex, sliver, gap and envelope pads are not.
        // The perimeter the extent gate levers by is the DOOR's,
        // derived from the cells (the round's and the area's, both upper
        // bounds) — not a caller's field. A lane that takes the caller's
        // is `work/quad/quad-face-extent-trusts-caller-perimeter.md`
        // (#1368, open), and this one deliberately does not join it.
        let perimeter = least(poly.perimeter, face_area.perimeter);
        let (stop, accepted) = run.ask(
            round,
            bounds,
            2.0 * narrows + remainder,
            AreaRounds::Held,
            accept,
            || face_extent::<T>(area, perimeter, band),
        )?;
        if let Some(out) = run.exit(round, stop, accepted, bounds) {
            return Ok(out);
        }
        round += 1;
        pieces *= 2;
    }
}

/// **The trim polygon at `m` pieces an image** ([`trim_cells`]), checked
/// closed, with what the lane pays on it: the levers its pads are read
/// at, and its perimeter.
struct Polygon {
    cells: Vec<TrimCell>,
    /// `Σ|Δu|` of the walk's in-bracket closure gaps.
    gap_u: f64,
    /// The same along `v`.
    gap_v: f64,
    /// An upper bound on the boundary's metric length (m): the cells'
    /// chart variation crossed by the chart's rate.
    perimeter: f64,
    /// `Σ` edge length times its envelope bound.
    boundary_defect: f64,
    /// `Σ chord·slack`: the connectors from bracket midpoints to the
    /// true endpoints.
    vertex_pad: f64,
    /// `Σ` lune area times `sup g` over its box.
    lune_g: f64,
    /// `Σ w²·|ℓ′|` over the exact rule's midpoint crossing cuts.
    sliver: f64,
    /// The `General` chords' part of `sliver`.
    arc_sliver: f64,
    winding: Winding,
}

impl Polygon {
    fn at(
        trim: &Trim,
        m: usize,
        chart: &Chart,
        (rate_u, rate_v): (f64, f64),
        vbreaks: &[f64],
        crossing: CrossingCut,
    ) -> Result<Self, PropsError> {
        let chords = &trim.chords[..];
        let cells = trim_cells(chords, m)?;
        let loops = trim.runs(&cells);
        if loops.iter().any(|l| l.len() < 3) {
            return Err(PropsError::QuadratureUnsupported {
                what: TRIM_NO_REGION,
            });
        }
        // **Each loop's walk must close.** Each chord's end has to meet the
        // next chord's start inside their brackets; the disagreement
        // that survives INSIDE them is real (two pcurves read one
        // shared vertex) and is paid at `|Δu|·sup|G_f|`, which is
        // exactly what the closing segment would contribute.
        let closing = |cells: &[TrimCell]| -> Vec<((f64, f64), f64)> {
            (trim.runs(cells).iter())
                .flat_map(|l| l.iter().zip(l.iter().cycle().skip(1)))
                .map(|(cell, next)| {
                    let gap = (cell.b.0 - next.a.0, cell.b.1 - next.a.1);
                    (gap, cell.slack + next.slack)
                })
                .collect()
        };
        for ((gu, gv), slack) in closing(&cells) {
            let d = (gu.powi(2) + gv.powi(2)).sqrt();
            if d.is_nan() || d > slack {
                return Err(PropsError::QuadratureUnsupported {
                    what: TRIM_OPEN_WALK,
                });
            }
        }
        // The walk closes as the caller gave it; what is summed below is read
        // on the ends as they are held to the chart, so a corner whose two
        // brackets hold it differently is paid as any other gap.
        let [du, dv] = chart.domain();
        let mut cells: Vec<TrimCell> = (cells.into_iter()).map(|c| c.held_to(du, dv)).collect();
        let (gap_u, gap_v) = closing(&cells)
            .iter()
            .fold((0.0, 0.0), |(u, v), ((gu, gv), _)| {
                (u + gu.abs(), v + gv.abs())
            });
        let mut edge_len = vec![0.0f64; chords.len()];
        for c in &cells {
            edge_len[c.edge] += c.var.0 * rate_u + c.var.1 * rate_v;
        }
        let perimeter: f64 = edge_len.iter().sum();
        let boundary_defect: f64 = chords
            .iter()
            .zip(&edge_len)
            .map(|(c, l)| l * c.env.mag())
            .sum();
        let mut lune_g = 0.0f64;
        let mut vertex_pad = 0.0f64;
        let (mut sliver, mut arc_sliver) = (0.0f64, 0.0f64);
        for c in &mut cells {
            let chord_len = ((c.b.0 - c.a.0).powi(2) + (c.b.1 - c.a.1).powi(2)).sqrt();
            // The chord polygon's vertices are the endpoint brackets'
            // MIDPOINTS, so the closed walk is exact structure; the
            // connectors from a midpoint to the true endpoint sweep at
            // most `chord·slack` of chart area, which is what this pays.
            vertex_pad += chord_len * c.slack;
            if let Some(chord) = Chord::of(c) {
                let left = chord.sliver(vbreaks, crossing);
                sliver += left;
                if !c.iso {
                    arc_sliver += left;
                }
            }
            let Some((bu, bv)) = c.hull else {
                continue;
            };
            let a = c.lune_pad;
            let (hf, hc) = match certified_box(bu, bv) {
                Some(ov) => (chart.flux(ov.0, ov.1), chart.normal(ov.0, ov.1)),
                None => (Interval::refused(), refused_vec()),
            };
            c.lune_f = a * hf.mag();
            lune_g += a * norm(hc).mag();
        }
        let winding = Winding::of(&cells, vertex_pad, gap_u);
        Ok(Self {
            cells,
            gap_u,
            gap_v,
            perimeter,
            boundary_defect,
            vertex_pad,
            lune_g,
            sliver,
            arc_sliver,
            winding,
        })
    }
}

/// **What the area rule reads a polygon with**: the chart and its net, the
/// pads' levers that do not move with the polygon, and the weight of one
/// area cell ([`w_trimmed_area`]).
struct AreaRule<'a> {
    chart: &'a Chart,
    net: &'a PatchNet<'a>,
    trim_box: (Interval, Interval),
    sup_g: f64,
    col_g: f64,
    v_reach: f64,
    weight: usize,
}

/// **What of a polygon lies in one band** ([`AreaRule::by_density`]), in
/// the frame of the band: `x` across it, `y` along it.
struct BandPart {
    /// `−∮ (y − y₀) dx` over the chords' parts in the band: the signed
    /// area of the polygon there, since the band's own edges have no `dx`.
    signed: Interval,
    /// `Σ` lune area of the cells that reach the band, each whole.
    lunes: f64,
    /// The box of those cells, `(x, y)`. `None` where none does.
    reach: Option<(Interval, Interval)>,
}

impl BandPart {
    /// The part of `cells` in the band `lo ≤ x ≤ hi`, `x` the chart's `v`
    /// where `along_v`; `None` where a cell's box is refused.
    fn of(cells: &[TrimCell], along_v: bool, [lo, hi]: [f64; 2], y0: f64) -> Option<Self> {
        let flip = |p: (f64, f64)| if along_v { (p.1, p.0) } else { p };
        let mut part = Self {
            signed: pt(0.0),
            lunes: 0.0,
            reach: None,
        };
        for c in cells {
            let (a, b) = (flip(c.a), flip(c.b));
            let slack = pt(c.slack).mag();
            let chord = (
                Interval::from_bounds(a.0.min(b.0), a.0.max(b.0)),
                Interval::from_bounds(a.1.min(b.1), a.1.max(b.1)),
            );
            let (x, y) = c.hull.map_or(chord, |(u, v)| {
                let (x, y) = if along_v { (v, u) } else { (u, v) };
                (Interval::hull(x, chord.0), Interval::hull(y, chord.1))
            });
            let (x, y) = (widen(x, slack), widen(y, slack));
            // Refused where either is.
            let ((left, right), _) = (x.ends()?.pair(), y.ends()?);
            if right < lo || hi < left {
                continue;
            }
            part.reach = Some(part.reach.map_or((x, y), |(rx, ry)| {
                (Interval::hull(rx, x), Interval::hull(ry, y))
            }));
            part.lunes += c.lune_pad;
            let (p, q) = (a.0.clamp(lo, hi), b.0.clamp(lo, hi));
            if p == q {
                continue;
            }
            let at =
                |x: f64| pt(a.1) + (pt(b.1) - pt(a.1)) * ((pt(x) - pt(a.0)) / (pt(b.0) - pt(a.0)));
            part.signed = part.signed + (pt(p) - pt(q)) * ((at(p) + at(q)) * pt(0.5) - pt(y0));
        }
        Some(part)
    }
}

/// One reading of a face's area on one polygon ([`AreaRule::read`]).
struct AreaReading {
    area: Interval,
    /// Whether a level's finer pieces could still settle it.
    finer: bool,
    /// Whether it is the density's ([`AreaRule::by_density`]).
    off_density: bool,
    /// The work it spent.
    spent: usize,
}

impl AreaRule<'_> {
    /// The hull of `g` over the cell `u × v` of the chart, and its slopes'
    /// bounds.
    fn cell(&self, u: ParamRange, v: ParamRange) -> (Interval, f64, f64) {
        match self.chart {
            Chart::Polynomial(c) => area_cell(
                c.su.as_ref(),
                c.sv.as_ref(),
                c.suu.as_ref(),
                c.suv.as_ref(),
                c.svv.as_ref(),
                Collapse::Over(u),
                Collapse::Over(v),
            ),
            Chart::Rational(q) => q.area_over(u, v),
        }
    }

    /// The range of `g` over `u × v`, and the cells it is read on: the
    /// window cut at the chart's knot lines, where `g` can jump, and in
    /// each cell its value at the middle and its slopes across the
    /// half-widths, within its hull there. The hull alone is the whole
    /// knot span's, however small the window.
    fn density(&self, u: ParamRange, v: ParamRange) -> (Interval, usize) {
        let cells = |w: ParamRange, kv: &KnotVector| {
            let knots: Vec<f64> = kv.breakpoints().collect();
            chord_area_cuts(w.start(), w.end(), &knots, 1)
        };
        // A window of no width is one cell of none.
        let sides = |cuts: &[f64]| -> Vec<(f64, f64)> {
            match cuts {
                [at] => vec![(*at, *at)],
                _ => cuts.windows(2).map(|w| (w[0], w[1])).collect(),
            }
        };
        let (us, vs) = (
            sides(&cells(u, self.net.knots_u())),
            sides(&cells(v, self.net.knots_v())),
        );
        let mut over: Option<Interval> = None;
        for &u in &us {
            for &v in &vs {
                let g = self.density_in_cell(u, v);
                over = Some(over.map_or(g, |o| Interval::hull(o, g)));
            }
        }
        (
            over.unwrap_or_else(Interval::refused),
            us.len().saturating_mul(vs.len()),
        )
    }

    /// [`Self::density`] on one cell, which no knot line crosses.
    fn density_in_cell(&self, u: (f64, f64), v: (f64, f64)) -> Interval {
        let (Some(over_u), Some(over_v)) = (ParamRange::new(u.0, u.1), ParamRange::new(v.0, v.1))
        else {
            return Interval::refused();
        };
        let (hull, g_u, g_v) = self.cell(over_u, over_v);
        let (um, vm) = (cell_locator(u.0, u.1), cell_locator(v.0, v.1));
        let at = match self.chart {
            Chart::Polynomial(c) => area_at(
                c.su.as_ref(),
                c.sv.as_ref(),
                Collapse::At(um),
                Collapse::At(vm),
            ),
            Chart::Rational(q) => q.area_column(um)(vm),
        };
        widen(at, cell_spread(u, v, (g_u, g_v))).clamped_to(lo_or_refuse(hull), certified_hi(hull))
    }

    /// **The face's area off its density's range, band by band**:
    /// `Σ inf g·a ≤ A ≤ Σ sup g·a` over [`DENSITY_BANDS`] bands of the
    /// trim box, `a` the region's chart area in the band, with the part of
    /// its half-width a level halves. `None` where a hull is refused. `cells`
    /// counts what it reads.
    ///
    /// The bands cross the axis the trim box covers more of. A band's `a`
    /// is Green's sum at `g ≡ 1`, `∮ y dx`, over the chords' parts in it
    /// (the band's own edges have no `dx`), widened by the lunes that
    /// reach the band and by the vertex connectors and closure gaps. Its
    /// `g` is read over the band by the range of the boundary's pieces in
    /// it: every point of the region has the boundary above and below it
    /// in its own column. The envelope is paid in metres, as in the cell
    /// rule. The bracket reads the region as covered once, which a trim
    /// loop's is: it is a simple closed curve.
    ///
    /// It asks nothing of how thin the region is beyond `a` itself, where
    /// the cell rule's `u` pads are the size of the chords' climb and a
    /// strip needs as many cells as it is thin. So it is a bound no wider
    /// than the lever takes, and no measure of the area past that.
    ///
    /// It takes `g` for a function with bounded slopes only inside a knot
    /// cell, which the chart's own polynomial or quotient there is; at a
    /// knot line `g` may jump, and [`Self::density`] cuts there.
    fn by_density(&self, poly: &Polygon, cells: &mut usize) -> Option<(Interval, f64)> {
        // The region is clamped to both of the trim box's ranges, so both
        // must hold it.
        let (box_u, box_v) = (
            self.trim_box.0.ends()?.pair(),
            self.trim_box.1.ends()?.pair(),
        );
        let (du, dv) = (self.net.knots_u().domain(), self.net.knots_v().domain());
        let covers = |b: (f64, f64), d: (f64, f64)| (b.1 - b.0) / (d.1 - d.0);
        let along_v = covers(box_v, dv) > covers(box_u, du);
        // `x` runs across the bands and `y` along them.
        let (across, along, (dx, dy), gap) = if along_v {
            (box_v, box_u, (dv, du), poly.gap_v)
        } else {
            (box_u, box_v, (du, dv), poly.gap_u)
        };
        if across.1 <= across.0 {
            return None;
        }
        // The chart is read within the trim box, as every sup of the lane.
        let within = |b: (f64, f64), held: (f64, f64), d: (f64, f64)| {
            let (lo, hi) = (held.0.max(d.0), held.1.min(d.1));
            (lo <= hi).then(|| ParamRange::new(b.0.clamp(lo, hi), b.1.clamp(lo, hi)))?
        };
        let mut cuts = vec![f64::NEG_INFINITY];
        cuts.extend(algebra::range_grid_points(
            across.0,
            across.1,
            DENSITY_BANDS,
            &[],
        ));
        cuts.push(f64::INFINITY);
        let connectors = poly.vertex_pad + gap * (dy.1 - dy.0).abs();
        let (mut area, mut halved) = (pt(0.0), 0.0f64);
        for band in cuts.windows(2) {
            let BandPart {
                signed,
                lunes,
                reach,
            } = BandPart::of(&poly.cells, along_v, [band[0], band[1]], dy.0)?;
            // No boundary in the band's columns, so no region either.
            let Some((x, y)) = reach else { continue };
            let (x, y) = (x.ends()?.pair(), y.ends()?.pair());
            let x = (x.0.max(band[0]), x.1.min(band[1]));
            let (x, y) = (within(x, across, dx)?, within(y, along, dy)?);
            let (u, v) = if along_v { (y, x) } else { (x, y) };
            let (g, read) = self.density(u, v);
            *cells = cells.saturating_add(read);
            if !g.is_certified() {
                return None;
            }
            // `∮ y dx` is the area's negative, and `∮ x dy` the area.
            let signed = if along_v { -signed } else { signed };
            area = area + g * widen(signed, lunes + connectors);
            halved += certified_hi(g) * lunes;
        }
        Some((poly.winding.area(widen(area, poly.boundary_defect)), halved))
    }

    /// The density's reading on `poly`, charged, where it settles the area
    /// or finer pieces could settle it. `spent` counts it either way.
    fn read_density(
        &self,
        run: &mut Run<'_>,
        poly: &Polygon,
        band: Band,
        spent: &mut usize,
    ) -> Option<AreaReading> {
        // Each band looks at every chord, and reads the chart on its own
        // cells.
        let mut cells = poly.cells.len();
        let read = self.by_density(poly, &mut cells);
        let work = cells.saturating_mul(self.weight);
        run.charge_entry(work);
        *spent = spent.saturating_add(work);
        let (area, halved) = read?;
        let needs = band.escalate() * poly.perimeter;
        let met = lever_met(area);
        let finer = if met {
            lo_or_refuse(area) <= needs && lo_or_refuse(area) + 2.0 * halved > needs
        } else {
            lever_in_reach(area, halved)
        };
        // Where the whole range misses the gate's threshold, no reading of
        // this face clears it.
        let clear_or_never = lo_or_refuse(area) > needs || certified_hi(area) <= needs;
        (finer || (met && clear_or_never)).then_some(AreaReading {
            area,
            finer,
            off_density: true,
            spent: *spent,
        })
    }

    /// **One reading of the face's area on `poly`**: at each chord's
    /// share of the `u` cells; where that does not settle
    /// ([`area_settled`]), off the density's range
    /// ([`Self::by_density`]), if it settles or finer pieces could settle
    /// it; and at the whole count otherwise. Each read is charged
    /// ([`Run::charge_entry`]).
    ///
    /// Where the last level's area came off the density (`density_first`),
    /// the density is read first and the share only where it does not
    /// answer: the share doubles with the level, and missed at a coarser
    /// one.
    ///
    /// The part of the cell rule's half-width a level halves is the
    /// `General` chords' `u` pads and mismatches, their lunes and their
    /// crossing slivers; of the density's, the lunes.
    fn read(
        &self,
        run: &mut Run<'_>,
        poly: &Polygon,
        band: Band,
        density_first: bool,
    ) -> AreaReading {
        let mut spent = 0usize;
        if density_first && let Some(read) = self.read_density(run, poly, band, &mut spent) {
            return read;
        }
        let mut scale = 1.0;
        loop {
            let (raw, read, whole, u_pads) = match self.chart {
                Chart::Polynomial(c) => {
                    let (su, sv) = (c.su.as_ref(), c.sv.as_ref());
                    chord_polygon_area(
                        &|u, v| self.cell(u, v),
                        &|u| Box::new(move |v| area_at(su, sv, Collapse::At(u), Collapse::At(v))),
                        self.net.knots_u(),
                        self.net.knots_v(),
                        &poly.cells,
                        scale,
                    )
                }
                Chart::Rational(q) => chord_polygon_area(
                    &|u, v| self.cell(u, v),
                    &|u| Box::new(q.area_column(u)),
                    self.net.knots_u(),
                    self.net.knots_v(),
                    &poly.cells,
                    scale,
                ),
            };
            let work = read.saturating_mul(self.weight);
            run.charge_entry(work);
            spent = spent.saturating_add(work);
            let area = poly.winding.area(widen(
                raw,
                poly.lune_g
                    + (poly.vertex_pad + poly.sliver) * self.sup_g
                    + poly.gap_u * self.col_g * self.v_reach
                    + poly.boundary_defect,
            ));
            if whole || scale.is_infinite() || area_settled(area, poly.perimeter, band) {
                let halved = u_pads + poly.lune_g + poly.arc_sliver * self.sup_g;
                return AreaReading {
                    area,
                    finer: !lever_met(area) && lever_in_reach(area, halved),
                    off_density: false,
                    spent,
                };
            }
            if !density_first && let Some(read) = self.read_density(run, poly, band, &mut spent) {
                return read;
            }
            scale = f64::INFINITY;
        }
    }
}

/// The lesser of two floats, `NaN` where either is: `f64::min` answers
/// the other operand there, so a bound that is no number would read as
/// one.
fn least(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// **Whether `area` is narrow enough for the one decision it serves**,
/// the convergence meter's lever: `hi ≤ 3·lo` puts its middle within a
/// factor 2 of the true area ([`area_settled`]). A refused enclosure is
/// not.
fn lever_met(area: Interval) -> bool {
    certified_hi(area) <= 3.0 * lo_or_refuse(area)
}

/// **Whether `area` could meet the lever with `halved`, the half-width a
/// level halves, taken off.** The two readings hold one true area but not
/// one middle: the part taken off can come wholly off the low end, which
/// is where it helps `hi ≤ 3·lo` most, so the best reading left is
/// `[lo + 2·halved, hi]`. Taking it off both ends alike would decline a
/// level that raises the low end alone.
fn lever_in_reach(area: Interval, halved: f64) -> bool {
    certified_hi(area) <= 3.0 * (lo_or_refuse(area) + 2.0 * halved)
}

/// **What building the polygon of `cells` costs**, in the question's unit
/// ([`super::run::KERNEL_QUESTION_WORK`]): a cell of the area's weight for
/// each piece, whose insertions ([`image_pieces`]) and chart hulls
/// ([`Polygon::at`]) are its own. The knots the image is stored on are not
/// charged (`docs/DESIGN.md` `[tolerance.measure]`): a build reads each of
/// them a fixed number of times, whatever its pieces, so the charge
/// outgrows them as a climb goes on, and the budget ends it.
fn polygon_build_work(cells: &[TrimCell], weight: usize) -> usize {
    cells.len().saturating_mul(weight)
}

/// The pieces an image is cut into at `level` of the area, where that is
/// a count.
fn level_pieces(level: usize) -> Option<usize> {
    let doublings = u32::try_from(level).ok()?;
    (doublings < IMAGE_INIT_PIECES.leading_zeros()).then(|| IMAGE_INIT_PIECES << doublings)
}

/// **The face's area, refined against the decision it serves**
/// ([`lever_met`]) and then held ([`HeldFace`]).
///
/// **The decision is the convergence meter's.** A walk reads a face's
/// area through its middle, the lever its flux width is metered over
/// ([`mean_boundary_displacement`](super::run::mean_boundary_displacement)),
/// and accepts no round, so it never asks the extent gate
/// (`work/quad/no-walk-asks-the-face-extent-gate.md`). Where a caller
/// does accept one, the gate reads the area as held
/// ([`AreaRounds::Held`]).
///
/// A face that holds a settled area reads nothing. Otherwise the call
/// reads the level after the one held (level 0 where none is), each
/// level the polygon at [`level_pieces`] pieces an image, the rounds' own
/// lever: the entering round's polygon where the two agree. It goes on
/// to the next level where all of these hold:
///
/// - the lever is not met (or, on the density's reading, the extent gate
///   is not clear of its threshold: [`AreaRule::read`]);
/// - it is in reach of the part a level halves ([`lever_in_reach`]). The
///   rest (the iso chords' cells, the `v` cells, the vertex connectors,
///   the closure gaps, the envelope) stands at about its width at every
///   level, and where it alone misses the lever no level is taken. A
///   level can narrow it a little (a hull is read over a smaller cell),
///   so a close case can decline a level that would have met the lever.
///   That costs width and never soundness: the caller is answered the
///   reading as it stands, which carries its own width;
/// - the next level's piece count is one, and the call's budget admits
///   that level's estimate, twice this one's reads and its polygon's
///   build;
/// - that level's polygon is one: where its image refuses the finer cut,
///   the area already read stands and is settled.
///
/// A reading the lever ends is held as settled, so no later window
/// climbs it again: "settled" says no level is worth taking, not that
/// the lever is met. An unmet lever leaves the area and the flux bounds
/// they were; what it costs is the meter, whose middle may be off the
/// true area by more than a factor 2. One the budget ends goes on in a later window.
///
/// **Every level charges the call** ([`Run::charge_entry`]): its reads,
/// and the build of a polygon the round did not already have
/// ([`polygon_build_work`]), which grows with the level whatever the
/// chords are, so the budget ends every climb. The first level read runs
/// whatever it costs, as a call's first round does. What a resuming
/// caller spends on it next ([`Run::hold`]) is nothing once it settles,
/// and that estimate before.
fn climb_area(
    run: &mut Run<'_>,
    rule: &AreaRule<'_>,
    held: Option<HeldFace>,
    (rims, rims_work): (Option<Interval>, usize),
    (entering, entering_m): (&Polygon, usize),
    polygon: &dyn Fn(usize) -> Result<Polygon, PropsError>,
    band: Band,
) -> Result<HeldFace, PropsError> {
    // What a caller resuming the face spends on its rims again: nothing
    // where it hands their sum back.
    let again = if rims.is_some() { 0 } else { rims_work };
    if let Some(face) = held.filter(|face| face.settled) {
        run.hold(face, again);
        return Ok(face);
    }
    let mut last = held;
    let mut level = held.map_or(0, |face| face.level + 1);
    let mut m = IMAGE_INIT_PIECES << level;
    loop {
        let owned;
        let poly = if m == entering_m {
            entering
        } else {
            owned = match (polygon(m), last) {
                (Ok(poly), _) => poly,
                // A level finer than the one held is only a narrower
                // reading: where its polygon refuses, the face keeps the
                // area it has.
                (Err(_), Some(face)) => {
                    let face = HeldFace {
                        settled: true,
                        ..face
                    };
                    run.hold(face, again);
                    return Ok(face);
                }
                (Err(refusal), None) => return Err(refusal),
            };
            run.charge_entry(polygon_build_work(&owned.cells, rule.weight));
            &owned
        };
        let AreaReading {
            area,
            finer,
            off_density,
            spent,
        } = rule.read(run, poly, band, last.is_some_and(|face| face.off_density));
        let finer = level_pieces(level + 1).filter(|_| finer);
        let face = HeldFace {
            area,
            perimeter: poly.perimeter,
            level,
            settled: finer.is_none(),
            off_density,
            rims,
            entry: held.map_or(0, |face| face.entry),
        };
        let Some(pieces) = finer else {
            run.hold(face, again);
            return Ok(face);
        };
        let next = spent
            .saturating_add(polygon_build_work(&poly.cells, rule.weight))
            .saturating_mul(2);
        if !run.admits(next) {
            run.hold(face, next.saturating_add(again));
            return Ok(face);
        }
        last = Some(face);
        level += 1;
        m = pieces;
    }
}

#[cfg(test)]
mod arc_rows;
#[cfg(test)]
mod corner_rows;
#[cfg(test)]
mod iso_rows;
#[cfg(test)]
mod lune_winding_fuzz;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::super::patch::nurbs_patch_face_rounds;
    use super::super::run::LaneEnd;
    use super::lune_winding_fuzz::{point_at, winds};
    use super::*;
    use crate::props::quad::test_target::{
        self, CALIBRATING_FACE_WORK, bounds_of, encloses, met, patch, to_target,
    };

    use geom_core::Tol;
    use geom_core::test_support::RawEnds as _;

    /// **A near-vertical chord's area is read inside the chart.** The
    /// triangle with a chord from `(1.1e-28, 0.35)` down to the corner, a
    /// chord of the lofted cylinder's trim at ε = 1e-12, under `g ≡ 1`
    /// and a cell reading that refuses outside the unit chart, as a
    /// rational chart's block hulls do: the area is the triangle's,
    /// `0.175`.
    ///
    /// Red against reading `ℓ` at the chord's low end unclamped, which
    /// rounds to `−5.6e-17` and asks the hull below the chart, and against
    /// an enclosure that holds the area only by being wide.
    #[test]
    fn a_near_vertical_chords_area_is_read_inside_the_chart() {
        let inside = |r: ParamRange| r.start() >= 0.0 && r.end() <= 1.0;
        let cell_reading = |u: ParamRange, v: ParamRange| {
            if inside(u) && inside(v) {
                (Interval::from_bounds(1.0, 1.0), 0.0, 0.0)
            } else {
                (Interval::refused(), f64::INFINITY, f64::INFINITY)
            }
        };
        let g_at = |_: f64| -> Box<dyn Fn(f64) -> Interval> {
            Box::new(|_: f64| Interval::from_bounds(1.0, 1.0))
        };
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let cell = |a, b| TrimCell {
            edge: 0,
            a,
            b,
            hull: None,
            lune_pad: 0.0,
            var: (0.0, 0.0),
            slack: 0.0,
            iso: false,
            piece: None,
            lune_f: 0.0,
        };
        let top = (1.104_405_267_309_416_5e-28, 0.35);
        let cells = [
            cell(top, (0.0, 0.0)),
            cell((0.0, 0.0), (1.0, 0.0)),
            cell((1.0, 0.0), top),
        ];
        let (area, ..) = chord_polygon_area(&cell_reading, &g_at, &kv, &kv, &cells, 1.0);
        let area = if area.hi() < 0.0 { -area } else { area };
        assert!(
            area.is_certified() && area.lo() <= 0.175 + 1e-12 && area.hi() >= 0.175 - 1e-12,
            "the triangle's area: {area:?}"
        );
        assert!(
            area.hi() - area.lo() <= 1e-12,
            "the triangle's area is read to its rounding, not across the chart: {area:?}, {:e} wide",
            area.hi() - area.lo()
        );
    }

    /// **The area pass reads the region's cells, not each chord's.** The
    /// unit square under `g ≡ 1`, its top walked as 256 chords and its
    /// bottom as one: each top chord takes one of the 64 `u` cells its
    /// width is a share of, so the pass reads its 64-cell column once
    /// per top chord and the bottom's 64 cells, about `65·(64 + 256)`
    /// cells where 64 per chord read `65·64·256`, and the area is the
    /// square's.
    ///
    /// Red against laying [`CHORD_AREA_CELLS`] under every chord.
    #[test]
    fn the_area_pass_reads_the_regions_cells_not_each_chords() {
        let n = 256u32;
        let cell_reading =
            |_: ParamRange, _: ParamRange| (Interval::from_bounds(1.0, 1.0), 0.0, 0.0);
        let g_at = |_: f64| -> Box<dyn Fn(f64) -> Interval> {
            Box::new(|_: f64| Interval::from_bounds(1.0, 1.0))
        };
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let cell = |a, b| TrimCell {
            edge: 0,
            a,
            b,
            hull: None,
            lune_pad: 0.0,
            var: (0.0, 0.0),
            slack: 0.0,
            iso: false,
            piece: None,
            lune_f: 0.0,
        };
        let mut cells = vec![cell((0.0, 0.0), (1.0, 0.0)), cell((1.0, 0.0), (1.0, 1.0))];
        cells.extend((0..n).map(|i| {
            let (a, b) = (
                f64::from(n - i) / f64::from(n),
                f64::from(n - i - 1) / f64::from(n),
            );
            cell((a, 1.0), (b, 1.0))
        }));
        cells.push(cell((0.0, 1.0), (0.0, 0.0)));
        let (area, read, ..) = chord_polygon_area(&cell_reading, &g_at, &kv, &kv, &cells, 1.0);
        let area = if area.hi() < 0.0 { -area } else { area };
        assert!(
            area.is_certified() && area.lo() <= 1.0 + 1e-12 && area.hi() >= 1.0 - 1e-12,
            "the square's area: {area:?}"
        );
        let n = n as usize;
        assert!(
            read <= (CHORD_AREA_CELLS + 1) * (2 * CHORD_AREA_CELLS + n),
            "the pass read {read} cells for {n} top chords"
        );
        assert!(
            read >= n * CHORD_AREA_CELLS,
            "the pass read {read} cells, under one column for each of {n} top chords"
        );
    }

    /// **The area pass's pad holds a `g` that bends inside a cell.** The
    /// region under the slanted top `v = ½ + ½u` over the unit square,
    /// walked as 37 chords, under `g = 1 + 8u²` with its exact hull and
    /// `u` slope over each cell: the midpoint rule alone misses
    /// `∫(1 + 8u²)(½ + ½u) du = 37/12` by the cells' `h²` term, so the
    /// area holds it only by the `½h_u·sup|∂_u g|` pad (and the chord's
    /// mismatch term), and the pad stays first order: the enclosure is
    /// no wider than a twentieth of the area. The pass reads a column
    /// under each chord.
    ///
    /// Red against dropping the `u` pad (the enclosure is a point beside
    /// the area), and against a count that stops counting.
    #[test]
    fn the_area_pass_pads_a_g_that_bends_inside_a_cell() {
        let n = 37u32;
        let g = |u: f64| 1.0 + 8.0 * u * u;
        let cell_reading = |u: ParamRange, _: ParamRange| {
            let (a, b) = (u.start(), u.end());
            let lo = if a <= 0.0 && b >= 0.0 {
                0.0
            } else {
                (a * a).min(b * b)
            };
            let hi = (a * a).max(b * b);
            (
                Interval::from_bounds(1.0 + 8.0 * lo, 1.0 + 8.0 * hi),
                16.0 * a.abs().max(b.abs()),
                0.0,
            )
        };
        let g_at = move |u: f64| -> Box<dyn Fn(f64) -> Interval> {
            let at = g(u);
            Box::new(move |_: f64| Interval::from_bounds(at, at))
        };
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let cell = |a, b| TrimCell {
            edge: 0,
            a,
            b,
            hull: None,
            lune_pad: 0.0,
            var: (0.0, 0.0),
            slack: 0.0,
            iso: false,
            piece: None,
            lune_f: 0.0,
        };
        let top = |u: f64| 0.5 + 0.5 * u;
        let mut cells = vec![cell((0.0, 0.0), (1.0, 0.0)), cell((1.0, 0.0), (1.0, 1.0))];
        cells.extend((0..n).map(|i| {
            let (a, b) = (
                f64::from(n - i) / f64::from(n),
                f64::from(n - i - 1) / f64::from(n),
            );
            cell((a, top(a)), (b, top(b)))
        }));
        cells.push(cell((0.0, 0.5), (0.0, 0.0)));
        let (area, read, ..) = chord_polygon_area(&cell_reading, &g_at, &kv, &kv, &cells, 1.0);
        let area = if area.hi() < 0.0 { -area } else { area };
        let truth = 37.0 / 12.0;
        assert!(
            area.is_certified() && area.lo() <= truth && area.hi() >= truth,
            "the region's area {truth} escapes {area:?}"
        );
        assert!(
            area.width() <= truth / 20.0,
            "the pad is not first order: {area:?} for an area of {truth}"
        );
        let n = n as usize;
        assert!(
            read >= n * CHORD_AREA_CELLS,
            "the pass read {read} cells, under one column for each of {n} top chords"
        );
    }

    /// The area pass's reads on a rational face's round-0 cells, at the
    /// share and at the whole count, and round 0's own cost, the straight
    /// chords' reading and the arcs' in it: what
    /// [`trimmed_rounds`] reads and charges on entering, read here from
    /// the same cells.
    fn rational_area_reads(
        net: &PatchNet<'_>,
        chords: &[TrimChord],
        m: usize,
    ) -> (usize, usize, usize) {
        let (tb_u, tb_v) = trim_box(chords);
        let chart = Chart::of(net, (tb_u, tb_v), AreaReads::Asked).unwrap();
        let cells = trim_cells(chords, m).unwrap();
        let Chart::Rational(q) = &chart else {
            panic!("a rational fixture reads a rational chart")
        };
        let (kv_u, kv_v) = (net.knots_u(), net.knots_v());
        let read = |scale: f64| {
            chord_polygon_area(
                &|u, v| q.area_over(u, v),
                &|u| Box::new(q.area_column(u)),
                kv_u,
                kv_v,
                &cells,
                scale,
            )
            .1
        };
        let rule = OuterRule::Rational(Box::new(q.integrand()));
        let images = chords.iter().filter(|c| c.piece.is_some()).count();
        let along = Along::of_trim(&rule, (kv_u, kv_v), chords);
        let degrees = (kv_u.degree(), kv_v.degree());
        let columns = Columns::of(net).expect("weights along u alone");
        let weights = PieceWeights {
            arc: columns.w_arc(),
            chord: rule.weight(degrees, 0),
        };
        let by = ByArcs::of(chords, Some(&columns));
        let past = Arcs::of(&columns, &chart, &cells, &by, weights).past;
        (
            read(1.0),
            read(f64::INFINITY),
            rule.round_cost(degrees, 0, along.left, 0)
                + along.work
                + weights.arc * images * m
                + past,
        )
    }

    /// **The area climbs only where it is not the answer, and charges
    /// each count it reads.** Faces `0 ≤ u ≤ 1` under a bulged top, one
    /// round, the caller accepting; each call spends round 0's cost and
    /// the area cells it read at [`w_trimmed_area`], exactly: at each
    /// level below the one it holds, the share, the density's cells and
    /// the whole count (a level the share settled would have been held,
    /// and no thin region here has its density read narrower),
    /// and at the held level the share, and the other two where the share
    /// did not settle. Level `ℓ` is the polygon at `IMAGE_INIT_PIECES · 2^ℓ`
    /// pieces an image ([`climb_area`]):
    ///
    /// - (2, 1) rational, weights 1 : 40 : 1 along `u`, above `v = 0.3`, and
    ///   (2, 2), 1 : 40 : 1, from `v = 0`: neither settles on round 0's
    ///   polygon (the second reads about `[−4.06, 9.29]` there), so each climbs past level
    ///   0 and is accepted on an area whose middle is within 3 of its
    ///   ends;
    /// - (2, 1), 1 : 2 : 1, from `v = 0`: the share settles at level 0,
    ///   and the call reads it alone, under a quarter of the whole
    ///   count's cells.
    ///
    /// Red against settling on round 0's polygon (the first two refuse or
    /// read wide), against charging only the last count read, and against
    /// climbing where the share settles.
    #[test]
    fn the_area_pass_climbs_only_where_the_share_is_not_the_answer() {
        let faces: [(&str, reference::Chart, f64, bool); 3] = [
            (
                "(2, 1) 1:40:1",
                curved_rational((2, 1), (&[], &[]), &|i, _| [1.0, 40.0, 1.0][i]),
                0.3,
                true,
            ),
            (
                "(2, 2) 1:40:1",
                curved_rational((2, 2), (&[], &[0.4]), &|i, _| [1.0, 40.0, 1.0][i]),
                0.0,
                true,
            ),
            (
                "(2, 1) 1:2:1",
                curved_rational((2, 1), (&[], &[]), &|i, _| [1.0, 2.0, 1.0][i]),
                0.0,
                false,
            ),
        ];
        for (label, chart, bottom, climbs) in &faces {
            let (ku, kvv, control) = net_of(chart);
            let net = patch(&ku, &kvv, &control, &chart.weights);
            let chords = vec![
                iso((0.0, *bottom), (1.0, *bottom)),
                iso((1.0, *bottom), (1.0, 0.8)),
                general(&[(1.0, 0.8), (0.5, 0.95), (0.0, 0.85)], 0.0),
                iso((0.0, 0.85), (0.0, *bottom)),
            ];
            let mut seen = None;
            let run = trimmed_patch_face_rounds::<f64>(
                &net,
                &[&chords],
                Band::linear(Tol::witness()).unwrap(),
                RoundWindow {
                    first: 0,
                    last: 0,
                    budget: crate::props::quad::KERNEL_QUESTION_WORK,
                },
                None,
                &mut |b, _| {
                    seen = Some(b.area);
                    Ok(true)
                },
            );
            let area = seen.unwrap_or_else(|| panic!("{label}: no round was read: {run:?}"));
            let out = run.unwrap_or_else(|e| {
                panic!("{label}: the face is ordinary; its area read {area:?}, and {e:?}")
            });
            assert!(
                area.lo() > 0.0 && area.hi() <= 3.0 * area.lo(),
                "{label}: {area:?}"
            );
            let held = out.held.expect("the trimmed lane holds its area");
            assert!(held.settled, "{label}: {held:?}");
            assert_eq!(held.level > 0, *climbs, "{label}: {held:?}");
            let w = w_trimmed_area(ku.degree(), kvv.degree());
            let at = |level: usize| rational_area_reads(&net, &chords, IMAGE_INIT_PIECES << level);
            let (_, _, round_0) = at(0);
            // Each band's own cells, and a look at every chord.
            let density = |level: usize| {
                DENSITY_BANDS * (1 + kvv.interior_knots().count())
                    + trim_cells(&chords, IMAGE_INIT_PIECES << level)
                        .unwrap()
                        .len()
            };
            let below: usize = (0..held.level)
                .map(|level| {
                    let (share, whole, _) = at(level);
                    share + density(level) + whole
                })
                .sum();
            let (share, whole, _) = at(held.level);
            // Level 0 is round 0's own polygon; each later one is built.
            let built: usize = (1..=held.level)
                .map(|level| {
                    polygon_build_work(&trim_cells(&chords, IMAGE_INIT_PIECES << level).unwrap(), w)
                })
                .sum();
            let spent = |last: usize| round_0 + built + (below + last) * w;
            assert!(
                out.spent == spent(share)
                    || out.spent == spent(share + density(held.level) + whole),
                "{label}: the call spent {} against round 0's {round_0}, {below} cells below \
                 level {} and {share} at its share and {whole} at its whole count",
                out.spent,
                held.level
            );
            if !*climbs {
                assert_eq!(out.spent, spent(share), "{label}: the share alone");
                assert!(
                    share * 4 < whole,
                    "{label}: the share read {share} of {whole}"
                );
            }
        }
    }

    /// **The area pass is priced, once.** The flat unit square under a
    /// bulged `General` top, one round: the call spends the round's cost
    /// and the area pass's cells at [`w_trimmed_area`] (at least 64 `u`
    /// cells under the top, each with its 64-cell column). The area
    /// settles, so the face holds it ([`HeldFace`]) and the cost it
    /// states for the next round is that round's alone: a caller
    /// resuming the face hands the held area back and reads none.
    ///
    /// Red against charging the pass nothing ([`Run::charge_entry`]), and
    /// against charging a resuming caller for an area it holds.
    #[test]
    fn the_area_pass_is_charged_to_the_calls_entry() {
        let (ku, kvv, control, w) = flat_chart(3.0);
        let net = patch(&ku, &kvv, &control, &w);
        let chords = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, 1.0)),
            general(&[(1.0, 1.0), (0.5, 0.9), (0.0, 1.0)], 0.0),
            iso((0.0, 1.0), (0.0, 0.0)),
        ];
        let out = trimmed_patch_face_rounds::<f64>(
            &net,
            &[&chords],
            Band::linear(Tol::witness()).unwrap(),
            RoundWindow {
                first: 0,
                last: 0,
                budget: crate::props::quad::KERNEL_QUESTION_WORK,
            },
            None,
            &mut |_, _| Ok(false),
        )
        .unwrap();
        let poly = PolyChart::of(&net);
        let rule = OuterRule::Exact(Vec::new(), &poly);
        let entry = CHORD_AREA_CELLS * CHORD_AREA_CELLS * w_trimmed_area(1, 1);
        assert_eq!(out.round, 0, "one round: {out:?}");
        assert!(
            out.spent >= rule.round_cost((1, 1), 1, 3, 0) + entry,
            "the call spent {} against round 0's {} and an area pass of at least {entry}",
            out.spent,
            rule.round_cost((1, 1), 1, 3, 0)
        );
        assert!(out.held.is_some_and(|h| h.settled), "{:?}", out.held);
        assert_eq!(
            out.next_cost,
            rule.round_cost((1, 1), 1, 3, 1),
            "the next round's cost is round 1's alone, the area held"
        );
    }

    // ---------------------------------------------------------------
    // TRIM-2 PR-1 — the trimmed-region lane (Q1–Q7)
    //
    // Every chart here is hand-built and key-free, and every truth is
    // a closed form: the flat `z = c` bilinear patch has `S_u×S_v ≡ ẑ`,
    // so `f = ⟨S, S_u×S_v⟩ ≡ c` and `g ≡ 1` — which turns "the flux of
    // a curved trim region" into "c times its chart area", a number a
    // reader can check by hand.
    // ---------------------------------------------------------------

    /// The flat chart `S(u, v) = (u, v, c)` on `[0,1]²`, bilinear.
    fn flat_chart(c: f64) -> (KnotVector, KnotVector, Vec<RVec3>, Vec<f64>) {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let mut control = Vec::new();
        for i in 0..2 {
            for j in 0..2 {
                control.push([pt(f64::from(i)), pt(f64::from(j)), pt(c)]);
            }
        }
        (kv.clone(), kv, control, vec![1.0; 4])
    }

    /// One exact chord of a trim polygon (an iso image's class):
    /// endpoints by structure, no arc, no lune.
    pub(super) fn iso(a: (f64, f64), b: (f64, f64)) -> TrimChord {
        TrimChord {
            a: (pt(a.0), pt(a.1)),
            b: (pt(b.0), pt(b.1)),
            piece: None,
            forward: true,
            env: pt(0.0),
        }
    }

    /// A `General` chord: the single-span Bézier image through
    /// `points`, walked forward.
    fn general(points: &[(f64, f64)], env: f64) -> TrimChord {
        let p = points.len() - 1;
        let mut knots = vec![0.0; p + 1];
        knots.extend(std::iter::repeat_n(1.0, p + 1));
        let (a, b) = (points[0], points[points.len() - 1]);
        TrimChord {
            a: (pt(a.0), pt(a.1)),
            b: (pt(b.0), pt(b.1)),
            piece: Some(
                TrimPiece::new(
                    KnotVector::clamped(knots, p).unwrap(),
                    points.iter().map(|q| (pt(q.0), pt(q.1))).collect(),
                    vec![1.0; points.len()],
                )
                .unwrap(),
            ),
            forward: true,
            env: pt(env),
        }
    }

    /// `piece` with its first control point moved to `p`, minted again.
    fn first_point_at(piece: &TrimPiece, p: RPt2) -> TrimPiece {
        let mut control = piece.control().to_vec();
        control[0] = p;
        TrimPiece::new(piece.knots().clone(), control, piece.weights().to_vec()).unwrap()
    }

    /// A CURVED chart of bidegree `(pu, pv)` with one interior knot per
    /// direction, off the round's uniform piece grid, and a net that is
    /// linear-precision in NEITHER direction — so `g = |S_u×S_v|` is a
    /// real function with real Lipschitz constants and the area rule is
    /// no longer inert.
    ///
    /// Adopted from the t2q-r2 reviewer probe `curved_chart` that first
    /// executed the whole-box-hull refusal; the shape and the constants
    /// are that probe's.
    fn curved_chart(pu: usize, pv: usize) -> (KnotVector, KnotVector, Vec<RVec3>, Vec<f64>) {
        let kv = |p: usize, k: f64| {
            let mut v = vec![0.0; p + 1];
            v.push(k);
            v.extend(std::iter::repeat_n(1.0, p + 1));
            KnotVector::clamped(v, p).unwrap()
        };
        let (ku, kvv) = (kv(pu, 0.4), kv(pv, 0.3));
        let (nu, nv) = (ku.control_count(), kvv.control_count());
        let mut control = Vec::new();
        for i in 0..nu {
            for j in 0..nv {
                #[allow(clippy::cast_precision_loss)]
                let (fi, fj) = (i as f64 / (nu - 1) as f64, j as f64 / (nv - 1) as f64);
                let x = fi + 0.07 * (3.0 * fi + fj).sin();
                let y = fj + 0.05 * (2.0 * fi - 5.0 * fj).cos();
                let z = 0.4 + 0.3 * (4.0 * fi + 2.0 * fj).sin() * (fj * 3.0).cos();
                control.push([pt(x), pt(y), pt(z)]);
            }
        }
        (ku, kvv, control, vec![1.0; nu * nv])
    }

    /// The rectangle certificate on the same chart — the independent
    /// lane every curved-chart row below is measured against.
    fn rectangle(net: &PatchNet<'_>) -> FaceCutBounds {
        nurbs_patch_face_rounds::<f64>(
            net,
            (0.0, 1.0, 0.0, 1.0),
            4.0,
            0.0,
            Band::linear(Tol::witness()).unwrap(),
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
            &mut to_target(Tol::witness().get().eps),
        )
        .map(|o| bounds_of(&o))
        .expect("the rectangle certificate answers its own fixture")
    }

    fn overlaps(a: Interval, b: Interval) -> bool {
        a.lo() <= b.hi() && b.lo() <= a.hi()
    }

    /// The lane over the whole schedule, at the run's own ε and band.
    fn trimmed(
        net: &PatchNet<'_>,
        chords: &[TrimChord],
        window: RoundWindow,
    ) -> Result<LaneRun, PropsError> {
        trimmed_patch_face_rounds::<f64>(
            net,
            &[chords],
            Band::linear(Tol::witness()).unwrap(),
            window,
            None,
            &mut to_target(Tol::witness().get().eps),
        )
    }

    /// **Q1 — a flat patch with a DIAGONAL `General` trim.**
    ///
    /// The loop `(0,0) → (1,0) → (1,1) → (0,0)` closes with a
    /// degree-1 `General` image: the region is
    /// half the unit square, so `flux = c/2` and `area = 1/2`
    /// exactly. The rectangle lane cannot answer it at all — it reads
    /// endpoints and calls a diagonal a refusal — so this row is the
    /// whole point of the door.
    #[test]
    fn q1_a_flat_patch_with_a_diagonal_general_trim() {
        let c = 3.0;
        let (ku, kvv, control, w) = flat_chart(c);
        let net = patch(&ku, &kvv, &control, &w);
        let chords = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, 1.0)),
            general(&[(1.0, 1.0), (0.0, 0.0)], 0.0),
        ];
        let out = trimmed(
            &net,
            &chords,
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        )
        .expect("the diagonal trim certifies");
        let LaneRun {
            bounds: b,
            end: LaneEnd::Accepted(_),
            ..
        } = out
        else {
            panic!("an exactly-integrated chord polygon converges at round 0: {out:?}")
        };
        encloses(b.flux, c * 0.5, "Q1 flux");
        encloses(b.area, 0.5, "Q1 area");
        // The chord polygon is integrated EXACTLY and a degree-1 image
        // IS its chord, so the only width here is outward rounding — the
        // target is four decades above it at every ε the matrix draws.
        let target = test_target::REPORTING_RESOLUTION_FACTOR * Tol::witness().get().eps;
        assert!(
            b.flux.width() < target * 3.0 * b.area.lo(),
            "Q1: width {:e} is not inside the reporting target's own bound",
            b.flux.width()
        );
    }

    /// A flat chart (`z = 1`) trimmed by a regular `n`-gon of curved
    /// degree-2 `General` arcs about `(0.5, 0.5)`, radius 0.35, each
    /// arc's control point `b` off its chord's midpoint, outward (PR
    /// 5589's second reviewer's probe), and its closed-form area: the
    /// polygon plus `n` parabolic segments of `chord·b/3` each. On the
    /// flat chart at height 1 the flux is the area.
    fn n_gon_of_arcs(n: usize, b: f64) -> (Vec<TrimChord>, f64) {
        let pts: Vec<(f64, f64)> = (0..n)
            .map(|k| {
                #[allow(clippy::cast_precision_loss)]
                let t = core::f64::consts::TAU * k as f64 / n as f64;
                (0.5 + 0.35 * t.cos(), 0.5 + 0.35 * t.sin())
            })
            .collect();
        let chords = (0..n)
            .map(|k| {
                let (a, c) = (pts[k], pts[(k + 1) % n]);
                let m = ((a.0 + c.0) / 2.0, (a.1 + c.1) / 2.0);
                let (dx, dy) = (m.0 - 0.5, m.1 - 0.5);
                let l = dx.hypot(dy);
                general(&[a, (m.0 + b * dx / l, m.1 + b * dy / l), c], 0.0)
            })
            .collect();
        #[allow(clippy::cast_precision_loss)]
        let nf = n as f64;
        let polygon = 0.5 * nf * 0.35 * 0.35 * (core::f64::consts::TAU / nf).sin();
        let chord = 2.0 * 0.35 * (core::f64::consts::PI / nf).sin();
        (chords, polygon + nf * chord * b / 3.0)
    }

    /// The trimmed lane on `chords` over the flat chart at height 1,
    /// against the default ε's target whatever the run's ε.
    fn n_gon_run(chords: &[TrimChord]) -> LaneRun {
        let (ku, kvv, control, w) = flat_chart(1.0);
        trimmed_patch_face_rounds::<f64>(
            &patch(&ku, &kvv, &control, &w),
            &[chords],
            Band::linear(Tol::witness()).unwrap(),
            RoundWindow::schedule(CALIBRATING_FACE_WORK),
            None,
            &mut to_target(1e-9),
        )
        .expect("the n-gon of arcs has an enclosure")
    }

    /// **A trimmed cell is priced by its chart's bidegree.** A flat
    /// bilinear chart's cell costs about a fourteenth of a biquadratic
    /// one's, so the triangle, square and hexagon of curved arcs on it
    /// (PR 5589's second reviewer's witnesses, which a single
    /// biquadratic weight stopped at rounds 5, 5 and 4) certify at
    /// round 5, holding their closed forms, and at round 6 bulged five
    /// times as far. Red against a lune padded by its polygon's box, three
    /// times what one quadratic's arc sweeps: the first three certify at
    /// round 6.
    #[test]
    fn n_gons_of_arcs_on_a_flat_chart_certify_at_their_round() {
        for (n, (b, round)) in [3, 4, 6]
            .into_iter()
            .flat_map(|n| [(0.016, 5), (0.08, 6)].map(|at| (n, at)))
        {
            let (chords, truth) = n_gon_of_arcs(n, b);
            let run = n_gon_run(&chords);
            assert!(
                matches!(run.end, LaneEnd::Accepted(_)) && run.round == round,
                "the {n}-gon bulged {b} certifies at round {round}: {run:?}"
            );
            encloses(run.bounds.flux, truth, &format!("{n}-gon flux"));
        }
    }

    /// **A budget bounds work, not rounds**: a face costlier per round gets
    /// fewer rounds for the same budget (here [`CALIBRATING_FACE_WORK`]),
    /// and stops at the wall with a sound bracket. Thirty-two curved arcs
    /// at `b = 0.09` spend round 6's work by round 5, and the bracket
    /// round 5 hands back holds the closed form.
    #[test]
    fn a_32_gon_of_arcs_stops_at_the_wall_holding_its_closed_form() {
        let (chords, truth) = n_gon_of_arcs(32, 0.09);
        let run = n_gon_run(&chords);
        assert_eq!((run.end, run.rounds), (LaneEnd::Wall, 6), "{run:?}");
        encloses(run.bounds.flux, truth, "32-gon flux");
    }

    /// **The trimmed lane's envelope is a floor.** A wide envelope on
    /// the arc chord puts a pad under every round's width that no round
    /// removes and that the lunes fall under, so the lane stops at its
    /// floor rather than refining toward a target it cannot reach — at
    /// whichever window it is entered, since a round's stop reads that
    /// round alone.
    #[test]
    fn the_trimmed_lanes_envelope_is_a_floor() {
        let (ku, kvv, control, w) = flat_chart(1.0);
        let net = patch(&ku, &kvv, &control, &w);
        let chords = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            general(&[(1.0, 0.0), (0.7, 0.7), (0.0, 1.0)], 1e-2),
            iso((0.0, 1.0), (0.0, 0.0)),
        ];
        let whole = trimmed(
            &net,
            &chords,
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        )
        .expect("the enveloped arc has an enclosure");
        assert_eq!(
            whole.end,
            LaneEnd::Floor,
            "the envelope is a floor: {whole:?}"
        );
        let at = trimmed(&net, &chords, RoundWindow::at(whole.rounds - 1))
            .expect("the same round, windowed");
        assert_eq!(
            (at.end, at.rounds),
            (LaneEnd::Floor, whole.rounds),
            "a window at the floor's round stops there too: {at:?}"
        );
    }

    /// A disc about `c` of radius `r` as `n` quadratic arcs, walked
    /// counter-clockwise, and the area the arcs bound: the chord polygon's
    /// and, under each arc, two thirds of its control triangle.
    fn disc_of_parabolas(c: (f64, f64), r: f64, n: usize) -> (Vec<TrimChord>, f64) {
        let at = |k: f64, r: f64| {
            let (s, co) = (core::f64::consts::TAU * k / n as f64).sin_cos();
            (c.0 + r * co, c.1 + r * s)
        };
        let half = core::f64::consts::PI / n as f64;
        // Two arcs' end tangents are parallel: their control points stand at
        // `2r`, a lens.
        let ctrl = if n == 2 { 2.0 * r } else { r / half.cos() };
        let arcs: Vec<[(f64, f64); 3]> = (0..n)
            .map(|k| {
                let k0 = k as f64;
                [at(k0, r), at(k0 + 0.5, ctrl), at((k0 + 1.0) % n as f64, r)]
            })
            .collect();
        let twice =
            |p: (f64, f64), q: (f64, f64)| (p.0 - c.0) * (q.1 - c.1) - (p.1 - c.1) * (q.0 - c.0);
        let area = arcs
            .iter()
            .map(|[a, m, b]| {
                0.5 * twice(*a, *b) + (twice(*a, *m) + twice(*m, *b) - twice(*a, *b)) / 3.0
            })
            .sum();
        (arcs.iter().map(|a| general(a, 0.0)).collect(), area)
    }

    /// The same loop walked the other way.
    fn reversed(chords: &[TrimChord]) -> Vec<TrimChord> {
        chords
            .iter()
            .rev()
            .map(|c| TrimChord {
                a: c.b,
                b: c.a,
                forward: !c.forward,
                ..c.clone()
            })
            .collect()
    }

    fn unit_square() -> Vec<TrimChord> {
        let c = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        (0..4).map(|i| iso(c[i], c[(i + 1) % 4])).collect()
    }

    /// The lane over `loops` on the flat chart at height 1, whose flux is
    /// its area.
    fn loops_run(loops: &[&[TrimChord]]) -> Result<LaneRun, PropsError> {
        let (ku, kvv, control, w) = flat_chart(1.0);
        trimmed_patch_face_rounds::<f64>(
            &patch(&ku, &kvv, &control, &w),
            loops,
            Band::linear(Tol::witness()).unwrap(),
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
            None,
            &mut to_target(1e-6),
        )
    }

    /// **A ring's region comes off the outer loop's.** On the flat chart at
    /// height 1 the area is the regions' own and the flux the same number
    /// (`∫∫ S·n`, the height being 1): the unit square less one disc,
    /// less two, and less a disc bounded by two arcs, walked either way
    /// round, hold their closed forms; and a disc of two arcs alone, or of
    /// one closed image, is a region.
    ///
    /// Red against: a lane that reads one loop; a loop of two images
    /// refused as bounding no region.
    #[test]
    fn a_ringed_face_measures_its_outer_loop_less_its_rings() {
        let outer = unit_square();
        let (a, area_a) = disc_of_parabolas((0.3, 0.4), 0.2, 4);
        let (b, area_b) = disc_of_parabolas((0.75, 0.7), 0.15, 2);
        let (ra, rb) = (reversed(&a), reversed(&b));
        let back = reversed(&outer);
        for (what, loops, want) in [
            ("one ring", vec![&outer[..], &ra], 1.0 - area_a),
            (
                "two rings",
                vec![&outer[..], &ra, &rb],
                1.0 - area_a - area_b,
            ),
            ("clockwise", vec![&back[..], &a, &b], 1.0 - area_a - area_b),
            ("two arcs alone", vec![&b[..]], area_b),
        ] {
            let run = loops_run(&loops).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            encloses(run.bounds.area, want, what);
            assert!(
                run.bounds.area.width() < 0.1 * want,
                "{what}: {:?}",
                run.bounds.area
            );
            let way = if what == "clockwise" { -1.0 } else { 1.0 };
            encloses(run.bounds.flux, way * want, what);
            assert!(
                run.bounds.flux.width() < 1e-2,
                "{what}: {:?}",
                run.bounds.flux
            );
        }
    }

    /// **Q2 — a flat patch with an ARC trim, and its lune pad.**
    ///
    /// The quarter-disc-shaped region closed by a degree-2 `General`
    /// image (a parabola, so the arc is genuinely off its chord): the
    /// chart area is the triangle plus the quadratic Bézier's own
    /// bulge, `⅔` of its control triangle's area (Archimedes). The pad
    /// this costs is the LUNE pad, and it must be second order in the
    /// round's lever — the oblique box's whole reason.
    #[test]
    fn q2_an_arc_trim_pads_its_lunes_and_the_pad_is_second_order() {
        let c = 1.0;
        let (ku, kvv, control, w) = flat_chart(c);
        let net = patch(&ku, &kvv, &control, &w);
        let arc = [(1.0, 0.0), (0.7, 0.7), (0.0, 1.0)];
        let chords = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            general(&arc, 0.0),
            iso((0.0, 1.0), (0.0, 0.0)),
        ];
        // ½ (the chord triangle) + ⅔·(the control triangle) — the
        // parabolic segment's area, which is what the lune bounds.
        let tri = 0.5
            * (arc[0].0 * (arc[1].1 - arc[2].1)
                + arc[1].0 * (arc[2].1 - arc[0].1)
                + arc[2].0 * (arc[0].1 - arc[1].1))
                .abs();
        let truth = 0.5 + 2.0 / 3.0 * tri;
        let mut widths = Vec::new();
        for round in 0..2 {
            let out = trimmed(&net, &chords, RoundWindow::at(round))
                .unwrap_or_else(|e| panic!("Q2 round {round}: {e:?}"));
            let b = bounds_of(&out);
            encloses(b.flux, c * truth, &format!("Q2 round {round} flux"));
            encloses(b.area, truth, &format!("Q2 round {round} area"));
            widths.push(b.flux.width());
        }
        assert!(
            widths[0] > 1e-6,
            "Q2: an arc off its chord must COST a lune pad, got width {:e}",
            widths[0]
        );
        assert!(
            widths[0] / widths[1] >= 3.0,
            "Q2: the lune pad is O(h³) per piece, so doubling the lever must shrink the \
             width by ~4× — got {:e} then {:e} (ratio {})",
            widths[0],
            widths[1],
            widths[0] / widths[1]
        );
    }

    /// **Q3 — an all-iso rectangle loop through the NEW door agrees
    /// with the rectangle certificate.**
    ///
    /// The dispatch keeps every loft/sweep wall on today's lane
    /// (§8.1), so nothing routes here in production; the row exists
    /// because two engines that answer the same face must answer it
    /// the same, and a trapezoid sum that disagreed with the exact
    /// per-span rule would be caught nowhere else.
    #[test]
    fn q3_the_rectangle_loop_agrees_with_the_rectangle_certificate() {
        let c = 2.0;
        let (ku, kvv, control, w) = flat_chart(c);
        let net = patch(&ku, &kvv, &control, &w);
        let chords = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, 1.0)),
            iso((1.0, 1.0), (0.0, 1.0)),
            iso((0.0, 1.0), (0.0, 0.0)),
        ];
        let mine = bounds_of(
            &trimmed(
                &net,
                &chords,
                RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
            )
            .expect("the rectangle loop certifies through the trimmed door"),
        );
        let theirs = nurbs_patch_face_rounds::<f64>(
            &net,
            (0.0, 1.0, 0.0, 1.0),
            4.0,
            0.0,
            Band::linear(Tol::witness()).unwrap(),
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
            &mut to_target(Tol::witness().get().eps),
        )
        .map(|o| bounds_of(&o))
        .expect("the rectangle certificate answers its own fixture");
        encloses(mine.flux, c, "Q3 flux");
        encloses(mine.area, 1.0, "Q3 area");
        assert!(
            mine.flux.lo() <= theirs.flux.hi() && theirs.flux.lo() <= mine.flux.hi(),
            "Q3: the two lanes' flux enclosures do not overlap: {:?} vs {:?}",
            mine.flux,
            theirs.flux
        );
        assert!(
            mine.area.lo() <= theirs.area.hi() && theirs.area.lo() <= mine.area.hi(),
            "Q3: the two lanes' area enclosures do not overlap: {:?} vs {:?}",
            mine.area,
            theirs.area
        );
    }

    /// **Q4 — the planted envelope.**
    ///
    /// The certificate's envelope says the TRUE trim edge is within
    /// `env` metres of the stored image, so the lane owes the region
    /// that displacement can reach. Displacing Q1's diagonal outward
    /// by `env` grows the region's area by `L·env` to first order —
    /// exactly the `boundary_defect` this lane pads with, and `c·L·env`
    /// of flux against a pad of `L·env·p_bound` with
    /// `p_bound = sup|u| + sup|v| + |c| = 2 + c`. At `c = 10` the full
    /// pad covers the displaced truth and HALF of it does not, which
    /// is the mutant this row is written for.
    #[test]
    fn q4_the_planted_envelope_covers_the_displacement_it_states() {
        let c = 10.0;
        let env = 1.0e-4;
        let (ku, kvv, control, w) = flat_chart(c);
        let net = patch(&ku, &kvv, &control, &w);
        let square = |e: f64| {
            vec![
                iso((0.0, 0.0), (1.0, 0.0)),
                iso((1.0, 0.0), (1.0, 1.0)),
                general(&[(1.0, 1.0), (0.0, 0.0)], e),
            ]
        };
        let read = |e: f64| {
            bounds_of(
                &trimmed(
                    &net,
                    &square(e),
                    RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
                )
                .unwrap_or_else(|err| panic!("Q4 env {e:e}: {err:?}")),
            )
        };
        let bare = read(0.0);
        let padded = read(env);
        let half = read(env * 0.5);
        // The pad enters at FULL strength, both channels. The length it
        // multiplies is the DOOR's, not the chord's Euclidean one: the
        // door crosses the chord's chart VARIATION to metres per axis
        // (`|Δu|·sup|S_u| + |Δv|·sup|S_v|` = `1 + 1` here), which
        // over-bounds the metric length `√2` — the refusing direction
        // for the envelope pad and for the extent gate alike, and the
        // reason the door does not take a caller's number (#1368).
        let door_len = 2.0;
        let grew_flux = padded.flux.width() - bare.flux.width();
        let grew_area = padded.area.width() - bare.area.width();
        let want_flux = 2.0 * door_len * env * (2.0 + c);
        let want_area = 2.0 * door_len * env;
        assert!(
            (grew_flux - want_flux).abs() <= 1e-9 * want_flux,
            "Q4: the flux pad is L·env·p_bound each side — wanted {want_flux:e}, grew {grew_flux:e}"
        );
        assert!(
            (grew_area - want_area).abs() <= 1e-9 * want_area,
            "Q4: the area pad is L·env each side — wanted {want_area:e}, grew {grew_area:e}"
        );
        // And it covers the displacement it states, where half does not.
        let displaced = c * (0.5 + 2.0_f64.sqrt() * env);
        encloses(padded.flux, displaced, "Q4 displaced flux");
        assert!(
            half.flux.hi() < displaced,
            "Q4: HALF the stated envelope must not reach the displacement the whole one \
             states — {:?} still covers {displaced}",
            half.flux
        );
    }

    /// **Q5 — a fold over its chord is measured.**
    ///
    /// The image runs OUT along its chord and back: control points
    /// `(1,1) → (2,2) → (0,0)` on the diagonal, so the arc reaches
    /// `(1.5, 1.5)` and returns. Its control polygon steps backwards
    /// along its chord, so its lune is padded at the winding a quadratic
    /// allows, and the doubled-back stretch encloses no area: the loop is
    /// the triangle under the diagonal, area and flux `0.5` on the unit
    /// flat chart.
    ///
    /// The fixture is not vertical on purpose: the flux rule skips a
    /// chord with `u_a = u_b` outright.
    #[test]
    fn q5_a_fold_over_its_chord_is_measured() {
        let (ku, kvv, control, w) = flat_chart(1.0);
        let net = patch(&ku, &kvv, &control, &w);
        let chords = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, 1.0)),
            general(&[(1.0, 1.0), (2.0, 2.0), (0.0, 0.0)], 0.0),
        ];
        let out = trimmed(
            &net,
            &chords,
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        )
        .unwrap_or_else(|e| panic!("Q5: a fold is measured, not refused: {e:?}"));
        let b = bounds_of(&out);
        encloses(b.flux, 0.5, "Q5 flux");
        encloses(b.area, 0.5, "Q5 area");
    }

    /// **Q5b — a piece that only LOOKS folded converges.**
    ///
    /// The cubic through `(1,1) → (0.2,0.2) → (0.8,0.8) → (0,0)` has a
    /// backward control step, so the image whole is not certified
    /// one-way, though `v′(t) < 0` throughout; the round's own cuts and
    /// the winding pad measure it.
    ///
    /// Adopted from the t2q-r2 reviewer probe P10.
    #[test]
    fn q5b_a_piece_that_only_looks_folded_converges() {
        let c = 3.0;
        let (ku, kvv, control, w) = flat_chart(c);
        let net = patch(&ku, &kvv, &control, &w);
        let chords = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, 1.0)),
            general(&[(1.0, 1.0), (0.2, 0.2), (0.8, 0.8), (0.0, 0.0)], 0.0),
        ];
        let out = trimmed(
            &net,
            &chords,
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        )
        .expect("a monotone piece with a backward control step is measured");
        let b = bounds_of(&out);
        encloses(b.flux, c * 0.5, "Q5b flux");
        encloses(b.area, 0.5, "Q5b area");
    }

    /// **Q6 — past the exact outer rule's window the composite arm
    /// answers; past the inner rule's window the lane refuses typed.**
    ///
    /// The chord integrand's `u`-degree is `3p_u + 3p_v − 1` and the
    /// exact closed rule's interval count tops out at 12, so a
    /// degree-`(3, 2)` chart takes the composite outer rule. On the
    /// flat chart `(u, v, 1)` (`f = 1`) over half the square it holds
    /// `1/2`. The inner rule stays exact and needs `3p_v − 1 ≤ 12`, so a
    /// degree-`(1, 5)` chart refuses at the window it names.
    #[test]
    fn q6_a_chart_past_the_newton_cotes_window_refuses_typed() {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let kvv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let mut control = Vec::new();
        for u in [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0] {
            for v in [0.0, 0.5, 1.0] {
                control.push([pt(u), pt(v), pt(1.0)]);
            }
        }
        let w = vec![1.0; 12];
        let chords = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, 1.0)),
            general(&[(1.0, 1.0), (0.0, 0.0)], 0.0),
        ];
        let b = met(trimmed(
            &patch(&ku, &kvv, &control, &w),
            &chords,
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        ))
        .expect("Q6: degree (3, 2) takes the composite arm");
        encloses(b.flux, 0.5, "Q6 (3, 2) flux");
        encloses(b.area, 0.5, "Q6 (3, 2) area");

        let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let mut knots = vec![0.0; 6];
        knots.extend([1.0; 6]);
        let kvv = KnotVector::clamped(knots, 5).unwrap();
        let mut control = Vec::new();
        for u in [0.0, 1.0] {
            for j in 0..6 {
                control.push([pt(u), pt(f64::from(j) / 5.0), pt(1.0)]);
            }
        }
        let w = vec![1.0; 12];
        match trimmed(
            &patch(&ku, &kvv, &control, &w),
            &chords,
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        ) {
            Err(PropsError::QuadratureUnsupported { what }) => {
                assert!(
                    what == TRIM_NC_WINDOW,
                    "Q6: the refusal names its own window: {what}"
                );
            }
            other => panic!("Q6: degree (1, 5) is past the inner rule, got {other:?}"),
        }
        // The wall says so without a trim, at the same degree, and a rational
        // one has the composite rule.
        let wall = |degree: usize, heavy: f64| {
            let clamped =
                |p: usize| KnotVector::clamped([vec![0.0; p + 1], vec![1.0; p + 1]].concat(), p);
            let control = (0..2 * (degree + 1)).map(|i| {
                let j = i % (degree + 1);
                geom_core::Point3::new(f64::from(u8::from(i > degree)), j as f64, 0.0)
            });
            let mut weights = vec![1.0; 2 * (degree + 1)];
            weights[0] = heavy;
            let (ku, kv) = (clamped(1).unwrap(), clamped(degree).unwrap());
            geom::NurbsSurface::new(ku, kv, control.collect(), weights).unwrap()
        };
        assert!(trimmed_lane_reads(&wall(4, 1.0)));
        assert!(!trimmed_lane_reads(&wall(5, 1.0)));
        assert!(trimmed_lane_reads(&wall(5, 2.0)));
    }

    /// **Q7 — interior knots the chord crosses.**
    ///
    /// Q1's loop on a chart with one interior knot per direction and a
    /// NON-UNIFORM net, so each direction's two spans carry genuinely
    /// different polynomials: `S(u, v) = (x(u), w(v), c)` with `x` and
    /// `w` the piecewise-linear maps through `(0, ½, 1)` on knots
    /// `(0, 0.4, 1)` and `(0, 0.3, 1)`. The integrand
    /// `f = c·x′(u)·w′(v)` therefore JUMPS at both, and the diagonal
    /// crosses the `v` knot at `u = 0.3`.
    ///
    /// **Three things about this fixture are load-bearing, and two of
    /// them were measured rather than reasoned.** A UNIFORM net makes
    /// the surface globally linear and every rule exact whether or not
    /// the sub-chord is split. And NEITHER knot may sit on the round's
    /// own uniform piece grid: at `v = ½` the crossing lands exactly on
    /// a boundary of the `IMAGE_INIT_PIECES = 8` subdivision, no
    /// sub-chord straddles it, and a lane that had dropped the crossing
    /// cut entirely still answers correctly — as does one that dropped
    /// the `u`-knot cut while the `u` knot sat at `0.25`. `0.3` and
    /// `0.4` are off that grid; `0.25` and `0.5` are on it.
    #[test]
    fn q7_a_chord_crossing_interior_knots_is_split_at_them() {
        let c = 3.0;
        let (uk, vk) = (0.4, 0.3);
        let ku = KnotVector::clamped(vec![0.0, 0.0, uk, 1.0, 1.0], 1).unwrap();
        let kvv = KnotVector::clamped(vec![0.0, 0.0, vk, 1.0, 1.0], 1).unwrap();
        let mut control = Vec::new();
        for u in [0.0, 0.5, 1.0] {
            for v in [0.0, 0.5, 1.0] {
                control.push([pt(u), pt(v), pt(c)]);
            }
        }
        let w = vec![1.0; 9];
        let chords = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, 1.0)),
            general(&[(1.0, 1.0), (0.0, 0.0)], 0.0),
        ];
        // `f = c·x′·w′` and `g = |x′·w′|` over the triangle
        // `{0 < v < u < 1}`, where `∫∫ = ∫₀¹ x′(u)·w(u) du` because
        // `w(0) = 0`. `x′` is constant and `w` affine on each of the
        // three stretches `[0, vk]`, `[vk, uk]`, `[uk, 1]`, so the
        // trapezoid below is the closed form and not a quadrature.
        let xp = |u: f64| if u < uk { 0.5 / uk } else { 0.5 / (1.0 - uk) };
        let wv = |v: f64| {
            if v < vk {
                0.5 / vk * v
            } else {
                0.5 + 0.5 / (1.0 - vk) * (v - vk)
            }
        };
        let seg = |a: f64, b: f64| xp(0.5 * (a + b)) * 0.5 * (wv(a) + wv(b)) * (b - a);
        let g_int = seg(0.0, vk) + seg(vk, uk) + seg(uk, 1.0);
        let out = trimmed(
            &patch(&ku, &kvv, &control, &w),
            &chords,
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        )
        .expect("the knot-crossing diagonal certifies");
        let b = bounds_of(&out);
        encloses(b.flux, c * g_int, "Q7 flux");
        encloses(b.area, g_int, "Q7 area");
    }

    /// **A constant weight is the polynomial lanes'.** The curved chart
    /// with every weight one constant (`2`, `3`, `0.1`) is the polynomial
    /// patch on its net ([`constant_weight`]), so the rectangle lane and
    /// the trimmed lane each answer it as the unit-weight chart, to the
    /// bit (neither reads a weight on its polynomial arm); a chart one of
    /// whose weights differs is rational, and its answer is not the unit
    /// chart's.
    #[test]
    fn a_constant_weight_chart_is_measured_as_its_polynomial() {
        let (ku, kvv, control, unit) = curved_chart(2, 2);
        let bits = |b: FaceCutBounds| {
            [b.flux.lo(), b.flux.hi(), b.area.lo(), b.area.hi()].map(f64::to_bits)
        };
        let loop_ = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, 1.0)),
            general(&[(1.0, 1.0), (0.0, 0.0)], 0.0),
        ];
        let run = |w: &[f64]| {
            trimmed(
                &patch(&ku, &kvv, &control, w),
                &loop_,
                RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
            )
        };
        let rect_unit = bits(rectangle(&patch(&ku, &kvv, &control, &unit)));
        let trim_unit = bits(bounds_of(&run(&unit).expect("the unit chart")));
        for c in [2.0, 3.0, 0.1] {
            let w = vec![c; unit.len()];
            assert_eq!(
                bits(rectangle(&patch(&ku, &kvv, &control, &w))),
                rect_unit,
                "the rectangle lane on weights {c}"
            );
            assert_eq!(
                bits(bounds_of(&run(&w).expect("a constant chart is polynomial"))),
                trim_unit,
                "the trimmed lane on weights {c}"
            );
        }
        let mut varying = unit.clone();
        varying[4] = 2.0;
        let rational = bits(bounds_of(
            &run(&varying).expect("a chart whose weights vary both ways answers"),
        ));
        assert_ne!(rational, trim_unit, "the varying weight is read");
    }

    /// **Q8 — a CURVED chart's area agrees with the rectangle lane's.**
    ///
    /// The headline row of the fix pass. Q1–Q7 all live on the flat
    /// chart, where `g = |S_u×S_v| ≡ 1` and every Lipschitz constant is
    /// zero — the area machinery is inert there, and a version of it
    /// that read ONE hull over the whole trim box and padded every
    /// 16×16 cell with it passed all seven. On an ordinary curved chart
    /// that hull was `[0.33, 5.56]` against `g(½,½) = 0.457`, the
    /// region's area came out `[−0.549, 1.742]`, and `area.lo() < 0`
    /// drove the extent gate to `Err(DegenerateFace)` for a face of
    /// area ≈ 0.6.
    ///
    /// The oracle is the independent lane: the two complementary
    /// regions of the diagonal must have areas summing to the whole
    /// patch's, and each region's own enclosure must be a positive
    /// extent the gate accepts. Adopted from the t2q-r2 reviewer probes
    /// P5/P11, whose curved chart this is.
    #[test]
    fn q8_a_curved_chart_area_agrees_with_the_rectangle_lane() {
        for (pu, pv) in [(1usize, 2usize), (2, 2), (3, 2), (3, 3)] {
            let (ku, kvv, control, w) = curved_chart(pu, pv);
            let net = patch(&ku, &kvv, &control, &w);
            let rect = rectangle(&net);
            // Both triangles of the diagonal, the General walked each
            // way — `second` is the orientation the whole-box hull
            // refused.
            let first = vec![
                iso((0.0, 0.0), (1.0, 0.0)),
                iso((1.0, 0.0), (1.0, 1.0)),
                general(&[(1.0, 1.0), (0.0, 0.0)], 0.0),
            ];
            let second = vec![
                general(&[(0.0, 0.0), (1.0, 1.0)], 0.0),
                iso((1.0, 1.0), (0.0, 1.0)),
                iso((0.0, 1.0), (0.0, 0.0)),
            ];
            let mut sum_a = Interval::zero();
            let mut sum_f = Interval::zero();
            for (label, chords) in [("first", &first), ("second", &second)] {
                let out = trimmed(
                    &net,
                    chords,
                    RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
                )
                .unwrap_or_else(|e| {
                    panic!(
                        "Q8 ({pu},{pv}) {label}: a curved chart's half-patch is an \
                                ordinary face, got {e:?}"
                    )
                });
                // Every level re-reads the area at twice the last one's
                // work or more; none pays on these faces, the (3, 2) and
                // (3, 3) `second` ones among them, whose lever misses.
                let held = out.held.expect("the trimmed lane holds its area");
                assert_eq!(
                    (held.level, held.settled),
                    (0, true),
                    "Q8 ({pu},{pv}) {label}: {held:?}"
                );
                let b = bounds_of(&out);
                assert!(
                    b.area.lo() > 0.0,
                    "Q8 ({pu},{pv}) {label}: the area must certify a POSITIVE extent, got {:?}",
                    b.area
                );
                sum_a = sum_a + b.area;
                sum_f = sum_f + b.flux;
            }
            assert!(
                overlaps(sum_a, rect.area),
                "Q8 ({pu},{pv}): the two halves' areas {sum_a:?} must sum to the rectangle \
                 lane's {:?} on the same chart",
                rect.area
            );
            assert!(
                overlaps(sum_f, rect.flux),
                "Q8 ({pu},{pv}): the two halves' fluxes {sum_f:?} must sum to the rectangle \
                 lane's {:?}",
                rect.flux
            );
            // And the area rule is no longer inert: a curved chart's
            // enclosure has to be narrower than the whole-box hull it
            // used to be padded with.
            assert!(
                sum_a.width() < rect.area.mag(),
                "Q8 ({pu},{pv}): the area pad is still whole-patch sized: {sum_a:?}"
            );
        }
    }

    /// **Q9 — the chord rules' ORDERS, pinned by the ANSWER.**
    ///
    /// The trimmed lane runs two closed Newton–Cotes rules: the OUTER
    /// one along the chord at order `3p_u + 3p_v − 1`, and the INNER
    /// one across the patch at `3p_v − 1`. Both survived every earlier
    /// row because every fixture's chord integrand had degree ≤ 2
    /// (Q1–Q3 are flat, so `h` is affine; Q7's `f` is piecewise
    /// constant; E1's chart is a bilinear surface restated).
    ///
    /// **Which order this fixture pins, and at what cut** — measured
    /// on `curved_chart(2, 2)` with the three-chord loop below, taking
    /// round 0's midpoint against the `1e-12` window asserted here:
    ///
    /// | rule cut | round-0 midpoint | from `EXACT` | this row |
    /// | --- | --- | --- | --- |
    /// | none (shipped) | `3.2542626001979752e-1` | `2.3e-17` | passes |
    /// | OUTER, 2 short | `3.2542626001979757e-1` | `0`, and round 2 bit-identical | **passes** |
    /// | INNER, 2 short | `3.2542430502718228e-1` | `1.95e-6` | reds |
    /// | OUTER, 4 short | `3.2542626002142860e-1` | `1.63e-12` | reds |
    /// | OUTER, 6 short | `3.2542623695793438e-1` | `2.31e-8` | reds |
    ///
    /// So what this fixture classifies at two counts short is the
    /// **inner** order; the outer one it catches only from four, and
    /// there by `1.63e-12` against a `1e-12` window — a hair, not a
    /// classification. The chord integrand's `u`-degree is what decides
    /// that, and this chart's image is degree 1. Reaching `h`-degree 11
    /// takes a chart whose image is not, which brings a lune pad along
    /// to blur the comparison: a different fixture rather than a wider
    /// one, and it is scheduled with the rest at
    /// `work/quad/q9-refinement-invariance-does-not-classify-the-rule-order`.
    ///
    /// **The oracle is a golden plus a consistency check, not a
    /// structural instrument**, and that is the residue the filed row
    /// carries. `EXACT` is the shipped rule's own output; what keeps it
    /// from being purely circular is that a genuinely different
    /// quadrature reproduces it — the outer-two-short rule to
    /// `5.5e-17`, and the outer-four-short rule exactly, at round 2.
    ///
    /// **Why the refinement half cannot classify on its own, measured.**
    /// This row used to gate `|m₀ − m₂|` at a quarter ulp, and that
    /// separated the shipped order (which answered the two rounds BIT
    /// for bit) from the inner-two-short mutant (one ulp apart). Both
    /// numbers were the arithmetic's rounding and not the rule's error:
    /// that mutant is refinement-invariant too — its answer is wrong by
    /// `1.95e-6` at BOTH rounds — so the old gate was separating an
    /// exact zero from one ulp of luck. Certification arithmetic pads only where an
    /// operation is inexact now, so an enclosure is no longer symmetric
    /// about the round-to-nearest value and its midpoint carries that
    /// asymmetry: the shipped order reads two ulps apart (`1.11e-16` on
    /// `0.325`) and the mutant one, which ranks them BACKWARDS.
    /// Re-derived rather than widened
    /// (`memories/output-stability-as-justification.md`): the
    /// classification moves onto the quantity that carries the signal,
    /// and the refinement half stays as the consistency claim it can
    /// support — which is not nothing, since the outer-four-short
    /// mutant reds on it as well as on the answer.
    #[test]
    fn q9_the_inner_rules_order_is_pinned_at_two_short_and_the_outer_at_four() {
        let (ku, kvv, control, w) = curved_chart(2, 2);
        let net = patch(&ku, &kvv, &control, &w);
        let chords = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, 1.0)),
            general(&[(1.0, 1.0), (0.0, 0.0)], 0.0),
        ];
        let read = |round: usize| {
            bounds_of(
                &trimmed(&net, &chords, RoundWindow::at(round))
                    .unwrap_or_else(|e| panic!("Q9 round {round}: {e:?}")),
            )
        };
        let (r0, r2) = (read(0), read(2));
        // **The classification.** The shipped order's answer, pinned
        // at a window seven orders above the arithmetic's own width
        // and six below the two-counts-short mutant's error (the doc
        // above carries both measurements): a rule short of the degree
        // integrates a DIFFERENT number, and that is the difference
        // this row exists to see.
        const EXACT: f64 = 3.254_262_600_197_975e-1;
        const WINDOW: f64 = 1e-12;
        let (m0, m2) = (mid(r0.flux), mid(r2.flux));
        for (round, m) in [(0, m0), (2, m2)] {
            assert!(
                (m - EXACT).abs() <= WINDOW,
                "Q9: round {round} integrates {m:e}, which is {:e} from the exact rule's \
                 {EXACT:e} — past the {WINDOW:e} window, so the rule is short of the \
                 degree rather than exact",
                (m - EXACT).abs()
            );
        }
        // Refinement invariance, at the width the arithmetic supports:
        // an enclosure is padded only where an operation was inexact,
        // so the two rounds' midpoints sit inside each other's bracket
        // rather than on top of each other.
        let widths = r0.flux.width().max(r2.flux.width());
        assert!(
            (m0 - m2).abs() <= widths,
            "Q9: an EXACT rule answers the same integral at every chord count — round 0 \
             {m0:e} and round 2 {m2:e} differ by {:e}, past the wider enclosure's own \
             {widths:e}",
            (m0 - m2).abs()
        );
        assert!(
            overlaps(r0.flux, r2.flux),
            "Q9: round 0 {:?} and round 2 {:?} must also overlap as enclosures",
            r0.flux,
            r2.flux
        );
        // …and it is exact to outward rounding, not merely consistent: a
        // composite short of the degree would agree only to its own
        // error. **Short of the degree, not short of the order**: a
        // closed Newton–Cotes rule on an EVEN interval count is exact
        // one degree past its order, so a single count off either rule
        // still integrates this integrand exactly and reds nothing.
        // `mv − 2` is the mutant this row kills outright; `mu` has to
        // lose four before this fixture sees it at all (the doc's
        // table). The spec's counts are the first that are exact for
        // every parity.
        assert!(
            r0.flux.width() < 1e-9 * r0.flux.mag().max(1.0),
            "Q9: the exact lane's width is the nodes' and weights' outward rounding, got {:e}",
            r0.flux.width()
        );
    }

    /// **Q10 — the VERTEX pad, on the fat brackets that need it.**
    ///
    /// Every other row calls the door with `pt(..)` endpoints, so
    /// `vertex_slack` is exactly zero and the pad is unexercised: the
    /// PR body once claimed CI's interval rows were its evidence, and
    /// they are not — `m8_4_intersection_iso` is `Body<f64>` throughout.
    /// This row is the engine's interval-lane shape written directly:
    /// one shared vertex
    /// whose bracket is fat and whose MIDPOINT is off the true corner,
    /// which is exactly what the pad pays for.
    ///
    /// Adopted from the t2q-r2 reviewer probe P4.
    #[test]
    fn q10_a_fat_shared_vertex_is_paid_by_the_vertex_pad() {
        let c = 3.0;
        let d = 1.0e-4;
        let (ku, kvv, control, w) = flat_chart(c);
        let net = patch(&ku, &kvv, &control, &w);
        let fat = (
            Interval::from_bounds(1.0 - 2.0 * d, 1.0),
            Interval::from_bounds(1.0, 1.0 + 2.0 * d),
        );
        let mut g = general(&[(1.0, 1.0), (0.0, 0.0)], 0.0);
        g.a = fat;
        g.piece = g.piece.as_ref().map(|piece| first_point_at(piece, fat));
        let mut rim = iso((1.0, 0.0), (1.0, 1.0));
        rim.b = fat;
        let chords = vec![iso((0.0, 0.0), (1.0, 0.0)), rim, g];
        let out = trimmed(
            &net,
            &chords,
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        )
        .unwrap_or_else(|e| panic!("Q10: {e:?}"));
        let b = bounds_of(&out);
        // The true corner is (1,1) and the bracket's midpoint is not;
        // the truth has to stay inside.
        encloses(b.flux, c * 0.5, "Q10 flux");
        encloses(b.area, 0.5, "Q10 area");
        let want = 2.0 * 2.0_f64.sqrt() * (2.0 * d) * c;
        assert!(
            b.flux.width() >= want * 0.99,
            "Q10: the connector pad (chord · slack · sup|f|, each side) is missing from the \
             width: {:e} < {:e}",
            b.flux.width(),
            want
        );
    }

    /// **Q11 — a walk that does not close refuses typed.**
    ///
    /// Green's theorem is a statement about a closed curve, and an open
    /// walk has no winding number: the lane used to answer one anyway.
    /// The rectangle certificate refuses the analogous shape (`topo`'s
    /// `trim_rectangle` reads the loop's lift as a whole loop that
    /// closes in its chart and whose four sides walk a rectangle); this
    /// is that guard for a polygon whose vertices are brackets. Both
    /// reviewers found it independently — a `General` whose start disagreed with the
    /// previous iso's end by 0.05 got `Ok(Converged)` with a flux
    /// enclosing neither plausible closing.
    ///
    /// The second half of the row is the one that matters more: an
    /// in-bracket disagreement (two pcurves reading one shared vertex)
    /// must be PAID, not refused — that is the shipped assembler's own
    /// case.
    ///
    /// Adopted from the t2q-r2 reviewer probe P1 and the t2q-r1 probe
    /// P10.
    #[test]
    fn q11_an_open_walk_refuses_and_an_in_bracket_gap_is_paid() {
        let c = 3.0;
        let (ku, kvv, control, w) = flat_chart(c);
        let net = patch(&ku, &kvv, &control, &w);
        let open = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, 1.0)),
            general(&[(0.95, 1.0), (0.0, 0.0)], 0.0),
        ];
        match trimmed(
            &net,
            &open,
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        ) {
            Err(PropsError::QuadratureUnsupported { what }) => {
                assert!(
                    what.contains("does not close"),
                    "Q11: the refusal names the premise it guards: {what}"
                );
            }
            other => panic!("Q11: Green's theorem has no answer for an open walk: {other:?}"),
        }
        // In-bracket: the two sides of one shared vertex are DIFFERENT
        // brackets, each containing the other's reading — two pcurves
        // reading one vertex. The shipped assembler hulls them into one
        // bracket before the door (`topo`'s `quad_lane::trimmed_face`),
        // so a shipped face's gap is `0`; the door pays it for a caller
        // that does not. Their midpoints differ by `0.375·d` along `u` (`1 − d/2` and
        // `1 − 7d/8`), so the walk does not close exactly and the lane
        // PAYS the gap rather than refusing it.
        let d = 1.0e-3;
        let mut rim = iso((1.0, 0.0), (1.0, 1.0));
        rim.b = (Interval::from_bounds(1.0 - d, 1.0), pt(1.0));
        let mut g = general(&[(1.0 - d, 1.0), (0.0, 0.0)], 0.0);
        g.a = (
            Interval::from_bounds(1.0 - 1.5 * d, 1.0 - 0.25 * d),
            pt(1.0),
        );
        g.piece = g.piece.as_ref().map(|piece| first_point_at(piece, g.a));
        let closed = vec![iso((0.0, 0.0), (1.0, 0.0)), rim, g];
        let b = bounds_of(
            &trimmed(
                &net,
                &closed,
                RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
            )
            .unwrap_or_else(|e| panic!("Q11: an in-bracket gap is paid, not refused: {e:?}")),
        );
        // The truth is the polygon the caller MEANT — the corner at
        // (1,1) — and the gap pad `|Δu|·sup|G_f|` is what reaches it
        // from the walk that was actually handed over.
        encloses(b.flux, c * 0.5, "Q11 in-bracket flux");
    }

    /// The bidegree-`(3, 2)` Bézier chart `S = (3u, 2v, z(u, v))` on the
    /// unit square, `z` the Bernstein patch of the height net `zs` (rows
    /// in `u`), and the closed form of its flux over the triangle
    /// `(0,0) → (1,0) → (1,1)`. The chord integrand is
    /// `f = 6(z − u·z_u − v·z_v)`, so `z`'s monomial `u^a v^b` integrates
    /// to `6(1 − a − b)/((b + 1)(a + b + 2))`.
    fn cubic_by_quadratic(
        zs: [[f64; 3]; 4],
    ) -> (KnotVector, KnotVector, Vec<RVec3>, Vec<f64>, f64) {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let kvv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let mut control = Vec::new();
        for (i, row) in zs.iter().enumerate() {
            for (j, z) in row.iter().enumerate() {
                #[allow(clippy::cast_precision_loss)]
                control.push([pt(i as f64), pt(j as f64), pt(*z)]);
            }
        }
        let binom = |n: usize, k: usize| -> f64 {
            (0..k).fold(1.0, |acc, m| {
                #[allow(clippy::cast_precision_loss)]
                let r = acc * (n - m) as f64 / (m + 1) as f64;
                r
            })
        };
        // The coefficient of `t^k` in `B_i^n(t)`.
        let mono = |n: usize, i: usize, k: usize| -> f64 {
            if k < i {
                return 0.0;
            }
            let sign = if (k - i).is_multiple_of(2) { 1.0 } else { -1.0 };
            sign * binom(n, i) * binom(n - i, k - i)
        };
        let mut truth = 0.0;
        for a in 0..=3 {
            for b in 0..=2 {
                let mut c = 0.0;
                for (i, row) in zs.iter().enumerate() {
                    for (j, z) in row.iter().enumerate() {
                        c += z * mono(3, i, a) * mono(2, j, b);
                    }
                }
                #[allow(clippy::cast_precision_loss)]
                let (af, bf) = (a as f64, b as f64);
                truth += 6.0 * c * (1.0 - af - bf) / ((bf + 1.0) * (af + bf + 2.0));
            }
        }
        (ku, kvv, control, vec![1.0; 12], truth)
    }

    /// The height net of the composite rows: curved enough that the
    /// midpoint rule's own error is far above the enclosure's other
    /// widths at the first rounds.
    const CUBIC_HEIGHTS: [[f64; 3]; 4] = [
        [0.0, 0.5, 0.25],
        [1.0, -0.5, 0.75],
        [-0.25, 1.0, 0.5],
        [0.5, 0.0, -0.5],
    ];

    fn the_triangle() -> Vec<TrimChord> {
        vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, 1.0)),
            iso((1.0, 1.0), (0.0, 0.0)),
        ]
    }

    /// **Q14 — the composite arm holds a closed form at every round,
    /// and narrows at third order.**
    ///
    /// The degree-`(3, 2)` chart [`cubic_by_quadratic`] is past the
    /// exact outer rule's window. Its diagonal chord is the one the rule
    /// integrates (`G_f = 0` along `v = 0`, and the vertical chord has
    /// no `du`), cut into `8·2^r` pieces at round `r`. Each round's
    /// enclosure holds the closed form, and each narrows the last by
    /// about eight: the remainder `h³/24·φ''` is a correction whose own
    /// width is `O(h⁴)` a piece, over `1/h` pieces.
    #[test]
    fn q14_the_composite_arm_holds_a_closed_form_at_every_round() {
        let (ku, kvv, control, w, truth) = cubic_by_quadratic(CUBIC_HEIGHTS);
        let chords = the_triangle();
        let mut widths = Vec::new();
        for round in 0..3 {
            let run = trimmed(
                &patch(&ku, &kvv, &control, &w),
                &chords,
                RoundWindow::at(round),
            )
            .expect("Q14: the composite arm answers");
            encloses(run.bounds.flux, truth, &format!("Q14 round {round} flux"));
            widths.push(run.bounds.flux.width());
        }
        for pair in widths.windows(2) {
            assert!(
                pair[1] < 0.15 * pair[0] && pair[1] > 0.1 * pair[0],
                "Q14: a round narrows the last by about eight (third order): {widths:?}"
            );
        }
        let b = met(trimmed(
            &patch(&ku, &kvv, &control, &w),
            &chords,
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        ))
        .expect("Q14: the composite arm reaches the target");
        encloses(b.flux, truth, "Q14 converged flux");
    }

    /// **Q15 — a composite face that never meets its caller stops at its
    /// budget, holding its closed form.** A caller that accepts no
    /// round runs the composite arm until the next round would pass
    /// its window's budget; the round it hands back is the narrowest, still
    /// an enclosure, which the door hands back as its bracket.
    #[test]
    fn q15_a_composite_face_short_of_its_caller_stops_at_the_wall() {
        let (ku, kvv, control, w, truth) = cubic_by_quadratic(CUBIC_HEIGHTS);
        let run = trimmed_patch_face_rounds::<f64>(
            &patch(&ku, &kvv, &control, &w),
            &[&the_triangle()],
            Band::linear(Tol::witness()).unwrap(),
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
            None,
            &mut |_, _| Ok(false),
        )
        .expect("Q15: the composite arm answers");
        assert_eq!(
            run.end,
            LaneEnd::Wall,
            "Q15: the wall ends the run: {run:?}"
        );
        encloses(run.bounds.flux, truth, "Q15 flux at the wall");
    }

    /// An independent reference for the trimmed lane's flux: the chart
    /// evaluated by its own Cox–de Boor recursion, the region clipped to
    /// each knot cell (where the integrand is one polynomial), each
    /// piece fanned into triangles and each triangle integrated by a
    /// Duffy-mapped 14 × 14 Gauss–Legendre rule on nodes found here.
    /// Nothing in it is the lane's: no `PatchGrid`, no Green form, no
    /// Newton–Cotes.
    pub(super) mod reference {
        use super::RVec3;

        /// `N_{i,p}(t)` and its derivative, by the recursion with
        /// `0/0 = 0` and half-open degree-0 supports.
        fn basis(knots: &[f64], i: usize, p: usize, t: f64) -> f64 {
            if p == 0 {
                return if knots[i] <= t && t < knots[i + 1] {
                    1.0
                } else {
                    0.0
                };
            }
            let left = knots[i + p] - knots[i];
            let right = knots[i + p + 1] - knots[i + 1];
            let a = if left > 0.0 {
                (t - knots[i]) / left * basis(knots, i, p - 1, t)
            } else {
                0.0
            };
            let b = if right > 0.0 {
                (knots[i + p + 1] - t) / right * basis(knots, i + 1, p - 1, t)
            } else {
                0.0
            };
            a + b
        }

        fn basis_d(knots: &[f64], i: usize, p: usize, t: f64) -> f64 {
            #[allow(clippy::cast_precision_loss)]
            let pf = p as f64;
            let left = knots[i + p] - knots[i];
            let right = knots[i + p + 1] - knots[i + 1];
            let a = if left > 0.0 {
                pf / left * basis(knots, i, p - 1, t)
            } else {
                0.0
            };
            let b = if right > 0.0 {
                pf / right * basis(knots, i + 1, p - 1, t)
            } else {
                0.0
            };
            a - b
        }

        /// A tensor B-spline chart, row-major in `u`.
        pub(in super::super) struct Chart {
            pub(in super::super) ku: Vec<f64>,
            pub(in super::super) kv: Vec<f64>,
            pub(in super::super) pu: usize,
            pub(in super::super) pv: usize,
            pub(in super::super) control: Vec<[f64; 3]>,
            /// One weight per control point: the chart is `A/w`.
            pub(in super::super) weights: Vec<f64>,
        }

        impl Chart {
            /// `(S, S_u, S_v)` at an interior point of a knot cell: the
            /// homogeneous sums `A`, `A_u`, `A_v` and `w`, `w_u`, `w_v`,
            /// then `S = A/w` by the quotient rule.
            pub(in super::super) fn jet(&self, u: f64, v: f64) -> [[f64; 3]; 3] {
                let (nu, nv) = (self.ku.len() - self.pu - 1, self.kv.len() - self.pv - 1);
                let (mut s, mut su, mut sv) = ([0.0; 3], [0.0; 3], [0.0; 3]);
                let (mut w, mut wu, mut wv) = (0.0, 0.0, 0.0);
                for i in 0..nu {
                    let (bu, du) = (
                        basis(&self.ku, i, self.pu, u),
                        basis_d(&self.ku, i, self.pu, u),
                    );
                    for j in 0..nv {
                        let (bv, dv) = (
                            basis(&self.kv, j, self.pv, v),
                            basis_d(&self.kv, j, self.pv, v),
                        );
                        let (c, wij) = (self.control[i * nv + j], self.weights[i * nv + j]);
                        w += bu * bv * wij;
                        wu += du * bv * wij;
                        wv += bu * dv * wij;
                        for k in 0..3 {
                            s[k] += bu * bv * wij * c[k];
                            su[k] += du * bv * wij * c[k];
                            sv[k] += bu * dv * wij * c[k];
                        }
                    }
                }
                for k in 0..3 {
                    s[k] /= w;
                    su[k] = (su[k] - s[k] * wu) / w;
                    sv[k] = (sv[k] - s[k] * wv) / w;
                }
                [s, su, sv]
            }

            /// `(f, g) = (⟨S, S_u×S_v⟩, |S_u×S_v|)` at an interior point.
            pub(in super::super) fn fg(&self, u: f64, v: f64) -> (f64, f64) {
                let [s, su, sv] = self.jet(u, v);
                let n = [
                    su[1] * sv[2] - su[2] * sv[1],
                    su[2] * sv[0] - su[0] * sv[2],
                    su[0] * sv[1] - su[1] * sv[0],
                ];
                (
                    s[0] * n[0] + s[1] * n[1] + s[2] * n[2],
                    (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt(),
                )
            }

            fn f(&self, u: f64, v: f64) -> f64 {
                self.fg(u, v).0
            }

            /// The lane's net, bracketed.
            pub(in super::super) fn net(&self) -> Vec<RVec3> {
                self.control.iter().map(|c| c.map(super::pt)).collect()
            }
        }

        /// Gauss–Legendre nodes and weights on `[0, 1]`, by Newton on
        /// `P_n` from the Chebyshev-like guess.
        fn gauss(n: usize) -> Vec<(f64, f64)> {
            let mut out = Vec::new();
            #[allow(clippy::cast_precision_loss)]
            let nf = n as f64;
            for i in 1..=n {
                #[allow(clippy::cast_precision_loss)]
                let mut x = (core::f64::consts::PI * (i as f64 - 0.25) / (nf + 0.5)).cos();
                let mut dp = 0.0;
                for _ in 0..100 {
                    let (mut p0, mut p1) = (1.0, x);
                    for k in 2..=n {
                        #[allow(clippy::cast_precision_loss)]
                        let kf = k as f64;
                        let p2 = ((2.0 * kf - 1.0) * x * p1 - (kf - 1.0) * p0) / kf;
                        p0 = p1;
                        p1 = p2;
                    }
                    dp = nf * (x * p1 - p0) / (x * x - 1.0);
                    let dx = p1 / dp;
                    x -= dx;
                    if dx.abs() < 1e-16 {
                        break;
                    }
                }
                let w = 2.0 / ((1.0 - x * x) * dp * dp);
                out.push((0.5 * (x + 1.0), 0.5 * w));
            }
            out
        }

        /// `(∫∫ f, ∫∫ g)` over `{u ∈ [ua, ub], lo(u) ≤ v ≤ hi(u)}`:
        /// iterated Gauss–Legendre, `u` cut at the chart's `u` knots and
        /// where `lo` or `hi` crosses a `v` knot (scanned and bisected),
        /// each piece in `sub` more, and `v` cut at the `v` knots, each
        /// piece in `sub / 4` more (at least one), so every rule sees one
        /// smooth piece. Read at two `sub`s, the drift between them sees
        /// both directions' resolution: the integrand is rational in `v`
        /// as well as `u` once the weights vary along `v`.
        pub(in super::super) fn region(
            chart: &Chart,
            (ua, ub): (f64, f64),
            lo: &dyn Fn(f64) -> f64,
            hi: &dyn Fn(f64) -> f64,
            sub: usize,
        ) -> (f64, f64) {
            let rule = gauss(16);
            let distinct = |k: &[f64]| {
                let mut b = k.to_vec();
                b.dedup();
                b
            };
            let (bu, bv) = (distinct(&chart.ku), distinct(&chart.kv));
            let mut ucuts = vec![ua, ub];
            ucuts.extend(bu.iter().copied().filter(|&k| ua < k && k < ub));
            for side in [lo, hi] {
                for &k in &bv {
                    let scan = 4000;
                    #[allow(clippy::cast_precision_loss)]
                    let at = |i: usize| ua + (ub - ua) * i as f64 / scan as f64;
                    for i in 0..scan {
                        let (u0, u1) = (at(i), at(i + 1));
                        let s0 = side(u0) - k;
                        if s0 * (side(u1) - k) < 0.0 {
                            let (mut a, mut b) = (u0, u1);
                            for _ in 0..200 {
                                let m = 0.5 * (a + b);
                                if (side(m) - k) * s0 > 0.0 {
                                    a = m;
                                } else {
                                    b = m;
                                }
                            }
                            ucuts.push(0.5 * (a + b));
                        }
                    }
                }
            }
            ucuts.sort_by(f64::total_cmp);
            ucuts.dedup();
            let (mut tf, mut tg) = (0.0, 0.0);
            for w in ucuts.windows(2) {
                for piece in 0..sub {
                    #[allow(clippy::cast_precision_loss)]
                    let (p, q) = (
                        w[0] + (w[1] - w[0]) * piece as f64 / sub as f64,
                        w[0] + (w[1] - w[0]) * (piece + 1) as f64 / sub as f64,
                    );
                    for &(x, wx) in &rule {
                        let u = p + (q - p) * x;
                        let (v0, v1) = (lo(u), hi(u));
                        let mut vc = vec![v0];
                        vc.extend(bv.iter().copied().filter(|&k| v0 < k && k < v1));
                        vc.push(v1);
                        let vsub = (sub / 4).max(1);
                        for vw in vc.windows(2) {
                            for vp in 0..vsub {
                                #[allow(clippy::cast_precision_loss)]
                                let (c, d) = (
                                    vw[0] + (vw[1] - vw[0]) * vp as f64 / vsub as f64,
                                    vw[0] + (vw[1] - vw[0]) * (vp + 1) as f64 / vsub as f64,
                                );
                                for &(y, wy) in &rule {
                                    let (f, g) = chart.fg(u, c + (d - c) * y);
                                    let jac = (q - p) * wx * (d - c) * wy;
                                    tf += jac * f;
                                    tg += jac * g;
                                }
                            }
                        }
                    }
                }
            }
            (tf, tg)
        }

        /// The convex polygon `poly` clipped to `[u0, u1] × [v0, v1]`.
        fn clip(poly: &[(f64, f64)], (u0, u1, v0, v1): (f64, f64, f64, f64)) -> Vec<(f64, f64)> {
            let mut out = poly.to_vec();
            let edges: [(usize, f64, bool); 4] =
                [(0, u0, true), (0, u1, false), (1, v0, true), (1, v1, false)];
            for (axis, at, keep_above) in edges {
                let coord = |p: (f64, f64)| if axis == 0 { p.0 } else { p.1 };
                let inside = |p: (f64, f64)| {
                    if keep_above {
                        coord(p) >= at
                    } else {
                        coord(p) <= at
                    }
                };
                let input = core::mem::take(&mut out);
                for (k, &a) in input.iter().enumerate() {
                    let b = input[(k + 1) % input.len()];
                    if inside(a) {
                        out.push(a);
                    }
                    if inside(a) != inside(b) {
                        let t = (at - coord(a)) / (coord(b) - coord(a));
                        out.push((a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)));
                    }
                }
                if out.is_empty() {
                    break;
                }
            }
            out
        }

        /// `∫∫ f` over the convex, counter-clockwise polygon `poly`.
        pub(in super::super) fn flux(chart: &Chart, poly: &[(f64, f64)]) -> f64 {
            let rule = gauss(14);
            let cells = |k: &[f64]| -> Vec<(f64, f64)> {
                k.windows(2)
                    .filter(|w| w[1] > w[0])
                    .map(|w| (w[0], w[1]))
                    .collect()
            };
            let mut total = 0.0;
            for (u0, u1) in cells(&chart.ku) {
                for (v0, v1) in cells(&chart.kv) {
                    let piece = clip(poly, (u0, u1, v0, v1));
                    for k in 1..piece.len().saturating_sub(1) {
                        let (a, b, c) = (piece[0], piece[k], piece[k + 1]);
                        // `x = a + s(b − a) + s·t(c − b)`, Jacobian `s·det`.
                        let det = (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0);
                        for &(s, ws) in &rule {
                            for &(t, wt) in &rule {
                                let x = (
                                    a.0 + s * (b.0 - a.0) + s * t * (c.0 - b.0),
                                    a.1 + s * (b.1 - a.1) + s * t * (c.1 - b.1),
                                );
                                total += ws * wt * s * det * chart.f(x.0, x.1);
                            }
                        }
                    }
                }
            }
            total
        }
    }

    /// A clamped knot vector of degree `p` on `[0, 1]` with `interior`.
    pub(super) fn clamped(p: usize, interior: &[f64]) -> Vec<f64> {
        let mut k = vec![0.0; p + 1];
        k.extend_from_slice(interior);
        k.extend(std::iter::repeat_n(1.0, p + 1));
        k
    }

    /// A chart of bidegree `(pu, pv)` with interior knots at `¼, ½, ¾` in
    /// `u` and `⅛, ⅜, ½, ⅞` in `v`: the polynomial surface
    /// `(u + ½u², v, 24uv + ½)`, its net read off its blossoms, plus a
    /// height of `¼·((3i + 5j + ij) mod 7 − 2)/8` per control point, so
    /// a different polynomial on each cell. The polynomial part is what
    /// makes `S_uu×S_uv` and `f_uu` below the chord large against the
    /// remainder's own width, so every term of `φ''` shows in the
    /// enclosure by round 3.
    fn piecewise_chart(pu: usize, pv: usize) -> reference::Chart {
        let ku = clamped(pu, &[0.25, 0.5, 0.75]);
        let kv = clamped(pv, &[0.125, 0.375, 0.5, 0.875]);
        let (nu, nv) = (ku.len() - pu - 1, kv.len() - pv - 1);
        // The blossom of `t` and of `t²` at a control point's knots.
        #[allow(clippy::cast_precision_loss)]
        let linear =
            |k: &[f64], p: usize, i: usize| k[i + 1..=i + p].iter().sum::<f64>() / p as f64;
        let square = |k: &[f64], p: usize, i: usize| {
            let args = &k[i + 1..=i + p];
            let mut pairs = 0.0;
            for (n, a) in args.iter().enumerate() {
                for b in &args[n + 1..] {
                    pairs += a * b;
                }
            }
            #[allow(clippy::cast_precision_loss)]
            let count = (p * (p - 1) / 2) as f64;
            pairs / count
        };
        let mut control = Vec::new();
        for i in 0..nu {
            for j in 0..nv {
                let (gu, gv) = (linear(&ku, pu, i), linear(&kv, pv, j));
                let z =
                    (f64::from(u32::try_from((3 * i + 5 * j + i * j) % 7).unwrap()) - 2.0) * 0.125;
                control.push([
                    gu + 0.5 * square(&ku, pu, i),
                    gv,
                    24.0 * gu * gv + 0.5 + 0.25 * z,
                ]);
            }
        }
        reference::Chart {
            ku,
            kv,
            pu,
            pv,
            weights: vec![1.0; control.len()],
            control,
        }
    }

    /// **Q16 — the composite arm holds an independent reference where
    /// its chords cross knots of both directions at varied slopes.**
    ///
    /// Bidegrees `(3, 3)` and `(4, 3)`, interior knots in both
    /// directions ([`piecewise_chart`]), and two convex regions whose
    /// chords have slopes far from `0` and `±1` and cross `v`-knots away
    /// from the `u`-knots: a quadrilateral, and a steep triangle
    /// (`ℓ′ ≈ ±4.5`). Each runs as iso chords and with its closing edge
    /// a `General` image, rounds 0–3, against [`reference::flux`]. The
    /// reference is exact to the rounding of a 14-point rule on each
    /// knot cell's polynomial; the enclosures are far wider.
    #[test]
    fn q16_the_composite_arm_holds_an_independent_reference_across_knots() {
        let regions: [(&str, Vec<(f64, f64)>); 2] = [
            (
                "quadrilateral",
                vec![(0.05, 0.03), (0.93, 0.2), (0.8, 0.97), (0.1, 0.7)],
            ),
            ("steep triangle", vec![(0.2, 0.05), (0.6, 0.1), (0.4, 0.98)]),
        ];
        for (pu, pv) in [(3usize, 3usize), (4, 3)] {
            let chart = piecewise_chart(pu, pv);
            let ku = KnotVector::clamped(chart.ku.clone(), pu).unwrap();
            let kvv = KnotVector::clamped(chart.kv.clone(), pv).unwrap();
            let net = chart.net();
            let w = vec![1.0; net.len()];
            for (name, poly) in &regions {
                let truth = reference::flux(&chart, poly);
                let n = poly.len();
                for closing in ["iso", "General"] {
                    let mut chords: Vec<TrimChord> =
                        (0..n).map(|k| iso(poly[k], poly[(k + 1) % n])).collect();
                    if closing == "General" {
                        chords[n - 1] = general(&[poly[n - 1], poly[0]], 0.0);
                    }
                    let mut rounds = Vec::new();
                    let run = trimmed_patch_face_rounds::<f64>(
                        &patch(&ku, &kvv, &net, &w),
                        &[&chords],
                        Band::linear(Tol::witness()).unwrap(),
                        RoundWindow {
                            first: 0,
                            last: 3,
                            budget: crate::props::quad::KERNEL_QUESTION_WORK,
                        },
                        None,
                        &mut |b, _| {
                            rounds.push(b.flux);
                            Ok(false)
                        },
                    );
                    let label = format!("Q16 ({pu},{pv}) {name}, {closing} closing chord");
                    run.unwrap_or_else(|e| panic!("{label}: the composite arm answers: {e:?}"));
                    assert_eq!(rounds.len(), 4, "{label}: rounds 0–3 ran");
                    for (r, flux) in rounds.iter().enumerate() {
                        encloses(*flux, truth, &format!("{label}, round {r}"));
                    }
                }
            }
        }
    }

    /// **Q17 — the closure gap is paid over the column `G` integrates,
    /// not over the trim box.**
    ///
    /// Q11's in-bracket gap, on a chart whose integrand vanishes on the
    /// trim box and is large below it: `S = (u, v, z(v))` with `z` the
    /// quadratic spline on knots `(0, ½, 1)` and heights `(400, 0, 0, 0)`,
    /// so `f = z − v·z′` is `0` on the upper span, where the triangle
    /// `(0.1, 0.6) → (0.9, 0.6) → (0.9, 0.9)` lies, and the flux it
    /// bounds is `0`. The walk's closing chord starts `0.375·d` along `u`
    /// from where the rim ends, so Green's sum differs from `0` by that
    /// gap times `|G_f| = |∫₀^{0.9} f| ≈ 133`, about `5e-4` at
    /// `d = 10⁻⁵`. A pad levered by the trim box's `sup|f| = 0` misses
    /// `0` (measured: reverting the pad to the trim box reds this row).
    #[test]
    fn q17_the_closure_gap_is_paid_over_the_column_below_the_trim() {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let kvv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let mut control = Vec::new();
        for u in [0.0, 1.0] {
            for (y, z) in [(0.0, 400.0), (0.25, 0.0), (0.75, 0.0), (1.0, 0.0)] {
                control.push([pt(u), pt(y), pt(z)]);
            }
        }
        let w = vec![1.0; 8];
        let d = 1.0e-5;
        let mut rim = iso((0.9, 0.6), (0.9, 0.9));
        rim.b = (Interval::from_bounds(0.9 - d, 0.9), pt(0.9));
        let mut g = general(&[(0.9 - d, 0.9), (0.1, 0.6)], 0.0);
        g.a = (
            Interval::from_bounds(0.9 - 1.5 * d, 0.9 - 0.25 * d),
            pt(0.9),
        );
        g.piece.as_mut().unwrap().control[0] = g.a;
        let chords = vec![iso((0.1, 0.6), (0.9, 0.6)), rim, g];
        let run = trimmed(&patch(&ku, &kvv, &control, &w), &chords, RoundWindow::at(0))
            .unwrap_or_else(|e| panic!("Q17: an in-bracket gap is paid, not refused: {e:?}"));
        encloses(run.bounds.flux, 0.0, "Q17 flux");
    }

    /// **Q13 — a piece whose control step backs up by less than ε is
    /// measured.**
    ///
    /// The image is vertical, folding back `40ε` past its start: not every piece
    /// is certified one-way, and none is refused or escalated for its
    /// shape. The loop is the unit square, area and flux `1` on the unit
    /// flat chart.
    #[test]
    fn q13_a_backward_step_inside_the_band_is_measured() {
        let eps = Tol::witness().get().eps;
        let (ku, kvv, control, w) = flat_chart(1.0);
        let net = patch(&ku, &kvv, &control, &w);
        let chords = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, 1.0)),
            iso((1.0, 1.0), (0.0, 1.0)),
            general(&[(0.0, 1.0), (0.0, 1.0 + 40.0 * eps), (0.0, 0.0)], 0.0),
        ];
        let out = trimmed(
            &net,
            &chords,
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        )
        .unwrap_or_else(|e| panic!("Q13: a backward step is measured, not refused: {e:?}"));
        let b = bounds_of(&out);
        encloses(b.flux, 1.0, "Q13 flux");
        encloses(b.area, 1.0, "Q13 area");
    }

    /// **Q12 — a chart knot an ulp from the chord's end is still a
    /// cut.**
    ///
    /// The chord's cuts used to apply [`knot_aligned_cuts`]' SLIVER guard
    /// to its own MANDATORY set, which is the opposite of the rule that
    /// function states in capitals: a dropped knot cut leaves the
    /// sub-chord straddling a knot by the guard's own width, the
    /// Newton–Cotes exactness argument fails on it, and no term pays.
    /// The guard's width is the same order as the outward rounding the
    /// lane calls its whole enclosure.
    ///
    /// The fixture puts the chart's `u` knot four ulps of the chord's
    /// span above the chord's start, inside the old `8·ulp` guard, and
    /// kinks the net across it so the two spans carry different
    /// polynomials.
    #[test]
    fn q12_a_knot_inside_the_old_sliver_guard_is_still_cut() {
        let c = 3.0;
        let uk = 4.0 * f64::EPSILON;
        let ku = KnotVector::clamped(vec![0.0, 0.0, uk, 1.0, 1.0], 1).unwrap();
        let kvv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        // x(u) jumps rate at `uk`: 0 → 0.5 over [0, uk], then 0.5 → 1.
        let mut control = Vec::new();
        for x in [0.0, 0.5, 1.0] {
            for v in [0.0, 1.0] {
                control.push([pt(x), pt(v), pt(c)]);
            }
        }
        let w = vec![1.0; 6];
        let chords = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, 1.0)),
            general(&[(1.0, 1.0), (0.0, 0.0)], 0.0),
        ];
        // `f = c·x′(u)` and `g = |x′|`; over the triangle
        // `{0 < v < u < 1}`, `∫∫ = ∫₀¹ x′(u)·u du`.
        let g_int = (0.5 / uk) * 0.5 * uk.powi(2) + (0.5 / (1.0 - uk)) * 0.5 * (1.0 - uk.powi(2));
        let b = bounds_of(
            &trimmed(
                &patch(&ku, &kvv, &control, &w),
                &chords,
                RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
            )
            .unwrap_or_else(|e| panic!("Q12: {e:?}")),
        );
        encloses(b.flux, c * g_int, "Q12 flux");
        encloses(b.area, g_int, "Q12 area");
    }

    /// **A strip's area is read off its density, however thin the strip
    /// and however its edges are stored.** On the quarter cylinder a strip
    /// `t` high between two copies of one arc has area `r·h·(π/2)·t` and
    /// flux `r` times that. At every `t` the climb ends on a lever
    /// ([`lever_met`]) and the call reads the flux to a tenth of its value,
    /// all within a quarter of a question's constant; the strip whose
    /// arcs are stored on 600 more knots spends no more (its hulls are
    /// tighter, so a climb can end a level sooner).
    ///
    /// **A lever left unmet costs the meter and never the enclosure**: a
    /// call with no budget holds a wide area and says it is not settled,
    /// and both its brackets hold the closed forms.
    ///
    /// Red against a climb with no [`AreaRule::by_density`]: the cell
    /// rule's levels take a call's whole constant at `t = 1e-3`, and at
    /// `1e-4` they end short of the lever.
    #[test]
    fn a_strips_area_is_read_off_its_density_however_thin() {
        let (r, h) = (2.0, 1.5);
        let (ku, kvv, control, w) = rational_quarter_cylinder(r, h);
        let net = patch(&ku, &kvv, &control, &w);
        let constant = crate::props::quad::KERNEL_QUESTION_WORK;
        for t in [1e-2, 1e-3, 1e-4] {
            let area = r * h * core::f64::consts::FRAC_PI_2 * t;
            let read = |interior: usize, budget: usize, wide: f64| {
                let low = [(0.0, 0.5 - t), (0.5, 0.8 - t), (1.0, 0.35 - t)];
                let high = [(1.0, 0.35), (0.5, 0.8), (0.0, 0.5)];
                let chords = [
                    stored_with_knots(&low, interior),
                    iso(low[2], high[0]),
                    stored_with_knots(&high, interior),
                    iso(high[2], low[0]),
                ];
                let mut flux = Interval::refused();
                let run = trimmed_patch_face_rounds::<f64>(
                    &net,
                    &[&chords],
                    Band::linear(Tol::witness()).unwrap(),
                    RoundWindow {
                        first: 0,
                        last: 24,
                        budget,
                    },
                    None,
                    &mut |b, _| {
                        flux = b.flux;
                        Ok(b.flux.width() <= wide * r * area)
                    },
                )
                .unwrap_or_else(|e| panic!("t {t:e}, {interior} knots: {e:?}"));
                let held = run.held.unwrap();
                for (what, x, truth) in [("area", held.area, area), ("flux", flux, r * area)] {
                    assert!(
                        x.lo() <= truth && truth <= x.hi(),
                        "t {t:e}, {interior} knots, budget {budget}: {what} {truth:e} outside {x:?}"
                    );
                }
                (held, run.spent, flux.width())
            };
            let (plain, dense) = (read(0, constant, 0.1), read(600, constant, 0.1));
            for (what, (held, spent, width)) in [("plain", plain), ("dense", dense)] {
                assert!(
                    held.settled && lever_met(held.area) && width <= 0.1 * r * area,
                    "t {t:e}, {what}: {held:?}, flux {width:e} wide"
                );
                assert!(
                    spent <= constant / 4,
                    "t {t:e}, {what}: {spent} units spent"
                );
            }
            assert!(
                dense.1 <= plain.1 + plain.1 / 20,
                "t {t:e}: {} units under 600 more knots, {} plain",
                dense.1,
                plain.1
            );
            if t < 1e-2 {
                let (held, ..) = read(0, 0, 0.0);
                assert!(
                    !held.settled && !lever_met(held.area),
                    "fixture, t {t:e}: {held:?}"
                );
            }
        }
    }

    /// **A strip on a chart whose density varies settles its area too**,
    /// the density read band by band ([`AreaRule::by_density`]). The flat
    /// chart `(x(u), v, ½)`, `x = (u + 9u²)/10`, whose density runs from
    /// 0.1 to 1.9 across the trim box, under strips `t` wide between two
    /// copies of one arc, one crossing the `u` axis and one the `v` axis,
    /// so the bands run each way. The areas are closed forms, the flux
    /// half of each, and the climb ends on a lever within an eighth of a
    /// question's constant.
    ///
    /// Red against a climb with no [`AreaRule::by_density`], and against
    /// one band over the whole box, where a spread of 19 misses the lever
    /// at every level.
    #[test]
    fn a_strip_settles_its_area_where_the_density_varies() {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kvv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control: Vec<RVec3> = [0.0, 0.05, 1.0]
            .into_iter()
            .flat_map(|x| [0.0, 1.0].map(|v| [pt(x), pt(v), pt(0.5)]))
            .collect();
        let net = patch(&ku, &kvv, &control, &[1.0; 6]);
        let constant = crate::props::quad::KERNEL_QUESTION_WORK;
        let c = [0.35, 0.95, 0.5];
        for t in [1e-3, 1e-4] {
            let mean = c.iter().sum::<f64>() / 3.0;
            let across = t * (1.0 - 9.0 * t) / 10.0 + 1.8 * t * mean;
            for (label, area, upright) in [("along u", t, false), ("along v", across, true)] {
                let point = |along: f64, height: f64| {
                    if upright {
                        (height, along)
                    } else {
                        (along, height)
                    }
                };
                let near = [
                    point(0.0, c[0] - t),
                    point(0.5, c[1] - t),
                    point(1.0, c[2] - t),
                ];
                let far = [point(1.0, c[2]), point(0.5, c[1]), point(0.0, c[0])];
                let chords = [
                    general(&near, 0.0),
                    iso(near[2], far[0]),
                    general(&far, 0.0),
                    iso(far[2], near[0]),
                ];
                let mut flux = Interval::refused();
                let run = trimmed_patch_face_rounds::<f64>(
                    &net,
                    &[&chords],
                    Band::linear(Tol::witness()).unwrap(),
                    RoundWindow {
                        first: 0,
                        last: 24,
                        budget: constant,
                    },
                    None,
                    &mut |b, _| {
                        flux = b.flux;
                        Ok(b.flux.width() <= 0.05 * area)
                    },
                )
                .unwrap_or_else(|e| panic!("{label}, t {t:e}: {e:?}"));
                let held = run.held.unwrap();
                println!("{label}, t {t:e}: {held:?}, {} units", run.spent);
                encloses(held.area, area, label);
                // The strip across `v` is the other's mirror image, so its
                // loop turns the other way.
                let half = if upright { -0.5 * area } else { 0.5 * area };
                encloses(flux, half, label);
                assert!(lever_met(held.area), "{label}, t {t:e}: {held:?}");
                assert!(
                    run.spent <= constant / 8,
                    "{label}, t {t:e}: {} units",
                    run.spent
                );
            }
        }
    }

    /// **A band's part is the region's, whatever the images do at its
    /// edges** ([`BandPart::of`]). Closed loops of three random cubic
    /// images, most folding back across a band edge and many crossing one
    /// another, cut in 1, 2 or 16 pieces, in eight bands each way. Brute
    /// force reads each band off the images themselves, column by column:
    /// the signed heights at which 1500 short segments an image cross 400
    /// lines. The band's chords match it within the lunes charged there,
    /// and every image point in the band is in its box.
    ///
    /// Red against charging a lune only to the band its chord starts in,
    /// and against reading a band's box off its chords alone.
    #[test]
    fn a_bands_part_matches_brute_force_under_folded_images() {
        const SEGMENTS: usize = 1500;
        const LINES: usize = 400;
        #[allow(clippy::cast_precision_loss)]
        let part_of = |k: usize, n: usize| k as f64 / n as f64;
        let mut rng = test_utils::fuzz::start("trim_density_band");
        let mut folds = 0usize;
        for case in 0..test_utils::fuzz::scaled(12) {
            let points: Vec<(f64, f64)> = (0..9)
                .map(|_| (rng.range(0.02, 0.98), rng.range(0.02, 0.98)))
                .collect();
            let images: Vec<[(f64, f64); 4]> = (0..3)
                .map(|i| {
                    let k = 3 * i;
                    [points[k], points[k + 1], points[k + 2], points[(k + 3) % 9]]
                })
                .collect();
            let chords: Vec<TrimChord> = images.iter().map(|c| general(c, 0.0)).collect();
            let cells = trim_cells(&chords, [1, 2, 16][case % 3]).unwrap();
            for along_v in [false, true] {
                let flip = |p: (f64, f64)| if along_v { (p.1, p.0) } else { p };
                let curves: Vec<Vec<(f64, f64)>> = images
                    .iter()
                    .map(|c| {
                        (0..=SEGMENTS)
                            .map(|k| {
                                let t = part_of(k, SEGMENTS);
                                let b = [
                                    (1.0 - t).powi(3),
                                    3.0 * t * (1.0 - t).powi(2),
                                    3.0 * t * t * (1.0 - t),
                                    t.powi(3),
                                ];
                                let sum = |f: &dyn Fn((f64, f64)) -> f64| {
                                    b.iter().zip(c).map(|(b, p)| b * f(*p)).sum::<f64>()
                                };
                                flip((sum(&|p| p.0), sum(&|p| p.1)))
                            })
                            .collect()
                    })
                    .collect();
                for k in 0..8 {
                    let (lo, hi) = (part_of(k, 8), part_of(k + 1, 8));
                    for curve in &curves {
                        let met = |w: &[(f64, f64)]| (w[0].0 < hi) != (w[1].0 < hi);
                        folds += usize::from(curve.windows(2).filter(|w| met(w)).count() > 1);
                    }
                    let part = BandPart::of(&cells, along_v, [lo, hi], 0.0).unwrap();
                    let mut brute = 0.0;
                    for line in 0..LINES {
                        let x = lo + (hi - lo) * (part_of(line, LINES) + 0.5 / part_of(LINES, 1));
                        for w in curves.iter().flat_map(|c| c.windows(2)) {
                            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
                            if (x0 <= x) != (x1 <= x) {
                                let y = y0 + (y1 - y0) * (x - x0) / (x1 - x0);
                                let across = (hi - lo) / part_of(LINES, 1);
                                brute += if x1 > x0 { -y * across } else { y * across };
                            }
                        }
                    }
                    let label = format!(
                        "case {case}, along v {along_v}, band {k}, {}",
                        test_utils::fuzz::replay()
                    );
                    let off = (mid(part.signed) - brute).abs();
                    assert!(
                        off <= part.lunes + 1e-4,
                        "{label}: {off:e} off brute force, lunes {:e}",
                        part.lunes
                    );
                    for (x, y) in curves.iter().flatten().filter(|p| lo <= p.0 && p.0 <= hi) {
                        let (bx, by) = part.reach.expect("an image point in the band");
                        assert!(
                            bx.lo() <= *x && *x <= bx.hi() && by.lo() <= *y && *y <= by.hi(),
                            "{label}: ({x}, {y}) outside {bx:?} × {by:?}"
                        );
                    }
                }
            }
        }
        assert!(folds >= 20, "{folds} images fold back across a band edge");
    }

    /// The Bézier arc through `points` stored on `interior` more knots,
    /// evenly spaced: the same curve, its control points the arc's
    /// blossom at each run of `p` knots, bracketed.
    pub(super) fn stored_with_knots(points: &[(f64, f64)], interior: usize) -> TrimChord {
        let p = points.len() - 1;
        let knots = clamped(
            p,
            &(1..=interior)
                .map(|i| i as f64 / (interior + 1) as f64)
                .collect::<Vec<_>>(),
        );
        let control: Vec<RPt2> = (0..knots.len() - p - 1)
            .map(|j| {
                let mut row: Vec<RPt2> = points.iter().map(|q| (pt(q.0), pt(q.1))).collect();
                for t in &knots[j + 1..=j + p] {
                    let (s, t) = (pt(1.0) - pt(*t), pt(*t));
                    row = row
                        .windows(2)
                        .map(|w| (s * w[0].0 + t * w[1].0, s * w[0].1 + t * w[1].1))
                        .collect();
                }
                row[0]
            })
            .collect();
        let n = control.len();
        let mut chord = general(points, 0.0);
        chord.piece = Some(
            TrimPiece::new(
                KnotVector::clamped(knots, p).unwrap(),
                control,
                vec![1.0; n],
            )
            .unwrap(),
        );
        chord
    }

    /// **A trim curve costs the same however many knots it is stored
    /// with, and reads the same face** (`[tolerance.measure]`). A bulged
    /// top stored as one Bézier arc and again on 2500 more knots, on a
    /// polynomial chart, on a rational one with an exact inner rule and
    /// on a rational one with weights both ways: the round's polygon has
    /// as many cells, a call over rounds 0–2 spends the same work and
    /// states the same next cost, and every round of both holds the
    /// module's Gauss–Legendre reference ([`reference::region`]), the
    /// dense copy's enclosure no wider than the plain one's beyond the
    /// cuts moved onto its knots.
    ///
    /// The arc spans `0.93` of the region's `u` reach, so a chord's share
    /// of the area's `u` cells is not a whole number that a cut moved onto
    /// a knot would round either way.
    ///
    /// Red against cutting an image at its own knots (2508 cells for 8),
    /// against a round's cost that counts them, and against a refusal of
    /// an image for its knots.
    #[test]
    fn a_trim_curve_costs_and_reads_the_same_however_many_knots_store_it() {
        let end = 0.93;
        let arc = [(end, 0.8), (0.5 * end, 0.95), (0.0, 0.85)];
        let top = |u: f64| {
            let s = u / end;
            let t = 1.0 - s;
            s * s * arc[0].1 + 2.0 * s * t * arc[1].1 + t * t * arc[2].1
        };
        let charts: [(&str, reference::Chart); 3] = [
            (
                "(2,2) polynomial",
                curved_rational((2, 2), (&[0.3], &[0.4]), &|_, _| 1.0),
            ),
            (
                "(2,1) 1:2:1 along u",
                curved_rational((2, 1), (&[], &[0.4]), &|i, _| [1.0, 2.0, 1.0][i]),
            ),
            (
                "(2,2) weights both ways",
                curved_rational((2, 2), (&[], &[]), &|i, j| {
                    [1.0, 1.5, 1.0][i] * [1.0, 0.8, 1.2][j] + 0.1 * (i * j) as f64
                }),
            ),
        ];
        for (label, chart) in &charts {
            let (ku, kvv, control) = net_of(chart);
            let net = patch(&ku, &kvv, &control, &chart.weights);
            let truth = |sub: usize| {
                let under = reference::region(chart, (0.0, end), &|_| 0.0, &top, sub);
                let beside = reference::region(chart, (end, 1.0), &|_| 0.0, &|_| 0.8, sub);
                (under.0 + beside.0, under.1 + beside.1)
            };
            let ((f4, g4), (tf, tg)) = (truth(4), truth(8));
            let slack = 1e-12 + 4.0 * (tf - f4).abs().max((tg - g4).abs());
            let read = |interior: usize| {
                let chords = vec![
                    iso((0.0, 0.0), (1.0, 0.0)),
                    iso((1.0, 0.0), (1.0, 0.8)),
                    iso((1.0, 0.8), (end, 0.8)),
                    stored_with_knots(&arc, interior),
                    iso((0.0, 0.85), (0.0, 0.0)),
                ];
                let mut rounds = Vec::new();
                let run = trimmed_patch_face_rounds::<f64>(
                    &net,
                    &[&chords],
                    Band::linear(Tol::witness()).unwrap(),
                    RoundWindow {
                        first: 0,
                        last: 2,
                        budget: crate::props::quad::KERNEL_QUESTION_WORK,
                    },
                    None,
                    &mut |b, _| {
                        rounds.push(*b);
                        Ok(false)
                    },
                )
                .unwrap_or_else(|e| panic!("{label}, {interior} knots: {e:?}"));
                let cells = trim_cells(&chords, IMAGE_INIT_PIECES).unwrap().len();
                (cells, run.spent, run.next_cost, rounds)
            };
            let (plain, dense) = (read(0), read(2500));
            assert_eq!(plain.0, 4 + IMAGE_INIT_PIECES, "{label}: round 0's cells");
            assert_eq!(
                (dense.0, dense.1, dense.2),
                (plain.0, plain.1, plain.2),
                "{label}: (cells, spent, next cost) under 2500 more knots"
            );
            // Over weights that stand still along `v` an image of one
            // polynomial is read once, whatever its knots.
            let rounds = if label.contains("along u") { 1 } else { 3 };
            assert_eq!(
                (plain.3.len(), dense.3.len()),
                (rounds, rounds),
                "{label}: rounds"
            );
            for (r, (a, b)) in plain.3.iter().zip(&dense.3).enumerate() {
                for (what, stored) in [("plain", a), ("dense", b)] {
                    for (q, x, truth) in [("flux", stored.flux, tf), ("area", stored.area, tg)] {
                        assert!(
                            x.lo() - slack <= truth && truth <= x.hi() + slack,
                            "{label}, {what}, round {r}: {q} {truth} outside {x:?}"
                        );
                    }
                }
                assert!(
                    b.flux.width() <= (1.01 * a.flux.width()).max(1e-12)
                        && b.area.width() <= 1.01 * a.area.width(),
                    "{label}, round {r}: the dense copy reads {b:?}, the plain one {a:?}"
                );
            }
        }
    }

    /// **A question's whole budget goes to the face, not to its image's
    /// spans.** A bulged top stored as one Bézier arc and on 5000 more
    /// knots, on a (2, 2) chart, refined until
    /// [`KERNEL_QUESTION_WORK`](crate::props::quad::KERNEL_QUESTION_WORK)
    /// is spent, as a question at a target it cannot reach does: both
    /// copies run the same rounds for the same units, and at the last the
    /// dense copy's flux is no wider than the plain one's beyond the cuts
    /// moved onto its knots.
    ///
    /// Red against a round's cost that counts the image's own knots.
    #[test]
    fn a_whole_budget_on_a_dense_image_goes_to_the_face() {
        let chart = curved_rational((2, 2), (&[0.3], &[0.4]), &|_, _| 1.0);
        let (ku, kvv, control) = net_of(&chart);
        let net = patch(&ku, &kvv, &control, &chart.weights);
        let read = |interior: usize| {
            let chords = vec![
                iso((0.0, 0.0), (1.0, 0.0)),
                iso((1.0, 0.0), (1.0, 0.8)),
                stored_with_knots(&[(1.0, 0.8), (0.5, 0.95), (0.0, 0.85)], interior),
                iso((0.0, 0.85), (0.0, 0.0)),
            ];
            let mut rounds = Vec::new();
            let run = trimmed_patch_face_rounds::<f64>(
                &net,
                &[&chords],
                Band::linear(Tol::witness()).unwrap(),
                RoundWindow {
                    first: 0,
                    last: usize::MAX,
                    budget: crate::props::quad::KERNEL_QUESTION_WORK,
                },
                None,
                &mut |b, _| {
                    rounds.push(b.flux);
                    Ok(false)
                },
            )
            .unwrap_or_else(|e| panic!("{interior} knots: {e:?}"));
            (run.spent, rounds)
        };
        let (plain, dense) = (read(0), read(5000));
        assert_eq!((plain.0, plain.1.len()), (dense.0, dense.1.len()));
        assert!(plain.1.len() > 6, "{} rounds", plain.1.len());
        let (a, b) = (plain.1.last().unwrap(), dense.1.last().unwrap());
        assert!(b.width() <= 1.01 * a.width(), "{b:?} against {a:?}");
        assert!(a.lo() <= b.hi() && b.lo() <= a.hi(), "{b:?} and {a:?}");
    }

    /// The even clamped knots of `n` points at degree `p`.
    #[allow(clippy::cast_precision_loss)]
    fn even_knots(n: usize, p: usize) -> Vec<f64> {
        (0..=n + p).map(|k| k.clamp(p, n) as f64).collect()
    }

    /// The piece of degree `p` on `points`, over even knots.
    fn clamped_piece(points: Vec<RPt2>, p: usize) -> ImagePiece {
        let knots = even_knots(points.len(), p);
        ImagePiece::on(points, &knots, p)
    }

    /// The piece of degree one whose control polygon is `points`, each an
    /// exact point.
    fn piece_of(points: &[(f64, f64)]) -> ImagePiece {
        clamped_piece(points.iter().map(|q| (pt(q.0), pt(q.1))).collect(), 1)
    }

    /// **The winding factor is attained**: polylines (a degree-1 piece
    /// over several knots is its polygon) that wind the point `(½, ½)` as
    /// often as `⌈R/2⌉` allows.
    ///
    /// - Three runs above and below the point, the chord closing over it:
    ///   twice, where a factor that reads a one-way piece's says once.
    /// - A square walked twice from its left end back to it, four runs and
    ///   no chord: twice.
    /// - A square walked once from the middle of its lower side, three
    ///   runs: once, and `⌈3/2⌉ = 2` where its ends are brackets with one
    ///   middle, which no longer show it closed.
    /// - Two of four legs crossing the chord's middle so steeply that
    ///   their brackets hold no sign of their advance: twice, where a
    ///   factor that skips such a leg reads one run and says once.
    #[test]
    fn the_winding_factor_is_attained() {
        let at = (0.5, 0.5);
        let twice = [
            (0.0, 1.0),
            (1.1, -1.0),
            (1.0, 3.0),
            (-0.1, 3.1),
            (-0.05, -1.0),
            (1.0, 1.0),
        ];
        let loops = [
            (0.0, 0.5),
            (0.5, 0.0),
            (1.0, 0.5),
            (0.5, 1.0),
            (0.0, 0.5),
            (0.5, 0.0),
            (1.0, 0.5),
            (0.5, 1.0),
            (0.0, 0.5),
        ];
        let once = [(0.4, 0.0), (1.0, 0.1), (0.9, 1.0), (0.0, 0.9), (0.4, 0.0)];
        for (label, points, want) in [
            ("three runs and a chord", &twice[..], 2),
            ("four runs, closed", &loops[..], 2),
            ("three runs, closed", &once[..], 1),
        ] {
            assert_eq!(winds(points, at).abs(), want, "{label}: the witness");
            assert_eq!(
                piece_of(points).lune_winding(),
                f64::from(want),
                "{label}: the factor"
            );
        }
        let mut fat = piece_of(&once);
        fat.points[0].0 = widen(pt(0.4), 1e-9);
        assert_eq!(fat.lune_winding(), 2.0, "ends not shown to be one point");

        let steep = [
            (0.0, -0.3),
            (0.51, 0.7),
            (0.49, -0.1),
            (0.505, 1.2),
            (1.0, -0.3),
        ];
        assert_eq!(winds(&steep, at).abs(), 2, "the steep legs' witness");
        let mut fat = piece_of(&steep);
        for point in &mut fat.points[1..4] {
            point.0 = widen(point.0, 0.02);
        }
        assert_eq!(fat.lune_winding(), 2.0, "legs of no certified sign");
    }

    /// **An image's pieces are those of one refinement at every cut**, bit
    /// for bit: the extraction inserts a point at a time into the knots the
    /// insertion reads, the same insertions in the same order. Against the
    /// refinement spelled at once, on a cubic image of 48 uneven spans and
    /// on random ones of degree 1 to 5 with up to 60 knots of any
    /// multiplicity, in 1 to 64 pieces, some cuts on knots.
    ///
    /// Red against clamping an insertion's knots one short of those it
    /// reads.
    #[test]
    fn an_images_pieces_are_one_refinements_whatever_the_knot_count() {
        let agree = |kv: KnotVector, m: usize, label: &str| {
            let (n, p) = (kv.control_count(), kv.degree());
            let control: Vec<RPt2> = (0..n)
                .map(|i| {
                    let t = i as f64 / (n - 1) as f64;
                    (pt(t + 0.01 * (7.0 * t).sin()), pt(0.3 * (5.0 * t).cos()))
                })
                .collect();
            let img = TrimPiece::new(kv.clone(), control.clone(), vec![1.0; n]).unwrap();
            let pieces = image_pieces(&img, m).unwrap();
            let add: Vec<f64> = image_cuts(&img, m)
                .iter()
                .flat_map(|b| {
                    let have = kv.multiplicity_of(*b).map_or(0, |(m, _)| m);
                    core::iter::repeat_n(*b, p - have)
                })
                .collect();
            let once = RingRefinement::new(&kv, &add).unwrap();
            let cu: Vec<Interval> = control.iter().map(|q| q.0).collect();
            let cv: Vec<Interval> = control.iter().map(|q| q.1).collect();
            let want: Vec<RPt2> = once.refine(&cu).into_iter().zip(once.refine(&cv)).collect();
            assert_eq!(pieces.len(), m, "{label}");
            let bits = |q: &RPt2| [q.0.lo(), q.0.hi(), q.1.lo(), q.1.hi()].map(f64::to_bits);
            let mut start = 0;
            for (k, piece) in pieces.iter().enumerate() {
                for (j, got) in piece.iter().enumerate() {
                    let w = &want[start + j];
                    assert_eq!(bits(got), bits(w), "{label}, piece {k} point {j}");
                }
                // Consecutive pieces share their end.
                start += piece.len() - 1;
            }
            assert_eq!(
                start + 1,
                want.len(),
                "{label}: the pieces are the whole net"
            );
        };
        let spans = 48usize;
        let mut knots = vec![0.0; 4];
        knots.extend((1..spans).map(|i| (i as f64 / spans as f64).powf(1.3)));
        knots.extend([1.0; 4]);
        agree(KnotVector::clamped(knots, 3).unwrap(), 8, "48 spans");

        let mut rng = test_utils::fuzz::start("trim_image_pieces");
        for case in 0..test_utils::fuzz::scaled(300) {
            let (p, m) = (1 + rng.below(5), 1 + rng.below(64));
            let mut interior: Vec<f64> = Vec::new();
            for _ in 0..rng.below(61) {
                let at = if rng.below(3) == 0 {
                    // On a cut, or so near that the cut moves onto it.
                    let on = (1 + rng.below(63)) as f64 / 64.0;
                    if rng.below(2) == 0 { on } else { on.next_up() }
                } else {
                    rng.range(0.001, 0.999)
                };
                interior.extend(vec![at; 1 + rng.below(p)]);
            }
            interior.sort_by(f64::total_cmp);
            let mut knots = vec![0.0; p + 1];
            for k in interior {
                if knots.iter().filter(|x| **x == k).count() < p {
                    knots.push(k);
                }
            }
            knots.extend(vec![1.0; p + 1]);
            let label = format!(
                "case {case}, degree {p}, {m} pieces, {knots:?}, {}",
                test_utils::fuzz::replay()
            );
            agree(KnotVector::clamped(knots, p).unwrap(), m, &label);
        }
    }

    /// A cut is a DOMAIN `m`th, moved onto the nearest knot within
    /// `GRID_CLEARANCE` of the spacing: with knots just past `1/4` and
    /// further off, the first cut is the nearer knot, while `1/2` and
    /// `3/4` stand and the knot at `0.6` cuts nothing.
    #[test]
    fn a_cut_within_the_clearance_of_a_knot_is_moved_onto_it() {
        let step = 0.25 * algebra::GRID_CLEARANCE;
        let near = 0.25 + 0.5 * step;
        let interior = [0.25 - 0.75 * step, near, 0.6];
        let kv = KnotVector::clamped(clamped(1, &interior), 1).unwrap();
        let img = TrimPiece::new(
            kv.clone(),
            kv.knots()[1..=5]
                .iter()
                .map(|t| (pt(*t), pt(0.0)))
                .collect(),
            vec![1.0; 5],
        )
        .unwrap();
        assert_eq!(image_cuts(&img, 4), [near, 0.5, 0.75]);
        let pieces = image_pieces(&img, 4).unwrap();
        assert_eq!(
            pieces.iter().map(|p| p.len()).collect::<Vec<_>>(),
            [3, 2, 3, 2],
            "a knot inside a piece keeps its control point: {pieces:?}"
        );
        for (piece, start) in pieces.iter().zip([0.0, near, 0.5, 0.75]) {
            let u = piece[0].0;
            assert!(u.lo() <= start && start <= u.hi(), "{u:?} vs {start}");
            assert!(u.hi() - u.lo() < 1e-12, "{u:?}");
        }
    }

    /// **A trim image's knot just past a round's uniform cut leaves no
    /// sliver piece that stops the face.** A flat chart `0.027 m` on a
    /// side (the spout wall of the teapot's wall 3 reads about that rate)
    /// is trimmed by a straight cubic image whose interior knot `k` lies
    /// `5·10⁻⁴` of its domain past the round's uniform cut at `¼`, just
    /// outside `algebra::GRID_CLEARANCE`. The span between the cut and
    /// the knot is `1.4e-5 m` long, and its control legs advance
    /// `4.6e-6 m` each, inside the band `(1e-6, 1e-5)`: nothing about a
    /// leg's length is decided against ε, so at ε = 1e-6 the face
    /// certifies with the knot there as with the knot at `0.26`, and
    /// encloses its area `0.5·s²` and flux `0.25·s²`.
    #[test]
    fn a_knot_just_past_a_uniform_cut_is_no_sliver_piece() {
        let s = 0.027;
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control: Vec<RVec3> = (0..2)
            .flat_map(|i| {
                (0..2).map(move |j| [pt(s * f64::from(i)), pt(s * f64::from(j)), pt(0.5)])
            })
            .collect();
        let net = patch(&kv, &kv, &control, &[1.0; 4]);
        let band = Band::new(1e-6, 1e-5).unwrap();
        let line = |k: f64| -> TrimChord {
            let interior = [0.1, 0.2, k, 0.4, 0.55, 0.7, 0.85];
            let mut knots = vec![0.0; 4];
            knots.extend(interior);
            knots.extend([1.0; 4]);
            let kv = KnotVector::clamped(knots.clone(), 3).unwrap();
            let (a, b) = ((1.0, 0.6), (0.0, 0.4));
            // Control points at the Greville abscissae: linear precision,
            // so the image is the straight chord at uniform speed.
            let control: Vec<RPt2> = (0..kv.control_count())
                .map(|j| {
                    let t = (knots[j + 1] + knots[j + 2] + knots[j + 3]) / 3.0;
                    (pt(a.0 + (b.0 - a.0) * t), pt(a.1 + (b.1 - a.1) * t))
                })
                .collect();
            let n = control.len();
            TrimChord {
                a: (pt(a.0), pt(a.1)),
                b: (pt(b.0), pt(b.1)),
                piece: Some(TrimPiece::new(kv, control, vec![1.0; n]).unwrap()),
                forward: true,
                env: pt(0.0),
            }
        };
        let run = |k: f64| {
            let chords = vec![
                iso((0.0, 0.0), (1.0, 0.0)),
                iso((1.0, 0.0), (1.0, 0.6)),
                line(k),
                iso((0.0, 0.4), (0.0, 0.0)),
            ];
            trimmed_patch_face_rounds::<f64>(
                &net,
                &[&chords],
                band,
                RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
                None,
                &mut to_target(1e-6),
            )
        };
        for k in [0.26, 0.2505] {
            let b = met(run(k)).unwrap_or_else(|e| panic!("the knot at {k}: {e:?}"));
            encloses(b.area, 0.5 * s * s, &format!("area, the knot at {k}"));
            encloses(b.flux, 0.25 * s * s, &format!("flux, the knot at {k}"));
        }
    }

    /// **A straight trim image certifies whatever its parametrisation
    /// or size**: no piece's shape or length is decided against ε, so
    /// none is refused or escalated. Each row trims a flat chart `s` on a
    /// side by the straight cubic image from `(1, 0.6)` to `(0, 0.4)`
    /// and must enclose the area `0.5·s²` and the flux `0.25·s²` at the
    /// witness tolerance:
    ///
    /// - starting from rest (`P0 = P1`), so its first leg does not
    ///   advance and no piece holding it is certified one-way;
    /// - two interior image knots `4e-16` apart;
    /// - an image span `1e-7` of its domain long;
    /// - a face sized from the run's band: its mean width, area over
    ///   boundary (`0.156·s`), is twice the band's upper edge;
    /// - a face `10 µm` on a side, `1.56 µm` in mean width: where the
    ///   band holds that width (ε `1e-6`) the extent gate escalates it,
    ///   the size refusal the gate exists for, and elsewhere it certifies.
    #[test]
    fn a_straight_image_certifies_whatever_its_parametrisation_or_size() {
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = Tol::witness().get().eps;
        let greville = |knots: &[f64]| -> Vec<f64> {
            (0..knots.len() - 4)
                .map(|j| (knots[j + 1] + knots[j + 2] + knots[j + 3]) / 3.0)
                .collect()
        };
        let clamped = |interior: &[f64]| -> Vec<f64> {
            let mut knots = vec![0.0; 4];
            knots.extend_from_slice(interior);
            knots.extend([1.0; 4]);
            knots
        };
        // Area over boundary of the unit row's trapezoid.
        let mean_width = 0.5 / (2.0 + 1.04f64.sqrt());
        let rows: [(&str, f64, Vec<f64>, Vec<f64>); 5] = [
            ("from rest", 0.027, clamped(&[]), vec![0.0, 0.0, 0.5, 1.0]),
            (
                "knots 4e-16 apart",
                0.027,
                clamped(&[0.5, 0.5 + 4e-16]),
                greville(&clamped(&[0.5, 0.5 + 4e-16])),
            ),
            (
                "a 1e-7 span",
                0.027,
                clamped(&[0.3, 0.3 + 1e-7]),
                greville(&clamped(&[0.3, 0.3 + 1e-7])),
            ),
            (
                "a face twice the band wide",
                2.0 * band.escalate() / mean_width,
                clamped(&[0.25, 0.5, 0.75]),
                greville(&clamped(&[0.25, 0.5, 0.75])),
            ),
            (
                "a 10 µm face",
                1e-5,
                clamped(&[0.25, 0.5, 0.75]),
                greville(&clamped(&[0.25, 0.5, 0.75])),
            ),
        ];
        for (label, s, knots, along) in rows {
            let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let control: Vec<RVec3> = (0..2)
                .flat_map(|i| {
                    (0..2).map(move |j| [pt(s * f64::from(i)), pt(s * f64::from(j)), pt(0.5)])
                })
                .collect();
            let net = patch(&kv, &kv, &control, &[1.0; 4]);
            let (a, b) = ((1.0, 0.6), (0.0, 0.4));
            let image: Vec<RPt2> = along
                .iter()
                .map(|t| (pt(a.0 + (b.0 - a.0) * t), pt(a.1 + (b.1 - a.1) * t)))
                .collect();
            let n = image.len();
            let line = TrimChord {
                a: (pt(a.0), pt(a.1)),
                b: (pt(b.0), pt(b.1)),
                piece: Some(
                    TrimPiece::new(KnotVector::clamped(knots, 3).unwrap(), image, vec![1.0; n])
                        .unwrap(),
                ),
                forward: true,
                env: pt(0.0),
            };
            let chords = vec![
                iso((0.0, 0.0), (1.0, 0.0)),
                iso((1.0, 0.0), (1.0, 0.6)),
                line,
                iso((0.0, 0.4), (0.0, 0.0)),
            ];
            let out = trimmed_patch_face_rounds::<f64>(
                &net,
                &[&chords],
                band,
                RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
                None,
                &mut to_target(eps),
            );
            if s * mean_width < band.escalate() {
                assert!(
                    matches!(
                        &out,
                        Err(PropsError::Escalated {
                            check: crate::props::PropsCheck::Extent,
                            ..
                        })
                    ),
                    "{label}: a mean width of {} m in the band {band:?}: {out:?}",
                    s * mean_width
                );
                continue;
            }
            let b = met(out).unwrap_or_else(|e| panic!("{label}: {e:?}"));
            encloses(b.area, 0.5 * s * s, &format!("{label} area"));
            encloses(b.flux, 0.25 * s * s, &format!("{label} flux"));
        }
    }

    /// The flat unit chart `S = (u, v, ½)`.
    fn flat_unit() -> (KnotVector, Vec<RVec3>) {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = (0..2)
            .flat_map(|i| (0..2).map(move |j| [pt(f64::from(i)), pt(f64::from(j)), pt(0.5)]))
            .collect();
        (kv, control)
    }

    /// A straight cubic image from `a` to `b`.
    fn straight_cubic(a: (f64, f64), b: (f64, f64), env: f64) -> TrimChord {
        let at = |t: f64| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        general(&[a, at(1.0 / 3.0), at(2.0 / 3.0), b], env)
    }

    /// `chord` with an envelope of half-width `env`.
    fn enveloped(chord: TrimChord, env: f64) -> TrimChord {
        TrimChord {
            env: pt(env),
            ..chord
        }
    }

    /// `chords` on [`flat_unit`] as a walk reads them: no round accepted.
    fn walked(chords: &[TrimChord], window: RoundWindow, held: Option<HeldFace>) -> LaneRun {
        let (kv, control) = flat_unit();
        let net = patch(&kv, &kv, &control, &[1.0; 4]);
        let band = Band::linear(Tol::witness()).unwrap();
        trimmed_patch_face_rounds::<f64>(&net, &[chords], band, window, held, &mut |_, _| Ok(false))
            .unwrap_or_else(|e| panic!("a closed walk on a flat chart reads: {e:?}"))
    }

    /// **An area no level narrows is read once.** Four faces of the flat
    /// unit chart whose area misses the meter's lever on width that a
    /// finer polygon leaves alone (an envelope, iso chords), each read as
    /// a walk reads it. Each holds level 0's area, settled, for no more
    /// work than one reading, the density's included where the share
    /// misses:
    ///
    /// - a loop of vertical iso chords, no `u` extent;
    /// - the same with one edge a straight vertical cubic image;
    /// - a face `1e-4` wide with a vertical image;
    /// - the same with that image slanted by `1e-5`.
    #[test]
    fn an_area_no_level_narrows_is_read_once() {
        let w = 1e-4;
        let vertical = |edge: TrimChord| {
            vec![
                iso((0.0, 0.0), (0.0, 0.5)),
                iso((0.0, 0.5), (0.0, 1.0)),
                edge,
            ]
        };
        let thin = |top: f64| {
            vec![
                enveloped(iso((0.0, 0.0), (w, 0.0)), w),
                straight_cubic((w, 0.0), (top, 1.0), w),
                enveloped(iso((top, 1.0), (0.0, 1.0)), w),
                enveloped(iso((0.0, 1.0), (0.0, 0.0)), w),
            ]
        };
        let faces = [
            (
                "iso only",
                vertical(enveloped(iso((0.0, 1.0), (0.0, 0.0)), 1e-3)),
                0.0,
                1_560,
            ),
            (
                "a vertical image, no extent",
                vertical(straight_cubic((0.0, 1.0), (0.0, 0.0), 1e-3)),
                0.0,
                5_200,
            ),
            ("a vertical image", thin(w), w, 73_304),
            (
                "a slanted image",
                thin(1.1 * w),
                1.05 * w,
                // The density's bands, and its look at each of the 11 chords.
                681_608 + (DENSITY_BANDS + 11) * w_trimmed_area(1, 1),
            ),
        ];
        for (label, chords, area, ceiling) in faces {
            let run = walked(
                &chords,
                RoundWindow {
                    first: 0,
                    last: 0,
                    budget: crate::props::quad::KERNEL_QUESTION_WORK,
                },
                None,
            );
            encloses(run.bounds.area, area, label);
            let held = run.held.expect("the trimmed lane holds its area");
            assert_eq!((held.level, held.settled), (0, true), "{label}: {held:?}");
            assert!(run.spent <= ceiling, "{label}: spent {}", run.spent);
        }
    }

    /// **Every call ends within its budget, whatever the face.** Thin and
    /// ordinary faces of the flat unit chart, their widths, envelopes and
    /// slants drawn over many decades from a fixed seed, their far edge an
    /// iso chord, a straight cubic image or a bowed one. Each is read at
    /// a budget of nothing, whose one round and one level are the least a
    /// call reads, and then resumed over a budget: a call spends at most
    /// the more of the two, the area it answers holds the face's own, and
    /// once an area is settled a resumed call reads none.
    /// These faces settle at level 0; the rational face after them is the
    /// one that climbs.
    #[test]
    fn every_call_ends_within_its_budget() {
        const BUDGET: usize = 500_000;
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut draw = |lo: f64, hi: f64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            #[allow(clippy::cast_precision_loss)]
            let unit = (state >> 11) as f64 / (1u64 << 53) as f64;
            lo + (hi - lo) * unit
        };
        for case in 0..24 {
            let w = 10f64.powf(draw(-9.0, -0.3));
            let env = 10f64.powf(draw(-9.0, -1.0));
            let slant = [0.0, 10f64.powf(draw(-9.0, 0.0))][case % 2];
            let top = w * (1.0 + slant * 0.5);
            let bow = 0.4 * draw(0.0, 1.0);
            // The far edge, and the area between it and `u = 0`.
            let (far, area) = match case % 3 {
                0 => (enveloped(iso((w, 0.0), (w, 1.0)), env), w),
                1 => (straight_cubic((w, 0.0), (top, 1.0), env), 0.5 * (w + top)),
                _ => {
                    let mid = 0.5 * (w + top) + bow * w;
                    (
                        general(&[(w, 0.0), (mid, 0.5), (top, 1.0)], env),
                        (w + mid + top) / 3.0,
                    )
                }
            };
            let end = if case % 3 == 0 { w } else { top };
            let chords = vec![
                enveloped(iso((0.0, 0.0), (w, 0.0)), env),
                far,
                enveloped(iso((end, 1.0), (0.0, 1.0)), env),
                enveloped(iso((0.0, 1.0), (0.0, 0.0)), env),
            ];
            let label = format!("case {case}: w {w:e}, env {env:e}, top {top:e}, bow {bow}");
            let window = |first: usize, budget: usize| RoundWindow {
                first,
                last: first,
                budget,
            };
            let least = walked(&chords, window(0, 0), None).spent;
            let mut held = None;
            for round in 0..3 {
                let run = walked(&chords, window(round, BUDGET), held);
                encloses(run.bounds.area, area, &label);
                let floor = walked(&chords, window(round, 0), held).spent;
                assert!(
                    run.spent <= BUDGET.max(floor),
                    "{label}: round {round} spent {} of {BUDGET}, at least {floor} (level 0: \
                     {least}), holding {held:?}",
                    run.spent
                );
                let now = run.held.expect("the trimmed lane holds its area");
                if let Some(before) = held.filter(|before: &HeldFace| before.settled) {
                    assert_eq!(now.level, before.level, "{label}");
                }
                held = Some(now);
            }
        }
        // A rational chart whose area climbs, at budgets that end the
        // climb at each level it reaches.
        let chart = curved_rational((2, 1), (&[], &[]), &|i, _| [1.0, 40.0, 1.0][i]);
        let (ku, kvv, control) = net_of(&chart);
        let net = patch(&ku, &kvv, &control, &chart.weights);
        let chords = vec![
            iso((0.0, 0.3), (1.0, 0.3)),
            iso((1.0, 0.3), (1.0, 0.8)),
            general(&[(1.0, 0.8), (0.5, 0.95), (0.0, 0.85)], 0.0),
            iso((0.0, 0.85), (0.0, 0.3)),
        ];
        let read = |budget: usize| {
            trimmed_patch_face_rounds::<f64>(
                &net,
                &[&chords],
                Band::linear(Tol::witness()).unwrap(),
                RoundWindow {
                    first: 0,
                    last: 0,
                    budget,
                },
                None,
                &mut |_, _| Ok(false),
            )
            .unwrap()
        };
        let least = read(0).spent;
        let levels: Vec<usize> = [1usize << 20, 1 << 22, 1 << 23]
            .into_iter()
            .map(|budget| {
                let run = read(budget);
                assert!(
                    run.spent <= budget.max(least),
                    "spent {} of {budget}, at least {least}",
                    run.spent
                );
                run.held.expect("the trimmed lane holds its area").level
            })
            .collect();
        assert_eq!(levels, [0, 1, 2], "a larger budget climbs further");
    }

    /// **A density is read on both sides of a crease.** The flat chart
    /// `(x(u), v, ½)`, `x` of slope 0.2 up to its knot at `u = ½` and 1.8
    /// past it, so `g` jumps ninefold there: over every window across
    /// the knot the range holds both slopes, and over one beside it the
    /// one slope alone. A hairline across the crease has its closed-form
    /// area in the bracket.
    ///
    /// Red against reading a window's middle and slopes across its knots.
    #[test]
    fn a_density_is_read_on_both_sides_of_a_crease() {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
        let kvv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control: Vec<RVec3> = [0.0, 0.1, 1.0]
            .into_iter()
            .flat_map(|x| [0.0, 1.0].map(|v| [pt(x), pt(v), pt(0.5)]))
            .collect();
        let net = patch(&ku, &kvv, &control, &[1.0; 6]);
        for t in [1e-2, 1e-4, 1e-6] {
            // Under a top from 0.6 to 0.9, straight, with a third point so
            // that it is an image.
            let chords = vec![
                iso((0.5 - t, 0.0), (0.5 + t, 0.0)),
                iso((0.5 + t, 0.0), (0.5 + t, 0.9)),
                general(&[(0.5 + t, 0.9), (0.5, 0.75), (0.5 - t, 0.6)], 0.0),
                iso((0.5 - t, 0.6), (0.5 - t, 0.0)),
            ];
            let area = t * (0.2 * 0.675 + 1.8 * 0.825);
            let (tb_u, tb_v) = trim_box(&chords);
            let read = Chart::of(&net, (tb_u, tb_v), AreaReads::Asked).unwrap();
            let rule = AreaRule {
                chart: &read,
                net: &net,
                trim_box: (tb_u, tb_v),
                sup_g: 1.8,
                col_g: 1.8,
                v_reach: 1.0,
                weight: 1,
            };
            let window = |lo: f64, hi: f64| ParamRange::new(lo, hi).unwrap();
            let up = window(0.0, 0.5);
            for (lo, hi, slopes) in [
                (0.5 - t, 0.5 + 0.5 * t, vec![0.2, 1.8]),
                (0.5 - 0.1 * t, 0.5 + t, vec![0.2, 1.8]),
                (0.5 - t, 0.5 - 0.5 * t, vec![0.2]),
                (0.5 + 0.5 * t, 0.5 + t, vec![1.8]),
                // An ulp wide, where the rounded middle is the knot.
                (0.5f64.next_down(), 0.5, vec![0.2]),
            ] {
                let (g, _) = rule.density(window(lo, hi), up);
                for slope in &slopes {
                    assert!(
                        g.lo() <= *slope && *slope <= g.hi(),
                        "t {t:e}, [{lo}, {hi}]: {slope} outside {g:?}"
                    );
                }
                assert!(
                    slopes.len() == 2 || g.width() <= 1e-9,
                    "t {t:e}, [{lo}, {hi}]: {g:?}"
                );
            }
            let vbreaks: Vec<f64> = net.knots_v().breakpoints().collect();
            let polygon = Polygon::at(
                &Trim::of(&[&chords]),
                IMAGE_INIT_PIECES,
                &read,
                (1.8, 1.0),
                &vbreaks,
                CrossingCut::Midpoint,
            )
            .unwrap();
            let mut cells = 0;
            let (bracket, _) = rule.by_density(&polygon, &mut cells).unwrap();
            encloses(bracket, area, "a hairline across the crease");
        }
    }

    /// **A corner that a rounding takes off the chart is held to it and paid
    /// for.** A face over the whole of a curved chart, polynomial and rational,
    /// one corner off each of the four sides in turn, by `1e-17` or an ulp:
    /// the flux and the area are certified, meet the ones with the corner on
    /// the side, and are wider by a rounding and no less. A corner `1e-9` off
    /// is no rounding, and the face refuses or answers as it did.
    ///
    /// Red where the corner is left off the chart (the rational area is NaN
    /// there), where the move is not charged, and where any distance is held.
    #[test]
    fn a_corner_a_rounding_off_the_chart_is_held_to_it() {
        let charts = [
            (
                "polynomial",
                curved_rational((3, 2), (&[], &[0.5]), &|_, _| 1.0),
            ),
            (
                "rational",
                curved_rational((2, 1), (&[], &[]), &|i, _| [1.0, 0.7, 1.0][i]),
            ),
        ];
        for (name, chart) in &charts {
            let (ku, kvv, control) = net_of(chart);
            let net = patch(&ku, &kvv, &control, &chart.weights);
            let whole = Interval::hull(pt(0.0), pt(1.0));
            let read = Chart::of(&net, (whole, whole), AreaReads::Asked).unwrap();
            let polygon = |corners: [(f64, f64); 4]| {
                let chords: Vec<TrimChord> = (0..4)
                    .map(|i| iso(corners[i], corners[(i + 1) % 4]))
                    .collect();
                Polygon::at(
                    &Trim::of(&[&chords]),
                    1,
                    &read,
                    (1.0, 1.0),
                    &[0.0, 1.0],
                    CrossingCut::Bracket,
                )
                .unwrap()
            };
            let face = |corners: [(f64, f64); 4]| {
                let chords: Vec<TrimChord> = (0..4)
                    .map(|i| iso(corners[i], corners[(i + 1) % 4]))
                    .collect();
                let mut seen = None;
                let run = trimmed_patch_face_rounds::<f64>(
                    &net,
                    &[&chords],
                    Band::linear(Tol::witness()).unwrap(),
                    RoundWindow::at(0),
                    None,
                    &mut |b, _| {
                        seen = Some((b.flux, b.area));
                        Ok(true)
                    },
                );
                (seen, run.is_ok())
            };
            let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
            let (on, true) = face(square) else {
                panic!("{name}: the whole chart measures")
            };
            let (flux, area) = on.unwrap();
            let past = 1.0f64.next_up();
            for (side, corner, by, moved) in [
                ("v below", 1, 1e-17, (1.0, -1e-17)),
                ("u below", 3, 1e-17, (-1e-17, 1.0)),
                ("v above", 2, past - 1.0, (1.0, past)),
                ("u above", 2, past - 1.0, (past, 1.0)),
                ("both below", 0, 2e-17, (-1e-17, -1e-17)),
            ] {
                let mut corners = square;
                corners[corner] = moved;
                let at = format!("{name}, {side}");
                let (seen, ok) = face(corners);
                let (f, a) = seen.unwrap_or_else(|| panic!("{at}: a round is read"));
                assert!(
                    ok && f.is_certified() && a.is_certified(),
                    "{at}: {f:?}, {a:?}"
                );
                for (x, y) in [(f, flux), (a, area)] {
                    assert!(
                        x.lo() <= y.hi() && y.lo() <= x.hi(),
                        "{at}: {x:?} meets {y:?}"
                    );
                    assert!(x.width() <= y.width() + 1e-13, "{at}: {x:?} against {y:?}");
                }
                let (held, level) = (polygon(corners), polygon(square));
                assert_eq!(held.winding, level.winding, "{at}: it winds as it did");
                assert_eq!(
                    (held.gap_u, held.gap_v),
                    (0.0, 0.0),
                    "{at}: its walk closes"
                );
                assert!(
                    held.cells.iter().all(|c| [c.a, c.b]
                        .iter()
                        .all(|q| (0.0..=1.0).contains(&q.0) && (0.0..=1.0).contains(&q.1))),
                    "{at}: every end is on the chart"
                );
                // The corner's two chords, each a unit long, moved by `by`.
                assert!(
                    held.vertex_pad - level.vertex_pad >= 2.0 * by,
                    "{at}: {:e} is charged for a move of {by:e}",
                    held.vertex_pad
                );
                let far = match side {
                    "v below" => (1.0, -1e-9),
                    "u below" => (-1e-9, 1.0),
                    "v above" => (1.0, 1.0 + 1e-9),
                    "u above" => (1.0 + 1e-9, 1.0),
                    _ => (-1e-9, -1e-9),
                };
                corners[corner] = far;
                assert!(
                    polygon(corners).cells.iter().any(|c| c.a == far),
                    "{at}: a corner a nanometre off stays where it is"
                );
                if *name == "rational" && side == "v below" {
                    assert!(!face(corners).1, "{at}: and its area refuses");
                }
            }
        }
    }

    /// The quadratic Bézier through `points`, held at its first point over
    /// `[0, at]` and run on `[at, 1]`: a coarse cut takes it for its chord.
    fn late(points: [(f64, f64); 3], at: f64) -> TrimChord {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, at, at, 1.0, 1.0, 1.0], 2).unwrap();
        let net = [points[0], points[0], points[0], points[1], points[2]];
        TrimChord {
            piece: Some(
                TrimPiece::new(
                    kv,
                    net.iter().map(|q| (pt(q.0), pt(q.1))).collect(),
                    vec![1.0; net.len()],
                )
                .unwrap(),
            ),
            ..general(&points, 0.0)
        }
    }

    /// A chart `(x(u), v, 1/2)` with `x′` one slope before `u = 1/2` and
    /// another past it, and a loop on it: a bar from `left` to `0.7`, `tall`
    /// high under `v = 1/2`, and a strip `wide` across between two copies of
    /// one arc, `bulge` out, that climbs from the bar's corner. The right
    /// copy runs on the last part of its parameter and the left one evenly,
    /// so a coarse polygon crosses itself, the strip's part of it lying the
    /// other way. Returns the net, the loop (clockwise where `back`) and the
    /// face's area.
    struct Folded {
        slopes: (f64, f64),
        left: f64,
        tall: f64,
        wide: f64,
        bulge: f64,
        late_at: f64,
        back: bool,
    }

    impl Folded {
        fn face(&self) -> ((KnotVector, KnotVector, Vec<RVec3>), Vec<TrimChord>, f64) {
            let (s0, s1) = self.slopes;
            let ku = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
            let kvv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let control = [0.0, 0.5 * s0, 0.5 * (s0 + s1)]
                .into_iter()
                .flat_map(|x| [0.0, 1.0].map(|v| [pt(x), pt(v), pt(0.5)]))
                .collect();
            let right = 0.7 + self.wide;
            let low = 0.5 - self.tall;
            let arc = |u: f64| [(u, 0.5), (u + self.bulge, 0.7), (u, 0.9)];
            let turned = |[a, b, c]: [(f64, f64); 3]| [c, b, a];
            let chords = if self.back {
                vec![
                    iso((self.left, low), (self.left, 0.5)),
                    iso((self.left, 0.5), (0.7, 0.5)),
                    general(&arc(0.7), 0.0),
                    iso((0.7, 0.9), (right, 0.9)),
                    late(turned(arc(right)), self.late_at),
                    iso((right, 0.5), (right, low)),
                    iso((right, low), (self.left, low)),
                ]
            } else {
                vec![
                    iso((self.left, low), (right, low)),
                    iso((right, low), (right, 0.5)),
                    late(arc(right), self.late_at),
                    iso((right, 0.9), (0.7, 0.9)),
                    general(&turned(arc(0.7)), 0.0),
                    iso((0.7, 0.5), (self.left, 0.5)),
                    iso((self.left, 0.5), (self.left, low)),
                ]
            };
            let bar = s0 * (0.5 - self.left) + s1 * (right - 0.5);
            let area = bar * self.tall + s1 * self.wide * 0.4;
            ((ku, kvv, control), chords, area)
        }
    }

    /// The polygon's own signed area, which proves nothing of its images.
    fn shoelace(cells: &[TrimCell]) -> f64 {
        cells
            .iter()
            .map(|c| 0.5 * (c.a.0 * c.b.1 - c.b.0 * c.a.1))
            .sum()
    }

    /// Holds `face`'s area to each level's polygon by both readers, and to a
    /// run's last round. Returns how many levels' polygons lie the other way
    /// from the loop.
    fn folded_reads(face: &Folded, label: &str) -> usize {
        let ((ku, kvv, control), chords, area) = face.face();
        let net = patch(&ku, &kvv, &control, &[1.0; 6]);
        let (tb_u, tb_v) = trim_box(&chords);
        let read = Chart::of(&net, (tb_u, tb_v), AreaReads::Asked).unwrap();
        let steep = face.slopes.0.max(face.slopes.1);
        let rule = AreaRule {
            chart: &read,
            net: &net,
            trim_box: (tb_u, tb_v),
            sup_g: steep,
            col_g: steep,
            v_reach: 1.0,
            weight: 1,
        };
        let vbreaks: Vec<f64> = net.knots_v().breakpoints().collect();
        let band = Band::linear(Tol::witness()).unwrap();
        let mut against = 0;
        for level in 0..6 {
            let polygon = Polygon::at(
                &Trim::of(&[&chords]),
                IMAGE_INIT_PIECES << level,
                &read,
                (steep, 1.0),
                &vbreaks,
                CrossingCut::Midpoint,
            )
            .unwrap();
            let (lies, winds) = (shoelace(&polygon.cells) > 0.0, !face.back);
            against += usize::from(lies != winds);
            assert!(
                polygon.winding.0.is_none_or(|proved| proved == winds),
                "{label}, level {level}: {:?}",
                polygon.winding
            );
            let (bracket, _) = rule.by_density(&polygon, &mut 0).unwrap();
            encloses(bracket, area, &format!("{label}, level {level}: density"));
            let mut run = Run::enter(
                RoundWindow {
                    first: 0,
                    last: 0,
                    budget: usize::MAX,
                },
                &|_| 1,
            );
            let held = rule.read(&mut run, &polygon, band, false);
            encloses(held.area, area, &format!("{label}, level {level}: read"));
        }
        let mut last = None;
        trimmed_patch_face_rounds::<f64>(
            &net,
            &[&chords],
            band,
            RoundWindow {
                first: 0,
                last: 3,
                budget: usize::MAX,
            },
            None,
            &mut |b, _| {
                encloses(b.area, area, &format!("{label}: a round"));
                last = Some(b.area);
                Ok(false)
            },
        )
        .unwrap_or_else(|refusal| panic!("{label}: {refusal:?}"));
        assert!(last.is_some_and(lever_met), "{label}: {last:?} of {area}");
        against
    }

    /// **A polygon that folds the other way turns no area over.** A bar of
    /// area `0.192` where the chart is steep, whose first level's polygon
    /// lies clockwise: the strip's right side is one straight chord there,
    /// and the region it cuts off outweighs the bar in the chart. Both
    /// readers hold the area at every level, walked either way, and the
    /// face measures.
    ///
    /// Red against taking the sign from the polygon alone, which settles on
    /// the area's negative.
    #[test]
    fn a_folded_polygon_turns_no_area_over() {
        for back in [false, true] {
            let face = Folded {
                slopes: (20.0, 0.02),
                left: 0.02,
                tall: 0.02,
                wide: 1e-3,
                bulge: 0.2,
                late_at: 0.9,
                back,
            };
            let against = folded_reads(&face, &format!("back {back}"));
            assert!(against > 0, "back {back}: no level's polygon folds over");
        }
    }

    /// **The same over random bars, strips, slopes and parameters**, the
    /// arcs bulging either way.
    #[test]
    fn folded_polygons_areas_are_held() {
        let mut rng = test_utils::fuzz::start("trim_folded_polygon");
        let mut against = 0;
        for case in 0..test_utils::fuzz::scaled(40) {
            let face = Folded {
                slopes: (rng.log_uniform(0.02, 20.0), rng.log_uniform(0.02, 20.0)),
                left: rng.range(0.02, 0.45),
                tall: rng.log_uniform(1e-3, 0.1),
                wide: rng.log_uniform(1e-4, 0.05),
                bulge: rng.range(-0.25, 0.25),
                late_at: rng.range(0.7, 0.97),
                back: rng.below(2) == 0,
            };
            let label = format!(
                "case {case}, slopes {:?}, left {}, tall {}, wide {}, bulge {}, late at {}, \
                 back {}, {}",
                face.slopes,
                face.left,
                face.tall,
                face.wide,
                face.bulge,
                face.late_at,
                face.back,
                test_utils::fuzz::replay()
            );
            against += folded_reads(&face, &label);
        }
        assert!(against > 0, "no polygon folds over");
    }

    /// **A loop smaller than its own slack winds no way it can prove.** A
    /// square of area `1e-6`, walked either way: its winding is proved
    /// until the vertex pad, or the closure's gap over its height, reaches
    /// that area.
    #[test]
    fn a_loop_within_its_slack_proves_no_winding() {
        let (lo, hi) = (0.5, 0.501);
        let square = [(lo, lo), (hi, lo), (hi, hi), (lo, hi)];
        let (area, side) = ((hi - lo) * (hi - lo), hi - lo);
        for back in [false, true] {
            let mut corners = square;
            if back {
                corners.reverse();
            }
            let chords: Vec<TrimChord> = (0..4)
                .map(|i| iso(corners[i], corners[(i + 1) % 4]))
                .collect();
            let cells = trim_cells(&chords, IMAGE_INIT_PIECES).unwrap();
            let read = |vertex: f64, gap: f64| Winding::of(&cells, vertex, gap).0;
            let (under, over) = (0.4, 1.1);
            for (vertex, gap, proved) in [
                (0.0, 0.0, true),
                (under * area, under * side, true),
                (over * area, 0.0, false),
                (0.0, over * side, false),
                (0.6 * area, 0.6 * side, false),
            ] {
                assert_eq!(
                    read(vertex, gap),
                    proved.then_some(!back),
                    "back {back}, vertex pad {vertex}, gap {gap}"
                );
            }
        }
    }

    /// **A thin region far along its chart winds as it winds.** Slivers
    /// `1e-10` to `1e-8` on a side near `(0.9, 0.9)`, whose shoelace about
    /// the chart's origin is all rounding.
    #[test]
    fn a_sliver_far_along_its_chart_winds_as_it_winds() {
        let mut rng = test_utils::fuzz::start("trim_far_sliver");
        let mut rounded_over = 0;
        for case in 0..test_utils::fuzz::scaled(200) {
            let (u, v) = (rng.range(0.85, 0.95), rng.range(0.85, 0.95));
            let (w, h) = (rng.log_uniform(1e-10, 1e-8), rng.log_uniform(1e-10, 1e-8));
            let mut corners = vec![(u, v), (u + w, v), (u + w, v + h), (u, v + h)];
            let back = rng.below(2) == 0;
            if back {
                corners.reverse();
            }
            let chords: Vec<TrimChord> = (0..4)
                .map(|i| iso(corners[i], corners[(i + 1) % 4]))
                .collect();
            let cells = trim_cells(&chords, IMAGE_INIT_PIECES).unwrap();
            rounded_over += usize::from((shoelace(&cells) > 0.0) == back);
            assert_eq!(
                Winding::of(&cells, 0.0, 0.0),
                Winding(Some(!back)),
                "case {case}: {corners:?}, {}",
                test_utils::fuzz::replay()
            );
        }
        assert!(rounded_over > 0, "no shoelace rounds over");
    }

    /// **A finer level's refusal is not the face's.** On the (2, 1)
    /// `1 : 40 : 1` face, whose area climbs past level 0, a polygon that
    /// refuses at every count but level 0's leaves the face level 0's
    /// area, settled, whether the climb meets it in the call that read
    /// level 0 or resumes on it. With nothing held the refusal is
    /// the call's.
    #[test]
    fn a_level_whose_polygon_refuses_leaves_the_area_read() {
        let chart = curved_rational((2, 1), (&[], &[]), &|i, _| [1.0, 40.0, 1.0][i]);
        let (ku, kvv, control) = net_of(&chart);
        let net = patch(&ku, &kvv, &control, &chart.weights);
        let chords = vec![
            iso((0.0, 0.3), (1.0, 0.3)),
            iso((1.0, 0.3), (1.0, 0.8)),
            general(&[(1.0, 0.8), (0.5, 0.95), (0.0, 0.85)], 0.0),
            iso((0.0, 0.85), (0.0, 0.3)),
        ];
        let band = Band::linear(Tol::witness()).unwrap();
        let (tb_u, tb_v) = trim_box(&chords);
        let read = Chart::of(&net, (tb_u, tb_v), AreaReads::Asked).unwrap();
        let vbreaks: Vec<f64> = net.knots_v().breakpoints().collect();
        let polygon = |m: usize| {
            Polygon::at(
                &Trim::of(&[&chords]),
                m,
                &read,
                (1.0, 1.0),
                &vbreaks,
                CrossingCut::Midpoint,
            )
        };
        let refusing = |m: usize| {
            if m == IMAGE_INIT_PIECES {
                polygon(m)
            } else {
                Err(PropsError::QuadratureUnsupported { what: "planted" })
            }
        };
        let rule = AreaRule {
            chart: &read,
            net: &net,
            trim_box: (tb_u, tb_v),
            sup_g: 1.0,
            col_g: 1.0,
            v_reach: 1.0,
            weight: 1,
        };
        let climb = |held: Option<HeldFace>,
                     polygon: &dyn Fn(usize) -> Result<Polygon, PropsError>| {
            let window = RoundWindow {
                first: 0,
                last: 0,
                budget: usize::MAX,
            };
            let mut run = Run::enter(window, &|_| 0);
            let entering = Polygon::at(
                &Trim::of(&[&chords]),
                3,
                &read,
                (1.0, 1.0),
                &vbreaks,
                CrossingCut::Midpoint,
            )
            .unwrap();
            climb_area(
                &mut run,
                &rule,
                held,
                (None, 0),
                (&entering, 3),
                polygon,
                band,
            )
        };
        let whole = climb(None, &polygon).unwrap();
        assert!(whole.level > 0, "fixture: the area climbs: {whole:?}");
        let stopped = climb(None, &refusing).unwrap();
        assert!(stopped.level == 0 && stopped.settled, "{stopped:?}");
        let unsettled = HeldFace {
            settled: false,
            ..stopped
        };
        let resumed = climb(Some(unsettled), &refusing).unwrap();
        assert_eq!(
            format!("{resumed:?}"),
            format!("{stopped:?}"),
            "a resumed climb"
        );
        let nothing = |_: usize| Err(PropsError::QuadratureUnsupported { what: "planted" });
        assert!(climb(None, &nothing).is_err(), "nothing held");
    }

    /// **A bound that is no number stays none**, from either side.
    #[test]
    fn the_lesser_bound_keeps_a_nan() {
        assert!(least(f64::NAN, 1.0).is_nan() && least(1.0, f64::NAN).is_nan());
        assert_eq!((least(1.0, 2.0), least(2.0, 1.0)), (1.0, 1.0));
    }

    /// **A level can raise the low end alone.** `[1, 5]` misses the lever
    /// `hi ≤ 3·lo`. With a half-width of 0.4 taken off, a finer reading can
    /// be `[1.8, 5]`, which meets it, so a level is worth taking; taken
    /// off both ends alike it would read `[1.4, 4.6]`, which does not.
    #[test]
    fn a_level_is_worth_taking_where_it_could_raise_the_low_end_alone() {
        let area = Interval::from_bounds(1.0, 5.0);
        assert!(!lever_met(area));
        assert!(!lever_met(Interval::from_bounds(1.4, 4.6)));
        assert!(lever_met(Interval::from_bounds(1.8, 5.0)));
        assert!(lever_in_reach(area, 0.4));
        assert!(!lever_in_reach(area, 0.3));
        assert!(!lever_met(Interval::refused()) && !lever_in_reach(Interval::refused(), 1.0));
    }

    /// **The area is the face's, not the window's.** On the (2, 1)
    /// `1 : 40 : 1` rational face, whose area climbs past round 0's
    /// polygon to settle, a call over the whole schedule and a one-round
    /// window at round 3 read the same area to the bit, and a window
    /// handed the schedule's held area reads it again and spends nothing
    /// on it. A window entering a later round with no held area climbs
    /// the same levels from the face's own start, so its area is the
    /// schedule's too.
    #[test]
    fn the_area_is_the_faces_not_the_windows() {
        let chart = curved_rational((2, 1), (&[], &[]), &|i, _| [1.0, 40.0, 1.0][i]);
        let (ku, kvv, control) = net_of(&chart);
        let net = patch(&ku, &kvv, &control, &chart.weights);
        let chords = vec![
            iso((0.0, 0.3), (1.0, 0.3)),
            iso((1.0, 0.3), (1.0, 0.8)),
            general(&[(1.0, 0.8), (0.5, 0.95), (0.0, 0.85)], 0.0),
            iso((0.0, 0.85), (0.0, 0.3)),
        ];
        let band = Band::linear(Tol::witness()).unwrap();
        let call = |window: RoundWindow, held: Option<HeldFace>| {
            trimmed_patch_face_rounds::<f64>(&net, &[&chords], band, window, held, &mut |_, _| {
                Ok(false)
            })
            .expect("the face is ordinary")
        };
        let bits = |x: Interval| (x.lo().to_bits(), x.hi().to_bits());
        let budget = crate::props::quad::KERNEL_QUESTION_WORK;
        let schedule = call(
            RoundWindow {
                first: 0,
                last: 3,
                budget,
            },
            None,
        );
        let held = schedule.held.expect("the trimmed lane holds its area");
        assert!(
            held.settled && held.level > 0,
            "the schedule's area climbs, and settles: {held:?}"
        );
        let window = RoundWindow::at(3).within(budget);
        let fresh = call(window, None);
        let resumed = call(window, Some(held));
        for (what, run) in [("a fresh window", &fresh), ("a resumed window", &resumed)] {
            assert_eq!(
                bits(run.bounds.area),
                bits(schedule.bounds.area),
                "{what}: {:?} against the schedule's {:?}",
                run.bounds.area,
                schedule.bounds.area
            );
        }
        assert!(
            resumed.spent < fresh.spent,
            "the resumed window reads no area: {} against {}",
            resumed.spent,
            fresh.spent
        );
        assert_eq!(
            resumed.next_cost, fresh.next_cost,
            "a settled area adds nothing to what a resuming caller admits"
        );
    }

    /// `image_pieces` holds its constant-weight invariant itself: an
    /// image whose weights vary refuses as `Rational`, whoever calls it,
    /// and one whose weights are one constant (`2`, `3`, `0.1`) is the
    /// unit image, piece for piece. A weight list or a control polygon
    /// of the wrong length never becomes an image at all.
    #[test]
    fn image_pieces_refuses_a_rational_image_by_name() {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control: Vec<RPt2> = [0.0, 0.5, 1.0].iter().map(|t| (pt(*t), pt(0.0))).collect();
        let img = |weights: Vec<f64>| TrimPiece::new(kv.clone(), control.clone(), weights);
        assert_eq!(
            image_pieces(&img(vec![1.0, 0.5, 1.0]).unwrap(), 4).err(),
            Some(PieceRefusal::Rational)
        );
        assert!(image_pieces(&img(vec![1.0; 3]).unwrap(), 4).is_ok());
        assert!(img(vec![1.0; 2]).is_err(), "a short weight list");
        assert!(
            TrimPiece::new(kv.clone(), control[..2].to_vec(), vec![1.0; 2]).is_err(),
            "a short control polygon"
        );
        let bits = |pieces: &[ImagePiece]| -> Vec<[u64; 4]> {
            pieces
                .iter()
                .flat_map(|b| b.iter())
                .map(|q| [q.0.lo(), q.0.hi(), q.1.lo(), q.1.hi()].map(f64::to_bits))
                .collect()
        };
        let unit = bits(&image_pieces(&img(vec![1.0; 3]).unwrap(), 4).expect("unit"));
        for c in [2.0, 3.0, 0.1] {
            let pieces = image_pieces(&img(vec![c; 3]).unwrap(), 4).expect("a constant weight");
            assert_eq!(bits(&pieces), unit, "weights {c}: the unit image's pieces");
        }
    }

    /// A cut at a knot already repeated is raised to the degree and no
    /// further: a double knot at `1/2` on a degree-3 image takes ONE
    /// inserted copy, so the quarters' four pieces are `degree + 1`
    /// points each.
    #[test]
    fn a_cut_at_a_repeated_knot_is_raised_to_the_degree() {
        let kv =
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        // The Greville abscissae: an identity image, so each piece
        // starts at its cut.
        let greville = [0.0, 1.0 / 6.0, 1.0 / 3.0, 2.0 / 3.0, 5.0 / 6.0, 1.0];
        let img = TrimPiece::new(
            kv,
            greville.iter().map(|t| (pt(*t), pt(0.0))).collect(),
            vec![1.0; 6],
        )
        .unwrap();
        let pieces = image_pieces(&img, 4).unwrap();
        assert_eq!(pieces.len(), 4, "{pieces:?}");
        for (piece, start) in pieces.iter().zip([0.0, 0.25, 0.5, 0.75]) {
            assert_eq!(piece.len(), 4, "{piece:?}");
            let u = piece[0].0;
            assert!(u.lo() <= start && start <= u.hi(), "{u:?} vs {start}");
        }
    }

    /// `[0, 0]` decorated `Trv`: `sqrt([−1, 0])`, a bracket whose ends
    /// are an exact point and which does not certify. A producer that
    /// read its bracket instead of minting through `certified` would
    /// see an ordinary point.
    fn trv_zero() -> Interval {
        let x = Interval::from_bounds(-1.0, 0.0).sqrt();
        assert!(
            !x.is_certified() && x.lo() == 0.0 && x.hi() == 0.0,
            "fixture: {x:?}"
        );
        x
    }

    /// A piece of degree `n` whose control points, each a bracket of
    /// radius `r`, walk the unit circle twice, less half a radian; and
    /// the signed area its arc and chord enclose, `½·∮(u dv − v du)`, off
    /// the closed form `((1 − t) + t·e^{iδ})ⁿ` of the curve they control.
    fn twice_round(n: usize, r: f64) -> (TrimChord, f64) {
        let turn = 4.0 * core::f64::consts::PI - 0.5;
        #[allow(clippy::cast_precision_loss)]
        let step = turn / n as f64;
        #[allow(clippy::cast_precision_loss)]
        let on = |k: usize| (step * k as f64).sin_cos();
        let grown = |x: f64| Interval::from_bounds(x - r, x + r);
        let control: Vec<RPt2> = (0..=n)
            .map(on)
            .map(|(sin, cos)| (grown(cos), grown(sin)))
            .collect();
        let mut knots = vec![0.0; n + 1];
        knots.extend(std::iter::repeat_n(1.0, n + 1));
        let chord = TrimChord {
            a: control[0],
            b: control[n],
            piece: Some(
                TrimPiece::new(
                    KnotVector::clamped(knots, n).unwrap(),
                    control,
                    vec![1.0; n + 1],
                )
                .unwrap(),
            ),
            forward: true,
            env: pt(0.0),
        };
        let at = |t: f64| {
            let (re, im) = (1.0 - t + t * step.cos(), t * step.sin());
            #[allow(clippy::cast_precision_loss)]
            let (rho, phi) = (re.hypot(im).powf(n as f64), im.atan2(re) * n as f64);
            (rho * phi.cos(), rho * phi.sin())
        };
        let samples = 4000;
        let twice: f64 = (0..samples)
            .map(|k| {
                (
                    at(f64::from(k) / f64::from(samples)),
                    at(f64::from(k + 1) / f64::from(samples)),
                )
            })
            .map(|(p, q)| p.0 * q.1 - q.0 * p.1)
            .sum();
        let (p, q) = (at(1.0), at(0.0));
        (chord, 0.5 * (twice + p.0 * q.1 - q.0 * p.1))
    }

    /// **What an arc sweeps against its chord is read off the arc, and not
    /// off its polygon's box**: a parabola `y = 4hx(1 − x)`, its chord
    /// drawn out to `2`, its area `4h/3`, at degrees 2 to 7, whole and over
    /// sixteen spans. Each reads that area to rounding, whichever way it is
    /// walked, where its box reads `2h` at sixteen spans and up to `4h`
    /// whole. Then arcs that turn back over their chord, cross it, wind
    /// twice, or whose end points are brackets off the chord's own: each
    /// holds the area it winds, read point by point off a grid. Red where
    /// the `|yᵢ|` are averaged evenly instead of by their knots' reach, where
    /// `|x′|` is left out, and, on the arc far off its chord, where the steps
    /// to the chord's ends are.
    #[test]
    fn a_lune_is_padded_by_what_its_arc_sweeps() {
        let h = 0.25;
        for p in 2..=7_usize {
            for spans in [1_usize, 16] {
                let knots: Vec<f64> = (0..=spans + 2 * p)
                    .map(|k| k.clamp(p, spans + p) as f64 - p as f64)
                    .map(|k| k / spans as f64)
                    .collect();
                // The parabola's blossom at the `p` knots of each point.
                let points: Vec<RPt2> = (0..spans + p)
                    .map(|i| {
                        let at = &knots[i + 1..=i + p];
                        let (sum, square) = (
                            at.iter().sum::<f64>(),
                            at.iter().map(|k| k * k).sum::<f64>(),
                        );
                        let n = p as f64;
                        let x = sum / n;
                        let xx = (sum * sum - square) / (n * (n - 1.0));
                        (pt(2.0 * x), pt(4.0 * h * (x - xx)))
                    })
                    .collect();
                let mut piece = ImagePiece::on(points, &knots, p);
                let (a, b) = ((0.0, 0.0), (2.0, 0.0));
                let area = 4.0 * h / 3.0;
                for (a, b) in [(a, b), (b, a)] {
                    let swept = piece.lune_swept(a, b);
                    assert!(
                        area <= swept && swept <= area * (1.0 + 1e-9),
                        "degree {p}, {spans} spans: {swept} for {area}"
                    );
                    piece.reverse();
                }
                let boxed = lune_area(&piece, a, b);
                assert!(boxed >= 2.0 * h * (1.0 - 1e-9), "its box: {boxed}");
            }
        }
        // The area an arc and its chord wind, each point as often as it is
        // wound, off the winding of a fine polygon at a grid's cells.
        let wound = |piece: &ImagePiece, a: (f64, f64), b: (f64, f64)| -> f64 {
            let points: Vec<_> = piece.iter().map(|q| vertex(*q)).collect();
            let knots = even_knots(points.len(), piece.degree);
            let (t0, t1) = (knots[0], knots[knots.len() - 1]);
            let mut walk = vec![a];
            walk.extend((0..=600).map(|i| {
                let t = t0 + (t1 - t0) * f64::from(i) / 600.0;
                point_at(&knots, piece.degree, &points, t)
            }));
            walk.push(b);
            let (n, side) = (300, 6.0);
            let cell = side / f64::from(n);
            let mut total = 0.0;
            for i in 0..n {
                for j in 0..n {
                    let q = (
                        -side / 2.0 + cell * (f64::from(i) + 0.501),
                        -side / 2.0 + cell * (f64::from(j) + 0.503),
                    );
                    total += f64::from(winds(&walk, q).abs()) * cell * cell;
                }
            }
            total
        };
        type Arc = (&'static str, usize, Vec<(f64, f64)>);
        let arcs: [Arc; 5] = [
            (
                "turns back",
                3,
                vec![(0.0, 0.0), (2.5, 1.0), (-1.5, 1.0), (1.0, 0.0)],
            ),
            (
                "crosses",
                2,
                vec![(0.0, 0.0), (0.3, 1.0), (0.6, -1.0), (1.0, 0.0)],
            ),
            (
                "winds twice",
                2,
                (0..=16)
                    .map(|k| {
                        let (sin, cos) = (0.75 * f64::from(k)).sin_cos();
                        (cos, sin)
                    })
                    .collect(),
            ),
            (
                "ends off its chord",
                2,
                vec![(-0.4, 0.5), (0.3, 1.0), (0.6, 1.0), (1.5, 0.6)],
            ),
            (
                "far off its chord",
                2,
                vec![(1.5, 1.0), (1.55, 1.0), (1.6, 1.0)],
            ),
        ];
        for (what, p, points) in arcs {
            let piece = clamped_piece(points.iter().map(|q| (pt(q.0), pt(q.1))).collect(), p);
            let (a, b) = if what.ends_with("off its chord") {
                ((0.0, 0.0), (1.0, 0.0))
            } else {
                (points[0], points[points.len() - 1])
            };
            let (swept, area) = (piece.lune_swept(a, b), wound(&piece, a, b));
            assert!(swept >= 0.99 * area, "{what}: {swept} for {area}");
        }
    }

    /// **The lune's pad pays for every turn.** An arc that winds about a
    /// disc twice encloses more signed area against its chord than the
    /// box around it holds, so the box alone is no bound on what the
    /// chord leaves out: at `g ≡ 1` that area is the pad's whole duty.
    /// The piece's pad holds it, at the winding its legs allow.
    ///
    /// The second piece's control points are brackets wider than its
    /// legs, so every leg's advance along the chord has a positive upper
    /// end: some point of each bracket advances, and that certifies
    /// nothing.
    ///
    /// Red against a winding bound of 1, and (the second piece) against a
    /// piece certified one-way where each advance's upper end alone is
    /// positive.
    #[test]
    fn an_arc_that_winds_twice_is_padded_past_its_box() {
        for (what, r) in [("points", 0.0), ("brackets wider than a leg", 0.04)] {
            let (chord, signed) = twice_round(160, r);
            let image = chord.piece.as_ref().unwrap();
            let pieces = image_pieces(image, 1).unwrap();
            assert_eq!(pieces.len(), 1, "{what}");
            let (a, b) = (vertex(chord.a), vertex(chord.b));
            let alone = lune_area(&pieces[0], a, b);
            assert!(
                signed > alone,
                "fixture, {what}: {signed} of signed area in a box of {alone}"
            );
            if r > 0.0 {
                let (cu, cv) = (b.0 - a.0, b.1 - a.1);
                assert!(
                    pieces[0].windows(2).all(|w| {
                        let advance = (w[1].0 - w[0].0) * pt(cu) + (w[1].1 - w[0].1) * pt(cv);
                        advance.lo() < 0.0 && advance.hi() > 0.0
                    }),
                    "fixture, {what}: every leg straddles"
                );
            }
            let cells = trim_cells(&[chord], 1).unwrap();
            assert!(
                cells[0].lune_pad >= signed,
                "{what}: a pad of {} against {signed} of signed area",
                cells[0].lune_pad
            );
        }
    }

    /// **A face that measures records the extent gate once**, on the area
    /// it answers with ([`face_extent`]'s doc). Three accepted faces: one
    /// the share settles, one read again at the whole count, and one that
    /// climbs two levels. Choosing what to read next records nothing, and
    /// neither does a call whose caller accepts no round.
    #[test]
    fn a_face_that_measures_records_the_extent_gate_once() {
        for (what, weight, bottom, level) in [
            ("the share", 2.0, 0.0, 0),
            ("the whole count", 7.0, 0.3, 0),
            ("levels", 40.0, 0.3, 2),
        ] {
            let chart = curved_rational((2, 1), (&[], &[]), &|i, _| [1.0, weight, 1.0][i]);
            let (ku, kvv, control) = net_of(&chart);
            let net = patch(&ku, &kvv, &control, &chart.weights);
            let chords = vec![
                iso((0.0, bottom), (1.0, bottom)),
                iso((1.0, bottom), (1.0, 0.8)),
                general(&[(1.0, 0.8), (0.5, 0.95), (0.0, 0.85)], 0.0),
                iso((0.0, 0.85), (0.0, bottom)),
            ];
            for accepted in [true, false] {
                let (run, recorded) = geom_core::k_stats::detached(|| {
                    trimmed_patch_face_rounds::<f64>(
                        &net,
                        &[&chords],
                        Band::linear(Tol::witness()).unwrap(),
                        RoundWindow {
                            first: 0,
                            last: 0,
                            budget: crate::props::quad::KERNEL_QUESTION_WORK,
                        },
                        None,
                        &mut |_, _| Ok(accepted),
                    )
                    .unwrap()
                });
                let held = run.held.unwrap();
                assert_eq!(held.level, level, "fixture, {what}: {held:?}");
                let asked = recorded
                    .recorded()
                    .verdicts
                    .iter()
                    .filter(|v| {
                        v.predicate == crate::props::quad::run::QuadRead::FaceExtent.erased()
                    })
                    .count();
                assert_eq!(asked, usize::from(accepted), "{what}, accepted {accepted}");
            }
        }
    }

    /// **A Trv bracket does not certify a piece one-way.** A straight
    /// cubic piece's legs all advance along its chord, so its lune winds
    /// once; with one `Trv` coordinate the last leg's advance is not
    /// certified, and the piece takes the most its three legs allow, `2`.
    #[test]
    fn a_trv_piece_is_not_certified_one_way() {
        let piece = |end: Interval| {
            clamped_piece(
                vec![
                    (pt(0.0), pt(0.5)),
                    (pt(1.0 / 3.0), pt(0.5)),
                    (pt(2.0 / 3.0), pt(0.5)),
                    (pt(1.0), end),
                ],
                3,
            )
        };
        assert_eq!(
            piece(pt(0.5)).lune_winding(),
            1.0,
            "CONTROL: a straight piece is certified one-way"
        );
        assert_eq!(
            piece(trv_zero() + pt(0.5)).lune_winding(),
            2.0,
            "a Trv piece certified one-way"
        );
        let chord = ((0.0, 0.5), (1.0, 0.5));
        assert!(
            piece(pt(0.5)).lune_swept(chord.0, chord.1) < 1e-12,
            "CONTROL: a straight piece sweeps nothing"
        );
        assert_eq!(
            piece(trv_zero() + pt(0.5)).lune_swept(chord.0, chord.1),
            f64::INFINITY,
            "a Trv piece's sweep certified"
        );
    }

    /// **A Trv bracket driven through the trimmed lane does not
    /// converge.** One chord endpoint is a `Trv` `[0, 0]`, Q1's loop
    /// otherwise. The trim box over the endpoints is NaI (a hull refuses
    /// an uncertified operand), so it mints no window and the pads it
    /// bounds refuse; the lane answers no converged bound.
    #[test]
    fn a_trv_trim_endpoint_does_not_converge_the_trimmed_lane() {
        let c = 3.0;
        let (ku, kvv, control, w) = flat_chart(c);
        let net = patch(&ku, &kvv, &control, &w);
        let trv = trv_zero();
        let mut first = iso((0.0, 0.0), (1.0, 0.0));
        first.a = (trv, pt(0.0));
        let chords = vec![
            first,
            iso((1.0, 0.0), (1.0, 1.0)),
            general(&[(1.0, 1.0), (0.5, 0.5), (0.0, 0.0)], 1e-3),
        ];
        let got = trimmed(
            &net,
            &chords,
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        );
        assert!(
            !matches!(
                got,
                Ok(LaneRun {
                    end: LaneEnd::Accepted(_),
                    ..
                })
            ),
            "a Trv trim endpoint converged: {got:?}"
        );
    }

    // ---------------------------------------------------------------
    // The rational arm: a chart whose weights are constant along `v`.
    // ---------------------------------------------------------------

    /// The rational quarter cylinder of radius `r` and height `h` about
    /// the z axis: `u` the quarter arc from `x̂` to `ŷ` as one rational
    /// quadratic span (weights `1, √½, 1`), `v` the height, of degree 2
    /// on the knots `(0, 0.4, 1)` with its net on the Greville abscissae,
    /// so `z = h·v` exactly and `v` has an interior knot for chords to
    /// cross.
    ///
    /// The arc's angle is `θ(u) = π/4 + 2·atan((2u − 1)·tan(π/8))` (the
    /// half-angle tangent of a symmetric rational quadratic arc is linear
    /// in its parameter), and on the cylinder `f = r²h·θ′(u)` and
    /// `g = r·h·θ′(u)`.
    fn rational_quarter_cylinder(r: f64, h: f64) -> (KnotVector, KnotVector, Vec<RVec3>, Vec<f64>) {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kvv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0], 2).unwrap();
        let greville = [0.0, 0.2, 0.7, 1.0];
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for (x, y, w) in [
            (1.0, 0.0, 1.0),
            (1.0, 1.0, core::f64::consts::FRAC_1_SQRT_2),
            (0.0, 1.0, 1.0),
        ] {
            for g in greville {
                control.push([pt(r * x), pt(r * y), pt(h * g)]);
                weights.push(w);
            }
        }
        (ku, kvv, control, weights)
    }

    /// `∫₀¹ θ′(u)·ℓ(u) du` in closed form for the quarter cylinder's arc
    /// and the quadratic Bézier graph `ℓ` with ordinates `c`: by parts,
    /// `θ(1)ℓ(1) − θ(0)ℓ(0) − ∫ θ·ℓ′`, with `∫θ = π/4` (the `atan` term
    /// is odd about `u = ½`) and `∫ u·θ = (π/2 + 2I)/4`,
    /// `I = ∫₋₁¹ s·atan(ks) ds = (π/8)(1 + 1/k²) − 1/k`, `k = tan(π/8)`.
    fn quarter_arc_moment(c: [f64; 3]) -> f64 {
        use core::f64::consts::PI;
        let k = (PI / 8.0).tan();
        let i = (PI / 8.0) * (1.0 + 1.0 / (k * k)) - 1.0 / k;
        let u_theta = (PI / 2.0 + 2.0 * i) / 4.0;
        let (alpha, beta) = (2.0 * (c[1] - c[0]), 2.0 * (c[2] - 2.0 * c[1] + c[0]));
        PI / 2.0 * c[2] - (alpha * PI / 4.0 + beta * u_theta)
    }

    /// **A rational wall under a curved `General` trim holds its closed
    /// form**, flux and area, at whatever round the run's ε ends it.
    ///
    /// The region is `{0 ≤ v ≤ ℓ(u)}` under the quadratic Bézier graph
    /// with ordinates `(0.3, 0.8, 0.5)`, which crosses the `v` knot at
    /// 0.4, so the arm's crossing cuts, its lunes and its multi-span
    /// column all run. The truths are `r²h·J` and `r·h·J`,
    /// `J = ∫ θ′ℓ` ([`quarter_arc_moment`]). A run that stops short of
    /// the caller's target is a width that really missed it, and it holds
    /// the truths too.
    #[test]
    fn a_rational_wall_under_a_curved_trim_holds_its_closed_form() {
        let (r, h) = (0.02, 0.05);
        let c = [0.3, 0.8, 0.5];
        let (ku, kvv, control, w) = rational_quarter_cylinder(r, h);
        let net = patch(&ku, &kvv, &control, &w);
        let chords = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, c[2])),
            general(&[(1.0, c[2]), (0.5, c[1]), (0.0, c[0])], 0.0),
            iso((0.0, c[0]), (0.0, 0.0)),
        ];
        let moment = quarter_arc_moment(c);
        let (flux, area) = (r * r * h * moment, r * h * moment);
        let out = trimmed(
            &net,
            &chords,
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        )
        .expect("the rational arm answers the quarter cylinder");
        // The net's `√½` and Greville heights are rounded to `f64`, which
        // moves the surface by about an ulp of its size.
        let slack = 1e-13 * flux;
        for (what, encl, truth) in [
            ("flux", out.bounds.flux, flux),
            ("area", out.bounds.area, area),
        ] {
            assert!(
                encl.lo() - slack <= truth && truth <= encl.hi() + slack,
                "{what} {encl:?} excludes the closed form {truth} ({:?})",
                out.end
            );
        }
        let eps = Tol::witness().get().eps;
        let target = test_target::REPORTING_RESOLUTION_FACTOR * eps;
        match out.end {
            LaneEnd::Accepted(_) => {}
            LaneEnd::Floor | LaneEnd::Wall => {
                let width =
                    super::super::run::mean_boundary_displacement(out.bounds.flux, out.bounds.area)
                        .unwrap();
                assert!(
                    width > target,
                    "a stopped run must carry a width that missed: {width:e} vs {target:e}"
                );
                assert!(
                    eps < 1e-9,
                    "the 2 cm quarter cylinder certifies at ε = {eps:e}, measured"
                );
            }
            LaneEnd::Window => panic!("a whole-schedule run ended at a window: {out:?}"),
        }
    }

    /// A rational biquadratic graph over the unit square: the net
    /// `(i/2, j/2, z_i + y_j)` with `z = (0, 0, 1)`, `y = (0, 0, 0.6)` and
    /// weights `(1, 3, 1)` along `u`, constant along `v`. Every term of
    /// the quotient rule's `f_uu`, `f_u` and `f_v` is a sizeable part of
    /// its read here.
    fn rational_trough() -> reference::Chart {
        let (ku, kv) = (clamped(2, &[]), clamped(2, &[]));
        let mut control = Vec::new();
        let mut weights = Vec::new();
        for (i, (z, w)) in [(0.0, 1.0), (0.0, 3.0), (1.0, 1.0)].into_iter().enumerate() {
            for (j, y) in [0.0, 0.0, 0.6].into_iter().enumerate() {
                #[allow(clippy::cast_precision_loss)]
                control.push([i as f64 / 2.0, j as f64 / 2.0, z + y]);
                weights.push(w);
            }
        }
        reference::Chart {
            ku,
            kv,
            pu: 2,
            pv: 2,
            control,
            weights,
        }
    }

    /// The curved net of `curved_chart` at bidegree `(pu, pv)` over the
    /// interior knots `iu`, `iv`, as a reference chart whose weight at
    /// control point `(i, j)` is `weight(i, j)`.
    pub(super) fn curved_rational(
        (pu, pv): (usize, usize),
        (iu, iv): (&[f64], &[f64]),
        weight: &dyn Fn(usize, usize) -> f64,
    ) -> reference::Chart {
        let (ku, kv) = (clamped(pu, iu), clamped(pv, iv));
        let (nu, nv) = (ku.len() - pu - 1, kv.len() - pv - 1);
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for i in 0..nu {
            for j in 0..nv {
                #[allow(clippy::cast_precision_loss)]
                let (fi, fj) = (i as f64 / (nu - 1) as f64, j as f64 / (nv - 1) as f64);
                let x = fi + 0.07 * (3.0 * fi + fj).sin();
                let y = fj + 0.05 * (2.0 * fi - 5.0 * fj).cos();
                let z = 0.4 + 0.3 * (4.0 * fi + 2.0 * fj).sin() * (fj * 3.0).cos();
                control.push([x, y, z]);
                weights.push(weight(i, j));
            }
        }
        reference::Chart {
            ku,
            kv,
            pu,
            pv,
            control,
            weights,
        }
    }

    /// The lane's net of a reference chart.
    pub(super) fn net_of(chart: &reference::Chart) -> (KnotVector, KnotVector, Vec<RVec3>) {
        (
            KnotVector::clamped(chart.ku.clone(), chart.pu).unwrap(),
            KnotVector::clamped(chart.kv.clone(), chart.pv).unwrap(),
            chart.net(),
        )
    }

    /// **The remainder's column and the slopes are the bits of the reads
    /// they gather**, and the value's two orders of collapse meet: on drawn
    /// polynomial and rational charts, at a piece's box in `u` from wide to
    /// thin, `∫ f`, `∫ f_u` and `∫ f_uu` are what the same nodes read one
    /// integrand at a time through [`flux_at`] and [`grid_vec`], `v` first.
    /// Red where a held read is another grid's or another order's.
    #[test]
    fn a_columns_gathered_reads_are_the_bits_of_each_read_alone() {
        let mut rng = test_utils::fuzz::start("column-reads");
        for round in 0..test_utils::fuzz::scaled(24) {
            let (p, q) = (1 + rng.below(3), 1 + rng.below(3));
            let ws: Vec<f64> = (0..12).map(|_| rng.range(0.4, 2.5)).collect();
            let rational = round % 2 == 1;
            let chart = curved_rational((p, q), (&[0.5], &[0.3, 0.6]), &|i, _| {
                if rational { ws[i] } else { 1.0 }
            });
            let (ku, kv, control) = net_of(&chart);
            let net = patch(&ku, &kv, &control, &chart.weights);
            let whole = Interval::hull(pt(0.0), pt(1.0));
            let read = Chart::of(&net, (whole, whole), AreaReads::Asked).unwrap();
            let poly = match &read {
                Chart::Polynomial(c) => c.integrand(),
                Chart::Rational(q) => q.integrand().homogeneous,
            };
            let nc = exact_inner(q).unwrap();
            let vbreaks: Vec<f64> = kv.breakpoints().collect();
            let mid = rng.range(0.05, 0.45);
            let half = rng.log_uniform(1e-9, 0.04);
            for wide in [0.0, half] {
                let bu = Interval::from_bounds(mid - wide, mid + wide);
                let u = Collapse::AtSpan { mid, t: &bu };
                let column = Column::under(&vbreaks, (vbreaks[1], vbreaks[2]));
                let top = pt(rng.range(0.31, 0.59));
                let (s, su, sv, k) = (poly.s, poly.su, poly.sv, &poly.k);
                let alone =
                    |f: &dyn Fn(Collapse<'_>) -> Interval| column_integral(&nc, &column, top, f);
                let want = [
                    alone(&|v| flux_at(s, su, sv, u, v)),
                    alone(&|v| {
                        let (d, _) = normal_partials(
                            &grid_vec(su, u, v),
                            &grid_vec(sv, u, v),
                            &grid_vec(k.suu, u, v),
                            &grid_vec(k.suv, u, v),
                            &grid_vec(k.svv, u, v),
                        );
                        dot(&s.vec(u, v), &d)
                    }),
                    alone(&|v| {
                        flux_uu_of(
                            [
                                Some(s),
                                su,
                                sv,
                                k.suu,
                                k.suv,
                                k.suuu.as_ref(),
                                k.suuv.as_ref(),
                            ]
                            .map(|g| grid_vec(g, u, v)),
                        )
                    }),
                ];
                let got = poly.column_partials(u, &nc, &column, top);
                let bits = |x: Interval| x.ends().map(|e| (e.lo().to_bits(), e.hi().to_bits()));
                assert_eq!(
                    got.map(bits),
                    want.map(bits),
                    "{}",
                    test_utils::fuzz::replay()
                );
                let v = Collapse::At(rng.range(0.31, 0.59));
                let [h_su, h_sv, suu, suv, svv] =
                    [su, sv, k.suu, k.suv, k.svv].map(|g| grid_vec(g, u, v));
                let (d_u, d_v) = normal_partials(&h_su, &h_sv, &suu, &suv, &svv);
                let (f, (f_u, f_v)) = poly.flux_and_slopes(u, v);
                let h = s.vec(u, v);
                assert_eq!(
                    [f, f_u, f_v].map(bits),
                    [flux_at(s, su, sv, u, v), dot(&h, &d_u), dot(&h, &d_v)].map(bits),
                    "{}",
                    test_utils::fuzz::replay()
                );
                let value = flux_column([Some(s), su, sv], u, &nc, &column, top);
                assert!(
                    value.lo() <= want[0].hi() && want[0].lo() <= value.hi(),
                    "two enclosures of one integral meet"
                );
            }
        }
    }

    /// **A column's nodes read each grid once, and `∫ f`'s share one `u`
    /// collapse**, counted in lines collapsed and no clock, by what two
    /// legs more cost, on a polynomial chart and on a rational one whose
    /// weights are constant along `v`. Red where `∫ f`'s nodes collapse the
    /// span's `u` rows again, and where a node of `∫ f_uu`, or the slopes,
    /// read a grid twice.
    #[test]
    fn a_columns_nodes_read_each_grid_once() {
        let interior = [0.3, 0.55];
        for (what, weights) in [("polynomial", [1.0; 3]), ("rational", [1.0, 3.0, 1.0])] {
            let chart = curved_rational((2, 2), (&[], &interior), &|i, _| weights[i]);
            let (ku, kv, control) = net_of(&chart);
            let net = patch(&ku, &kv, &control, &chart.weights);
            let whole = Interval::hull(pt(0.0), pt(1.0));
            let read = Chart::of(&net, (whole, whole), AreaReads::Asked).unwrap();
            let integrand: Box<dyn PieceIntegrand + '_> = match &read {
                Chart::Polynomial(c) => Box::new(c.integrand()),
                Chart::Rational(q) => {
                    assert!(q.exact_v, "the exact inner rule");
                    Box::new(q.integrand())
                }
            };
            let nc = exact_inner(2).unwrap();
            let inner = InnerRule { nc: &nc, pieces: 1 };
            let vbreaks: Vec<f64> = kv.breakpoints().collect();
            let mid_u = pt(0.4);
            let u = Collapse::AtSpan {
                mid: 0.4,
                t: &mid_u,
            };
            let lines = |leg: usize, second: bool| {
                let column = Column::under(&vbreaks, (vbreaks[leg], vbreaks[leg + 1]));
                let top = pt(vbreaks[leg] + 0.1);
                super::super::net::lines_collapsed_by(|| {
                    let value = if second {
                        integrand.column_uu(&inner, &column, u, top)
                    } else {
                        integrand.column(&inner, &column, u, top).0
                    };
                    assert!(value.is_certified(), "{what}: {value:?}");
                })
            };
            // `∫ f` reads `[S, S_u, S_v]`: a `v` collapse of each a node,
            // and the `u` collapse of each leg's new column of the net.
            // `∫ f_uu` reads `v` first, each of `[S, S_u, S_v, S_uu, S_uv,
            // S_uuv]` once a node: its `u` rows, and one collapse of those
            // (`S_uuu` is zero on a biquadratic).
            let node = 3 * (4 + 3 + 4 + 2 + 3 + 2);
            for (second, legs) in [
                (false, 2 * (nc.len() + 1) * 3 * 3),
                (true, 2 * nc.len() * node),
            ] {
                assert_eq!(
                    lines(2, second) - lines(0, second),
                    legs,
                    "{what}, f_uu {second}: two legs more"
                );
            }
            // The slopes read `S` and its five partials once each at their
            // point: a collapse for each `u` row of the grid's degree, and
            // one of those.
            let v = Collapse::At(0.6);
            let weight = match &read {
                Chart::Polynomial(_) => 0,
                Chart::Rational(q) => super::super::net::lines_collapsed_by(|| {
                    q.integrand().weight(u);
                }),
            };
            let slopes = super::super::net::lines_collapsed_by(|| {
                integrand.slopes(u, v);
            });
            assert_eq!(slopes - weight, 3 * (4 + 3 + 4 + 2 + 3 + 4), "{what}");
        }
    }

    /// **Every read of a creased chart holds it on both sides.** Random
    /// charts of degree 1 to 3 each way, polynomial and rational, with an
    /// interior knot of full multiplicity along `u`, along `v`, or both,
    /// so the tangents jump there. Random windows cross a knot, end on
    /// one, or stand clear, down to `1e-7` wide:
    ///
    /// - the density's range ([`AreaRule::density`]) holds `g` at 8 × 8
    ///   samples of the window and at the floats either side of each knot
    ///   in it;
    /// - on the region over the window under a slanted top, whose sides and
    ///   bottom lie along a knot line where the window ends on one, the
    ///   lane's flux and area, and the density's bracket
    ///   ([`AreaRule::by_density`]), hold the Gauss–Legendre reference.
    ///
    /// Red against reading a density's middle and slopes across a knot.
    #[test]
    fn a_creased_charts_reads_hold_both_sides() {
        let mut rng = test_utils::fuzz::start("trim_creased_chart");
        let (mut crossed, mut ulps) = (0usize, 0usize);
        for case in 0..test_utils::fuzz::scaled(60) {
            let (pu, pv) = (1 + rng.below(3), 1 + rng.below(3));
            let (at_u, at_v) = (rng.range(0.2, 0.8), rng.range(0.2, 0.8));
            let creased = 1 + rng.below(3);
            let interior = |here: bool, at: f64, p: usize| if here { vec![at; p] } else { vec![] };
            let (iu, iv) = (
                interior(creased & 1 != 0, at_u, pu),
                interior(creased & 2 != 0, at_v, pv),
            );
            let rational = rng.below(2) == 0;
            let mut chart = curved_rational((pu, pv), (&iu, &iv), &|_, _| 1.0);
            for c in chart.control.iter_mut().flatten() {
                *c += rng.range(-0.06, 0.06);
            }
            if rational {
                for w in &mut chart.weights {
                    *w = rng.log_uniform(0.4, 2.5);
                }
            }
            let mut window = |knots: &[f64]| {
                let wide = rng.log_uniform(1e-7, 0.2);
                let knot = knots.first().copied().unwrap_or(0.5);
                match rng.below(4) {
                    0 => (knot, knot + wide),
                    1 => (knot - wide, knot),
                    2 => {
                        let part = rng.range(0.1, 0.9);
                        (knot - part * wide, knot + (1.0 - part) * wide)
                    }
                    _ => {
                        let lo = rng.range(0.0, 1.0 - wide);
                        (lo, lo + wide)
                    }
                }
            };
            let (u, v) = (window(&iu), window(&iv));
            let label = format!(
                "case {case}, ({pu}, {pv}), rational {rational}, creases {iu:?} {iv:?}, \
                 {u:?} × {v:?}, {}",
                test_utils::fuzz::replay()
            );
            let samples = |(lo, hi): (f64, f64), knots: &[f64]| {
                let mut at: Vec<f64> = (0..8)
                    .map(|k| lo + (hi - lo) * (f64::from(k) + 0.5) / 8.0)
                    .collect();
                for k in knots {
                    at.extend(
                        [k.next_down(), *k]
                            .into_iter()
                            .filter(|t| lo <= *t && *t < hi),
                    );
                }
                at
            };
            crossed += usize::from(iu.iter().any(|k| u.0 < *k && *k < u.1));
            crossed += usize::from(iv.iter().any(|k| v.0 < *k && *k < v.1));

            let (ku, kvv, control) = net_of(&chart);
            let net = patch(&ku, &kvv, &control, &chart.weights);
            let top = (v.1, v.1 - 0.4 * (v.1 - v.0));
            let mid_top = 0.5 * (top.0 + top.1);
            let chords = vec![
                iso((u.0, v.0), (u.1, v.0)),
                iso((u.1, v.0), (u.1, top.1)),
                general(
                    &[(u.1, top.1), (0.5 * (u.0 + u.1), mid_top), (u.0, top.0)],
                    0.0,
                ),
                iso((u.0, top.0), (u.0, v.0)),
            ];
            let (tb_u, tb_v) = trim_box(&chords);
            let read = Chart::of(&net, (tb_u, tb_v), AreaReads::Asked).unwrap();
            let rule = AreaRule {
                chart: &read,
                net: &net,
                trim_box: (tb_u, tb_v),
                sup_g: 1e3,
                col_g: 1e3,
                v_reach: 1.0,
                weight: 1,
            };
            let over = |w: (f64, f64)| ParamRange::new(w.0, w.1).unwrap();
            let (g, _) = rule.density(over(u), over(v));
            for &x in &samples(u, &iu) {
                for &y in &samples(v, &iv) {
                    let truth = chart.fg(x, y).1;
                    assert!(
                        g.lo() - 1e-9 <= truth && truth <= g.hi() + 1e-9,
                        "{label}: g({x}, {y}) = {truth} outside {g:?}"
                    );
                }
            }

            // The last floats before a crease the window comes up to lie on
            // its left, however their middle rounds.
            let before = |knots: &[f64], (lo, hi): (f64, f64)| {
                let k = knots.first().filter(|k| lo < **k && **k <= hi)?;
                Some((k.next_down(), *k))
            };
            let mut last = Vec::new();
            last.extend(before(&iu, u).map(|ulp| (ulp, v)));
            last.extend(before(&iv, v).map(|ulp| (u, ulp)));
            ulps += last.len();
            for (wu, wv) in last {
                let (g, _) = rule.density(over(wu), over(wv));
                let truth = chart.fg(wu.0, wv.0).1;
                assert!(
                    g.lo() - 1e-9 <= truth && truth <= g.hi() + 1e-9,
                    "{label}: g({}, {}) = {truth} outside {g:?}",
                    wu.0,
                    wv.0
                );
            }

            let line = |x: f64| top.0 + (top.1 - top.0) * (x - u.0) / (u.1 - u.0);
            let floor = |_: f64| v.0;
            let coarse = reference::region(&chart, u, &floor, &line, 8);
            let (flux, area) = reference::region(&chart, u, &floor, &line, 16);
            let slack = 1e-15 + 4.0 * (flux - coarse.0).abs().max((area - coarse.1).abs());
            let holds = |x: Interval, truth: f64| {
                let slack = slack + 1e-9 * truth.abs();
                x.lo() - slack <= truth && truth <= x.hi() + slack
            };
            let vbreaks: Vec<f64> = net.knots_v().breakpoints().collect();
            let polygon = Polygon::at(
                &Trim::of(&[&chords]),
                IMAGE_INIT_PIECES,
                &read,
                (10.0, 10.0),
                &vbreaks,
                CrossingCut::Midpoint,
            )
            .unwrap();
            let bracket = rule
                .by_density(&polygon, &mut 0)
                .map(|(bracket, _)| bracket);
            assert!(
                bracket.is_some_and(|b| holds(b, area)),
                "{label}: the density's bracket {bracket:?} misses {area:e}"
            );
            let mut rounds = Vec::new();
            let run = trimmed_patch_face_rounds::<f64>(
                &net,
                &[&chords],
                Band::linear(Tol::witness()).unwrap(),
                RoundWindow {
                    first: 0,
                    last: 1,
                    budget: usize::MAX,
                },
                None,
                &mut |b, _| {
                    rounds.push(*b);
                    Ok(false)
                },
            );
            assert!(run.is_ok() && !rounds.is_empty(), "{label}: {run:?}");
            for b in rounds {
                assert!(holds(b.flux, flux), "{label}: flux {flux:e}, {b:?}");
                assert!(holds(b.area, area), "{label}: area {area:e}, {b:?}");
            }
        }
        assert!(crossed >= 5, "{crossed} windows cross a crease");
        assert!(ulps >= 5, "{ulps} windows come up to a crease");
    }

    /// **The rational chart's box reads enclose the chart.** Over every
    /// pair of eight ranges (whole, an end's hairline, across and on a
    /// knot, a point), the quotient's point, tangents, normal and flux
    /// integrand (`Chart::point`, `tangents`, `normal`, `flux`) hold the
    /// reference chart's values at a 7×7 grid of samples in the box, on a
    /// (2, 3) chart with weights from 0.05 to 25 along `u`, and on the same
    /// chart with weights varying along `v` too. Measured (PR 7881's
    /// review): dropping `S·w_u` from `S_u` reds the row.
    #[test]
    fn the_quotients_box_reads_enclose_the_chart() {
        let along_u = [1.0, 25.0, 0.05, 8.0, 1.0];
        let along_v = [2.0, 0.1, 6.0, 1.0, 0.3, 1.5];
        let charts = [
            curved_rational((2, 3), (&[0.3, 0.7], &[0.2, 0.5]), &|i, _| along_u[i]),
            curved_rational((2, 3), (&[0.3, 0.7], &[0.2, 0.5]), &|i, j| {
                along_u[i] * along_v[j]
            }),
        ];
        let mut escapes = Vec::new();
        for chart in &charts {
            let (ku, kvv, control) = net_of(chart);
            let net = patch(&ku, &kvv, &control, &chart.weights);
            let whole = Interval::from_bounds(0.0, 1.0);
            let lane = Chart::of(&net, (whole, whole), AreaReads::Asked).unwrap();
            let below_one = 1.0f64.next_down();
            let ranges = [
                (0.0, 1.0),
                (0.0, 1e-9),
                (below_one, 1.0),
                (0.25, 0.35),
                (0.3, 0.3),
                (0.29, 0.71),
                (0.7, 1.0),
                (0.5, 0.5),
            ];
            for &(u0, u1) in &ranges {
                for &(v0, v1) in &ranges {
                    let (cu, cv) = (
                        Collapse::Over(ParamRange::new(u0, u1).unwrap()),
                        Collapse::Over(ParamRange::new(v0, v1).unwrap()),
                    );
                    let (p, (tu, tv), n, f) = (
                        lane.point(cu, cv),
                        lane.tangents(cu, cv),
                        lane.normal(cu, cv),
                        lane.flux(cu, cv),
                    );
                    for a in 0..=6 {
                        for b in 0..=6 {
                            // The reference's basis is half-open: it reads the
                            // domain's end an ulp inside.
                            #[allow(clippy::cast_precision_loss)]
                            let (u, v) = (
                                (u0 + (u1 - u0) * f64::from(a) / 6.0).min(below_one),
                                (v0 + (v1 - v0) * f64::from(b) / 6.0).min(below_one),
                            );
                            let [s, su, sv] = chart.jet(u, v);
                            let nn = [
                                su[1] * sv[2] - su[2] * sv[1],
                                su[2] * sv[0] - su[0] * sv[2],
                                su[0] * sv[1] - su[1] * sv[0],
                            ];
                            let ff = s[0] * nn[0] + s[1] * nn[1] + s[2] * nn[2];
                            let holds = |i: Interval, x: f64| {
                                let slack = 1e-9 * (1.0 + x.abs());
                                i.lo() - slack <= x && x <= i.hi() + slack
                            };
                            for k in 0..3 {
                                for (what, encl, x) in [
                                    ("S", p[k], s[k]),
                                    ("S_u", tu[k], su[k]),
                                    ("S_v", tv[k], sv[k]),
                                    ("S_u×S_v", n[k], nn[k]),
                                ] {
                                    if !holds(encl, x) {
                                        escapes.push(format!(
                                            "{what}[{k}] at ({u}, {v}): {x} ∉ {encl:?}"
                                        ));
                                    }
                                }
                            }
                            if !holds(f, ff) {
                                escapes.push(format!("f at ({u}, {v}): {ff} ∉ {f:?}"));
                            }
                        }
                    }
                }
            }
        }
        assert!(
            escapes.is_empty(),
            "{} escapes, the first: {:?}",
            escapes.len(),
            &escapes[..escapes.len().min(5)]
        );
    }

    /// **A chord along a `v` knot is read as one on it.** The band under the
    /// knot `½` and the band over it, on polynomial charts inside the exact
    /// rule's window and past it, and on rational ones whose weights are
    /// constant along `v` and are not, with the edge on the knot, and with
    /// its ends a float to either side. The first is read by the exact rule
    /// and the next two along the edge ([`OuterRule::along`]), and they end at
    /// their floor in one round; the last is read by its rounds. Each round's flux holds the reference and is at most
    /// twice as wide as with the edge on the knot.
    ///
    /// *Breaks if* a piece whose `ℓ` lies in no one span is bounded to first
    /// order over its whole column, or a located piece's band is read an ulp
    /// past its span.
    #[test]
    fn a_chord_along_a_knot_reads_as_one_on_it() {
        let knots: (&[f64], &[f64]) = (&[0.4], &[0.5]);
        let charts = [
            ("(2,2)", curved_rational((2, 2), knots, &|_, _| 1.0)),
            ("(3,3)", curved_rational((3, 3), knots, &|_, _| 1.0)),
            (
                "(2,2) along u",
                curved_rational((2, 2), knots, &|i, _| [1.0, 0.7, 1.0, 1.2][i]),
            ),
            (
                "(2,2) both ways",
                curved_rational((2, 2), knots, &|i, j| {
                    1.0 + 0.1 * f64::from(u32::try_from((i + 2 * j) % 4).unwrap())
                }),
            ),
        ];
        let k = 0.5f64;
        let (under, over) = (k.next_down(), k.next_up());
        for (name, chart) in &charts {
            // A face of straight edges read along themselves has nothing that
            // a later round removes, and stops at its floor in the first.
            let rounds = if *name == "(2,2) both ways" { 2 } else { 1 };
            let (ku, kvv, control) = net_of(chart);
            let net = patch(&ku, &kvv, &control, &chart.weights);
            for (side, v) in [("under", 0.0), ("over", 1.0)] {
                let read = |(a, b): (f64, f64)| {
                    let mut verts = [(0.1, v), (0.9, v), (0.9, b), (0.1, a)];
                    if v > k {
                        verts.reverse();
                    }
                    let chords: Vec<TrimChord> =
                        (0..4).map(|i| iso(verts[i], verts[(i + 1) % 4])).collect();
                    let mut rounds = Vec::new();
                    trimmed_patch_face_rounds::<f64>(
                        &net,
                        &[&chords],
                        Band::linear(Tol::witness()).unwrap(),
                        RoundWindow {
                            first: 0,
                            last: 1,
                            budget: crate::props::quad::KERNEL_QUESTION_WORK,
                        },
                        None,
                        &mut |b, _| {
                            rounds.push(b.flux);
                            Ok(false)
                        },
                    )
                    .unwrap();
                    rounds
                };
                let (truth, _) =
                    reference::region(chart, (0.1, 0.9), &|_| v.min(k), &|_| v.max(k), 16);
                let on = read((k, k));
                assert_eq!(on.len(), rounds, "{name}, {side}");
                for ends in [(under, over), (under, k)] {
                    for (r, (flux, on)) in read(ends).iter().zip(&on).enumerate() {
                        let label = format!("{name}, {side}, {ends:?}, round {r}");
                        let slack = Interval::from_bounds(-1e-13, 1e-13);
                        encloses(*flux + slack, truth, &label);
                        assert!(
                            flux.width() <= 2.0 * on.width() + 1e-13,
                            "{label}: {flux:?} against {on:?}"
                        );
                    }
                }
            }
        }
    }

    /// **A rectangle that ends on a knot, or a float beside it, reads as one
    /// on it.** The untrimmed lanes beside
    /// [`a_chord_along_a_knot_reads_as_one_on_it`]: the exact rule, the
    /// composite one past its window, and the rational lane's two arms, on
    /// the band to either side of a knot in `v` and in `u`. The first round's
    /// flux and area hold the reference, and are at most twice as wide as with
    /// the end on the knot.
    ///
    /// *Breaks if* the cell a float wide that an end past the knot leaves is
    /// refused, or charged more than its own size.
    #[test]
    fn a_rectangle_ending_beside_a_knot_reads_as_one_on_it() {
        let knots: (&[f64], &[f64]) = (&[0.4], &[0.5]);
        let charts = [
            ("(2,2)", curved_rational((2, 2), knots, &|_, _| 1.0)),
            ("(5,5)", curved_rational((5, 5), knots, &|_, _| 1.0)),
            (
                "(2,2) along u",
                curved_rational((2, 2), knots, &|i, _| [1.0, 0.7, 1.0, 1.2][i]),
            ),
            (
                "(2,2) both ways",
                curved_rational((2, 2), knots, &|i, j| {
                    1.0 + 0.1 * f64::from(u32::try_from((i + 2 * j) % 4).unwrap())
                }),
            ),
        ];
        for (name, chart) in &charts {
            let (ku, kvv, control) = net_of(chart);
            let net = patch(&ku, &kvv, &control, &chart.weights);
            for (along_v, k) in [(true, 0.5f64), (false, 0.4)] {
                for far in [0.0, 1.0] {
                    let read = |end: f64| {
                        let (lo, hi) = (end.min(far), end.max(far));
                        let rect = if along_v {
                            (0.1, 0.9, lo, hi)
                        } else {
                            (lo, hi, 0.1, 0.9)
                        };
                        nurbs_patch_face_rounds::<f64>(
                            &net,
                            rect,
                            4.0,
                            0.0,
                            Band::linear(Tol::witness()).unwrap(),
                            RoundWindow::at(0),
                            &mut |_, _| Ok(false),
                        )
                        .map(|run| [run.bounds.flux, run.bounds.area])
                        .unwrap_or_else(|e| panic!("{name}, {end} to {far}: {e:?}"))
                    };
                    let (lo, hi) = (k.min(far), k.max(far));
                    let (flux, area) = if along_v {
                        reference::region(chart, (0.1, 0.9), &|_| lo, &|_| hi, 4)
                    } else {
                        reference::region(chart, (lo, hi), &|_| 0.1, &|_| 0.9, 4)
                    };
                    let on = read(k);
                    let beside = [k.next_down(), k.next_up()].map(|end| (end, read(end)));
                    for (end, off) in beside.into_iter().chain([(k, on)]) {
                        for (i, (what, truth)) in
                            [("flux", flux), ("area", area)].into_iter().enumerate()
                        {
                            let label = format!("{name}, {end} to {far}, {what}");
                            let slack = Interval::from_bounds(-1e-12, 1e-12);
                            encloses(off[i] + slack, truth, &label);
                            assert!(
                                off[i].width() <= 2.0 * on[i].width() + 1e-13,
                                "{label}: {:?} against {:?}",
                                off[i],
                                on[i]
                            );
                        }
                    }
                }
            }
        }
    }

    /// **The rational arm holds an independent reference across charts and
    /// regions** (PR 7881's two reviews, joined). Rounds 0–4 of five
    /// rational charts — (2, 3) with weights `1, 6, 0.2, 4, 1`, (1, 1) at
    /// ratio 10, (2, 1) the quarter arc's, and (2, 2) at `1 : 40 : 1` and
    /// `1 : 10⁻⁶ : 1` — under four regions: a top chord steep across a
    /// `u` knot, a hairline 2e-6 wide on that knot, a descending top, and
    /// a band whose top reaches the chart's `v = 1`. Each round's flux and
    /// area hold the module's Gauss–Legendre reference ([`reference::region`],
    /// read at two subdivisions, their drift added to the slack). No run
    /// refuses: the near-the-top runs of the `1 : 6 : 0.2 : 4 : 1` and
    /// `1 : 10⁻⁶ : 1` charts were refused while a trim piece had to be
    /// shown monotone over its chord. Every run reads all five rounds. The
    /// same regions with their slanted sides as images are read along the
    /// sides, to the same reference, and most of them in one round.
    #[test]
    fn the_rational_arm_holds_the_reference_across_charts_and_regions() {
        let charts: [(&str, reference::Chart); 5] = [
            (
                "(2,3) 1:6:0.2:4:1",
                curved_rational((2, 3), (&[0.3, 0.6], &[0.25, 0.5, 0.8]), &|i, _| {
                    [1.0, 6.0, 0.2, 4.0, 1.0][i]
                }),
            ),
            (
                "(1,1) 1:10:1",
                curved_rational((1, 1), (&[0.3], &[0.5]), &|i, _| [1.0, 10.0, 1.0][i]),
            ),
            (
                "(2,1) quarter arc",
                curved_rational((2, 1), (&[], &[0.4]), &|i, _| {
                    [1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0][i]
                }),
            ),
            (
                "(2,2) 1:40:1",
                curved_rational((2, 2), (&[], &[0.4]), &|i, _| [1.0, 40.0, 1.0][i]),
            ),
            (
                "(2,2) 1:1e-6:1",
                curved_rational((2, 2), (&[], &[0.4]), &|i, _| [1.0, 1e-6, 1.0][i]),
            ),
        ];
        // `(u range, bottom (v at ua, v at ub), top (v at ua, v at ub))`.
        type Quad = ((f64, f64), (f64, f64), (f64, f64));
        let regions: [(&str, Quad); 4] = [
            (
                "steep over the knot",
                ((0.29, 0.31), (0.0, 0.0), (0.02, 1.0)),
            ),
            (
                "hairline on the knot",
                ((0.3 - 1e-6, 0.3 + 1e-6), (0.0, 0.0), (0.6, 0.9)),
            ),
            ("descending", ((0.0, 1.0), (0.0, 0.0), (0.95, 0.1))),
            ("near the top", ((0.0, 1.0), (0.5, 0.5), (0.97, 1.0))),
        ];
        let mut escapes = Vec::new();
        let mut refused = Vec::new();
        let mut short = Vec::new();
        let mut once = 0;
        for (cn, chart) in &charts {
            let (ku, kvv, control) = net_of(chart);
            let net = patch(&ku, &kvv, &control, &chart.weights);
            // The slanted sides as straight chords, which take the rounds'
            // pieces, and as images, which are read along their arcs.
            for (rn, (u, lo, hi), image) in regions
                .iter()
                .flat_map(|(rn, at)| [(rn, at, false), (rn, at, true)])
            {
                let lin = |e: (f64, f64)| move |x: f64| e.0 + (e.1 - e.0) * (x - u.0) / (u.1 - u.0);
                let (f8, g8) = reference::region(chart, *u, &lin(*lo), &lin(*hi), 8);
                let (tf, tg) = reference::region(chart, *u, &lin(*lo), &lin(*hi), 16);
                let drift = (tf - f8).abs().max((tg - g8).abs());
                let verts = [(u.0, lo.0), (u.1, lo.1), (u.1, hi.1), (u.0, hi.0)];
                let chords: Vec<TrimChord> = (0..4)
                    .map(|k| {
                        let (a, b) = (verts[k], verts[(k + 1) % 4]);
                        if !image || a.0 == b.0 || a.1 == b.1 {
                            iso(a, b)
                        } else {
                            general(&[a, b], 0.0)
                        }
                    })
                    .collect();
                let mut rounds = Vec::new();
                let run = trimmed_patch_face_rounds::<f64>(
                    &net,
                    &[&chords],
                    Band::linear(Tol::witness()).unwrap(),
                    RoundWindow {
                        first: 0,
                        last: 4,
                        budget: crate::props::quad::KERNEL_QUESTION_WORK,
                    },
                    None,
                    &mut |b, _| {
                        rounds.push((b.flux, b.area));
                        Ok(false)
                    },
                );
                let label = format!("{cn} / {rn}{}", if image { ", an image" } else { "" });
                let end = match run {
                    Ok(run) => Some(run.end),
                    Err(PropsError::QuadratureUnsupported { what }) => {
                        refused.push((label.clone(), what));
                        None
                    }
                    Err(e) => panic!("{label}: an untyped end {e:?}"),
                };
                if !image && rounds.len() != 5 {
                    short.push((label.clone(), rounds.len(), end));
                }
                if image && end == Some(LaneEnd::Floor) && rounds.len() == 1 {
                    once += 1;
                }
                for (r, (fl, ar)) in rounds.iter().enumerate() {
                    let (sf, sg) = (
                        1e-12 * tf.abs() + 4.0 * drift,
                        1e-12 * tg.abs() + 4.0 * drift,
                    );
                    if !(fl.lo() - sf <= tf && tf <= fl.hi() + sf) {
                        escapes.push(format!("{label} r{r}: flux {tf} ∉ {fl:?}"));
                    }
                    if !(ar.lo() - sg <= tg && tg <= ar.hi() + sg) {
                        escapes.push(format!("{label} r{r}: area {tg} ∉ {ar:?}"));
                    }
                }
            }
        }
        assert!(escapes.is_empty(), "{escapes:#?}");
        assert!(refused.is_empty(), "the runs that refuse: {refused:?}");
        assert!(
            short.is_empty(),
            "a straight slanted side takes rounds 0–4: {short:?}"
        );
        assert!(once >= 16, "{once} of 20 images are read in one round");
    }

    /// **The rational arm's flux narrows at third order.** On
    /// [`rational_trough`]'s sloped region (straight chords: no lune, so
    /// the width is the remainder's), each of rounds 1–4 narrows the last
    /// by more than six: the remainder `h³/24·φ''` has an enclosure whose
    /// own width is `O(h⁴)` a piece because `φ''` is read at the piece's
    /// brackets, eight a round in the limit. A `φ''` read over the whole
    /// span, or `w` read over the whole domain, narrows by four, which is
    /// what this row is for. Measured: reading `w` and `w_u` over the
    /// whole domain leaves the width at 2.38, 1.39, 1.23, 1.20, 1.19 and
    /// reds this row, where
    /// [`the_rational_arms_remainder_holds_the_reference_at_every_round`]
    /// stays green. Q14 states the same of the polynomial arm.
    #[test]
    fn the_rational_arms_flux_narrows_at_third_order() {
        let chart = rational_trough();
        let (ku, kvv, control) = net_of(&chart);
        let net = patch(&ku, &kvv, &control, &chart.weights);
        let poly = [(0.0, 0.0), (1.0, 0.0), (1.0, 0.9), (0.0, 0.1)];
        let chords: Vec<TrimChord> = (0..4).map(|k| iso(poly[k], poly[(k + 1) % 4])).collect();
        let mut widths = Vec::new();
        trimmed_patch_face_rounds::<f64>(
            &net,
            &[&chords],
            Band::linear(Tol::witness()).unwrap(),
            RoundWindow {
                first: 0,
                last: 4,
                budget: crate::props::quad::KERNEL_QUESTION_WORK,
            },
            None,
            &mut |b, _| {
                widths.push(b.flux.width());
                Ok(false)
            },
        )
        .expect("the rational arm answers the trough");
        assert_eq!(widths.len(), 5, "rounds 0–4 ran");
        for r in 1..5 {
            let ratio = widths[r - 1] / widths[r];
            assert!(
                ratio > 6.0,
                "round {r} narrows round {}'s width by {ratio:.2}, not third order: {widths:?}",
                r - 1
            );
        }
    }

    /// **The rational arm's remainder holds the reference at every
    /// round, and every term of its quotient rule is load-bearing.**
    /// Rounds 0–4 of three regions on [`rational_trough`] — closed by a
    /// nearly level, a sloped (`ℓ′ = 0.8`) and a steep (`ℓ′ = 3`) straight
    /// chord, which no reading along itself takes — against the independent Gauss–Legendre reference on the
    /// rational chart. The midpoint sum alone misses by `Σ h³/24·φ''`,
    /// and the remainder carries it. Measured, each of these reds the
    /// row: halving the rule's `h³/24` or dropping it; halving or
    /// dropping the quotient's `∫ f_uu`; dropping any one of its four
    /// terms (`N_uu·w²`'s partners `6N_u·w_u·w`, `3N·w_uu·w`,
    /// `12N·w_u²`); dropping `f_u`'s `3N·w_u`; dropping or halving `f_v`
    /// (the steep chord's, as `ℓ′²·f_v`).
    #[test]
    fn the_rational_arms_remainder_holds_the_reference_at_every_round() {
        let chart = rational_trough();
        let ku = KnotVector::clamped(chart.ku.clone(), chart.pu).unwrap();
        let kvv = KnotVector::clamped(chart.kv.clone(), chart.pv).unwrap();
        let net = chart.net();
        let regions: [(&str, Vec<(f64, f64)>); 3] = [
            (
                "level but for 1e-6",
                vec![(0.0, 0.0), (1.0, 0.0), (1.0, 0.5), (0.0, 0.5 + 1e-6)],
            ),
            (
                "sloped",
                vec![(0.0, 0.0), (1.0, 0.0), (1.0, 0.9), (0.0, 0.1)],
            ),
            (
                "steep",
                vec![(0.3, 0.0), (0.6, 0.0), (0.6, 1.0), (0.3, 0.1)],
            ),
        ];
        for (name, poly) in &regions {
            let truth = reference::flux(&chart, poly);
            let n = poly.len();
            let chords: Vec<TrimChord> = (0..n).map(|k| iso(poly[k], poly[(k + 1) % n])).collect();
            let mut rounds = Vec::new();
            trimmed_patch_face_rounds::<f64>(
                &patch(&ku, &kvv, &net, &chart.weights),
                &[&chords],
                Band::linear(Tol::witness()).unwrap(),
                RoundWindow {
                    first: 0,
                    last: 4,
                    budget: crate::props::quad::KERNEL_QUESTION_WORK,
                },
                None,
                &mut |b, _| {
                    rounds.push(b.flux);
                    Ok(false)
                },
            )
            .unwrap_or_else(|e| panic!("{name}: the rational arm answers: {e:?}"));
            assert_eq!(rounds.len(), 5, "{name}: rounds 0–4 ran");
            for (r, flux) in rounds.iter().enumerate() {
                encloses(
                    *flux,
                    truth,
                    &format!("{name}: round {r} against the reference"),
                );
            }
        }
    }

    /// **A hairline range at the domain's end reads its span.** The
    /// teapot's spout union held a chord `0.9999999999999996 → 1` on a
    /// rational wall; its column bound read `[1 − ulp, 1]`, whose rounded
    /// midpoint is `1`, which names no span, and a band an ulp past the
    /// chart's `v = 1`; either alone refused the face's flux.
    #[test]
    fn a_hairline_range_at_the_domains_end_reads_its_span() {
        let lo = 1.0f64.next_down();
        let range = ParamRange::new(lo, 1.0).unwrap();
        let reads = span_reads(&[0.0, 0.5, 1.0], Collapse::Over(range));
        let [SpanRead::Span { mid, t }] = reads.as_slice() else {
            panic!("one span read")
        };
        assert!(
            *mid >= lo && *mid < 1.0,
            "the locator {mid} names the last span"
        );
        assert!(
            t.lo() == lo && t.hi() == 1.0,
            "the read is the whole range: {t:?}"
        );
        // The same chord's column, read an ulp past the domain's end,
        // read `[−∞, ∞]` at the span before the range was clamped.
        let past = ParamRange::new(0.75, 1.0f64.next_up()).unwrap();
        let reads = span_reads(&[0.0, 0.5, 1.0], Collapse::Over(past));
        let [SpanRead::Span { t, .. }] = reads.as_slice() else {
            panic!("one span read")
        };
        assert!(
            t.lo() == 0.75 && t.hi() == 1.0,
            "the read stops at the domain: {t:?}"
        );
    }

    // ---------------------------------------------------------------
    // A rational chart whose weights vary along `v`: the transposed arm
    // and the composite inner arm.
    // ---------------------------------------------------------------

    /// `net`'s control points and weights with `u` and `v` exchanged:
    /// point `(i, j)` of the result is `(j, i)` of `net`, over `nu × nv`.
    fn transpose_net<T: Copy>(net: &[T], nu: usize, nv: usize) -> Vec<T> {
        (0..nv)
            .flat_map(|j| (0..nu).map(move |i| (i, j)))
            .map(|(i, j)| net[i * nv + j])
            .collect()
    }

    /// **A wall whose weights lie along `v` is read transposed.** The
    /// quarter cylinder of [`a_rational_wall_under_a_curved_trim_holds_its_closed_form`]
    /// with its arc laid along `v` and its height along `u`, under the
    /// same curved `General` trim transposed: its flux and area hold the
    /// same closed forms, and they are the untransposed wall's to the bit,
    /// the lane reading the transposed chart's exact arm.
    #[test]
    fn a_wall_whose_weights_lie_along_v_is_read_transposed() {
        let (r, h) = (0.02, 0.05);
        let c = [0.3, 0.8, 0.5];
        let (ku, kvv, control, w) = rational_quarter_cylinder(r, h);
        let (nu, nv) = (ku.control_count(), kvv.control_count());
        let chords = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, c[2])),
            general(&[(1.0, c[2]), (0.5, c[1]), (0.0, c[0])], 0.0),
            iso((0.0, c[0]), (0.0, 0.0)),
        ];
        let window = RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK);
        let wall = trimmed(&patch(&ku, &kvv, &control, &w), &chords, window)
            .expect("the wall with its weights along u");
        let (control_t, w_t) = (transpose_net(&control, nu, nv), transpose_net(&w, nu, nv));
        let net_t = patch(&kvv, &ku, &control_t, &w_t);
        assert!(
            !net_t.weights_constant_along_v() && net_t.weights_constant_along_u(),
            "the fixture's weights lie along v"
        );
        // The transposed trim written out, not derived: the same loop with
        // each point's coordinates swapped by hand.
        let chords_t = vec![
            iso((0.0, 0.0), (0.0, 1.0)),
            iso((0.0, 1.0), (c[2], 1.0)),
            general(&[(c[2], 1.0), (c[1], 0.5), (c[0], 0.0)], 0.0),
            iso((c[0], 0.0), (0.0, 0.0)),
        ];
        let bits = |p: RPt2| [p.0.lo(), p.0.hi(), p.1.lo(), p.1.hi()].map(f64::to_bits);
        for (k, (by_hand, derived)) in chords_t
            .iter()
            .zip(chords.iter().map(TrimChord::transposed))
            .enumerate()
        {
            let points = |c: &TrimChord| {
                let mut v = vec![bits(c.a), bits(c.b)];
                v.extend(
                    c.piece
                        .iter()
                        .flat_map(|img| img.control.iter().map(|&p| bits(p))),
                );
                v
            };
            assert_eq!(
                points(by_hand),
                points(&derived),
                "chord {k}: TrimChord::transposed swaps every point"
            );
        }
        let out = trimmed(&net_t, &chords_t, window).expect("the transposed wall answers");
        let moment = quarter_arc_moment(c);
        let slack = 1e-13 * r * r * h * moment;
        for (what, encl, truth, untransposed) in [
            (
                "flux",
                out.bounds.flux,
                r * r * h * moment,
                wall.bounds.flux,
            ),
            ("area", out.bounds.area, r * h * moment, wall.bounds.area),
        ] {
            assert!(
                encl.lo() - slack <= truth && truth <= encl.hi() + slack,
                "{what} {encl:?} excludes the closed form {truth} ({:?})",
                out.end
            );
            assert_eq!(
                [encl.lo().to_bits(), encl.hi().to_bits()],
                [untransposed.lo().to_bits(), untransposed.hi().to_bits()],
                "{what}: the transposed wall reads the untransposed one's exact arm"
            );
        }
    }

    /// `θ(t) = π/4 + 2·atan((2t − 1)·tan(π/8))`, the angle of the rational
    /// quadratic quarter arc `(1, 0), (1, 1), (0, 1)`, weights `(1, √½, 1)`.
    fn quarter_arc_angle(t: f64) -> f64 {
        use core::f64::consts::PI;
        PI / 4.0 + 2.0 * ((2.0 * t - 1.0) * (PI / 8.0).tan()).atan()
    }

    /// **A quarter of the torus** of radii `big` and `small` — of the
    /// sphere of radius `small` at `big = 0`, whose `v = 1` row is its
    /// pole — as the tensor product of two rational quadratic quarter
    /// arcs: `u` the longitude `φ = θ(u)`, `v` the latitude `ψ = θ(v)`
    /// ([`quarter_arc_angle`]). The weights are `a_i·b_j`,
    /// `a = b = (1, √½, 1)`: they vary both ways.
    fn quarter_torus(big: f64, small: f64) -> reference::Chart {
        let arc = [
            (1.0, 0.0, 1.0),
            (1.0, 1.0, core::f64::consts::FRAC_1_SQRT_2),
            (0.0, 1.0, 1.0),
        ];
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for (xi, yi, ai) in arc {
            for (xj, yj, bj) in arc {
                let ring = big + small * xj;
                control.push([xi * ring, yi * ring, small * yj]);
                weights.push(ai * bj);
            }
        }
        reference::Chart {
            ku: clamped(2, &[]),
            kv: clamped(2, &[]),
            pu: 2,
            pv: 2,
            control,
            weights,
        }
    }

    /// `chart` with the knot `t` inserted once along `v` (Boehm, on the
    /// homogeneous net): the same surface, its weights still varying
    /// both ways, with a `v` knot for a column to cross.
    fn insert_v(chart: &reference::Chart, t: f64) -> reference::Chart {
        let (p, kv) = (chart.pv, &chart.kv);
        let nv = kv.len() - p - 1;
        let nu = chart.ku.len() - chart.pu - 1;
        let k = (0..kv.len() - 1)
            .find(|&k| kv[k] <= t && t < kv[k + 1])
            .unwrap();
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for i in 0..nu {
            let hom = |j: usize| {
                let (c, w) = (chart.control[i * nv + j], chart.weights[i * nv + j]);
                [c[0] * w, c[1] * w, c[2] * w, w]
            };
            for j in 0..=nv {
                let q = if j + p <= k {
                    hom(j)
                } else if j > k {
                    hom(j - 1)
                } else {
                    let a = (t - kv[j]) / (kv[j + p] - kv[j]);
                    let (x, y) = (hom(j), hom(j - 1));
                    core::array::from_fn(|c| a * x[c] + (1.0 - a) * y[c])
                };
                weights.push(q[3]);
                control.push([q[0] / q[3], q[1] / q[3], q[2] / q[3]]);
            }
        }
        let mut kv = kv.clone();
        kv.insert(k + 1, t);
        reference::Chart {
            ku: chart.ku.clone(),
            kv,
            pu: chart.pu,
            pv: p,
            control,
            weights,
        }
    }

    /// **A NURBS sphere and torus patch trimmed by a `General` row hold
    /// their closed forms**, flux and area, at whatever round the run's ε
    /// ends it. The region is the band `0 ≤ v ≤ c` under a `General`
    /// chord at `c = 0.6`, across the whole longitude; on the torus `v`
    /// carries a knot at 0.4 the band's column crosses. With
    /// `Ψ = θ(c)`, the sphere's truths are `area = R²·(π/2)·sin Ψ` and
    /// `flux = R·area`; the torus's are
    /// `area = r·(π/2)·(R·Ψ + r·sin Ψ)` and
    /// `flux = r·(π/2)·((R² + r²)·sin Ψ + R·r·(Ψ/2 + sin 2Ψ/4) + R·r·Ψ)`,
    /// `⟨S, n̂⟩ = R·cos ψ + r` against the area element
    /// `r·(R + r·cos ψ)`. Their weights vary both ways, so the lane reads
    /// them on its composite inner arm. A run that stops short of the
    /// caller's target is a width that really missed it, and it holds the
    /// truths too.
    #[test]
    fn a_nurbs_sphere_and_torus_trimmed_by_a_general_row_hold_their_closed_forms() {
        use core::f64::consts::FRAC_PI_2;
        let c = 0.6;
        let psi = quarter_arc_angle(c);
        let (big, small) = (0.05, 0.02);
        let sphere_area = small * small * FRAC_PI_2 * psi.sin();
        let torus_flux = small
            * FRAC_PI_2
            * ((big * big + small * small) * psi.sin()
                + big * small * (psi / 2.0 + (2.0 * psi).sin() / 4.0)
                + big * small * psi);
        let cases = [
            (
                "sphere",
                quarter_torus(0.0, small),
                small * sphere_area,
                sphere_area,
            ),
            (
                "torus",
                insert_v(&quarter_torus(big, small), 0.4),
                torus_flux,
                small * FRAC_PI_2 * (big * psi + small * psi.sin()),
            ),
        ];
        let chords = vec![
            iso((0.0, 0.0), (1.0, 0.0)),
            iso((1.0, 0.0), (1.0, c)),
            general(&[(1.0, c), (0.5, c), (0.0, c)], 0.0),
            iso((0.0, c), (0.0, 0.0)),
        ];
        let eps = Tol::witness().get().eps;
        let target = test_target::REPORTING_RESOLUTION_FACTOR * eps;
        for (name, chart, flux, area) in &cases {
            let (ku, kvv, control) = net_of(chart);
            let net = patch(&ku, &kvv, &control, &chart.weights);
            assert!(
                !net.weights_constant_along_v() && !net.weights_constant_along_u(),
                "{name}: the fixture's weights vary both ways"
            );
            let out = trimmed(
                &net,
                &chords,
                RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
            )
            .unwrap_or_else(|e| panic!("{name}: the composite inner arm answers: {e:?}"));
            // The net's `√½` and its knot insertion are rounded to `f64`,
            // which moves the surface by about an ulp of its size.
            for (what, encl, truth) in [
                ("flux", out.bounds.flux, *flux),
                ("area", out.bounds.area, *area),
            ] {
                let slack = 1e-13 * truth.abs();
                assert!(
                    encl.lo() - slack <= truth && truth <= encl.hi() + slack,
                    "{name}: {what} {encl:?} excludes the closed form {truth} ({:?})",
                    out.end
                );
            }
            match out.end {
                LaneEnd::Accepted(_) => {}
                LaneEnd::Floor | LaneEnd::Wall => {
                    let width = super::super::run::mean_boundary_displacement(
                        out.bounds.flux,
                        out.bounds.area,
                    )
                    .unwrap();
                    assert!(
                        width > target,
                        "{name}: a stopped run must carry a width that missed: \
                         {width:e} vs {target:e}"
                    );
                }
                LaneEnd::Window => {
                    panic!("{name}: a whole-schedule run ended at a window: {out:?}")
                }
            }
        }
    }

    /// **The composite inner arm holds an independent reference across
    /// charts and regions.** Rounds 0–3 of five charts whose weights are
    /// not constant along `v` — the knotted quarter torus and the sphere
    /// octant ([`quarter_torus`]), the (2, 3) curved chart with weights
    /// varying both ways, the (2, 2) chart at `1 : 6 : 1` along `v`
    /// alone (no transposed arm for its `u` weights either: they vary
    /// along `u` too, as `1 : 3 : 1`), and the (2, 2) chart whose weights
    /// are constant along `v` to rounding only (one weight an ulp off) —
    /// under four regions: a top chord steep across a `u` knot or the
    /// middle, a descending top, a curved quadratic top crossing `v`
    /// knots, and a band whose top reaches the chart's `v = 1` (the
    /// sphere's pole). Each round's flux and area hold the module's
    /// Gauss–Legendre reference ([`reference::region`], read at two
    /// subdivisions, their drift added to the slack). A run that refuses
    /// refuses typed, and which runs refuse is pinned. So is each run's
    /// area work, by the level it holds: every face but one reads its
    /// area once.
    #[test]
    fn the_composite_inner_arm_holds_the_reference_across_charts_and_regions() {
        let near = [1.0, 1.0, 1.0f64.next_up()];
        let charts: [(&str, reference::Chart); 5] = [
            ("torus, v knot 0.4", insert_v(&quarter_torus(2.0, 0.5), 0.4)),
            ("sphere octant", quarter_torus(0.0, 1.0)),
            (
                "(2,3) both ways",
                curved_rational((2, 3), (&[0.3, 0.6], &[0.25, 0.5, 0.8]), &|i, j| {
                    [1.0, 1.6, 0.7, 1.3, 1.0][i] * [1.0, 0.8, 1.5, 1.0, 1.2, 0.9, 1.0][j]
                }),
            ),
            (
                "(2,2) 1:6:1 along v",
                curved_rational((2, 2), (&[], &[0.4]), &|i, j| {
                    [1.0, 3.0, 1.0][i] * [1.0, 6.0, 1.0, 1.0][j]
                }),
            ),
            (
                "(2,2) along v to rounding",
                curved_rational((2, 2), (&[], &[0.4]), &|i, j| {
                    [1.0, 3.0, 1.0][i] * [near[0], near[1], near[2], 1.0][j.min(3)]
                }),
            ),
        ];
        // `(u range, bottom (v at ua, v at ub), top: Bézier ordinates)`.
        type Region = ((f64, f64), (f64, f64), &'static [f64]);
        let regions: [(&str, Region); 4] = [
            ("steep", ((0.29, 0.51), (0.0, 0.0), &[0.02, 1.0])),
            ("descending", ((0.0, 1.0), (0.0, 0.0), &[0.95, 0.1])),
            ("curved", ((0.0, 1.0), (0.1, 0.1), &[0.3, 0.9, 0.5])),
            ("to the top", ((0.0, 1.0), (0.5, 0.5), &[0.97, 1.0])),
        ];
        let mut escapes = Vec::new();
        let mut refused = Vec::new();
        let mut climbed = Vec::new();
        for (cn, chart) in &charts {
            let (ku, kvv, control) = net_of(chart);
            let net = patch(&ku, &kvv, &control, &chart.weights);
            assert!(
                !net.weights_constant_along_v() && !net.weights_constant_along_u(),
                "{cn}: the fixture's weights vary both ways"
            );
            for (rn, (u, lo, top)) in &regions {
                let bottom = move |x: f64| lo.0 + (lo.1 - lo.0) * (x - u.0) / (u.1 - u.0);
                let upper = |x: f64| {
                    let t = (x - u.0) / (u.1 - u.0);
                    match top {
                        [a, b] => a + (b - a) * t,
                        [a, b, c] => {
                            (1.0 - t) * (1.0 - t) * a + 2.0 * t * (1.0 - t) * b + t * t * c
                        }
                        _ => unreachable!("a line or a quadratic"),
                    }
                };
                let (f8, g8) = reference::region(chart, *u, &bottom, &upper, 8);
                let (tf, tg) = reference::region(chart, *u, &bottom, &upper, 16);
                let drift = (tf - f8).abs().max((tg - g8).abs());
                let n = top.len();
                #[allow(clippy::cast_precision_loss)]
                let top_points: Vec<(f64, f64)> = (0..n)
                    .rev()
                    .map(|k| (u.0 + (u.1 - u.0) * k as f64 / (n - 1) as f64, top[k]))
                    .collect();
                let chords = vec![
                    if lo.0 == lo.1 {
                        iso((u.0, lo.0), (u.1, lo.1))
                    } else {
                        general(&[(u.0, lo.0), (u.1, lo.1)], 0.0)
                    },
                    iso((u.1, lo.1), (u.1, top[n - 1])),
                    general(&top_points, 0.0),
                    iso((u.0, top[0]), (u.0, lo.0)),
                ];
                let mut rounds = Vec::new();
                let run = trimmed_patch_face_rounds::<f64>(
                    &net,
                    &[&chords],
                    Band::linear(Tol::witness()).unwrap(),
                    RoundWindow {
                        first: 0,
                        last: 3,
                        budget: crate::props::quad::KERNEL_QUESTION_WORK,
                    },
                    None,
                    &mut |b, _| {
                        rounds.push((b.flux, b.area));
                        Ok(false)
                    },
                );
                let label = format!("{cn} / {rn}");
                match run {
                    Ok(run) => {
                        let held = run.held.expect("the trimmed lane holds its area");
                        if held.level > 0 || !held.settled {
                            climbed.push((label.clone(), held));
                        }
                    }
                    Err(PropsError::QuadratureUnsupported { what }) => {
                        refused.push((label.clone(), what));
                    }
                    Err(e) => panic!("{label}: an untyped end {e:?}"),
                }
                for (r, (fl, ar)) in rounds.iter().enumerate() {
                    let (sf, sg) = (
                        1e-12 * tf.abs() + 4.0 * drift,
                        1e-12 * tg.abs() + 4.0 * drift,
                    );
                    if !(fl.lo() - sf <= tf && tf <= fl.hi() + sf) {
                        escapes.push(format!("{label} r{r}: flux {tf} ∉ {fl:?}"));
                    }
                    if !(ar.lo() - sg <= tg && tg <= ar.hi() + sg) {
                        escapes.push(format!("{label} r{r}: area {tg} ∉ {ar:?}"));
                    }
                }
            }
        }
        assert!(escapes.is_empty(), "{escapes:#?}");
        let names: Vec<&str> = refused.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, [""; 0], "the runs that refuse: {refused:?}");
        // One face reads a second level, and meets the lever there. Three
        // more miss it at level 0 on width no level halves.
        let climbed: Vec<_> = climbed
            .iter()
            .map(|(label, held)| (label.as_str(), held.level, held.settled))
            .collect();
        assert_eq!(
            climbed,
            [("(2,2) 1:6:1 along v / curved", 1, true)],
            "every other run holds level 0's area, settled"
        );
    }

    /// **The composite inner rule's two remainder reads are enclosures
    /// over the cell, not samples at its midpoint.** On one leg
    /// `[0, 1]`, `g = 1/(1 + v)³` (a quotient's shape, convex, its
    /// derivatives varying several-fold across a cell) is integrated by
    /// [`column_midpoint`] and [`column_mean`] at 1, 2 and 4 cells: each
    /// reading must hold `∫g = 3/8` exactly. Read at the midpoint, the
    /// midpoint rule's remainder `(h³/24)·g_vv` is a point, and so is
    /// the mean rule's `h·g`, and neither point is the integral: either
    /// swap reds this row (planted and measured on `quad/rational-along-v`).
    #[test]
    fn the_composite_inner_rules_remainders_are_read_over_the_cell() {
        let column = Column {
            below: Vec::new(),
            vk: 0.0,
            mid_v: 0.5,
        };
        let at = |c: Collapse<'_>| match c {
            Collapse::AtSpan { t, .. } => *t,
            Collapse::At(t) => pt(t),
            Collapse::Over(_) => panic!("the column reads spans"),
        };
        let g = |c: Collapse<'_>| pt(1.0) / (pt(1.0) + at(c)).powi(3);
        let g_vv = |c: Collapse<'_>| pt(12.0) / (pt(1.0) + at(c)).powi(5);
        let truth = 0.375;
        for pieces in [1, 2, 4] {
            let (value, remainder) = column_midpoint(&column, pt(1.0), pieces, &g, &g_vv);
            let midpoint = value + remainder;
            assert!(
                midpoint.lo() <= truth && truth <= midpoint.hi(),
                "{pieces} cells: the midpoint rule {midpoint:?} with its remainder excludes 3/8"
            );
            let mean = column_mean(&column, pt(1.0), pieces, &g);
            assert!(
                mean.lo() <= truth && truth <= mean.hi(),
                "{pieces} cells: the cell means {mean:?} exclude 3/8"
            );
        }
    }

    /// [`rational_trough`] with its weights varying along `v` as well,
    /// `(1, 4, 1)` there: `f_vv`'s quotient terms are a sizeable part of
    /// its read.
    fn rational_trough_both_ways() -> reference::Chart {
        let mut chart = rational_trough();
        for (k, w) in chart.weights.iter_mut().enumerate() {
            *w *= [1.0, 4.0, 1.0][k % 3];
        }
        chart
    }

    /// **The composite inner arm's remainder holds the reference at
    /// every round, and narrows at third order.** Rounds 0–4 of three
    /// regions on [`rational_trough_both_ways`] — closed by a level, a
    /// sloped and a steep `General` chord — against the independent
    /// Gauss–Legendre reference ([`reference::flux`]), and on the sloped
    /// one (straight chords: no lune, so the width is the remainders')
    /// each of rounds 1–4 narrows the last by more than six: the inner
    /// cells double with the outer pieces, and both remainders' widths are
    /// `O(h⁴)` a cell, `f_vv` and `φ''` being read at the cell's and the
    /// piece's own brackets.
    #[test]
    fn the_composite_inner_arms_remainder_holds_the_reference_and_narrows() {
        let chart = rational_trough_both_ways();
        let (ku, kvv, control) = net_of(&chart);
        let regions: [(&str, Vec<(f64, f64)>); 3] = [
            (
                "level",
                vec![(0.0, 0.0), (1.0, 0.0), (1.0, 0.5), (0.0, 0.5)],
            ),
            (
                "sloped",
                vec![(0.0, 0.0), (1.0, 0.0), (1.0, 0.9), (0.0, 0.1)],
            ),
            (
                "steep",
                vec![(0.3, 0.0), (0.6, 0.0), (0.6, 1.0), (0.3, 0.1)],
            ),
        ];
        for (name, poly) in &regions {
            let truth = reference::flux(&chart, poly);
            let n = poly.len();
            let mut chords: Vec<TrimChord> =
                (0..n).map(|k| iso(poly[k], poly[(k + 1) % n])).collect();
            chords[2] = general(&[poly[2], poly[3]], 0.0);
            let mut rounds = Vec::new();
            trimmed_patch_face_rounds::<f64>(
                &patch(&ku, &kvv, &control, &chart.weights),
                &[&chords],
                Band::linear(Tol::witness()).unwrap(),
                RoundWindow {
                    first: 0,
                    last: 4,
                    budget: crate::props::quad::KERNEL_QUESTION_WORK,
                },
                None,
                &mut |b, _| {
                    rounds.push(b.flux);
                    Ok(false)
                },
            )
            .unwrap_or_else(|e| panic!("{name}: the composite inner arm answers: {e:?}"));
            assert_eq!(rounds.len(), 5, "{name}: rounds 0–4 ran");
            for (r, flux) in rounds.iter().enumerate() {
                encloses(
                    *flux,
                    truth,
                    &format!("{name}: round {r} against the reference"),
                );
            }
            if *name == "sloped" {
                let widths: Vec<f64> = rounds.iter().map(|f| f.width()).collect();
                for r in 1..5 {
                    let ratio = widths[r - 1] / widths[r];
                    assert!(
                        ratio > 6.0,
                        "round {r} narrows round {}'s width by {ratio:.2}, not third order: \
                         {widths:?}",
                        r - 1
                    );
                }
            }
        }
    }

    /// The image `(t, t²)` over `[0, 1]`, a knot at its middle.
    fn parabola() -> TrimPiece {
        let knots = vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0];
        let control = [(0.0, 0.0), (0.25, 0.0), (0.75, 0.5), (1.0, 1.0)];
        TrimPiece::new(
            KnotVector::clamped(knots, 2).unwrap(),
            control
                .map(|(u, v)| (Interval::point(u), Interval::point(v)))
                .to_vec(),
            vec![1.0; 4],
        )
        .unwrap()
    }

    /// **The part of an image between two parameters has the exact split's
    /// polygon inside its boxes**, on the part's own knots: of `(t, t²)` over
    /// `[a, b]` across the knot at a half, the products `a², a/2, b/2, b²`,
    /// each `x·y` read exactly as its rounding and the rounding's error.
    /// *Breaks if* the split's rounding is not enclosed, or the image is
    /// handed on whole, or cut at one end alone.
    #[test]
    fn a_part_of_an_image_encloses_the_exact_split() {
        let mut rounded = 0;
        for (a, b) in [(0.1, 0.7), (0.3, 0.9), (0.0, 0.7), (0.3, 1.0)] {
            let part = parabola().over((a, b)).unwrap();
            assert_eq!(part.knots().knots(), [a, a, a, 0.5, b, b, b]);
            let want = [(a, a), (a, 0.5), (0.5, b), (b, b)];
            for ((_, v), (x, y)) in part.control().iter().zip(want) {
                let (lo, hi) = (v.lo(), v.hi());
                let near = x * y;
                let off = x.mul_add(y, -near);
                rounded += usize::from(off != 0.0);
                assert!(
                    lo < near || (lo == near && off >= 0.0),
                    "{x} by {y} is under {v:?}"
                );
                assert!(
                    near < hi || (hi == near && off <= 0.0),
                    "{x} by {y} is over {v:?}"
                );
                assert!(hi - lo < 1e-15, "{x} by {y}: {:e} wide", hi - lo);
            }
        }
        assert!(
            rounded >= 4,
            "a split whose products are exact shows nothing"
        );
        let whole = parabola().over((0.0, 1.0)).unwrap();
        assert_eq!(whole.control().len(), 4);
        assert_eq!(whole.control()[2].1.hi(), 0.5, "the whole image is itself");
    }

    /// **A range that is no part of an image's domain is refused, and so is a
    /// part of an image whose weights vary**, each by its name. *Breaks if*
    /// either is read.
    #[test]
    fn a_part_no_image_has_is_refused_by_name() {
        let refused = |piece: TrimPiece, range, name: &str| {
            let read = piece.over(range);
            assert!(
                matches!(
                    &read,
                    Err(PropsError::QuadratureUnsupported { what }) if what.contains(name)
                ),
                "{range:?}: {read:?}"
            );
        };
        for range in [
            (-0.1, 0.5),
            (0.5, 1.1),
            (0.6, 0.4),
            (0.5, 0.5),
            (f64::NAN, 0.5),
        ] {
            refused(parabola(), range, "not part of its own knot domain");
        }
        let mut weighted = parabola();
        weighted.weights[1] = 2.0;
        refused(weighted, (0.1, 0.7), "with varying weights");
    }

    /// The integrand `f = 1 + 100·max(v − ½, 0)`, whose column up to `½` is
    /// its own height.
    struct Ramp;

    impl PieceIntegrand for Ramp {
        fn f(&self, _: Collapse<'_>, v: Collapse<'_>) -> Interval {
            let (lo, hi) = match v {
                Collapse::Over(r) => (r.start(), r.end()),
                _ => unreachable!("a strip is read over its range"),
            };
            let at = |v: f64| 1.0 + 100.0 * (v - 0.5).max(0.0);
            Interval::from_bounds(at(lo), at(hi))
        }
        fn column(
            &self,
            _: &InnerRule<'_>,
            _: &Column,
            _: Collapse<'_>,
            top: Interval,
        ) -> (Interval, Interval) {
            (top, pt(0.0))
        }
        fn column_uu(
            &self,
            _: &InnerRule<'_>,
            _: &Column,
            _: Collapse<'_>,
            _: Interval,
        ) -> Interval {
            pt(0.0)
        }
        fn slopes(&self, _: Collapse<'_>, _: Collapse<'_>) -> (Interval, Interval) {
            (pt(0.0), pt(0.0))
        }
    }

    /// **A piece read to a knot is charged for the whole strip past it**:
    /// over the chord's whole band there, at the integrand's largest in the
    /// strip, and over nothing below the knot. On `f = 1 + 100·max(v − ½, 0)`
    /// up to the knot `½`: a level chord at `0.56`, whose strip holds `0.24`
    /// and is charged `0.06 · 7`, and a chord from `0.4` to `0.6` that
    /// crosses the knot at its middle, whose integral is `½ + 1/12`.
    ///
    /// Red against no charge, against half of it, against the strip read at
    /// the chord's middle, and against `f` read on the knot.
    #[test]
    fn a_piece_past_a_knot_is_charged_for_the_whole_strip() {
        let read = |a: f64, b: f64| {
            let chord = Chord {
                a: (0.0, a),
                b: (1.0, b),
                slope: pt(b) - pt(a),
            };
            let inner = InnerRule { nc: &[], pieces: 1 };
            let piece = composite_piece(&Ramp, &inner, &[0.0, 0.5], &chord, &[], 0.0, 1.0);
            let Piece {
                value,
                remainder,
                pad,
            } = piece.unwrap();
            value + remainder + Interval::from_bounds(-pad, pad)
        };
        let level = read(0.56, 0.56);
        encloses(level, 0.74, "a level chord past the knot");
        assert!(
            level.width() <= 2.0 * 0.42 + 1e-9,
            "the strip alone: {level:?}"
        );
        encloses(
            read(0.4, 0.600_000_01),
            0.5 + 1.0 / 12.0,
            "a chord across the knot",
        );
    }

    /// **A side along a knot, its end an ulp off, is read as a side on it.** A
    /// quadrilateral of [`piecewise_chart`] with one side on a knot of either
    /// direction, inside the chart or at its end, the region
    /// on either side of it. The side's end is an ulp off three ways: the
    /// part of a stored image that starts inside it
    /// ([`TrimPiece::over`]), whose end box holds the knot off its middle,
    /// as a chord that keeps its whole curve hands over; and two exact
    /// ends, an ulp to each side, which no such image makes. The flux holds
    /// [`reference::flux`] and is under `1e-2` wide at round 0, as with the
    /// end on the knot, where the column under a side is wide by more than
    /// a tenth.
    #[test]
    fn a_side_an_ulp_off_a_knot_is_read_as_a_side_on_it() {
        let chart = piecewise_chart(3, 2);
        let ku = KnotVector::clamped(chart.ku.clone(), 3).unwrap();
        let kvv = KnotVector::clamped(chart.kv.clone(), 2).unwrap();
        let (net, w) = (chart.net(), vec![1.0; chart.weights.len()]);
        let flux = |chords: &[TrimChord]| {
            trimmed(&patch(&ku, &kvv, &net, &w), chords, RoundWindow::at(0))
                .unwrap_or_else(|e| panic!("the composite arm answers: {e:?}"))
                .bounds
                .flux
        };
        for along_v in [false, true] {
            for (knot, other) in [(1.0, 0.3), (0.5, 0.2), (0.5, 0.8)] {
                // The side lies on `knot` from `0.1` to `0.9`. The walk
                // in this order is counter-clockwise, or runs back.
                let at = |s: f64, t: f64| if along_v { (t, s) } else { (s, t) };
                let [a, b, c, d] = [
                    at(0.1, knot),
                    at(0.9, knot),
                    at(0.73, other),
                    at(0.1, other),
                ];
                let walk = |mut chords: Vec<TrimChord>| {
                    if along_v != (other < knot) {
                        chords.reverse();
                        for c in &mut chords {
                            core::mem::swap(&mut c.a, &mut c.b);
                            c.forward = !c.forward;
                        }
                    }
                    flux(&chords)
                };
                let exact = |b: (f64, f64)| walk(vec![iso(a, b), iso(b, c), iso(c, d), iso(d, a)]);
                let stored = |image: TrimChord| {
                    let mut side = iso(a, b);
                    side.b = image.a;
                    walk(vec![side, image, iso(c, d), iso(d, a)])
                };
                let image = general(&[b, c], 0.0);
                let part = image.piece.clone().unwrap().over((5.0e-16, 1.0)).unwrap();
                let (u, v) = part.control()[0];
                let end = (Interval::hull(u, pt(b.0)), Interval::hull(v, pt(b.1)));
                let met = if along_v {
                    vertex(end).0
                } else {
                    vertex(end).1
                };
                assert!(met != knot, "the part's end is off the knot: {met}");
                let part = TrimChord {
                    a: end,
                    piece: Some(first_point_at(&part, end)),
                    ..image
                };

                let mut corners = vec![a, b, c, d];
                if along_v != (other < knot) {
                    corners.reverse();
                }
                let truth = reference::flux(&chart, &corners);
                for (name, flux) in [
                    ("a part's end", stored(part)),
                    ("an ulp under", exact(at(0.9, knot.next_down()))),
                    ("an ulp over", exact(at(0.9, knot.next_up()))),
                ] {
                    let label = format!("{name}, on {knot} from {other}, along v {along_v}");
                    encloses(flux, truth, &label);
                    assert!(flux.width() < 1e-2, "{label}: {:e} wide", flux.width());
                }
            }
        }
    }
}
