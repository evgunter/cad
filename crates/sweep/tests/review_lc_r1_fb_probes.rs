//! Review probes for the line-contact blend (PR 8994): geometries the
//! pins do not exercise, each checked against a numerically integrated
//! horn, or for a typed refusal.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use geom_core::{Point2, Point3, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use sweep::blend::{Meet, fillet_edges};
use sweep::test_support::{corners, extruded, finished};
use topo::{AtRestBody, BooleanResult, Cell, Contact, ContactKind, EdgeKey};

fn tol() -> Tol {
    Tol::witness()
}

fn slab_at(z0: f64, h: f64, loops: Vec<ProfileLoop<f64>>) -> AtRestBody<f64> {
    finished(
        "a slab",
        extruded(
            SketchPlane::xy_at(Point3::new(0.0, 0.0, z0)),
            loops,
            h,
            tol(),
        ),
        tol(),
    )
}

fn slab(loops: Vec<ProfileLoop<f64>>) -> AtRestBody<f64> {
    slab_at(0.0, 1.0, loops)
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> ProfileLoop<f64> {
    bulge_loop(corners(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)]))
}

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

/// Every record touching along a line of length > `min_len` in z.
fn line_contacts(body: &AtRestBody<f64>, min_len: f64) -> Vec<Contact> {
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
                    (p(v0).z - p(v1).z).abs() > min_len
                }
                Cell::Face(_) => true,
                Cell::Vertex(_) => false,
            })
        })
        .collect()
}

/// Every line contact whose cells include a face or a vertical edge — for
/// bodies whose contacts are face–face, where `line_contacts` also
/// returns the touches of faces with other things. Filtered by a point
/// the caller knows lies on the line (x, y).
fn contact_through(body: &AtRestBody<f64>, at: (f64, f64)) -> Option<Contact> {
    // Pick the contact whose cells' every vertex (for edges) lies on
    // (x, y), or whose faces both lie within 1e-6 of (x, y, 0.5).
    let near = |p: Point3<f64>| (p.x - at.0).abs() < 1e-6 && (p.y - at.1).abs() < 1e-6;
    let mut found: Vec<Contact> = line_contacts(body, 0.05)
        .into_iter()
        .filter(|c| {
            c.cells().iter().all(|cell| match *cell {
                Cell::Edge(e) => {
                    let (v0, v1) = body.edge_vertices(e).unwrap();
                    let p = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                    near(p(v0)) && near(p(v1))
                }
                Cell::Face(f) => {
                    // A face holds the line if its surface passes through it.
                    let s = body.face_surface(f).unwrap();
                    geom_brep::implicit_residual(s, Point3::new(at.0, at.1, 0.5)).abs() < 1e-6
                }
                Cell::Vertex(_) => false,
            })
        })
        .collect();
    found.dedup();
    match found[..] {
        [c] => Some(c),
        _ => {
            eprintln!("contact_through {at:?}: found {found:?}; all records:");
            for r in body.records().rows() {
                eprintln!("   {:?} {:?}", r.record, r.record.kind());
            }
            None
        }
    }
}

// ---------- the horn, integrated by the shoelace over its three arcs.

type P = (f64, f64);

fn sub(a: P, b: P) -> P {
    (a.0 - b.0, a.1 - b.1)
}
fn norm(a: P) -> f64 {
    (a.0 * a.0 + a.1 * a.1).sqrt()
}
fn ang(a: P) -> f64 {
    a.1.atan2(a.0)
}

/// Points on the circle (c, r) from a to b, the short way.
fn arc(c: P, r: f64, a: P, b: P, out: &mut Vec<P>) {
    let (t0, mut t1) = (ang(sub(a, c)), ang(sub(b, c)));
    while t1 - t0 > PI {
        t1 -= 2.0 * PI;
    }
    while t0 - t1 > PI {
        t1 += 2.0 * PI;
    }
    let n = 20000;
    for i in 0..n {
        let t = t0 + (t1 - t0) * (i as f64) / (n as f64);
        out.push((c.0 + r * t.cos(), c.1 + r * t.sin()));
    }
}

/// Intersection of circles (c0, r0), (c1, r1) on the +y side.
fn meet(c0: P, r0: f64, c1: P, r1: f64) -> P {
    let d = norm(sub(c1, c0));
    let a = (r0 * r0 - r1 * r1 + d * d) / (2.0 * d);
    let h = (r0 * r0 - a * a).sqrt();
    let u = ((c1.0 - c0.0) / d, (c1.1 - c0.1) / d);
    let m = (c0.0 + a * u.0, c0.1 + a * u.1);
    let p1 = (m.0 - h * u.1, m.1 + h * u.0);
    let p2 = (m.0 + h * u.1, m.1 - h * u.0);
    if p1.1 > p2.1 { p1 } else { p2 }
}

fn shoelace(pts: &[P]) -> f64 {
    let mut s = 0.0;
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        s += a.0 * b.1 - a.1 * b.0;
    }
    (s / 2.0).abs()
}

/// The horn on the +y side between circles A (c_a, r_a) and B (c_b, r_b)
/// touching at `t`; `inside_b` when A lies inside B (a rod in a bore).
fn horn_cc(c_a: P, r_a: f64, c_b: P, r_b: f64, inside_b: bool, t: P, r: f64) -> f64 {
    let ball = if inside_b {
        meet(c_a, r_a + r, c_b, r_b - r)
    } else {
        meet(c_a, r_a + r, c_b, r_b + r)
    };
    let along = |c: P, rr: f64, toward: P| {
        let d = sub(toward, c);
        let n = norm(d);
        (c.0 + rr * d.0 / n, c.1 + rr * d.1 / n)
    };
    let fa = along(c_a, r_a, ball);
    let fb = along(c_b, r_b, ball);
    let mut pts = Vec::new();
    arc(c_a, r_a, t, fa, &mut pts);
    arc(ball, r, fa, fb, &mut pts);
    arc(c_b, r_b, fb, t, &mut pts);
    shoelace(&pts)
}

fn try_fillet(what: &str, operand: &AtRestBody<f64>, meets: &[Meet], r: f64) -> Option<f64> {
    match fillet_edges(operand, meets, r, tol()) {
        Ok(out) => {
            eprintln!(
                "{what} r={r}: BUILT, {} blend faces, {} shells",
                out.blend_faces.len(),
                out.shells.len()
            );
            let body = finished(what, out.body, tol());
            let dv = volume(what, &body) - volume(what, operand);
            eprintln!(
                "{what} r={r}: solids {} -> {}, records {} -> {}, dV = {dv:.12}",
                operand.solids().count(),
                body.solids().count(),
                operand.records().len(),
                body.records().len()
            );
            Some(dv)
        }
        Err(e) => {
            eprintln!("{what} r={r}: REFUSED {:?}", e.error);
            None
        }
    }
}

fn check(what: &str, got: Option<f64>, want: f64) -> bool {
    match got {
        Some(dv) => {
            let ok = (dv - want).abs() < 1e-7 * want.abs().max(1.0);
            eprintln!(
                "{what}: dV {dv:.12} want {want:.12} -> {}",
                if ok { "OK" } else { "WRONG" }
            );
            ok
        }
        None => true,
    }
}

/// A rod of radius ½ in a unit bore, below the room: the rod-in-bore
/// derivation of the arc's turn, which no pin builds.
#[test]
fn probe_rod_in_bore_builds_the_right_horn() {
    let mut all_ok = true;
    for seam in [0.0, PI / 2.0] {
        let block = slab(vec![rect(-2.0, -2.0, 2.0, 2.0), circle((0.0, 0.0), 1.0, seam)]);
        let rod = slab(vec![circle((0.5, 0.0), 0.5, seam)]);
        let inside = union("rod in bore", &block, &rod);
        let Some(c) = contact_through(&inside, (1.0, 0.0)) else {
            panic!("no contact");
        };
        for r in [0.05, 0.2] {
            let want = 2.0 * horn_cc((0.5, 0.0), 0.5, (0.0, 0.0), 1.0, true, (1.0, 0.0), r);
            let got = try_fillet(&format!("bore seam {seam}"), &inside, &[Meet::Contact(c)], r);
            all_ok &= check(&format!("bore seam {seam} r {r}"), got, want);
        }
    }
    assert!(all_ok);
}

/// Unequal tubes kissing: radii 1 and ½.
#[test]
fn probe_unequal_tubes() {
    let mut all_ok = true;
    for seam in [0.0, PI / 2.0] {
        let a = slab(vec![circle((0.0, 0.0), 1.0, seam)]);
        let b = slab(vec![circle((1.5, 0.0), 0.5, seam)]);
        let kiss = union("unequal", &a, &b);
        let Some(c) = contact_through(&kiss, (1.0, 0.0)) else {
            panic!("no contact");
        };
        for r in [0.1, 0.4] {
            let want = 2.0 * horn_cc((0.0, 0.0), 1.0, (1.5, 0.0), 0.5, false, (1.0, 0.0), r);
            let got = try_fillet(&format!("unequal seam {seam}"), &kiss, &[Meet::Contact(c)], r);
            all_ok &= check(&format!("unequal seam {seam} r {r}"), got, want);
        }
    }
    // Mixed seams: on the line on A, off on B.
    let a = slab(vec![circle((0.0, 0.0), 1.0, 0.0)]);
    let b = slab(vec![circle((1.5, 0.0), 0.5, PI / 2.0)]);
    let kiss = union("mixed", &a, &b);
    if let Some(c) = contact_through(&kiss, (1.0, 0.0)) {
        let r = 0.1;
        let want = 2.0 * horn_cc((0.0, 0.0), 1.0, (1.5, 0.0), 0.5, false, (1.0, 0.0), r);
        let got = try_fillet("mixed seams", &kiss, &[Meet::Contact(c)], r);
        all_ok &= check("mixed seams", got, want);
    }
    assert!(all_ok);
}

/// Tubes of unequal length, and tubes offset in z: the contact's ends do
/// not both lie in shared caps.
#[test]
fn probe_unequal_lengths_refuse_typed() {
    let a = slab(vec![circle((0.0, 0.0), 1.0, PI / 2.0)]);
    let b = slab_at(0.0, 0.6, vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
    let kiss = union("short", &a, &b);
    for c in line_contacts(&kiss, 0.05) {
        let _ = try_fillet(&format!("short {c:?}"), &kiss, &[Meet::Contact(c)], 0.1);
    }
    let b = slab_at(0.3, 1.0, vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
    let kiss = union("offset", &a, &b);
    for c in line_contacts(&kiss, 0.05) {
        let _ = try_fillet(&format!("offset {c:?}"), &kiss, &[Meet::Contact(c)], 0.1);
    }
}

/// A contact and an edge in one request: the kiss and tube A's whole top
/// rim.
#[test]
fn probe_contact_with_an_edge() {
    for seam in [0.0, PI / 2.0] {
        let a = slab(vec![circle((0.0, 0.0), 1.0, seam)]);
        let b = slab(vec![circle((2.0, 0.0), 1.0, seam)]);
        let kiss = union("kiss", &a, &b);
        let Some(c) = contact_through(&kiss, (1.0, 0.0)) else {
            panic!("no contact");
        };
        let p = |v| *kiss.get_point(kiss.get_vertex(v).unwrap().point).unwrap();
        // tube B's far top rim (x > 1.5 side and top), and its whole top rim.
        let rim_b: Vec<EdgeKey> = kiss
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let (v0, v1) = kiss.edge_vertices(e).unwrap();
                let (a, b) = (p(v0), p(v1));
                (a.z - 1.0).abs() < 1e-9 && (b.z - 1.0).abs() < 1e-9 && a.x > 0.99 && b.x > 0.99
            })
            .collect();
        let rim_a: Vec<EdgeKey> = kiss
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let (v0, v1) = kiss.edge_vertices(e).unwrap();
                let (a, b) = (p(v0), p(v1));
                a.z.abs() < 1e-9 && b.z.abs() < 1e-9 && a.x < 1.01 && b.x < 1.01
            })
            .collect();
        eprintln!("seam {seam}: rim_b {rim_b:?} rim_a(bottom) {rim_a:?}");
        let r = 0.05;
        // control: the rims alone (concave? convex rim of a tube).
        let _ = try_fillet(
            &format!("seam {seam} rim B alone"),
            &kiss,
            &Meet::edges(rim_b.clone()),
            r,
        );
        let mut meets = Meet::edges(rim_b.clone());
        meets.push(Meet::Contact(c));
        let got = try_fillet(&format!("seam {seam} rim B + contact"), &kiss, &meets, r);
        eprintln!("seam {seam} rim+contact: {got:?}");
        let mut meets = Meet::edges(rim_a.clone());
        meets.push(Meet::Contact(c));
        let got = try_fillet(&format!("seam {seam} bottom rim A + contact"), &kiss, &meets, r);
        eprintln!("seam {seam} bottom rim + contact: {got:?}");
    }
}

/// Three tubes in a row: both contacts in one request.
#[test]
fn probe_two_contacts_in_one_request() {
    let a = slab(vec![circle((0.0, 0.0), 1.0, PI / 2.0)]);
    let b = slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
    let c = slab(vec![circle((4.0, 0.0), 1.0, PI / 2.0)]);
    let row = union("row", &union("ab", &a, &b), &c);
    let k1 = contact_through(&row, (1.0, 0.0)).unwrap();
    let k3 = contact_through(&row, (3.0, 0.0)).unwrap();
    let r = 0.1;
    let one = 2.0 * horn_cc((0.0, 0.0), 1.0, (2.0, 0.0), 1.0, false, (1.0, 0.0), r);
    let g1 = try_fillet("row first", &row, &[Meet::Contact(k1)], r);
    let g3 = try_fillet("row second", &row, &[Meet::Contact(k3)], r);
    let both = try_fillet("row both", &row, &[Meet::Contact(k1), Meet::Contact(k3)], r);
    let mut ok = check("row first", g1, one);
    ok &= check("row second", g3, one);
    ok &= check("row both", both, 2.0 * one);
    assert!(ok);
}

/// A rod on a plate too narrow for the band's feet.
#[test]
fn probe_rod_on_a_narrow_plate() {
    for (x0, x1) in [(-0.3, 0.3), (-2.0, 0.5), (-2.0, 2.0)] {
        let plate = slab(vec![rect(x0, -1.0, x1, 0.0)]);
        let rod = slab(vec![circle((0.0, 1.0), 1.0, 0.0)]);
        let on = union("narrow", &plate, &rod);
        let Some(c) = contact_through(&on, (0.0, 0.0)) else {
            continue;
        };
        for r in [0.2, 1.2] {
            let got = try_fillet(&format!("plate [{x0},{x1}]"), &on, &[Meet::Contact(c)], r);
            if let Some(dv) = got {
                let x = 2.0 * r.sqrt();
                let theta = ((1.0 - r) / (1.0 + r)).acos();
                let want = 2.0 * (x * (1.0 + r) / 2.0 - theta / 2.0 - r * r * (PI - theta) / 2.0);
                check(&format!("plate [{x0},{x1}] r {r}"), Some(dv), want);
            }
        }
    }
}

/// Kissing tubes at a large ball.
#[test]
fn probe_large_ball() {
    let a = slab(vec![circle((0.0, 0.0), 1.0, PI / 2.0)]);
    let b = slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
    let kiss = union("kiss", &a, &b);
    let c = contact_through(&kiss, (1.0, 0.0)).unwrap();
    let mut ok = true;
    for r in [1.0, 3.0] {
        let want = 2.0 * horn_cc((0.0, 0.0), 1.0, (2.0, 0.0), 1.0, false, (1.0, 0.0), r);
        ok &= check(
            &format!("large r {r}"),
            try_fillet("large", &kiss, &[Meet::Contact(c)], r),
            want,
        );
    }
    assert!(ok);
}

fn slab_s(s: f64, loops: Vec<ProfileLoop<f64>>) -> AtRestBody<f64> {
    slab_at(0.0, s, loops)
}

/// The bridged tubes at scale `s`: the cap-ring decision's margin is an
/// area put through the length door, so at a small scale it reads in band
/// while every length reading is clear.
#[test]
fn probe_bridged_tubes_at_scale() {
    for s in [1.0, 1e-2, 1e-3, 1e-4] {
        let circ = |c: (f64, f64), r: f64| circle((c.0 * s, c.1 * s), r * s, PI / 2.0);
        let a = slab_s(s, vec![circ((0.0, 0.0), 1.0)]);
        let b = slab_s(s, vec![circ((2.0, 0.0), 1.0)]);
        let block = slab_s(s, vec![rect(-0.5 * s, 0.5 * s, 2.5 * s, 1.5 * s)]);
        let kiss = union("kiss", &a, &b);
        let bridged = union("bridged", &kiss, &block);
        let Some(c) = contact_through(&bridged, (s, 0.0)) else {
            eprintln!("scale {s}: no contact");
            continue;
        };
        let Some(ck) = contact_through(&kiss, (s, 0.0)) else {
            continue;
        };
        let r = 0.05 * s;
        let _ = try_fillet(&format!("plain kiss scale {s}"), &kiss, &[Meet::Contact(ck)], r);
        let got = try_fillet(&format!("bridged scale {s}"), &bridged, &[Meet::Contact(c)], r);
        let want = 2.0 * s * s * horn_cc((0.0, 0.0), 1.0, (2.0, 0.0), 1.0, false, (1.0, 0.0), 0.05);
        check(&format!("bridged scale {s}"), got, want);
    }
}

/// **The result depends on where the chart is split.** A rod on a plate
/// with its seam off the line but between the touch and the band's foot,
/// and a rod in a bore whose feet pass the rod's seam: the face–face
/// form's support is only the face holding the touch, so a trimline past
/// that face's smooth seam refuses, where the seam-on-line form builds.
#[test]
fn red_the_face_face_form_refuses_where_the_seam_falls_inside_the_crescent() {
    let r: f64 = 0.2;
    let x = 2.0 * r.sqrt();
    let theta = ((1.0 - r) / (1.0 + r)).acos();
    let rod_want = 2.0 * (x * (1.0 + r) / 2.0 - theta / 2.0 - r * r * (PI - theta) / 2.0);
    let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
    let mut outcomes = Vec::new();
    for seam in [-PI / 2.0, 0.0, -PI / 2.0 + 0.3] {
        let rod = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
        let on = union("rod on plate", &plate, &rod);
        let c = contact_through(&on, (0.0, 0.0)).expect("the rod's line contact");
        let got = try_fillet(&format!("rod seam {seam}"), &on, &[Meet::Contact(c)], r);
        outcomes.push((format!("rod on plate, seam {seam:.3}"), got, rod_want));
    }
    for seam in [0.0, PI / 2.0] {
        let block = slab(vec![rect(-2.0, -2.0, 2.0, 2.0), circle((0.0, 0.0), 1.0, seam)]);
        let rod = slab(vec![circle((0.5, 0.0), 0.5, seam)]);
        let inside = union("rod in bore", &block, &rod);
        let c = contact_through(&inside, (1.0, 0.0)).expect("the bore's line contact");
        let want = 2.0 * horn_cc((0.5, 0.0), 0.5, (0.0, 0.0), 1.0, true, (1.0, 0.0), r);
        let got = try_fillet(&format!("bore seam {seam}"), &inside, &[Meet::Contact(c)], r);
        outcomes.push((format!("rod in bore, seam {seam:.3}"), got, want));
    }
    let bad: Vec<_> = outcomes
        .iter()
        .filter(|(_, got, want)| !got.is_some_and(|g| (g - want).abs() < 1e-7))
        .collect();
    assert!(bad.is_empty(), "each form builds the same horn: {bad:?}");
}
