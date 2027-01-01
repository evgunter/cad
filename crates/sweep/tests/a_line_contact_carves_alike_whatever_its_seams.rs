//! **A line contact's carve holds wherever its pieces' charts are split**
//! (`work/band/a-blend-names-a-line-contact-as-its-site.md`, the review
//! of PR 8994): every seam placement builds to the closed form or refuses
//! typed, no band face wears a source face's key, and a fillet consumes
//! its own three records and no other contact's. Lifted from the
//! reviewers' probes; each row asserts.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use crate::line_contact_support::*;

use geom::Surface;
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use sweep::blend::{Meet, fillet_edges};
use sweep::test_support::{corners, extruded, finished};
use topo::{AtRestBody, Cell};

/// **Kissing tubes over a matrix of seam placements**: every cell builds
/// to the closed form.
#[test]
fn kissing_tubes_build_alike_over_a_matrix_of_seams() {
    let mut fails: Vec<String> = Vec::new();
    // Tubes about (0,0) and (2,0): the line is at angle 0 on a and at
    // angle pi on b. Feet 0.3099 rad off it at r = 0.05, 0.6935 at 0.3.
    let seams_a = [0.05, 0.2, 0.3, 0.5, -0.2, 1.0];
    let seams_b = [PI / 2.0, PI - 0.2, PI + 0.2, PI - 0.5, 0.0];
    for sa in seams_a {
        for sb in seams_b {
            let a = slab(vec![circle((0.0, 0.0), 1.0, sa)]);
            let b = slab(vec![circle((2.0, 0.0), 1.0, sb)]);
            let kiss = union("kiss", &a, &b);
            let lc = line_contacts(&kiss);
            let [c] = lc[..] else {
                fails.push(format!(
                    "tubes sa={sa} sb={sb:.3}: {} line contacts",
                    lc.len()
                ));
                continue;
            };
            for r in [0.05, 0.3] {
                let what = format!("tubes sa={sa} sb={sb:.3}");
                check(&mut fails, &what, &kiss, c, r, 2.0 * tube_horn(r));
            }
        }
    }
    report("kissing tubes build alike over a matrix of seams", &fails);
    assert!(
        fails.is_empty(),
        "{} seam placements did not build alike",
        fails.len()
    );
}

/// **A rod on a plate over its seams**: every placement builds to the
/// closed form.
#[test]
fn a_rod_on_a_plate_builds_alike_over_its_seams() {
    let mut fails: Vec<String> = Vec::new();
    // The line at angle -pi/2; feet 0.841 rad off it at r = 0.2 and
    // 0.44 at r = 0.05.
    let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
    for s in [0.1, -0.1, 0.3, -0.3, 0.6, 0.8, 0.9, 1.2] {
        let rod = slab(vec![circle((0.0, 1.0), 1.0, -PI / 2.0 + s)]);
        let on = union("rod", &plate, &rod);
        let lc = line_contacts(&on);
        let [c] = lc[..] else {
            fails.push(format!("rod s={s}: {} line contacts", lc.len()));
            continue;
        };
        for r in [0.05, 0.2] {
            let what = format!("rod-on-plate s={s}");
            check(&mut fails, &what, &on, c, r, 2.0 * rod_horn(r));
        }
    }
    report("a rod on a plate builds alike over its seams", &fails);
    assert!(
        fails.is_empty(),
        "{} seam placements did not build alike",
        fails.len()
    );
}

/// **A rod in a bore over pairs of seams**: every placement builds to
/// the closed form.
#[test]
fn a_rod_in_a_bore_builds_alike_over_pairs_of_seams() {
    let mut fails: Vec<String> = Vec::new();
    for (sr, sb) in [
        (PI / 2.0, PI / 2.0),
        (0.3, PI / 2.0),
        (PI / 2.0, 0.1),
        (0.3, 0.1),
        (0.3, -0.1),
        (1.0, 0.05),
        (0.0, 0.2),
        (0.2, 0.0),
    ] {
        let block = slab(vec![
            rect(-2.0, -2.0, 2.0, 2.0),
            circle((0.0, 0.0), 1.0, sb),
        ]);
        let inner = slab(vec![circle((0.5, 0.0), 0.5, sr)]);
        let inside = union("bore", &block, &inner);
        let lc = line_contacts(&inside);
        let [c] = lc[..] else {
            fails.push(format!(
                "rod-in-bore sr={sr:.3} sb={sb:.3}: {} line contacts",
                lc.len()
            ));
            continue;
        };
        for r in [0.05, 0.2] {
            let what = format!("rod-in-bore sr={sr:.3} sb={sb:.3}");
            check(&mut fails, &what, &inside, c, r, 2.0 * bore_horn(r));
        }
    }
    report("a rod in a bore builds alike over pairs of seams", &fails);
    assert!(
        fails.is_empty(),
        "{} seam placements did not build alike",
        fails.len()
    );
}

/// **A seam at a foot**, and a hair off it: within the tolerance of the
/// foot the rim is not split there, and the contact refuses typed
/// (`ContactUnbuilt::Foot`); past it the band builds to the closed form.
/// The hairs are counted in tolerances, and the widest is a milliradian at
/// every one.
#[test]
fn a_seam_at_a_foot_refuses_typed_and_a_hair_off_it_builds() {
    let mut fails = Vec::new();
    let r = 0.05_f64;
    let foot = (r * r + 2.0 * r).sqrt().atan();
    let eps = tol().eps();
    let hairs = [eps, 1e2 * eps, 1e4 * eps, 1e-3];
    for d in [0.0].into_iter().chain(hairs).chain(hairs.map(|d| -d)) {
        let a = slab(vec![circle((0.0, 0.0), 1.0, foot + d)]);
        let b = slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
        let kiss = union("kiss", &a, &b);
        let [c] = line_contacts(&kiss)[..] else {
            fails.push(format!("d={d:e}: no single line contact"));
            continue;
        };
        let (o, bad) = fillet(
            &format!("seam at foot{d:+e}"),
            &kiss,
            &[Meet::Contact(c)],
            r,
        );
        let near = d.abs() <= eps;
        match o {
            Outcome::Built(_, dv) if !near && close(dv, 2.0 * tube_horn(r)) && bad.is_empty() => {}
            Outcome::Refused(v) if near && v == "ContactUnbuilt::Foot" => {}
            Outcome::Built(_, dv) => fails.push(format!("d={d:e}: built, dV {dv}, {bad:?}")),
            Outcome::Refused(v) => fails.push(format!("d={d:e}: refused {v}")),
        }
    }
    report("seam at a foot", &fails);
    assert!(fails.is_empty());
}

/// **Three mutual touches** (two kissing rods, both on one plate). Each
/// contact filleted first, then the others one after another: each
/// fillet builds, and consumes exactly its own three records.
#[test]
fn three_mutual_touches_each_consume_their_own_records() {
    let mut fails = Vec::new();
    for seam in [0.0, PI / 4.0, -PI / 2.0, 1.0] {
        let plate = slab(vec![rect(-3.0, -1.0, 5.0, 0.0)]);
        let r0 = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
        let r1 = slab(vec![circle((2.0, 1.0), 1.0, seam)]);
        let body = union("three", &union("two", &plate, &r0), &r1);
        let lcs = line_contacts(&body);
        eprintln!(
            "seam={seam:.3}: {} line contacts, {} records",
            lcs.len(),
            body.records().len()
        );
        if lcs.len() != 3 {
            fails.push(format!(
                "seam={seam:.3}: {} line contacts before",
                lcs.len()
            ));
            continue;
        }
        for first in 0..3 {
            let r = 0.1;
            let mut cur = body.clone();
            let mut step = 0;
            let mut pick = first;
            loop {
                let lcs = line_contacts(&cur);
                if lcs.is_empty() {
                    break;
                }
                let c = lcs[pick % lcs.len()];
                let what = format!("seam={seam:.3} first={first} step={step} {:?}", c.kind());
                let (o, bad) = fillet(&what, &cur, &[Meet::Contact(c)], r);
                for b in bad {
                    fails.push(format!("{what}: lineage: {b}"));
                }
                match o {
                    Outcome::Built(b, _) => {
                        let left = line_contacts(&b).len();
                        if left + 1 != lcs.len() || b.records().len() + 3 != cur.records().len() {
                            fails.push(format!(
                                "{what}: line contacts {} -> {left}, records {} -> {}",
                                lcs.len(),
                                cur.records().len(),
                                b.records().len()
                            ));
                        }
                        cur = *b;
                        pick = 0;
                    }
                    Outcome::Refused(v) => {
                        fails.push(format!("{what}: refused {v}"));
                        break;
                    }
                }
                step += 1;
            }
        }
    }
    report(
        "three mutual touches each consume their own records",
        &fails,
    );
    assert!(fails.is_empty());
}

/// **Two rods on one plate**, in the edge-face form (seams on
/// the lines) and mixed, both orders; and order independence of the
/// result.
#[test]
fn two_rods_on_a_plate_build_alike_in_either_order() {
    let mut fails = Vec::new();
    for (s0, s1) in [
        (-PI / 2.0, -PI / 2.0),
        (-PI / 2.0, 0.0),
        (0.0, -PI / 2.0),
        (-PI / 2.0 + 0.3, -PI / 2.0 - 0.3),
    ] {
        let plate = slab(vec![rect(-2.0, -1.0, 6.0, 0.0)]);
        let rods = [(0.0, 1.0), (4.0, 1.0)];
        let a = slab(vec![circle(rods[0], 1.0, s0)]);
        let b = slab(vec![circle(rods[1], 1.0, s1)]);
        let body = union("rods", &union("rod", &plate, &a), &b);
        let mut finals = Vec::new();
        for (named, other) in [(0, 1), (1, 0)] {
            let what = format!("s0={s0:.3} s1={s1:.3} named={named}");
            let c = contact_between(&body, rods[named], None);
            let (o, bad) = fillet(&what, &body, &[Meet::Contact(c)], 0.2);
            fails.extend(bad.into_iter().map(|b| format!("{what}: {b}")));
            let Outcome::Built(one, dv) = o else {
                fails.push(format!("{what}: first refused"));
                continue;
            };
            if !close(dv, 2.0 * rod_horn(0.2)) {
                fails.push(format!("{what}: dV {dv}"));
            }
            if one.records().len() + 3 != body.records().len() {
                fails.push(format!(
                    "{what}: records {} -> {}",
                    body.records().len(),
                    one.records().len()
                ));
            }
            let left = line_contacts(&one);
            if left.len() != 1 {
                fails.push(format!("{what}: {} line contacts left", left.len()));
                continue;
            }
            if contact_between(&one, rods[other], None) != left[0] {
                fails.push(format!("{what}: the contact left is not the other rod's"));
            }
            let then = format!("{what} then other");
            let (o, bad) = fillet(&then, &one, &[Meet::Contact(left[0])], 0.2);
            fails.extend(bad.into_iter().map(|b| format!("{then}: {b}")));
            match o {
                Outcome::Built(two, dv) => {
                    if !close(dv, 2.0 * rod_horn(0.2)) || two.solids().count() != 1 {
                        fails.push(format!("{then}: dV {dv} solids {}", two.solids().count()));
                    }
                    if !line_contacts(&two).is_empty() {
                        fails.push(format!("{then}: a line contact left"));
                    }
                    finals.push((
                        volume("two", &two),
                        two.faces().count(),
                        two.records().len(),
                    ));
                }
                Outcome::Refused(v) => fails.push(format!("{then}: refused {v}")),
            }
        }
        eprintln!("s0={s0:.3} s1={s1:.3}: finals (volume, faces, records) {finals:?}");
        if let [x, y] = finals[..]
            && ((x.0 - y.0).abs() > 1e-9 || x.1 != y.1 || x.2 != y.2)
        {
            fails.push(format!(
                "s0={s0:.3} s1={s1:.3}: the two orders differ: {x:?} vs {y:?}"
            ));
        }
    }
    report("two rods on a plate build alike in either order", &fails);
    assert!(fails.is_empty());
}

/// **Two rods close on one plate**, kissing or nearly, so the first
/// fillet's band runs toward the second rod's line.
#[test]
fn two_rods_close_on_one_plate_build_or_refuse_typed() {
    let mut fails = Vec::new();
    for gap in [2.2, 2.5, 3.0] {
        let plate = slab(vec![rect(-2.0, -1.0, 6.0, 0.0)]);
        let rods = [(0.0, 1.0), (gap, 1.0)];
        let a = slab(vec![circle(rods[0], 1.0, 0.3)]);
        let b = slab(vec![circle(rods[1], 1.0, 0.3)]);
        let body = union("rods", &union("rod", &plate, &a), &b);
        eprintln!(
            "gap={gap}: {} line contacts, {} records",
            line_contacts(&body).len(),
            body.records().len()
        );
        for named in [0, 1] {
            for r in [0.05, 0.2, 0.4] {
                let c = contact_between(&body, rods[named], None);
                let what = format!("gap={gap} named={named}");
                let (o, bad) = fillet(&what, &body, &[Meet::Contact(c)], r);
                match o {
                    Outcome::Built(b, dv) => {
                        let lost = line_contacts(&body).len() - line_contacts(&b).len();
                        if !close(dv, 2.0 * rod_horn(r))
                            || lost != 1
                            || b.records().len() + 3 != body.records().len()
                            || !bad.is_empty()
                        {
                            fails.push(format!("{what} r={r}: built dV {dv}, {bad:?}"));
                        }
                    }
                    Outcome::Refused(v) => {
                        if is_defect(&v) {
                            fails.push(format!("{what} r={r}: defect-class refusal {v}"));
                        }
                    }
                }
            }
        }
    }
    report("two rods close", &fails);
    assert!(fails.is_empty());
}

/// **A support whose stored surface spans faces that are not
/// adjacent**: the plate's top cut into lands by a groove subtracted from
/// it. The groove beyond the foot, under the band, and where the foot
/// would fall. Asserts that a build has the un-grooved closed form only
/// where the groove is clear of the band, and that no outcome is a
/// defect-class refusal.
#[test]
fn a_grooved_plate_builds_only_where_the_groove_clears_the_band() {
    let mut fails = Vec::new();
    let r = 0.2_f64; // foot at x = 0.894
    for (x0, x1, through) in [
        (1.2, 1.4, false),
        (0.3, 0.5, false),
        (0.8, 1.0, false),
        (0.3, 0.5, true),
        (1.2, 1.4, true),
        (-0.5, -0.3, false),
    ] {
        let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
        let depth = if through { -1.5 } else { -0.3 };
        // The cutter overshoots in z so only the plate's top (and, through, its bottom) is cut.
        let cutter = finished(
            "cutter",
            extruded(
                SketchPlane::xy(),
                vec![rect(x0, depth, x1, 0.5)],
                1.0,
                tol(),
            ),
            tol(),
        );
        let Some(grooved) = try_subtract(&plate, &cutter) else {
            continue;
        };
        let mut tops: Vec<_> = grooved
            .faces()
            .filter(|(k, _)| match grooved.face_surface(*k) {
                Ok(Surface::Plane { frame }) => {
                    frame.axis().y.abs() > 0.5 && frame.origin().y.abs() < 1e-9
                }
                _ => false,
            })
            .map(|(k, f)| format!("{k:?}/{:?}/{:?}", f.surface, f.sense))
            .collect();
        tops.sort();
        eprintln!(
            "groove [{x0},{x1}] through={through}: plate solids {} top faces key/surface/sense {tops:?}",
            grooved.solids().count()
        );
        let rod = slab(vec![circle((0.0, 1.0), 1.0, 0.0)]);
        let on = union("grooved+rod", &grooved, &rod);
        let lc = line_contacts(&on);
        let [c] = lc[..] else {
            eprintln!("{} line contacts", lc.len());
            continue;
        };
        let what = format!("groove [{x0},{x1}] through={through}");
        let (o, bad) = fillet(&what, &on, &[Meet::Contact(c)], r);
        fails.extend(bad.into_iter().map(|b| format!("{what}: {b}")));
        let clear = x0.abs().min(x1.abs()) > 0.894 + 1e-6;
        match o {
            Outcome::Built(_, dv) => {
                let ok = close(dv, 2.0 * rod_horn(r));
                eprintln!("built, dV {dv} closed form {} ok={ok}", 2.0 * rod_horn(r));
                if !clear {
                    fails.push(format!(
                        "{what}: BUILT with a groove under the band, dV {dv}"
                    ));
                } else if !ok {
                    fails.push(format!("{what}: dV {dv}"));
                }
            }
            Outcome::Refused(v) => {
                eprintln!("refused {v}");
                if is_defect(&v) {
                    fails.push(format!("{what}: defect-class refusal {v}"));
                }
                if clear {
                    fails.push(format!(
                        "{what}: refused {v} with the groove clear of the band"
                    ));
                }
            }
        }
    }
    report(
        "a grooved plate builds only where the groove clears the band",
        &fails,
    );
    assert!(fails.is_empty());
}

fn bridged(s: f64, both: bool, top: f64) -> AtRestBody<f64> {
    let a = slab_h(vec![circle((0.0, 0.0), s, PI / 2.0)], s);
    let b = slab_h(vec![circle((2.0 * s, 0.0), s, PI / 2.0)], s);
    let block = slab_h(vec![rect(-0.5 * s, top * s, 2.5 * s, 1.5 * s)], s);
    let mut body = union("bridged", &union("kiss", &a, &b), &block);
    if both {
        let under = slab_h(vec![rect(-0.5 * s, -1.5 * s, 2.5 * s, -top * s)], s);
        body = union("bridged twice", &body, &under);
    }
    body
}

/// MINOR 1: the cap ring across scales and radii. Asserts no
/// defect-class refusal and the closed form where it builds. The scales
/// under a centimetre are lengths in metres up to a tolerance of `1e-9`, and
/// past it as many tolerances as they are there ([`small`]), a thousand at
/// the least.
#[test]
fn the_bridged_tubes_cap_ring_reads_at_every_scale() {
    let mut fails = Vec::new();
    let smalls = [3e-4, 1e-4, 1e-5, 1e-6].map(small);
    for s in [10.0, 1.0, 1e-2].into_iter().chain(smalls) {
        for rr in [0.05, 0.3] {
            let body = bridged(s, false, 0.9);
            let lc = line_contacts(&body);
            let [c] = lc[..] else {
                eprintln!("s={s:e}: {} line contacts", lc.len());
                continue;
            };
            let what = format!("bridged s={s:e} r={rr}s");
            let (o, _) = fillet(&what, &body, &[Meet::Contact(c)], rr * s);
            let want = 2.0 * tube_horn(rr) * s.powi(3);
            match o {
                Outcome::Built(_, dv) => {
                    let ok = (dv - want).abs() < 1e-6 * want;
                    eprintln!("{what}: built ok={ok} dv={dv:e} want={want:e}");
                    if !ok {
                        fails.push(format!("{what}: dV {dv:e} want {want:e}"));
                    }
                }
                Outcome::Refused(v) => {
                    eprintln!("{what}: refused {v}");
                    if is_defect(&v) {
                        fails.push(format!("{what}: defect-class refusal {v}"));
                    }
                }
            }
        }
    }
    report("the bridged tubes cap ring reads at every scale", &fails);
    assert!(fails.is_empty());
}

/// MINOR 1: a thin void (the block's underside just above the ball),
/// and a cap pinched twice (a block above and one below). Asserts no
/// defect-class refusal and the closed form where it builds. The small
/// scale is a tenth of a millimetre up to a tolerance of `1e-9`, and past it
/// as many tolerances as that is there ([`small`]).
#[test]
fn the_bridged_tubes_cap_ring_reads_in_every_shape() {
    let mut fails = Vec::new();
    for top in [0.33, 0.35, 0.5] {
        let body = bridged(1.0, false, top);
        if let [c] = line_contacts(&body)[..] {
            let what = format!("thin void, block from y={top}");
            let (o, _) = fillet(&what, &body, &[Meet::Contact(c)], 0.05);
            match o {
                Outcome::Built(_, dv) => {
                    if !close(dv, 2.0 * tube_horn(0.05)) {
                        fails.push(format!("{what}: dV {dv}"));
                    }
                }
                Outcome::Refused(v) => {
                    if is_defect(&v) {
                        fails.push(format!("{what}: defect-class refusal {v}"));
                    }
                }
            }
        }
    }
    for s in [1.0, small(1e-4)] {
        let body = bridged(s, true, 0.9);
        let lc = line_contacts(&body);
        eprintln!(
            "twice-bridged s={s:e}: solids {} line contacts {}",
            body.solids().count(),
            lc.len()
        );
        if let [c] = lc[..] {
            let what = format!("twice-bridged s={s:e}");
            let (o, _) = fillet(&what, &body, &[Meet::Contact(c)], 0.05 * s);
            let want = 2.0 * tube_horn(0.05) * s.powi(3);
            match o {
                Outcome::Built(b, dv) => {
                    let ok = (dv - want).abs() < 1e-6 * want;
                    eprintln!("{what}: built ok={ok} records left {}", b.records().len());
                    if !ok {
                        fails.push(format!("{what}: dV {dv:e} want {want:e}"));
                    }
                }
                Outcome::Refused(v) => {
                    if is_defect(&v) {
                        fails.push(format!("{what}: defect-class refusal {v}"));
                    }
                }
            }
        }
    }
    report("the bridged tubes cap ring reads in every shape", &fails);
    assert!(fails.is_empty());
}

/// The ruling: the doors take any `Into<Meet> + Copy`, an `EdgeKey`
/// slice compiles as before, the payload is `topo::Contact`, and a
/// contact builds one band per crescent.
#[test]
fn a_requested_kiss_edge_is_still_an_edge_and_its_contact_still_builds() {
    let a = slab(vec![circle((0.0, 0.0), 1.0, 0.0)]);
    let b = slab(vec![circle((2.0, 0.0), 1.0, 0.0)]);
    let kiss = union("kiss", &a, &b);
    let [c] = line_contacts(&kiss)[..] else {
        panic!("one line contact")
    };
    // The payload is topo::Contact, by type.
    let m: Meet = c.into();
    let Meet::Contact(payload) = m else {
        panic!("a contact lowers to Meet::Contact")
    };
    let _: topo::Contact = payload;
    // An EdgeKey slice through the same door.
    let (e, _) = kiss.edges().next().unwrap();
    let edges: &[topo::EdgeKey] = &[e];
    let _ = fillet_edges(&kiss, edges, 0.01, tol());
    let me: Meet = e.into();
    assert!(matches!(me, Meet::Edge(k) if k == e));
    // A bare Contact slice through the same door (Into<Meet>).
    let out = fillet_edges(&kiss, &[c], 0.05, tol()).expect("a Contact slice builds");
    assert_eq!(out.blend_faces.len(), 2, "one band per crescent");
    assert_eq!(out.naming.contact_bands.len(), 2);
    // The refusal site names the contact and one crescent.
    let block = slab(vec![
        rect(-2.0, -2.0, 2.0, 2.0),
        circle((0.0, 0.0), 1.0, 0.0),
    ]);
    let rod = slab(vec![circle((0.5, 0.0), 0.5, 0.0)]);
    let inside = union("bore", &block, &rod);
    let [c] = line_contacts(&inside)[..] else {
        panic!("one line contact")
    };
    let e = fillet_edges(&inside, &[c], 0.6, tol()).expect_err("no room");
    eprintln!("refusal: {:?}", e.error);
}

/// **Two kissing rods on a plate keep each other's records**, their
/// seams on the kiss (`seam = 0`) or under the rods (`seam = −π/2`). Each
/// of the three contacts is filleted on the body as the union left it:
/// a build consumes exactly its own three records and one line contact,
/// and orphans no end record. With the seams on the kiss, a rod–plate
/// fillet merges the rod's faces across the kiss's edge; the kiss's
/// record is carried onto the merged face, the other rod's edge along it.
#[test]
fn two_kissing_rods_on_a_plate_keep_each_others_records() {
    let mut fails = Vec::new();
    for seam in [0.0, -PI / 2.0] {
        let plate = slab(vec![rect(-3.0, -1.0, 5.0, 0.0)]);
        let r0 = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
        let r1 = slab(vec![circle((2.0, 1.0), 1.0, seam)]);
        let body = union("three", &union("two", &plate, &r0), &r1);
        assert!(
            no_orphaned_ends(&body),
            "seam={seam}: the union orphans no end"
        );
        let lcs = line_contacts(&body);
        assert_eq!(lcs.len(), 3, "seam={seam}: three line contacts");
        for c in lcs {
            let what = format!("seam={seam:.3} {:?}", c.kind());
            let (o, bad) = fillet(&what, &body, &[Meet::Contact(c)], 0.1);
            match o {
                Outcome::Built(b, _) => {
                    if b.records().len() + 3 != body.records().len()
                        || line_contacts(&b).len() != 2
                        || !no_orphaned_ends(&b)
                        || !bad.is_empty()
                    {
                        fails.push(format!(
                            "{what}: records {} -> {}, line contacts {}, orphans {}, {bad:?}",
                            body.records().len(),
                            b.records().len(),
                            line_contacts(&b).len(),
                            !no_orphaned_ends(&b)
                        ));
                    }
                }
                Outcome::Refused(v) => fails.push(format!("{what}: refused {v}")),
            }
        }
    }
    report("two kissing rods", &fails);
    assert!(fails.is_empty());
}

/// **A foot on the quadrant seam**: the ball as big as the rod, a rod on
/// a plate drawn with its seam at the quadrant, where the foot stands on
/// the rod's equator. That one refuses typed (`ContactUnbuilt::Foot`);
/// every other seam and size builds to the closed form.
#[test]
fn a_foot_on_the_quadrant_seam_refuses_typed() {
    let mut fails = Vec::new();
    let plate = slab(vec![rect(-4.0, -1.0, 4.0, 0.0)]);
    for seam in [0.0, 0.5, -PI / 2.0] {
        let rod = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
        let on = union("rod", &plate, &rod);
        let [c] = line_contacts(&on)[..] else {
            continue;
        };
        for r in [1.0, 0.999, 1.001] {
            let (o, _) = fillet(
                &format!("rod on plate seam={seam:.3} ball=rod"),
                &on,
                &[c.into()],
                r,
            );
            let at_seam = seam == 0.0 && r == 1.0;
            match o {
                Outcome::Built(_, dv) if !at_seam && close(dv, 2.0 * rod_horn(r)) => {}
                Outcome::Refused(v) if at_seam && v == "ContactUnbuilt::Foot" => {}
                Outcome::Built(_, dv) => fails.push(format!("seam={seam:.3} r={r}: built dV {dv}")),
                Outcome::Refused(v) => fails.push(format!("seam={seam:.3} r={r}: refused {v}")),
            }
        }
    }
    report("quadrant seam", &fails);
    assert!(fails.is_empty());
}

/// **A third piece touches the support face a foot
/// lands on beyond a seam** (the face whose key the carve may hand to the
/// band). The kiss is filleted; the third piece's contact must stay, on
/// a live face that is no band, and then build.
#[test]
fn a_touch_on_the_face_beyond_a_seam_is_kept() {
    // Pinned red (`work/atrest/a-touch-on-the-face-beyond-a-seam-refuses-its-second-plate-as-ends-unbuilt-since-pr-12236.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[
            geom_core::tolerance::DEFAULT_EPS,
            1e-6,
            test_utils::least_eps(),
        ],
        "the touch beyond a seam",
        &["kiss with plates on tube a then plate 1: refused ContactUnbuilt::Ends"],
        a_touch_on_the_face_beyond_a_seam_is_kept_row,
    );
}

/// The row [`a_touch_on_the_face_beyond_a_seam_is_kept`] runs, under its pin.
fn a_touch_on_the_face_beyond_a_seam_is_kept_row() {
    let mut fails = Vec::new();
    for sa in [0.2, -0.2, 0.05] {
        let a = slab(vec![circle((0.0, 0.0), 1.0, sa)]);
        let b = slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
        // A plate resting on tube a's top, and one hanging under it.
        let over = slab(vec![rect(-1.0, 1.0, 0.9, 2.0)]);
        let under = slab(vec![rect(-1.0, -2.0, 0.9, -1.0)]);
        let body = union(
            "under",
            &union("over", &union("kiss", &a, &b), &over),
            &under,
        );
        let lcs = line_contacts(&body);
        eprintln!(
            "sa={sa}: {} line contacts, {} records",
            lcs.len(),
            body.records().len()
        );
        let kiss = contact_between(&body, (0.0, 0.0), Some((2.0, 0.0)));
        let what = format!("sa={sa} kiss with plates on tube a");
        let out = match fillet_edges(&body, &[kiss], 0.05, tol()) {
            Ok(out) => out,
            Err(e) => {
                let v = variant(&e.error);
                eprintln!("{what}: refused {v}: {:?}", e.error);
                if is_defect(&v) {
                    fails.push(format!("{what}: defect-class refusal {v}"));
                }
                continue;
            }
        };
        let bands: Vec<_> = out.naming.contact_bands.iter().map(|(f, _)| *f).collect();
        let built = finished("built", out.body, tol());
        eprintln!(
            "{what}: built, records {} -> {}, bands {bands:?}",
            body.records().len(),
            built.records().len()
        );
        for r in records_of(&built) {
            eprintln!("after: {r}");
        }
        if built.records().len() + 3 != body.records().len() {
            fails.push(format!(
                "{what}: records {} -> {}",
                body.records().len(),
                built.records().len()
            ));
        }
        for row in built.records().rows() {
            for cell in row.record.cells() {
                if let Cell::Face(f) = cell
                    && bands.contains(&f)
                {
                    fails.push(format!("{what}: a kept record names the band {f:?}"));
                }
            }
        }
        let left = line_contacts(&built);
        if left.len() != 2 {
            fails.push(format!("{what}: {} line contacts left, want 2", left.len()));
        }
        let mut cur = built;
        for step in 0..2 {
            let Some(&c) = line_contacts(&cur).first() else {
                break;
            };
            let (o, _) = fillet(
                &format!("{what}, then plate {step}"),
                &cur,
                &[c.into()],
                0.05,
            );
            match o {
                Outcome::Built(b, dv) => {
                    if !close(dv, 2.0 * rod_horn(0.05)) {
                        fails.push(format!("{what} then plate {step}: dV {dv}"));
                    }
                    cur = *b;
                }
                Outcome::Refused(v) => {
                    fails.push(format!("{what} then plate {step}: refused {v}"));
                    break;
                }
            }
        }
    }
    report("a touch on the face beyond a seam is kept", &fails);
    assert!(fails.is_empty(), "{fails:?}");
}

/// **The rod in a bore over a grid of seams**, each piece's seam on
/// either side of the touch and off it, up to a ball of radius 0.45 (the
/// crescent's room is ½): every cell builds to the closed form, one
/// solid, its own three records consumed, no band wearing a source key.
#[test]
fn a_rod_in_a_bore_builds_alike_over_a_grid_of_seams() {
    let mut fails: Vec<String> = Vec::new();
    for sr in [PI / 2.0, 0.3, -0.3, 1.0, -1.0] {
        for sb in [-0.3, -0.1, -0.05, 0.05, 0.1, 0.3, 0.6, PI / 2.0] {
            let block = slab(vec![
                rect(-2.0, -2.0, 2.0, 2.0),
                circle((0.0, 0.0), 1.0, sb),
            ]);
            let inner = slab(vec![circle((0.5, 0.0), 0.5, sr)]);
            let inside = union("bore", &block, &inner);
            let lc = line_contacts(&inside);
            let [c] = lc[..] else {
                fails.push(format!(
                    "bore sr={sr:.3} sb={sb:.3}: {} line contacts",
                    lc.len()
                ));
                continue;
            };
            for r in [0.05, 0.2, 0.35, 0.45] {
                let what = format!("bore sr={sr:.3} sb={sb:.3}");
                check(&mut fails, &what, &inside, c, r, 2.0 * bore_horn(r));
            }
        }
    }
    report("bore grid", &fails);
    assert!(
        fails.is_empty(),
        "{} seam placements did not build alike",
        fails.len()
    );
}

/// **A rod in a corner keeps its wall contact**: resting on the floor and
/// against the wall of one L-shaped piece, wherever the rod's seam is.
/// The floor contact is filleted, and the wall's line contact stays,
/// then builds too. With the seam on the wall's line (the quadrant seam),
/// step 6 merges the rod's halves across that seam, and the wall's record
/// is carried from the seam onto the merged face.
#[test]
fn a_rod_in_a_corner_keeps_its_wall_contact() {
    let mut fails = Vec::new();
    let corner = slab(vec![bulge_loop(corners(&[
        (-3.0, -1.0),
        (2.0, -1.0),
        (2.0, 3.0),
        (1.0, 3.0),
        (1.0, 0.0),
        (-3.0, 0.0),
    ]))]);
    for seam in [0.5, 0.0] {
        let rod = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
        let body = union("a rod in a corner", &corner, &rod);
        let lcs = line_contacts(&body);
        eprintln!(
            "seam={seam}: {} line contacts, {} records",
            lcs.len(),
            body.records().len()
        );
        for r in records_of(&body) {
            eprintln!("before: {r}");
        }
        // The floor's: the one with a cell on the plane y = 0 (a face), or
        // an edge through (0, 0).
        let floor = lcs.iter().copied().find(|c| {
            c.cells().iter().any(|cell| {
                let w = where_is(&body, *cell);
                w.contains("n(0,1,0)") || w.contains("E[(0.000,0.000")
            })
        });
        let Some(floor) = floor else {
            fails.push(format!("seam={seam}: no floor contact among {lcs:?}"));
            continue;
        };
        let (o, _) = fillet(&format!("corner seam={seam}"), &body, &[floor.into()], 0.1);
        match o {
            Outcome::Built(b, dv) => {
                for r in records_of(&b) {
                    eprintln!("after: {r}");
                }
                let left = line_contacts(&b).len();
                if !close(dv, 2.0 * rod_horn(0.1)) {
                    fails.push(format!("seam={seam}: dV {dv}"));
                }
                if left != 1 || b.records().len() + 3 != body.records().len() {
                    fails.push(format!(
                        "seam={seam}: line contacts {} -> {left} (want 1), records {} -> {} (want -3)",
                        lcs.len(),
                        body.records().len(),
                        b.records().len()
                    ));
                    continue;
                }
                let wall = line_contacts(&b)[0];
                let (o, bad) = fillet(
                    &format!("corner seam={seam}, then the wall"),
                    &b,
                    &[wall.into()],
                    0.1,
                );
                match o {
                    Outcome::Built(w, dv) => {
                        if !close(dv, 2.0 * rod_horn(0.1))
                            || w.records().len() + 3 != b.records().len()
                            || !bad.is_empty()
                        {
                            fails.push(format!("seam={seam}, then the wall: dV {dv}, {bad:?}"));
                        }
                    }
                    Outcome::Refused(v) => {
                        fails.push(format!("seam={seam}, then the wall: refused {v}"))
                    }
                }
            }
            Outcome::Refused(v) => fails.push(format!("seam={seam}: refused {v}")),
        }
    }
    report("a rod in a corner keeps its wall contact", &fails);
    assert!(fails.is_empty());
}
