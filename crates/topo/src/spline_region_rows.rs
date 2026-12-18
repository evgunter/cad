#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Rows for [`super`]: a spline face's region, on charts that are affine
//! along every iso line (degree 1 both ways), so a face's sides are
//! straight edges whose images are iso lines.

use super::{Caps, Reading, Side, Trim, bezier_cells, read, read_capped};
use crate::body::Body;
use crate::contain::{CurvedPlacement, FaceContainment, curved_face_placement};
use crate::entity::FaceKey;
use crate::euler::{FaceSurface, MefSite, MevSite};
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

/// [`sheet`] with holes, the chart polygons `rings`, each planted through
/// a strut from the outer polygon's third corner to the ring's first and
/// killed (`kemr`), then closed round with its own sides (`mef`).
fn holed_sheet(
    chart: &NurbsSurface<f64>,
    uv: &[(f64, f64)],
    rings: &[&[(f64, f64)]],
) -> (Body<f64>, FaceKey) {
    let tol = Tol::witness();
    let (u_lo, u_hi) = chart.knot_values_u().domain();
    let at = |(u, v): (f64, f64)| chart.eval(u_lo + (u - u_lo).rem_euclid(u_hi - u_lo), v);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(at(uv[0]), geom_brep::FaceSense::ALONG).unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Nurbs(std::sync::Arc::new(chart.clone())),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    // The iso lane's line limb reads the whole row or column, so a side
    // along a creased one, or off both iso directions, states its image
    // as a general degree-1 curve, which certifies over its own span.
    let creased = |k: &geom_core::spline::Knots<f64>| k.runs().count() > 2;
    let (creased_u, creased_v) = (
        creased(chart.knot_values_u()),
        creased(chart.knot_values_v()),
    );
    let side = |a: (f64, f64), b: (f64, f64)| {
        let line = EdgeCurveSpec::line_between(at(a), at(b));
        let (a, b) = if a.0.min(b.0) >= u_hi {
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
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(key, image),
            ..line
        }
    };
    // A polygon round the empty loop `lp` at `poly[0]`, closed into a
    // new face by its last side: the vertices in order.
    let polygon = |body: &mut Body<f64>, lp, poly: &[(f64, f64)]| {
        let first = body
            .mev(
                MevSite::Lone { r#loop: lp },
                at(poly[1]),
                side(poly[0], poly[1]),
                tol,
            )
            .unwrap();
        let mut made = vec![first];
        for k in 2..poly.len() {
            let last = made[made.len() - 1];
            made.push(
                body.mev(
                    MevSite::Fan {
                        he1: last.he_minus,
                        he2: last.he_minus,
                    },
                    at(poly[k]),
                    side(poly[k - 1], poly[k]),
                    tol,
                )
                .unwrap(),
            );
        }
        let (last, before) = (made[made.len() - 1], made[made.len() - 2]);
        let owner = body.get_loop(lp).unwrap().face;
        let he = body
            .find_half_edge(owner, last.vertex, before.vertex)
            .unwrap();
        let face = body
            .mef(
                MefSite::Chords {
                    he1: he,
                    he2: first.he_plus,
                },
                side(poly[poly.len() - 1], poly[0]),
                FaceSurface::Shared {
                    key,
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol,
            )
            .unwrap()
            .face;
        (face, made.iter().map(|m| m.vertex).collect::<Vec<_>>())
    };
    let (face, corners) = polygon(&mut body, seed.r#loop, uv);
    for ring in rings {
        // `corners[k]` is `uv[k + 1]`: the strut leaves `uv[2]`.
        let from = corners[1];
        let he = [corners[2], corners[0]]
            .into_iter()
            .find_map(|to| body.find_half_edge(face, from, to))
            .unwrap();
        let strut = body
            .mev(
                MevSite::Fan { he1: he, he2: he },
                at(ring[0]),
                side(uv[2], ring[0]),
                tol,
            )
            .unwrap();
        let kill = body.kemr(strut.he_plus, strut.he_minus).unwrap();
        polygon(&mut body, kill.ring, ring);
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
        Some(super::SPLINE_REGION_CARRIER),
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
            matches!(near, Side::Near(Some(ref d)) if d.predicate == Some(super::SPLINE_TRIM_CLEAR)),
            "a chart point within the band of the trim at u = {u}: {near:?}"
        );
    }
    let deep = trim.place(&cells, super::Rect::point(0.75 - 1e-3, 0.5), b);
    assert!(matches!(deep, Side::In), "past the band inside: {deep:?}");
    let past = trim.place(&cells, super::Rect::point(0.75 + 1e-3, 0.5), b);
    assert!(matches!(past, Side::Out), "past the band outside: {past:?}");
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
    let foot = chart.project(p).unwrap();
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
        .with_rings(&cells, vec![square((0.1, 0.3), (0.4, 0.6), false)], b)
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
fn square_tube() -> NurbsSurface<f64> {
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
                let (p, q) = (row.pcurve.eval(a), row.pcurve.eval(b));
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
    assert!(matches!(capped, Side::Near(None)), "one piece: {capped:?}");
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
        matches!(near, Side::Near(Some(ref d)) if d.predicate == Some(super::SPLINE_TRIM_CLEAR)),
        "the way out of the window is in the band: {near:?}"
    );
}

/// **A piece no wider than a query it meets stops the parity**
/// ([`crate::chain_parity::ray_parity_as`]): a query of some size (a
/// cell's box) meeting a piece whose box is exactly the query's size
/// reads near, where halving the piece once would clear both halves and
/// read the query out. The piece is a quadratic arc whose control box
/// touches the query at a corner while the arc keeps away from it, and
/// the query is cut to the piece's box, widened by its rounding, so the
/// two sizes agree bit for bit. A stop that took only a box strictly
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
        matches!(at, Side::Near(None)),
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
    use super::spline_chart_placement;
    let b = band();
    let chart = twisted(0.6);
    let (body, face) = sheet(&chart, &rect((0.25, 0.75), (0.25, 0.75)));
    let at = |uv| spline_chart_placement(&body, face, uv, b);
    assert!(
        matches!(at((0.5, 0.5)), Ok(Some(FaceContainment::In))),
        "inside the trim"
    );
    assert!(
        matches!(at((0.9, 0.4)), Ok(Some(FaceContainment::Out))),
        "past the trim"
    );
    let step = (b.zero() + b.escalate()) / 2.0;
    let near = at((0.75 + step, 0.5));
    assert!(
        matches!(near, Err(_) | Ok(None)),
        "within the band of the trim along the chart: {near:?}"
    );

    let chart = hairpin();
    let (body, face) = sheet(&chart, &rect((0.1, 0.9), (1.0 / 14.0, 2.0 / 7.0)));
    assert_eq!(
        place(&body, face, chart.eval(0.5, 0.8)),
        CurvedPlacement::Trim(Some(FaceContainment::In)),
        "the upper-half point, in space, reads in through the lower sheet"
    );
    let upper = spline_chart_placement(&body, face, (0.5, 0.8), b);
    assert!(
        matches!(upper, Ok(Some(FaceContainment::Out))),
        "the upper-half meeting is out of the lower-half face: {upper:?}"
    );
    let lower = spline_chart_placement(&body, face, (0.5, 0.2), b);
    assert!(
        matches!(lower, Ok(Some(FaceContainment::In))),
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
            .map(|r| (r.half_edge, r.lift, r.pcurve.eval(r.params().0)))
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
                .map(|r| (r.half_edge, r.lift, r.pcurve.eval(r.params().0)))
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

// ---- the f64 cut's charge ----

/// The band of the tightest ε the kernel runs at (the `1e-12` row), where
/// an `f64` cut's rounding is a band's size: the charge's rows read here
/// whatever the run's ε, each fixture sized so its rounding passes this
/// band's escalation.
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
    let dual = chart.map_scalar(Dual64::variable);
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
        let at_f64 = super::carrier_walk(&chart, &plain_cells, q, band, Caps::READ, |_| Side::In);
        let at_dual = super::carrier_walk(
            &on_dual,
            &dual_cells,
            q.map(Dual64::variable).map(Real::without_tangent),
            band,
            Caps::READ,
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

/// **The far trim rows' sheet**: a flat chart `1e3` across whose knot
/// domain is `[0, 1]` in one channel and `[c − 1, c + 1]` in the other
/// (`far`, `0` for `u` and `1` for `v`), so a unit of the far channel is
/// 500 m; the rational quadratic image lying along the far channel's
/// value `c` exactly, weights three decades apart; the knot domain; and
/// a chart point by its near and far coordinates.
#[allow(clippy::type_complexity)] // the fixture's four parts, destructured by each row
fn far_sheet(
    c: f64,
    far: usize,
) -> (
    NurbsSurface<f64>,
    geom::NurbsCurve2<f64>,
    super::Rect,
    impl Fn(f64, f64) -> [f64; 2],
) {
    let at = move |near: f64, along: f64| {
        if far == 1 {
            [near, along]
        } else {
            [along, near]
        }
    };
    let (unit, wide) = (
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(vec![c - 1.0, c - 1.0, c + 1.0, c + 1.0], 1).unwrap(),
    );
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
    let image = geom::NurbsCurve2::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
        [0.2, 0.4, 0.6, 0.8]
            .into_iter()
            .map(|u| {
                let [x, y] = at(u, c);
                Point2::new(x, y)
            })
            .collect(),
        vec![0.09375, 32.40625, 0.078125, 68.78125],
    )
    .unwrap();
    let [u0, v0] = at(0.0, c - 1.0);
    let [u1, v1] = at(1.0, c + 1.0);
    let domain = super::Rect {
        u: (u0, u1),
        v: (v0, v1),
    };
    (chart, image, domain, at)
}

/// The far trim rows' trim: `run` (the image's pieces, about `origin`)
/// closed by segments through the chart points `(0.8, c + ½)` and
/// `(0.2, c + ½)`, by near and far coordinate.
fn far_trim(
    mut run: Vec<super::Piece>,
    domain: super::Rect,
    origin: [f64; 2],
    at: impl Fn(f64, f64) -> [f64; 2],
    c: f64,
) -> Trim {
    use super::Piece;
    let [ou, ov] = super::super::spline_trim::held_about(origin);
    let v = |near: f64, along: f64| {
        let [u, v] = at(near, along);
        Piece::vertex([u - ou, v - ov])
    };
    run.push(Piece::segment(run.last().unwrap().last(), v(0.8, c + 0.5)));
    run.push(Piece::segment(v(0.8, c + 0.5), v(0.2, c + 0.5)));
    run.push(Piece::segment(v(0.2, c + 0.5), run[0].first()));
    Trim::from_pieces(run, domain, origin, [None, None], Caps::READ.pieces).unwrap()
}

/// **A query on a far trim curve is given no side** ([`Trim::place`]):
/// on [`far_sheet`] at `c = 1e3`, along `v` and along `u`, at `f64` and
/// at `Interval`, at ε `1e-12` and `1e-9`, every one of sixteen queries
/// on the image reads near. Cut in absolute chart coordinates, the
/// pieces' points round by `u·1e3` of the far channel, `5.7e-11` m, and
/// at ε `1e-12` the queries read a side
/// (`SPLINE_TRIM_MUTANT=spline-trim-unmoved`); held about the domain's
/// start, they are cut at the domain's own size, and nothing widens
/// their boxes.
#[test]
fn a_query_on_a_far_trim_curve_is_given_no_side() {
    use super::bezier_pieces;
    let c = 1e3;
    for far in [1, 0] {
        let (chart, image, domain, at) = far_sheet(c, far);
        let origin = [domain.u.0, domain.v.0];
        let pieces = [
            ("f64", bezier_pieces(&image, 0.0, 1.0, origin).unwrap()),
            (
                "Interval",
                bezier_pieces(&image.map_scalar(lift), 0.0, 1.0, origin.map(lift)).unwrap(),
            ),
        ];
        let cells = bezier_cells(&chart).unwrap();
        let wide_cells = bezier_cells(&chart.map_scalar(lift)).unwrap();
        for (scalar, run) in pieces {
            let trim = far_trim(run, domain, origin, &at, c);
            for band in [tight_band(), Band::new(1e-9, 1e-8).unwrap()] {
                let sided = (0..16)
                    .filter(|k| {
                        let [u, v] = at(0.25 + 0.5 * (f64::from(*k) + 0.5) / 16.0, c);
                        let q = super::Rect::point(u, v);
                        let side = if scalar == "f64" {
                            trim.place(&cells, q, band)
                        } else {
                            trim.place(&wide_cells, q, band)
                        };
                        !matches!(side, Side::Near(_))
                    })
                    .count();
                assert_eq!(
                    sided,
                    0,
                    "far channel {far}, {scalar}, ε {:e}: {sided} of 16 queries on the trim \
                     got a side",
                    band.zero()
                );
            }
        }
    }
}

/// **The far trim pose pushed further**: [`far_sheet`] at `c = 1e6`, a
/// domain two units wide a million from zero, at `f64` and ε `1e-12`:
/// every query on the image still reads near, the move by the domain's
/// start exact (Sterbenz) for every point of the trim.
#[test]
fn a_query_on_a_trim_curve_a_million_out_is_given_no_side() {
    use super::bezier_pieces;
    let c = 1e6;
    for far in [1, 0] {
        let (chart, image, domain, at) = far_sheet(c, far);
        let origin = [domain.u.0, domain.v.0];
        let trim = far_trim(
            bezier_pieces(&image, 0.0, 1.0, origin).unwrap(),
            domain,
            origin,
            &at,
            c,
        );
        let cells = bezier_cells(&chart).unwrap();
        let sided = (0..16)
            .filter(|k| {
                let [u, v] = at(0.25 + 0.5 * (f64::from(*k) + 0.5) / 16.0, c);
                !matches!(
                    trim.place(&cells, super::Rect::point(u, v), tight_band()),
                    Side::Near(_)
                )
            })
            .count();
        assert_eq!(
            sided, 0,
            "far channel {far}: {sided} of 16 queries got a side"
        );
    }
}

/// **A halving is the kernel's cut at the half, bit for bit**
/// ([`super::Piece::halves`]): a rational Bézier image of degree two to
/// four, halved, is the image's pieces over `[0, ½]` and `[½, 1]`
/// ([`super::bezier_pieces`], Boehm's insertions at the half through the
/// kernel's plans), every node to the bit, so the halves' shared end is
/// the one the pieces either side of it share. Red where the halving
/// spells the step otherwise than [`geom_core::spline::SpanLocate::homogeneous_step`]
/// (`SPLINE_TRIM_MUTANT=spline-trim-step-reordered`).
#[test]
fn a_halving_is_the_kernels_cut_at_the_half_bit_for_bit() {
    use super::bezier_pieces;
    let mut rng = test_utils::fuzz::start("spline-trim-halving-bits");
    let replay = test_utils::fuzz::replay();
    let bits = |p: &super::Piece| -> Vec<[(u64, u64); 3]> {
        p.net
            .iter()
            .map(|h| h.map(|(lo, hi)| (lo.to_bits(), hi.to_bits())))
            .collect()
    };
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
        let whole = bezier_pieces(&image, 0.0, 1.0, origin).unwrap();
        let (left, right) = whole[0].halves();
        let cut = (
            bezier_pieces(&image, 0.0, 0.5, origin).unwrap(),
            bezier_pieces(&image, 0.5, 1.0, origin).unwrap(),
        );
        assert_eq!(
            bits(&left),
            bits(&cut.0[0]),
            "case {case}, degree {p}: the left half, {replay}"
        );
        assert_eq!(
            bits(&right),
            bits(&cut.1[0]),
            "case {case}, degree {p}: the right half, {replay}"
        );
    }
}

/// **A query on a wide `Interval` trim image is given no side**: the far
/// trim row's image at `Interval`, every control's `v` a bracket
/// `[c − 4e-11, c + 4e-11]`, so the line `v = c + 3e-11` is one of the
/// curves it stands for; a query on that line is within the band of the
/// trim. The piece's box is the hull of its nodes' enclosures, and only
/// their width keeps the query near (the box of the nodes' middles, the
/// query reads in: `SPLINE_TRIM_MUTANT=spline-trim-node-middle`).
#[test]
fn a_query_on_a_wide_interval_trim_image_is_given_no_side() {
    use super::bezier_pieces;
    let (c, a) = (1e3, 1e3);
    let chart = NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(vec![c - 1.0, c - 1.0, c + 1.0, c + 1.0], 1).unwrap(),
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, a, 0.0),
            Point3::new(a, 0.0, 0.0),
            Point3::new(a, a, 0.0),
        ],
        vec![1.0; 4],
    )
    .unwrap();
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
    .map_scalar(|x| {
        if (x - c).abs() < 1.0 {
            geom_core::Interval::from_bounds(x - w, x + w)
        } else {
            lift(x)
        }
    });
    let domain = super::Rect {
        u: (0.0, 1.0),
        v: (c - 1.0, c + 1.0),
    };
    let origin = [0.0, c - 1.0];
    let at = |near: f64, along: f64| [near, along];
    let trim = far_trim(
        bezier_pieces(&image, 0.0, 1.0, origin.map(lift)).unwrap(),
        domain,
        origin,
        at,
        c,
    );
    let cells = bezier_cells(&chart.map_scalar(lift)).unwrap();
    let mut sided = 0;
    for k in 0..64 {
        let u = 0.25 + 0.5 * (k as f64 + 0.5) / 64.0;
        let q = super::Rect::point(u, c + 3e-11);
        if !matches!(trim.place(&cells, q, tight_band()), Side::Near(_)) {
            sided += 1;
        }
    }
    assert_eq!(
        sided, 0,
        "{sided} of 64 queries on a member of the trim got a side"
    );
}

/// **A piece with a weight not positive has no box**
/// ([`super::Piece::bbox`]): the control box holds a rational piece only
/// where every weight is positive, so the box asks the sign of each
/// weight's bracket. A segment whose second weight is `−1`, one whose
/// second weight is `0`, and one whose second weight's bracket reaches
/// `0`, have no box; the same segment at weight `1` has one.
#[test]
fn a_piece_with_a_weight_not_positive_has_no_box() {
    use super::Piece;
    let at = |w: (f64, f64)| Piece {
        net: vec![Piece::vertex([0.0, 0.0]), [w, w, w]],
    };
    for w in [(-1.0, -1.0), (0.0, 0.0), (0.0, 1.0)] {
        let b = at(w).bbox();
        assert!(b.is_none(), "a weight {w:?} gives the box {b:?}");
    }
    assert!(
        at((1.0, 1.0)).bbox().is_some(),
        "a positive weight has a box"
    );
}

/// **A piece with a coordinate of no value has no box**
/// ([`super::Piece::bbox`]): a NaN end of a channel's bracket refuses,
/// and is not dropped by the hull's fold.
#[test]
fn a_piece_with_a_nan_coordinate_has_no_box() {
    use super::Piece;
    let piece = Piece {
        net: vec![
            [(0.0, 0.0), (0.0, f64::NAN), (1.0, 1.0)],
            Piece::vertex([1.0, 1.0]),
        ],
    };
    let b = piece.bbox();
    assert!(b.is_none(), "a NaN coordinate gives the box {b:?}");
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
