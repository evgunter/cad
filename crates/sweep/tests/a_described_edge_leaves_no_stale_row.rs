//! **Describing an edge again leaves none of its rows stale**
//! (`docs/DESIGN.md`, `[one-way.places]`): a door that moves an edge's
//! carrier or interval re-mints the edge's rows or drops them, on a spline
//! chart and on a half-minted face alike, and the finish derives what is
//! absent. A description that restates the stored carrier and interval
//! keeps its rows.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Frame, Line};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, StatedCurve};
use geom_core::{Band, Point2, Tol};
use profile::RawLoop;
use sweep::test_support::{
    corners, finished, lofted_cylinder, prism_at, revolved_about_y, stacked_at,
};
use sweep::{Revolution, Section};
use topo::construction::Construct;
use topo::{AtRestBody, Body, CurveGeom, EdgeKey, HalfEdgeKey};

use super::common::latitude_seam::two_arc_sphere;

fn tol() -> Tol {
    Tol::witness()
}

/// The loft of square sections of half-width `1, 1.4, 1` at `z = 0, 1, 2`,
/// degree 2: half-width `1 + 0.8z − 0.4z²`.
fn loft() -> AtRestBody<f64> {
    let square = |r: f64| {
        let corners = [(-r, -r), (r, -r), (r, r), (-r, r)];
        RawLoop::polygon(corners.map(|(x, y)| Point2::new(x, y)))
    };
    let sections: Vec<Section> = [1.0, 1.4, 1.0].map(|r| vec![square(r)]).to_vec();
    let body = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("the loft builds")
    .body
    .into_body();
    finished("the loft", body, tol())
}

fn halves(body: &Body<f64>, edge: EdgeKey) -> [HalfEdgeKey; 2] {
    let e = body.get_edge(edge).unwrap();
    [e.he_plus, e.he_minus]
}

fn params(body: &Body<f64>, edge: EdgeKey) -> (f64, f64) {
    let curve = body.get_edge(edge).unwrap().curve;
    let curve = body.get_curve_geom(curve).and_then(CurveGeom::certified);
    curve.unwrap().params()
}

fn stored_spec(body: &Body<f64>, edge: EdgeKey) -> EdgeCurveSpec<f64> {
    let curve = body.get_edge(edge).unwrap().curve;
    let curve = body.get_curve_geom(curve).and_then(CurveGeom::certified);
    curve.unwrap().restated_spec()
}

/// `spec`'s edge on a carrier that names each point `by` further on: a
/// line from another origin, a circle from another seam. `None` on any
/// other carrier. A stated image is over the old parameters, so the door
/// derives it.
fn renamed(spec: EdgeCurveSpec<f64>, by: f64) -> Option<EdgeCurveSpec<f64>> {
    let carrier = match spec.carrier.curve() {
        Curve3::Line(l) => Curve3::Line(Line {
            origin: l.origin - l.dir.get() * by,
            dir: l.dir,
        }),
        Curve3::Circle(c) => {
            Curve3::Circle(c.placed(|at| Frame::new(at.origin(), at.axis(), at.radial(-by).get())))
        }
        _ => return None,
    };
    let description = match spec.description {
        EdgeDescriptionSpec::Chart { surface, wrap, .. } => EdgeDescriptionSpec::Chart {
            surface,
            image: None,
            wrap,
            declared: None,
        },
        other => other,
    };
    Some(EdgeCurveSpec {
        description,
        carrier: StatedCurve::new(carrier),
        param_start: spec.param_start + by,
        param_end: spec.param_end + by,
    })
}

/// Every stored row and element, by half-edge.
fn rows(body: &Body<f64>) -> Vec<String> {
    let row = |(he, _)| format!("{he:?} {:?} {:?}", body.pcurve(he), body.joint(he));
    body.half_edges().map(row).collect()
}

/// Holds `body` to storing no row of `edge` over another interval, and to
/// completing with the rows a derivation of every face from nothing writes,
/// each of which tier 3's pass takes.
fn holds_no_stale_row(told: &str, body: Body<f64>, edge: EdgeKey) {
    for he in halves(&body, edge) {
        if let Some(row) = body.pcurve(he) {
            assert_eq!(row.params(), params(&body, edge), "{told}: a stale row");
        }
    }
    let mut bare = body.clone();
    for he in body.half_edges().map(|(he, _)| he) {
        bare.detach_pcurve(he);
        bare.detach_joint(he);
    }
    let [kept, whole] = [body, bare].map(|b| {
        topo::test_support::completed(b, tol()).unwrap_or_else(|e| panic!("{told}: {e:?}"))
    });
    let found = topo::pcurves::validate_pcurves(&kept, Band::linear(tol()).unwrap());
    assert!(found.is_empty(), "{told}: {found:?}");
    assert_eq!(rows(&kept), rows(&whole), "{told}");
}

/// `body`, and `body` with each face that bounds `edge` half-minted: the
/// row and element of one half-edge on another edge gone.
fn whole_and_half_minted(body: &Body<f64>, edge: EdgeKey) -> [(&'static str, Body<f64>); 2] {
    let mut half = body.clone();
    for he in halves(body, edge) {
        let mut at = body.get_half_edge(he).unwrap().next;
        while body.get_half_edge(at).unwrap().edge == edge && at != he {
            at = body.get_half_edge(at).unwrap().next;
        }
        let other = body.get_half_edge(at).unwrap();
        // The one after, so that a joint beside the edge keeps its element.
        let gone = if body.get_half_edge(other.next).unwrap().edge == edge {
            at
        } else {
            other.next
        };
        half.detach_pcurve(gone);
        half.detach_joint(gone);
    }
    [("complete", body.clone()), ("half-minted", half)]
}

fn bodies() -> [(&'static str, Body<f64>); 2] {
    [
        ("the loft", loft().into_body()),
        ("the sphere", two_arc_sphere()),
    ]
}

/// **`set_edge_curve`**, on every straight and round edge of a loft and of
/// a sphere cut on a latitude, each face complete and half-minted. Red
/// where the door keeps the rows of a face its site mint does not write.
#[test]
fn an_edge_described_on_another_interval_keeps_no_row_of_the_old_one() {
    for (name, body) in bodies() {
        let mut described = 0;
        for edge in body.edges().map(|(e, _)| e) {
            let Some(spec) = renamed(stored_spec(&body, edge), 0.375) else {
                continue;
            };
            for (state, mut body) in whole_and_half_minted(&body, edge) {
                let told = format!("{name}, {state}, {edge:?}");
                body.set_edge_curve(edge, spec.clone(), tol())
                    .unwrap_or_else(|e| panic!("{told}: {e:?}"));
                holds_no_stale_row(&told, body, edge);
                described += 1;
            }
        }
        assert!(described >= 6, "{name}: {described} descriptions");
    }
}

/// **`kev_describing`**, taking back a split of every edge of the same
/// bodies: the kept edge grows from a part of its interval to the whole.
/// Red as the row above, and on the sphere where the site mint decides
/// the grown edge's joint at the vertex the kill takes away, and not at
/// the pole the edge then reaches.
#[test]
fn an_edge_grown_by_a_kill_keeps_no_row_of_its_part() {
    for (name, body) in bodies() {
        for edge in body.edges().map(|(e, _)| e) {
            let (spec, (t0, t1)) = (stored_spec(&body, edge), params(&body, edge));
            for at in [0.25, 0.75] {
                let mut split = body.clone();
                let made = split
                    .split_edge(edge, t0 + at * (t1 - t0), tol())
                    .unwrap_or_else(|e| panic!("{name}, {edge:?}: {e:?}"));
                for (state, mut body) in whole_and_half_minted(&split, edge) {
                    let told = format!("{name}, {state}, {edge:?} from {at}");
                    body.kev_describing(made.he_minus, &[(edge, spec.clone())], tol())
                        .unwrap_or_else(|e| panic!("{told}: {e:?}"));
                    holds_no_stale_row(&told, body, edge);
                }
            }
        }
    }
}

/// The unit ball about the `y` axis cut by the plane `x + y = 1`: its rim
/// is a circle through the ball's pole, neither a meridian nor a latitude,
/// so its image reads an end there as stated.
fn ball_cut_through_its_pole() -> Body<f64> {
    let ball = vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)];
    let ball = finished(
        "the ball",
        revolved_about_y(ball, Revolution::Full, tol()),
        tol(),
    );
    let side = [(3.0, -2.0), (-2.0, 3.0), (-6.0, -1.0), (-1.0, -6.0)]
        .map(|(x, y)| (Point2::new(x, y), 0.0))
        .to_vec();
    let block = finished("the block", prism_at(side, -2.0, 4.0, tol()), tol());
    let cut = topo::intersect(&ball, &block, tol()).unwrap();
    cut.body().unwrap().body.clone().into_body()
}

/// A cone, a ball and a ring, each whole and as a wedge, and a cylinder
/// whose walls are splines bounded by arcs.
fn round_bodies() -> Vec<(&'static str, Body<f64>)> {
    let cone = || corners(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.5)]);
    let ball = || vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)];
    let ring = || vec![(Point2::new(2.0, -0.5), 1.0), (Point2::new(2.0, 0.5), 1.0)];
    let wedge = Revolution::Partial(2.0);
    [
        ("a cone", revolved_about_y(cone(), Revolution::Full, tol())),
        ("a cone's wedge", revolved_about_y(cone(), wedge, tol())),
        ("a ball", revolved_about_y(ball(), Revolution::Full, tol())),
        ("a ball's wedge", revolved_about_y(ball(), wedge, tol())),
        ("a ring", revolved_about_y(ring(), Revolution::Full, tol())),
        ("a ring's wedge", revolved_about_y(ring(), wedge, tol())),
        ("the two-arc sphere", two_arc_sphere()),
        ("a lofted cylinder", lofted_cylinder(1.0, tol())),
        ("a ball cut through its pole", ball_cut_through_its_pole()),
    ]
    .into_iter()
    .map(|(name, body)| (name, topo::test_support::completed(body, tol()).unwrap()))
    .collect()
}

/// **`set_edge_curve` on round charts, twice over**: each line and circle
/// of [`round_bodies`] on a carrier renamed by less and by more than half a
/// turn, and by whole turns, and then given that curve again.
#[test]
fn a_round_charts_edge_described_twice_keeps_no_stale_row() {
    for (name, body) in round_bodies() {
        let mut described = 0;
        for edge in body.edges().map(|(e, _)| e) {
            for by in [0.375, 4.0, -4.0] {
                let Some(spec) = renamed(stored_spec(&body, edge), by) else {
                    continue;
                };
                for (state, mut body) in whole_and_half_minted(&body, edge) {
                    for time in ["once", "twice"] {
                        let told = format!("{name}, {state}, {edge:?} by {by}, {time}");
                        body.set_edge_curve(edge, spec.clone(), tol())
                            .unwrap_or_else(|e| panic!("{told}: {e:?}"));
                        holds_no_stale_row(&told, body.clone(), edge);
                        described += 1;
                    }
                }
            }
        }
        assert!(described > 0, "{name}: no edge was described");
    }
}

/// **`kev_describing` on round charts, whichever piece of the split it
/// kills.** Red on a cone where the grown edge's joint is decided at the
/// vertex the kill takes away and not at the apex, and on a half-minted
/// ring, wedge and sphere where the element out of the grown edge's half is
/// kept (`LoopDiscontinuity`).
#[test]
fn a_round_charts_edge_grown_by_a_kill_keeps_no_stale_row() {
    for (name, body) in round_bodies() {
        for edge in body.edges().map(|(e, _)| e) {
            let (spec, (t0, t1)) = (stored_spec(&body, edge), params(&body, edge));
            for at in [0.25, 0.75] {
                let mut split = body.clone();
                let made = split
                    .split_edge(edge, t0 + at * (t1 - t0), tol())
                    .unwrap_or_else(|e| panic!("{name}, {edge:?}: {e:?}"));
                let first = halves(&split, edge)[0];
                for (kill, kept) in [(made.he_minus, edge), (first, made.new_edge)] {
                    for (state, mut body) in whole_and_half_minted(&split, kept) {
                        let told = format!("{name}, {state}, {edge:?} at {at}, {kept:?} kept");
                        body.kev_describing(kill, &[(kept, spec.clone())], tol())
                            .unwrap_or_else(|e| panic!("{told}: {e:?}"));
                        holds_no_stale_row(&told, body, kept);
                    }
                }
            }
        }
    }
}

/// **An edge that grows to a pole on a tilted circle is minted by the
/// kill.** Each piece of a split of each edge is killed, on a ball cut
/// through its pole, and the kill leaves every row the finish would
/// derive. Red where the site mint reads the ends of the grown edge's image
/// where they were before the kill: it then writes no row of the face, which
/// the completion the rows above run would hide.
#[test]
fn an_edge_grown_to_a_pole_off_its_meridians_is_minted_by_the_kill() {
    let body = ball_cut_through_its_pole();
    for edge in body.edges().map(|(e, _)| e) {
        let (spec, (t0, t1)) = (stored_spec(&body, edge), params(&body, edge));
        let mut split = body.clone();
        let made = split.split_edge(edge, 0.5 * (t0 + t1), tol()).unwrap();
        let first = halves(&split, edge)[0];
        for (kill, kept) in [(made.he_minus, edge), (first, made.new_edge)] {
            let told = format!("{edge:?}, {kept:?} kept");
            let mut body = split.clone();
            body.kev_describing(kill, &[(kept, spec.clone())], tol())
                .unwrap_or_else(|e| panic!("{told}: {e:?}"));
            let whole = topo::test_support::completed(body.clone(), tol()).unwrap();
            assert_eq!(rows(&body), rows(&whole), "{told}");
        }
    }
}

/// **A restatement keeps the rows it finds**: every edge of the loft
/// restated under the description it stores, though the site mint derives
/// no row of a wall. Red where the door drops the rows of a carrier and
/// interval that did not move.
#[test]
fn an_edge_restated_keeps_its_rows() {
    let body = loft().into_body();
    let before = rows(&body);
    for edge in body.edges().map(|(e, _)| e) {
        let mut body = body.clone();
        let description = stored_spec(&body, edge).description;
        body.restate_stored_edge(edge, description, tol()).unwrap();
        assert_eq!(rows(&body), before, "{edge:?}");
    }
}

/// **A block whose side ends partway along a loft's end rim meets it.**
/// The block's side `x = 1` holds the top rim over `y ∈ [0, b]`, and the
/// piece of the rim it keeps starts inside the rim, so it is described
/// again over another interval than the wall's row was stated over. The
/// common part is the loft past `x = 1` over the block's `y` and `z`:
/// `b · ∫ (0.8z − 0.4z²) dz`.
#[test]
fn a_block_holding_part_of_a_lofts_rim_meets_it() {
    let loft = loft();
    // Twice what they read at 1.37e-12, 1e-9 and 1e-6: the volume's distance
    // from the integral, and the width the enclosure claims.
    let eps = tol().eps();
    let (off, wide) = (6e-8 + 2e2 * eps, 7e-7 + 2.6e3 * eps);
    let primitive = |z: f64| 0.4 * z * z - 0.4 / 3.0 * z * z * z;
    for (b, z0) in [(0.9, 0.9), (1.0, 0.9), (1.0, -1.0)] {
        let corners = [(1.0, 0.0), (3.0, 0.0), (3.0, b), (1.0, b)]
            .map(|(x, y)| (Point2::new(x, y), 0.0))
            .to_vec();
        let block = finished("the block", prism_at(corners, z0, 3.0 - z0, tol()), tol());
        let want = b * (primitive(2.0) - primitive(z0.max(0.0)));
        let orders = [
            ("loft ∩ block", &loft, &block),
            ("block ∩ loft", &block, &loft),
        ];
        // Each pose in one order, and the first in both.
        for (told, x, y) in orders.into_iter().take(if b < 1.0 { 2 } else { 1 }) {
            let told = format!("{told}, y to {b}, z from {z0}");
            let got = topo::intersect(x, y, tol()).unwrap_or_else(|e| panic!("{told}: {e:?}"));
            let part = &got.body().unwrap_or_else(|| panic!("{told}: empty")).body;
            let resolution = topo::test_support::pinned_resolution(tol());
            let read = topo::mass_properties(part, tol(), resolution)
                .unwrap_or_else(|e| panic!("{told}: {e:?}"))
                .enclosure;
            assert!(
                (read.volume - want).abs() <= off && read.volume_pad <= wide,
                "{told}: {} ± {:e}, and the integral is {want}",
                read.volume,
                read.volume_pad
            );
        }
    }
}
