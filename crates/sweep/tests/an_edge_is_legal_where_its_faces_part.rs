//! **An edge is legal where its faces part over the shorter one's run, and
//! a crease where they do so however they bend** (`crates/topo/README.md`,
//! "How the wedge at an edge is read"), on whole bodies through the doors
//! that build them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_brep::Convexity::{Concave, Convex};
use geom_core::{Arc2, Point2, Point3, Tol};
use profile::{Profile, ProfileLoop, RawLoop as _, Segment, SketchPlane, test_support::bulge_loop};
use sweep::{ExtrudeError, ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, EdgeClass, FinishedBody as _};

/// The outline `(x, y, bulge)` extruded to a unit.
#[track_caller]
fn swept(outline: &[(f64, f64, f64)]) -> Result<AtRestBody<f64>, ExtrudeError> {
    let chain = outline
        .iter()
        .map(|&(x, y, bulge)| (Point2::new(x, y), bulge))
        .collect();
    extruded(bulge_loop(chain))
}

/// `outline` extruded to a unit.
#[track_caller]
fn extruded(outline: ProfileLoop<f64>) -> Result<AtRestBody<f64>, ExtrudeError> {
    let tol = Tol::witness();
    let profile = Profile::new(SketchPlane::xy(), vec![outline])
        .validate(tol)
        .unwrap_or_else(|e| panic!("a valid profile: {e:?}"));
    extrude(&profile, Extrusion::straight(1.0, ExtrudeSide::Along), tol).map(|built| built.body)
}

/// The class kept of the upright edge over `(x, y)`.
fn class_over(body: &AtRestBody<f64>, (x, y): (f64, f64)) -> EdgeClass {
    let over = |v| {
        let p: Point3<f64> = topo::readback::vertex_point(body, v).unwrap();
        (p.x - x).hypot(p.y - y) < 1e-12
    };
    let edge = body
        .edges()
        .map(|(edge, _)| edge)
        .find(|&edge| {
            let (a, b) = body.edge_vertices(edge).unwrap();
            over(a) && over(b)
        })
        .expect("an upright edge over the point");
    body.edge_class(edge).expect("a finished body's class")
}

/// A unit wall and one `width` wide that leaves it at `slope`.
fn beside_a_strip(width: f64, slope: f64) -> AtRestBody<f64> {
    swept(&[
        (-1.0, 0.0, 0.0),
        (0.0, 0.0, 0.0),
        (width, width * slope, 0.0),
        (width, 1.0, 0.0),
        (-1.0, 1.0, 0.0),
    ])
    .expect("the walls run on")
}

/// **A strip is a crease where its own width shows it**: one `100ε` wide at
/// a slope of `0.5`, and one a millimetre wide at `1e5·ε`, part from the wall
/// beside them by `45ε` and `100ε`. (A profile refuses a strip that parts in
/// the band before it is swept.)
#[test]
fn a_strip_is_a_crease_by_its_own_width() {
    let eps = Tol::witness().eps();
    let at = |width, slope| class_over(&beside_a_strip(width, slope), (0.0, 0.0));
    for (width, slope) in [(100.0 * eps, 0.5), (1e-3, 1e5 * eps)] {
        assert!(
            matches!(at(width, slope), EdgeClass::Crease(_)),
            "{width} {slope}"
        );
    }
}

/// **A cut that shortens an edge's shorter face reads its class again**: two
/// walls that part by `30ε` over the shorter one's unit are a crease, and once
/// that wall is cut back to a tenth of it they part by `3ε` and are none. The
/// edge itself is untouched, and so is its faces' reach, which is the other
/// wall's three. *Breaks if* the class is read off anything kept of the edge that
/// does not hold how far the shorter face runs.
#[test]
fn a_cut_that_shortens_the_shorter_face_reads_the_class_again() {
    let tol = Tol::witness();
    let whole = swept(&[
        (-3.0, 0.0, 0.0),
        (0.0, 0.0, 0.0),
        (1.0, 30.0 * tol.eps(), 0.0),
        (1.0, 1.0, 0.0),
        (-3.0, 1.0, 0.0),
    ])
    .expect("the walls run on");
    let at = |body| class_over(body, (0.0, 0.0));
    assert!(matches!(at(&whole), EdgeClass::Crease(_)));
    let tool = sweep::test_support::brick::<f64>((0.1, 2.0), (-1.0, 2.0), (-1.0, 2.0), tol);
    let tool = sweep::test_support::at_rest(&tool, tol);
    let cut = match topo::subtract(&whole, &tool, tol).unwrap() {
        topo::BooleanResult::Body(cut) => cut.body,
        other => panic!("one body: {other:?}"),
    };
    assert_eq!(at(&cut), EdgeClass::Open);
}

/// **A wall that bends back within the band is no crease**: a millimetre's
/// round wall that leaves the flat at `1e-4` parts from it by
/// `sin²θ·r/2 = ε/200` and no more, where `sin θ·r` is `100ε`. It stands, its
/// turn not told; and at a right angle, by half the radius, it is a corner.
#[test]
fn a_round_wall_is_a_crease_by_what_its_bend_leaves() {
    let r = 1e6 * Tol::witness().eps();
    let off: f64 = 1e-4;
    let (cx, cy) = (-r * off.sin(), r * off.cos());
    let bulge = ((FRAC_PI_2 - off) / 4.0).tan();
    let body = swept(&[
        (-1.0, 0.0, 0.0),
        (0.0, 0.0, bulge),
        (cx + r, cy, 0.0),
        (cx + r + 1.0, cy, 0.0),
        (cx + r + 1.0, cy + 1.0, 0.0),
        (-1.0, cy + 1.0, 0.0),
    ])
    .expect("the walls run on");
    assert_eq!(class_over(&body, (0.0, 0.0)), EdgeClass::Open);
    let square = swept(&[
        (-r - 1.0, 0.0, 0.0),
        (0.0, 0.0, (PI / 8.0).tan()),
        (-r, r, 0.0),
        (-r, r + 1.0, 0.0),
        (-r - 1.0, r + 1.0, 0.0),
    ])
    .expect("the joint is a corner");
    assert_eq!(class_over(&square, (0.0, 0.0)), EdgeClass::Crease(Convex));
}

/// The blade between a wall of radius 1 and one of radius ½ inside it, which
/// leave the origin at `lean` past tangent and are cut off `width` along; or,
/// `slit`, the block that such a blade is cut out of.
fn blade(width: f64, lean: f64, slit: bool) -> ProfileLoop<f64> {
    let p = Point2::new;
    let o = p(0.0, 0.0);
    let line = |x, y| (p(x, y), Segment::Line);
    // The wall of radius `r` at `turn` past tangent: its far end, and the arc
    // out to it.
    let wall = |r: f64, turn: f64| {
        let centre = p(-r * turn.sin(), r * turn.cos());
        let end = p(
            width,
            centre.y - (r * r - (width - centre.x).powi(2)).sqrt(),
        );
        let at = |q: Point2<f64>| (q.y - centre.y).atan2(q.x - centre.x);
        let sweep = at(end) - at(o);
        let arc = move |sweep| {
            Segment::Arc(Arc2 {
                centre,
                radius: r,
                sweep,
            })
        };
        (end, arc(sweep), arc(-sweep))
    };
    let (low, out, back) = wall(1.0, 0.0);
    let (high, inner_out, inner_back) = wall(0.5, lean);
    ProfileLoop::new(if slit {
        vec![
            (o, inner_out),
            (high, Segment::Line),
            line(width, 1.0),
            line(-1.0, 1.0),
            line(-1.0, -1.0),
            line(width, -1.0),
            (low, back),
        ]
    } else {
        vec![(o, out), (low, Segment::Line), (high, inner_back)]
    })
}

/// **A blade stands by its thickness, and so does its slit**, `3ε` or `300ε`
/// of angle off tangent at its edge, in the band or past it: at a
/// tenth wide, and so narrow that it is `50ε` thick at its thickest. The turn
/// is the material's, whether or not a class is read. (Leaned the other way
/// the outline crosses itself beside the edge, and is no profile.) At ε
/// `1e-6` the profile door may read the joint's own turn, in band where the
/// angle over the width is, and refuse it typed.
#[test]
fn a_blade_and_its_slit_stand_where_they_are_thick() {
    let eps = Tol::witness().eps();
    let narrow = (100.0 * eps).sqrt();
    for width in [0.1, narrow] {
        for lean in [3.0 * eps, 300.0 * eps] {
            for (slit, side) in [(false, Convex), (true, Concave)] {
                let what = format!("{width} wide, {lean} off, slit {slit}");
                let outline = blade(width, lean, slit);
                let profile = Profile::new(SketchPlane::xy(), vec![outline.clone()]);
                if let Err(profile::ProfileError::Escalated {
                    gate: profile::Gate::PathJunctionTurn,
                    ..
                }) = profile.validate(Tol::witness())
                {
                    assert!(
                        eps > 1e-7 && lean * width < 10.0 * eps,
                        "{what}: no profile"
                    );
                    continue;
                }
                let body = extruded(outline).unwrap_or_else(|e| panic!("{what}: {e}"));
                let class = class_over(&body, (0.0, 0.0));
                let turn = class.turn().unwrap_or_else(|| panic!("{what}: {class:?}"));
                let want = if side == Convex {
                    topo::EdgeTurn::Convex
                } else {
                    topo::EdgeTurn::Concave
                };
                assert_eq!(turn, want, "{what}: {class:?}");
            }
        }
    }
}
