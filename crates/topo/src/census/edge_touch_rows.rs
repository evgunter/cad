//! **What makes an edge–face record a tie at one point**
//! ([`super::ties::self_ties`]): a half-disc post a metre tall and a cube of
//! its own solid standing against its wall, taller than it both ways, so that
//! each of the post's rim arcs touches the cube's face at a point inside both.
//! The wall and the face touch along the ruling between those two points.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::ties::{SelfTies, self_ties};
use super::*;
use crate::rest_facts::TiePoint;
use crate::test_support_fixtures::mapped_cube;
use crate::validate::UnreadTie;
use geom_core::{Tol, Vec3};

/// The post's radius.
const R: f64 = 0.8;
/// The touch's azimuth on the post.
const THETA: f64 = 0.7;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A post of radius `r` with a block against its wall at the azimuth `theta`,
/// `gap` off it (into it where negative), one solid. The block reaches
/// `half` along the tangent each way and half a metre past the post each
/// way up, away from it by `deep` (over it where negative, so that the post
/// stands in its material).
struct Stand {
    body: Body<f64>,
    wall: FaceKey,
    /// The block's face on the wall.
    near: FaceKey,
    /// The block's other faces.
    rest: Vec<FaceKey>,
    /// The post's arcs, the bottom one first.
    arcs: [EdgeKey; 2],
}

fn stand(r: f64, theta: f64, gap: f64, half: f64, deep: f64) -> Stand {
    let tol = Tol::witness();
    let mut body = crate::tier3_tests::half_disc(r, 1.0, (0.0, 0.0, 0.0), false, tol);
    let post: BTreeSet<FaceKey> = body.faces.keys().collect();
    let n = Vec3::new(theta.cos(), theta.sin(), 0.0);
    let (t, z) = (Vec3::unit_z().cross(n), Vec3::unit_z());
    let corner = Point3::origin() + n * (r + gap) - t * half - z * 0.5;
    // Turned over where the block reaches back over the post, so that the
    // cube is mapped with its hand kept.
    let (across, from) = if deep > 0.0 {
        (t * (2.0 * half), corner)
    } else {
        (t * (-2.0 * half), corner + t * (2.0 * half))
    };
    let part = mapped_cube::<f64>(
        move |u, v, w| from + n * (deep * u) + across * v + z * (2.0 * w),
        tol,
    );
    let keep = body.solids.keys().next().unwrap();
    let gone = crate::instance::graft_disjoint(&mut body, &part).unwrap();
    for sh in body.solids.remove(gone).unwrap().shells {
        body.shells[sh].solid = keep;
        body.solids[keep].shells.push(sh);
    }
    body.solid_provenance.remove(gone);
    let is_wall = |&f: &FaceKey| matches!(body.face_surface(f), Ok(geom::Surface::Cylinder { .. }));
    let wall = post.iter().copied().find(is_wall).unwrap();
    let (near, rest): (Vec<FaceKey>, _) = (body.faces.keys())
        .filter(|f| !post.contains(f))
        .partition(|&f| {
            let m = crate::face_normal::face_outward_normal(&body, f)
                .unwrap()
                .vec();
            m.dot(n) * deep < -0.5 * deep.abs()
        });
    let arcs = [0.0, 1.0].map(|h| {
        (body.edges.keys())
            .find(|&e| {
                let (a, _) = body.edge_vertices(e).unwrap();
                let low = (body.points[body.vertices[a].point].z - h).abs() < 1e-9;
                low && on_circle(&body, e)
            })
            .unwrap()
    });
    Stand {
        body,
        wall,
        near: near[0],
        rest,
        arcs,
    }
}

/// The ties `body` reads of the records `pairs`.
fn read(body: &Body<f64>, pairs: &[(crate::Cell, crate::Cell)]) -> SelfTies<f64> {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::boolean::{Contact, ContactRecords};
    use crate::coincidence::{Backing, Cited, Cites};
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let records: ContactRecords = pairs
        .iter()
        .map(|&(x, y)| {
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            let record = Contact::new(body, x, y).unwrap();
            Cited::new(record, Cites::one(Backing::Decided(0)))
        })
        .collect();
    self_ties(body, &records, false, band())
}

fn on(e: EdgeKey, f: FaceKey) -> (crate::Cell, crate::Cell) {
    (crate::Cell::Edge(e), crate::Cell::Face(f))
}

/// **Each arc is tied at its own point, off the block's face both ways, and
/// the touch line ends at the two**, and the sides at both read as a rest.
/// With an arc's record gone the line has an end off the record. Red where
/// the point is not a tie, its place is not the confirm's, a line cannot end
/// at one, or the link cannot read a face that holds the end inside it.
#[test]
fn a_rims_touch_is_tied_where_its_record_is_confirmed() {
    let s = stand(R, THETA, 0.0, 0.5, 1.0);
    let line = (crate::Cell::Face(s.wall), crate::Cell::Face(s.near));
    let got = read(
        &s.body,
        &[line, on(s.arcs[0], s.near), on(s.arcs[1], s.near)],
    );
    assert!(got.unread.is_empty() && got.sides.is_empty(), "{got:?}");
    let n = Vec3::new(THETA.cos(), THETA.sin(), 0.0);
    assert_eq!(got.ties.edge_touches.len(), 2, "{got:?}");
    for (touch, h) in got.ties.edge_touches.iter().zip([0.0, 1.0]) {
        let want = Point3::origin() + n * R + Vec3::unit_z() * h;
        assert!((touch.at - want).norm() < 1e-9, "{touch:?}");
        let at = s
            .body
            .stored_curve(touch.edge)
            .unwrap()
            .carrier()
            .eval(touch.t);
        assert!((at - want).norm() < 1e-9, "at its parameter: {touch:?}");
        assert!(touch.sides.iter().all(|k| k.outward()), "{touch:?}");
        let ways = touch.sides.map(|k| k.from_start());
        assert_ne!(ways[0], ways[1], "one each way: {touch:?}");
    }
    let [line_tie] = &got.ties.touches[..] else {
        panic!("one touch line: {got:?}");
    };
    let mut ends = line_tie.ends;
    ends.sort();
    assert_eq!(ends, [TiePoint::Touch(0), TiePoint::Touch(1)]);
    let got = read(&s.body, &[line, on(s.arcs[0], s.near)]);
    assert!(
        matches!(got.unread[..], [(_, _, UnreadTie::FaceFaceEndUnrecorded)]),
        "{got:?}"
    );
}

/// **A record that is not of a touch makes no tie**: the block sunk into the
/// post or standing off it past the band, the touch at the arc's own end, a
/// vertex's, and a record that names another of the block's faces. Red where
/// the tie is made without the confirm's reading.
#[test]
fn a_record_of_no_touch_makes_no_tie() {
    let eps = Tol::witness().eps();
    let deep = [3.0 * eps, 30.0 * eps, (30.0 * eps).max(1e-6), 1e-2];
    let off = deep.iter().flat_map(|&d| [-d, d]);
    for gap in off {
        let s = stand(R, THETA, gap, 0.5, 1.0);
        let got = read(&s.body, &[on(s.arcs[0], s.near)]);
        assert!(got.ties.edge_touches.is_empty(), "{gap:e} off: {got:?}");
        assert!(!got.unread.is_empty(), "{gap:e} off: {got:?}");
    }
    let end = stand(R, 0.0, 0.0, 0.5, 1.0);
    let got = read(&end.body, &[on(end.arcs[0], end.near)]);
    assert!(
        got.ties.edge_touches.is_empty(),
        "at the arc's end: {got:?}"
    );
    assert!(!got.unread.is_empty(), "at the arc's end: {got:?}");
    let s = stand(R, THETA, 0.0, 0.5, 1.0);
    for &f in &s.rest {
        let got = read(&s.body, &[on(s.arcs[0], f)]);
        assert!(got.ties.edge_touches.is_empty(), "{f:?}: {got:?}");
    }
}

/// **A post standing in the block's own material is tied, on the inner side,
/// and does not rest**: the arc touches the block's face from behind. Red
/// where the tie's side is taken for the material's, which is the link's to
/// read.
#[test]
fn a_touch_from_the_material_side_does_not_rest() {
    let s = stand(R, THETA, 0.0, 2.0, -3.0);
    let line = (crate::Cell::Face(s.wall), crate::Cell::Face(s.near));
    let got = read(
        &s.body,
        &[line, on(s.arcs[0], s.near), on(s.arcs[1], s.near)],
    );
    for touch in &got.ties.edge_touches {
        assert!(touch.sides.iter().all(|k| !k.outward()), "{touch:?}");
    }
    assert!(
        !got.unread.is_empty() || !got.sides.is_empty(),
        "the post in the block: {got:?}"
    );
}

/// **An arc not decided off the face within the face's own run makes no
/// tie**: the block's face so narrow that the arc parts from it by 3 ε, in
/// band, or by a third of ε. Red where the arm reaches past the face, or a
/// bend not decided is kept.
#[test]
fn an_arc_that_hugs_the_face_as_far_as_it_runs_is_no_tie() {
    let eps = Tol::witness().eps();
    for parting in [3.0 * eps, eps / 3.0] {
        // The arc parts from the face by `half²/2R` where it leaves it.
        let half = (2.0 * R * parting).sqrt();
        let s = stand(R, THETA, 0.0, half, 1.0);
        let got = read(&s.body, &[on(s.arcs[0], s.near)]);
        assert!(got.ties.edge_touches.is_empty(), "{parting:e}: {got:?}");
        assert!(
            matches!(got.unread[..], [(_, _, UnreadTie::EdgeFaceFlat)]),
            "{parting:e}: {got:?}"
        );
    }
}
