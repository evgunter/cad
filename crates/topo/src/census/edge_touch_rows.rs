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
    stand_from(-0.5, r, theta, gap, half, deep)
}

/// [`stand`], the block's foot at `low`, two metres tall.
fn stand_from(low: f64, r: f64, theta: f64, gap: f64, half: f64, deep: f64) -> Stand {
    let tol = Tol::witness();
    let mut body = crate::tier3_tests::half_disc(r, 1.0, (0.0, 0.0, 0.0), false, tol);
    let post: BTreeSet<FaceKey> = body.faces.keys().collect();
    let n = Vec3::new(theta.cos(), theta.sin(), 0.0);
    let (t, z) = (Vec3::unit_z().cross(n), Vec3::unit_z());
    let corner = Point3::origin() + n * (r + gap) - t * half + z * low;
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
    let is_wall = |&f: &FaceKey| {
        matches!(
            body.proven_face(f).surface(),
            Ok(geom::Surface::Cylinder { .. })
        )
    };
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
    self_ties(body, &recorded(body, pairs), false, band())
}

/// A record of each of `pairs`, each decided.
// engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
fn recorded(body: &Body<f64>, pairs: &[(crate::Cell, crate::Cell)]) -> crate::ContactRecords {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::Contact;
    use crate::coincidence::{Backing, Cited, Cites};
    pairs
        .iter()
        .map(|&(x, y)| {
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            let record = Contact::new(body, x, y).unwrap();
            Cited::new(record, Cites::one(Backing::Decided(0)))
        })
        .collect()
}

/// What keeps the gate from certifying `body`, one solid, on the records
/// `pairs`, asked in the gate's order: a record the confirm refuses, a record
/// that is no tie, the sides at a tie, the embedding question. `None` where it
/// certifies.
fn kept_from_rest(body: &Body<f64>, pairs: &[(crate::Cell, crate::Cell)]) -> Option<String> {
    let records = recorded(body, pairs);
    let confirm = confirm_only(body, &records, band(), None);
    if !confirm.refused.is_empty() || !confirm.no_lane.is_empty() {
        return Some(format!("confirm: {:?}", confirm.refused));
    }
    let read = self_ties(body, &records, false, band());
    if !read.sides.is_empty() {
        return Some(format!("sides: {:?}", read.sides));
    }
    if !read.unread.is_empty() {
        return Some(format!("no tie: {:?}", read.unread));
    }
    let mut facts = crate::Geometric::fixture(body).facts().clone();
    facts.keep_record_ties(read.ties);
    let of = crate::Geometric::new(body, std::sync::Arc::new(facts));
    let faces = body.faces.keys().collect();
    let (every, budgets) = (
        crate::clearance::Asked::Every,
        crate::clearance::GATE_BUDGETS,
    );
    match crate::clearance::embedded_at_rest(&of, faces, every, band(), budgets).verdict {
        crate::clearance::Embedding::Embedded => None,
        answer => Some(format!("question: {answer:?}")),
    }
}

/// Whether the gate's answer `got` ([`kept_from_rest`]) is a refusal by its
/// step `by`.
fn told(got: &Option<String>, by: &str) -> bool {
    got.as_ref()
        .is_some_and(|why| why.starts_with(&format!("{by}:")))
}

/// `body` turned 1.1 rad about an axis off every other, and how.
fn turned(body: &Body<f64>) -> (Body<f64>, geom_core::Affine3<f64>) {
    let turn = geom_core::test_support::askew(1.1);
    let map = geom_core::test_support::rigid(&turn, Tol::witness());
    (crate::transform_rigid(body, &map).unwrap(), turn)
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
    let still = geom_core::Affine3::translation(Vec3::zero());
    for (body, place) in [(s.body.clone(), still), turned(&s.body)] {
        let got = read(&body, &[line, on(s.arcs[0], s.near), on(s.arcs[1], s.near)]);
        assert!(got.unread.is_empty() && got.sides.is_empty(), "{got:?}");
        let n = Vec3::new(THETA.cos(), THETA.sin(), 0.0);
        assert_eq!(got.ties.edge_touches.len(), 2, "{got:?}");
        for (touch, h) in got.ties.edge_touches.iter().zip([0.0, 1.0]) {
            let want = place.transform_point(Point3::origin() + n * R + Vec3::unit_z() * h);
            assert!((touch.at - want).norm() < 1e-9, "{touch:?}");
            let curve = body.stored_curve(touch.edge).unwrap();
            let at = curve.carrier().eval(touch.t);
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
        let got = read(&body, &[line, on(s.arcs[0], s.near)]);
        assert!(
            matches!(got.unread[..], [(_, _, UnreadTie::FaceFaceEndUnrecorded)]),
            "{got:?}"
        );
    }
}

/// **A record that is not of a touch makes no tie**: the block sunk into the
/// post or standing off it, in band or past it, the touch at the arc's own
/// end, a vertex's, and a record that names another of the block's faces. A
/// gap in band refuses by the confirm's own escalation, and is not taken for
/// an edge along the face. Red where the tie is made without the confirm's
/// reading, or what the confirm could not decide is dropped.
#[test]
fn a_record_of_no_touch_makes_no_tie() {
    let eps = Tol::witness().eps();
    let deep = [3.0 * eps, 30.0 * eps, (30.0 * eps).max(1e-6), 1e-2];
    let off = deep.iter().flat_map(|&d| [-d, d]);
    for gap in off {
        let s = stand(R, THETA, gap, 0.5, 1.0);
        for body in [&s.body, &turned(&s.body).0] {
            let got = read(body, &[on(s.arcs[0], s.near)]);
            assert!(got.ties.edge_touches.is_empty(), "{gap:e} off: {got:?}");
            let escalated =
                |f: &ValidationError| matches!(f, ValidationError::CensusEscalated { .. });
            if gap.abs() < band().escalate() {
                let named = got.sides.iter().any(escalated) && got.unread.is_empty();
                assert!(named, "{gap:e} off, in band: {got:?}");
            } else {
                assert!(!got.unread.is_empty(), "{gap:e} off: {got:?}");
            }
        }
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
    // The block's foot half way up the post: the bottom arc touches the plane
    // of the block's face below the face itself, and the top one the face.
    let high = stand_from(0.5, R, THETA, 0.0, 0.5, 1.0);
    let got = read(&high.body, &[on(high.arcs[0], high.near)]);
    assert!(got.ties.edge_touches.is_empty(), "off the face: {got:?}");
    assert!(!got.unread.is_empty(), "off the face: {got:?}");
    let got = read(&high.body, &[on(high.arcs[1], high.near)]);
    assert_eq!(got.ties.edge_touches.len(), 1, "on it: {got:?}");
}

/// **A tie moves with its body** ([`crate::Tier3Facts::moved`]): turned and
/// mirrored, what is kept of the two arcs' touches is what the image's own
/// reading of the records makes of them, the point, the parameter and each
/// way's side. Red if a carry leaves the point where it was, or a reflection
/// the sides on the half-edges that run the other way.
#[test]
fn a_touch_moves_with_its_body() {
    let tol = Tol::witness();
    let s = stand(R, THETA, 0.0, 0.5, 1.0);
    let line = (crate::Cell::Face(s.wall), crate::Cell::Face(s.near));
    let records = [line, on(s.arcs[0], s.near), on(s.arcs[1], s.near)];
    let mut facts = crate::Tier3Facts::default();
    facts.keep_record_ties(read(&s.body, &records).ties);
    let (body, turn) = turned(&s.body);
    let (through, axis) = (Point3::new(0.1, -0.2, 0.3), Vec3::new(0.3, -0.5, 0.8));
    let mirror = crate::Reflection::across(through, axis, tol).unwrap();
    let mut image = crate::mirror::mirror_body(&s.body, &mirror, tol).unwrap();
    crate::finish::complete_in_place(&mut image, tol).unwrap();
    let across = crate::Isometry::Improper(mirror).to_affine();
    for (what, image, map, reflected) in [
        ("turned", body, turn, false),
        ("mirrored", image, across, true),
    ] {
        let kept = facts.moved(&s.body, &map, reflected).unwrap();
        let (kept, want) = (kept.record_ties(), read(&image, &records).ties);
        assert_eq!(want.edge_touches.len(), 2, "{what}: {want:?}");
        assert_eq!(kept.edge_touches.len(), 2, "{what}: {kept:?}");
        for (a, b) in kept.edge_touches.iter().zip(&want.edge_touches) {
            assert_eq!((a.edge, a.face), (b.edge, b.face), "{what}");
            assert!((a.at - b.at).norm() < 1e-9, "{what}: {a:?}, {b:?}");
            assert!((a.t - b.t).abs() < 1e-9, "{what}: {a:?}, {b:?}");
            let sides = |t: &crate::rest_facts::EdgeTouch<f64>| {
                let mut sides = t.sides.map(|k| {
                    let way = (k.side(), k.from_start());
                    (way, k.edge(), k.face(), k.outward())
                });
                sides.sort();
                sides
            };
            assert_eq!(sides(a), sides(b), "{what}");
        }
        let gap = (kept.touches[0].at - want.touches[0].at).norm();
        assert!(gap < 1e-9, "{what}: the line's point, {gap:e} off");
    }
}

/// **A post standing in the block's own material is tied, on the inner side,
/// and does not rest**: the arcs touch the block's face from behind. Both are
/// ties, and the link at each does not read. Red where the tie's side is taken
/// for the material's, which is the link's to read, and the link is not asked.
#[test]
fn a_touch_from_the_material_side_does_not_rest() {
    let s = stand(R, THETA, 0.0, 2.0, -3.0);
    let line = (crate::Cell::Face(s.wall), crate::Cell::Face(s.near));
    let got = read(
        &s.body,
        &[line, on(s.arcs[0], s.near), on(s.arcs[1], s.near)],
    );
    assert_eq!(got.ties.edge_touches.len(), 2, "{got:?}");
    for touch in &got.ties.edge_touches {
        assert!(touch.sides.iter().all(|k| !k.outward()), "{touch:?}");
    }
    let unread =
        |f: &ValidationError| matches!(f, ValidationError::BoundaryCrossesItselfUndecided { .. });
    assert!(
        got.sides.len() == 2 && got.sides.iter().all(unread) && got.unread.is_empty(),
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

/// The tilt of [`tilted_disc`]'s disc.
const TILT: f64 = 0.8;

/// A disc of radius `r` tilted by [`TILT`] in a round post, one solid, its rim
/// tangent to the post's wall from inside at `(0, R, 1/2)`: the body, the
/// disc's arc through the point, a quarter turn of it each way, and the wall.
fn tilted_disc(r: f64) -> (Body<f64>, EdgeKey, FaceKey) {
    let tol = Tol::witness();
    let mut body = crate::tier3_tests::half_disc(R, 1.0, (0.0, 0.0, 0.0), false, tol);
    let post: BTreeSet<EdgeKey> = body.edges.keys().collect();
    let disc = crate::tier3_tests::half_disc(r, 0.01, (0.0, 0.0, 0.0), false, tol);
    let tilt = geom_core::Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), TILT);
    let off = geom_core::Affine3::translation(Vec3::new(0.0, R - r, 0.5));
    let rigid = |m| geom_core::test_support::rigid(&m, tol);
    let disc = crate::transform_rigid(&disc, &rigid(tilt)).unwrap();
    let disc = crate::transform_rigid(&disc, &rigid(off)).unwrap();
    let keep = body.solids.keys().next().unwrap();
    let gone = crate::instance::graft_disjoint(&mut body, &disc).unwrap();
    for sh in body.solids.remove(gone).unwrap().shells {
        body.shells[sh].solid = keep;
        body.solids[keep].shells.push(sh);
    }
    body.solid_provenance.remove(gone);
    let touch = Point3::new(0.0, R, 0.5);
    let arc = (body.edges.keys())
        .filter(|e| !post.contains(e) && on_circle(&body, *e))
        .find(|&e| {
            let circle = body.stored_curve(e).unwrap().carrier().as_circle();
            let frame = circle.unwrap().frame();
            ((touch - frame.origin()).norm() - r).abs() < 1e-9
                && (touch - frame.origin()).dot(frame.axis()).abs() < 1e-9
        })
        .expect("the disc's arc through the point");
    let wall = (body.faces.keys())
        .find(|&f| {
            matches!(body.proven_face(f).surface(), Ok(geom::Surface::Cylinder { radius, .. })
                    if (radius.get() - R).abs() < 1e-12)
        })
        .unwrap();
    (body, arc, wall)
}

/// **An arc tangent to a wall whose circle leans across the wall's axis makes
/// no tie**, whether it goes through the wall further round (1e-2
/// past it a quarter turn on) or stays clear inside all along: the
/// confirm does not decide the touch of an oblique circle on a cylinder
/// (`work/embedgate/an-oblique-circle-touching-a-cylinder-is-read-as-no-touch.md`).
/// Once it does, the clear one here is a tie, and the one that goes through
/// still none.
#[test]
fn an_oblique_arc_on_a_wall_makes_no_tie() {
    // In the disc's plane the wall is an ellipse of half axes `R` and
    // `R / cos TILT`. An arc of radius `r` about `(0, R − r)`, tangent to it at
    // `(0, R)`, is on the wall a quarter turn on at `r = 2R / (1 + cos² TILT)`,
    // and as much past it as `r` is past that, to first order.
    let through = 2.0 * R / (1.0 + TILT.cos().powi(2));
    for r in [through + 1e-2, R / 2.0] {
        let (body, arc, wall) = tilted_disc(r);
        let got = read(&body, &[on(arc, wall)]);
        assert!(got.ties.edge_touches.is_empty(), "radius {r}: {got:?}");
        assert!(got.unread.is_empty(), "radius {r}: {got:?}");
        assert!(
            matches!(got.sides[..], [ValidationError::CensusEscalated { .. }]),
            "radius {r}: {got:?}"
        );
    }
}

/// **An arc tied end to end to another makes no touch of its own**: a second
/// post under the first, its top arc on the first's bottom one, the two tied
/// at their ends and along. Without the two arcs' record the touch is a tie.
/// Red where the question is handed a cut of an edge it reads as one with
/// another.
#[test]
fn an_arc_tied_end_to_end_makes_no_touch() {
    let mut s = stand(R, THETA, 0.0, 0.5, 1.0);
    let low = crate::tier3_tests::half_disc(R, 1.0, (0.0, 0.0, -1.0), false, Tol::witness());
    let held: BTreeSet<EdgeKey> = s.body.edges.keys().collect();
    let keep = s.body.solids.keys().next().unwrap();
    let gone = crate::instance::graft_disjoint(&mut s.body, &low).unwrap();
    for sh in s.body.solids.remove(gone).unwrap().shells {
        s.body.shells[sh].solid = keep;
        s.body.solids[keep].shells.push(sh);
    }
    s.body.solid_provenance.remove(gone);
    let at = |v: VertexKey| s.body.points[s.body.vertices[v].point];
    let ends = |e| s.body.edge_vertices(e).unwrap();
    let under = (s.body.edges.keys())
        .filter(|e| !held.contains(e) && on_circle(&s.body, *e))
        .find(|&e| at(ends(e).0).z.abs() < 1e-9)
        .unwrap();
    let ((a, b), (c, d)) = (ends(s.arcs[0]), ends(under));
    let turned = (at(a) - at(c)).norm() > R;
    let (c, d) = if turned { (d, c) } else { (c, d) };
    let vertices = [(a, c), (b, d)].map(|(v, w)| (crate::Cell::Vertex(v), crate::Cell::Vertex(w)));
    let arcs = (crate::Cell::Edge(s.arcs[0]), crate::Cell::Edge(under));
    let touch = on(s.arcs[0], s.near);
    let got = read(&s.body, &[vertices[0], vertices[1], arcs, touch]);
    assert_eq!(got.ties.edges.len(), 1, "the arcs are one: {got:?}");
    assert!(got.ties.edge_touches.is_empty(), "{got:?}");
    assert!(
        matches!(got.unread[..], [(_, _, UnreadTie::EdgeFaceOnTiedEdge)]),
        "{got:?}"
    );
    let got = read(&s.body, &[vertices[0], vertices[1], touch]);
    assert_eq!(got.ties.edge_touches.len(), 1, "alone: {got:?}");
}

/// **An arc whose bend is decided but which is nowhere decided off the face on
/// that side keeps no side** ([`crate::edge_in_corner::touch_sides`]): the
/// tilted disc's radius a hair under the wall's own at the point, the arc
/// leaves the wall inward by what never comes to the band before it turns out
/// through it. A disc a tenth smaller is off it inward both ways. Red where
/// the bend alone is taken for the side.
#[test]
fn an_arc_that_bends_off_and_never_clears_keeps_no_side() {
    let eps = Tol::witness().eps();
    let osculating = R / TILT.cos().powi(2);
    for (short, clears) in [(0.1, true), (2000.0 * eps, false)] {
        let (body, arc, wall) = tilted_disc(osculating * (1.0 - short));
        let at = Point3::new(0.0, R, 0.5);
        let curve = body.stored_curve(arc).unwrap();
        let (x, y, _) = (curve.carrier().as_circle().unwrap().frame()).local(at);
        let (t0, t1) = curve.params();
        let turn = core::f64::consts::TAU;
        let t = (-2..=2)
            .map(|k| y.atan2(x) + f64::from(k) * turn)
            .find(|t| (t0..t1).contains(t))
            .expect("inside the arc");
        assert!((curve.carrier().eval(t) - at).norm() < 1e-9, "at the point");
        let got = crate::edge_in_corner::touch_sides(&body, (arc, wall), (at, t), band());
        match got {
            Ok(sides) => assert!(clears && sides.iter().all(|k| !k.outward()), "{sides:?}"),
            Err(why) => assert!(
                !clears && matches!(why, crate::edge_in_corner::AlongRefused::NeverClear),
                "{short:e} under: {why:?}"
            ),
        }
    }
}

/// **What a rim's touch is never certified by**, each beside the body that is
/// certified, on the same records: the wall's and the face's touch line, and
/// each arc's touch of the face.
///
/// - The block 1.5 ε into the post, or as far off it: in the band, the
///   confirm's to refuse.
/// - The post standing in the block's own material: the confirm's again.
/// - The bottom arc's record naming another of the post's edges. It is stale;
///   where it names the top arc over again, the touch line has no lower end,
///   and the sides at its upper one are left undecided.
/// - With the bottom arc cut in two away from the touch, the record naming the
///   piece of it that does not hold the touch: stale. Naming the piece that
///   does, the body is certified.
#[test]
fn a_rims_touch_sunk_turned_or_named_by_another_edge_is_not_certified() {
    let eps = Tol::witness().eps();
    let records = |s: &Stand, bottom: EdgeKey| {
        let line = (crate::Cell::Face(s.wall), crate::Cell::Face(s.near));
        [line, on(bottom, s.near), on(s.arcs[1], s.near)]
    };
    let s = stand(R, THETA, 0.0, 0.5, 1.0);
    let got = kept_from_rest(&s.body, &records(&s, s.arcs[0]));
    assert_eq!(got, None, "touching, every record held");
    for gap in [-1.5 * eps, 1.5 * eps] {
        let s = stand(R, THETA, gap, 0.5, 1.0);
        let got = kept_from_rest(&s.body, &records(&s, s.arcs[0]));
        assert!(told(&got, "confirm"), "{gap:e} off: {got:?}");
    }
    let inside = stand(R, THETA, 0.0, 2.0, -3.0);
    let got = kept_from_rest(&inside.body, &records(&inside, inside.arcs[0]));
    assert!(told(&got, "confirm"), "the post in the block: {got:?}");
    let post = |e: &EdgeKey| {
        let [a, b] = [s.body.edges[*e].he_plus, s.body.edges[*e].he_minus]
            .map(|he| s.body.face_of_half_edge(he).unwrap());
        ![a, b].iter().any(|f| *f == s.near || s.rest.contains(f))
    };
    let others: Vec<EdgeKey> = (s.body.edges.keys().filter(post))
        .filter(|&e| e != s.arcs[0])
        .collect();
    assert_eq!(others.len(), 5, "the post's other edges");
    for e in others {
        let got = kept_from_rest(&s.body, &records(&s, e));
        let by = if e == s.arcs[1] { "sides" } else { "confirm" };
        assert!(told(&got, by), "{e:?} for the bottom arc: {got:?}");
    }
    let mut cut = stand(R, THETA, 0.0, 0.5, 1.0);
    let (t0, t1) = cut.body.stored_curve(cut.arcs[0]).unwrap().params();
    let made = (cut.body)
        .split_edge(cut.arcs[0], geom::mid_param(t0, t1), Tol::witness())
        .unwrap();
    let touch = Point3::origin() + Vec3::new(THETA.cos(), THETA.sin(), 0.0) * R;
    let holds = |e: EdgeKey| {
        let curve = cut.body.stored_curve(e).unwrap();
        let (t0, t1) = curve.params();
        let mid = geom::mid_param(t0, t1);
        let t = curve.carrier().param_near(touch, mid).unwrap();
        t0 < t && t < t1
    };
    let pieces = [cut.arcs[0], made.new_edge];
    assert_eq!(pieces.map(holds).iter().filter(|h| **h).count(), 1);
    for e in pieces {
        let got = kept_from_rest(&cut.body, &records(&cut, e));
        let right = if holds(e) {
            got.is_none()
        } else {
            told(&got, "confirm")
        };
        assert!(right, "the arc's piece {e:?}: {got:?}");
    }
}

/// **Two touches a hair apart are never certified**: a second post on the
/// first one's axis, `up` above its top, so that the top arc of one and the
/// bottom arc of the other touch the block's face that far apart, 1.1 ε and
/// 3 ε. Every record is held, and each reads: the question finds the caps too
/// near. A tenth of a metre up, the body is certified.
#[test]
fn two_rims_touching_a_face_a_few_eps_apart_are_not_certified() {
    let tol = Tol::witness();
    let near = [1.1, 3.0].map(|k| (k * tol.eps(), false));
    for (up, certified) in near.into_iter().chain([(0.1, true)]) {
        let mut s = stand(R, THETA, 0.0, 0.5, 1.0);
        let second = crate::tier3_tests::half_disc(R, 0.3, (0.0, 0.0, 1.0 + up), false, tol);
        let edges: BTreeSet<EdgeKey> = s.body.edges.keys().collect();
        let faces: BTreeSet<FaceKey> = s.body.faces.keys().collect();
        let keep = s.body.solids.keys().next().unwrap();
        let gone = crate::instance::graft_disjoint(&mut s.body, &second).unwrap();
        for sh in s.body.solids.remove(gone).unwrap().shells {
            s.body.shells[sh].solid = keep;
            s.body.solids[keep].shells.push(sh);
        }
        s.body.solid_provenance.remove(gone);
        let is_wall = |&f: &FaceKey| {
            matches!(
                s.body.proven_face(f).surface(),
                Ok(geom::Surface::Cylinder { .. })
            )
        };
        let wall = (s.body.faces.keys().filter(|f| !faces.contains(f)))
            .find(is_wall)
            .unwrap();
        let arcs: Vec<EdgeKey> = (s.body.edges.keys())
            .filter(|e| !edges.contains(e) && on_circle(&s.body, *e))
            .collect();
        assert_eq!(arcs.len(), 2, "the second post's arcs");
        let line = |w| (crate::Cell::Face(w), crate::Cell::Face(s.near));
        let mut pairs = vec![line(s.wall), line(wall)];
        pairs.extend(s.arcs.iter().chain(&arcs).map(|&e| on(e, s.near)));
        let got = kept_from_rest(&s.body, &pairs);
        let right = if certified {
            got.is_none()
        } else {
            told(&got, "question")
        };
        assert!(right, "{up:e} apart: {got:?}");
    }
}
