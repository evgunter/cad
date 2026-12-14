//! **A line contact's caps fuse whatever rings they hold**
//! (`work/band/a-blend-names-a-line-contact-as-its-site.md`, the third
//! review of PR 8994, MAJOR N1): the cap fusion keeps the cap whose touch
//! lies on one of its rings (the bore a piece rests in), and carries every
//! ring of the dying cap across, so neither the union's operand order nor
//! a hole away from the touch decides the build. Each row asserts.

#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::too_many_lines,
    clippy::type_complexity
)]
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
fn chain(
    tag: &str,
    body: &AtRestBody<f64>,
    order: &[usize],
    r: f64,
    want: &dyn Fn(&str) -> Option<f64>,
) -> String {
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
                    cur.records().len(),
                    b.records().len(),
                    lcs.len(),
                    line_contacts(&b).len(),
                    b.solids().count()
                );
                if !(ok_dv && rec_ok && lc_ok && !orphan && bad.is_empty()) {
                    eprintln!("RR3-FINDING {what}: built wrong");
                    for rline in records_of(&cur) {
                        eprintln!("RR3    before: {rline}");
                    }
                    for rline in records_of(&b) {
                        eprintln!("RR3    after:  {rline}");
                    }
                }
                log.push_str(&format!("B({:.9}) ", dv));
                cur = *b;
            }
            Outcome::Refused(v) => {
                eprintln!(
                    "RR3 {what}: REFUSED {v}{}",
                    if is_defect(&v) {
                        "  RR3-FINDING defect-class"
                    } else {
                        ""
                    }
                );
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
/// ringed. The kiss inside the bore refuses at the housing's cap, the
/// reach's pad margin
/// (`work/band/a-kiss-inside-a-housing-refuses-at-the-housings-cap.md`).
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
        for first in 0..2 {
            let what = format!("two rods sr={sr:.3} sb={sb:.3} bore {first} first");
            let (o, bad) = fillet(&what, &body, &[Meet::Contact(bores[first])], r);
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
