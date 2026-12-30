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

/// The class kept of the joint between two walls of radius 1, each `0.6`
/// round, which leave the origin `kink` off tangent; or,
/// `hollow`, of the same joint with the material on the other side.
fn class_of_two_walls(kink: f64, hollow: bool) -> EdgeClass {
    let p = Point2::new;
    let o = p(0.0, 0.0);
    // The two walls bulge upward and fall away from the origin on either side
    // of it, the right one `kink` steeper than the left goes on.
    let centre = [p(0.0, -1.0), p(-kink.sin(), -kink.cos())];
    let arc = |centre, sweep| {
        Segment::Arc(Arc2 {
            centre,
            radius: 1.0,
            sweep,
        })
    };
    let turn: f64 = 0.6;
    let left = p(-turn.sin(), turn.cos() - 1.0);
    let right = p(
        centre[1].x + (kink + turn).sin(),
        centre[1].y + (kink + turn).cos(),
    );
    let line = |x, y| (p(x, y), Segment::Line);
    let outline = if hollow {
        vec![
            (left, arc(centre[0], -turn)),
            (o, arc(centre[1], -turn)),
            (right, Segment::Line),
            line(right.x, 1.0),
            line(left.x, 1.0),
        ]
    } else {
        vec![
            (right, arc(centre[1], turn)),
            (o, arc(centre[0], turn)),
            (left, Segment::Line),
            line(left.x, -1.0),
            line(right.x, -1.0),
        ]
    };
    let body = extruded(ProfileLoop::new(outline)).expect("two walls stand");
    class_over(&body, (0.0, 0.0))
}

/// **Walls that bend one way are told by how they bend from each other**: two
/// of one radius on one ruling do not bend apart at all, so a kink parts them
/// by its sine times their run, past `30ε` here, where a bend of each added to
/// the other's would leave `sin²θ/4`, under `10ε`. The same with the material
/// on either side. Red where the two bends are added anywhere on the way.
#[test]
fn a_kink_between_two_walls_of_one_radius_is_a_crease() {
    let eps = Tol::witness().eps();
    let most = (4.0 * 5.0 * eps).sqrt();
    for kink in [60.0 * eps, (60.0 * eps * most).sqrt(), most] {
        assert_eq!(class_of_two_walls(kink, false), EdgeClass::Crease(Convex));
        assert_eq!(class_of_two_walls(kink, true), EdgeClass::Crease(Concave));
    }
}

/// **A crescent's tips are corners once it is thicker than the band**: two
/// walls that bend one way meet at its tips and are `12ε` to `1000ε` apart
/// midway, whichever of them is the sharper by a little or by half.
#[test]
fn a_crescents_tips_are_corners_by_its_thickness() {
    let eps = Tol::witness().eps();
    for thick in [12.0, 40.0, 1000.0] {
        for (k1, k2) in [(1.3, 1.0), (10.0, 5.0), (20.0, 19.0), (83.5, 75.4)] {
            let chord: f64 = (8.0 * thick * eps / (k1 - k2)).sqrt();
            if chord * k1 > 1.5 {
                continue;
            }
            let bulge = |k: f64| {
                let r = 1.0 / k;
                2.0 * (r - (r * r - 0.25 * chord * chord).sqrt()) / chord
            };
            let body = swept(&[(0.0, 0.0, bulge(k1)), (chord, 0.0, -bulge(k2))])
                .unwrap_or_else(|e| panic!("{thick}ε, {k1} {k2}: {e}"));
            for tip in [0.0, chord] {
                assert_eq!(
                    class_over(&body, (tip, 0.0)),
                    EdgeClass::Crease(Convex),
                    "{thick}ε, {k1} {k2}"
                );
            }
        }
    }
}

/// **A ball cut by a rod that reaches past it by a hair stands**: the section
/// is one closed loop with a narrow waist, and the faces it bounds run as far
/// as their widest place, so the edge is a corner all along it. The rod's near
/// ruling passes `12ε`, `100ε` and a millimetre outside the ball. Red (a
/// refusal for want of a run) where the loop's middle is read at its waist.
#[test]
fn a_ball_cut_by_a_rod_that_passes_it_by_a_hair_stands() {
    let tol = Tol::witness();
    let rod = Profile::new(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, -2.0)),
        vec![bulge_loop(vec![
            (Point2::new(-0.5, 0.0), 1.0),
            (Point2::new(0.5, 0.0), 1.0),
        ])],
    )
    .validate(tol)
    .expect("a disc");
    let rod = extrude(&rod, Extrusion::straight(4.0, ExtrudeSide::Along), tol)
        .expect("a rod")
        .body;
    for past in [12.0 * tol.eps(), 100.0 * tol.eps(), 1e-3] {
        let ball = sweep::test_support::ball_poled(
            1.0,
            geom_core::Vec3::new(0.5 + past, 0.0, 0.0),
            geom_core::Vec3::unit_z(),
            tol,
        );
        let ball = sweep::test_support::at_rest(&ball, tol);
        for (what, cut) in [
            ("less", topo::subtract(&ball, &rod, tol)),
            ("and", topo::intersect(&ball, &rod, tol)),
        ] {
            let cut = match cut.unwrap_or_else(|e| panic!("{what} {past:e}: {e}")) {
                topo::BooleanResult::Body(cut) => cut.body,
                other => panic!("{what} {past:e}: one body: {other:?}"),
            };
            let classes: Vec<_> = cut.edges().filter_map(|(e, _)| cut.edge_class(e)).collect();
            assert!(
                classes.contains(&EdgeClass::Crease(Convex))
                    && classes
                        .iter()
                        .all(|c| matches!(c, EdgeClass::Crease(Convex) | EdgeClass::Seam)),
                "{what} {past:e}: {classes:?}"
            );
        }
    }
}
