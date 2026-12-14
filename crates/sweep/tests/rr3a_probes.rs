//! Re-review 3 probes of PR 8994 (printing rows; findings are read off the RR3 lines).
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::too_many_lines, clippy::type_complexity)]
use std::f64::consts::PI;

use geom::Surface;
use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use sweep::blend::{BlendError, Meet, fillet_edges};
use sweep::test_support::{corners, extruded, finished};
use topo::{AtRestBody, BooleanResult, Cell, Contact, ContactKind, Fate};

fn tol() -> Tol {
    Tol::witness()
}

fn slab_h(loops: Vec<ProfileLoop<f64>>, h: f64) -> AtRestBody<f64> {
    finished(
        "a slab",
        extruded(SketchPlane::xy(), loops, h, tol()),
        tol(),
    )
}

fn slab(loops: Vec<ProfileLoop<f64>>) -> AtRestBody<f64> {
    slab_h(loops, 1.0)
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

fn try_subtract(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Option<AtRestBody<f64>> {
    match topo::subtract(a, b, tol()) {
        Ok(BooleanResult::Body(r)) => Some(r.body),
        other => {
            eprintln!("RR subtract refused: {other:?}");
            None
        }
    }
}

fn volume(what: &str, body: &AtRestBody<f64>) -> f64 {
    topo::test_support::pinned_volume(what, body, tol()).volume
}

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
                    (p(v0).z - p(v1).z).abs() > 0.5 * (p(v0).z.abs().max(p(v1).z.abs()))
                }
                Cell::Face(_) => true,
                Cell::Vertex(_) => false,
            })
        })
        .collect()
}

/// The line contact one of whose cells is on a cylinder about `one` and
/// the other on a cylinder about `other` (or, `None`, on a plane).
fn contact_between(body: &AtRestBody<f64>, one: (f64, f64), other: Option<(f64, f64)>) -> Contact {
    let kind = |f: topo::FaceKey| match body.face_surface(f) {
        Ok(Surface::Cylinder { frame, .. }) => {
            let o = frame.origin();
            Some((o.x, o.y))
        }
        _ => None,
    };
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1) < 1e-9;
    let of_cell = |cell: Cell| match cell {
        Cell::Face(f) => kind(f),
        Cell::Edge(e) => {
            let (a, _) = topo::readback::edge_sides(&**body, e).unwrap().faces();
            kind(a)
        }
        Cell::Vertex(_) => None,
    };
    let found: Vec<Contact> = line_contacts(body)
        .into_iter()
        .filter(|c| {
            let [x, y] = c.cells().map(of_cell);
            let is = |k: Option<(f64, f64)>, want: Option<(f64, f64)>| match (k, want) {
                (Some(a), Some(b)) => near(a, b),
                (None, None) => true,
                _ => false,
            };
            (is(x, Some(one)) && is(y, other)) || (is(y, Some(one)) && is(x, other))
        })
        .collect();
    let [c] = found[..] else {
        panic!("one line contact between {one:?} and {other:?}, found {found:?}");
    };
    c
}

fn tube_horn(r: f64) -> f64 {
    let h = (r * r + 2.0 * r).sqrt();
    let alpha = h.atan();
    h - alpha - r * r * (PI - 2.0 * alpha) / 2.0
}

fn rod_horn(r: f64) -> f64 {
    let x = 2.0 * r.sqrt();
    let theta = ((1.0 - r) / (1.0 + r)).acos();
    x * (1.0 + r) / 2.0 - theta / 2.0 - r * r * (PI - theta) / 2.0
}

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

fn bore_horn(r: f64) -> f64 {
    // Rod (0.5, 0) radius 0.5 inside the unit bore about the origin.
    let (c1, r1, c2, r2, t) = ((0.5, 0.0), 0.5, (0.0, 0.0), 1.0, (1.0, 0.0));
    let (d1, d2): (f64, f64) = (r1 + r, r2 - r);
    let (dx, dy): (f64, f64) = (c2.0 - c1.0, c2.1 - c1.1);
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

/// What a fillet did.
enum Outcome {
    Built(Box<AtRestBody<f64>>, f64),
    Refused(String),
}

/// The variant name of a refusal.
fn variant(e: &BlendError) -> String {
    let s = format!("{e:?}");
    let head: String = s
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    let why = if let BlendError::ContactUnbuilt { why, .. } = e {
        format!("::{why:?}")
    } else {
        String::new()
    };
    format!("{head}{why}")
}

fn is_defect(v: &str) -> bool {
    [
        "BodyNotIntact",
        "SurgeryInvariant",
        "Op",
        "Carry",
        "NotFinished",
    ]
    .iter()
    .any(|d| v.starts_with(d))
}

/// Fillet, and check the lineage the carve states against the result:
/// no band face carries a source face's key, a `Removed` cell is gone, a
/// division's pieces are alive. Returns the lineage complaints too.
fn fillet(what: &str, operand: &AtRestBody<f64>, meets: &[Meet], r: f64) -> (Outcome, Vec<String>) {
    let mut bad = Vec::new();
    match fillet_edges(operand, meets, r, tol()) {
        Err(e) => {
            let v = variant(&e.error);
            eprintln!("RR {what} r={r}: REFUSED {v}: {:?}", e.error);
            (Outcome::Refused(v), bad)
        }
        Ok(out) => {
            let src_faces: Vec<_> = operand.faces().map(|(k, _)| k).collect();
            for (band, _) in &out.naming.contact_bands {
                if src_faces.contains(band) {
                    bad.push(format!("band face {band:?} carries a SOURCE face's key"));
                }
            }
            let body = finished(what, out.body, tol());
            let alive = |c: &Cell| match *c {
                Cell::Face(f) => body.get_face(f).is_some(),
                Cell::Edge(e) => body.get_edge(e).is_some(),
                Cell::Vertex(v) => body.get_vertex(v).is_some(),
            };
            for (cell, fate) in &out.naming.contact_fates {
                match fate {
                    Fate::Removed => {
                        if alive(cell) {
                            bad.push(format!("{cell:?} is Removed and alive in the result"));
                        }
                    }
                    Fate::Divided(d) => {
                        for p in &d.pieces {
                            if matches!(p, Cell::Face(_)) && !alive(p) {
                                bad.push(format!("{cell:?}'s piece {p:?} is not in the result"));
                            }
                            if let Cell::Face(f) = p
                                && out.naming.contact_bands.iter().any(|(b, _)| b == f)
                            {
                                bad.push(format!("{cell:?}'s piece {p:?} is a band"));
                            }
                        }
                        if d.pieces.is_empty() {
                            bad.push(format!("{cell:?} is Divided into no piece"));
                        }
                    }
                    _ => {}
                }
            }
            let dv = volume(what, &body) - volume(what, operand);
            eprintln!(
                "RR {what} r={r}: BUILT dV={dv:.12} solids {}->{} records {}->{} lineage-bad {:?}",
                operand.solids().count(),
                body.solids().count(),
                operand.records().len(),
                body.records().len(),
                bad
            );
            (Outcome::Built(Box::new(body), dv), bad)
        }
    }
}

fn close(got: f64, want: f64) -> bool {
    (got - want).abs() < 1e-9 * want.abs().max(1.0)
}

/// One cell of the seam matrix: must build to the closed form, one
/// solid, exactly three records consumed, lineage sane.
fn check(
    fails: &mut Vec<String>,
    what: &str,
    body: &AtRestBody<f64>,
    c: Contact,
    r: f64,
    want: f64,
) {
    let (o, bad) = fillet(what, body, &[Meet::Contact(c)], r);
    match o {
        Outcome::Built(b, dv) => {
            if !close(dv, want) {
                fails.push(format!("{what} r={r}: dV {dv} want {want}"));
            }
            if b.solids().count() != 1 {
                fails.push(format!("{what} r={r}: {} solids", b.solids().count()));
            }
            if b.records().len() + 3 != body.records().len() {
                fails.push(format!(
                    "{what} r={r}: records {} -> {}",
                    body.records().len(),
                    b.records().len()
                ));
            }
        }
        Outcome::Refused(v) => fails.push(format!("{what} r={r}: refused {v}")),
    }
    for b in bad {
        fails.push(format!("{what} r={r}: lineage: {b}"));
    }
}

fn report(tag: &str, fails: &[String]) {
    eprintln!("{tag} FAILS ({}):", fails.len());
    for f in fails {
        eprintln!("{tag}   {f}");
    }
}

/// a matrix of seam placements on kissing tubes. Every cell
/// must build to the closed form.
/// Where a cell is, for a report: an edge's two ends, a face's surface.
fn where_is(body: &AtRestBody<f64>, cell: Cell) -> String {
    match cell {
        Cell::Edge(e) => {
            let (v0, v1) = body.edge_vertices(e).unwrap();
            let p = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let (a, b) = (p(v0), p(v1));
            format!(
                "E[({:.3},{:.3},{:.1})-({:.3},{:.3},{:.1})]",
                a.x, a.y, a.z, b.x, b.y, b.z
            )
        }
        Cell::Vertex(v) => {
            let a = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            format!("V({:.3},{:.3},{:.1})", a.x, a.y, a.z)
        }
        Cell::Face(f) => match body.face_surface(f) {
            Ok(Surface::Cylinder { frame, radius }) => {
                let o = frame.origin();
                format!("Fcyl(({:.2},{:.2}) r{:.2})", o.x, o.y, radius.get())
            }
            Ok(Surface::Plane { frame }) => {
                let (o, n) = (frame.origin(), frame.axis());
                format!(
                    "Fplane(o({:.2},{:.2},{:.2}) n({:.0},{:.0},{:.0}))",
                    o.x, o.y, o.z, n.x, n.y, n.z
                )
            }
            _ => "F?".to_string(),
        },
    }
}

fn records_of(body: &AtRestBody<f64>) -> Vec<String> {
    let mut out: Vec<String> = body
        .records()
        .rows()
        .iter()
        .map(|r| {
            let [a, b] = r.record.cells();
            format!("{} ~ {}", where_is(body, a), where_is(body, b))
        })
        .collect();
    out.sort();
    out
}

/// **Every vertex–vertex record of `body` ends a line contact it holds**:
/// both its vertices bound a cell of one line record. A fillet that
/// consumed a line's record and left its end records orphans them.
fn no_orphaned_ends(body: &AtRestBody<f64>) -> bool {
    let on = |v: topo::VertexKey, cell: Cell| match cell {
        Cell::Edge(e) => body.edge_vertices(e).is_some_and(|(a, b)| a == v || b == v),
        Cell::Face(f) => body.faces_of_vertex(v).is_some_and(|fs| fs.contains(&f)),
        Cell::Vertex(w) => w == v,
    };
    let lines = line_contacts(body);
    body.records()
        .rows()
        .iter()
        .all(|r| match r.record.cells() {
            [Cell::Vertex(a), Cell::Vertex(b)] => lines.iter().any(|l| {
                l.cells().iter().any(|&c| on(a, c)) && l.cells().iter().any(|&c| on(b, c))
            }),
            _ => true,
        })
}

/// **Two kissing rods on a plate keep each other's records**, their
/// seams on the kiss (`seam = 0`) or under the rods (`seam = −π/2`). Each
/// of the three contacts is filleted on the body as the union left it:
/// a build consumes exactly its own three records and one line contact,
/// and orphans no end record. With the seams on the kiss, a rod–plate
/// fillet merges the rod's faces across the kiss's edge; the kiss's
/// record carried onto the merged face is one the census cannot read
/// (a cylinder's edge along another cylinder's face), and the request

fn try_union(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Option<AtRestBody<f64>> {
    match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(r)) => Some(r.body),
        other => {
            eprintln!("RR3 union refused: {other:?}");
            None
        }
    }
}

fn poly(pts: &[(f64, f64)]) -> ProfileLoop<f64> {
    bulge_loop(corners(pts))
}

fn describe(body: &AtRestBody<f64>, c: Contact) -> String {
    let [a, b] = c.cells();
    format!("{} ~ {}", where_is(body, a), where_is(body, b))
}

/// Fillet every line contact of `body` one after another, the `order`-th
/// choice at each step, printing each step. Returns the final summary.
fn chain(tag: &str, body: &AtRestBody<f64>, order: &[usize], r: f64, want: &dyn Fn(&str) -> Option<f64>) -> String {
    let mut cur = body.clone();
    let mut log = String::new();
    for (step, &pick) in order.iter().enumerate() {
        let lcs = line_contacts(&cur);
        if lcs.is_empty() {
            break;
        }
        let c = lcs[pick % lcs.len()];
        let d = describe(&cur, c);
        let what = format!("{tag} step{step} [{d}]");
        let (o, bad) = fillet(&what, &cur, &[Meet::Contact(c)], r);
        match o {
            Outcome::Built(b, dv) => {
                let w = want(&d);
                let ok_dv = w.is_none_or(|w| close(dv, w));
                let rec_ok = b.records().len() + 3 == cur.records().len();
                let lc_ok = line_contacts(&b).len() + 1 == lcs.len();
                let orphan = !no_orphaned_ends(&b);
                eprintln!(
                    "RR3 {what}: BUILT dV={dv:.10} want={w:?} dv_ok={ok_dv} rec {}->{} rec_ok={rec_ok} lc {}->{} lc_ok={lc_ok} orphan={orphan} solids={} bad={bad:?}",
                    cur.records().len(), b.records().len(), lcs.len(), line_contacts(&b).len(), b.solids().count()
                );
                if !(ok_dv && rec_ok && lc_ok && !orphan && bad.is_empty()) {
                    eprintln!("RR3-FINDING {what}: built wrong");
                    for rline in records_of(&cur) { eprintln!("RR3    before: {rline}"); }
                    for rline in records_of(&b) { eprintln!("RR3    after:  {rline}"); }
                }
                log.push_str(&format!("B({:.9}) ", dv));
                cur = *b;
            }
            Outcome::Refused(v) => {
                eprintln!("RR3 {what}: REFUSED {v}{}", if is_defect(&v) { "  RR3-FINDING defect-class" } else { "" });
                log.push_str(&format!("R({v}) "));
                break;
            }
        }
    }
    format!(
        "{log}| final vol={:.9} faces={} records={} lcs={}",
        volume("final", &cur),
        cur.faces().count(),
        cur.records().len(),
        line_contacts(&cur).len()
    )
}

fn guard(tag: &str, f: impl FnOnce() + std::panic::UnwindSafe) {
    if let Err(e) = std::panic::catch_unwind(f) {
        let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_string())).unwrap_or_default();
        eprintln!("RR3-PANIC {tag}: {msg}");
    }
}

/// P1: a rod in an L corner, each contact first, then the other; seams anywhere.
#[test]
fn p1_rod_in_corner_both_orders() {
    for seam in [0.0, 0.5, -PI / 2.0, -PI / 2.0 + 0.4, 0.3] {
        guard(&format!("p1 seam={seam}"), || {
            let corner = slab(vec![poly(&[(-3.0, -1.0), (2.0, -1.0), (2.0, 3.0), (1.0, 3.0), (1.0, 0.0), (-3.0, 0.0)])]);
            let rod = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
            let body = union("corner", &corner, &rod);
            eprintln!("RR3 p1 seam={seam:.3}: {} lcs {} records", line_contacts(&body).len(), body.records().len());
            for rline in records_of(&body) { eprintln!("RR3    p1 before: {rline}"); }
            for r in [0.1, 0.3] {
                let want = move |_: &str| Some(2.0 * rod_horn(r));
                for order in [[0usize, 0], [1, 0]] {
                    let s = chain(&format!("p1 seam={seam:.3} r={r} order={order:?}"), &body, &order, r, &want);
                    eprintln!("RR3 p1-SUMMARY seam={seam:.3} r={r} order={order:?}: {s}");
                }
            }
        });
    }
}

/// P2: a rod in a U channel: floor and both walls. All orders.
#[test]
fn p2_rod_in_channel_all_orders() {
    for seam in [0.0, -PI / 2.0, 0.5] {
        guard(&format!("p2 seam={seam}"), || {
            let ch = slab(vec![poly(&[(-2.0, -1.0), (2.0, -1.0), (2.0, 3.0), (1.0, 3.0), (1.0, 0.0), (-1.0, 0.0), (-1.0, 3.0), (-2.0, 3.0)])]);
            let rod = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
            let body = union("channel", &ch, &rod);
            eprintln!("RR3 p2 seam={seam:.3}: {} lcs {} records", line_contacts(&body).len(), body.records().len());
            for rline in records_of(&body) { eprintln!("RR3    p2 before: {rline}"); }
            let r = 0.1;
            let want = move |_: &str| Some(2.0 * rod_horn(r));
            for order in [[0usize, 0, 0], [0, 1, 0], [1, 0, 0], [1, 1, 0], [2, 0, 0], [2, 1, 0]] {
                let s = chain(&format!("p2 seam={seam:.3} order={order:?}"), &body, &order, r, &want);
                eprintln!("RR3 p2-SUMMARY seam={seam:.3} order={order:?}: {s}");
            }
        });
    }
}

/// P3: three rods kissing in a row; each kiss first.
#[test]
fn p3_three_rods_in_a_row() {
    for seam in [0.0, PI / 2.0, 0.3] {
        guard(&format!("p3 seam={seam}"), || {
            let a = slab(vec![circle((0.0, 0.0), 1.0, seam)]);
            let b = slab(vec![circle((2.0, 0.0), 1.0, seam)]);
            let c = slab(vec![circle((4.0, 0.0), 1.0, seam)]);
            let body = union("abc", &union("ab", &a, &b), &c);
            eprintln!("RR3 p3 seam={seam:.3}: {} lcs {} records", line_contacts(&body).len(), body.records().len());
            for rline in records_of(&body) { eprintln!("RR3    p3 before: {rline}"); }
            let r = 0.05;
            let want = move |_: &str| Some(2.0 * tube_horn(r));
            for order in [[0usize, 0], [1, 0]] {
                let s = chain(&format!("p3 seam={seam:.3} order={order:?}"), &body, &order, r, &want);
                eprintln!("RR3 p3-SUMMARY seam={seam:.3} order={order:?}: {s}");
            }
        });
    }
}

/// P4: two kissing rods on a plate, every order, seams on the kiss / under / off.
#[test]
fn p4_kissing_rods_on_plate_all_orders() {
    for seam in [0.0, -PI / 2.0, 1.0] {
        guard(&format!("p4 seam={seam}"), || {
            let plate = slab(vec![rect(-3.0, -1.0, 5.0, 0.0)]);
            let r0 = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
            let r1 = slab(vec![circle((2.0, 1.0), 1.0, seam)]);
            let body = union("three", &union("two", &plate, &r0), &r1);
            let r = 0.1;
            let want = move |d: &str| Some(2.0 * if d.contains("Fplane") { rod_horn(r) } else { tube_horn(r) });
            for order in [[0usize, 0, 0], [0, 1, 0], [1, 0, 0], [1, 1, 0], [2, 0, 0], [2, 1, 0]] {
                let s = chain(&format!("p4 seam={seam:.3} order={order:?}"), &body, &order, r, &want);
                eprintln!("RR3 p4-SUMMARY seam={seam:.3} order={order:?}: {s}");
            }
        });
    }
}

/// P5: a seam a hair off the touch line itself.
#[test]
fn p5_a_seam_a_hair_off_the_touch() {
    let r = 0.05;
    for d in [1e-12, 1e-10, 1e-9, 3e-9, 1e-8, 1e-7, 1e-6, 1e-4, -1e-9, -1e-8, -1e-7] {
        for (name, sb) in [("b-off", PI / 2.0), ("b-on", PI), ("b-hair", PI + d), ("b-antihair", PI - d)] {
            guard(&format!("p5 d={d:e} {name}"), || {
                let a = slab(vec![circle((0.0, 0.0), 1.0, d)]);
                let b = slab(vec![circle((2.0, 0.0), 1.0, sb)]);
                let Some(kiss) = try_union(&a, &b) else { return };
                let lcs = line_contacts(&kiss);
                let [c] = lcs[..] else {
                    eprintln!("RR3 p5 tubes d={d:e} {name}: {} line contacts (skip), records {}", lcs.len(), kiss.records().len());
                    return;
                };
                let what = format!("p5 tubes d={d:e} {name} [{}]", describe(&kiss, c));
                let (o, bad) = fillet(&what, &kiss, &[Meet::Contact(c)], r);
                match o {
                    Outcome::Built(b, dv) => eprintln!("RR3 {what}: BUILT ok={} rec {}->{} bad={bad:?}", close(dv, 2.0 * tube_horn(r)), kiss.records().len(), b.records().len()),
                    Outcome::Refused(v) => eprintln!("RR3 {what}: REFUSED {v}{}", if is_defect(&v) { "  RR3-FINDING defect-class" } else { "" }),
                }
            });
        }
        guard(&format!("p5 rod d={d:e}"), || {
            let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
            let rod = slab(vec![circle((0.0, 1.0), 1.0, -PI / 2.0 + d)]);
            let Some(on) = try_union(&plate, &rod) else { return };
            let lcs = line_contacts(&on);
            let [c] = lcs[..] else {
                eprintln!("RR3 p5 rod d={d:e}: {} line contacts (skip), records {}", lcs.len(), on.records().len());
                return;
            };
            let what = format!("p5 rod d={d:e} [{}]", describe(&on, c));
            let (o, bad) = fillet(&what, &on, &[Meet::Contact(c)], 0.2);
            match o {
                Outcome::Built(b, dv) => eprintln!("RR3 {what}: BUILT ok={} rec {}->{} bad={bad:?}", close(dv, 2.0 * rod_horn(0.2)), on.records().len(), b.records().len()),
                Outcome::Refused(v) => eprintln!("RR3 {what}: REFUSED {v}{}", if is_defect(&v) { "  RR3-FINDING defect-class" } else { "" }),
            }
        });
    }
}

/// P6: MINOR 2, between 1e-9 and 1e-7 of a foot, on each piece.
#[test]
fn p6_a_seam_between_1e9_and_1e7_of_a_foot() {
    let r = 0.05_f64;
    let foot = (r * r + 2.0 * r).sqrt().atan();
    let ds = [0.0, 1e-10, 1e-9, 2e-9, 5e-9, 1e-8, 2e-8, 5e-8, 1e-7, -1e-10, -2e-9, -5e-9, -1e-8, -2e-8, -5e-8, -1e-7];
    for d in ds {
        for (name, sa, sb) in [
            ("a+foot", foot + d, PI / 2.0),
            ("a-foot", -foot + d, PI / 2.0),
            ("b-foot", PI / 2.0, PI - foot + d),
            ("both", foot + d, PI - foot + d),
        ] {
            guard(&format!("p6 d={d:e} {name}"), || {
                let a = slab(vec![circle((0.0, 0.0), 1.0, sa)]);
                let b = slab(vec![circle((2.0, 0.0), 1.0, sb)]);
                let Some(kiss) = try_union(&a, &b) else { return };
                let [c] = line_contacts(&kiss)[..] else {
                    eprintln!("RR3 p6 d={d:e} {name}: no single line contact");
                    return;
                };
                let what = format!("p6 d={d:e} {name}");
                let (o, bad) = fillet(&what, &kiss, &[Meet::Contact(c)], r);
                match o {
                    Outcome::Built(b, dv) => eprintln!("RR3 {what}: BUILT ok={} rec {}->{} faces={} bad={bad:?}", close(dv, 2.0 * tube_horn(r)), kiss.records().len(), b.records().len(), b.faces().count()),
                    Outcome::Refused(v) => eprintln!("RR3 {what}: REFUSED {v}{}", if is_defect(&v) { "  RR3-FINDING defect-class" } else { "" }),
                }
            });
        }
        // the rod on a plate: foot angle off the line is acos((1-r)/(1+r)).
        guard(&format!("p6 rod d={d:e}"), || {
            let rr = 0.2_f64;
            let th = ((1.0 - rr) / (1.0 + rr)).acos();
            let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
            let rod = slab(vec![circle((0.0, 1.0), 1.0, -PI / 2.0 + th + d)]);
            let Some(on) = try_union(&plate, &rod) else { return };
            let [c] = line_contacts(&on)[..] else { return };
            let what = format!("p6 rod d={d:e}");
            let (o, bad) = fillet(&what, &on, &[Meet::Contact(c)], rr);
            match o {
                Outcome::Built(b, dv) => eprintln!("RR3 {what}: BUILT ok={} rec {}->{} bad={bad:?}", close(dv, 2.0 * rod_horn(rr)), on.records().len(), b.records().len()),
                Outcome::Refused(v) => eprintln!("RR3 {what}: REFUSED {v}{}", if is_defect(&v) { "  RR3-FINDING defect-class" } else { "" }),
            }
        });
    }
}

/// P7: two rods in one bore: the bore's cap is touched twice, and the rods kiss.
#[test]
fn p7_two_rods_in_one_bore() {
    for (sr, sb) in [(PI / 2.0, PI / 2.0), (0.0, 0.0), (0.3, 0.7), (0.0, PI / 2.0), (PI / 2.0, 0.0)] {
        guard(&format!("p7 sr={sr} sb={sb}"), || {
            let block = slab(vec![rect(-2.0, -2.0, 2.0, 2.0), circle((0.0, 0.0), 1.0, sb)]);
            let r0 = slab(vec![circle((0.5, 0.0), 0.5, sr)]);
            let r1 = slab(vec![circle((-0.5, 0.0), 0.5, sr)]);
            let Some(one) = try_union(&block, &r0) else { return };
            let Some(body) = try_union(&one, &r1) else { return };
            eprintln!("RR3 p7 sr={sr:.3} sb={sb:.3}: {} lcs {} records", line_contacts(&body).len(), body.records().len());
            for rline in records_of(&body) { eprintln!("RR3    p7 before: {rline}"); }
            let r = 0.05;
            let want = move |d: &str| Some(2.0 * if d.contains("r1.00") { bore_horn(r) } else { 0.25 * tube_horn(r / 0.5) });
            for order in [[0usize, 0, 0], [1, 0, 0], [2, 0, 0], [0, 1, 0], [1, 1, 0], [2, 1, 0]] {
                let s = chain(&format!("p7 sr={sr:.3} sb={sb:.3} order={order:?}"), &body, &order, r, &want);
                eprintln!("RR3 p7-SUMMARY sr={sr:.3} sb={sb:.3} order={order:?}: {s}");
            }
        });
    }
}

/// P8: a rod sandwiched between a floor and a ceiling; the feet of the two
/// contacts approach each other on the rod as the ball grows.
#[test]
fn p8_a_rod_between_two_plates() {
    for seam in [0.0, -PI / 2.0, 0.5] {
        for r in [0.2, 0.9, 1.0, 1.2] {
            guard(&format!("p8 seam={seam} r={r}"), || {
                let both = slab(vec![poly(&[(-4.0, -1.0), (4.0, -1.0), (4.0, 3.0), (-4.0, 3.0), (-4.0, 2.0), (3.0, 2.0), (3.0, 0.0), (-4.0, 0.0)])]);
                let rod = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
                let Some(body) = try_union(&both, &rod) else { return };
                eprintln!("RR3 p8 seam={seam:.3}: {} lcs {} records", line_contacts(&body).len(), body.records().len());
                let want = move |_: &str| Some(2.0 * rod_horn(r));
                for order in [[0usize, 0], [1, 0]] {
                    let s = chain(&format!("p8 seam={seam:.3} r={r} order={order:?}"), &body, &order, r, &want);
                    eprintln!("RR3 p8-SUMMARY seam={seam:.3} r={r} order={order:?}: {s}");
                }
            });
        }
    }
}

/// P9: the round-1 ruling: doors take any Into<Meet>, the payload is topo::Contact.
#[test]
fn p9_the_door_takes_into_meet() {
    let a = slab(vec![circle((0.0, 0.0), 1.0, 0.3)]);
    let b = slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
    let kiss = union("kiss", &a, &b);
    let [c] = line_contacts(&kiss)[..] else { panic!("one contact") };
    let c: topo::Contact = c;
    // bare Contact, Meet, and EdgeKey slices all go through the one door.
    let by_contact = fillet_edges(&kiss, &[c], 0.05, tol()).expect("contact");
    let by_meet = fillet_edges(&kiss, &[Meet::Contact(c)], 0.05, tol()).expect("meet");
    let _: Meet = c.into();
    let e: topo::EdgeKey = kiss.edges().next().map(|(k, _)| k).unwrap();
    let _: Meet = e.into();
    eprintln!("RR3 p9: bands {} / {}", by_contact.naming.contact_bands.len(), by_meet.naming.contact_bands.len());
    assert_eq!(by_contact.naming.contact_bands.len(), 2);
    assert_eq!(by_meet.naming.contact_bands.len(), 2);
    let twice = fillet_edges(&kiss, &[c, c], 0.05, tol()).expect_err("repeated");
    eprintln!("RR3 p9 repeated: {:?}", twice.error);
}

fn one_shot(tag: &str, body: &AtRestBody<f64>, r: f64, want: f64) {
    let lcs = line_contacts(body);
    eprintln!("RR3 {tag}: {} lcs {} records", lcs.len(), body.records().len());
    for c in lcs {
        let d = describe(body, c);
        match fillet_edges(body, &[c], r, tol()) {
            Ok(out) => {
                let nb = out.naming.contact_bands.len();
                let b = finished("b", out.body, tol());
                let dv = volume("b", &b) - volume("a", body);
                eprintln!(
                    "RR3 {tag} [{d}] r={r}: BUILT dv_ok={} dV={dv:.9} rec {}->{} bands={nb} solids={}",
                    close(dv, want), body.records().len(), b.records().len(), b.solids().count()
                );
            }
            Err(e) => {
                let v = variant(&e.error);
                let at = match &e.error {
                    BlendError::FaceClearance { at: topo::EntityId::Face(f), .. } => where_is(body, Cell::Face(*f)),
                    _ => String::new(),
                };
                eprintln!(
                    "RR3 {tag} [{d}] r={r}: REFUSED {v} {at}{} :: {}",
                    if is_defect(&v) { "  RR3-FINDING defect-class" } else { "" },
                    format!("{:?}", e.error).chars().take(260).collect::<String>()
                );
            }
        }
    }
}

/// P10: caps that already have rings: hollow pieces.
#[test]
fn p10_caps_with_rings() {
    let pipe = |c: (f64, f64), seam: f64| slab(vec![circle(c, 1.0, seam), circle(c, 0.5, seam + 0.7)]);
    for seam in [0.3, -PI / 2.0, 0.0] {
        guard("p10 pipe on plate", || {
            let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
            let p = pipe((0.0, 1.0), seam);
            if let Some(b) = try_union(&plate, &p) { one_shot(&format!("p10 plate+pipe seam={seam:.3}"), &b, 0.2, 2.0 * rod_horn(0.2)); }
            if let Some(b) = try_union(&p, &plate) { one_shot(&format!("p10 pipe+plate seam={seam:.3}"), &b, 0.2, 2.0 * rod_horn(0.2)); }
        });
        guard("p10 two pipes", || {
            let a = pipe((0.0, 0.0), seam);
            let b = pipe((2.0, 0.0), seam);
            if let Some(k) = try_union(&a, &b) { one_shot(&format!("p10 two pipes seam={seam:.3}"), &k, 0.05, 2.0 * tube_horn(0.05)); }
        });
        guard("p10 pipe and rod", || {
            let a = pipe((0.0, 0.0), seam);
            let b = slab(vec![circle((2.0, 0.0), 1.0, seam)]);
            if let Some(k) = try_union(&a, &b) { one_shot(&format!("p10 pipe+rod seam={seam:.3}"), &k, 0.05, 2.0 * tube_horn(0.05)); }
            if let Some(k) = try_union(&b, &a) { one_shot(&format!("p10 rod+pipe seam={seam:.3}"), &k, 0.05, 2.0 * tube_horn(0.05)); }
        });
        guard("p10 holed plate", || {
            let plate = slab(vec![rect(-2.0, -1.0, 6.0, 0.0), rect(3.0, -0.8, 4.0, -0.2)]);
            let rod = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
            if let Some(b) = try_union(&plate, &rod) { one_shot(&format!("p10 holedplate+rod seam={seam:.3}"), &b, 0.2, 2.0 * rod_horn(0.2)); }
            if let Some(b) = try_union(&rod, &plate) { one_shot(&format!("p10 rod+holedplate seam={seam:.3}"), &b, 0.2, 2.0 * rod_horn(0.2)); }
        });
        guard("p10 bore flipped", || {
            let block = slab(vec![rect(-2.0, -2.0, 2.0, 2.0), circle((0.0, 0.0), 1.0, PI / 2.0)]);
            let inner = slab(vec![circle((0.5, 0.0), 0.5, seam + 0.2)]);
            if let Some(b) = try_union(&inner, &block) { one_shot(&format!("p10 rod+bore seam={seam:.3}"), &b, 0.05, 2.0 * bore_horn(0.05)); }
            // a hollow rod in the bore: both caps carry a ring.
            let hollow = slab(vec![circle((0.5, 0.0), 0.5, seam + 0.2), circle((0.5, 0.0), 0.2, seam)]);
            if let Some(b) = try_union(&block, &hollow) { one_shot(&format!("p10 bore+hollowrod seam={seam:.3}"), &b, 0.05, 2.0 * bore_horn(0.05)); }
            if let Some(b) = try_union(&hollow, &block) { one_shot(&format!("p10 hollowrod+bore seam={seam:.3}"), &b, 0.05, 2.0 * bore_horn(0.05)); }
        });
    }
}

/// P11: a kiss inside a housing it does not touch, and beside a coplanar block.
#[test]
fn p11_a_kiss_inside_a_housing() {
    for seam in [PI / 2.0, 0.3] {
        guard("p11", || {
            let block = slab(vec![rect(-2.0, -2.0, 2.0, 2.0), circle((0.0, 0.0), 1.0, PI / 2.0)]);
            let r0 = slab(vec![circle((0.4, 0.0), 0.4, seam)]);
            let r1 = slab(vec![circle((-0.4, 0.0), 0.4, seam)]);
            let Some(k) = try_union(&r0, &r1) else { return };
            one_shot(&format!("p11 bare kiss seam={seam:.3}"), &k, 0.04, 2.0 * 0.16 * tube_horn(0.1));
            let Some(b) = try_union(&block, &k) else { return };
            one_shot(&format!("p11 housed kiss seam={seam:.3}"), &b, 0.04, 2.0 * 0.16 * tube_horn(0.1));
            let far = slab(vec![rect(3.0, -2.0, 4.0, 2.0)]);
            let Some(b) = try_union(&far, &k) else { return };
            one_shot(&format!("p11 kiss beside a block seam={seam:.3}"), &b, 0.04, 2.0 * 0.16 * tube_horn(0.1));
            // a U-shaped housing: coplanar cap, not closed round the kiss.
            let u = slab(vec![poly(&[(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (1.5, 2.0), (1.5, -1.5), (-1.5, -1.5), (-1.5, 2.0), (-2.0, 2.0)])]);
            let Some(b) = try_union(&u, &k) else { return };
            one_shot(&format!("p11 kiss in a U seam={seam:.3}"), &b, 0.04, 2.0 * 0.16 * tube_horn(0.1));
        });
    }
}
