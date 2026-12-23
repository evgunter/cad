//! **A line contact's caps fuse whatever rings they hold**
//! (`work/band/a-blend-names-a-line-contact-as-its-site.md`, the third
//! review of PR 8994, MAJOR N1): the cap fusion keeps the cap whose touch
//! lies on one of its rings (the bore a piece rests in), and carries every
//! ring of the dying cap across, so neither the union's operand order nor
//! a hole away from the touch decides the build. Each row asserts.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::f64::consts::PI;

use crate::line_contact_support::*;

use geom_core::{Point3, Vec3};
use sweep::blend::{BlendError, Meet, fillet_edges};
use sweep::test_support::{corners, extruded, finished, prism_on, sketch_from_axes};
use topo::{AtRestBody, Contact};

/// Fillet the one line contact of `body` at `r`: it builds to `want`, one
/// solid, its own three records consumed, no lineage complaint.
fn builds(fails: &mut Vec<String>, what: &str, body: &AtRestBody<f64>, r: f64, want: f64) {
    let lcs = line_contacts(body);
    let [c] = lcs[..] else {
        fails.push(format!("{what}: {} line contacts", lcs.len()));
        return;
    };
    check(fails, what, body, c, r, want);
}

/// **A rod in a bore builds in either operand order**: the block's cap
/// holds the touch on its bore ring and stays, whichever piece the union
/// took first; the rod's cap is the one that goes.
#[test]
fn a_rod_in_a_bore_builds_in_either_operand_order() {
    let mut fails = Vec::new();
    for seam in [0.3, -PI / 2.0, 0.0] {
        let block = slab(vec![
            rect(-2.0, -2.0, 2.0, 2.0),
            circle((0.0, 0.0), 1.0, PI / 2.0),
        ]);
        let rod = slab(vec![circle((0.5, 0.0), 0.5, seam + 0.2)]);
        for (order, body) in [
            ("block, rod", try_union(&block, &rod)),
            ("rod, block", try_union(&rod, &block)),
        ] {
            let body = body.expect("the union builds");
            builds(
                &mut fails,
                &format!("bore seam={seam:.3} {order}"),
                &body,
                0.05,
                2.0 * bore_horn(0.05),
            );
        }
    }
    report("bore orders", &fails);
    assert!(fails.is_empty());
}

/// **Hollow pieces**: a pipe on a plate in either order, two pipes
/// kissing, and a pipe kissing a rod in either order, at three seams.
/// Each cap that goes carries its bore across as a ring of the cap that
/// stays.
#[test]
fn hollow_pipes_build_their_contacts() {
    let mut fails = Vec::new();
    let pipe =
        |c: (f64, f64), seam: f64| slab(vec![circle(c, 1.0, seam), circle(c, 0.5, seam + 0.7)]);
    for seam in [0.3, -PI / 2.0, 0.0] {
        let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
        let p = pipe((0.0, 1.0), seam);
        for (order, body) in [
            ("plate, pipe", try_union(&plate, &p)),
            ("pipe, plate", try_union(&p, &plate)),
        ] {
            builds(
                &mut fails,
                &format!("pipe on plate seam={seam:.3} {order}"),
                &body.unwrap(),
                0.2,
                2.0 * rod_horn(0.2),
            );
        }
        let (a, b) = (pipe((0.0, 0.0), seam), pipe((2.0, 0.0), seam));
        builds(
            &mut fails,
            &format!("two pipes seam={seam:.3}"),
            &try_union(&a, &b).unwrap(),
            0.05,
            2.0 * tube_horn(0.05),
        );
        let rod = slab(vec![circle((2.0, 0.0), 1.0, seam)]);
        for (order, body) in [
            ("pipe, rod", try_union(&a, &rod)),
            ("rod, pipe", try_union(&rod, &a)),
        ] {
            builds(
                &mut fails,
                &format!("pipe and rod seam={seam:.3} {order}"),
                &body.unwrap(),
                0.05,
                2.0 * tube_horn(0.05),
            );
        }
    }
    report("hollow pipes", &fails);
    assert!(fails.is_empty());
}

/// **A pocketed plate**: a rod on a plate with a through pocket three
/// units off, in either order. The pocket is a ring of the plate's caps,
/// nowhere near the touch.
#[test]
fn a_rod_on_a_pocketed_plate_builds_in_either_order() {
    let mut fails = Vec::new();
    for seam in [0.3, -PI / 2.0, 0.0] {
        let plate = slab(vec![rect(-2.0, -1.0, 6.0, 0.0), rect(3.0, -0.8, 4.0, -0.2)]);
        let rod = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
        for (order, body) in [
            ("plate, rod", try_union(&plate, &rod)),
            ("rod, plate", try_union(&rod, &plate)),
        ] {
            builds(
                &mut fails,
                &format!("pocketed plate seam={seam:.3} {order}"),
                &body.unwrap(),
                0.2,
                2.0 * rod_horn(0.2),
            );
        }
    }
    report("pocketed plate", &fails);
    assert!(fails.is_empty());
}

/// Fillet every line contact of `body` one after another, the `order`-th
/// choice at each step: every step builds to `want`, consumes exactly its
/// own three records and one line contact, and orphans no end record.
fn every_step_builds(
    fails: &mut Vec<String>,
    tag: &str,
    body: &AtRestBody<f64>,
    order: &[usize],
    r: f64,
    want: &dyn Fn(&str) -> f64,
) {
    let mut cur = body.clone();
    for (step, &pick) in order.iter().enumerate() {
        let lcs = line_contacts(&cur);
        let Some(&c) = lcs.get(pick % lcs.len().max(1)) else {
            fails.push(format!("{tag} step {step}: no line contact left"));
            return;
        };
        let d = describe(&cur, c);
        let what = format!("{tag} step {step} [{d}]");
        let (o, bad) = fillet(&what, &cur, &[Meet::Contact(c)], r);
        match o {
            Outcome::Built(b, dv) => {
                if !close(dv, want(&d))
                    || b.records().len() + 3 != cur.records().len()
                    || line_contacts(&b).len() + 1 != lcs.len()
                    || !no_orphaned_ends(&b)
                    || !bad.is_empty()
                {
                    fails.push(format!(
                        "{what}: built dV {dv}, records {} -> {}, {bad:?}",
                        cur.records().len(),
                        b.records().len()
                    ));
                }
                cur = *b;
            }
            Outcome::Refused(v) => {
                fails.push(format!("{what}: refused {v}"));
                return;
            }
        }
    }
}

/// **A rod in a U channel, its three contacts in every order**, at three
/// seams: each fillet builds, the later ones on caps an earlier band
/// already ringed.
#[test]
fn a_rod_in_a_channel_builds_its_contacts_in_every_order() {
    let mut fails = Vec::new();
    for seam in [0.0, -PI / 2.0, 0.5] {
        let ch = slab(vec![poly(&[
            (-2.0, -1.0),
            (2.0, -1.0),
            (2.0, 3.0),
            (1.0, 3.0),
            (1.0, 0.0),
            (-1.0, 0.0),
            (-1.0, 3.0),
            (-2.0, 3.0),
        ])]);
        let rod = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
        let body = union("channel", &ch, &rod);
        assert_eq!(
            line_contacts(&body).len(),
            3,
            "seam={seam}: three line contacts"
        );
        let r = 0.1;
        for order in [
            [0usize, 0, 0],
            [0, 1, 0],
            [1, 0, 0],
            [1, 1, 0],
            [2, 0, 0],
            [2, 1, 0],
        ] {
            every_step_builds(
                &mut fails,
                &format!("channel seam={seam:.3} order={order:?}"),
                &body,
                &order,
                r,
                &|_| 2.0 * rod_horn(r),
            );
        }
    }
    report("channel", &fails);
    assert!(fails.is_empty());
}

/// **Two rods in one bore**, the rods kissing and each resting on the
/// bore's wall, their seams off every touch: either bore contact first,
/// then the other, each builds, the second on caps the first band already
/// ringed. The kiss, on the body as the union left it, refuses at the
/// housing's cap at the reach's pad margin; this pins that known defect
/// (`work/band/a-kiss-inside-a-housing-refuses-at-the-housings-cap.md`),
/// so its fix shows here.
#[test]
fn two_rods_in_one_bore_build_their_bore_contacts_in_either_order() {
    let mut fails = Vec::new();
    for (sr, sb) in [(PI / 2.0, PI / 2.0), (0.3, 0.7)] {
        let block = slab(vec![
            rect(-2.0, -2.0, 2.0, 2.0),
            circle((0.0, 0.0), 1.0, sb),
        ]);
        let r0 = slab(vec![circle((0.5, 0.0), 0.5, sr)]);
        let r1 = slab(vec![circle((-0.5, 0.0), 0.5, sr)]);
        let body = union("two", &union("one", &block, &r0), &r1);
        let lcs = line_contacts(&body);
        assert_eq!(lcs.len(), 3, "sr={sr} sb={sb}: three line contacts");
        let r = 0.05;
        let on_bore = |c: &Contact| describe(&body, *c).contains("r1.00");
        let bores: Vec<Contact> = lcs.iter().copied().filter(on_bore).collect();
        let [kiss] = lcs
            .iter()
            .copied()
            .filter(|c| !on_bore(c))
            .collect::<Vec<_>>()[..]
        else {
            panic!("sr={sr} sb={sb}: one kiss");
        };
        let refused = fillet_edges(&body, &[Meet::Contact(kiss)], r, tol())
            .expect_err("the kiss in the housing");
        assert!(
            matches!(refused.error, BlendError::FaceClearance { .. }),
            "sr={sr} sb={sb}: the kiss refuses at the housing: {:?}",
            refused.error
        );
        for (first, &bore) in bores.iter().enumerate() {
            let what = format!("two rods sr={sr:.3} sb={sb:.3} bore {first} first");
            let (o, bad) = fillet(&what, &body, &[Meet::Contact(bore)], r);
            let Outcome::Built(one, dv) = o else {
                fails.push(format!("{what}: refused"));
                continue;
            };
            if !close(dv, 2.0 * bore_horn(r)) || !bad.is_empty() {
                fails.push(format!("{what}: dV {dv}, {bad:?}"));
            }
            let next = line_contacts(&one)
                .into_iter()
                .find(|c| describe(&one, *c).contains("r1.00"))
                .expect("the other bore contact");
            check(
                &mut fails,
                &format!("{what}, then the other"),
                &one,
                next,
                r,
                2.0 * bore_horn(r),
            );
        }
    }
    report("two rods in a bore", &fails);
    assert!(fails.is_empty());
}

/// **Three tubes in a row, every seam on a touch**: each kiss would merge
/// the middle tube across the other kiss's edge, and the other kiss's
/// record on the merged face is one the census cannot read, so each
/// refuses typed (`ContactUnbuilt::Held`) and neither builds first
/// (`work/band/a-contact-fillet-merging-across-another-contacts-cylinder-edge-refuses.md`).
/// With every seam off the touches both build, in turn.
#[test]
fn three_tubes_in_a_row_with_every_seam_on_a_touch_refuse_held() {
    let a = slab(vec![circle((0.0, 0.0), 1.0, 0.0)]);
    let b = slab(vec![circle((2.0, 0.0), 1.0, 0.0)]);
    let c = slab(vec![circle((4.0, 0.0), 1.0, 0.0)]);
    let body = union("abc", &union("ab", &a, &b), &c);
    let lcs = line_contacts(&body);
    assert_eq!(lcs.len(), 2, "two kisses");
    for c in lcs {
        let refused = fillet_edges(&body, &[Meet::Contact(c)], 0.05, tol()).expect_err("held");
        assert!(
            matches!(
                refused.error,
                BlendError::ContactUnbuilt {
                    why: sweep::blend::ContactUnbuilt::Held,
                    ..
                }
            ),
            "each kiss refuses Held: {:?}",
            refused.error
        );
    }
    let mut fails = Vec::new();
    let a = slab(vec![circle((0.0, 0.0), 1.0, PI / 2.0)]);
    let b = slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
    let c = slab(vec![circle((4.0, 0.0), 1.0, PI / 2.0)]);
    let body = union("abc", &union("ab", &a, &b), &c);
    every_step_builds(
        &mut fails,
        "row, every seam off",
        &body,
        &[0, 0],
        0.05,
        &|_| 2.0 * tube_horn(0.05),
    );
    report("three tubes", &fails);
    assert!(fails.is_empty());
}

/// The faces of `body` on the plane `z = z0` (its caps there).
fn caps_at(body: &AtRestBody<f64>, z0: f64) -> Vec<topo::FaceKey> {
    body.faces()
        .map(|(k, _)| k)
        .filter(|&k| match body.face_surface(k) {
            Ok(geom::Surface::Plane { frame }) => {
                frame.axis().z.abs() > 0.5 && (frame.origin().z - z0).abs() < 1e-9
            }
            _ => false,
        })
        .collect()
}

/// **Several rings on both caps**: a rod with three lumens on a plate
/// with four pockets (one just under the touch), in either union order.
/// Each end's two caps fuse into one face holding all seven holes as its
/// rings, each bridge the fusion drew is killed again (no edge has one
/// face on both sides), and the band builds to the closed form.
#[test]
fn several_rings_on_both_caps_all_cross_the_fusion() {
    let mut fails = Vec::new();
    for seam in [0.3, 0.0] {
        let plate = slab(vec![
            rect(-2.0, -1.0, 8.0, 0.0),
            circle((2.0, -0.5), 0.4, 0.0),
            circle((4.0, -0.5), 0.4, 0.0),
            circle((6.0, -0.5), 0.4, 0.0),
            circle((0.0, -0.3), 0.1, 1.0),
        ]);
        let rod = slab(vec![
            circle((0.0, 1.0), 1.0, seam),
            circle((0.0, 0.35), 0.1, 0.4),
            circle((0.0, 1.4), 0.3, PI / 2.0),
            circle((0.5, 0.9), 0.15, 0.0),
        ]);
        for (order, body) in [
            ("plate, rod", try_union(&plate, &rod)),
            ("rod, plate", try_union(&rod, &plate)),
        ] {
            let body = body.expect("the union builds");
            let what = format!("rings seam={seam} {order}");
            let [c] = line_contacts(&body)[..] else {
                fails.push(format!("{what}: one line contact"));
                continue;
            };
            let (o, bad) = fillet(&what, &body, &[Meet::Contact(c)], 0.2);
            let Outcome::Built(built, dv) = o else {
                fails.push(format!("{what}: refused"));
                continue;
            };
            if !close(dv, 2.0 * rod_horn(0.2))
                || !bad.is_empty()
                || built.records().len() + 3 != body.records().len()
            {
                fails.push(format!("{what}: dV {dv}, {bad:?}"));
            }
            for z0 in [0.0, 1.0] {
                let caps = caps_at(&built, z0);
                let rings: Vec<usize> = caps
                    .iter()
                    .map(|&f| built.get_face(f).map_or(0, |d| d.rings.len()))
                    .collect();
                if rings != [7] {
                    fails.push(format!(
                        "{what}: caps at z={z0} hold rings {rings:?}, want one cap with 7"
                    ));
                }
            }
            for (e, _) in built.edges() {
                let sides = topo::readback::edge_sides(&built, e).expect("an edge's two sides");
                let (a, b) = sides.faces();
                if a == b
                    && caps_at(&built, 0.0)
                        .into_iter()
                        .chain(caps_at(&built, 1.0))
                        .any(|f| f == a)
                {
                    fails.push(format!(
                        "{what}: a cap edge {e:?} has the cap on both sides"
                    ));
                }
            }
        }
    }
    report("several rings", &fails);
    assert!(fails.is_empty());
}

/// **A row of rods in every union association**: three rods in a row,
/// unioned in each of nine associations. Where the second operand is a
/// two-piece body, the union leaves one piece's caps on a stored plane
/// of their own, coplanar with the other's; the carve fuses the two caps
/// as one plane all the same, restating the rims of the cap that goes on
/// the plane of the cap that stays. Every kiss builds to the closed form,
/// its own records consumed, and the two kisses of each association
/// build alike.
#[test]
fn a_row_of_rods_builds_in_every_union_association() {
    let mut fails = Vec::new();
    let rod = |cx: f64| slab(vec![circle((cx, 0.0), 1.0, PI / 2.0)]);
    let (a, b, c) = (rod(0.0), rod(2.0), rod(4.0));
    let mut two_keys = 0;
    for (name, body) in [
        ("(a+b)+c", union("ab, c", &union("ab", &a, &b), &c)),
        ("c+(a+b)", union("c, ab", &c, &union("ab", &a, &b))),
        ("c+(b+a)", union("c, ba", &c, &union("ba", &b, &a))),
        ("(b+a)+c", union("ba, c", &union("ba", &b, &a), &c)),
        ("a+(b+c)", union("a, bc", &a, &union("bc", &b, &c))),
        ("a+(c+b)", union("a, cb", &a, &union("cb", &c, &b))),
        ("(c+b)+a", union("cb, a", &union("cb", &c, &b), &a)),
        ("(a+c)+b", union("ac, b", &union("ac", &a, &c), &b)),
        ("b+(a+c)", union("b, ac", &b, &union("ac", &a, &c))),
    ] {
        let lcs = line_contacts(&body);
        if lcs.len() != 2 {
            fails.push(format!("{name}: {} line contacts", lcs.len()));
            continue;
        }
        let keys = |z0: f64| {
            let mut k: Vec<_> = caps_at(&body, z0)
                .into_iter()
                .filter_map(|f| body.get_face(f).map(|d| d.surface))
                .collect();
            k.sort();
            k.dedup();
            k.len()
        };
        if keys(0.0) > 1 || keys(1.0) > 1 {
            two_keys += 1;
        }
        for kiss in lcs {
            let what = format!("{name} {:?}", kiss.kind());
            let (o, bad) = fillet(&what, &body, &[Meet::Contact(kiss)], 0.05);
            match o {
                Outcome::Built(b, dv) => {
                    if !close(dv, 2.0 * tube_horn(0.05))
                        || b.records().len() + 3 != body.records().len()
                        || b.solids().count() + 1 != body.solids().count()
                        || !bad.is_empty()
                    {
                        fails.push(format!("{what}: built dV {dv}, {bad:?}"));
                    }
                }
                Outcome::Refused(v) => fails.push(format!("{what}: refused {v}")),
            }
        }
    }
    report("row associations", &fails);
    assert!(fails.is_empty(), "every kiss of every association builds");
    assert_eq!(
        two_keys, 4,
        "the four associations with a two-piece second operand leave caps on two stored planes"
    );
}

/// A unit rod about `(0, 1)` resting on a plate of half-width `half`
/// (`y ≤ 0`), the whole rod turned by `th` radians about the y axis, which
/// keeps the plate's top face `y = 0` and so the touch exact. The line
/// is the rod's axis: the rod's caps are square to it and the plate's
/// wide caps are tilted by `th`.
fn tilted_rod(th: f64) -> AtRestBody<f64> {
    finished(
        "a tilted rod",
        extruded(
            sketch_from_axes(
                Point3::new(-0.5 * th, 0.0, 0.0),
                Vec3::new(1.0, 0.0, -th),
                Vec3::new(0.0, 1.0, 0.0),
                tol(),
            ),
            vec![circle((0.0, 1.0), 1.0, 0.3)],
            1.0,
            tol(),
        ),
        tol(),
    )
}

/// A unit rod about `(0, 1)` along z whose top cap is cut `th` radians
/// off square (about the y axis, through `(0, 0, 1)`): the line is the
/// rod's axis, the plate's caps are square to it, and the rod's small
/// top cap is tilted by `th`.
fn rod_with_a_tilted_cap(th: f64) -> AtRestBody<f64> {
    let cutter = finished(
        "a tilted cutter",
        prism_on(
            sketch_from_axes(
                Point3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, th),
                Vec3::new(0.0, 1.0, 0.0),
                tol(),
            ),
            corners(&[(-5.0, -5.0), (5.0, -5.0), (5.0, 5.0), (-5.0, 5.0)]),
            5.0,
            tol(),
        ),
        tol(),
    );
    let tall = slab_h(vec![circle((0.0, 1.0), 1.0, 0.3)], 2.0);
    try_subtract(&tall, &cutter).expect("the cut rod builds")
}

/// The kiss of a rod on a plate at r = 0.2: built to the closed form,
/// or the refusal's variant.
fn kiss(what: &str, body: &AtRestBody<f64>) -> Result<(), String> {
    let [c] = line_contacts(body)[..] else {
        return Err(format!("{what}: not one line contact"));
    };
    match fillet(what, body, &[Meet::Contact(c)], 0.2) {
        (Outcome::Built(_, dv), bad) if close(dv, 2.0 * rod_horn(0.2)) && bad.is_empty() => Ok(()),
        (Outcome::Built(_, dv), bad) => Err(format!("built dV {dv}, {bad:?}")),
        (Outcome::Refused(v), _) => Err(v),
    }
}

/// **A contact's two caps that are not one plane over both their
/// extents refuse typed `Caps`, whichever cap is tilted and whichever
/// survives the fusion.** A rod on a plate 50 or 500 wide, the tilt
/// `c · ε / half` with c = 30 or 100: a few ε across the rod's small cap,
/// tens of ε across the plate's wide one.
/// - The plate's wide caps tilted (the whole rod turned): the rod's caps
///   are exact, and the plate's far rims stand tens of ε off them.
/// - The rod's small top cap tilted (cut off square): its tilt levered
///   at its own reach is under ε, but the plate's far rims stand tens of
///   ε off its plane. Both union orders build the body, and each keeps a
///   different cap at the fusion.
///
/// Each end's two caps are decided not one plane
/// (`sweep::blend::BlendDecision::ContactCapsOnePlane`), and the kiss refuses
/// `ContactUnbuilt::Caps`. The tilted plate is unioned rod first, the
/// order whose union builds at every ε row
/// (`work/sect/a-plate-and-a-rod-with-caps-tilted-1e-10-unions-in-one-operand-order-only.md`),
/// and only on the plate 500 wide: on the plate 50 wide the turned rod
/// and the plate refuse to union in either order at every ε row.
/// A rod's small cap tilted by ε/40 beside a plate 2 wide is one plane
/// within ε, and builds in either order.
#[test]
fn caps_not_one_plane_over_both_extents_refuse_caps() {
    let eps = tol().eps();
    let mut fails = Vec::new();
    let plate = |half: f64| slab(vec![rect(-half, -1.0, half, 0.0)]);
    for (half, c) in [(50.0, 30.0), (500.0, 30.0), (500.0, 100.0)] {
        let th = c * eps / half;
        let rod = rod_with_a_tilted_cap(th);
        let p = plate(half);
        for (order, body) in [
            ("plate, rod", union("plate, rod", &p, &rod)),
            ("rod, plate", union("rod, plate", &rod, &p)),
        ] {
            let what = format!("small cap tilted half={half} th={th:e} {order}");
            match kiss(&what, &body) {
                Err(v) if v == "ContactUnbuilt::Caps" => {}
                got => fails.push(format!("{what}: {got:?}, want ContactUnbuilt::Caps")),
            }
        }
        if half > 100.0 {
            let what = format!("wide caps tilted half={half} th={th:e} rod, plate");
            let body = union("rod, plate", &tilted_rod(th), &p);
            match kiss(&what, &body) {
                Err(v) if v == "ContactUnbuilt::Caps" => {}
                got => fails.push(format!("{what}: {got:?}, want ContactUnbuilt::Caps")),
            }
        }
    }
    let (rod, p) = (rod_with_a_tilted_cap(0.05 * eps / 2.0), plate(2.0));
    for (order, body) in [
        ("plate, rod", union("plate, rod", &p, &rod)),
        ("rod, plate", union("rod, plate", &rod, &p)),
    ] {
        let what = format!("small cap a hair off, plate 2 wide, {order}");
        if let Err(got) = kiss(&what, &body) {
            fails.push(format!("{what}: {got}, want built"));
        }
    }
    report("caps not one plane", &fails);
    assert!(fails.is_empty());
}

/// **Two caps on one stored plane are one plane exactly, so the plane
/// they share stands off each cap by that cap's own term alone.** A rod's
/// small top cap tilted by `0.4 · ε / 2` beside a plate 2 wide: the
/// plate's far rims stand about ε/2 off the tilted plane, within ε, and
/// twice that is not. Where the union leaves both caps on one stored
/// plane the reading is that one term, and the kiss builds in both
/// orders.
#[test]
fn caps_on_one_stored_plane_a_hair_off_square_build() {
    let th = 0.4 * tol().eps() / 2.0;
    let (rod, p) = (
        rod_with_a_tilted_cap(th),
        slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]),
    );
    let mut fails = Vec::new();
    for (order, body) in [
        ("plate, rod", union("plate, rod", &p, &rod)),
        ("rod, plate", union("rod, plate", &rod, &p)),
    ] {
        let what = format!("small cap tilted th={th:e}, plate 2 wide, {order}");
        if let Err(got) = kiss(&what, &body) {
            fails.push(format!("{what}: {got}, want built"));
        }
    }
    report("caps on one stored plane", &fails);
    assert!(fails.is_empty());
}
