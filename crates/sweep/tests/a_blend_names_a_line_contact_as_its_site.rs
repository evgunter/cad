//! **A blend names a line contact as its site** (BAND,
//! `work/band/a-blend-names-a-line-contact-as-its-site.md`).
//!
//! Two pieces of material that touch along a line (or one piece that
//! touches itself) hold a contact record of the two cells that touch. A
//! fillet requested at that record fills every void crescent at the line,
//! each with the knife's band, and the result is one solid where the
//! pieces were two: the band joins them. Each row builds its operand
//! through the public doors, requests the record by `Meet::Contact`, and
//! checks the volume the fillet added against the crescents' closed form
//! (Green's theorem over the three arcs that bound each horn, times the
//! prism's unit depth), the result's solid count, and that the record is
//! consumed. The refusals are pinned beside them: a ball past the room a
//! crescent opens to (`KnifeRefusal::NoRoom`), and the chamfer, whose
//! arms are not a knife's pair.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use geom_core::{Point2, Sign, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use sweep::blend::{BlendError, ContactUnbuilt, KnifeRefusal, Meet, chamfer_edges, fillet_edges};
use sweep::test_support::{corners, extruded, finished};
use topo::{AtRestBody, BooleanResult, Cell, Contact, ContactKind};

fn tol() -> Tol {
    Tol::witness()
}

/// `loops` extruded over `z ∈ [0, 1]`, finished.
fn slab(loops: Vec<ProfileLoop<f64>>) -> AtRestBody<f64> {
    slab_h(loops, 1.0)
}

/// `loops` extruded over `z ∈ [0, h]`, finished.
fn slab_h(loops: Vec<ProfileLoop<f64>>, h: f64) -> AtRestBody<f64> {
    finished(
        "a slab",
        extruded(SketchPlane::xy(), loops, h, tol()),
        tol(),
    )
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> ProfileLoop<f64> {
    bulge_loop(corners(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)]))
}

/// The circle of radius `r` about `c`, two half-turn bulges from the
/// point at angle `seam` and its antipode: where the circle's chart is
/// split, which decides whether an edge lies on a touch.
fn circle(c: (f64, f64), r: f64, seam: f64) -> ProfileLoop<f64> {
    let (s, k) = seam.sin_cos();
    bulge_loop(vec![
        (Point2::new(c.0 + r * k, c.1 + r * s), 1.0),
        (Point2::new(c.0 - r * k, c.1 - r * s), 1.0),
    ])
}

fn union(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("{what}: {other:?}"),
    }
}

fn volume(what: &str, body: &AtRestBody<f64>) -> f64 {
    topo::test_support::pinned_volume(what, body, tol()).volume
}

/// The one record of `body` that touches along a line: read by kind (its
/// cells are no vertex), and an edge cell must run along `z` (a cap rim's
/// touch is at a point, not the line).
fn line_contact(what: &str, body: &AtRestBody<f64>) -> Contact {
    let found: Vec<Contact> = body
        .records()
        .rows()
        .iter()
        .map(|r| r.record)
        .filter(|c| {
            matches!(
                c.kind(),
                ContactKind::EdgeEdge(..) | ContactKind::EdgeFace(..) | ContactKind::FaceFace(..)
            ) && c.cells().iter().all(|cell| match *cell {
                // A cap rim's touch at a point is not the line.
                Cell::Edge(e) => {
                    let (v0, v1) = body.edge_vertices(e).unwrap();
                    let p = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                    (p(v0).z - p(v1).z).abs() > 0.5
                }
                Cell::Face(_) => true,
                Cell::Vertex(_) => false,
            })
        })
        .collect();
    let [contact] = found[..] else {
        panic!("{what}: one line contact, found {found:?}");
    };
    contact
}

/// The fillet of `contact` at `r`, built: the result, and the volume it
/// added.
fn filleted(
    what: &str,
    operand: &AtRestBody<f64>,
    contact: Contact,
    r: f64,
) -> (AtRestBody<f64>, f64) {
    let out = fillet_edges(operand, &[Meet::Contact(contact)], r, tol()).unwrap_or_else(|e| {
        panic!(
            "{what} at r = {r}: refused {:?}: {}",
            e.error,
            e.render(geom_brep::recourse::Reading::Build)
        )
    });
    assert_eq!(
        out.blend_faces.len(),
        2,
        "{what}: one band per void crescent"
    );
    let body = finished(what, out.body, tol());
    let dv = volume(what, &body) - volume(what, operand);
    (body, dv)
}

fn assert_close(what: &str, got: f64, want: f64) {
    assert!(
        (got - want).abs() < 1e-9 * want.abs().max(1.0),
        "{what}: ΔV {got} against the closed form {want}"
    );
}

/// **One horn between two unit circles about `(0, 0)` and `(2, 0)`**,
/// touching at `(1, 0)`: the ball of radius `r` rests `1 + r` from both
/// centres, at `(1, h)`, `h = √(r² + 2r)`. The horn is the triangle of
/// the three centres less the two unit sectors (half-angle `α = atan h`
/// each) and the ball's sector (`π − 2α`).
fn tube_horn(r: f64) -> f64 {
    let h = (r * r + 2.0 * r).sqrt();
    let alpha = h.atan();
    h - alpha - r * r * (PI - 2.0 * alpha) / 2.0
}

/// **One horn between a unit circle about `(0, 1)` and the line `y = 0`**
/// it touches at the origin: the ball rests at `(2√r, r)`. The horn is
/// the trapezoid of the two centres over their feet on the line, less
/// the circle's sector (angle `θ`, `cos θ = (1 − r)/(1 + r)`) and the
/// ball's (`π − θ`).
fn rod_horn(r: f64) -> f64 {
    let x = 2.0 * r.sqrt();
    let theta = ((1.0 - r) / (1.0 + r)).acos();
    x * (1.0 + r) / 2.0 - theta / 2.0 - r * r * (PI - theta) / 2.0
}

/// The kiss's records, consumed: none of them is on the result.
fn consumed(what: &str, before: &AtRestBody<f64>, after: &AtRestBody<f64>, contact: Contact) {
    assert!(
        !after.records().rows().iter().any(|r| r.record == contact),
        "{what}: the contact's record is consumed"
    );
    // The line's record and its two end records go, and only they.
    assert_eq!(
        after.records().len(),
        before.records().len() - 3,
        "{what}: exactly the touch's three records are consumed"
    );
}

/// **Green's integral of the arc of circle `(o, rad)` from `p` to `q`,
/// the short way**: `∮ (x dy − y dx) / 2` over it, exact.
fn arc_green(o: (f64, f64), rad: f64, p: (f64, f64), q: (f64, f64)) -> f64 {
    let a0 = (p.1 - o.1).atan2(p.0 - o.0);
    let mut da = (q.1 - o.1).atan2(q.0 - o.0) - a0;
    if da > PI {
        da -= 2.0 * PI;
    } else if da <= -PI {
        da += 2.0 * PI;
    }
    (rad * rad * da + o.0 * (q.1 - p.1) - o.1 * (q.0 - p.0)) / 2.0
}

/// **One horn between a circle `(c1, r1)` with its material inside and a
/// circle `(c2, r2)` (`bore`: material outside), touching at `t`, filled
/// by a ball of radius `r` on the `+y` side**: the three arcs' Green
/// integrals, exact.
fn horn(
    c1: (f64, f64),
    r1: f64,
    (c2, r2, bore): ((f64, f64), f64, bool),
    t: (f64, f64),
    r: f64,
) -> f64 {
    let (d1, d2) = (r1 + r, if bore { r2 - r } else { r2 + r });
    let (dx, dy) = (c2.0 - c1.0, c2.1 - c1.1);
    let d = dx.hypot(dy);
    let a = (d1 * d1 - d2 * d2 + d * d) / (2.0 * d);
    let h = (d1 * d1 - a * a).sqrt();
    let (ux, uy) = (dx / d, dy / d);
    let mut c = (c1.0 + a * ux - h * uy, c1.1 + a * uy + h * ux);
    if c.1 < t.1 {
        c = (c1.0 + a * ux + h * uy, c1.1 + a * uy - h * ux);
    }
    let foot = |o: (f64, f64), rad: f64| {
        let n = (c.0 - o.0).hypot(c.1 - o.1);
        (o.0 + rad * (c.0 - o.0) / n, o.1 + rad * (c.1 - o.1) / n)
    };
    let (f1, f2) = (foot(c1, r1), foot(c2, r2));
    (arc_green(c1, r1, t, f1) + arc_green(c, r, f1, f2) + arc_green(c2, r2, f2, t)).abs()
}

/// Every record of `body` that touches along a line in `z`.
fn line_contacts(body: &AtRestBody<f64>) -> Vec<Contact> {
    body.records()
        .rows()
        .iter()
        .map(|r| r.record)
        .filter(|c| {
            matches!(
                c.kind(),
                ContactKind::EdgeEdge(..) | ContactKind::EdgeFace(..) | ContactKind::FaceFace(..)
            ) && c.cells().iter().all(|cell| match *cell {
                Cell::Edge(e) => {
                    let (v0, v1) = body.edge_vertices(e).unwrap();
                    let p = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                    (p(v0).z - p(v1).z).abs() > 0.5
                }
                Cell::Face(_) => true,
                Cell::Vertex(_) => false,
            })
        })
        .collect()
}

/// The line contact one of whose cells is a cylinder (or an edge on a
/// cylinder) about `(x, y)`.
fn contact_about(body: &AtRestBody<f64>, (x, y): (f64, f64)) -> Contact {
    let about = |f: topo::FaceKey| match body.face_surface(f) {
        Ok(geom::Surface::Cylinder { frame, .. }) => {
            let o = frame.origin();
            (o.x - x).hypot(o.y - y) < 1e-9
        }
        _ => false,
    };
    let found: Vec<Contact> = line_contacts(body)
        .into_iter()
        .filter(|c| {
            c.cells().iter().any(|cell| match *cell {
                Cell::Face(f) => about(f),
                Cell::Edge(e) => topo::readback::edge_sides(&**body, e).is_ok_and(|sides| {
                    let (a, b) = sides.faces();
                    about(a) || about(b)
                }),
                Cell::Vertex(_) => false,
            })
        })
        .collect();
    let [c] = found[..] else {
        panic!("one line contact about ({x}, {y}), found {found:?}");
    };
    c
}

/// **A fillet of one rod's contact keeps the other rod's**: two rods rest
/// on one plate, and the request names one of them. The plate's top face
/// is divided by the band's trimlines into a piece on each side, and the
/// other rod's touch lands on one of them: its three records stay, the
/// named rod's three go, whichever rod the request names.
#[test]
fn a_contact_fillet_keeps_the_other_touch_on_its_support() {
    let plate = slab(vec![rect(-2.0, -1.0, 6.0, 0.0)]);
    let rods = [(0.0, 1.0), (4.0, 1.0)];
    let [r0, r1] = rods.map(|c| slab(vec![circle(c, 1.0, 0.0)]));
    let body = union("the rods", &union("one rod", &plate, &r0), &r1);
    for (named, other) in [(rods[0], rods[1]), (rods[1], rods[0])] {
        let what = format!("the rod at {named:?} named");
        let contact = contact_about(&body, named);
        let (built, dv) = filleted(&what, &body, contact, 0.2);
        assert_close(&what, dv, 2.0 * rod_horn(0.2));
        assert_eq!(
            built.solids().count(),
            2,
            "{what}: the other rod is its own solid"
        );
        consumed(&what, &body, &built, contact);
        let left = line_contacts(&built);
        assert_eq!(left.len(), 1, "{what}: one line contact left, {left:?}");
        assert_eq!(
            contact_about(&built, other),
            left[0],
            "{what}: the other rod's"
        );
        let (twice, _) = filleted(&format!("{what}, then the other"), &built, left[0], 0.2);
        assert_eq!(twice.solids().count(), 1, "{what}: then one solid");
        assert!(
            line_contacts(&twice).is_empty(),
            "{what}: then no touch left"
        );
    }
    let both = [rods[0], rods[1]].map(|c| Meet::Contact(contact_about(&body, c)));
    let refused = fillet_edges(&body, &both, 0.2, tol()).expect_err("two contacts on one plate");
    assert!(
        matches!(
            refused.error,
            BlendError::ContactUnbuilt {
                contact,
                why: ContactUnbuilt::Shared,
            } if Meet::Contact(contact) == both[0]
        ),
        "the first contact refuses as sharing the plate: {:?}",
        refused.error
    );
}

/// **A seam inside the crescent changes nothing**: where a circle's chart
/// is split is an accident of how it was drawn, so a seam that falls
/// between the touch line and a foot gives the same band as one far off.
/// The foot lands past the seam, on the support's surface.
#[test]
fn a_seam_inside_the_crescent_changes_nothing() {
    // Kissing tubes, one tube's seam 0.2 rad off the line either way (the
    // feet stand 0.31 rad off it at r = 0.05).
    for seam in [0.2, -0.2] {
        let a = slab(vec![circle((0.0, 0.0), 1.0, seam)]);
        let b = slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
        let kiss = union("a seam in the crescent", &a, &b);
        let what = format!("the tubes, seam {seam}");
        let contact = line_contact(&what, &kiss);
        let r = 0.05;
        let (built, dv) = filleted(&what, &kiss, contact, r);
        assert_close(&what, dv, 2.0 * tube_horn(r));
        assert_eq!(built.solids().count(), 1, "{what}: one solid");
        consumed(&what, &kiss, &built, contact);
    }
    // A rod on a plate, its seam 0.3 rad past the touch either way.
    let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
    for seam in [0.3, -0.3] {
        let rod = slab(vec![circle((0.0, 1.0), 1.0, -PI / 2.0 + seam)]);
        let on = union("a rod's seam in the crescent", &plate, &rod);
        let what = format!("the rod, seam {seam}");
        let contact = line_contact(&what, &on);
        let r = 0.2;
        let (built, dv) = filleted(&what, &on, contact, r);
        assert_close(&what, dv, 2.0 * rod_horn(r));
        assert_eq!(built.solids().count(), 1, "{what}: one solid");
        consumed(&what, &on, &built, contact);
    }
    // A rod in a bore: both seams square to the touch, then each piece's
    // seam 0.3 rad off the touch either way, the feet past it at r = 0.2.
    for (rod_seam, bore_seam) in [
        (PI / 2.0, PI / 2.0),
        (0.3, PI / 2.0),
        (-0.3, PI / 2.0),
        (PI / 2.0, 0.3),
        (PI / 2.0, -0.3),
    ] {
        let block = slab(vec![
            rect(-2.0, -2.0, 2.0, 2.0),
            circle((0.0, 0.0), 1.0, bore_seam),
        ]);
        let inner = slab(vec![circle((0.5, 0.0), 0.5, rod_seam)]);
        let inside = union("a rod in a bore", &block, &inner);
        let contact = contact_about(&inside, (0.5, 0.0));
        for r in [0.05, 0.2] {
            let what =
                format!("the rod in the bore, seams {rod_seam:.2} and {bore_seam:.2}, r = {r}");
            let want = 2.0 * horn((0.5, 0.0), 0.5, ((0.0, 0.0), 1.0, true), (1.0, 0.0), r);
            let (built, dv) = filleted(&what, &inside, contact, r);
            assert_close(&what, dv, want);
            assert_eq!(built.solids().count(), 1, "{what}: one solid");
            consumed(&what, &inside, &built, contact);
        }
    }
}

/// **Two unit tubes kissing**, seams on the line (an edge–edge record)
/// and off it (face–face): one solid, both crescents filled, the record
/// consumed.
#[test]
fn two_kissing_tubes_fillet_into_one_solid() {
    for (form, seam) in [("seams on the line", 0.0), ("seams off the line", PI / 2.0)] {
        let a = slab(vec![circle((0.0, 0.0), 1.0, seam)]);
        let b = slab(vec![circle((2.0, 0.0), 1.0, seam)]);
        let kiss = union(form, &a, &b);
        assert_eq!(kiss.solids().count(), 2, "{form}: two solids before");
        let contact = line_contact(form, &kiss);
        for r in [0.05, 0.3] {
            let what = format!("{form} at r = {r}");
            let (built, dv) = filleted(&what, &kiss, contact, r);
            assert_close(&what, dv, 2.0 * tube_horn(r));
            assert_eq!(built.solids().count(), 1, "{what}: one solid");
            consumed(&what, &kiss, &built, contact);
        }
    }
}

/// **The same tubes bridged elsewhere**: a block across both tubes above
/// the kiss makes them one solid that touches itself along the kiss,
/// round the void the block closes off. Its fillet fills both crescents
/// and the solid loses its self-contact, that void now a through hole.
#[test]
fn bridged_tubes_lose_their_self_contact() {
    let a = slab(vec![circle((0.0, 0.0), 1.0, PI / 2.0)]);
    let b = slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
    let block = slab(vec![rect(-0.5, 0.5, 2.5, 1.5)]);
    let bridged = union("the bridged tubes", &union("the kiss", &a, &b), &block);
    assert_eq!(bridged.solids().count(), 1, "one solid before");
    let contact = line_contact("the bridged tubes", &bridged);
    let r = 0.05;
    let (built, dv) = filleted("the bridged tubes", &bridged, contact, r);
    assert_close("the bridged tubes", dv, 2.0 * tube_horn(r));
    assert_eq!(built.solids().count(), 1, "one solid after");
    consumed("the bridged tubes", &bridged, &built, contact);
}

/// **The bridged tubes at a tenth of a millimetre**: every length of
/// [`bridged_tubes_lose_their_self_contact`] times `1e-4`. Which face the
/// end arcs leave of the self-touching cap is the cap is decided as a
/// length, so it reads at this scale as it does at a metre.
#[test]
fn bridged_tubes_build_alike_at_a_tenth_of_a_millimetre() {
    let s = 1e-4;
    let a = slab_h(vec![circle((0.0, 0.0), s, PI / 2.0)], s);
    let b = slab_h(vec![circle((2.0 * s, 0.0), s, PI / 2.0)], s);
    let block = slab_h(vec![rect(-0.5 * s, 0.5 * s, 2.5 * s, 1.5 * s)], s);
    let bridged = union("the small tubes", &union("the small kiss", &a, &b), &block);
    let contact = line_contact("the small tubes", &bridged);
    let (built, dv) = filleted("the small tubes", &bridged, contact, 0.05 * s);
    let want = 2.0 * tube_horn(0.05) * s.powi(3);
    assert!(
        (dv - want).abs() < 1e-6 * want,
        "the small tubes: ΔV {dv:e} against the closed form {want:e}"
    );
    assert_eq!(built.solids().count(), 1, "one solid after");
    consumed("the small tubes", &bridged, &built, contact);
}

/// **A rod on a plate**, its seam on the line (an edge–face record) and
/// off it (face–face): the same result either way.
#[test]
fn a_rod_on_a_plate_fillets_alike_whatever_its_seam() {
    let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
    for (form, seam) in [("seam on the line", -PI / 2.0), ("seam off the line", 0.0)] {
        let rod = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
        let on = union(form, &plate, &rod);
        assert_eq!(on.solids().count(), 2, "{form}: two solids before");
        let contact = line_contact(form, &on);
        let r = 0.2;
        let what = format!("{form} at r = {r}");
        let (built, dv) = filleted(&what, &on, contact, r);
        assert_close(&what, dv, 2.0 * rod_horn(r));
        assert_eq!(built.solids().count(), 1, "{what}: one solid");
        consumed(&what, &on, &built, contact);
    }
}

/// **A ball past the crescent's room refuses**: a rod of radius `½`
/// resting inside a unit bore touches it along a line, and its crescents
/// close at a ball of radius `½`, the gap across from the touch. Past it the knife's room is decided
/// definitely negative and the request refuses typed at the contact; the
/// chamfer refuses its arm there, as at every knife.
#[test]
fn a_contact_refuses_a_ball_past_its_room_and_the_chamfer() {
    let block = slab(vec![
        rect(-2.0, -2.0, 2.0, 2.0),
        circle((0.0, 0.0), 1.0, 0.0),
    ]);
    let rod = slab(vec![circle((0.5, 0.0), 0.5, 0.0)]);
    let inside = union("the rod in the bore", &block, &rod);
    let contact = line_contact("the rod in the bore", &inside);
    let refused = fillet_edges(&inside, &[Meet::Contact(contact)], 0.6, tol())
        .expect_err("a ball past the room refuses");
    assert!(
        matches!(
            refused.error,
            BlendError::KnifeEdge {
                meet: Meet::Contact(c),
                refusal: KnifeRefusal::NoRoom { .. },
                ..
            } if c == contact
        ),
        "the knife's room refuses at the contact: {:?}",
        refused.error
    );
    let chamfered = chamfer_edges(&inside, &[Meet::Contact(contact)], 0.1, tol())
        .expect_err("the chamfer has no knife arm");
    assert!(
        matches!(
            chamfered.error,
            BlendError::ChamferArmUnsupported { meet: Meet::Contact(c), .. } if c == contact
        ),
        "the chamfer refuses its arm at the contact: {:?}",
        chamfered.error
    );
}

/// **A feature in a crescent is read by the band's reach**: a small block
/// floating in the kissing tubes' upper crescent, clear of both, lies
/// wholly inside the horn a ball of radius 0.3 fills. The reach reads its
/// faces inside the band, a definite `FaceClearance` (a contact's band
/// consumes no feature), where a ball too small to reach it builds.
#[test]
fn a_block_in_a_crescent_refuses_at_the_reach() {
    let a = slab(vec![circle((0.0, 0.0), 1.0, 0.0)]);
    let b = slab(vec![circle((2.0, 0.0), 1.0, 0.0)]);
    let block = slab(vec![rect(0.99, 0.2, 1.01, 0.25)]);
    let floating = union(
        "the block in the crescent",
        &union("the kiss", &a, &b),
        &block,
    );
    assert_eq!(floating.solids().count(), 3, "three solids");
    let contact = line_contact("the block in the crescent", &floating);
    let refused = fillet_edges(&floating, &[Meet::Contact(contact)], 0.3, tol())
        .expect_err("the block lies in the horn");
    assert!(
        matches!(&refused.error, BlendError::FaceClearance { margin, .. } if margin.sign == Sign::Negative),
        "the reach reads the block's faces inside the band, definitely: {:?}",
        refused.error
    );
    let (built, dv) = filleted("the block below the ball", &floating, contact, 0.01);
    assert_close("the block below the ball", dv, 2.0 * tube_horn(0.01));
    assert_eq!(
        built.solids().count(),
        2,
        "the tubes join; the block stays apart"
    );
}
