//! Re-review 3 probes for PR 8994.






//!




#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]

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

/// `seams` (ascending, within one turn).
fn circle_at(c: (f64, f64), r: f64, seams: &[f64]) -> ProfileLoop<f64> {
    let n = seams.len();
    bulge_loop(
        (0..n)
            .map(|i| {
                let a = seams[i];
                let b = if i + 1 < n {
                    seams[i + 1]
                } else {
                    seams[0] + 2.0 * PI
                };
                let (s, k) = a.sin_cos();
                (Point2::new(c.0 + r * k, c.1 + r * s), ((b - a) / 4.0).tan())
            })
            .collect(),
    )
}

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

// ---------------------------------------------------------------- rr3

/// One fillet's outcome as a short tag; `want` the closed-form dV.
fn tag(what: &str, body: &AtRestBody<f64>, c: Contact, r: f64, want: Option<f64>) -> (String, Option<AtRestBody<f64>>) {
    let (o, bad) = fillet(what, body, &[Meet::Contact(c)], r);
    match o {
        Outcome::Built(b, dv) => {
            let mut t = String::from("BUILT");
            if let Some(w) = want && !close(dv, w) {
                t.push_str(&format!(" dV-BAD({dv:.9} want {w:.9})"));
            }
            if b.solids().count() != 1 {
                t.push_str(&format!(" solids={}", b.solids().count()));
            }
            if b.records().len() + 3 != body.records().len() {
                t.push_str(&format!(" records {}->{}", body.records().len(), b.records().len()));
            }
            if line_contacts(&b).len() + 1 != line_contacts(body).len() {
                t.push_str(&format!(" lc {}->{}", line_contacts(body).len(), line_contacts(&b).len()));
            }
            if !no_orphaned_ends(&b) {
                t.push_str(" ORPHANS");
            }
            if !bad.is_empty() {
                t.push_str(&format!(" lineage {bad:?}"));
            }
            (t, Some(*b))
        }
        Outcome::Refused(v) => {
            let d = if is_defect(&v) { " DEFECT" } else { "" };
            (format!("REFUSED {v}{d}"), None)
        }
    }
}

fn ok(t: &str) -> bool {
    t == "BUILT" || (t.starts_with("REFUSED") && !t.contains("DEFECT"))
}

#[test]
fn rr3_p1_seam_near_a_foot() {
    let mut out = Vec::new();
    let ds = [0.0, 1e-11, -1e-11, 1e-10, -1e-10, 1e-9, -1e-9, 2e-9, -2e-9, 5e-9, -5e-9, 1e-8, -1e-8, 3e-8, -3e-8, 1e-7, -1e-7];
    for r in [0.05_f64, 0.3] {
        let foot = (r * r + 2.0 * r).sqrt().atan();
        for d in ds {
            for neg in [false, true] {
                let ang = if neg { -foot - d } else { foot + d };
                let a = slab(vec![circle((0.0, 0.0), 1.0, ang)]);
                let b = slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
                let kiss = union("kiss", &a, &b);
                let lc = line_contacts(&kiss);
                let [c] = lc[..] else { out.push(format!("tubes r={r} neg={neg} d={d:e}: NO-LC {}", lc.len())); continue; };
                let (t, _) = tag("p1", &kiss, c, r, Some(2.0 * tube_horn(r)));
                out.push(format!("tubes r={r} neg={neg} d={d:e}: {t}"));
            }
        }
    }
    // Rod on a plate: the rod's foot at -pi/2 + theta.
    let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
    for r in [0.05_f64, 0.2] {
        let theta = ((1.0 - r) / (1.0 + r)).acos();
        for d in ds {
            let rod = slab(vec![circle((0.0, 1.0), 1.0, -PI / 2.0 + theta + d)]);
            let on = union("rod", &plate, &rod);
            let lc = line_contacts(&on);
            let [c] = lc[..] else { out.push(format!("rod r={r} d={d:e}: NO-LC {}", lc.len())); continue; };
            let (t, _) = tag("p1rod", &on, c, r, Some(2.0 * rod_horn(r)));
            out.push(format!("rod r={r} d={d:e}: {t}"));
        }
    }
    let bad: Vec<_> = out.iter().filter(|s| !ok(s.rsplit(": ").next().unwrap())).collect();
    for s in &out { eprintln!("RR3P1 {s}"); }
    eprintln!("RR3P1 BAD {}: {bad:#?}", bad.len());
    assert!(bad.is_empty());
}

#[test]
fn rr3_p2_seam_near_the_touch() {
    let mut out = Vec::new();
    let ds = [0.0, 1e-12, -1e-12, 1e-10, -1e-10, 1e-9, -1e-9, 2e-9, -2e-9, 5e-9, -5e-9, 1e-8, -1e-8, 1e-7, -1e-7, 1e-6, -1e-6, 1e-4, -1e-4];
    for d in ds {
        let a = slab(vec![circle((0.0, 0.0), 1.0, d)]);
        let b = slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
        let Ok(BooleanResult::Body(kiss)) = topo::union(&a, &b, tol()) else { out.push(format!("tubes a-seam d={d:e}: NO-LC union refused")); continue; };
        let kiss = kiss.body;
        let lc = line_contacts(&kiss);
        let [c] = lc[..] else { out.push(format!("tubes a-seam d={d:e}: NO-LC {}", lc.len())); continue; };
        let (t, _) = tag("p2", &kiss, c, 0.05, Some(2.0 * tube_horn(0.05)));
        out.push(format!("tubes a-seam d={d:e}: {t}"));
        // Both on (b's seam at pi + d too).
        let b2 = slab(vec![circle((2.0, 0.0), 1.0, d)]);
        let Ok(BooleanResult::Body(kiss2)) = topo::union(&a, &b2, tol()) else { out.push(format!("tubes both d={d:e}: NO-LC union refused")); continue; };
        let kiss2 = kiss2.body;
        let lc = line_contacts(&kiss2);
        let [c] = lc[..] else { out.push(format!("tubes both d={d:e}: NO-LC {}", lc.len())); continue; };
        let (t, _) = tag("p2b", &kiss2, c, 0.05, Some(2.0 * tube_horn(0.05)));
        out.push(format!("tubes both d={d:e}: {t}"));
    }
    let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
    for d in ds {
        let rod = slab(vec![circle((0.0, 1.0), 1.0, -PI / 2.0 + d)]);
        let Ok(BooleanResult::Body(on)) = topo::union(&plate, &rod, tol()) else { out.push(format!("rod d={d:e}: NO-LC union refused")); continue; };
        let on = on.body;
        let lc = line_contacts(&on);
        let [c] = lc[..] else { out.push(format!("rod d={d:e}: NO-LC {}", lc.len())); continue; };
        let (t, _) = tag("p2rod", &on, c, 0.2, Some(2.0 * rod_horn(0.2)));
        out.push(format!("rod d={d:e}: {t}"));
    }
    let bad: Vec<_> = out.iter().filter(|s| { let t = s.rsplit(": ").next().unwrap(); !(ok(t) || t.starts_with("NO-LC")) }).collect();
    for s in &out { eprintln!("RR3P2 {s}"); }
    eprintln!("RR3P2 BAD {}: {bad:#?}", bad.len());
    assert!(bad.is_empty());
}

fn pick(body: &AtRestBody<f64>, pred: &dyn Fn(&str) -> bool) -> Option<Contact> {
    line_contacts(body).into_iter().find(|c| {
        let w: Vec<String> = c.cells().iter().map(|x| where_is(body, *x)).collect();
        pred(&w.join(" ~ "))
    })
}

/// Fillet a sequence of contacts picked by name; every step must build
/// to `want` and consume exactly its own records.
fn sequence(out: &mut Vec<String>, what: &str, body: &AtRestBody<f64>, steps: &[(&str, &dyn Fn(&str) -> bool, f64)], r: f64) {
    let mut cur = body.clone();
    for (name, pred, want) in steps {
        let Some(c) = pick(&cur, pred) else {
            out.push(format!("{what} {name}: NOT-FOUND; records {:?}", records_of(&cur)));
            return;
        };
        let (t, b) = tag(&format!("{what} {name}"), &cur, c, r, Some(*want));
        out.push(format!("{what} {name}: {t}"));
        match b {
            Some(b) => cur = b,
            None => return,
        }
    }
    for rr in records_of(&cur) { eprintln!("RR3SEQ {what} final: {rr}"); }
}

fn corner_l() -> AtRestBody<f64> {
    slab(vec![bulge_loop(corners(&[
        (-3.0, -1.0), (2.0, -1.0), (2.0, 3.0), (1.0, 3.0), (1.0, 0.0), (-3.0, 0.0),
    ]))])
}

fn is_floor(w: &str) -> bool { w.contains("n(0,1,0)") || w.contains("n(0,-1,0)") || w.contains("E[(0.000,0.000") || w.contains("-(0.000,0.000") }
fn is_wall(w: &str) -> bool { w.contains("n(1,0,0)") || w.contains("n(-1,0,0)") || w.contains("E[(1.000,1.000") || w.contains("-(1.000,1.000") }
fn is_lwall(w: &str) -> bool { w.contains("n(1,0,0)") && w.contains("o(-1") || w.contains("n(-1,0,0)") && w.contains("o(-1") || w.contains("E[(-1.000,1.000") || w.contains("-(-1.000,1.000") }
fn is_rwall(w: &str) -> bool { (w.contains("n(1,0,0)") || w.contains("n(-1,0,0)")) && w.contains("o(1.") || w.contains("E[(1.000,1.000") || w.contains("-(1.000,1.000") }

#[test]
fn rr3_p3_a_rod_in_a_corner_both_orders() {
    let mut out = Vec::new();
    let want = 2.0 * rod_horn(0.1);
    for seam in [0.0, 0.5, PI / 2.0, PI / 4.0] {
        let body = union("corner", &corner_l(), &slab(vec![circle((0.0, 1.0), 1.0, seam)]));
        for r in records_of(&body) { eprintln!("RR3P3 seam={seam:.3} before: {r}"); }
        sequence(&mut out, &format!("L seam={seam:.3} floor,wall"), &body, &[("floor", &is_floor, want), ("wall", &is_wall, want)], 0.1);
        sequence(&mut out, &format!("L seam={seam:.3} wall,floor"), &body, &[("wall", &is_wall, want), ("floor", &is_floor, want)], 0.1);
    }
    let bad: Vec<_> = out.iter().filter(|s| s.rsplit(": ").next().unwrap() != "BUILT").collect();
    for s in &out { eprintln!("RR3P3 {s}"); }
    eprintln!("RR3P3 BAD {}: {bad:#?}", bad.len());
    assert!(bad.is_empty());
}

#[test]
fn rr3_p4_a_rod_in_a_channel() {
    let mut out = Vec::new();
    let want = 2.0 * rod_horn(0.1);
    let u = slab(vec![bulge_loop(corners(&[
        (-2.0, -1.0), (2.0, -1.0), (2.0, 3.0), (1.0, 3.0), (1.0, 0.0), (-1.0, 0.0), (-1.0, 3.0), (-2.0, 3.0),
    ]))]);
    for seam in [0.0, PI / 2.0, 0.5] {
        let body = union("channel", &u, &slab(vec![circle((0.0, 1.0), 1.0, seam)]));
        let n = line_contacts(&body).len();
        for r in records_of(&body) { eprintln!("RR3P4 seam={seam:.3} before: {r}"); }
        if n != 3 { out.push(format!("U seam={seam:.3}: {n} line contacts before")); continue; }
        sequence(&mut out, &format!("U seam={seam:.3} F,L,R"), &body, &[("floor", &is_floor, want), ("lwall", &is_lwall, want), ("rwall", &is_rwall, want)], 0.1);
        sequence(&mut out, &format!("U seam={seam:.3} L,F,R"), &body, &[("lwall", &is_lwall, want), ("floor", &is_floor, want), ("rwall", &is_rwall, want)], 0.1);
        sequence(&mut out, &format!("U seam={seam:.3} L,R,F"), &body, &[("lwall", &is_lwall, want), ("rwall", &is_rwall, want), ("floor", &is_floor, want)], 0.1);
    }
    for s in &out { eprintln!("RR3P4 {s}"); }
    let bad: Vec<_> = out.iter().filter(|s| s.rsplit(": ").next().unwrap() != "BUILT").collect();
    eprintln!("RR3P4 BAD {}: {bad:#?}", bad.len());
    assert!(bad.is_empty());
}

fn is_kiss(w: &str) -> bool { !w.contains("Fplane") && !w.contains(",0.000,") && !w.contains("E[(0.000,0.000") && !w.contains("E[(2.000,0.000") && !(w.contains("-(0.000,0.000")) && !(w.contains("-(2.000,0.000")) }
fn rod0_plate(w: &str) -> bool { !is_kiss(w) && (w.contains("Fcyl((0.00,1.00)") || w.contains("(0.000,0.000")) }
fn rod1_plate(w: &str) -> bool { !is_kiss(w) && (w.contains("Fcyl((2.00,1.00)") || w.contains("(2.000,0.000")) }

#[test]
fn rr3_p5_kissing_rods_on_a_plate_every_order() {
    let mut out = Vec::new();
    let (k, p) = (2.0 * tube_horn(0.1), 2.0 * rod_horn(0.1));
    for seam in [0.0, -PI / 2.0, PI / 4.0, 1.0] {
        let plate = slab(vec![rect(-3.0, -1.0, 5.0, 0.0)]);
        let body = union("three", &union("two", &plate, &slab(vec![circle((0.0, 1.0), 1.0, seam)])), &slab(vec![circle((2.0, 1.0), 1.0, seam)]));
        for r in records_of(&body) { eprintln!("RR3P5 seam={seam:.3} before: {r}"); }
        let steps: [(&str, &dyn Fn(&str) -> bool, f64); 3] = [("kiss", &is_kiss, k), ("p0", &rod0_plate, p), ("p1", &rod1_plate, p)];
        for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            let seq: Vec<_> = order.iter().map(|&i| steps[i]).collect();
            sequence(&mut out, &format!("kr seam={seam:.3} {order:?}"), &body, &seq, 0.1);
        }
    }
    for s in &out { eprintln!("RR3P5 {s}"); }
    let bad: Vec<_> = out.iter().filter(|s| s.rsplit(": ").next().unwrap() != "BUILT").collect();
    eprintln!("RR3P5 BAD {}: {bad:#?}", bad.len());
    assert!(bad.is_empty());
}

#[test]
fn rr3_p6_rod_in_bore_extremes() {
    let mut out = Vec::new();
    for (sr, sb) in [(0.0, 0.0), (PI / 2.0, PI / 2.0), (PI / 2.0, -0.3), (0.3, 0.3), (-1.0, 0.6)] {
        let block = slab(vec![rect(-2.0, -2.0, 2.0, 2.0), circle((0.0, 0.0), 1.0, sb)]);
        let inside = union("bore", &block, &slab(vec![circle((0.5, 0.0), 0.5, sr)]));
        let lc = line_contacts(&inside);
        let [c] = lc[..] else { out.push(format!("bore sr={sr:.3} sb={sb:.3}: NO-LC {}", lc.len())); continue; };
        for r in [0.05, 0.45, 0.48, 0.49, 0.499] {
            let (t, _) = tag("p6", &inside, c, r, Some(2.0 * bore_horn(r)));
            out.push(format!("bore sr={sr:.3} sb={sb:.3} r={r}: {t}"));
        }
    }
    for s in &out { eprintln!("RR3P6 {s}"); }
    let bad: Vec<_> = out.iter().filter(|s| { let t = s.rsplit(": ").next().unwrap(); !(ok(t) || t.starts_with("NO-LC")) }).collect();
    eprintln!("RR3P6 BAD {}: {bad:#?}", bad.len());
    assert!(bad.is_empty());
}

#[test]
fn rr3_p7_three_tubes_in_a_row() {
    let mut out = Vec::new();
    let k = 2.0 * tube_horn(0.05);
    for (sa, sb, sc) in [(PI / 2.0, PI / 2.0, PI / 2.0), (0.0, 0.0, 0.0), (PI / 2.0, 0.3, PI / 2.0), (0.2, -0.2, 0.2)] {
        let body = union("abc", &union("ab", &slab(vec![circle((0.0, 0.0), 1.0, sa)]), &slab(vec![circle((2.0, 0.0), 1.0, sb)])), &slab(vec![circle((4.0, 0.0), 1.0, sc)]));
        let n = line_contacts(&body).len();
        if n != 2 { out.push(format!("row {sa:.2},{sb:.2},{sc:.2}: NO-LC {n}")); continue; }
        let ab = |w: &str| w.contains("(0.00,0.00)") || w.contains("E[(1.000,0.000") || w.contains("-(1.000,0.000");
        let bc = |w: &str| w.contains("(4.00,0.00)") || w.contains("E[(3.000,0.000") || w.contains("-(3.000,0.000");
        sequence(&mut out, &format!("row {sa:.2},{sb:.2},{sc:.2} ab,bc"), &body, &[("ab", &ab, k), ("bc", &bc, k)], 0.05);
        sequence(&mut out, &format!("row {sa:.2},{sb:.2},{sc:.2} bc,ab"), &body, &[("bc", &bc, k), ("ab", &ab, k)], 0.05);
    }
    for s in &out { eprintln!("RR3P7 {s}"); }
    let bad: Vec<_> = out.iter().filter(|s| { let t = s.rsplit(": ").next().unwrap(); t != "BUILT" && !t.starts_with("NO-LC") }).collect();
    eprintln!("RR3P7 BAD {}: {bad:#?}", bad.len());
    assert!(bad.is_empty());
}

#[test]
fn rr3_p8_corner_ball_against_the_wall() {
    let mut out = Vec::new();
    // The floor's right crescent ball clears the wall x = 1 iff 2 sqrt(r) + r <= 1.
    for seam in [0.5, 0.0] {
        let body = union("corner", &corner_l(), &slab(vec![circle((0.0, 1.0), 1.0, seam)]));
        let Some(c) = pick(&body, &is_floor) else { out.push(format!("seam={seam}: no floor")); continue; };
        for r in [0.15, 0.17, 0.175, 0.2, 0.3, 0.5] {
            let clear = 2.0 * f64::sqrt(r) + r <= 1.0;
            let (t, _) = tag("p8", &body, c, r, Some(2.0 * rod_horn(r)));
            let verdict = match (clear, t.as_str()) {
                (true, "BUILT") => "",
                (false, t) if t.starts_with("REFUSED") && !t.contains("DEFECT") => "",
                _ => " <-- BAD",
            };
            out.push(format!("seam={seam} r={r} clear={clear}: {t}{verdict}"));
        }
    }
    for s in &out { eprintln!("RR3P8 {s}"); }
    let bad: Vec<_> = out.iter().filter(|s| s.ends_with("BAD")).collect();
    eprintln!("RR3P8 BAD {}: {bad:#?}", bad.len());
    assert!(bad.is_empty());
}

/// A small tube touching tube a inside the kiss's crescent (alpha = 0.4,
/// feet 0.69 off the line at r = 0.3): the ball would pass through it, so
/// the kiss must refuse typed, never build and consume its record.
#[test]
fn rr3_p9_a_third_touch_inside_the_crescent() {
    let mut out = Vec::new();
    let alpha = 0.4_f64;
    for sa in [PI / 2.0, alpha, -alpha] {
        let a = slab(vec![circle((0.0, 0.0), 1.0, sa)]);
        let b = slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
        let d = slab(vec![circle((1.05 * alpha.cos(), 1.05 * alpha.sin()), 0.05, alpha + PI / 2.0)]);
        let body = union("abd", &union("ab", &a, &b), &d);
        for rr in records_of(&body) { eprintln!("RR3P9 sa={sa:.3} before: {rr}"); }
        let kiss = pick(&body, &|w: &str| w.contains("(2.00,0.00)") || w.contains("E[(1.000,0.000") || w.contains("-(1.000,0.000"));
        let Some(kiss) = kiss else { out.push(format!("sa={sa:.3}: NO kiss; {} lc", line_contacts(&body).len())); continue; };
        for r in [0.05, 0.3] {
            let (t, b) = tag("p9", &body, kiss, r, Some(2.0 * tube_horn(r)));
            if let Some(b) = &b { for rr in records_of(b) { eprintln!("RR3P9 sa={sa:.3} r={r} after: {rr}"); } }
            let verdict = match (r < 0.1, t.as_str()) {
                (true, "BUILT") => "",
                (false, t) if t.starts_with("REFUSED") && !t.contains("DEFECT") => "",
                _ => " <-- BAD",
            };
            out.push(format!("sa={sa:.3} r={r}: {t}{verdict}"));
        }
    }
    for s in &out { eprintln!("RR3P9 {s}"); }
    let bad: Vec<_> = out.iter().filter(|s| s.ends_with("BAD") || s.contains("NO kiss")).collect();
    eprintln!("RR3P9 BAD {}: {bad:#?}", bad.len());
    assert!(bad.is_empty());
}

/// Three tubes in a row, every seam at angle 0 (each touch an edge-edge
/// kiss on the middle tube's two seam edges): every order, and both in one
/// request.
#[test]
fn rr3_p10_three_tubes_in_a_row_seams_on_both_lines() {
    let body = union("abc", &union("ab", &slab(vec![circle((0.0, 0.0), 1.0, 0.0)]), &slab(vec![circle((2.0, 0.0), 1.0, 0.0)])), &slab(vec![circle((4.0, 0.0), 1.0, 0.0)]));
    for rr in records_of(&body) { eprintln!("RR3P10 before: {rr}"); }
    let lcs = line_contacts(&body);
    eprintln!("RR3P10 {} line contacts", lcs.len());
    for r in [0.05, 0.3] {
        for &c in &lcs {
            let (t, _) = tag("p10", &body, c, r, Some(2.0 * tube_horn(r)));
            eprintln!("RR3P10 r={r} {:?}: {t}", c.cells());
        }
        let m: Vec<Meet> = lcs.iter().map(|&c| Meet::Contact(c)).collect();
        match fillet_edges(&body, &m, r, tol()) {
            Ok(_) => eprintln!("RR3P10 r={r} both: BUILT"),
            Err(e) => eprintln!("RR3P10 r={r} both: REFUSED {}", variant(&e.error)),
        }
        match fillet_edges(&body, &m, r, tol()) {
            Ok(_) => {}
            Err(e) => eprintln!("RR3P10 r={r} both msg: {}", e.error),
        }
    }
}
