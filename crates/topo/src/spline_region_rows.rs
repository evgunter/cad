#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Rows for [`super`]: a spline face's region, on charts that are affine
//! along every iso line (degree 1 both ways), so a face's sides are
//! straight edges whose images are iso lines.

use super::{
    Caps, ChartBands, ChartSide, Reading, Side, Trim, bezier_cells, read, read_capped,
    spline_chart_placement,
};
use crate::body::Body;
use crate::chain_parity::{ChainSideStop, ChainSideUnread};
use crate::contain::{CurvedPlacement, FaceContainment, curved_face_placement};
use crate::entity::FaceKey;
use crate::euler::{FaceSurface, MefSite, MevSite};
use crate::pcurves::RingMiss;
use crate::spline_region::SplineRegionRead;
use crate::spline_trim::SplineTrimRead;
use geom::{NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point2, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A degree-1 net over `x ∈ [−1, 1]` (one span along `u`) through the
/// `(y, z)` rows `rows` along `v`, its interior `v` knots evenly spaced,
/// each a C⁰ crease.
pub(crate) fn ruled(rows: &[(f64, f64)]) -> NurbsSurface<f64> {
    let n = rows.len();
    let mut kv = vec![0.0, 0.0];
    kv.extend((1..n - 1).map(|i| i as f64 / (n - 1) as f64));
    kv.extend([1.0, 1.0]);
    let control = [-1.0, 1.0]
        .into_iter()
        .flat_map(|x| rows.iter().map(move |&(y, z)| Point3::new(x, y, z)))
        .collect();
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(kv, 1).unwrap(),
        control,
        vec![1.0; 2 * n],
    )
    .unwrap()
}

/// The twisted bilinear patch `S(u, v) = (u, v, c·u·v)` on `[0, 1]²`:
/// curved, and a straight line along every iso line.
pub(crate) fn twisted(c: f64) -> NurbsSurface<f64> {
    let kv = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 1.0, c),
    ];
    NurbsSurface::new(kv(), kv(), control, vec![1.0; 4]).unwrap()
}

/// **A sheet face on `chart` bounded by the chart polygon `uv`**, each
/// side a straight edge whose image is the line in the chart it lies on
/// (minted at rest). Every side must stay where the chart is affine
/// along it. A chart closed in `u` takes coordinates past its domain's
/// end: a side wholly there is stated a period down, in the principal
/// window, and the mint's joint elements lift it back.
pub(crate) fn sheet(chart: &NurbsSurface<f64>, uv: &[(f64, f64)]) -> (Body<f64>, FaceKey) {
    holed_sheet(chart, uv, &[])
}

/// [`sheet`] with a corner on a side of the chart that is a point: `turn`
/// ends at another place of that side than it starts at, the same point of
/// space.
pub(crate) fn sheet_round_a_point(
    chart: &NurbsSurface<f64>,
    turn: &[(f64, f64)],
) -> (Body<f64>, FaceKey) {
    sheet_of_turns(chart, turn, &[])
}

/// A body of one vertex at `at` of `chart`, its face's surface that chart,
/// and its loop.
pub(crate) fn seeded<T: geom_core::Decide<Value = T> + crate::props::AtRestPolicy>(
    chart: NurbsSurface<T>,
    at: (f64, f64),
) -> (Body<T>, FaceKey, crate::LoopKey) {
    let mut body = Body::<T>::new();
    let from = chart.eval_at(at.0, at.1);
    let seed = body.mvfs(from, geom_brep::FaceSense::ALONG).unwrap();
    let surface = FaceSurface::New {
        surface: Surface::Nurbs(std::sync::Arc::new(chart)),
        sense: geom_brep::FaceSense::ALONG,
    };
    body.set_face_surface(seed.face, surface).unwrap();
    (body, seed.face, seed.r#loop)
}

/// The sides of `turn`, grown in `face` from its first point at `site`
/// round to its last, the same point of space, and closed into a new face
/// on their right, `face` keeping their left: the new face, and what each
/// side but the last made. `side` is a side's far end and its edge.
pub(crate) fn round<T: geom_core::Decide<Value = T> + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    turn: &[(f64, f64)],
    mut site: MevSite,
    side: impl Fn(&Body<T>, FaceKey, (f64, f64), (f64, f64)) -> (Point3<T>, EdgeCurveSpec<T>),
) -> (FaceKey, Vec<crate::euler::MevCreated>) {
    let (last, open) = turn.split_last().unwrap();
    let mut made: Vec<crate::euler::MevCreated> = Vec::new();
    for pair in open.windows(2) {
        let (to, spec) = side(body, face, pair[0], pair[1]);
        let grown = body.mev(site, to, spec, Tol::witness()).unwrap();
        let he = grown.he_minus;
        site = MevSite::Fan { he1: he, he2: he };
        made.push(grown);
    }
    let ends = MefSite::Chords {
        he1: made[made.len() - 1].he_minus,
        he2: made[0].he_plus,
    };
    let (_, spec) = side(body, face, open[open.len() - 1], *last);
    let shared = FaceSurface::Shared {
        key: body.get_face(face).unwrap().surface,
        sense: geom_brep::FaceSense::ALONG,
    };
    let closed = body.mef(ends, spec, shared, Tol::witness()).unwrap();
    (closed.face, made)
}

/// [`sheet`] with holes, the chart polygons `rings`, each planted through
/// a strut from the outer polygon's third corner to the ring's first and
/// killed (`kemr`), then closed round with its own sides (`mef`).
pub(crate) fn holed_sheet(
    chart: &NurbsSurface<f64>,
    uv: &[(f64, f64)],
    rings: &[&[(f64, f64)]],
) -> (Body<f64>, FaceKey) {
    sheet_of_turns(chart, &[uv, &uv[..1]].concat(), rings)
}

/// [`holed_sheet`] whose outer sides are `outer`'s, first point to last.
fn sheet_of_turns(
    chart: &NurbsSurface<f64>,
    outer: &[(f64, f64)],
    rings: &[&[(f64, f64)]],
) -> (Body<f64>, FaceKey) {
    let tol = Tol::witness();
    let (u_lo, u_hi) = chart.knot_values_u().domain();
    let (v_lo, _) = chart.knot_values_v().domain();
    let closed = (chart.eval(u_lo, v_lo) - chart.eval(u_hi, v_lo)).norm() < band().zero();
    let within = |(u, v): (f64, f64)| {
        if closed {
            (u_lo + (u - u_lo).rem_euclid(u_hi - u_lo), v)
        } else {
            (u, v)
        }
    };
    let at = |p: (f64, f64)| {
        let (u, v) = within(p);
        chart.eval(u, v)
    };
    let (mut body, seed, lone) = seeded(chart.clone(), within(outer[0]));
    // The iso lane's line limb reads the whole row or column, so a side
    // along a creased one, or off both iso directions, states its image
    // as a general degree-1 curve, which certifies over its own span.
    let creased = |k: &geom_core::spline::Knots<f64>| k.runs().count() > 2;
    let (creased_u, creased_v) = (
        creased(chart.knot_values_u()),
        creased(chart.knot_values_v()),
    );
    let side = |body: &Body<f64>, face, a: (f64, f64), b: (f64, f64)| {
        let line = EdgeCurveSpec::line_between(at(a), at(b));
        let to = at(b);
        let (a, b) = if closed && a.0.min(b.0) >= u_hi {
            let p = u_hi - u_lo;
            ((a.0 - p, a.1), (b.0 - p, b.1))
        } else {
            (a, b)
        };
        let len = line.param_end;
        #[allow(clippy::float_cmp)]
        let iso = (a.0 == b.0 && !creased_v) || (a.1 == b.1 && !creased_u);
        let image = if iso {
            Pcurve::iso_line_for_tests([a.0, a.1], [(b.0 - a.0) / len, (b.1 - a.1) / len])
                .expect("an edge along one chart axis is a row or a column")
        } else {
            Pcurve::General(std::sync::Arc::new(
                geom::NurbsCurve2::new(
                    KnotVector::clamped(vec![0.0, 0.0, len, len], 1).unwrap(),
                    vec![Point2::new(a.0, a.1), Point2::new(b.0, b.1)],
                    vec![1.0; 2],
                )
                .unwrap(),
            ))
        };
        let key = body.get_face(face).unwrap().surface;
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(key, image),
            ..line
        };
        (to, spec)
    };
    let turn = |poly: &[(f64, f64)]| [poly, &poly[..1]].concat();
    let site = MevSite::Lone { r#loop: lone };
    let (face, made) = round(&mut body, seed, outer, site, side);
    for ring in rings {
        // `made[k]` ends at `outer[k + 1]`: the strut leaves `outer[2]`, on
        // the new face's half back to `outer[1]`.
        let he = made[1].he_minus;
        let (to, spec) = side(&body, face, outer[2], ring[0]);
        let strut = body
            .mev(MevSite::Fan { he1: he, he2: he }, to, spec, tol)
            .unwrap();
        let kill = body.kemr(strut.he_plus, strut.he_minus).unwrap();
        let site = MevSite::Lone { r#loop: kill.ring };
        round(&mut body, face, &turn(ring), site, side);
    }
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    (body, face)
}

/// The rectangle `[u0, u1] × [v0, v1]`, counterclockwise.
pub(crate) fn rect((u0, u1): (f64, f64), (v0, v1): (f64, f64)) -> Vec<(f64, f64)> {
    vec![(u0, v0), (u1, v0), (u1, v1), (u0, v1)]
}

/// The unit normal of the twisted patch at `(u, v)`.
fn twisted_normal(c: f64, u: f64, v: f64) -> Vec3<f64> {
    Vec3::new(-c * v, -c * u, 1.0).normalize()
}

fn place(body: &Body<f64>, face: FaceKey, q: Point3<f64>) -> CurvedPlacement {
    curved_face_placement(body, face, q, band()).unwrap()
}

/// **A point of a curved spline face is placed by its trim**: inside
/// the trim in, on the carrier outside it out, off the carrier by more
/// than the band off it, and within the band of the carrier but not
/// decidably on it escalated. Each read `Trim(None)` before the spline
/// arm.
#[test]
fn a_point_of_a_spline_face_is_placed_in_or_out_by_its_trim() {
    let c = 0.6;
    let chart = twisted(c);
    let (body, face) = sheet(&chart, &rect((0.25, 0.75), (0.25, 0.75)));
    let b = band();
    let n = twisted_normal(c, 0.5, 0.5);
    let on = chart.eval(0.5, 0.5);
    assert_eq!(
        place(&body, face, on),
        CurvedPlacement::Trim(Some(FaceContainment::In)),
        "a point of the face"
    );
    assert_eq!(
        place(&body, face, on + n * (b.zero() * 0.5)),
        CurvedPlacement::Trim(Some(FaceContainment::In)),
        "a point within the band's zero of the face"
    );
    assert_eq!(
        place(&body, face, chart.eval(0.9, 0.4)),
        CurvedPlacement::Trim(Some(FaceContainment::Out)),
        "a point of the carrier past the trim"
    );
    assert_eq!(
        place(&body, face, chart.eval(0.1, 0.05)),
        CurvedPlacement::Trim(Some(FaceContainment::Out)),
        "a point of the carrier past the trim, by a corner"
    );
    assert_eq!(
        place(&body, face, on + n * 0.1),
        CurvedPlacement::OffCarrier,
        "a point off the carrier"
    );
    assert_eq!(
        place(&body, face, chart.eval(1.0, 1.0) + Vec3::new(0.2, 0.0, 0.0)),
        CurvedPlacement::OffCarrier,
        "a point off the chart's end"
    );
    let in_band = curved_face_placement(&body, face, on + n * ((b.zero() + b.escalate()) / 2.0), b);
    let Err(crate::contain::ContainError::Escalated { diag, .. }) = in_band else {
        panic!("a point in the band of the carrier escalates: {in_band:?}");
    };
    assert_eq!(
        diag.predicate,
        SplineRegionRead::Carrier.erased(),
        "{diag:?}"
    );
}

/// **A point on the trim's boundary within the band** is the boundary
/// walk's (an edge's point is `OnEdge`, one in its band escalates); and
/// the chart reading, asked directly at a chart point within the band of
/// the trim along the chart, reads it near and never a side.
#[test]
fn a_point_within_the_band_of_the_trim_is_never_given_a_side() {
    let c = 0.6;
    let chart = twisted(c);
    let (body, face) = sheet(&chart, &rect((0.25, 0.75), (0.25, 0.75)));
    let b = band();
    let edge_point = chart.eval(0.75, 0.5);
    assert!(
        matches!(
            place(&body, face, edge_point),
            CurvedPlacement::Trim(Some(FaceContainment::OnEdge(_)))
        ),
        "a point of an edge is on it"
    );
    let cells = bezier_cells(&chart).unwrap();
    let trim = Trim::of(&body, face, &chart, &cells, Caps::READ.pieces, b).unwrap();
    // `|S_u| ≥ 1` on this chart, so a chart step of `δ` along `u` is at
    // least `δ` metres along the chart: halfway into the band.
    let step = (b.zero() + b.escalate()) / 2.0;
    for u in [0.75 - step, 0.75 + step] {
        let near = trim.place(&cells, super::Rect::point(u, 0.5), b);
        assert!(
            matches!(near, Side::Near(ChainSideUnread::InBand(ref d)) if d.predicate == SplineTrimRead::Side.erased()),
            "a chart point within the band of the trim at u = {u}: {near:?}"
        );
    }
    let deep = trim.place(&cells, super::Rect::point(0.75 - 1e-3, 0.5), b);
    assert!(matches!(deep, Side::In), "past the band inside: {deep:?}");
    let past = trim.place(&cells, super::Rect::point(0.75 + 1e-3, 0.5), b);
    assert!(matches!(past, Side::Out), "past the band outside: {past:?}");
}

/// The `u` of the point of `chart` on `v = ½` inside the side `u = ¾` by `off`
/// metres as a trim meters them there ([`crate::spline_trim::window_arms`]).
fn inside_the_side(chart: &NurbsSurface<f64>, off: f64) -> f64 {
    let about = super::Rect {
        u: (0.75 - 1e-3, 0.75 + 1e-3),
        v: (0.5 - 1e-3, 0.5 + 1e-3),
    };
    let cells = bezier_cells(chart).unwrap();
    let (arm, _) = crate::spline_trim::window_arms(&cells, about, band()).unwrap();
    0.75 - off / arm.get()
}

/// **A trim a fit bounds is read clear of the boundary the fit stands
/// for** (DL5.2): a chart point just past the band inside reads `In` where
/// the trim's pieces are the boundary itself, and near where a fit's are,
/// since the boundary the fit stands for may lie its envelope further,
/// which its check decided within the band's zero threshold. Built with
/// `SPLINE_TRIM_MUTANT=spline-trim-fit-unpadded`, the fitted read is `In`
/// and the fit's ring is placed.
#[test]
fn a_trim_a_fit_bounds_reads_clear_of_its_allowance() {
    let c = 0.6;
    let chart = twisted(c);
    let (body, face) = sheet(&chart, &rect((0.25, 0.75), (0.25, 0.75)));
    let b = band();
    let cells = bezier_cells(&chart).unwrap();
    let trim = Trim::of(&body, face, &chart, &cells, Caps::READ.pieces, b).unwrap();
    // Past the band's escalation, and within it once padded by its zero.
    let u = inside_the_side(&chart, b.escalate() + 0.5 * b.zero());
    let exact = trim.place(&cells, super::Rect::point(u, 0.5), b);
    assert!(matches!(exact, Side::In), "past the band inside: {exact:?}");
    // The ring door reads the cover charged by a fit on the ring as on
    // the trim: a ring starting there is placed where the trim and the
    // ring are stated, and undecided where the ring is a fit's.
    let stated_ring = trim.ring_shift(&cells, (super::Rect::point(u, 0.5), None), b);
    assert!(
        stated_ring.is_ok(),
        "a stated ring is placed: {stated_ring:?}"
    );
    let fit = Some(geom_brep::FitAllowance::of(b));
    let fitted_ring = trim.ring_shift(&cells, (super::Rect::point(u, 0.5), fit), b);
    assert!(
        matches!(fitted_ring, Err(crate::pcurves::RingMiss::Undecided(_))),
        "a fit's ring is within its allowance of the boundary: {fitted_ring:?}"
    );
    // A start held to a box carries the allowance at every member: the
    // box whose far end is that point reads as the point does.
    let wide = super::Rect {
        u: (u - 0.01, u),
        v: (0.49, 0.51),
    };
    let stated_box = trim.ring_shift(&cells, (wide, None), b);
    assert!(stated_box.is_ok(), "a stated box is placed: {stated_box:?}");
    let fitted_box = trim.ring_shift(&cells, (wide, fit), b);
    assert!(
        matches!(fitted_box, Err(crate::pcurves::RingMiss::Undecided(_))),
        "a member of the box is within the allowance: {fitted_box:?}"
    );
    let fitted = trim
        .fitted_for_tests(b)
        .place(&cells, super::Rect::point(u, 0.5), b);
    assert!(
        matches!(fitted, Side::Near(_)),
        "within the allowance of a fit's boundary: {fitted:?}"
    );
}

/// **A fit's ring in a fit's trim is charged both** (DL5.2): the ring's
/// start and the boundary it is read against are two images', and each
/// may lie its own allowance away. A ring starting past the band by one
/// allowance and not by two is placed where one of the two is a fit's,
/// either one, and undecided where both are. Built with
/// `SPLINE_TRIM_MUTANT=spline-trim-ring-fits-as-one`, all three are placed.
#[test]
fn a_fits_ring_in_a_fits_trim_carries_both_allowances() {
    let chart = twisted(0.6);
    let (body, face) = sheet(&chart, &rect((0.25, 0.75), (0.25, 0.75)));
    let b = band();
    let cells = bezier_cells(&chart).unwrap();
    let trim = Trim::of(&body, face, &chart, &cells, Caps::READ.pieces, b).unwrap();
    // One allowance further in than the point a stated trim places and a
    // fit's does not (`a_trim_a_fit_bounds_reads_clear_of_its_allowance`).
    let off = b.escalate() + 1.5 * b.zero();
    let start = super::Rect::point(inside_the_side(&chart, off), 0.5);
    let fit = Some(geom_brep::FitAllowance::of(b));
    let ring = trim.ring_shift(&cells, (start, fit), b);
    assert!(ring.is_ok(), "past the ring's allowance: {ring:?}");
    let trim = trim.fitted_for_tests(b);
    let stated = trim.ring_shift(&cells, (start, None), b);
    assert!(stated.is_ok(), "past the trim's allowance: {stated:?}");
    let both = trim.ring_shift(&cells, (start, fit), b);
    assert!(
        matches!(both, Err(crate::pcurves::RingMiss::Undecided(_))),
        "within the two allowances: {both:?}"
    );
}

/// **Across a crease**: a roof chart, its two planar halves meeting at a
/// C⁰ knot run, a face spanning the crease. A point on the crease, either
/// side of it, and past the trim beside it are placed with no derivative
/// read anywhere.
#[test]
fn a_point_at_a_crease_is_placed_without_a_derivative_across_it() {
    let chart = ruled(&[(0.0, 0.0), (1.0, 0.0), (2.0, 1.0)]);
    let (body, face) = sheet(
        &chart,
        &[
            (0.25, 0.25),
            (0.75, 0.25),
            (0.75, 0.5),
            (0.75, 0.75),
            (0.25, 0.75),
            (0.25, 0.5),
        ],
    );
    for v in [0.5, 0.5 - 1e-9, 0.5 + 1e-9, 0.4, 0.6] {
        assert_eq!(
            place(&body, face, chart.eval(0.5, v)),
            CurvedPlacement::Trim(Some(FaceContainment::In)),
            "v = {v}"
        );
    }
    for (u, v) in [(0.9, 0.5), (0.1, 0.5 + 1e-9), (0.9, 0.5 - 1e-9)] {
        assert_eq!(
            place(&body, face, chart.eval(u, v)),
            CurvedPlacement::Trim(Some(FaceContainment::Out)),
            "({u}, {v})"
        );
    }
    // Inside the fold of the roof, off both halves by more than the band.
    let q = chart.eval(0.5, 0.5) + Vec3::new(0.0, -0.01, 0.01);
    assert_eq!(place(&body, face, q), CurvedPlacement::OffCarrier);
}

/// The hairpin: ruled along `x`, degree 1 in `v` with its C⁰ knot at
/// `v = ½`, through the `(y, z)` rows `(1, 0)`, `(0, 0)`, `(1, h)` with
/// `h = ε/100`. The half `v < ½` is the floor strip; the half `v > ½`
/// folds back over it, rising `h` over the unit run.
fn hairpin() -> NurbsSurface<f64> {
    let h = Tol::witness().eps() / 100.0;
    ruled(&[(1.0, 0.0), (0.0, 0.0), (1.0, h)])
}

/// **The hairpin's upper-half foot is out of a face on the lower half**
/// (the second witness of `a-point-has-no-place-in-a-nurbs-faces-trim`):
/// the projection of `p = (1/7, 3/7, 3h/7)`, a point of the upper half
/// `3h/7` off the face's edge line `y = 3/7`, lands on the upper half,
/// and the trim reading puts that foot out of the face. A point of the
/// upper half over the face's interior falls to the face half and reads
/// in; one over the lower half past the trim reads out.
#[test]
fn a_hairpin_carriers_upper_foot_is_out_of_a_lower_half_face() {
    let chart = hairpin();
    let h = Tol::witness().eps() / 100.0;
    // `y = 1 − 2v` on the lower half: the face is `y ∈ [3/7, 6/7]`,
    // `x ∈ [−0.8, 0.8]`.
    let (body, face) = sheet(&chart, &rect((0.1, 0.9), (1.0 / 14.0, 2.0 / 7.0)));
    let b = band();
    let p = Point3::new(1.0 / 7.0, 3.0 / 7.0, 3.0 * h / 7.0);
    let foot = chart.project(p).best.unwrap();
    assert!(
        foot.v > 0.5,
        "the projection's foot is the upper half's: {foot:?}"
    );
    let cells = bezier_cells(&chart).unwrap();
    let trim = Trim::of(&body, face, &chart, &cells, Caps::READ.pieces, b).unwrap();
    let placed = trim.place(&cells, super::Rect::point(foot.u, foot.v), b);
    assert!(
        matches!(placed, Side::Out),
        "the upper-half foot: {placed:?}"
    );
    // Over the face's interior: `y = 0.6` is `v = 0.2` below, `v = 0.8`
    // above.
    let over = chart.eval(0.5, 0.8);
    assert_eq!(
        place(&body, face, over),
        CurvedPlacement::Trim(Some(FaceContainment::In)),
        "a point of the upper half over the face"
    );
    // Over the lower half past the trim: `y = 0.2`.
    let past = chart.eval(0.5, 0.6);
    assert_eq!(
        place(&body, face, past),
        CurvedPlacement::Trim(Some(FaceContainment::Out)),
        "a point of the upper half over the lower half past the trim"
    );
    assert!(
        matches!(read(&body, face, &chart, p, b), Reading::Unsettled(_)),
        "the door's own point, by its edge line"
    );
}

// ---- review lane r1 (PR 5805) counterexample rows ----

/// A point of the carrier half a band outside the trim, read past the
/// boundary walk: a point of the face (the edge's) is within the band, so
/// Out is unsound here; the reading must stay unsettled. Goes red if the
/// Out rule stops requiring every kept cell to be decided out.
#[test]
fn r1_a_carrier_point_in_the_band_outside_the_trim_is_not_out() {
    let c = 0.6;
    let chart = twisted(c);
    let (body, face) = sheet(&chart, &rect((0.25, 0.75), (0.25, 0.75)));
    let b = band();
    let step = (b.zero() + b.escalate()) / 2.0;
    for u in [0.75 + step, 0.75 + b.zero() * 0.5] {
        let r = read(&body, face, &chart, chart.eval(u, 0.5), b);
        assert!(matches!(r, Reading::Unsettled(_)), "u = {u}: {r:?}");
    }
}

/// The hairpin door's own point lies within `3h/7` of the face's edge, so
/// Out (no face point within the band) is false there.
#[test]
fn r1_the_hairpin_door_point_is_not_out() {
    let chart = hairpin();
    let h = Tol::witness().eps() / 100.0;
    let (body, face) = sheet(&chart, &rect((0.1, 0.9), (1.0 / 14.0, 2.0 / 7.0)));
    let p = Point3::new(1.0 / 7.0, 3.0 / 7.0, 3.0 * h / 7.0);
    let r = read(&body, face, &chart, p, band());
    assert!(matches!(r, Reading::Unsettled(_)), "{r:?}");
}

/// The ray from a query on the crease row passes exactly through the
/// trim's vertex `(0.75, 0.5)`: the half-open rule counts it once.
#[test]
fn r1_a_ray_through_a_trim_vertex_counts_once() {
    let chart = ruled(&[(0.0, 0.0), (1.0, 0.0), (2.0, 1.0)]);
    let (body, face) = sheet(
        &chart,
        &[
            (0.25, 0.25),
            (0.75, 0.25),
            (0.75, 0.5),
            (0.75, 0.75),
            (0.25, 0.75),
            (0.25, 0.5),
        ],
    );
    let b = band();
    let cells = bezier_cells(&chart).unwrap();
    let trim = Trim::of(&body, face, &chart, &cells, Caps::READ.pieces, b).unwrap();
    let at = trim.place(&cells, super::Rect::point(0.5, 0.5), b);
    assert!(matches!(at, Side::In), "{at:?}");
}

/// On a chart closed in `u` (period 1), an outer loop lifted from a
/// member in the principal window runs over the seam, `u ∈ [0.8, 1.4]`,
/// while a hole inside it, whose members all lie in the principal
/// window, is lifted at `u ∈ [0.1, 0.3]` (its true place in the outer's
/// cover is `[1.1, 1.3]`). A query in the hole is out of the face.
#[test]
fn r1_a_hole_lifted_a_period_from_its_outer_loop_is_still_a_hole() {
    let chart = twisted(0.6);
    let cells = bezier_cells(&chart).unwrap();
    let square = |(u0, u1): (f64, f64), (v0, v1): (f64, f64), ccw: bool| {
        let mut p = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
        if !ccw {
            p.reverse();
        }
        (0..4)
            .map(|k| {
                super::Piece::segment(
                    super::Piece::vertex(p[k]),
                    super::Piece::vertex(p[(k + 1) % 4]),
                )
            })
            .collect::<Vec<_>>()
    };
    let b = band();
    let outer = Trim::from_pieces(
        square((0.8, 1.4), (0.2, 0.8), true),
        super::Rect {
            u: (0.0, 1.0),
            v: (0.0, 1.0),
        },
        [0.0, 0.0],
        [Some(1.0), None],
        Caps::READ.pieces,
    )
    .unwrap();
    let trim = outer
        .with_rings(
            &cells,
            vec![crate::spline_trim::Chain::stated(square(
                (0.1, 0.3),
                (0.4, 0.6),
                false,
            ))],
            b,
        )
        .expect("the hole's place in the outer loop's cover is decided");
    // Sanity: in the face but not in the hole.
    let face_point = trim.place(&cells, super::Rect::point(0.9, 0.5), b);
    assert!(matches!(face_point, Side::In), "{face_point:?}");
    let hole = trim.place(&cells, super::Rect::point(0.2, 0.5), b);
    assert!(matches!(hole, Side::Out), "a point of the hole: {hole:?}");
}

/// **Review r2: a chart point of the carrier within the band of the trim
/// is never read out (nor in)**, asked of [`read`] directly so the
/// boundary walk does not answer first. A face point lies within the
/// band of either, so the only honest reading is unsettled; the Out rule
/// (every kept cell wholly outside) is what keeps the outer one from Out.
#[test]
fn review_r2_a_carrier_point_within_the_band_of_the_trim_is_unsettled() {
    let c = 0.6;
    let chart = twisted(c);
    let (body, face) = sheet(&chart, &rect((0.25, 0.75), (0.25, 0.75)));
    let b = band();
    let step = (b.zero() + b.escalate()) / 2.0;
    for u in [0.75 - step, 0.75 + step] {
        let r = read(&body, face, &chart, chart.eval(u, 0.5), b);
        assert!(matches!(r, Reading::Unsettled(_)), "u = {u}: {r:?}");
    }
}

/// **Review r2: ray parity through a trim vertex and along a trim side.**
/// The crease fixture's sides meet at `(0.25, ½)` and `(0.75, ½)`, so a
/// `+u` ray at `v = ½` passes through vertices; an L-shaped face has a
/// side lying along the ray.
#[test]
fn review_r2_parity_through_a_vertex_and_along_a_side() {
    let chart = ruled(&[(0.0, 0.0), (1.0, 0.0), (2.0, 1.0)]);
    let b = band();
    let cells = bezier_cells(&chart).unwrap();
    let (body, face) = sheet(
        &chart,
        &[
            (0.25, 0.25),
            (0.75, 0.25),
            (0.75, 0.5),
            (0.75, 0.75),
            (0.25, 0.75),
            (0.25, 0.5),
        ],
    );
    let trim = Trim::of(&body, face, &chart, &cells, Caps::READ.pieces, b).unwrap();
    for (u, want_in) in [(0.5, true), (0.1, false), (0.9, false)] {
        let p = trim.place(&cells, super::Rect::point(u, 0.5), b);
        assert!(
            if want_in {
                matches!(p, Side::In)
            } else {
                matches!(p, Side::Out)
            },
            "through vertices at u = {u}: {p:?}"
        );
    }
    let (body, face) = sheet(
        &chart,
        &[
            (0.25, 0.25),
            (0.75, 0.25),
            (0.75, 0.5),
            (0.5, 0.5),
            (0.5, 0.75),
            (0.25, 0.75),
            (0.25, 0.5),
        ],
    );
    let trim = Trim::of(&body, face, &chart, &cells, Caps::READ.pieces, b).unwrap();
    for (u, want_in) in [(0.3, true), (0.1, false)] {
        let p = trim.place(&cells, super::Rect::point(u, 0.5), b);
        assert!(
            if want_in {
                matches!(p, Side::In)
            } else {
                matches!(p, Side::Out)
            },
            "along a side at u = {u}: {p:?}"
        );
    }
}

/// A square tube closed in `u` (period 1), its seam mid-side on `x = 1`,
/// straight in `z` along `v`.
pub(crate) fn square_tube() -> NurbsSurface<f64> {
    let ring = [
        (1.0, 0.0),
        (1.0, 1.0),
        (-1.0, 1.0),
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let control = ring
        .iter()
        .flat_map(|&(x, y)| [0.0, 1.0].map(move |z| Point3::new(x, y, z)))
        .collect();
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.125, 0.375, 0.625, 0.875, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 12],
    )
    .unwrap()
}

/// **A face across a closed chart's seam, with and without a hole, at
/// rest**: on the square tube, the face `u ∈ [0.9, 1.1]` (its sides at
/// `u ≥ 1` stated in the principal window and lifted back by the mint's
/// joint elements) reads in on both sides of the seam and out across the
/// tube. A hole beside the seam, on either side of it, is a hole: each
/// loop's lift starts on one of its own rows, so the ring is lifted into
/// the outer loop's cover before the parity is read. The hole at
/// `u ∈ [0.92, 0.96]` read in before that.
#[test]
fn a_face_across_a_closed_charts_seam_reads_its_region_and_its_hole() {
    let chart = square_tube();
    let outer = [
        (0.9, 0.2),
        (1.0, 0.2),
        (1.1, 0.2),
        (1.1, 0.8),
        (1.0, 0.8),
        (0.9, 0.8),
    ];
    let into = CurvedPlacement::Trim(Some(FaceContainment::In));
    let out = CurvedPlacement::Trim(Some(FaceContainment::Out));
    let (body, face) = sheet(&chart, &outer);
    for (u, v, want) in [
        (0.95, 0.5, into),
        (0.05, 0.5, into),
        (0.5, 0.5, out),
        (0.2, 0.5, out),
    ] {
        assert_eq!(
            place(&body, face, chart.eval(u, v)),
            want,
            "no hole: ({u}, {v})"
        );
    }
    for (name, hole, inside) in [
        (
            "past the seam",
            [(1.02, 0.4), (1.06, 0.4), (1.06, 0.6), (1.02, 0.6)],
            0.04,
        ),
        (
            "before the seam",
            [(0.92, 0.4), (0.96, 0.4), (0.96, 0.6), (0.92, 0.6)],
            0.94,
        ),
    ] {
        let (body, face) = holed_sheet(&chart, &outer, &[&hole]);
        assert_eq!(
            body.get_face(face).unwrap().rings.len(),
            1,
            "{name}: the hole is a ring"
        );
        for (u, v, want) in [
            (inside, 0.5, out),
            (0.95, 0.3, into),
            (0.05, 0.3, into),
            (0.5, 0.5, out),
        ] {
            assert_eq!(
                place(&body, face, chart.eval(u, v)),
                want,
                "{name}: ({u}, {v})"
            );
        }
    }
}

/// **A point on a closed chart's seam, or beside it, is placed as any
/// other is**, read by its chart point and in space: the seam bounds
/// nothing. On the square tube's face `u ∈ [0.9, 1.1]` it is in between
/// the outline's sides, out past them, and out in a hole across the seam.
#[test]
fn a_point_on_a_closed_charts_seam_is_placed() {
    let chart = square_tube();
    let outer = [
        (0.9, 0.2),
        (1.0, 0.2),
        (1.1, 0.2),
        (1.1, 0.8),
        (1.0, 0.8),
        (0.9, 0.8),
    ];
    let hole = [
        (0.97, 0.4),
        (1.0, 0.4),
        (1.03, 0.4),
        (1.03, 0.6),
        (1.0, 0.6),
        (0.97, 0.6),
    ];
    let (plain, plain_face) = sheet(&chart, &outer);
    let (holed, holed_face) = holed_sheet(&chart, &outer, &[&hole]);
    let e = band().zero();
    let whole = crate::spline_trim::ChartBands {
        chart: band(),
        clear: None,
    };
    let (into, out) = (FaceContainment::In, FaceContainment::Out);
    for off in [0.0, 0.3 * e, 3.0 * e, 1e2 * e, 1e-3] {
        for u in [off, 1.0 - off] {
            for (name, body, face, v, want) in [
                ("inside", &plain, plain_face, 0.5, into),
                ("past the outline", &plain, plain_face, 0.9, out),
                ("beside the hole", &holed, holed_face, 0.3, into),
                ("in the hole", &holed, holed_face, 0.5, out),
            ] {
                let at = super::spline_chart_placement(body, face, (u, v), whole);
                assert!(
                    matches!(
                        (at, want),
                        (ChartSide::In, FaceContainment::In)
                            | (ChartSide::Out, FaceContainment::Out)
                    ),
                    "{name}, by its chart point ({u}, {v}): {at:?}"
                );
                assert_eq!(
                    place(body, face, chart.eval(u, v)),
                    CurvedPlacement::Trim(Some(want)),
                    "{name}, in space: ({u}, {v})"
                );
            }
        }
    }
}

/// **The ring door's decks on a spline face** ([`crate::Body::face_lift`]),
/// on the square tube's face across its seam, which holds two holes: the
/// outer loop's lift runs over `u ∈ [−0.1, 0.1]`. The hole past the seam
/// is stored at `u ∈ [0.02, 0.06]`, in that region, and stays; the hole
/// before it is stored at `u ∈ [0.92, 0.96]`, a period away, and moves
/// down one. Each ring's deck is checked against where that ring is
/// stored, and each moved ring's lift lies inside the outer loop's hull
/// in `u`, which no other deck gives. So the row is red on a ring left
/// where it is stored, on one moved the wrong way, and on the two decks
/// handed out to each other's rings (the decks of
/// `spline_trim::ring_decks` reversed).
#[test]
fn the_ring_door_moves_a_spline_faces_rings_into_its_outer_loops_region() {
    let chart = square_tube();
    let outer = [
        (0.9, 0.2),
        (1.0, 0.2),
        (1.1, 0.2),
        (1.1, 0.8),
        (1.0, 0.8),
        (0.9, 0.8),
    ];
    let hull = |lift: &crate::pcurves::Lift<f64>| {
        lift.rows()
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), row| {
                let (a, b) = row.entry_exit();
                let (p, q) = (row.image.eval(a), row.image.eval(b));
                (lo.min(p.x).min(q.x), hi.max(p.x).max(q.x))
            })
    };
    let past = [(1.02, 0.4), (1.06, 0.4), (1.06, 0.6), (1.02, 0.6)];
    let before = [(0.92, 0.4), (0.96, 0.4), (0.96, 0.6), (0.92, 0.6)];
    let (body, face) = holed_sheet(&chart, &outer, &[&past, &before]);
    let lift = body
        .face_lift(face, band())
        .unwrap_or_else(|e| panic!("the door places both rings: {e:?}"));
    assert_eq!(lift.rings().len(), 2, "the face holds both holes");
    let (outer_lo, outer_hi) = hull(lift.outer());
    let mut decks = Vec::new();
    for ring in lift.rings() {
        // Where the ring is stored names the hole, whatever the loop order.
        let stored = crate::pcurves::Lift::read(&body, ring.ring()).unwrap();
        let (name, deck) = match hull(&stored) {
            (lo, hi) if 0.0 < lo && hi < 0.1 => ("past the seam", 0),
            (lo, hi) if 0.9 < lo && hi < 1.0 => ("before the seam", -1),
            other => panic!("a ring stored over u ∈ {other:?}"),
        };
        assert_eq!(
            ring.by(),
            crate::joint::Deck {
                u: deck,
                v: 0,
                twin: false
            },
            "{name}: the deck"
        );
        let (lo, hi) = hull(ring.lift());
        assert!(
            outer_lo < lo && hi < outer_hi,
            "{name}: the moved ring over u ∈ [{lo}, {hi}] lies inside the outer loop's [{outer_lo}, {outer_hi}]"
        );
        decks.push(deck);
    }
    decks.sort_unstable();
    assert_eq!(decks, [-1, 0], "one hole of each kind");
}

/// **A reading past its work caps stands unsettled**, never a verdict:
/// a point of the carrier past the trim reads out at the caps every
/// caller reads at, and unsettled with one kept cell allowed; the trim
/// reading of its foot reads out, and near with one piece allowed.
#[test]
fn a_reading_past_its_work_caps_stands_unsettled() {
    let chart = twisted(0.6);
    let (body, face) = sheet(&chart, &rect((0.25, 0.75), (0.25, 0.75)));
    let b = band();
    let q = chart.eval(0.9, 0.4);
    assert!(matches!(read(&body, face, &chart, q, b), Reading::Out));
    let one_cell = Caps {
        cells: 1,
        ..Caps::READ
    };
    let capped = read_capped(&body, face, &chart, q, b, one_cell);
    assert!(
        matches!(capped, Reading::Unsettled(None)),
        "one cell: {capped:?}"
    );
    let cells = bezier_cells(&chart).unwrap();
    let at = super::Rect::point(0.9, 0.4);
    let trim = Trim::of(&body, face, &chart, &cells, Caps::READ.pieces, b).unwrap();
    assert!(matches!(trim.place(&cells, at, b), Side::Out));
    let one_piece = Caps {
        pieces: 1,
        ..Caps::READ
    };
    let trim = Trim::of(&body, face, &chart, &cells, one_piece.pieces, b).unwrap();
    let capped = trim.place(&cells, at, b);
    assert!(
        matches!(
            capped,
            Side::Near(ChainSideUnread::Stopped(ChainSideStop::Work(_)))
        ),
        "one piece: {capped:?}"
    );
}

/// **A way out of the window within the band keeps a query near.** On a
/// chart `L = 5·escalate` across in `v` below `v = ½` and collapsed above
/// it (its upper rows coincide), the trim square `v ∈ [0.6, 0.9]` is
/// `0.15·L` along the chart from the query `(0.5, 0.35)`: within the
/// band. The window round the query keeps below the collapse (the
/// collapsed cell has no arm), and its way out along `v` is `L/16`, in
/// the band, so the query reads near. The gaps alone, metered by the
/// window's arms (`0.25·L`), clear every piece, and would read it out.
#[test]
fn a_way_out_of_the_window_within_the_band_keeps_a_query_near() {
    let b = band();
    let reach = 2.5 * b.escalate();
    let chart = ruled(&[(0.0, 0.0), (reach, 0.0), (reach, 0.0)]);
    let cells = bezier_cells(&chart).unwrap();
    let p = [[0.25, 0.6], [0.75, 0.6], [0.75, 0.9], [0.25, 0.9]];
    let square = (0..4)
        .map(|k| {
            super::Piece::segment(
                super::Piece::vertex(p[k]),
                super::Piece::vertex(p[(k + 1) % 4]),
            )
        })
        .collect();
    let unit = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let trim =
        Trim::from_pieces(square, unit, [0.0, 0.0], [None, None], Caps::READ.pieces).unwrap();
    let near = trim.place(&cells, super::Rect::point(0.5, 0.35), b);
    assert!(
        matches!(near, Side::Near(ChainSideUnread::InBand(ref d)) if d.predicate == SplineTrimRead::Side.erased()),
        "the way out of the window is in the band: {near:?}"
    );
}

/// The trim the polygon `corners` bounds on the unit domain, its channels
/// closed with `periods`.
fn stated(corners: &[[f64; 2]], periods: [Option<f64>; 2]) -> Trim<f64> {
    let p: Vec<_> = corners.iter().copied().map(super::Piece::vertex).collect();
    let n = p.len();
    let chain = (0..n)
        .map(|k| super::Piece::segment(p[k], p[(k + 1) % n]))
        .collect();
    let unit = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    Trim::from_pieces(chain, unit, [0.0; 2], periods, Caps::READ.pieces).unwrap()
}

/// **A closed chart's seam is no edge**: a point and an outline slid
/// together round a chart closed in one channel or both, wherever its seams
/// then fall, read as they do away from them, as a query and as a ring's
/// start. The slides put the point on each seam, a float and half a band to
/// either side, and on the corner of both. The chart runs at one speed a
/// channel, so nothing else tells one slide from another. One outline is
/// longer than a period, and one stands within a hundredth of a period of
/// its own next copy.
///
/// *Breaks if* a window is clipped at a closed channel's seam.
#[test]
fn a_point_on_a_closed_charts_seam_reads_as_it_does_off_it() {
    let b = band();
    let cells = bezier_cells(&ruled(&[(0.0, 0.0), (1.0, 0.0)])).unwrap();
    let square = |lo: f64, hi: f64| vec![[lo, 0.3], [hi, 0.3], [hi, 0.7], [lo, 0.7]];
    let shelves = vec![
        [0.1, 0.1],
        [1.4, 0.1],
        [1.4, 0.8],
        [0.7, 0.8],
        [0.7, 0.4],
        [0.1, 0.4],
    ];
    // One metre per unit of `v`, two per unit of `u`.
    let near = 0.3 + 0.5 * b.escalate();
    let cases = [
        ("inside", square(0.3, 0.7), [0.5, 0.5], "In"),
        ("outside", square(0.3, 0.7), [0.8, 0.5], "Out"),
        ("in the band", square(0.3, 0.7), [0.5, near], "Near"),
        ("in a wide one", square(0.005, 0.995), [0.5, 0.5], "In"),
        ("over the shelf", shelves.clone(), [0.5, 0.6], "Out"),
        ("on the shelf's lap", shelves, [0.2, 0.6], "In"),
    ];
    let name = |side: &Side| match side {
        Side::In => "In",
        Side::Out => "Out",
        Side::Near(_) => "Near",
    };
    let half = 0.5 * b.escalate();
    for (what, outline, q, want) in &cases {
        for closed in [[true, false], [false, true], [true, true]] {
            // The longer outline laps itself where only `v` closes.
            if *what == "on the shelf's lap" && !closed[0] {
                continue;
            }
            let slides = |k: usize| -> Vec<f64> {
                if !closed[k] {
                    return vec![0.0];
                }
                let on = [0.0, 1.0].map(|seam| seam - q[k]);
                let by = [0.0, half, -half, 1e-16, -1e-16, 0.03];
                // On a chart closed both ways, the seams and half a band
                // past them alone: the slides multiply.
                let by = &by[..if closed == [true, true] { 2 } else { 6 }];
                (on.into_iter())
                    .flat_map(|s| by.iter().map(move |b| s + b))
                    .chain([0.0])
                    .collect()
            };
            for du in slides(0) {
                for dv in slides(1) {
                    let moved: Vec<_> = outline.iter().map(|p| [p[0] + du, p[1] + dv]).collect();
                    let trim = stated(&moved, closed.map(|c| c.then_some(1.0)));
                    let at = super::Rect::point(q[0] + du, q[1] + dv);
                    let slid = format!("{what}, closed {closed:?}, slid ({du:e}, {dv:e})");
                    let ring = trim.ring_shift(&cells, (at, None), b);
                    let placed = match ring {
                        Ok(_) => "In",
                        Err(RingMiss::NoShift) => "Out",
                        Err(RingMiss::Undecided(ChainSideUnread::InBand(_))) => "Near",
                        Err(_) => "refused",
                    };
                    assert_eq!(placed, *want, "{slid}, as a ring's start: {ring:?}");
                    // A chart closed both ways has more copies of a point
                    // than one reading takes.
                    if closed != [true, true] {
                        let side = trim.place(&cells, at, b);
                        assert_eq!(name(&side), *want, "{slid}: {side:?}");
                    }
                }
            }
        }
    }
}

/// **A window over a seam is metered by the cells on both sides of it.**
/// The chart crawls along `v` just past its seam, where the outline's side
/// stands a tenth of the band from the point, along the chart, and runs a
/// metre a half period before the seam.
///
/// *Breaks if* the part of a window past a seam is read from the cells
/// before it, or not read.
#[test]
fn a_window_over_a_seam_reads_the_slower_side() {
    let b = band();
    let crawl = b.escalate();
    let cells = bezier_cells(&ruled(&[(0.0, 0.0), (crawl, 0.0), (1.0, 0.0)])).unwrap();
    let past = stated(
        &[[0.2, 1.05], [0.8, 1.05], [0.8, 1.4], [0.2, 1.4]],
        [None, Some(1.0)],
    );
    let side = past.place(&cells, super::Rect::point(0.5, 1.0 - 1e-12), b);
    assert!(matches!(side, Side::Near(_)), "{side:?}");
}

/// **A window with no arm on one side of a seam has none**: the chart's
/// last third before its seam has no length, and the point, just past the
/// seam, is a third of the zero band along the chart from the outline's
/// side, which stands in that third.
///
/// *Breaks if* a part of a window that has no arm is passed over for the
/// others.
#[test]
fn a_window_with_no_arm_past_a_seam_has_none() {
    let b = band();
    let cells = bezier_cells(&ruled(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (2.0, 0.0)])).unwrap();
    let before = stated(
        &[[0.2, 0.8], [0.8, 0.8], [0.8, 0.999], [0.2, 0.999]],
        [None, Some(1.0)],
    );
    // Six metres per unit of `v` in the first third.
    let past = b.zero() / 18.0;
    let side = before.place(&cells, super::Rect::point(0.5, past), b);
    assert!(
        matches!(
            side,
            Side::Near(ChainSideUnread::Stopped(ChainSideStop::NoWindow))
        ),
        "{side:?}"
    );
}

/// **A seam where the chart's speed changes reads as a knot where it
/// does**: a window over either is metered at the slower side's speed. The
/// chart runs along `v` at three metres a unit up to `v = ½` and at one
/// from there to its seam, and the outline stands in the slow half with a
/// side on the knot or on the seam. A point on the fast side is in the band
/// until it clears it at the slow speed.
///
/// *Breaks if* a window is clipped at the seam, or is metered on one side
/// of it.
#[test]
fn a_seam_reads_as_a_knot_where_the_speed_changes() {
    let b = band();
    let cells = bezier_cells(&ruled(&[(0.0, 0.0), (1.5, 0.0), (2.0, 0.0)])).unwrap();
    let outline = |lo: f64, hi: f64| {
        stated(
            &[[0.2, lo], [0.8, lo], [0.8, hi], [0.2, hi]],
            [None, Some(1.0)],
        )
    };
    let (knot, seam) = (outline(0.5, 0.8), outline(0.7, 1.0));
    for (bands, near) in [(0.5, true), (1.1, true), (2.9, true), (3.1, false)] {
        let off = bands * b.escalate() / 3.0;
        for (what, side) in [
            (
                "the knot",
                knot.place(&cells, super::Rect::point(0.5, 0.5 - off), b),
            ),
            (
                "the seam",
                seam.place(&cells, super::Rect::point(0.5, off), b),
            ),
        ] {
            let read = match side {
                Side::Near(ChainSideUnread::InBand(_)) => near,
                Side::Out => !near,
                _ => false,
            };
            assert!(read, "{bands} bands from {what}: {side:?}");
        }
    }
}

/// **A closed channel's seam opens beside a collapsed end**: on a chart
/// that is a point at `v = 1`, closed in `u`, a point on the seam is placed
/// a twentieth of the chart short of that end, and `v`'s own end still
/// clips.
#[test]
fn a_point_on_the_seam_is_placed_up_to_a_collapsed_end() {
    let b = band();
    let kv = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.5, 1.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(0.5, 1.0, 0.0),
    ];
    let point = NurbsSurface::new(kv(), kv(), control, vec![1.0; 4]).unwrap();
    let cells = bezier_cells(&point).unwrap();
    let trim = stated(
        &[[0.6, 0.1], [1.4, 0.1], [1.4, 1.0], [0.6, 1.0]],
        [Some(1.0), None],
    );
    for v in [0.5, 0.9, 0.95] {
        for u in [0.0, 1.0] {
            let side = trim.place(&cells, super::Rect::point(u, v), b);
            assert!(matches!(side, Side::In), "({u}, {v}): {side:?}");
        }
    }
    let end = trim.place(&cells, super::Rect::point(1.0, 1.0), b);
    assert!(matches!(end, Side::Near(_)), "{end:?}");
}

/// **A ring is placed by its whole first node, not by that node's
/// middle** ([`Trim::ring_shift`]). Against the square `[0.2, 0.8]²`: a
/// node a rounding wide inside it stays, and one outside has no place; one
/// `0.3` wide, its middle inside and its low end out, is undecided. Red
/// where the box is read at its middle, and where a node's own width is
/// taken for the window it is read in, which leaves the first undecided.
#[test]
fn a_spline_ring_is_placed_by_its_first_nodes_whole_box() {
    use crate::pcurves::RingMiss;
    use geom_core::{Interval, Real};
    let b = band();
    let cells = bezier_cells(&ruled(&[(0.0, 0.0), (1.0, 0.0)])).unwrap();
    let p = [[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]].map(super::Piece::vertex);
    let square = (0..4)
        .map(|k| super::Piece::segment(p[k], p[(k + 1) % 4]))
        .collect();
    let unit = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let trim =
        Trim::from_pieces(square, unit, [0.0, 0.0], [None, None], Caps::READ.pieces).unwrap();
    let placed = |(lo, hi): (f64, f64)| {
        let node = [
            Interval::from_bounds(lo, hi),
            Interval::from_bounds(0.5, 0.5),
            Interval::one(),
        ];
        let start = super::Piece::segment(node, super::Piece::vertex([0.5, 0.5]));
        trim.ring_shift(&cells, (start.start_box().unwrap(), None), b)
            .map(|shift| shift.deck.u)
    };
    assert_eq!(placed((0.3, 0.3 + 1e-15)), Ok(0), "inside");
    assert_eq!(
        placed((0.1, 0.1 + 1e-15)),
        Err(RingMiss::NoShift),
        "outside"
    );
    assert!(
        matches!(placed((0.15, 0.45)), Err(RingMiss::Undecided(_))),
        "across the edge: {:?}",
        placed((0.15, 0.45))
    );
}

/// **A query of a trim leaves its side on the record, once**: a point in
/// the square, one out of it, and one in the band of its edge, which
/// leaves the question's one escalation.
#[test]
fn a_trims_query_leaves_its_side_once_on_the_record() {
    use geom_core::Sign;
    let b = band();
    let cells = bezier_cells(&ruled(&[(0.0, 0.0), (1.0, 0.0)])).unwrap();
    let p = [[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]].map(super::Piece::vertex);
    let square = (0..4)
        .map(|k| super::Piece::segment(p[k], p[(k + 1) % 4]))
        .collect();
    let unit = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let trim =
        Trim::from_pieces(square, unit, [0.0, 0.0], [None, None], Caps::READ.pieces).unwrap();
    let read = |u: f64, v: f64| {
        let bracket = geom_core::k_stats::Bracket::open();
        let side = trim.place(&cells, super::Rect::point(u, v), b);
        let log = bracket.finish();
        let held: Vec<_> = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
        let raised: Vec<_> = log.escalations.iter().map(|e| e.source.predicate).collect();
        (side, held, raised)
    };
    let name = SplineTrimRead::Side.erased();
    let (side, held, raised) = read(0.45, 0.37);
    assert!(matches!(side, Side::In), "{side:?}");
    assert_eq!((held, raised), (vec![(name, Sign::Negative)], vec![]));
    let (side, held, raised) = read(0.1, 0.37);
    assert!(matches!(side, Side::Out), "{side:?}");
    assert_eq!((held, raised), (vec![(name, Sign::Positive)], vec![]));
    // The chart runs two metres for each unit of `u`: half the band.
    let (side, held, raised) = read(0.2 + 0.25 * b.escalate(), 0.37);
    assert!(
        matches!(side, Side::Near(ChainSideUnread::InBand(_))),
        "{side:?}"
    );
    assert_eq!((held, raised), (vec![], vec![name]));
}

/// **A trim's step in band leaves the record where something decided past
/// it**: a window's way out, at a wider window's, on a chart a few hundred
/// bands long; and a copy of the query, half a band above one shelf
/// of an outline longer than a period, at the copy a period on, which is
/// inside.
#[test]
fn a_trims_step_in_band_is_decided_past() {
    let b = band();
    let unit = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let trim = |corners: &[[f64; 2]], period: Option<f64>| {
        let p: Vec<_> = corners.iter().copied().map(super::Piece::vertex).collect();
        let n = p.len();
        let chain = (0..n)
            .map(|k| super::Piece::segment(p[k], p[(k + 1) % n]))
            .collect();
        Trim::from_pieces(chain, unit, [0.0; 2], [period, None], Caps::READ.pieces).unwrap()
    };
    let read = |trim: &Trim<f64>, cells: &[super::Patch<f64>], (u, v): (f64, f64)| {
        let bracket = geom_core::k_stats::Bracket::open();
        let side = trim.place(cells, super::Rect::point(u, v), b);
        let log = bracket.finish();
        assert!(matches!(side, Side::In), "{side:?}");
        assert_eq!((log.verdicts.len(), log.escalations.len()), (1, 0));
    };

    // The narrowest window is a five hundred and twelfth of the domain round the
    // query: three quarters of the band long in `v`, and the next twice that.
    let short = 0.75 * 512.0 * b.escalate();
    let cells = bezier_cells(&ruled(&[(0.0, 0.0), (short, 0.0)])).unwrap();
    let square = trim(&[[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]], None);
    read(&square, &cells, (0.5, 0.5));

    let cells = bezier_cells(&ruled(&[(0.0, 0.0), (1.0, 0.0)])).unwrap();
    let shelves = trim(
        &[
            [0.1, 0.1],
            [1.4, 0.1],
            [1.4, 0.8],
            [0.7, 0.8],
            [0.7, 0.4],
            [0.1, 0.4],
        ],
        Some(1.0),
    );
    // One metre per unit of `v`.
    read(&shelves, &cells, (0.2, 0.4 + 0.5 * b.escalate()));
}

/// **A point's window reads the cells beside the point, and not a share of the
/// chart's**: one of a net's 199 at a cell's middle and two at a knot, whether
/// the point is in the trim or outside it.
///
/// Red where the widest window is tried first: it reads twenty-five.
#[test]
fn a_points_window_reads_the_cells_beside_it() {
    let rows: Vec<_> = (0..200).map(|k| (f64::from(k) / 199.0, 0.0)).collect();
    let chart = ruled(&rows);
    let (body, face) = sheet(&chart, &rect((0.1, 0.9), (0.1, 0.9)));
    let bands = ChartBands {
        chart: band(),
        clear: None,
    };
    let cell = |k: f64| k / 199.0;
    for (v, want, cells) in [
        (cell(99.5), ChartSide::In, 1),
        (cell(100.0), ChartSide::In, 2),
        (cell(5.5), ChartSide::Out, 1),
    ] {
        let read = || spline_chart_placement(&body, face, (0.5, v), bands);
        let (got, read) = crate::spline_trim::probe::cells_read_by(read);
        assert_eq!((got, read), (want, cells), "at v = {v}");
    }
}

/// A flat strip `u ∈ [0, 1]`, two metres across, on the `v` domain `[0, long]`
/// of `n` even cells at a metre for each unit, of degree `p` in `v`.
fn even_strip(n: usize, long: f64, p: usize) -> NurbsSurface<f64> {
    let mut kv = vec![0.0; p + 1];
    kv.extend((1..n).map(|i| long * (i as f64 / n as f64)));
    kv.extend(vec![long; p + 1]);
    // The Greville places, so that `y` is `v`.
    let y: Vec<_> = (0..n + p)
        .map(|i| kv[i + 1..=i + p].iter().sum::<f64>() / p as f64)
        .collect();
    let control = [-1.0, 1.0]
        .into_iter()
        .flat_map(|x| y.iter().map(move |&y| Point3::new(x, y, 0.0)))
        .collect();
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(kv, p).unwrap(),
        control,
        vec![1.0; 2 * (n + p)],
    )
    .unwrap()
}

/// The trim from `[lo, lo·long]` to `[hi, hi·long]` of such a strip, closed in
/// `u` where `period` says.
fn strip_trim<S: geom_core::Decide<Value = S>>(
    (lo, hi): (f64, f64),
    long: f64,
    period: Option<f64>,
) -> Trim<S> {
    let p =
        [(lo, lo), (hi, lo), (hi, hi), (lo, hi)].map(|(u, v)| super::Piece::vertex([u, v * long]));
    let chain = (0..4)
        .map(|k| super::Piece::segment(p[k], p[(k + 1) % 4]))
        .collect();
    let domain = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, long),
    };
    let origin = [S::from_f64(0.0); 2];
    let periods = [period.map(S::from_f64), None];
    Trim::from_pieces(chain, domain, origin, periods, Caps::READ.pieces).unwrap()
}

/// The arms of a strip of 256 cells over `[0, 0.7]`, at `S`, over windows that
/// end one ulp and two past a knot: two metres and one for each unit, to a
/// thousandth.
fn slivers_read_as_their_cell<S: geom_core::Decide<Value = S>>(chart: &NurbsSurface<S>) {
    let cells = bezier_cells(chart).unwrap();
    for k in 60..90 {
        let knot = 0.7 * (f64::from(k) / 256.0);
        for past in [knot.next_up(), knot.next_up().next_up()] {
            let window = super::Rect {
                u: (0.4, 0.6),
                v: (knot - 1e-3, past),
            };
            let arms = crate::spline_trim::window_arms(&cells, window, band());
            let (u, v) = arms.unwrap_or_else(|e| panic!("no arms past knot {k}: {e:?}"));
            for (arm, want) in [(u.get(), 2.0), (v.get(), 1.0)] {
                let off = (arm - S::from_f64(want)).abs();
                let off = off.structure_ends().unwrap().hi();
                assert!(off < 1e-3 * want, "past knot {k}: {arm:?} of {want}");
            }
        }
    }
}

/// **A window that ends an ulp past a knot reads the next cell's speed, and
/// not its rounding.** Red where a part is cut as thin as the window leaves
/// it: the difference of two control points an ulp apart gives an arm of
/// nothing at `f64`, and one in band at `Interval`.
#[test]
fn a_window_an_ulp_past_a_knot_reads_the_cells_speed() {
    for degree in [1, 2] {
        let chart = even_strip(256, 0.7, degree);
        slivers_read_as_their_cell(&chart);
        slivers_read_as_their_cell(&chart.fixture_at(lift));
    }
}

/// The middle of each cell of [`slivers_read_as_their_cell`]'s strip, well
/// inside the trim, is placed there.
fn middles_are_inside<S: geom_core::Decide<Value = S>>(chart: &NurbsSurface<S>) {
    let cells = bezier_cells(chart).unwrap();
    let trim = strip_trim::<S>((0.1, 0.9), 0.7, None);
    for k in 51..111 {
        let v = 0.7 * ((f64::from(k) + 0.5) / 256.0);
        let side = trim.place(&cells, super::Rect::point(0.37, v), band());
        assert!(matches!(side, Side::In), "the middle of cell {k}: {side:?}");
    }
}

/// **A cell's middle is placed where its narrowest window ends at a knot but
/// for rounding.** Red where a window with no arms ends the search and a part
/// is cut as thin as the window leaves it; each alone places them all.
#[test]
fn a_cells_middle_is_placed_though_its_window_ends_at_a_knot() {
    for degree in [1, 2] {
        let chart = even_strip(256, 0.7, degree);
        middles_are_inside(&chart);
        middles_are_inside(&chart.fixture_at(lift));
    }
}

/// **A small cell beside an end of the chart that is a point is placed**: on a
/// flat triangle whose side `v = 0` or `v = 1` is its corner, a cell of 2⁻¹²
/// of the domain, that far off the corner, at fine bands.
///
/// Red where the part a window takes is widened by a share of the chart's
/// cell: it then reaches the corner, where the chart has no arm.
#[test]
fn a_small_cell_beside_a_pole_is_placed() {
    let trim = strip_trim::<f64>((0.1, 0.9), 1.0, None);
    let kv = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let (tip, a, b) = (
        Point3::new(0.5, 1.0, 0.0),
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
    );
    let s = 1.0 / 4096.0;
    for (net, v) in [
        (vec![tip, a, tip, b], (s, 2.0 * s)),
        (vec![a, tip, b, tip], (1.0 - 2.0 * s, 1.0 - s)),
    ] {
        let cells = bezier_cells(&NurbsSurface::new(kv(), kv(), net, vec![1.0; 4]).unwrap());
        let q = super::Rect {
            u: (0.5, 0.5 + s),
            v,
        };
        for eps in [1e-10, 1e-11, 1.37e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let side = trim.place(cells.as_ref().unwrap(), q, band);
            assert!(matches!(side, Side::Out), "v {v:?}, ε {eps:e}: {side:?}");
        }
    }
}

/// **A point on a closed channel's seam reads the cell on each side of it**,
/// in one window, and is placed. Red where the seam is a way out of the
/// window, and where a wider window is tried.
#[test]
fn a_point_on_a_seam_reads_the_cell_on_each_side() {
    let cells = bezier_cells(&even_strip(199, 1.0, 1)).unwrap();
    let trim = strip_trim::<f64>((0.1, 0.9), 1.0, Some(1.0));
    for u in [0.0, 0.1 * band().escalate()] {
        let q = super::Rect::point(u, 100.5 / 199.0);
        let read = || trim.place(&cells, q, band());
        let (side, read) = crate::spline_trim::probe::cells_read_by(read);
        assert!(matches!(side, Side::Out), "{side:?}");
        assert_eq!(read, 2, "at u = {u:e}");
    }
}

/// **A query off the chart is undecided on the arm in band its wider
/// window met**, and not on having no window: the widest window round it
/// reaches the chart, where the `u` arm is half a band long, and no narrower
/// one does.
#[test]
fn a_query_off_the_chart_keeps_the_arm_its_wider_window_met() {
    let b = band();
    let kv = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    // A trapezoid as wide at `v = 1` as half the band.
    let half = 0.25 * b.escalate();
    let control = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.5 - half, 1.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(0.5 + half, 1.0, 0.0),
    ];
    let chart = NurbsSurface::new(kv(), kv(), control, vec![1.0; 4]).unwrap();
    let cells = bezier_cells(&chart).unwrap();
    let unit = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let p = [[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]].map(super::Piece::vertex);
    let square = (0..4)
        .map(|k| super::Piece::segment(p[k], p[(k + 1) % 4]))
        .collect();
    let trim = Trim::from_pieces(square, unit, [0.0; 2], [None, None], Caps::READ.pieces).unwrap();
    let read = |v: f64| {
        let bracket = geom_core::k_stats::Bracket::open();
        let side = trim.place(&cells, super::Rect::point(0.5, v), b);
        (side, bracket.finish().escalations.len())
    };
    // Windows a sixteenth and a thirty-second of the domain round it.
    let (side, raised) = read(1.0 + 3.0 / 64.0);
    assert!(
        matches!(side, Side::Near(ChainSideUnread::InBand(_))),
        "{side:?}"
    );
    assert_eq!(raised, 1);
    let (side, raised) = read(1.5);
    assert!(
        matches!(
            side,
            Side::Near(ChainSideUnread::Stopped(ChainSideStop::NoWindow))
        ),
        "no window reaches the chart: {side:?}"
    );
    assert_eq!(raised, 0);
}

/// **A trim whose ring is undecided says so on the record**
/// ([`Trim::with_rings`]): a ring starting on the outer loop's edge, one
/// starting in band of it, and one starting off the chart, where the
/// reading meets no margin, each leave one escalation.
#[test]
fn a_trims_undecided_ring_is_on_the_record() {
    let b = band();
    let cells = bezier_cells(&ruled(&[(0.0, 0.0), (1.0, 0.0)])).unwrap();
    let square = |lo: f64, hi: f64| {
        let p = [[lo, 0.4], [hi, 0.4], [hi, 0.6], [lo, 0.6]].map(super::Piece::vertex);
        (0..4)
            .map(|k| super::Piece::segment(p[k], p[(k + 1) % 4]))
            .collect::<Vec<_>>()
    };
    let unit = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let raised = |start: f64| {
        let outer = super::Piece::vertex;
        let p = [[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]].map(outer);
        let outer = (0..4)
            .map(|k| super::Piece::segment(p[k], p[(k + 1) % 4]))
            .collect();
        let trim =
            Trim::from_pieces(outer, unit, [0.0, 0.0], [None, None], Caps::READ.pieces).unwrap();
        let bracket = geom_core::k_stats::Bracket::open();
        let placed = trim
            .with_rings(
                &cells,
                vec![crate::spline_trim::Chain::stated(square(start, 0.5))],
                b,
            )
            .is_some();
        (placed, bracket.finish().escalations.len())
    };
    assert_eq!(raised(0.3), (true, 0), "inside");
    assert_eq!(raised(0.2), (false, 1), "on the edge");
    // Off the chart no window is read, so no margin is met: the ring's own
    // unread clearance is what the record holds.
    assert_eq!(raised(5.0), (false, 1), "off the chart");
    assert_eq!(
        raised(0.2 + 0.25 * b.escalate()),
        (false, 1),
        "in band of it"
    );
}

/// **A spline chain's shared node is placed once through the halving**,
/// as an analytic chain's is (`pcurves_rings`' row): two rational arcs
/// whose nodes have width, closed on each other.
#[test]
fn a_spline_chains_shared_node_is_placed_once_through_the_halving() {
    use crate::chain_parity::ChainPiece;
    use geom_core::Interval;
    let node = |u: f64, v: f64, w: f64| {
        [u * w, v * w, w].map(|x| Interval::from_bounds(x - 1e-3, x + 1e-3))
    };
    let (a, b) = (node(0.2, 0.5, 1.0), node(0.8, 0.5, 1.3));
    let arc = |from, over, to| super::Piece {
        net: vec![from, over, to],
    };
    let mut chain = vec![
        arc(a, node(0.5, 0.9, 0.7), b),
        arc(b, node(0.5, 0.1, 0.7), a),
    ];
    for halving in 0..5 {
        for i in 0..chain.len() {
            let ends = |k: usize| ChainPiece::<f64>::ends(&chain[k % chain.len()]);
            let (end, start) = (ends(i).1, ends(i + 1).0);
            assert_eq!(
                end.map(f64::to_bits),
                start.map(f64::to_bits),
                "{halving} halvings, piece {i}: {end:?} against {start:?}"
            );
        }
        chain = chain
            .iter()
            .flat_map(|p| <[_; 2]>::from(p.halves()))
            .collect();
    }
}

/// **A piece no wider than a query it meets stops the parity**
/// ([`crate::chain_parity::ray_parity_as`]): a query of some size (a
/// cell's box) meeting a piece whose box is exactly the query's size
/// reads near, where halving the piece once would clear both halves and
/// read the query out. The piece is a quadratic arc whose control box
/// touches the query at a corner while the arc keeps away from it, and
/// the query is cut to the piece's box, so the two sizes agree bit for
/// bit. A stop that took only a box strictly
/// narrower than the query (`<` for `<=`) reads this query out.
#[test]
fn a_piece_exactly_the_querys_size_that_meets_it_keeps_it_near() {
    let b = band();
    let chart = ruled(&[(0.0, 0.0), (1.0, 0.0)]);
    let cells = bezier_cells(&chart).unwrap();
    let vertex = |p: [f64; 2]| super::Piece::vertex(p);
    let arc = super::Piece {
        net: vec![
            vertex([0.875, 0.625]),
            vertex([0.625, 0.625]),
            vertex([0.625, 0.875]),
        ],
    };
    let close = [[0.625, 0.875], [0.9375, 0.9375], [0.875, 0.625]];
    let mut chain = vec![arc.clone()];
    chain.extend((0..2).map(|k| super::Piece::segment(vertex(close[k]), vertex(close[k + 1]))));
    let unit = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let trim = Trim::from_pieces(chain, unit, [0.0, 0.0], [None, None], Caps::READ.pieces).unwrap();
    let boxed = arc.bbox().unwrap();
    let size = |(lo, hi): (f64, f64)| hi - lo;
    let query = super::Rect {
        u: (boxed.u.0 - size(boxed.u), boxed.u.0),
        v: (boxed.v.0 - size(boxed.v), boxed.v.0),
    };
    #[allow(clippy::float_cmp)] // the fixture's sizes agree bit for bit
    let exact = size(query.u) == size(boxed.u) && size(query.v) == size(boxed.v);
    assert!(
        exact,
        "the query is the arc's box's size: {query:?}, {boxed:?}"
    );
    let at = trim.place(&cells, query, b);
    assert!(
        matches!(
            at,
            Side::Near(ChainSideUnread::Stopped(ChainSideStop::Within))
        ),
        "a piece of exactly the query's size that meets it stops the reading: {at:?}"
    );
}

// ---- the interior arm's chart placement ----

/// **A meeting's chart point is placed by the trim on its own sheet**
/// ([`super::spline_chart_placement`]): on the twisted sheet, a chart
/// point inside the trim is in, one past it out, and one within the band
/// of it along the chart is given no side. On the hairpin, a meeting on
/// the upper half over the face's interior is out of a face on the lower
/// half, where its point in space reads in through the lower sheet.
#[test]
fn a_meetings_chart_point_is_placed_on_its_own_sheet() {
    let whole = |band| crate::spline_trim::ChartBands {
        chart: band,
        clear: None,
    };
    let b = band();
    let chart = twisted(0.6);
    let (body, face) = sheet(&chart, &rect((0.25, 0.75), (0.25, 0.75)));
    let at = |uv| spline_chart_placement(&body, face, uv, whole(b));
    assert!(at((0.5, 0.5)) == ChartSide::In, "inside the trim");
    assert!(at((0.9, 0.4)) == ChartSide::Out, "past the trim");
    let step = (b.zero() + b.escalate()) / 2.0;
    let near = at((0.75 + step, 0.5));
    assert!(
        matches!(near, ChartSide::Near(_) | ChartSide::Unread),
        "within the band of the trim along the chart: {near:?}"
    );

    let chart = hairpin();
    let (body, face) = sheet(&chart, &rect((0.1, 0.9), (1.0 / 14.0, 2.0 / 7.0)));
    assert_eq!(
        place(&body, face, chart.eval(0.5, 0.8)),
        CurvedPlacement::Trim(Some(FaceContainment::In)),
        "the upper-half point, in space, reads in through the lower sheet"
    );
    let upper = spline_chart_placement(&body, face, (0.5, 0.8), whole(b));
    assert!(
        upper == ChartSide::Out,
        "the upper-half meeting is out of the lower-half face: {upper:?}"
    );
    let lower = spline_chart_placement(&body, face, (0.5, 0.2), whole(b));
    assert!(
        lower == ChartSide::In,
        "the lower-half meeting under it is in: {lower:?}"
    );
}

/// **A spline face's trim reads past a placeholder, and past no other
/// rowless half**: the sheet with a null edge fanned into its outer
/// loop (`region::with_null_edge`, the sweep's crossing-vertex
/// scaffolding) places every point as the sheet without it does, its
/// lift past placeholders skipping the null edge's halves and lifting
/// the rest exactly as the bare sheet's, while the strict lift gaps at
/// a null half. What is no placeholder gaps under both lifts: a null
/// edge whose ends have parted (a straight segment would otherwise
/// close the gap unseen), a certified half with its row detached, and
/// a closed certified edge, whose halves start on one point.
#[test]
fn a_spline_trim_reads_past_a_placeholder_and_no_other_rowless_half() {
    use crate::pcurves::{Lift, LiftGap};
    let c = 0.6;
    let chart = twisted(c);
    let uv = rect((0.25, 0.75), (0.25, 0.75));
    let (plain, plain_face) = sheet(&chart, &uv);
    let (mut nulled, face) = sheet(&chart, &uv);
    crate::region::with_null_edge(&mut nulled, face);
    let outer = |body: &Body<f64>, face: FaceKey| body.get_face(face).unwrap().outer;
    let nulls: Vec<_> = nulled
        .edge_views()
        .filter(|e| e.curve().null_scaffold().is_some())
        .map(crate::live::EdgeView::key)
        .collect();
    let [null] = nulls[..] else {
        panic!("one null edge: {nulls:?}");
    };
    assert!(
        crate::null::is_placeholder(&nulled, null),
        "a fresh null edge is one point"
    );
    let halves_of = |body: &Body<f64>, e| {
        let d = body.get_edge(e).unwrap();
        [d.he_plus, d.he_minus]
    };
    let null_halves = halves_of(&nulled, null);

    let lifted = |body: &Body<f64>, face| -> Vec<_> {
        Lift::read_past_placeholders(body, outer(body, face))
            .unwrap()
            .into_iter()
            .map(|r| (r.half_edge, r.lift, r.image.eval(r.params().0)))
            .collect()
    };
    let (skipped, bare) = (lifted(&nulled, face), lifted(&plain, plain_face));
    assert_eq!(skipped.len(), bare.len(), "the null halves are left out");
    for ((_, lift, start), (_, bare_lift, bare_start)) in skipped.iter().zip(&bare) {
        assert_eq!(lift, bare_lift, "each row lifts as on the bare sheet");
        assert_eq!(
            (start.x, start.y),
            (bare_start.x, bare_start.y),
            "each row starts as on the bare sheet"
        );
    }
    let Err(LiftGap { half_edge }) = nulled.loop_lift(outer(&nulled, face)) else {
        panic!("the strict lift refuses the null edge");
    };
    assert!(
        null_halves.contains(&half_edge),
        "it gaps at a null half: {half_edge:?}"
    );
    for q in [
        chart.eval(0.5, 0.5),
        chart.eval(0.9, 0.4),
        chart.eval(0.3, 0.6),
    ] {
        let got = place(&nulled, face, q);
        assert!(
            matches!(got, CurvedPlacement::Trim(Some(_))),
            "the nulled sheet places {q:?}: {got:?}"
        );
        assert_eq!(
            got,
            place(&plain, plain_face, q),
            "as the bare sheet at {q:?}"
        );
    }

    // Each shape that is no placeholder gaps under both lifts, at one of
    // the halves named.
    let gaps_at = |body: &Body<f64>, lk, at: &[crate::HalfEdgeKey], what: &str| {
        for (lift, got) in [
            ("strict", body.loop_lift(lk).map(|_| ())),
            (
                "past placeholders",
                Lift::read_past_placeholders(body, lk).map(|_| ()),
            ),
        ] {
            let Err(LiftGap { half_edge }) = got else {
                panic!("{what}: the {lift} lift gaps, got {got:?}");
            };
            assert!(
                at.contains(&half_edge),
                "{what}: the {lift} lift gaps at {half_edge:?}"
            );
        }
    };
    let unread = |body: &Body<f64>, what: &str| {
        assert_eq!(
            place(body, face, chart.eval(0.5, 0.5)),
            CurvedPlacement::Trim(None),
            "{what} leaves the trim unread"
        );
    };

    // A null edge whose far end has parted from its near one.
    let mut parted = nulled.clone();
    let far = parted.get_half_edge(null_halves[1]).unwrap().start;
    let moved = parted.add_point(chart.eval(0.3, 0.3));
    parted.get_vertex_mut(far).unwrap().point = moved;
    assert!(
        !crate::null::is_placeholder(&parted, null),
        "a parted null edge is no placeholder"
    );
    gaps_at(
        &parted,
        outer(&parted, face),
        &null_halves,
        "a parted null edge",
    );
    unread(&parted, "a parted null edge");

    // A certified half with its row detached.
    let (dropped, _, _) = skipped[1];
    let mut torn = nulled.clone();
    torn.detach_pcurve(dropped).unwrap();
    gaps_at(
        &torn,
        outer(&torn, face),
        &[dropped],
        "a rowless certified half",
    );
    unread(&torn, "a rowless certified half");

    // A closed certified edge: a circle planted in a box's top face, one
    // edge whose halves both start on its one vertex, rowless on the
    // plane.
    let tol = Tol::witness();
    let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    let prism = crate::test_support_fixtures::prism_z::<f64>(&square, 0.0, 1.0, tol);
    let mut disc = prism.body;
    let crate::LoopBoundary::Cycle { first } = disc
        .get_loop(disc.get_face(prism.top_face).unwrap().outer)
        .unwrap()
        .boundary
    else {
        panic!("the top's outer loop is a cycle");
    };
    let planted = crate::test_support_fixtures::plant_disc_face(
        &mut disc,
        first,
        Point3::new(1.0, 1.0, 1.0),
        0.2,
        tol,
    );
    let circle = halves_of(&disc, planted.edge);
    assert!(
        disc.proven_edge(planted.edge).certified().is_some()
            && disc.get_half_edge(circle[0]).unwrap().start
                == disc.get_half_edge(circle[1]).unwrap().start,
        "the circle is certified and closes on its one vertex"
    );
    assert!(
        !crate::null::is_placeholder(&disc, planted.edge),
        "a closed certified edge is no placeholder"
    );
    gaps_at(&disc, planted.r#loop, &circle, "a closed certified edge");
}

/// The sheet `uv` on `chart` with a ring at the chart point `at` that
/// lifts to no row: a lone vertex, grown into one null edge where
/// `null` (the pierce pass's ring before its rows are minted). Returns
/// the body, the face and the ring.
fn sheet_with_a_point_ring(
    chart: &NurbsSurface<f64>,
    uv: &[(f64, f64)],
    (u, v): (f64, f64),
    null: bool,
) -> (Body<f64>, FaceKey, crate::LoopKey) {
    let (mut body, face) = sheet(chart, uv);
    let outer = body.get_face(face).unwrap().outer;
    let crate::entity::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
    else {
        unreachable!("the sheet's outer loop is a cycle")
    };
    let strut = body
        .mev_null(
            MevSite::Fan {
                he1: first,
                he2: first,
            },
            crate::construction::NewVertexSide::Above,
        )
        .unwrap();
    let ring = body.kemr(strut.he_plus, strut.he_minus).unwrap().ring;
    let point = body.add_point(chart.eval(u, v));
    body.get_vertex_mut(strut.vertex).unwrap().point = point;
    if null {
        let grown = body
            .mev_null(
                MevSite::Lone { r#loop: ring },
                crate::construction::NewVertexSide::Above,
            )
            .unwrap();
        assert!(
            crate::null::is_placeholder(&body, grown.edge),
            "the ring's one edge is a placeholder"
        );
    }
    (body, face, ring)
}

/// **A ring that lifts to no row is left out of the trim**: a lone
/// vertex, or one null edge, at an interior chart point. Its lift past
/// placeholders is empty, the trim reads its outer loop's alone, and the
/// trim places the ring's own chart point inside, as the bare sheet's
/// does. Beside the ring, and away from it, the face places every point
/// as the bare sheet does.
#[test]
fn a_ring_that_lifts_to_no_row_is_left_out_of_a_spline_trim() {
    let chart = twisted(0.6);
    let uv = rect((0.25, 0.75), (0.25, 0.75));
    let at = (0.4, 0.6);
    let (plain, plain_face) = sheet(&chart, &uv);
    let b = band();
    let cells = bezier_cells(&chart).unwrap();
    for null in [false, true] {
        let what = if null {
            "a null-edge ring"
        } else {
            "a lone-vertex ring"
        };
        let (ringed, face, ring) = sheet_with_a_point_ring(&chart, &uv, at, null);
        assert!(
            crate::pcurves::Lift::read_past_placeholders(&ringed, ring)
                .unwrap()
                .is_empty(),
            "{what} lifts to no row"
        );
        let Some(trim) = Trim::of(&ringed, face, &chart, &cells, Caps::READ.pieces, b) else {
            panic!("the sheet with {what} reads its trim");
        };
        let got = trim.place(&cells, super::Rect::point(at.0, at.1), b);
        assert!(
            matches!(got, Side::In),
            "the trim places {what}'s own point inside: {got:?}"
        );
        for q in [
            chart.eval(at.0 + 0.02, at.1),
            chart.eval(at.0, at.1 - 0.02),
            chart.eval(0.5, 0.5),
            chart.eval(0.9, 0.4),
            chart.eval(0.3, 0.6),
        ] {
            let got = place(&ringed, face, q);
            assert!(
                matches!(got, CurvedPlacement::Trim(Some(_))),
                "the sheet with {what} places {q:?}: {got:?}"
            );
            assert_eq!(
                got,
                place(&plain, plain_face, q),
                "{what}: as the bare sheet at {q:?}"
            );
        }
    }
}

/// **An outer loop that lifts to no row is not read**: the sheet whose
/// one-null-edge ring is named its outer loop and its rectangle its
/// ring reads no trim, where leaving the empty loop out would read the
/// rectangle as the outer loop.
#[test]
fn an_outer_loop_that_lifts_to_no_row_is_not_read() {
    let chart = twisted(0.6);
    let uv = rect((0.25, 0.75), (0.25, 0.75));
    let (mut body, face, ring) = sheet_with_a_point_ring(&chart, &uv, (0.4, 0.6), true);
    let record = body.get_face_mut(face).unwrap();
    let rectangle = record.outer;
    record.outer = ring;
    record.rings = vec![rectangle];
    let cells = bezier_cells(&chart).unwrap();
    assert!(
        Trim::of(&body, face, &chart, &cells, Caps::READ.pieces, band()).is_none(),
        "an outer loop that lifts to no row refuses the trim"
    );
}

/// **A placeholder at any joint of a face across a closed chart's seam,
/// outer loop and hole alike, is read past.** Each half of each loop in turn gets a null strut fanned
/// at its start (the seam-crossing joints among them); the trim lifts
/// every other half as the bare face does and places each probe point
/// as the bare face does.
#[test]
fn a_placeholder_at_each_joint_across_a_closed_charts_seam_reads_as_the_bare_face() {
    let chart = square_tube();
    let outer = [
        (0.9, 0.2),
        (1.0, 0.2),
        (1.1, 0.2),
        (1.1, 0.8),
        (1.0, 0.8),
        (0.9, 0.8),
    ];
    let hole = [(1.02, 0.4), (1.06, 0.4), (1.06, 0.6), (1.02, 0.6)];
    let probes = [
        (0.95, 0.5),
        (0.05, 0.5),
        (0.5, 0.5),
        (0.2, 0.5),
        (0.04, 0.5),
        (0.95, 0.3),
        (0.05, 0.3),
        (0.99, 0.21),
        (0.01, 0.79),
    ];
    for ring in [None, Some(&hole[..])] {
        let (bare, face) = holed_sheet(&chart, &outer, ring.as_slice());
        let loops: Vec<_> = bare.proven_face(face).loops().map(|(lk, ..)| lk).collect();
        let want: Vec<_> = probes
            .iter()
            .map(|&(u, v)| place(&bare, face, chart.eval(u, v)))
            .collect();
        let rows = |b: &Body<f64>, lk| -> Vec<_> {
            crate::pcurves::Lift::read_past_placeholders(b, lk)
                .unwrap()
                .into_iter()
                .map(|r| (r.half_edge, r.lift, r.image.eval(r.params().0)))
                .collect()
        };
        for &lk in &loops {
            for he in crate::pcurves::loop_rows(&bare, lk) {
                let mut nulled = bare.clone();
                nulled
                    .mev_null(
                        crate::construction::MevSite::Fan { he1: he, he2: he },
                        crate::construction::NewVertexSide::Above,
                    )
                    .unwrap();
                for &l in &loops {
                    let (got, base) = (rows(&nulled, l), rows(&bare, l));
                    assert_eq!(got.len(), base.len(), "ring {ring:?} at {he:?}");
                    for (g, b) in got.iter().zip(&base) {
                        assert_eq!(g.0, b.0, "same halves, same order at {he:?}");
                        assert_eq!(g.1, b.1, "same deck at {he:?}");
                        assert_eq!((g.2.x, g.2.y), (b.2.x, b.2.y), "same start at {he:?}");
                    }
                }
                for (&(u, v), w) in probes.iter().zip(&want) {
                    assert_eq!(
                        place(&nulled, face, chart.eval(u, v)),
                        *w,
                        "ring {ring:?}, placeholder at {he:?}: ({u}, {v})"
                    );
                }
            }
        }
    }
}

// ---- the cut, the trim and the band ----

/// The band of the `1e-12` row, which the trim's and the walk's rows read
/// at whatever the run's ε.
fn tight_band() -> Band {
    Band::new(1e-12, 1e-11).unwrap()
}

fn lift(x: f64) -> geom_core::Interval {
    <geom_core::Interval as geom_core::Real>::from_f64(x)
}

/// **At a dual the carrier walk is the `f64` one**: a chart whose every
/// stored scalar carries a tangent is cut into cells and walked without
/// its tangent (`value_view`, as `read_capped` reads it), and reads what
/// the same chart reads at `f64`, for a point on it, inside the band, in
/// the gap and clear of it. Red where the view keeps the tangent in what
/// it decides or folds it into the value.
#[test]
fn at_a_dual_the_carrier_walk_is_the_f64_one_across_the_band() {
    use geom_core::{Dual64, Real};
    let chart = NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        (0..4)
            .flat_map(|i| {
                let x = f64::from(i) * 0.7;
                [Point3::new(x, 0.0, 0.1), Point3::new(x, 1.0, 0.2 * x + 0.1)]
            })
            .collect(),
        vec![1.0, 1.25, 1.0, 1.25, 1.0, 1.25, 1.0, 1.25],
    )
    .unwrap();
    let dual = chart.fixture_at(Dual64::variable);
    let on_dual = dual.value_view();
    let (plain_cells, dual_cells) = (
        bezier_cells(&chart).unwrap(),
        bezier_cells(&on_dual).unwrap(),
    );
    let band = tight_band();
    let foot = chart.eval(0.3, 0.6);
    let mut kinds = std::collections::BTreeSet::new();
    for lift in [
        0.0,
        0.3 * band.zero(),
        0.5 * (band.zero() + band.escalate()),
        1e-3,
    ] {
        let q = foot + Vec3::new(0.0, 0.0, lift);
        let at_f64 = super::carrier_walk(
            &chart,
            &plain_cells,
            q,
            band,
            Caps::READ,
            super::Tried::default(),
            |_| Side::In,
        );
        let at_dual = super::carrier_walk(
            &on_dual,
            &dual_cells,
            q.map(Dual64::variable).map(Real::without_tangent),
            band,
            Caps::READ,
            super::Tried::default(),
            |_| Side::In,
        );
        let f = format!("{at_f64:?}");
        assert_eq!(
            f,
            format!("{at_dual:?}"),
            "lift {lift}: the dual walks what f64 walks"
        );
        kinds.insert(f.split('(').next().unwrap_or_default().to_owned());
    }
    assert!(
        kinds.len() >= 2,
        "the lifts read more than one way: {kinds:?}"
    );
}

/// The far channel's rises of [`FarSheet::image`], on a `2⁻²⁰` grid so
/// that the start plus each is exact at every start the rows place it at.
const FAR_RISE: [f64; 4] = [
    576_717.0 / 1_048_576.0,
    1_017_119.0 / 1_048_576.0,
    650_117.0 / 1_048_576.0,
    1_047_527.0 / 1_048_576.0,
];

/// **The far rows' sheet**: a flat chart `1e3` m across on the knot
/// domain `[0, 1]` in one channel and `[start, start + 2]` in the other
/// (`far`: `0` for `u`, `1` for `v`), so a unit of the far channel is
/// 500 m.
struct FarSheet {
    chart: NurbsSurface<f64>,
    start: f64,
    far: usize,
}

impl FarSheet {
    fn new(start: f64, far: usize) -> Self {
        let unit = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let wide = KnotVector::clamped(vec![start, start, start + 2.0, start + 2.0], 1).unwrap();
        let (ku, kv) = if far == 1 { (unit, wide) } else { (wide, unit) };
        let a = 1e3;
        let chart = NurbsSurface::new(
            ku,
            kv,
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.0, a, 0.0),
                Point3::new(a, 0.0, 0.0),
                Point3::new(a, a, 0.0),
            ],
            vec![1.0; 4],
        )
        .unwrap();
        Self { chart, start, far }
    }

    /// `(near, along)` in the chart's `(u, v)` order.
    fn rel(&self, near: f64, along: f64) -> [f64; 2] {
        if self.far == 1 {
            [near, along]
        } else {
            [along, near]
        }
    }

    /// The chart point `along` past the start in the far channel.
    fn at(&self, near: f64, along: f64) -> [f64; 2] {
        self.rel(near, self.start + along)
    }

    fn domain(&self) -> super::Rect {
        let ([u0, v0], [u1, v1]) = (self.at(0.0, 0.0), self.at(1.0, 2.0));
        super::Rect {
            u: (u0, u1),
            v: (v0, v1),
        }
    }

    /// **The image the rows trim by**: a rational quadratic across the far
    /// channel, its near coordinates `0.2` to `0.8` and its far ones the
    /// start plus `2·FAR_RISE`, its weights not dyadic and three decades
    /// apart.
    fn image(&self) -> geom::NurbsCurve2<f64> {
        geom::NurbsCurve2::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
            (0..4)
                .map(|i| {
                    let [u, v] = self.at(0.2 + 0.2 * i as f64, 2.0 * FAR_RISE[i]);
                    Point2::new(u, v)
                })
                .collect(),
            vec![0.3, 31.7, 0.07, 68.9],
        )
        .unwrap()
    }

    /// The trim `image`'s pieces bound, cut about the domain's start and
    /// closed through `(0.8, ¼)` and `(0.2, ¼)` past it.
    fn trim<S: geom_core::Decide<Value = S>>(
        &self,
        image: &geom::NurbsCurve2<S>,
        lift: impl Fn(f64) -> S,
    ) -> Trim<S> {
        use super::{Piece, bezier_pieces};
        let origin = self.at(0.0, 0.0).map(&lift);
        let mut run = bezier_pieces(image, 0.0, 1.0, origin).unwrap();
        let v = |near: f64, along: f64| {
            let [u, v] = self.rel(near, along);
            [lift(u), lift(v), lift(1.0)]
        };
        run.push(Piece::segment(run.last().unwrap().last(), v(0.8, 0.25)));
        run.push(Piece::segment(v(0.8, 0.25), v(0.2, 0.25)));
        run.push(Piece::segment(v(0.2, 0.25), run[0].first()));
        Trim::from_pieces(run, self.domain(), origin, [None, None], Caps::READ.pieces).unwrap()
    }
}

/// **A far trim reads as the same trim wherever its domain lies**
/// ([`Trim::place`]): [`FarSheet`]'s image, posed on knot domains that
/// start at −1, 999 and 2²⁹ − 1, along `v` and along `u`, is the same
/// curve about its start at each (its far coordinates sit exactly above
/// every start, and its weights are not dyadic), and each query is the
/// same point about its start: beside the curve on a grid of the far
/// channel as fine as that start's coordinates hold exactly (`2⁻⁴²` at
/// 999, `2⁻²³` at 2²⁹ − 1), so a grid step is about the rounding a move by
/// that start would leave. Every query reads the same side at every start.
/// Cut in absolute chart coordinates, or weighted before it is moved, the
/// image's far coordinates round at the start's own size, and queries a
/// grid step beside the curve change sides, at each of the two far starts.
#[test]
fn a_far_trim_reads_as_the_same_trim_wherever_its_domain_lies() {
    for far in [1, 0] {
        let about = FarSheet::new(0.0, far).image();
        let read = |start: f64, grid: f64| -> Vec<String> {
            let sheet = FarSheet::new(start, far);
            let trim = sheet.trim(&sheet.image(), |x| x);
            let cells = bezier_cells(&sheet.chart).unwrap();
            let mut out = Vec::new();
            for i in 0..10 {
                let p = about.eval((f64::from(i) + 0.5) / 10.0);
                let [near, along] = sheet.rel(p.x, p.y);
                let [near, along] = [near, along].map(|x| (x / grid).round() * grid);
                for j in -2..=2 {
                    let [u, v] = sheet.at(near, along + f64::from(j) * grid);
                    let side = trim.place(&cells, super::Rect::point(u, v), tight_band());
                    let side = format!("{side:?}");
                    out.push(side.split('(').next().unwrap_or_default().to_owned());
                }
            }
            out
        };
        // Each start's grid is as fine as its far coordinates hold exactly.
        for (start, grid) in [(999.0, 2f64.powi(-42)), (536_870_911.0, 2f64.powi(-23))] {
            let base = read(-1.0, grid);
            assert!(
                base.iter().any(|s| s == "In") && base.iter().any(|s| s == "Out"),
                "far channel {far}: the queries read both sides: {base:?}"
            );
            assert_eq!(
                read(start, grid),
                base,
                "far channel {far}: the trim starting at {start} reads otherwise than at −1"
            );
        }
    }
}

/// **A point on a rational sheet out in the box is not read off its
/// carrier** ([`super::carrier_walk`], every cell and foot placed in): a
/// knotted rational chart 1 to 2000 m across, placed up to 1000 m out,
/// weights three decades apart, whose `v = 0` row is the straight line
/// `y = o₁, z = o₂`. Points on that line, inside the row's span, are on
/// the chart, and at ε `1e-12` and `1e-9` none reads `OffCarrier`.
#[test]
fn a_point_on_a_rational_sheet_out_in_the_box_is_not_read_off_its_carrier() {
    for (s, o) in [
        (1.0, [0.0, 0.0, 0.0]),
        (100.0, [-900.0, 850.0, 900.0]),
        (900.0, [-1000.0, 100.0, 950.0]),
        (2000.0, [-1000.0, -1000.0, 500.0]),
    ] {
        let zs = [0.125, -0.25, -0.125, -0.25];
        let mut control = Vec::new();
        for (i, z) in zs.into_iter().enumerate() {
            let x = i as f64 / 3.0 * s + o[0];
            control.push(Point3::new(x, o[1], o[2]));
            control.push(Point3::new(x, o[1] + s, o[2] + z * s));
        }
        let chart = NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            control,
            vec![
                12.625, 0.0625, 0.140625, 0.03125, 2.265625, 0.015625, 0.328125, 0.625,
            ],
        )
        .unwrap();
        let cells = bezier_cells(&chart).unwrap();
        for band in [tight_band(), Band::new(1e-9, 1e-8).unwrap()] {
            for k in 0..8 {
                let fr = (f64::from(k) + 0.5) / 8.0;
                let q = Point3::new(o[0] + fr * s, o[1], o[2]);
                let reading = super::carrier_walk(
                    &chart,
                    &cells,
                    q,
                    band,
                    Caps::READ,
                    super::Tried::default(),
                    |_| Side::In,
                );
                assert!(
                    !matches!(reading, Reading::OffCarrier),
                    "a sheet {s} m across at {o:?}, ε {:e}: a point on it reads off it",
                    band.zero()
                );
            }
        }
    }
}

/// The sign of an exact expansion.
fn exact_sign(e: &geom_core::exact::Expansion) -> f64 {
    e.compressed().estimate()
}

/// **At `Interval`, a piece's box holds every curve its image stands
/// for** ([`super::Piece::bbox`], [`super::Piece::halves`]): rational
/// Bézier images of degree 2 to 4 (eight at effort 1) whose controls are brackets from a point
/// to `1e-6` wide and whose weights reach to half again their size, each
/// halved down six paths to 52 levels. At every box read on the way, four
/// member curves (every control at one end of its bracket) lie in it at
/// the sub-piece's two ends and middle, judged in exact arithmetic: `lo·W ≤
/// N ≤ hi·W` on the member's homogeneous numerator `N` and weight `W` at
/// that dyadic parameter. A box read in round-to-nearest misses a member
/// by an ulp, the division alone enough to do it.
#[test]
fn an_interval_pieces_boxes_hold_its_member_curves() {
    use geom_core::Interval;
    use geom_core::exact::Expansion;
    let mut rng = test_utils::fuzz::start("spline-trim-interval-boxes");
    let replay = test_utils::fuzz::replay();
    let binomial =
        |n: usize, k: usize| (0..k).fold(1.0, |c, i| c * (n - i) as f64 / (i + 1) as f64);
    let mut judged = 0usize;
    for case in 0..test_utils::fuzz::scaled(8) {
        let p = 2 + case % 3;
        let width = [0.0, 1e-15, 8e-11, 1e-6][case % 4];
        let wwidth = [0.0, 1e-15, 1e-9, 0.45][(case / 2) % 4];
        let scale = [1.0, 2.0, 1000.0][case % 3];
        let lo_c: Vec<[f64; 2]> = (0..=p)
            .map(|_| [scale * rng.range(-1.0, 1.0), scale * rng.range(-1.0, 1.0)])
            .collect();
        let lo_w: Vec<f64> = (0..=p).map(|_| 10f64.powf(rng.range(-1.5, 1.5))).collect();
        let hi_c: Vec<[f64; 2]> = lo_c
            .iter()
            .map(|c| [c[0] + width * scale, c[1] + width * scale])
            .collect();
        let hi_w: Vec<f64> = lo_w.iter().map(|w| w * (1.0 + wwidth)).collect();
        let knots: Vec<f64> = core::iter::repeat_n(0.0, p + 1)
            .chain(core::iter::repeat_n(1.0, p + 1))
            .collect();
        // Each stored value lifted to its bracket: a control coordinate to
        // `[lo, lo + width·scale]`, a weight to `[lo, lo·(1 + wwidth)]`.
        let image = geom::NurbsCurve2::new(
            KnotVector::clamped(knots, p).unwrap(),
            lo_c.iter().map(|c| Point2::new(c[0], c[1])).collect(),
            lo_w.clone(),
        )
        .unwrap()
        .fixture_at(|x| {
            #[allow(clippy::float_cmp)] // a stored value, found again
            let hit = |list: &[f64]| list.contains(&x);
            if hit(&lo_w) {
                Interval::from_bounds(x, x * (1.0 + wwidth))
            } else if hit(&lo_c.concat()) {
                Interval::from_bounds(x, x + width * scale)
            } else {
                lift(x)
            }
        });
        let root = super::bezier_pieces(&image, 0.0, 1.0, [0.0, 0.0].map(lift)).unwrap();
        let members: Vec<(Vec<[f64; 2]>, Vec<f64>)> = (0..4)
            .map(|m| {
                let pick = |i: usize, salt: usize| match m {
                    0 => false,
                    1 => true,
                    _ => (i * 7 + salt * 3 + m).is_multiple_of(2),
                };
                (
                    (0..=p)
                        .map(|i| [0, 1].map(|c| if pick(i, c) { hi_c[i][c] } else { lo_c[i][c] }))
                        .collect(),
                    (0..=p)
                        .map(|i| if pick(i, 2) { hi_w[i] } else { lo_w[i] })
                        .collect(),
                )
            })
            .collect();
        for path in 0..6usize {
            let mut piece = root[0].clone();
            let (mut a, mut len) = (0.0f64, 1.0f64);
            for level in 0..52 {
                let right = match path {
                    0 => false,
                    1 => true,
                    2 => level % 2 == 0,
                    3 => level % 3 == 0,
                    _ => rng.below(2) == 0,
                };
                let (l, r) = piece.halves();
                len *= 0.5;
                if right {
                    a += len;
                }
                piece = if right { r } else { l };
                if ![1, 2, 5, 10, 20, 30, 40, 52].contains(&(level + 1)) {
                    continue;
                }
                let b = piece.bbox().expect("a piece of positive weights has a box");
                for t in [a, a + 0.5 * len, a + len] {
                    for (ctrl, w) in &members {
                        let (mut n, mut wsum) = (
                            [Expansion::default(), Expansion::default()],
                            Expansion::default(),
                        );
                        for i in 0..=p {
                            let mut basis = Expansion::product(binomial(p, i), w[i]);
                            for _ in 0..i {
                                basis = basis.scaled(t);
                            }
                            for _ in 0..p - i {
                                basis = basis.scaled(1.0 - t);
                            }
                            wsum.add_expansion(&basis);
                            for c in 0..2 {
                                n[c].add_expansion(&basis.scaled(ctrl[i][c]));
                            }
                        }
                        for (c, (lo, hi)) in [b.u, b.v].into_iter().enumerate() {
                            let mut below = n[c].clone();
                            below.add_expansion(&wsum.scaled(-lo));
                            let mut above = wsum.scaled(hi);
                            above.add_expansion(&n[c].negated());
                            assert!(
                                exact_sign(&below) >= 0.0 && exact_sign(&above) >= 0.0,
                                "case {case}, path {path}, level {}: a member at t = {t} leaves \
                                 channel {c} of the box [{lo:e}, {hi:e}]; {replay}",
                                level + 1
                            );
                            judged += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(judged > 0, "no member was judged");
}

/// **At `Interval` a box's sides round outward; at `f64` it is the
/// point** ([`super::Piece::bbox`]): a node `[1, 0, 3]`, whose `u = 1/3`
/// lies between two `f64`s. At `Interval` the box's `u` sides stand
/// strictly either side of it, judged exactly (`3·lo < 1 < 3·hi`); at
/// `f64` the box is the nearest `f64`, as if exact.
#[test]
fn an_interval_boxs_sides_round_outward() {
    use super::Piece;
    use geom_core::exact::Expansion;
    let node = [1.0, 0.0, 3.0];
    let wide = Piece::segment(node.map(lift), node.map(lift))
        .bbox()
        .unwrap();
    let (lo, hi) = wide.u;
    let mut below = Expansion::product(lo, 3.0).negated();
    below.add(1.0);
    let mut above = Expansion::product(hi, 3.0);
    above.add(-1.0);
    assert!(
        exact_sign(&below) > 0.0 && exact_sign(&above) > 0.0,
        "the Interval box's u sides [{lo:e}, {hi:e}] stand either side of 1/3"
    );
    let point = Piece::segment(node, node).bbox().unwrap();
    assert_eq!(
        point.u,
        (1.0 / 3.0, 1.0 / 3.0),
        "at f64 the box is the point"
    );
}

/// **A query on a wide `Interval` trim image is given no side**: an
/// image across [`FarSheet`]'s chart along `v = start + 1`, every
/// control's `v` a bracket `±4e-11` about it, so the line
/// `v = start + 1 + 3e-11` is one of the curves it stands for; a query on
/// that line is within the band of the trim. The piece's box holds its
/// nodes' enclosures, and only their width keeps the query near (the box
/// of the nodes' middles, the query reads in:
/// `SPLINE_TRIM_MUTANT=spline-trim-node-middle`).
#[test]
fn a_query_on_a_wide_interval_trim_image_is_given_no_side() {
    let sheet = FarSheet::new(999.0, 1);
    let c = sheet.start + 1.0;
    let w = 4e-11;
    let image = geom::NurbsCurve2::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
        [0.2, 0.4, 0.6, 0.8]
            .into_iter()
            .map(|u| Point2::new(u, c))
            .collect(),
        vec![0.09375, 32.40625, 0.078125, 68.78125],
    )
    .unwrap()
    .fixture_at(|x| {
        #[allow(clippy::float_cmp)] // the image's one far coordinate
        if x == c {
            geom_core::Interval::from_bounds(x - w, x + w)
        } else {
            lift(x)
        }
    });
    let trim = sheet.trim(&image, lift);
    let cells = bezier_cells(&sheet.chart.fixture_at(lift)).unwrap();
    let sided = (0..64)
        .filter(|k| {
            let [u, v] = sheet.at(0.25 + 0.5 * (f64::from(*k) + 0.5) / 64.0, 1.0 + 3e-11);
            !matches!(
                trim.place(&cells, super::Rect::point(u, v), tight_band()),
                Side::Near(_)
            )
        })
        .count();
    assert_eq!(
        sided, 0,
        "{sided} of 64 queries on a member of the trim got a side"
    );
}

/// **A halving is the kernel's cut at the half, bit for bit**
/// ([`super::Piece::halves`]): a rational Bézier image of degree two to
/// four, at `f64` and at `Interval`, halved, is the image's pieces over
/// `[0, ½]` and `[½, 1]` ([`super::bezier_pieces`], Boehm's insertions at
/// the half through the kernel's plans), every node to the bit, so the
/// halves' shared end is the one the pieces either side of it share. Red
/// where the halving spells the step otherwise than
/// [`geom_core::spline::SpanLocate::homogeneous_step`]
/// (`SPLINE_TRIM_MUTANT=spline-trim-step-reordered`).
#[test]
fn a_halving_is_the_kernels_cut_at_the_half_bit_for_bit() {
    use super::{Piece, bezier_pieces};
    fn bits<S: geom_core::Decide<Value = S>>(p: &Piece<S>) -> Vec<[Option<(u64, u64)>; 3]> {
        p.net
            .iter()
            .map(|h| {
                h.map(|c| {
                    c.unasked_ends()
                        .map(|(lo, hi)| (lo.to_bits(), hi.to_bits()))
                })
            })
            .collect()
    }
    fn agrees<S: geom_core::Decide<Value = S>>(
        image: &geom::NurbsCurve2<S>,
        origin: [S; 2],
        label: &str,
    ) {
        let whole = bezier_pieces(image, 0.0, 1.0, origin).unwrap();
        let (left, right) = whole[0].halves();
        let cut = (
            bezier_pieces(image, 0.0, 0.5, origin).unwrap(),
            bezier_pieces(image, 0.5, 1.0, origin).unwrap(),
        );
        assert_eq!(bits(&left), bits(&cut.0[0]), "{label}: the left half");
        assert_eq!(bits(&right), bits(&cut.1[0]), "{label}: the right half");
    }
    let mut rng = test_utils::fuzz::start("spline-trim-halving-bits");
    let replay = test_utils::fuzz::replay();
    for case in 0..test_utils::fuzz::scaled(24) {
        let p = 2 + rng.below(3);
        let knots: Vec<f64> = core::iter::repeat_n(0.0, p + 1)
            .chain(core::iter::repeat_n(1.0, p + 1))
            .collect();
        let image = geom::NurbsCurve2::new(
            KnotVector::clamped(knots, p).unwrap(),
            (0..=p)
                .map(|_| Point2::new(rng.range(-3.0, 3.0), rng.range(-3.0, 3.0)))
                .collect(),
            (0..=p).map(|_| rng.range(0.1, 10.0)).collect(),
        )
        .unwrap();
        let origin = [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)];
        agrees(
            &image,
            origin,
            &format!("case {case}, degree {p}, f64, {replay}"),
        );
        agrees(
            &image.fixture_at(lift),
            origin.map(lift),
            &format!("case {case}, degree {p}, Interval, {replay}"),
        );
    }
}

/// **A piece with a weight not shown positive has no box**
/// ([`super::Piece::bbox`]): the control box holds a rational piece only
/// where every weight is positive, so the box asks each weight shown
/// positive. A segment whose second weight is `−1`, one whose second
/// weight is `0`, and one whose second weight's bracket reaches `0`, have
/// no box; the same segment at weight `1` has one.
#[test]
fn a_piece_with_a_weight_not_positive_has_no_box() {
    use super::Piece;
    use geom_core::Interval;
    let at = |w: Interval| Piece {
        net: vec![Piece::vertex([0.0, 0.0]), [w, w, w]],
    };
    for w in [lift(-1.0), lift(0.0), Interval::from_bounds(0.0, 1.0)] {
        let b = at(w).bbox();
        assert!(b.is_none(), "a weight {w:?} gives the box {b:?}");
    }
    assert!(
        at(lift(1.0)).bbox().is_some(),
        "a positive weight has a box"
    );
}

/// **A piece with a coordinate of no value has no box**
/// ([`super::Piece::bbox`]): a NaN refuses, and is not dropped by the
/// hull's fold.
#[test]
fn a_piece_with_a_nan_coordinate_has_no_box() {
    use super::Piece;
    let piece = Piece {
        net: vec![[0.0, f64::NAN, 1.0], Piece::vertex([1.0, 1.0])],
    };
    let b = piece.bbox();
    assert!(b.is_none(), "a NaN coordinate gives the box {b:?}");
}

/// **A cell with a weight not shown positive has no floor, and a chart
/// with one has no cells** ([`super::Patch::floor`],
/// [`super::bezier_cells`]): the hull holds the cell only where every
/// weight is positive. A bilinear cell's floor against a point well off
/// it reads `Positive`; with one weight's bracket reaching zero, or at
/// `f64` one weight below zero, it is the poison and refuses. The chart
/// with a weight reaching zero cuts to no cells.
#[test]
fn a_cell_with_a_weight_not_shown_positive_has_no_floor_and_its_chart_no_cells() {
    use geom_core::Interval;
    let chart = |w: Interval| {
        NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.25),
            ],
            vec![1.0, 0.7, 1.0, 1.0],
        )
        .unwrap()
        .fixture_at(|x| {
            #[allow(clippy::float_cmp)] // the chart's one weight of 0.7
            if x == 0.7 { w } else { lift(x) }
        })
    };
    let reaching = Interval::from_bounds(-1e-3, 0.7);
    let mut cells = bezier_cells(&chart(lift(0.7))).unwrap();
    let q = Point3::new(0.5, 0.5, 9.0).map(lift);
    let floor = |cell: &super::Patch<Interval>| {
        crate::validate::decide(SplineRegionRead::Carrier, cell.floor(q), tight_band())
    };
    assert!(
        matches!(floor(&cells[0]), Ok(geom_core::Sign::Positive)),
        "a cell of positive weights floors a point 9 off it past the band"
    );
    cells[0].net[1][3] = reaching;
    assert!(
        floor(&cells[0]).is_err(),
        "a cell whose weight reaches zero has no floor"
    );
    // At `f64` a weight below zero divides cleanly, so only the check
    // keeps its cell's floor the poison.
    let mut plain = bezier_cells(
        &chart(lift(0.7))
            .fixture_at(<geom_core::Interval as geom_core::spline::SpanLocate>::value_channel),
    )
    .unwrap();
    plain[0].net[1][3] = -0.7;
    let at_f64 = crate::validate::decide(
        SplineRegionRead::Carrier,
        plain[0].floor(Point3::new(0.5, 0.5, 9.0)),
        tight_band(),
    );
    assert!(
        at_f64.is_err(),
        "an f64 cell whose weight is below zero has no floor: {at_f64:?}"
    );
    assert!(
        bezier_cells(&chart(reaching)).is_none(),
        "a chart whose weight reaches zero has no cells"
    );
}

/// **A cell with a coordinate of no value is a leaf of the walk**
/// ([`super::Patch::extent`], [`super::Patch::floor`]): its floor is the
/// poison and its extent NaN, so the carrier walk stops on it rather than
/// quartering it to its depth cap.
#[test]
fn a_cell_with_a_coordinate_of_no_value_is_a_leaf() {
    let cell = super::Patch::<f64> {
        rect: super::Rect {
            u: (0.0, 1.0),
            v: (0.0, 1.0),
        },
        pu: 1,
        pv: 1,
        net: vec![
            [0.0, 0.0, 0.0, 1.0],
            [1.0, 0.0, f64::NAN, 1.0],
            [0.0, 1.0, 0.0, 1.0],
            [1.0, 1.0, 0.0, 1.0],
        ],
        centre: Vec3::new(0.0, 0.0, 0.0),
    };
    assert!(
        cell.floor(Point3::new(0.5, 0.5, 3.0)).value().is_nan(),
        "the floor is the poison"
    );
    assert!(
        cell.extent().is_nan(),
        "the extent is NaN: {}",
        cell.extent()
    );
}

/// **A cell of interval coordinates has the size of the least of its
/// members'**, so the walk quarters it as it does a cell of numbers, and stops
/// where one of them may; one with no bound is a leaf.
#[test]
fn a_cell_of_interval_coordinates_has_an_extent() {
    use geom_core::Interval;
    let at = <Interval as geom_core::Real>::from_f64;
    let cell = |far: Interval| super::Patch::<Interval> {
        rect: super::Rect {
            u: (0.0, 1.0),
            v: (0.0, 1.0),
        },
        pu: 1,
        pv: 1,
        net: [
            [at(0.0), at(0.0)],
            [far, at(0.0)],
            [at(0.0), at(4.0)],
            [far, at(4.0)],
        ]
        .map(|[x, y]| [x, y, at(0.0), at(1.0)])
        .to_vec(),
        centre: Vec3::new(at(0.0), at(0.0), at(0.0)),
    };
    assert_eq!(cell(Interval::from_bounds(3.0, 3.5)).extent(), 5.0);
    let unbounded = cell(Interval::from_bounds(2.5, f64::INFINITY)).extent();
    assert!(unbounded.is_nan(), "{unbounded}");
}

/// **A spline face's stations read on its own chart, never off its
/// carrier** (`crate::cell_region`'s held door). The twisted bilinear
/// patch `(u, v, u·v)`, a sheet over `[0.1, 0.9]²` of it: every station
/// of an 11 × 11 grid over the whole chart is placed by the curved door,
/// and none reads `OffCarrier`. A station is a point of the chart, and
/// the spline arm reads it by its own search, which `Held::check` does
/// not guard. `cell_region::station_region` answers `In` well inside the
/// sheet and `Out` well outside it, and panics nowhere.
#[test]
fn a_spline_faces_stations_read_on_its_own_chart() {
    let (body, face) = sheet(
        &twisted(1.0),
        &[(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9)],
    );
    let surface = body.face(face).unwrap().surface().unwrap().clone();
    let n = 10;
    for i in 0..=n {
        for j in 0..=n {
            let (u, v) = (f64::from(i) / f64::from(n), f64::from(j) / f64::from(n));
            let at = curved_face_placement(&body, face, surface.eval(u, v), band());
            assert!(
                !matches!(at, Ok(CurvedPlacement::OffCarrier)),
                "the station ({u}, {v}) reads off its own carrier: {at:?}"
            );
            let _ = crate::cell_region::station_region(&body, face, (u, v), band());
        }
    }
    let region = |uv| crate::cell_region::station_region(&body, face, uv, band());
    assert_eq!(region((0.5, 0.5)), Some(FaceContainment::In));
    assert_eq!(region((0.02, 0.5)), Some(FaceContainment::Out));
}

/// **A rectangle across a trim's edge, as a ray's crossing is placed by
/// one, is stopped on no margin**, and stays so where a far shelf of the
/// trim is in band of its level and cleared along `u`.
#[test]
fn a_rectangle_across_the_trim_keeps_its_cause_through_the_door() {
    let b = band();
    let cells = bezier_cells(&ruled(&[(0.0, 0.0), (1.0, 0.0)])).unwrap();
    // A rectangle of some size against the band, whichever band is run.
    let r = 100.0 * b.escalate();
    let read = |shelf: f64| {
        let l = [
            [0.1, 0.1],
            [0.9, 0.1],
            [0.9, shelf],
            [0.6, shelf],
            [0.6, 0.9],
            [0.1, 0.9],
        ]
        .map(super::Piece::vertex);
        let l = (0..6)
            .map(|k| super::Piece::segment(l[k], l[(k + 1) % 6]))
            .collect();
        let unit = super::Rect {
            u: (0.0, 1.0),
            v: (0.0, 1.0),
        };
        let trim = Trim::from_pieces(l, unit, [0.0; 2], [None, None], Caps::READ.pieces).unwrap();
        let at = super::Rect {
            u: (0.1 - r, 0.1 + r),
            v: (0.37 - r, 0.37 + r),
        };
        trim.place(&cells, at, b)
    };
    let within = |s: &Side| {
        matches!(
            s,
            Side::Near(ChainSideUnread::Stopped(ChainSideStop::Within))
        )
    };
    assert!(within(&read(0.5)), "no shelf near its level");
    // The chart is one metre per unit of `v`.
    assert!(
        within(&read(0.37 + r + 0.5 * b.escalate())),
        "a shelf in band of its level"
    );
}

/// **A ring whose first node has no box is on the record as unread**
/// ([`Trim::with_rings`]): a coordinate with no value. So is one with more
/// shifts to try than the rule does.
#[test]
fn a_trims_ring_with_no_box_is_on_the_record() {
    let b = band();
    let cells = bezier_cells(&ruled(&[(0.0, 0.0), (1.0, 0.0)])).unwrap();
    let p = [[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]].map(super::Piece::vertex);
    let square: Vec<_> = (0..4)
        .map(|k| super::Piece::segment(p[k], p[(k + 1) % 4]))
        .collect();
    let unit = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let chart = |period: Option<f64>| {
        let chain = Vec::clone(&square);
        Trim::from_pieces(chain, unit, [0.0; 2], [period, None], Caps::READ.pieces).unwrap()
    };
    let blind = [f64::NAN, 1.0, 1.0];
    let no_box = super::Piece::segment(blind, blind);
    assert!(no_box.start_box().is_none(), "the node has no box");
    let middle = super::Piece::vertex([0.5, 0.5]);
    // The outline is twelve of the periods long.
    let point = super::Piece::segment(middle, middle);
    for (what, trim, ring) in [
        ("no box", chart(None), no_box),
        ("too many shifts", chart(Some(0.05)), point),
    ] {
        let bracket = geom_core::k_stats::Bracket::open();
        let placed = trim.with_rings(
            &cells,
            vec![crate::spline_trim::Chain::stated(vec![ring])],
            b,
        );
        let log = bracket.finish();
        let raised: Vec<_> = log.escalations.iter().map(|e| e.source.predicate).collect();
        assert!(placed.is_none(), "{what}");
        assert_eq!(
            raised,
            [crate::pcurves::RingPlaceRead::Unread.erased()],
            "{what}"
        );
    }
}

/// **A chart box is off a face only where every point of it is** past the
/// band ([`super::OffTheTrim`]), its holes read. On the flat unit patch, the
/// face `[0.1, 0.9]²` with the hole `[0.4, 0.6]²`: a box inside the hole or
/// beyond the outer loop is off; one of the face is not, nor one that holds
/// the whole hole, though its corners lie on the face, nor one outside that
/// holds a piece of the rim. Beside the hole's side it is off 30 zeros into
/// the hole and not at 0, 0.5 or 3.
#[test]
fn a_box_is_off_the_face_only_wholly_and_past_the_band() {
    let chart = twisted(0.0);
    let hole = rect((0.4, 0.6), (0.4, 0.6));
    let (body, face) = holed_sheet(&chart, &rect((0.1, 0.9), (0.1, 0.9)), &[&hole]);
    let off = super::OffTheTrim::of(&body, face, &chart, band());
    let eps = band().zero();
    for (name, at, want) in [
        ("in the hole", [(0.45, 0.55), (0.42, 0.58)], true),
        ("beyond the face", [(0.92, 0.99), (0.2, 0.8)], true),
        ("on the face", [(0.2, 0.3), (0.2, 0.3)], false),
        ("round the hole", [(0.35, 0.65), (0.35, 0.65)], false),
        ("round the face", [(0.0, 1.0), (0.0, 1.0)], false),
        ("across the rim", [(0.85, 0.95), (0.4, 0.5)], false),
        ("across the hole's side", [(0.35, 0.45), (0.45, 0.5)], false),
        ("at the hole's side", [(0.4, 0.41), (0.5, 0.51)], false),
        (
            "0.5 zeros in",
            [(0.4 + 0.5 * eps, 0.41), (0.5, 0.51)],
            false,
        ),
        ("3 zeros in", [(0.4 + 3.0 * eps, 0.41), (0.5, 0.51)], false),
        ("30 zeros in", [(0.4 + 30.0 * eps, 0.41), (0.5, 0.51)], true),
    ] {
        assert_eq!(off.holds(at), want, "{name}: {at:?}");
    }
    off.answered();
}

/// **Over a closed chart's seam, a box is read on the sheet the face lies
/// on**: the square tube's face `u ∈ [0.9, 1.1]`, whose part past the seam
/// the chart holds at `u ∈ [0, 0.1]`. A box of either part is not off, and
/// one across the tube is; in the hole at `u ∈ [1.02, 1.06]` one is off
/// where the chart holds it. The tube runs at eight metres a unit of `u`,
/// and the band is counted in metres: five zeros of `u` inside the hole's
/// side is off, which five zeros of metres would not be.
#[test]
fn a_box_over_a_closed_charts_seam_is_read_on_the_faces_sheet() {
    let chart = square_tube();
    let eps = band().zero();
    let outer = [
        (0.9, 0.2),
        (1.0, 0.2),
        (1.1, 0.2),
        (1.1, 0.8),
        (1.0, 0.8),
        (0.9, 0.8),
    ];
    let hole = [(1.02, 0.4), (1.06, 0.4), (1.06, 0.6), (1.02, 0.6)];
    let (body, face) = holed_sheet(&chart, &outer, &[&hole]);
    let off = super::OffTheTrim::of(&body, face, &chart, band());
    for (name, at, want) in [
        ("before the seam", [(0.95, 1.0), (0.45, 0.55)], false),
        ("past the seam", [(0.0, 0.01), (0.45, 0.55)], false),
        (
            "past the seam, beyond the hole",
            [(0.07, 0.09), (0.45, 0.55)],
            false,
        ),
        ("in the hole", [(0.03, 0.05), (0.45, 0.55)], true),
        (
            "40 zeros of metres in",
            [(0.02 + 5.0 * eps, 0.03), (0.45, 0.55)],
            true,
        ),
        (
            "2.4 zeros of metres in",
            [(0.02 + 0.3 * eps, 0.03), (0.45, 0.55)],
            false,
        ),
        ("across the tube", [(0.4, 0.6), (0.45, 0.55)], true),
        (
            "beside the face, past the seam",
            [(0.12, 0.2), (0.45, 0.55)],
            true,
        ),
        (
            "beside the face, before the seam",
            [(0.8, 0.88), (0.45, 0.55)],
            true,
        ),
    ] {
        assert_eq!(off.holds(at), want, "{name}: {at:?}");
    }
    off.answered();
}

/// **A ball is clear of a face where no point of the face lies in it, nor
/// within the band past it**, whatever the carrier does there: the half
/// `u ≤ ½` of the twisted patch, asked at the other half's points, on the
/// carrier and in the band's gap off it. Red where the walk takes a cell
/// it cannot place for one outside the trim, where it reads the ball's
/// centre alone, where it asks the carrier, and where a ball not shown
/// clear leaves no word of the reading the band left undecided, or one
/// shown clear leaves any.
#[test]
fn a_ball_that_reaches_a_spline_face_is_not_clear_of_it() {
    let chart = twisted(0.3);
    let (body, face) = sheet(&chart, &rect((0.0, 0.5), (0.0, 1.0)));
    let cells = bezier_cells(&chart).unwrap();
    let trim = Trim::of(&body, face, &chart, &cells, Caps::READ.pieces, band()).unwrap();
    let eps = band().zero();
    let clear = |u: f64, off: f64, r: f64| {
        let q = chart.eval_at(u, 0.4) + Vec3::new(0.0, 0.0, off);
        let bracket = geom_core::k_stats::Bracket::open();
        let clear = super::none_within(&cells, &trim, (q, r), band());
        let log = bracket.finish();
        let ball = super::SplineRegionRead::Ball.erased();
        let left = log.escalations.iter().any(|e| e.source.predicate == ball);
        let decided = log.verdicts.iter().any(|v| v.predicate == ball);
        assert!(!decided && !(clear && left), "the ball's tests are route");
        (clear, left)
    };
    let gap = clear(0.3, 5.0 * eps, 0.0);
    assert_eq!(
        gap,
        (false, true),
        "it refuses on what the band left undecided"
    );
    let clear = |u, off, r| clear(u, off, r).0;
    for off in [0.0, 5.0 * eps] {
        // The face's edge lies `0.1` away, along the chart's flat rows.
        assert!(clear(0.6, off, 0.0), "off {off:e}");
        assert!(clear(0.6, off, 0.05), "off {off:e}");
        for r in [0.11, 1.0, f64::NAN] {
            assert!(!clear(0.6, off, r), "off {off:e}, a ball of {r}");
        }
        assert!(clear(0.5 + 1e3 * eps, off, 0.0), "off {off:e}");
        for beside in [0.5, 1.0, 3.0] {
            assert!(
                !clear(0.5 + beside * eps, off, 0.0),
                "{beside}, off {off:e}"
            );
        }
        assert!(!clear(0.3, off, 0.0), "over the face, off {off:e}");
    }
    assert!(clear(0.3, 0.2, 0.1), "over the face, past the ball");
}

/// **A ball whose visits run out is not shown clear**: a flat face in more
/// cells than a walk may visit, asked of a ball at the cell the walk comes
/// to last. Asked far off every cell it is not shown clear either, and with
/// visits to spare the same ball is. The walk is asked alone, its cells cut
/// by hand: no solid of the tests has a spline wall of so many. Red where
/// the visits spent read as clear.
#[test]
fn a_ball_whose_visits_run_out_is_not_shown_clear() {
    let chart = ruled(&[(0.0, 0.0), (1.0, 0.0)]);
    let (body, face) = sheet(&chart, &rect((0.0, 0.9), (0.0, 1.0)));
    let clear = |cuts: usize, q: Point3<f64>| {
        let mut cells = bezier_cells(&chart).unwrap();
        for _ in 0..cuts {
            let quarters = cells.iter().map(super::Patch::quartered);
            cells = quarters.flat_map(|((a, b), (c, d))| [a, b, c, d]).collect();
        }
        let first = cells[0].rect.centre();
        let trim = Trim::of(&body, face, &chart, &cells, Caps::READ.pieces, band()).unwrap();
        let ball = chart.eval_at(first.0, first.1) + (q - Point3::origin());
        (
            cells.len(),
            super::none_within(&cells, &trim, (ball, 0.0), band()),
        )
    };
    let (on, off) = (Point3::origin(), Point3::new(0.0, 0.0, 1.0));
    let (many, reached) = clear(6, on);
    assert!(many > super::BALL_VISITS);
    assert!(!reached, "on the first cell, visited last");
    assert!(!clear(6, off).1, "off every cell, the visits spent");
    assert!(clear(3, off).1, "off every cell, with visits to spare");
}

/// **A loop left open in the chart by the most that a joint closes reads as
/// the closed loop does.** The wall is slow along `v` in its lower half, at
/// 1/15.5 of the upper half's speed, and the face's last side ends there
/// 0.95 zeros short of where its first begins, or past it. By the whole
/// wall's stretch the loop stands over 14 zeros open; the joint closes by the
/// stretch where the step lies, just over the least share that is read
/// (`LEAST_OF_WHOLE` in `pcurves::decision`). The face's hole stands beside
/// that corner.
///
/// Points past the band of the boundary are on their own sides: about the
/// corner in all four quarters, along both of its sides, and in the hole. A
/// point just past the band outside may be refused, and is never in. The area
/// is the closed form's, within a zero along the perimeter.
#[test]
fn a_loop_open_in_the_chart_by_the_most_a_joint_closes_reads_as_closed() {
    let b = band();
    let (zero, e) = (b.zero(), b.escalate());
    // Half the chart to each slope, the upper one a metre long.
    let slow = 1.0 / 15.5;
    let bend = (0.8 * slow, 0.6 * slow);
    let chart = ruled(&[(0.0, 0.0), bend, (bend.0 + 1.0, bend.1)]);
    let fast = 2.0;
    // Metres across in `u`, and along `v` in the slow half.
    let u = |m: f64| m / 2.0;
    let v = |m: f64| m / (2.0 * slow);
    let ((u0, u1), (v0, v1)) = ((0.1, 0.9), (0.1, 0.9));
    let hole = rect(
        (u0 + u(5.0 * e), u0 + u(0.2)),
        (v0 + v(5.0 * e), v0 + v(0.02)),
    );
    for gap in [0.95 * zero, -0.95 * zero] {
        let open = v(gap).abs() * fast;
        assert!(open > 14.0 * zero, "open by the whole's stretch: {open:e}");
        let turn = [
            (u0, v0),
            (u1, v0),
            (u1, 0.5),
            (u1, v1),
            (u0, v1),
            (u0, 0.5),
            (u0, v0 + v(gap)),
        ];
        let (body, face) = sheet_of_turns(&chart, &turn, &[&hole]);
        let at = |du: f64, dv: f64| {
            curved_face_placement(&body, face, chart.eval(u0 + u(du), v0 + v(dv)), b)
        };
        let is_in = CurvedPlacement::Trim(Some(FaceContainment::In));
        let is_out = CurvedPlacement::Trim(Some(FaceContainment::Out));
        let far = 0.01;
        for (du, dv, want) in [
            (1.2 * e, 1.2 * e, is_in),
            (2.0 * e, 2.0 * e, is_in),
            (1.2 * e, far, is_in),
            (far, 1.2 * e, is_in),
            (4.0 * e, -4.0 * e, is_out),
            (-4.0 * e, -4.0 * e, is_out),
            (-40.0 * e, 40.0 * e, is_out),
            (far, -4.0 * e, is_out),
            (-40.0 * e, far, is_out),
            (45.0 * e, 45.0 * e, is_out),
        ] {
            let got = at(du, dv).unwrap();
            assert_eq!(got, want, "gap {gap:e}: ({du:e}, {dv:e})");
        }
        for (du, dv) in [(1.2, -1.2), (-1.2, -1.2), (-1.2, 1.2)] {
            let got = at(du * e, dv * e);
            assert!(
                got.as_ref().map_or(true, |&got| got == is_out),
                "gap {gap:e}: ({du}, {dv}) bands: {got:?}"
            );
        }
        let (wide, long) = (2.0 * (u1 - u0), 0.4 * (2.0 * slow + fast));
        let (cut_wide, cut_long) = (0.2 - 5.0 * e, 0.02 - 5.0 * e);
        let read = crate::props::face_reading(&body, face, Tol::witness(), 1e-6).unwrap();
        let off = (read.area - (wide * long - cut_wide * cut_long)).abs();
        let round = 2.0 * (wide + long + cut_wide + cut_long);
        assert!(off <= zero * round, "gap {gap:e}: {off:e} off at {read:?}");
        assert!(read.area_pad < 20.0 * zero, "gap {gap:e}: {read:?}");
    }
}
