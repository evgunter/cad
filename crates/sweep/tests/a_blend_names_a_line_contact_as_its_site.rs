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

use crate::common::beside::{Said, said};
use crate::line_contact_support::*;

use sweep::blend::{BlendError, ContactUnbuilt, KnifeRefusal, Meet, chamfer_edges, fillet_edges};
use sweep::test_support::finished;
use topo::{AtRestBody, Cell, Contact, ContactKind};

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
///
/// A tenth of a millimetre is 100,000 tolerances at `1e-9`. At a wider one
/// the tubes are that many tolerances ([`small`]), a tenth of a metre at
/// `1e-6`, where lengths of a smaller body would lie in the band.
#[test]
fn bridged_tubes_build_alike_at_a_tenth_of_a_millimetre() {
    let s = small(1e-4);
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

/// **A solid in a crescent is read by the band's reach**: a small block
/// floating in the kissing tubes' upper crescent, clear of both, lies
/// wholly inside the horn a ball of radius 0.3 fills. The fillet builds, the
/// block as it was, and says for certain that what it adds overlaps the
/// block; a ball too small to reach the block says nothing of it.
#[test]
fn a_block_in_a_crescent_is_an_overlap_where_the_ball_reaches_it() {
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
    let fill = |r: f64| {
        fillet_edges(&floating, &[Meet::Contact(contact)], r, tol())
            .unwrap_or_else(|e| panic!("another solid refuses nothing, r {r}: {:?}", e.error))
    };
    let reached = fill(0.3);
    assert_eq!(
        reached.body.solids().count(),
        2,
        "the tubes join; the block stays apart"
    );
    assert_eq!(said(&reached.made), Said::Overlap, "{:?}", reached.made);
    let clear = fill(0.01);
    assert_eq!(said(&clear.made), Said::Clear, "{:?}", clear.made);
    let (built, dv) = filleted("the block below the ball", &floating, contact, 0.01);
    assert_close("the block below the ball", dv, 2.0 * tube_horn(0.01));
    assert_eq!(
        built.solids().count(),
        2,
        "the tubes join; the block stays apart"
    );
}

/// A contact fillet merges a rod's wall across its seam on the touch. A
/// ball recorded at rest on that seam touches the merged wall at a point,
/// which the seam's record does not carry to, so the fillet refuses.
#[test]
fn a_ball_on_the_seam_a_fillet_merges_away_holds_the_blend() {
    let rod = slab(vec![circle((0.0, 0.0), 1.0, 0.0)]);
    let other = slab(vec![circle((-2.0, 0.0), 1.0, PI / 2.0)]);
    let kiss = union("two rods", &rod, &other);
    let centre = geom_core::Vec3::new(1.3, 0.0, 0.5);
    let ball = sweep::test_support::ball_poled_z(0.3, centre, tol());
    let mut body: topo::Body<f64> = (*kiss).clone();
    topo::graft_disjoint(&mut body, &ball).unwrap();
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let on_seam = |v| (at(v).x - 1.0).abs() < 1e-9;
    let is_seam = |e| {
        body.edge_vertices(e)
            .is_some_and(|(a, b)| on_seam(a) && on_seam(b))
    };
    let seams: Vec<_> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| is_seam(e))
        .collect();
    let [seam] = seams[..] else {
        panic!("one seam at x = 1: {seams:?}");
    };
    let sphere = body
        .faces()
        .map(|(f, _)| f)
        .find(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Sphere { .. })))
        .unwrap();
    let rows = kiss
        .records()
        .rows()
        .iter()
        .map(|row| row.record.cells().into());
    let rows: Vec<(Cell, Cell)> = rows
        .chain([(Cell::Edge(seam), Cell::Face(sphere))])
        .collect();
    let records = topo::test_support::records(&body, rows);
    let held = topo::finish(topo::Built::of(body).recording(records), tol()).unwrap();
    let contact = line_contacts(&held)
        .into_iter()
        .find(|c| !c.cells().contains(&Cell::Edge(seam)))
        .unwrap();
    let refused = fillet_edges(&held, &[Meet::Contact(contact)], 0.05, tol()).unwrap_err();
    assert!(
        matches!(
            refused.error,
            BlendError::ContactUnbuilt {
                why: ContactUnbuilt::Held,
                ..
            }
        ),
        "{refused:?}"
    );
}
