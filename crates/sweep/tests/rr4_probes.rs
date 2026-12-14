//! Re-review 4 probes for PR 8994 (the cap fuse). Print-and-tally rows.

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

/// Topology census of a built body: self-touching loops (a vertex twice
/// in one cycle), sliver edges (open edges whose ends are within 1e-7),
/// and the ring count per planar face at z=0 and z=1.
fn census(body: &AtRestBody<f64>) -> String {
    let mut selftouch = 0;
    let mut sliver = 0;
    let mut caps: Vec<String> = Vec::new();
    for (fk, face) in body.faces() {
        let mut loops = vec![face.outer];
        loops.extend(face.rings.iter().copied());
        for l in &loops {
            let Some(topo::LoopBoundary::Cycle { first }) = body.get_loop(*l).map(|x| x.boundary)
            else {
                continue;
            };
            let cyc = body.loop_cycle(first).unwrap();
            let mut vs: Vec<_> = cyc
                .iter()
                .map(|h| body.get_half_edge(*h).unwrap().start)
                .collect();
            let n = vs.len();
            vs.sort_unstable();
            vs.dedup();
            if vs.len() != n {
                selftouch += 1;
            }
        }
        if let Ok(Surface::Plane { frame }) = body.face_surface(fk) {
            caps.push(format!("z{:.0}:{}r", frame.origin().z, face.rings.len()));
        }
    }
    for (e, _) in body.edges() {
        let (a, b) = body.edge_vertices(e).unwrap();
        if a != b {
            let p = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let (pa, pb) = (p(a), p(b));
            let d = ((pa.x - pb.x).powi(2) + (pa.y - pb.y).powi(2) + (pa.z - pb.z).powi(2)).sqrt();
            if d < 1e-7 {
                sliver += 1;
            }
        }
    }
    caps.sort();
    format!("selftouch={selftouch} sliver={sliver} planar=[{}]", caps.join(" "))
}

/// Fillet each line contact of `body` alone at `r`; tally.
fn each(tally: &mut Vec<String>, tag: &str, body: Option<AtRestBody<f64>>, r: f64, want: &dyn Fn(&str) -> Option<f64>) {
    let Some(body) = body else {
        tally.push(format!("{tag}: UNION REFUSED"));
        return;
    };
    eprintln!("RR4 {tag}: before {}", census(&body));
    for c in line_contacts(&body) {
        let d = describe(&body, c);
        let what = format!("{tag} [{d}]");
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fillet(&what, &body, &[Meet::Contact(c)], r)
        }));
        let line = match res {
            Err(_) => format!("RR4-FINDING PANIC {what}"),
            Ok((Outcome::Refused(v), _)) => format!(
                "{} {what}: REFUSED {v}",
                if is_defect(&v) { "RR4-FINDING defect" } else { "RR4" }
            ),
            Ok((Outcome::Built(b, dv), bad)) => {
                let w = want(&d);
                let ok = w.is_none_or(|w| close(dv, w))
                    && bad.is_empty()
                    && b.records().len() + 3 == body.records().len()
                    && no_orphaned_ends(&b);
                format!(
                    "{} {what}: BUILT dV={dv:.10} want={w:?} rec {}->{} solids {} bad={bad:?} {}",
                    if ok { "RR4" } else { "RR4-FINDING wrong" },
                    body.records().len(),
                    b.records().len(),
                    b.solids().count(),
                    census(&b)
                )
            }
        };
        eprintln!("{line}");
        tally.push(line);
    }
}

fn dump(tag: &str, tally: &[String]) {
    let bad = tally.iter().filter(|l| l.contains("FINDING") || l.contains("UNION REFUSED")).count();
    eprintln!("RR4 SUMMARY {tag}: {} rows, {bad} flagged", tally.len());
    for l in tally {
        eprintln!("RR4 SUMMARY {tag}   {l}");
    }
}

const SEAMS: [f64; 3] = [0.3, -PI / 2.0, 0.0];

/// Q1: several rings on the dying cap (a rod with two holes on a plate,
/// both orders); rings on both caps (a holed rod on a pocketed plate).
#[test]
fn q1_several_rings_and_rings_on_both() {
    let mut t = Vec::new();
    for seam in SEAMS {
        let rod = slab(vec![
            circle((0.0, 1.0), 1.0, seam),
            circle((0.4, 1.2), 0.15, seam + 1.0),
            circle((-0.4, 0.9), 0.15, seam + 2.0),
        ]);
        let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
        let pplate = slab(vec![
            rect(-2.0, -1.0, 6.0, 0.0),
            rect(3.0, -0.8, 4.0, -0.2),
            rect(4.5, -0.8, 5.5, -0.2),
        ]);
        let w = |_: &str| Some(2.0 * rod_horn(0.2));
        each(&mut t, &format!("q1 plate+holedrod s={seam:.2}"), try_union(&plate, &rod), 0.2, &w);
        each(&mut t, &format!("q1 holedrod+plate s={seam:.2}"), try_union(&rod, &plate), 0.2, &w);
        each(&mut t, &format!("q1 pplate+holedrod s={seam:.2}"), try_union(&pplate, &rod), 0.2, &w);
        each(&mut t, &format!("q1 holedrod+pplate s={seam:.2}"), try_union(&rod, &pplate), 0.2, &w);
        // three holes in the bore block, the rod holed too.
        let block = slab(vec![
            rect(-2.0, -2.0, 2.0, 2.0),
            circle((0.0, 0.0), 1.0, PI / 2.0),
            rect(1.3, 1.3, 1.7, 1.7),
            rect(-1.7, -1.7, -1.3, -1.3),
        ]);
        let hrod = slab(vec![
            circle((0.5, 0.0), 0.5, seam + 0.2),
            circle((0.5, 0.1), 0.1, seam),
            circle((0.5, -0.2), 0.1, seam + 1.0),
        ]);
        let wb = |_: &str| Some(2.0 * bore_horn(0.05));
        each(&mut t, &format!("q1 block+hrod s={seam:.2}"), try_union(&block, &hrod), 0.05, &wb);
        each(&mut t, &format!("q1 hrod+block s={seam:.2}"), try_union(&hrod, &block), 0.05, &wb);
    }
    dump("q1", &t);
}

/// Q2: a ring near the touch: a pocket 0.05 under the touch, a thin
/// pipe (wall 0.05), and a hole 0.05 inside the rod under the touch.
#[test]
fn q2_ring_near_the_touch() {
    let mut t = Vec::new();
    for seam in SEAMS {
        let w = |_: &str| Some(2.0 * rod_horn(0.2));
        let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0), rect(-0.3, -0.15, 0.3, -0.05)]);
        let rod = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
        each(&mut t, &format!("q2 nearpocket+rod s={seam:.2}"), try_union(&plate, &rod), 0.2, &w);
        each(&mut t, &format!("q2 rod+nearpocket s={seam:.2}"), try_union(&rod, &plate), 0.2, &w);
        let plain = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
        let thin = slab(vec![circle((0.0, 1.0), 1.0, seam), circle((0.0, 1.0), 0.95, seam + 0.4)]);
        each(&mut t, &format!("q2 plate+thinpipe s={seam:.2}"), try_union(&plain, &thin), 0.2, &w);
        each(&mut t, &format!("q2 thinpipe+plate s={seam:.2}"), try_union(&thin, &plain), 0.2, &w);
        let offhole = slab(vec![circle((0.0, 1.0), 1.0, seam), circle((0.0, 0.2), 0.15, seam + 0.4)]);
        each(&mut t, &format!("q2 plate+offhole s={seam:.2}"), try_union(&plain, &offhole), 0.2, &w);
        each(&mut t, &format!("q2 offhole+plate s={seam:.2}"), try_union(&offhole, &plain), 0.2, &w);
    }
    dump("q2", &t);
}

/// Q3: a bridge chord that crosses another ring (plate pockets laid on
/// the chord from the plate's first corner to the far pocket), one that
/// crosses the ring it bridges (pipe seams opposite), and a non-convex
/// die (the U channel with a pocket in a leg: the chord from the
/// channel's first corner crosses the rod).
#[test]
fn q3_chords_that_cross() {
    let mut t = Vec::new();
    for seam in SEAMS {
        let w = |_: &str| Some(2.0 * rod_horn(0.2));
        let plate = slab(vec![
            rect(-2.0, -1.0, 6.0, 0.0),
            rect(-1.5, -0.99, -1.0, -0.1),
            rect(5.0, -0.8, 5.5, -0.2),
        ]);
        let plate2 = slab(vec![
            rect(-2.0, -1.0, 6.0, 0.0),
            rect(5.0, -0.8, 5.5, -0.2),
            rect(-1.5, -0.99, -1.0, -0.1),
        ]);
        let rod = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
        each(&mut t, &format!("q3 crossplate+rod s={seam:.2}"), try_union(&plate, &rod), 0.2, &w);
        each(&mut t, &format!("q3 rod+crossplate s={seam:.2}"), try_union(&rod, &plate), 0.2, &w);
        each(&mut t, &format!("q3 crossplate2+rod s={seam:.2}"), try_union(&plate2, &rod), 0.2, &w);
        each(&mut t, &format!("q3 rod+crossplate2 s={seam:.2}"), try_union(&rod, &plate2), 0.2, &w);
        let plain = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
        let pipe = slab(vec![circle((0.0, 1.0), 1.0, seam), circle((0.0, 1.0), 0.5, seam + PI)]);
        each(&mut t, &format!("q3 plate+oppipe s={seam:.2}"), try_union(&plain, &pipe), 0.2, &w);
        each(&mut t, &format!("q3 oppipe+plate s={seam:.2}"), try_union(&pipe, &plain), 0.2, &w);
        // the U channel with a pocket in its right leg.
        let ch = slab(vec![
            poly(&[(-2.0, -1.0), (2.0, -1.0), (2.0, 3.0), (1.0, 3.0), (1.0, 0.0), (-1.0, 0.0), (-1.0, 3.0), (-2.0, 3.0)]),
            rect(1.2, 2.0, 1.8, 2.8),
            rect(-1.8, -0.8, -1.2, -0.3),
        ]);
        let urod = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
        let wu = |_: &str| Some(2.0 * rod_horn(0.1));
        each(&mut t, &format!("q3 uch+rod s={seam:.2}"), try_union(&ch, &urod), 0.1, &wu);
        each(&mut t, &format!("q3 rod+uch s={seam:.2}"), try_union(&urod, &ch), 0.1, &wu);
        // and the holed rod in the holed channel: rings both sides.
        let hurod = slab(vec![circle((0.0, 1.0), 1.0, seam), circle((0.3, 1.3), 0.2, seam + 0.5)]);
        each(&mut t, &format!("q3 uch+hrod s={seam:.2}"), try_union(&ch, &hurod), 0.1, &wu);
        each(&mut t, &format!("q3 hrod+uch s={seam:.2}"), try_union(&hurod, &ch), 0.1, &wu);
    }
    dump("q3", &t);
}

/// Q3b: the channel's contacts in sequence (every order) with rings on
/// both caps: the later fillets fuse caps that an earlier fuse ringed.
#[test]
fn q3b_holed_channel_sequences() {
    let mut fails = Vec::new();
    for seam in [0.0, -PI / 2.0, 0.5] {
        let ch = slab(vec![
            poly(&[(-2.0, -1.0), (2.0, -1.0), (2.0, 3.0), (1.0, 3.0), (1.0, 0.0), (-1.0, 0.0), (-1.0, 3.0), (-2.0, 3.0)]),
            rect(1.2, 2.0, 1.8, 2.8),
            rect(-1.8, -0.8, -1.2, -0.3),
        ]);
        let hurod = slab(vec![circle((0.0, 1.0), 1.0, seam), circle((0.3, 1.3), 0.2, seam + 0.5)]);
        for (oname, body) in [("ch,rod", try_union(&ch, &hurod)), ("rod,ch", try_union(&hurod, &ch))] {
            let Some(body) = body else {
                fails.push(format!("q3b {oname} s={seam}: union refused"));
                continue;
            };
            for order in [[0usize, 0, 0], [0, 1, 0], [1, 0, 0], [1, 1, 0], [2, 0, 0], [2, 1, 0]] {
                every_step_builds(&mut fails, &format!("q3b {oname} s={seam:.2} {order:?}"), &body, &order, 0.1, &|_| 2.0 * rod_horn(0.1));
            }
        }
    }
    report("RR4 SUMMARY q3b", &fails);
}

/// Q4: a die whose ring is another contact's: a pipe on a plate with a
/// rod resting in the pipe's bore. Each contact first, then the other.
#[test]
fn q4_a_ring_holding_another_contact() {
    let mut fails = Vec::new();
    let mut t = Vec::new();
    for seam in SEAMS {
        let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
        let pipe = slab(vec![circle((0.0, 1.0), 1.0, seam), circle((0.0, 1.0), 0.5, seam + 0.7)]);
        let rod = slab(vec![circle((0.0, 0.75), 0.25, seam + 0.2)]);
        for (oname, body) in [
            ("plate,pipe,rod", try_union(&plate, &pipe).and_then(|b| try_union(&b, &rod))),
            ("rod,pipe,plate", try_union(&rod, &pipe).and_then(|b| try_union(&b, &plate))),
            ("pipe,rod,plate", try_union(&pipe, &rod).and_then(|b| try_union(&b, &plate))),
        ] {
            let Some(body) = body else {
                fails.push(format!("q4 {oname} s={seam}: union refused"));
                continue;
            };
            let lcs = line_contacts(&body);
            eprintln!("RR4 q4 {oname} s={seam:.2}: {} line contacts", lcs.len());
            for (i, c) in lcs.iter().enumerate() {
                eprintln!("RR4 q4   lc{i} {}", describe(&body, *c));
            }
            each(&mut t, &format!("q4 {oname} s={seam:.2}"), Some(body.clone()), 0.05, &|_| None);
            for order in [[0usize, 0], [1, 0]] {
                let s = chain(&format!("q4 {oname} s={seam:.2} {order:?}"), &body, &order, 0.05, &|_| None);
                eprintln!("RR4 q4 chain {oname} s={seam:.2} {order:?}: {s}");
                if s.contains("R(") {
                    fails.push(format!("q4 {oname} s={seam:.2} {order:?}: {s}"));
                }
            }
        }
    }
    dump("q4", &t);
    report("RR4 SUMMARY q4chains", &fails);
}

/// Q5: the bridged tubes (cap-ring fuse) with holes: in the block, in a
/// tube, and both.
#[test]
fn q5_bridged_tubes_with_holes() {
    let mut t = Vec::new();
    let w = |_: &str| Some(2.0 * tube_horn(0.05));
    for seam in [0.0, PI / 2.0, 0.3] {
        let a = slab(vec![circle((0.0, 0.0), 1.0, seam)]);
        let ah = slab(vec![circle((0.0, 0.0), 1.0, seam), circle((-0.3, -0.3), 0.2, seam)]);
        let b = slab(vec![circle((2.0, 0.0), 1.0, seam)]);
        let block = slab(vec![rect(-0.5, 0.5, 2.5, 1.5)]);
        let hblock = slab(vec![rect(-0.5, 0.5, 2.5, 1.5), rect(0.8, 1.2, 1.2, 1.4)]);
        for (name, ta, bl) in [("hblock", &a, &hblock), ("htube", &ah, &block), ("both", &ah, &hblock)] {
            let body = try_union(ta, &b).and_then(|k| try_union(&k, bl));
            each(&mut t, &format!("q5 {name} s={seam:.2}"), body, 0.05, &w);
            let body = try_union(bl, ta).and_then(|k| try_union(&k, &b));
            each(&mut t, &format!("q5 {name} rev s={seam:.2}"), body, 0.05, &w);
        }
    }
    dump("q5", &t);
}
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

/// Q6: caps that are two faces of ONE shell (a same-shell fuse): kissing
/// tubes bridged by a block taller than they are, so each tube's top is
/// its own face; and the block holed, and a tube holed.
#[test]
fn q6_same_shell_caps() {
    let mut t = Vec::new();
    let w = |_: &str| Some(2.0 * tube_horn(0.05));
    for seam in [PI / 2.0, 0.3, -0.4] {
        let a = slab(vec![circle((0.0, 0.0), 1.0, seam)]);
        let ah = slab(vec![circle((0.0, 0.0), 1.0, seam), circle((-0.3, -0.3), 0.2, seam)]);
        let b = slab(vec![circle((2.0, 0.0), 1.0, seam)]);
        let tall = slab_h(vec![rect(-0.5, 0.5, 2.5, 1.5)], 1.5);
        let htall = slab_h(vec![rect(-0.5, 0.5, 2.5, 1.5), rect(0.8, 1.2, 1.2, 1.4)], 1.5);
        for (name, ta, bl) in [("tall", &a, &tall), ("htall", &a, &htall), ("htube tall", &ah, &tall)] {
            let body = try_union(ta, &b).and_then(|k| try_union(&k, bl));
            if let Some(bd) = &body {
                eprintln!("RR4 q6 {name} s={seam:.2}: solids {} lcs {}", bd.solids().count(), line_contacts(bd).len());
            }
            each(&mut t, &format!("q6 {name} s={seam:.2}"), body, 0.05, &w);
        }
        // a rod in a holed bore block, the rod holed near its touch.
        let block = slab(vec![rect(-2.0, -2.0, 2.0, 2.0), circle((0.0, 0.0), 1.0, PI / 2.0), rect(1.3, 1.3, 1.7, 1.7)]);
        let rod = slab(vec![circle((0.5, 0.0), 0.5, seam + 0.2), circle((0.85, 0.0), 0.08, seam)]);
        let wb = |_: &str| Some(2.0 * bore_horn(0.05));
        each(&mut t, &format!("q6 block+nearholerod s={seam:.2}"), try_union(&block, &rod), 0.05, &wb);
        each(&mut t, &format!("q6 nearholerod+block s={seam:.2}"), try_union(&rod, &block), 0.05, &wb);
    }
    dump("q6", &t);
}

/// Q7: a solid rod in a bore block holding two more holes (the keep cap
/// ringed, the die cap ring-free), both orders.
#[test]
fn q7_rod_in_a_holed_block() {
    let mut t = Vec::new();
    for seam in SEAMS {
        let block = slab(vec![rect(-2.0, -2.0, 2.0, 2.0), circle((0.0, 0.0), 1.0, PI / 2.0), rect(1.3, 1.3, 1.7, 1.7), rect(-1.7, -1.7, -1.3, -1.3)]);
        let rod = slab(vec![circle((0.5, 0.0), 0.5, seam + 0.2)]);
        let wb = |_: &str| Some(2.0 * bore_horn(0.05));
        each(&mut t, &format!("q7 block+rod s={seam:.2}"), try_union(&block, &rod), 0.05, &wb);
        each(&mut t, &format!("q7 rod+block s={seam:.2}"), try_union(&rod, &block), 0.05, &wb);
    }
    dump("q7", &t);
}
