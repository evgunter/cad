//! **A tangency piece beside a pair piece of one seam joins, and the
//! joined edge stores what the must-carry rule reads over it**
//! (`topo::boolean::edge_join`, the carrier arm). The seam is the rounded shoulder's tangent ruling (the
//! unit cylinder against its tangent plane, `wedge_end_doors`' fixture),
//! which the cut stores as the row that the two share. It is restated by
//! hand as their tangency and cut in two by `split_edge`; one piece is
//! restated as the pair, the description `split_edge` stores on a piece
//! whose own span reads the rule under-determined. The two are one curve
//! through their vertex, so the join makes them one edge, asks the rule
//! over the whole ruling, and stores the tangency it demands, valid at
//! rest: the hand-stated pair was a defect before the join, and is gone
//! after it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop};
use sweep::test_support::{finished, sketch_at};
use sweep::{ExtrudeSide, Extruded, Extrusion, extrude};
use topo::construction::Construct;
use topo::{Body, EdgeKey};

fn tol() -> Tol {
    Tol::witness()
}

fn extruded(loops: Vec<ProfileLoop<f64>>, h: f64) -> Extruded<f64> {
    let profile = Profile::new(sketch_at(0.0), loops)
        .validate(tol())
        .expect("the fixture's profile validates");
    extrude(&profile, Extrusion::straight(h, ExtrudeSide::Along), tol())
        .expect("the fixture extrudes")
}

/// The wall piece of the rounded shoulder `h` deep, cut at `y = 1`
/// along the wall's tangent ruling (`wedge_end_doors`' `shoulder` and
/// `shoulder_cut`).
fn wall(h: f64) -> Body<f64> {
    let bulge = (std::f64::consts::PI / 8.0).tan();
    let outline = bulge_loop(vec![
        (Point2::new(-1.0, 0.0), 0.0),
        (Point2::new(2.0, 0.0), 0.0),
        (Point2::new(2.0, 2.0), 0.0),
        (Point2::new(0.0, 2.0), 0.0),
        (Point2::new(0.0, 1.0), bulge),
    ]);
    let shoulder = finished("the shoulder", extruded(vec![outline], h).body, tol());
    let cut = topo::test_support::split_plane(
        Point3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        tol(),
    );
    topo::split(&shoulder, &cut, tol())
        .expect("the shoulder cuts at its seam")
        .above
        .body()
        .expect("material on the wall's side")
        .clone()
        .into_body()
}

/// The edges on the tangent ruling `x = 0, y = 1`.
fn ruling(body: &Body<f64>) -> Vec<EdgeKey> {
    let eps = tol().eps();
    let on = |p: Point3<f64>| p.x.abs() <= eps && (p.y - 1.0).abs() <= eps;
    let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    body.edges()
        .filter(|&(k, _)| {
            let (start, end) = body.edge_vertices(k).unwrap();
            on(point(start)) && on(point(end))
        })
        .map(|(k, _)| k)
        .collect()
}

fn curve(body: &Body<f64>, e: EdgeKey) -> geom_brep::EdgeCurve<f64> {
    body.get_curve_geom(body.get_edge(e).unwrap().curve)
        .and_then(topo::CurveGeom::certified)
        .unwrap()
        .clone()
}

fn arm(body: &Body<f64>, e: EdgeKey) -> &'static str {
    match curve(body, e).description() {
        geom_brep::EdgeDescription::TangentIntersection { .. } => "TangentIntersection",
        geom_brep::EdgeDescription::OnPair { .. } => "OnPair",
        d @ geom_brep::EdgeDescription::Intersection { .. } if d.shared_row().is_some() => {
            "SharedRow"
        }
        geom_brep::EdgeDescription::Intersection { .. } => "Intersection",
        geom_brep::EdgeDescription::Chart(_) => "Chart",
        geom_brep::EdgeDescription::Scaffold(_) => "Scaffold",
    }
}

#[test]
fn a_tangency_piece_beside_a_pair_piece_joins_into_the_tangency() {
    let unit = (2.0 * tol().eps()).sqrt();
    let mut body = wall(7.0 * unit);
    let [seam] = ruling(&body)[..] else {
        panic!("one seam on the ruling")
    };
    let row = curve(&body, seam);
    assert_eq!(arm(&body, seam), "SharedRow", "the seam is its walls' row");
    let pair = row.description().pair().expect("the row names its pair");
    let (t0, t1) = row.params();
    let tangency = row.restated_as(geom_brep::EdgeDescriptionSpec::TangentIntersection {
        pair,
        witness: row.mid_point(),
    });
    body.set_edge_curve(seam, tangency, tol())
        .expect("the tangency certifies");
    let piece = body
        .split_edge(seam, t0 + (t1 - t0) * 0.3, tol())
        .expect("the seam splits")
        .new_edge;
    let stated = curve(&body, piece);
    body.set_edge_curve(piece, stated.restated_on_pair(pair), tol())
        .expect("the pair certifies by incidence");
    let mut arms: Vec<_> = ruling(&body).into_iter().map(|e| arm(&body, e)).collect();
    arms.sort_unstable();
    assert_eq!(
        arms,
        ["OnPair", "TangentIntersection"],
        "a tangency piece beside a pair piece"
    );
    let band = geom_core::Band::linear(tol()).unwrap();
    let joins = body
        .join_edges(band, tol())
        .unwrap_or_else(|e| panic!("the pieces join, got {e:?}"));
    assert_eq!(joins.len(), 1, "one join, at the cut");
    let [joined] = ruling(&body)[..] else {
        panic!("one seam on the ruling after the join")
    };
    assert_eq!(
        arm(&body, joined),
        "TangentIntersection",
        "the rule over the joined ruling demands the tangency"
    );
    assert_eq!(
        topo::validate_geometric(&body, tol()),
        Ok(()),
        "the joined wall is valid at rest"
    );
}
