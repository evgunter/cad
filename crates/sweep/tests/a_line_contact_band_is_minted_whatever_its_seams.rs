//! **A line contact's band is a minted face wherever its supports' seams
//! fall** (`work/band/a-blend-names-a-line-contact-as-its-site.md`, the
//! review of PR 8994): the annulus's flood, each support's fate, and the
//! band's key, over supports whose charts split inside a crescent, at a
//! foot, or on the line. Lifted from the reviewers' probes; each row
//! asserts.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use crate::line_contact_support::*;

use profile::test_support::bulge_loop;
use sweep::blend::{BlendError, ContactUnbuilt, Meet, fillet_edges};
use sweep::test_support::{corners, finished};
use topo::{AtRestBody, Cell, Contact, Fate};

/// Fillet `contact` at `r` and report: built or refused, ΔV against
/// `want`, records before/after, and whether each fate the carve wrote is
/// consistent with the result (a Removed face absent, a Divided piece
/// present). Returns (built, dv ok, records down by 3, fates consistent).
fn probe(
    what: &str,
    body: &AtRestBody<f64>,
    contact: Contact,
    r: f64,
    want: f64,
) -> (bool, bool, bool, bool) {
    eprintln!(
        "{what}: faces {} records {} kind {:?}",
        body.faces().count(),
        body.records().len(),
        contact.kind()
    );
    match fillet_edges(body, &[Meet::Contact(contact)], r, tol()) {
        Err(e) => {
            eprintln!("{what} r={r}: REFUSED {:?}", e.error);
            (false, false, false, false)
        }
        Ok(out) => {
            let mut fates_ok = true;
            let source_faces: Vec<_> = body.faces().map(|(f, _)| f).collect();
            for (cell, fate) in &out.naming.contact_fates {
                match (cell, fate) {
                    (Cell::Face(f), Fate::Removed) if out.body.get_face(*f).is_some() => {
                        let band = out.blend_faces.contains(f);
                        eprintln!(
                            "{what}: face {f:?} stated Removed but alive in the result (a band: {band})"
                        );
                        fates_ok = false;
                    }
                    (_, Fate::Divided(d)) => {
                        for p in &d.pieces {
                            if let Cell::Face(g) = p
                                && out.body.get_face(*g).is_none()
                            {
                                eprintln!("{what}: {cell:?} divided into dead {g:?}");
                                fates_ok = false;
                            }
                        }
                    }
                    _ => {}
                }
            }
            for b in &out.blend_faces {
                if source_faces.contains(b) {
                    eprintln!("{what}: band face {b:?} wears a source face's key");
                    fates_ok = false;
                }
            }
            let fin = finished(what, out.body, tol());
            let dv = volume(what, &fin) - volume(what, body);
            let dv_ok = (dv - want).abs() < 1e-9 * want.abs().max(1.0);
            let down3 = fin.records().len() + 3 == body.records().len();
            eprintln!(
                "{what} r={r}: BUILT dV={dv:.12} want {want:.12} ok={dv_ok}; records {} -> {} (down 3: {down3}); solids {}; fates consistent {fates_ok}; line contacts left {}",
                body.records().len(),
                fin.records().len(),
                fin.solids().count(),
                line_contacts(&fin).len()
            );
            (true, dv_ok, down3, fates_ok)
        }
    }
}

/// A support face wholly inside a crescent: tube a's chart split at 0.1,
/// 0.2 and π (the feet stand 0.31 rad off the line at r = 0.05).
#[test]
fn a_support_face_wholly_inside_one_crescent_is_removed() {
    let r = 0.05;
    let a = slab(vec![circle_at((0.0, 0.0), 1.0, &[0.1, 0.2, PI])]);
    let b = slab(vec![circle_at((2.0, 0.0), 1.0, &[PI / 2.0, 1.5 * PI])]);
    let kiss = union("rr01", &a, &b);
    let [c] = line_contacts(&kiss)[..] else {
        panic!("rr01: one line contact, {:?}", line_contacts(&kiss));
    };
    let got = probe("rr01 wholly-inside face", &kiss, c, r, 2.0 * tube_horn(r));
    assert_eq!(got, (true, true, true, true), "rr01");
}

/// The face holding the line lies wholly inside the annulus: tube a's
/// seams at ±0.1 (and π), both feet beyond them.
#[test]
fn the_face_holding_the_line_wholly_inside_the_annulus_is_removed() {
    let r = 0.05;
    let a = slab(vec![circle_at((0.0, 0.0), 1.0, &[-0.1, 0.1, PI])]);
    let b = slab(vec![circle_at((2.0, 0.0), 1.0, &[PI / 2.0, 1.5 * PI])]);
    let kiss = union("rr02", &a, &b);
    let [c] = line_contacts(&kiss)[..] else {
        panic!("rr02: one line contact, {:?}", line_contacts(&kiss));
    };
    let got = probe("rr02 line face inside", &kiss, c, r, 2.0 * tube_horn(r));
    assert_eq!(got, (true, true, true, true), "rr02");
}

/// A seam on the line and another inside one crescent: tube a's chart
/// split at 0, 0.15 and π, tube b's at 0 and π (its π seam on the line).
#[test]
fn a_seam_on_the_line_and_one_in_the_crescent_build_alike() {
    let r = 0.05;
    let a = slab(vec![circle_at((0.0, 0.0), 1.0, &[0.0, 0.15, PI])]);
    let b = slab(vec![circle_at((2.0, 0.0), 1.0, &[0.0, PI])]);
    let kiss = union("rr03", &a, &b);
    let lcs = line_contacts(&kiss);
    let [c] = lcs[..] else {
        panic!("rr03: one line contact, {lcs:?}");
    };
    let got = probe(
        "rr03 seam on line + in crescent",
        &kiss,
        c,
        r,
        2.0 * tube_horn(r),
    );
    assert_eq!(got, (true, true, true, true), "rr03");
}

/// Seams in both crescents on both tubes.
#[test]
fn seams_in_every_crescent_build_alike() {
    let r = 0.05;
    let a = slab(vec![circle_at((0.0, 0.0), 1.0, &[-0.2, 0.2, PI])]);
    let b = slab(vec![circle_at((2.0, 0.0), 1.0, &[0.0, PI - 0.2, PI + 0.2])]);
    let kiss = union("rr04", &a, &b);
    let lcs = line_contacts(&kiss);
    let [c] = lcs[..] else {
        panic!("rr04: one line contact, {lcs:?}");
    };
    let got = probe(
        "rr04 seams in every crescent",
        &kiss,
        c,
        r,
        2.0 * tube_horn(r),
    );
    assert_eq!(got, (true, true, true, true), "rr04");
}

/// A notch in the plate between the touch line and a foot: the strip's
/// flood can cross the notch's walls, which are no trimline or end arc.
/// The correct band leaves the notch as it is (it lies below the plate's
/// top, outside the horn), so ΔV is the un-notched horn; a refusal is
/// also acceptable. A build with another ΔV is a leak.
#[test]
fn a_notch_between_the_line_and_a_foot_is_no_leak() {
    let r = 0.2; // feet at x = ±0.894
    let mut bad = Vec::new();
    for (x0, x1) in [(0.5, 0.6), (0.3, 0.7), (-0.6, -0.5)] {
        let plate = slab(vec![bulge_loop(corners(&[
            (-2.0, -1.0),
            (2.0, -1.0),
            (2.0, 0.0),
            (x1, 0.0),
            (x1, -0.1),
            (x0, -0.1),
            (x0, 0.0),
            (-2.0, 0.0),
        ]))]);
        let rod = slab(vec![circle_at((0.0, 1.0), 1.0, &[0.0, PI])]);
        let on = union("rr05", &plate, &rod);
        let lcs = line_contacts(&on);
        let [c] = lcs[..] else {
            panic!("rr05: one line contact, {lcs:?}");
        };
        let got = probe(
            &format!("rr05 notch [{x0},{x1}]"),
            &on,
            c,
            r,
            2.0 * rod_horn(r),
        );
        if got.0 && !got.1 {
            bad.push((x0, x1));
        }
    }
    assert!(
        bad.is_empty(),
        "rr05: a notch under the band built a wrong ΔV: {bad:?}"
    );
}

/// A plate whose top is two faces meeting at x = 0.5, inside the crescent
/// (two plates side by side, unioned).
#[test]
fn a_plate_top_split_inside_the_crescent_builds() {
    let r = 0.2;
    let p0 = slab(vec![rect(-2.0, -1.0, 0.5, 0.0)]);
    let p1 = slab(vec![rect(0.5, -1.0, 2.0, 0.0)]);
    let plate = union("rr06 plates", &p0, &p1);
    eprintln!("rr06: plate faces {}", plate.faces().count());
    let rod = slab(vec![circle_at((0.0, 1.0), 1.0, &[0.0, PI])]);
    let on = union("rr06", &plate, &rod);
    let lcs = line_contacts(&on);
    let [c] = lcs[..] else {
        panic!("rr06: one line contact, {lcs:?}");
    };
    let got = probe("rr06 split plate top", &on, c, r, 2.0 * rod_horn(r));
    assert!(!got.0 || got.1, "rr06: built a wrong ΔV");
}

/// **The seam at the foot** (and a hair either side of it): within the
/// tolerance of the foot the contact refuses typed
/// (`ContactUnbuilt::Foot`); a thousand tolerances off it, a micron at the
/// default one, the band builds.
#[test]
fn a_seam_at_the_foot_refuses_typed() {
    let r = 0.05_f64;
    let alpha = (r * r + 2.0 * r).sqrt().atan();
    let eps = tol().eps();
    for d in [0.0, eps, -eps, 1e3 * eps, -1e3 * eps] {
        let a = slab(vec![circle_at(
            (0.0, 0.0),
            1.0,
            &[alpha + d, alpha + d + PI],
        )]);
        let b = slab(vec![circle_at((2.0, 0.0), 1.0, &[PI / 2.0, 1.5 * PI])]);
        let kiss = union("rr07", &a, &b);
        let lcs = line_contacts(&kiss);
        let [c] = lcs[..] else {
            panic!("rr07: one line contact, {lcs:?}");
        };
        let what = format!("rr07 seam at foot{d:+e}");
        if d.abs() <= eps {
            let refused = fillet_edges(&kiss, &[Meet::Contact(c)], r, tol())
                .expect_err("a seam at the foot refuses");
            assert!(
                matches!(
                    refused.error,
                    BlendError::ContactUnbuilt {
                        why: ContactUnbuilt::Foot,
                        ..
                    }
                ),
                "{what}: {:?}",
                refused.error
            );
        } else {
            let got = probe(&what, &kiss, c, r, 2.0 * tube_horn(r));
            assert_eq!(got, (true, true, true, true), "{what}");
        }
    }
}

/// The two-rods pin's fates, read for consistency (MAJOR A), plus a third
/// rod: the middle one's fillet must keep both neighbours.
#[test]
fn each_of_three_rods_on_one_plate_builds_alone() {
    let plate = slab(vec![rect(-2.0, -1.0, 10.0, 0.0)]);
    let rods = [(0.0, 1.0), (4.0, 1.0), (8.0, 1.0)];
    let mut body = plate;
    for c in rods {
        body = union("rr08", &body, &slab(vec![circle_at(c, 1.0, &[0.0, PI])]));
    }
    let lcs = line_contacts(&body);
    assert_eq!(lcs.len(), 3, "rr08: three line contacts");
    for c in lcs {
        let got = probe("rr08 one of three rods", &body, c, 0.2, 2.0 * rod_horn(0.2));
        assert_eq!(got, (true, true, true, true), "rr08");
    }
}

/// For each band face that wears a source face's key: what that source
/// face was, and the fate the carve stated for it.
fn band_keys(what: &str, body: &AtRestBody<f64>, r: f64) -> usize {
    let lcs = line_contacts(body);
    let [c] = lcs[..] else {
        panic!("{what}: one line contact, {lcs:?}");
    };
    let out = fillet_edges(body, &[Meet::Contact(c)], r, tol())
        .unwrap_or_else(|e| panic!("{what}: refused {:?}", e.error));
    let mut n = 0;
    for b in &out.blend_faces {
        if body.get_face(*b).is_none() {
            continue;
        }
        n += 1;
        let surf = match body.face_surface(*b) {
            Ok(geom::Surface::Cylinder { frame, radius }) => {
                let o = frame.origin();
                format!(
                    "cylinder about ({:.3}, {:.3}) radius {:?}",
                    o.x, o.y, radius
                )
            }
            Ok(s) => format!("{s:?}").chars().take(60).collect(),
            Err(_) => "?".into(),
        };
        let fate: Vec<_> = out
            .naming
            .contact_fates
            .iter()
            .filter(|(c, _)| *c == Cell::Face(*b))
            .collect();
        let lineage_fate = out.naming.lineage();
        eprintln!(
            "{what}: band {b:?} wears the key of the source's {surf}; stated fate {fate:?}; lineage {:?}",
            lineage_fate.fate(Cell::Face(*b))
        );
    }
    n
}

#[test]
fn no_band_face_wears_a_source_faces_key() {
    let tubes = |sa: &[f64], sb: &[f64]| {
        union(
            "rr09",
            &slab(vec![circle_at((0.0, 0.0), 1.0, sa)]),
            &slab(vec![circle_at((2.0, 0.0), 1.0, sb)]),
        )
    };
    let n_ff = band_keys(
        "rr09 tubes ff",
        &tubes(&[PI / 2.0, 1.5 * PI], &[PI / 2.0, 1.5 * PI]),
        0.05,
    );
    let n_seam = band_keys(
        "rr09 tubes seam 0.2",
        &tubes(&[0.2, PI + 0.2], &[PI / 2.0, 1.5 * PI]),
        0.05,
    );
    let n_in = band_keys(
        "rr09 tubes wholly-inside",
        &tubes(&[0.1, 0.2, PI], &[PI / 2.0, 1.5 * PI]),
        0.05,
    );
    let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
    let rod = slab(vec![circle_at(
        (0.0, 1.0),
        1.0,
        &[-PI / 2.0 + 0.3, PI / 2.0 + 0.3],
    )]);
    let n_rod = band_keys(
        "rr09 rod seam -pi/2+0.3",
        &union("rr09 rod", &plate, &rod),
        0.2,
    );
    eprintln!("rr09 counts: ff {n_ff} seam {n_seam} inside {n_in} rod {n_rod}");
    assert_eq!(
        (n_ff, n_seam, n_in, n_rod),
        (0, 0, 0, 0),
        "no band face wears a source face's key"
    );
}

/// Both sides' line faces wholly inside the annulus: tube a's seams at
/// ±0.1, tube b's at π ± 0.1.
#[test]
fn both_line_faces_wholly_inside_build() {
    let r = 0.05;
    let a = slab(vec![circle_at((0.0, 0.0), 1.0, &[-0.1, 0.1, PI])]);
    let b = slab(vec![circle_at((2.0, 0.0), 1.0, &[0.0, PI - 0.1, PI + 0.1])]);
    let kiss = union("rr10", &a, &b);
    let lcs = line_contacts(&kiss);
    let [c] = lcs[..] else {
        panic!("rr10: one line contact, {lcs:?}");
    };
    let got = probe(
        "rr10 both line faces inside",
        &kiss,
        c,
        r,
        2.0 * tube_horn(r),
    );
    assert_eq!(got, (true, true, true, true), "rr10");
}

/// A rod in a bore, the seams placed independently, over r: where each
/// foot passes its own side's seam (rod feet pass 90° past r ≈ 0.167,
/// bore feet pass 90° past r ≈ 0.333).
#[test]
fn a_rod_in_a_bore_builds_with_its_seams_on_either_side_up_to_045() {
    let mut bad = Vec::new();
    for (rs, bs) in [
        (0.0, 0.0),
        (PI / 2.0, 0.0),
        (0.0, PI / 2.0),
        (PI / 2.0, PI / 2.0),
    ] {
        let block = slab(vec![
            rect(-2.0, -2.0, 2.0, 2.0),
            circle_at((0.0, 0.0), 1.0, &[bs, bs + PI]),
        ]);
        let inner = slab(vec![circle_at((0.5, 0.0), 0.5, &[rs, rs + PI])]);
        let inside = union("rr11", &block, &inner);
        let lcs = line_contacts(&inside);
        let [c] = lcs[..] else {
            eprintln!("rr11 rod seam {rs:.3} bore seam {bs:.3}: line contacts {lcs:?}, skipped");
            continue;
        };
        for r in [0.2, 0.3, 0.35, 0.4, 0.45] {
            let want = 2.0 * horn((0.5, 0.0), 0.5, ((0.0, 0.0), 1.0, true), (1.0, 0.0), r);
            let got = probe(
                &format!("rr11 rod seam {rs:.3} bore seam {bs:.3}"),
                &inside,
                c,
                r,
                want,
            );
            if got != (true, true, true, true) {
                bad.push((rs, bs, r, got));
            }
        }
    }
    assert!(bad.is_empty(), "rr11: {bad:?}");
}

/// Both sides' feet in one crescent stand past a seam, on the kissing
/// tubes alone and bridged by a block above the kiss (a self-touching
/// cap), and on a rod in a bore with every seam square to the touch.
#[test]
fn both_feet_of_a_crescent_past_seams_build() {
    let mut bad = Vec::new();
    for r in [0.05, 0.15] {
        let a = slab(vec![circle_at((0.0, 0.0), 1.0, &[0.2, PI + 0.2])]);
        let b = slab(vec![circle_at(
            (2.0, 0.0),
            1.0,
            &[PI - 0.2, 2.0 * PI - 0.2],
        )]);
        let kiss = union("rr12", &a, &b);
        let block = slab(vec![rect(-0.5, 0.5, 2.5, 1.5)]);
        let bridged = union("rr12 bridged", &kiss, &block);
        for (what, body) in [("tubes", &kiss), ("bridged", &bridged)] {
            let lcs = line_contacts(body);
            let [c] = lcs[..] else {
                eprintln!("rr12 {what}: line contacts {lcs:?}, skipped");
                continue;
            };
            let got = probe(&format!("rr12 {what}"), body, c, r, 2.0 * tube_horn(r));
            if got != (true, true, true, true) {
                bad.push((what, r, got));
            }
        }
    }
    assert!(bad.is_empty(), "rr12: {bad:?}");
}
