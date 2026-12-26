//! **One region per face, on a spline chart** (tier 3;
//! `topo::one_region`): a box whose top and bottom stand on flat spline
//! sheets, with pockets sunk from the top through the Euler doors, so where
//! a pocket's mouth lies or which way it runs is what is wrong with a body.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{NurbsSurface, Surface};
use geom_brep::EdgeCurveSpec;
use geom_core::spline::KnotVector;
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{Extrusion, extrude};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite, Rechart};
use topo::{Body, FaceKey, LoopBoundary, LoopKey, ValidationError};

fn tol() -> Tol {
    Tol::witness()
}

/// The top's height, and half the box's sides.
const TOP: f64 = 0.5;
const HALF: f64 = 2.0;

/// The box, on planes, and its top face.
fn boxed() -> (Body<f64>, FaceKey) {
    let square = [(-HALF, -HALF), (HALF, -HALF), (HALF, HALF), (-HALF, HALF)]
        .map(|(x, y)| (Point2::new(x, y), 0.0));
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, -TOP));
    let profile = Profile::new(plane, vec![bulge_loop(square.to_vec())])
        .validate(tol())
        .unwrap();
    let along = Extrusion::Vector(Vec3::new(0.0, 0.0, 2.0 * TOP));
    let body = Body::clone(&extrude(&profile, along, tol()).unwrap().body);
    let top = body
        .faces()
        .map(|(face, _)| face)
        .find(|&face| level(&body, face).is_some_and(|(z, up)| up && z > 0.0));
    (body, top.unwrap())
}

/// The height of a level plane face, and whether its chart's normal points
/// up; `None` for any other face.
fn level(body: &Body<f64>, face: FaceKey) -> Option<(f64, bool)> {
    match body.face_surface(face) {
        Ok(Surface::Plane { frame }) if frame.axis().z.abs() > 0.5 => {
            Some((frame.origin().z, frame.axis().z > 0.0))
        }
        _ => None,
    }
}

/// `body`, its level faces at `±TOP` moved from their planes onto flat
/// sheets twelve metres a side.
fn sheeted(mut body: Body<f64>) -> Body<f64> {
    let knots = || KnotVector::bezier(1, (0.0, 1.0)).unwrap();
    let charts: Vec<_> = body
        .faces()
        .filter_map(|(face, record)| {
            let (z, up) = level(&body, face).filter(|(z, _)| (z.abs() - TOP).abs() < 1e-6)?;
            // `S_u × S_v` is the plane's own normal.
            let net = [(-6.0, -6.0), (-6.0, 6.0), (6.0, -6.0), (6.0, 6.0)].map(|(a, b)| {
                let (x, y) = if up { (a, b) } else { (b, a) };
                Point3::new(x, y, z)
            });
            let sheet = NurbsSurface::new(knots(), knots(), net.to_vec(), vec![1.0; 4]).unwrap();
            Some(Rechart::new(
                Surface::Nurbs(Arc::new(sheet)),
                face,
                record.sense,
            ))
        })
        .collect();
    assert_eq!(charts.len(), 2, "a top and a bottom");
    let specs = topo::construction::Redescription::keeping_curves(
        body.carried_redescriptions(&charts).unwrap(),
    );
    body.set_face_surfaces_describing(charts, &specs, tol())
        .unwrap();
    body
}

/// The square of half-side `r` about `(x, y)`, counterclockwise from
/// above.
fn square((x, y): (f64, f64), r: f64) -> [(f64, f64); 4] {
    [
        (x - r, y - r),
        (x + r, y - r),
        (x + r, y + r),
        (x - r, y + r),
    ]
}

/// The surface of a face not planed yet.
const PENDING: FaceSurface<f64> = FaceSurface::Pending {
    sense: geom_brep::FaceSense::ALONG,
};

/// **A pocket sunk from `face`**, its mouth's corners in the order the
/// pocket's loop walks them, and the ring its mouth leaves on `face`. Grown
/// off the outer loop wherever it lies: the Euler doors read no geometry.
/// Its faces are left pending ([`plane_the_pending`]).
fn sink(body: &mut Body<f64>, face: FaceKey, corners: [(f64, f64); 4]) -> LoopKey {
    let outer = body.get_face(face).unwrap().outer;
    let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the outer loop is a cycle")
    };
    let mouth = corners.map(|(x, y)| Point3::new(x, y, TOP));
    let floor = corners.map(|(x, y)| Point3::new(x, y, TOP / 2.0));
    let line = EdgeCurveSpec::line_between;
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let strut = body.mev_line(fan(first), mouth[0], tol()).unwrap();
    let mut tip = strut.he_minus;
    let mut round = Vec::new();
    for i in 0..3 {
        let side = line(mouth[i], mouth[i + 1]);
        let made = body.mev(fan(tip), mouth[i + 1], side, tol()).unwrap();
        tip = made.he_minus;
        round.push(made.he_plus);
    }
    let site = MefSite::Chords {
        he1: round[0],
        he2: tip,
    };
    let close = body
        .mef(site, line(mouth[0], mouth[3]), PENDING, tol())
        .unwrap();
    round.push(close.he_minus);
    let ring = body.kemr(strut.he_plus, strut.he_minus).unwrap().ring;
    // A drop from each corner, then a wall between each two.
    let drops: Vec<_> = (0..4)
        .map(|i| {
            body.mev(fan(round[i]), floor[i], line(mouth[i], floor[i]), tol())
                .unwrap()
                .he_minus
        })
        .collect();
    let mut last = drops[0];
    for i in 0..4 {
        let j = (i + 1) % 4;
        let site = MefSite::Chords {
            he1: drops[i],
            he2: if j == 0 { last } else { drops[j] },
        };
        let wall = body
            .mef(site, line(floor[i], floor[j]), PENDING, tol())
            .unwrap();
        if i == 0 {
            last = wall.he_plus;
        }
    }
    ring
}

/// Each pending face on the plane of its corners, outward.
fn plane_the_pending(body: &mut Body<f64>) {
    let pending: Vec<_> = body
        .faces()
        .filter(|(face, _)| body.face_surface(*face).is_err())
        .map(|(face, record)| (face, record.outer))
        .collect();
    for (face, outer) in pending {
        let corners: Vec<_> = body
            .loop_vertices(outer)
            .unwrap()
            .into_iter()
            .map(|v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap())
            .collect();
        let plane = FaceSurface::New {
            surface: topo::test_support::plane(&corners, tol()),
            sense: geom_brep::FaceSense::ALONG,
        };
        body.set_face_surface(face, plane).unwrap();
    }
}

/// The box with pockets sunk from `windows` on its top, that face, its
/// outer loop and the rings, and what tier 3 finds.
struct Planted {
    face: FaceKey,
    outer: LoopKey,
    rings: Vec<LoopKey>,
    found: Vec<ValidationError>,
}

fn planted(windows: &[[(f64, f64); 4]]) -> Planted {
    let (mut body, face) = boxed();
    let rings = windows.iter().map(|w| sink(&mut body, face, *w)).collect();
    plane_the_pending(&mut body);
    let edges: Vec<_> = body.edges().map(|(edge, _)| edge).collect();
    for edge in edges {
        body.describe_at_rest(edge, tol()).unwrap();
    }
    let mut body = sheeted(body);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    Planted {
        face,
        outer: body.get_face(face).unwrap().outer,
        rings,
        found: topo::validate_geometric(&body, tol())
            .err()
            .unwrap_or_default(),
    }
}

fn backwards(mut corners: [(f64, f64); 4]) -> [(f64, f64); 4] {
    corners.reverse();
    corners
}

/// Honest windows, one, two, and one a hundred escalations inside the
/// outline.
#[test]
fn windows_inside_the_outline_and_apart_validate() {
    let near = HALF - 0.5 - 100.0 * Band::linear(tol()).unwrap().escalate();
    for windows in [
        vec![square((0.0, 0.0), 0.5)],
        vec![square((-1.0, 0.3), 0.5), square((0.7, 0.0), 0.8)],
        vec![square((near, 0.0), 0.5)],
    ] {
        assert_eq!(planted(&windows).found, [], "{windows:?}");
    }
}

/// A window wholly off the face: its ring is outside the outer loop. Check 6
/// finds points wound round either way, so it reads no side either.
#[test]
fn a_window_off_the_face_refuses_as_outside() {
    let got = planted(&[square((3.5, 0.0), 0.5)]);
    assert!(
        matches!(
            &got.found[..],
            [unread, ValidationError::RingOutsideOuter { face, ring, .. }]
                if *unread == no_one_region(got.face)
                    && *face == got.face
                    && *ring == got.rings[0]
        ),
        "{:?}",
        got.found
    );
}

/// Check 6's refusal of a face whose loops bound no one region.
fn no_one_region(face: topo::FaceKey) -> ValidationError {
    ValidationError::CurvedSideUnread {
        face,
        why: topo::CurvedSideWhy::NoOneRegion,
    }
}

/// A window walked the other way: its ring runs as the outer loop does, so
/// they wind twice round a point of it, and check 6 reads no side either.
#[test]
fn a_window_wound_as_the_outline_refuses_as_wound_with_the_face() {
    let got = planted(&[backwards(square((0.0, 0.0), 0.5))]);
    let (face, ring) = (got.face, got.rings[0]);
    assert_eq!(
        got.found,
        [
            no_one_region(face),
            ValidationError::RingWoundWithFace { face, ring }
        ]
    );
}

/// A window across the outline, and one across another window: check 9
/// reads the two loops in space and names the edges that meet, and the
/// region arm, which reads them in the chart, adds no second finding of the
/// pair. Check 6 finds points wound round otherwise, so it reads no side.
#[test]
fn loops_that_cross_refuse_as_meeting() {
    let across = planted(&[square((1.8, 0.0), 0.5)]);
    assert!(
        matches!(
            across.found[..],
            [ref unread, ValidationError::RingMeetsOuter {
                face,
                ring,
                contact: topo::RingContact::EdgesMeet { .. },
            }] if *unread == no_one_region(across.face)
                && face == across.face
                && ring == across.rings[0]
        ),
        "{:?}",
        across.found
    );
    let two = planted(&[square((0.0, 0.0), 0.5), square((0.6, 0.3), 0.5)]);
    assert!(
        matches!(
            two.found[..],
            [ref unread, ValidationError::RingMeetsRing {
                face,
                ring,
                other,
                contact: topo::RingPairContact::EdgesMeet { .. },
            }] if *unread == no_one_region(two.face)
                && face == two.face
                && (ring == two.rings[1] && other == two.rings[0]
                    || ring == two.rings[0] && other == two.rings[1])
        ),
        "{:?}",
        two.found
    );
}

/// A window inside another. Check 6 reads no side of it either.
#[test]
fn a_window_inside_a_window_refuses_as_nested() {
    let got = planted(&[square((0.0, 0.0), 1.0), square((0.1, 0.0), 0.3)]);
    assert!(
        matches!(
            &got.found[..],
            [unread, ValidationError::RingInsideRing { face, ring, other, .. }]
                if *unread == no_one_region(got.face)
                    && *face == got.face
                    && *ring == got.rings[1]
                    && *other == got.rings[0]
        ),
        "{:?}",
        got.found
    );
}

/// A window whose side stands in the band of the outline's, inside it or
/// off the face, or of another window's: one finding of the region arm,
/// though where the ring lies is then undecided or outside too. Off the
/// face, check 6 reads no side as well.
#[test]
fn a_gap_in_the_band_refuses_as_undecided() {
    let band = Band::linear(tol()).unwrap();
    let gap = f64::midpoint(band.zero(), band.escalate());
    for (x, inside) in [(HALF - 0.5 - gap, true), (HALF + 0.5 + gap, false)] {
        let got = planted(&[square((x, 0.0), 0.5)]);
        let unread = no_one_region(got.face);
        assert_eq!(got.found.contains(&unread), !inside, "{x}");
        let of_the_region: Vec<_> = got.found.iter().filter(|&e| *e != unread).collect();
        assert!(
            matches!(
                of_the_region[..],
                [ValidationError::RingContactEscalated { face, ring, .. }]
                    if *face == got.face && *ring == got.rings[0]
            ),
            "{x}: {:?}",
            got.found
        );
    }
    let got = planted(&[square((-0.5, 0.0), 0.5), square((0.5 + gap, 0.0), 0.5)]);
    assert!(
        matches!(
            got.found[..],
            [ValidationError::RingPairContactEscalated { face, ring, other, .. }]
                if face == got.face && ring == got.rings[1] && other == got.rings[0]
        ),
        "{:?}",
        got.found
    );
}
