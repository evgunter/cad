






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

// ===================== re-review 4 probes =====================

fn pt(body: &AtRestBody<f64>, v: topo::VertexKey) -> geom_core::Point3<f64> {
    *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
}

fn cycle_of(body: &AtRestBody<f64>, l: topo::LoopKey) -> Vec<topo::HalfEdgeKey> {
    match body.get_loop(l).unwrap().boundary {
        topo::LoopBoundary::Cycle { first } => body.loop_cycle(first).unwrap(),
        topo::LoopBoundary::Empty { .. } => Vec::new(),
    }
}

/// Loop descriptor: vertex count and centroid of its vertices.
fn loop_desc(body: &AtRestBody<f64>, l: topo::LoopKey) -> String {
    let hs = cycle_of(body, l);
    let n = hs.len().max(1) as f64;
    let (mut x, mut y) = (0.0, 0.0);
    for &h in &hs {
        let p = pt(body, body.get_half_edge(h).unwrap().start);
        x += p.x;
        y += p.y;
    }
    format!("{}v@({:.3},{:.3})", hs.len(), x / n + 0.0, y / n + 0.0)
}

fn z_of_plane(body: &AtRestBody<f64>, f: topo::FaceKey) -> Option<f64> {
    match body.face_surface(f) {
        Ok(Surface::Plane { frame }) if frame.axis().z.abs() > 0.5 => Some(frame.origin().z),
        _ => None,
    }
}

/// Key-free signature: counts, and each z-plane face's loops.
fn signature(body: &AtRestBody<f64>) -> String {
    let mut caps: Vec<String> = Vec::new();
    for (k, f) in body.faces() {
        if let Some(z) = z_of_plane(body, k) {
            let mut rings: Vec<String> = f.rings.iter().map(|&l| loop_desc(body, l)).collect();
            rings.sort();
            caps.push(format!("z{:.0}: outer {} rings {:?}", z, loop_desc(body, f.outer), rings));
        }
    }
    caps.sort();
    format!(
        "V{} E{} F{} L{} S{} | {}",
        body.vertices().count(),
        body.edges().count(),
        body.faces().count(),
        body.loops().count(),
        body.solids().count(),
        caps.join(" ; ")
    .replace("-0.000", "0.000")
    )
}

fn cap_rings(body: &AtRestBody<f64>) -> usize {
    body.faces()
        .filter(|(k, _)| z_of_plane(body, *k).is_some())
        .map(|(_, f)| f.rings.len())
        .sum()
}

/// Bridge leftovers, self-touching loops, sliver edges.
fn anomalies(body: &AtRestBody<f64>) -> Vec<String> {
    let mut out = Vec::new();
    for (lk, _) in body.loops() {
        let hs = cycle_of(body, lk);
        let mut starts: Vec<topo::VertexKey> = Vec::new();
        for &h in &hs {
            let he = body.get_half_edge(h).unwrap();
            let e = body.get_edge(he.edge).unwrap();
            let twin = if e.he_plus == h { e.he_minus } else { e.he_plus };
            if hs.contains(&twin) {
                out.push(format!("loop {lk:?}: edge {:?} twice in one loop (bridge/spur)", he.edge));
            }
            if starts.contains(&he.start) {
                let p = pt(body, he.start);
                out.push(format!("loop {lk:?}: vertex ({:.4},{:.4},{:.1}) twice (self-touching)", p.x, p.y, p.z));
            }
            starts.push(he.start);
        }
    }
    for (ek, _) in body.edges() {
        let (a, b) = body.edge_vertices(ek).unwrap();
        if a != b {
            let (p, q) = (pt(body, a), pt(body, b));
            let d = ((p.x - q.x).powi(2) + (p.y - q.y).powi(2) + (p.z - q.z).powi(2)).sqrt();
            if d < 1e-6 {
                out.push(format!("edge {ek:?}: sliver chord {d:e}"));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

struct Probe {
    findings: Vec<String>,
}

impl Probe {
    /// Fillet `c`; print everything; return the built body.
    fn run(
        &mut self,
        tag: &str,
        body: &AtRestBody<f64>,
        c: Contact,
        r: f64,
        want: Option<f64>,
        want_rings: Option<usize>,
    ) -> Option<(AtRestBody<f64>, String)> {
        let pre = anomalies(body);
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fillet_edges(body, &[Meet::Contact(c)], r, tol()).map(|out| {
                let naming_fates = out.naming.contact_fates.clone();
                let bands = out.naming.contact_bands.clone();
                (finished(tag, out.body, tol()), naming_fates, bands)
            })
        }));
        let res = match res {
            Err(_) => {
                eprintln!("RR4 {tag}: PANIC");
                self.findings.push(format!("{tag}: PANIC"));
                return None;
            }
            Ok(r) => r,
        };
        match res {
            Err(e) => {
                let v = variant(&e.error);
                let d = is_defect(&v);
                eprintln!("RR4 {tag}: REFUSED {v}{} :: {:?}", if d { " DEFECT-CLASS" } else { "" }, e.error);
                if d {
                    self.findings.push(format!("{tag}: defect-class {v}: {:?}", e.error));
                }
                None
            }
            Ok((built, fates, bands)) => {
                let dv = volume(tag, &built) - volume(tag, body);
                let sig = signature(&built);
                let post = anomalies(&built);
                let new_anoms: Vec<&String> = post.iter().filter(|a| !pre.contains(a)).collect();
                let rings = (cap_rings(body), cap_rings(&built));
                // The source cap faces' fates and survival.
                let mut capfate = Vec::new();
                for (k, _) in body.faces() {
                    if z_of_plane(body, k).is_some() {
                        let alive = built.get_face(k).is_some();
                        let fate = fates
                            .iter()
                            .find(|(cell, _)| *cell == Cell::Face(k))
                            .map(|(_, f)| match f {
                                Fate::Removed => "Removed".to_string(),
                                Fate::Divided(d) => format!(
                                    "Divided(pieces {:?} alive {:?} removed {})",
                                    d.pieces,
                                    d.pieces
                                        .iter()
                                        .map(|p| match *p {
                                            Cell::Face(f) => built.get_face(f).is_some(),
                                            _ => true,
                                        })
                                        .collect::<Vec<_>>(),
                                    d.removed.len()
                                ),
                                other => format!("{other:?}"),
                            });
                        capfate.push(format!(
                            "{k:?} z{:.0} rings{} alive={alive} fate={fate:?}",
                            z_of_plane(body, k).unwrap(),
                            body.get_face(k).unwrap().rings.len()
                        ));
                        if !alive && fate.is_none() {
                            self.findings.push(format!("{tag}: source cap {k:?} died with no fate"));
                        }
                        if let Some((_, Fate::Divided(d))) =
                            fates.iter().find(|(cell, _)| *cell == Cell::Face(k))
                        {
                            for p in &d.pieces {
                                if let Cell::Face(f) = p {
                                    if built.get_face(*f).is_none() {
                                        self.findings.push(format!("{tag}: cap {k:?} piece {f:?} dead"));
                                    }
                                    if bands.iter().any(|(b, _)| b == f) {
                                        self.findings.push(format!("{tag}: cap {k:?} piece {f:?} is a band"));
                                    }
                                    if z_of_plane(&built, *f) != z_of_plane(body, k) {
                                        self.findings.push(format!("{tag}: cap {k:?} piece {f:?} is not on its plane"));
                                    }
                                }
                            }
                        }
                    }
                }
                eprintln!(
                    "RR4 {tag}: BUILT dV={dv:.12} want={want:?} caprings {}->{} records {}->{}\nRR4    sig {sig}\nRR4    caps {capfate:#?}\nRR4    new anomalies {new_anoms:?}",
                    rings.0,
                    rings.1,
                    body.records().len(),
                    built.records().len()
                );
                if let Some(w) = want
                    && !close(dv, w)
                {
                    self.findings.push(format!("{tag}: dV {dv} want {w}"));
                }
                if let Some(w) = want_rings
                    && rings.1 != w
                {
                    self.findings.push(format!("{tag}: cap rings {} want {w}", rings.1));
                }
                if !new_anoms.is_empty() {
                    self.findings.push(format!("{tag}: anomalies {new_anoms:?}"));
                }
                let (s0, s1) = (body.solids().count(), built.solids().count());
                if !(s1 + 1 == s0 || (s0 == 1 && s1 == 1)) {
                    self.findings.push(format!("{tag}: solids {}", built.solids().count()));
                }
                if built.records().len() + 3 != body.records().len() {
                    self.findings.push(format!("{tag}: records {}->{}", body.records().len(), built.records().len()));
                }
                Some((built, sig))
            }
        }
    }

    /// Both union orders: same signature.
    fn both_orders(
        &mut self,
        tag: &str,
        a: &AtRestBody<f64>,
        b: &AtRestBody<f64>,
        r: f64,
        want: Option<f64>,
        want_rings: Option<usize>,
    ) {
        let mut sigs = Vec::new();
        for (o, body) in [("ab", try_union(a, b)), ("ba", try_union(b, a))] {
            let Some(body) = body else {
                eprintln!("RR4 {tag} {o}: union refused");
                continue;
            };
            let lcs = line_contacts(&body);
            eprintln!("RR4 {tag} {o}: {} line contacts; source sig {}", lcs.len(), signature(&body));
            let [c] = lcs[..] else {
                self.findings.push(format!("{tag} {o}: {} line contacts", lcs.len()));
                continue;
            };
            sigs.push(self.run(&format!("{tag} {o}"), &body, c, r, want, want_rings).map(|x| x.1));
        }
        if sigs.len() == 2 && sigs[0] != sigs[1] {
            self.findings.push(format!("{tag}: the two operand orders differ: {:?} vs {:?}", sigs[0], sigs[1]));
        }
    }

    fn done(self, tag: &str) {
        eprintln!("RR4-FINDINGS {tag} ({}):", self.findings.len());
        for f in &self.findings {
            eprintln!("RR4-FINDING {tag}: {f}");
        }
        assert!(self.findings.is_empty(), "{tag}: {:#?}", self.findings);
    }
}

/// L1: several rings on both caps, rod on a plate; a ring near the touch.
#[test]
fn rr4_l1_many_rings_on_both_caps_rod_on_plate() {
    let mut p = Probe { findings: Vec::new() };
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
        p.both_orders(&format!("L1 seam={seam}"), &plate, &rod, 0.2, Some(2.0 * rod_horn(0.2)), Some(14));
    }
    p.done("L1");
}

/// L2: a bridge chord through another ring's own vertices (collinear lumens), two pipes.
#[test]
fn rr4_l2_collinear_lumens_two_pipes() {
    let mut p = Probe { findings: Vec::new() };
    for seam in [PI / 2.0, 0.3] {
        let pipe = |cx: f64| {
            slab(vec![
                circle((cx, 0.0), 1.0, seam),
                circle((cx, 0.5), 0.2, PI / 2.0),
                circle((cx, -0.3), 0.2, PI / 2.0),
                circle((cx, -0.75), 0.1, PI / 2.0),
            ])
        };
        let (a, b) = (pipe(0.0), pipe(2.0));
        p.both_orders(&format!("L2 seam={seam:.2}"), &a, &b, 0.05, Some(2.0 * tube_horn(0.05)), Some(12));
    }
    p.done("L2");
}

/// L3: a non-convex die (a U channel, wide) whose bridge chords cross the
/// channel's void and the rod's cap; rings on both.
#[test]
fn rr4_l3_nonconvex_die_chord_across_the_other_cap() {
    let mut p = Probe { findings: Vec::new() };
    for seam in [0.3, PI / 2.0] {
        let ch = slab(vec![
            poly(&[
                (-2.5, -1.0),
                (2.5, -1.0),
                (2.5, 3.0),
                (1.5, 3.0),
                (1.5, 0.0),
                (-1.5, 0.0),
                (-1.5, 3.0),
                (-2.5, 3.0),
            ]),
            circle((-2.0, 2.0), 0.3, 0.0),
            circle((2.0, 2.0), 0.3, 0.0),
            circle((2.0, 1.0), 0.3, PI / 2.0),
        ]);
        let rod = slab(vec![circle((0.0, 1.0), 1.0, seam), circle((0.0, 1.0), 0.4, 0.0)]);
        p.both_orders(&format!("L3 seam={seam:.2}"), &ch, &rod, 0.2, Some(2.0 * rod_horn(0.2)), Some(8));
    }
    p.done("L3");
}

/// L4: a bore whose plate holds other pockets, and a rod with lumens in it.
#[test]
fn rr4_l4_lumened_rod_in_a_pocketed_bore() {
    let mut p = Probe { findings: Vec::new() };
    let block = |pockets: bool| {
        let mut loops = vec![rect(-2.0, -2.0, 2.0, 2.0), circle((0.0, 0.0), 1.0, PI / 2.0)];
        if pockets {
            loops.push(circle((1.5, 1.5), 0.2, 0.0));
            loops.push(circle((-1.5, -1.5), 0.2, 0.0));
            loops.push(rect(1.3, -0.3, 1.7, 0.3));
        }
        slab(loops)
    };
    // solid rod, pocketed block (keep holds several rings, the touch on one)
    let rod = slab(vec![circle((0.5, 0.0), 0.5, 0.5)]);
    p.both_orders("L4 solid rod, pocketed block", &block(true), &rod, 0.05, Some(2.0 * bore_horn(0.05)), Some(8));
    // lumened rods (the filed FaceClearance row says a hollow rod refuses)
    for (name, lumens) in [
        ("two small lumens far", vec![circle((0.2, 0.2), 0.08, 0.0), circle((0.2, -0.2), 0.08, 0.0)]),
        ("one tiny lumen centre", vec![circle((0.5, 0.0), 0.05, 0.0)]),
        ("concentric big", vec![circle((0.5, 0.0), 0.3, 0.0)]),
    ] {
        let n = lumens.len();
        let mut loops = vec![circle((0.5, 0.0), 0.5, 0.5)];
        loops.extend(lumens);
        let rod = slab(loops);
        p.both_orders(&format!("L4 {name}, plain block"), &block(false), &rod, 0.05, Some(2.0 * bore_horn(0.05)), Some(2 * (1 + n)));
        p.both_orders(&format!("L4 {name}, pocketed block"), &block(true), &rod, 0.05, Some(2.0 * bore_horn(0.05)), Some(2 * (4 + n)));
    }
    p.done("L4");
}

/// L5: the cap-ring fusion (a self-touching cap) with lumens: bridged pipes.
#[test]
fn rr4_l5_bridged_pipes_self_touching_cap_with_rings() {
    let mut p = Probe { findings: Vec::new() };
    for (name, la, lb, pocket) in [
        ("plain", false, false, false),
        ("lumen a", true, false, false),
        ("lumen b", false, true, false),
        ("lumens both", true, true, false),
        ("lumens both + pocket in the bridge", true, true, true),
    ] {
        for bridge_above in [true, false] {
            let mut al = vec![circle((0.0, 0.0), 1.0, PI / 2.0)];
            if la {
                al.push(circle((-0.2, 0.0), 0.3, 0.3));
            }
            let mut bl = vec![circle((2.0, 0.0), 1.0, PI / 2.0)];
            if lb {
                bl.push(circle((2.2, 0.0), 0.3, 0.3));
            }
            let (y0, y1) = if bridge_above { (0.5, 1.5) } else { (-1.5, -0.5) };
            let mut kl = vec![rect(-0.5, y0, 2.5, y1)];
            if pocket {
                kl.push(circle((1.0, (y0 + y1) / 2.0 + 0.2 * (y1 - y0)), 0.1, 0.0));
            }
            let (a, b, k) = (slab(al), slab(bl), slab(kl));
            let nr = usize::from(la) + usize::from(lb) + usize::from(pocket);
            let tag = format!("L5 {name} above={bridge_above}");
            let orders: Vec<(&str, Option<AtRestBody<f64>>)> = vec![
                ("(a+b)+k", try_union(&a, &b).and_then(|x| try_union(&x, &k))),
                ("k+(b+a)", try_union(&b, &a).and_then(|x| try_union(&k, &x))),
                ("(a+k)+b", try_union(&a, &k).and_then(|x| try_union(&x, &b))),
                ("b+(k+a)", try_union(&k, &a).and_then(|x| try_union(&b, &x))),
            ];
            let mut sigs = Vec::new();
            for (o, body) in orders {
                let Some(body) = body else {
                    eprintln!("RR4 {tag} {o}: union refused");
                    continue;
                };
                let lcs = line_contacts(&body);
                let [c] = lcs[..] else {
                    eprintln!("RR4 {tag} {o}: {} line contacts", lcs.len());
                    continue;
                };
                eprintln!("RR4 {tag} {o}: source sig {}", signature(&body));
                sigs.push(
                    p.run(&format!("{tag} {o}"), &body, c, 0.05, Some(2.0 * tube_horn(0.05)), Some(2 * (nr + 1)))
                        .map(|x| x.1),
                );
            }
            sigs.dedup();
            if sigs.len() > 1 {
                p.findings.push(format!("{tag}: orders differ {sigs:#?}"));
            }
        }
    }
    p.done("L5");
}

/// L6: chains on caps another contact's fuse already ringed, with lumens:
/// three pipes in a row (seams off), a lumened rod in a channel in every order.
#[test]
fn rr4_l6_chains_over_ringed_caps() {
    let mut p = Probe { findings: Vec::new() };
    let pipe = |cx: f64, cy: f64, seam: f64| {
        slab(vec![circle((cx, cy), 1.0, seam), circle((cx, cy + 0.2), 0.3, 0.0), circle((cx, cy - 0.5), 0.15, 0.0)])
    };
    // three pipes in a row
    let (a, b, c) = (pipe(0.0, 0.0, PI / 2.0), pipe(2.0, 0.0, PI / 2.0), pipe(4.0, 0.0, PI / 2.0));
    for (name, body) in [
        ("(a+b)+c", try_union(&a, &b).and_then(|x| try_union(&x, &c))),
        ("c+(b+a)", try_union(&b, &a).and_then(|x| try_union(&c, &x))),
        ("(a+c)+b", try_union(&a, &c).and_then(|x| try_union(&x, &b))),
    ] {
        let Some(body) = body else { continue };
        for order in [[0usize, 0], [1, 0]] {
            let mut cur = body.clone();
            for (step, &pick) in order.iter().enumerate() {
                let lcs = line_contacts(&cur);
                if lcs.is_empty() {
                    p.findings.push(format!("L6 row {name} {order:?} step {step}: no contact left"));
                    break;
                }
                let k = lcs[pick % lcs.len()];
                let Some((next, _)) = p.run(&format!("L6 row {name} {order:?} step {step}"), &cur, k, 0.05, Some(2.0 * tube_horn(0.05)), Some(12)) else {
                    p.findings.push(format!("L6 row {name} {order:?} step {step}: did not build"));
                    break;
                };
                cur = next;
            }
        }
    }
    // lumened rod in a pocketed channel, all orders
    let ch = slab(vec![
        poly(&[(-2.0, -1.0), (2.0, -1.0), (2.0, 3.0), (1.0, 3.0), (1.0, 0.0), (-1.0, 0.0), (-1.0, 3.0), (-2.0, 3.0)]),
        circle((-1.5, 2.0), 0.3, 0.0),
        circle((1.5, 2.0), 0.3, 0.0),
        circle((0.0, -0.5), 0.3, 0.0),
    ]);
    let rod = slab(vec![circle((0.0, 1.0), 1.0, 0.5), circle((0.0, 1.0), 0.4, 0.0)]);
    for (name, body) in [("ch+rod", try_union(&ch, &rod)), ("rod+ch", try_union(&rod, &ch))] {
        let Some(body) = body else { continue };
        let mut finals = Vec::new();
        for order in [[0usize, 0, 0], [0, 1, 0], [1, 0, 0], [1, 1, 0], [2, 0, 0], [2, 1, 0]] {
            let mut cur = body.clone();
            let mut sig = None;
            for (step, &pick) in order.iter().enumerate() {
                let lcs = line_contacts(&cur);
                if lcs.is_empty() {
                    p.findings.push(format!("L6 channel {name} {order:?} step {step}: no contact left"));
                    break;
                }
                let k = lcs[pick % lcs.len()];
                let Some((next, s)) = p.run(&format!("L6 channel {name} {order:?} step {step}"), &cur, k, 0.1, Some(2.0 * rod_horn(0.1)), None) else {
                    p.findings.push(format!("L6 channel {name} {order:?} step {step}: did not build"));
                    sig = None;
                    break;
                };
                cur = next;
                sig = Some(s);
            }
            finals.push(sig);
        }
        finals.dedup();
        if finals.len() > 1 {
            p.findings.push(format!("L6 channel {name}: final signatures differ across orders: {finals:#?}"));
        }
    }
    p.done("L6");
}

/// L7: a ring hard by the touch and by a foot: lumens a hair inside the wall.
#[test]
fn rr4_l7_a_ring_near_the_touch() {
    let mut p = Probe { findings: Vec::new() };
    for gap in [0.2, 0.05, 0.01, 1e-3] {
        // rod on plate; the rod's lumen `gap` above the touch, the plate's pocket `gap` below it
        let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0), circle((0.0, -gap - 0.2), 0.2, 0.3)]);
        let rod = slab(vec![circle((0.0, 1.0), 1.0, 0.3), circle((0.0, gap + 0.2), 0.2, 0.3)]);
        p.both_orders(&format!("L7 gap={gap}"), &plate, &rod, 0.2, Some(2.0 * rod_horn(0.2)), Some(4));
    }
    p.done("L7");
}

/// L8: isolate the `Caps` refusal of a row unioned c+(b+a): plain rods and
/// lumened pipes, every association.
#[test]
fn rr4_l8_row_union_orders_and_caps() {
    let mut p = Probe { findings: Vec::new() };
    for lumen in [false, true] {
        let piece = |cx: f64| {
            let mut l = vec![circle((cx, 0.0), 1.0, PI / 2.0)];
            if lumen {
                l.push(circle((cx, 0.2), 0.3, 0.0));
            }
            slab(l)
        };
        let (a, b, c) = (piece(0.0), piece(2.0), piece(4.0));
        let orders: Vec<(&str, Option<AtRestBody<f64>>)> = vec![
            ("(a+b)+c", try_union(&a, &b).and_then(|x| try_union(&x, &c))),
            ("c+(a+b)", try_union(&a, &b).and_then(|x| try_union(&c, &x))),
            ("c+(b+a)", try_union(&b, &a).and_then(|x| try_union(&c, &x))),
            ("(b+a)+c", try_union(&b, &a).and_then(|x| try_union(&x, &c))),
            ("a+(b+c)", try_union(&b, &c).and_then(|x| try_union(&a, &x))),
            ("a+(c+b)", try_union(&c, &b).and_then(|x| try_union(&a, &x))),
            ("(c+b)+a", try_union(&c, &b).and_then(|x| try_union(&x, &a))),
            ("(a+c)+b", try_union(&a, &c).and_then(|x| try_union(&x, &b))),
            ("b+(a+c)", try_union(&a, &c).and_then(|x| try_union(&b, &x))),
        ];
        for (name, body) in orders {
            let Some(body) = body else {
                eprintln!("RR4 L8 lumen={lumen} {name}: union refused");
                continue;
            };
            // surface keys of the z-caps
            let mut keys: Vec<String> = body
                .faces()
                .filter(|(k, _)| z_of_plane(&body, *k).is_some())
                .map(|(k, f)| format!("{k:?}:z{:.0}:{:?}:{}", z_of_plane(&body, k).unwrap(), f.surface, loop_desc(&body, f.outer)))
                .collect();
            keys.sort();
            eprintln!("RR4 L8 lumen={lumen} {name}: caps {keys:?}");
            for c in line_contacts(&body) {
                let d = describe(&body, c);
                match fillet_edges(&body, &[Meet::Contact(c)], 0.05, tol()) {
                    Ok(_) => eprintln!("RR4 L8 lumen={lumen} {name} [{d}]: BUILT"),
                    Err(e) => {
                        let v = variant(&e.error);
                        eprintln!("RR4 L8 lumen={lumen} {name} [{d}]: REFUSED {v}");
                        p.findings.push(format!("lumen={lumen} {name} [{d}]: {v}"));
                    }
                }
            }
        }
    }
    p.done("L8");
}

/// L9: a touch on a ring an earlier fuse carried across (a rod inside a
/// pipe that lies on a plate), and lumened rods sharing one pocketed bore.
#[test]
fn rr4_l9_a_touch_on_a_carried_ring() {
    let mut p = Probe { findings: Vec::new() };
    let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0), circle((1.5, -0.5), 0.2, 0.0)]);
    // pipe R1 at (0,1), lumen r0.5 at (0,1.2) (top wall 0.3, bottom wall 0.7); rod r0.25 in the lumen touching its top at (0,1.7)
    let pipe = slab(vec![circle((0.0, 1.0), 1.0, 0.3), circle((0.0, 1.2), 0.5, 0.3)]);
    let rod = slab(vec![circle((0.0, 1.45), 0.25, 0.3)]);
    let bodies: Vec<(&str, Option<AtRestBody<f64>>)> = vec![
        ("(plate+pipe)+rod", try_union(&plate, &pipe).and_then(|x| try_union(&x, &rod))),
        ("rod+(pipe+plate)", try_union(&pipe, &plate).and_then(|x| try_union(&rod, &x))),
        ("(rod+pipe)+plate", try_union(&rod, &pipe).and_then(|x| try_union(&x, &plate))),
        ("plate+(pipe+rod)", try_union(&pipe, &rod).and_then(|x| try_union(&plate, &x))),
    ];
    for (name, body) in bodies {
        let Some(body) = body else {
            eprintln!("RR4 L9 {name}: union refused");
            continue;
        };
        let n = line_contacts(&body).len();
        eprintln!("RR4 L9 {name}: {n} line contacts: {:?}", line_contacts(&body).iter().map(|c| describe(&body, *c)).collect::<Vec<_>>());
        let mut finals = Vec::new();
        for order in [[0usize, 0], [1, 0]] {
            let mut cur = body.clone();
            let mut sig = None;
            for (step, &pick) in order.iter().enumerate() {
                let lcs = line_contacts(&cur);
                if lcs.is_empty() {
                    break;
                }
                let k = lcs[pick % lcs.len()];
                let d = describe(&cur, k);
                let Some((next, s)) = p.run(&format!("L9 {name} {order:?} step {step} [{d}]"), &cur, k, 0.05, None, Some(4)) else {
                    sig = None;
                    break;
                };
                if step == 0 && next.solids().count() == 2 {
                    p.findings.retain(|f| !f.contains(&format!("L9 {name} {order:?} step 0")) || !f.contains("solids 2"));
                }
                cur = next;
                sig = Some(s.replace("-0.000", "0.000"));
            }
            finals.push(sig);
        }
        finals.dedup();
        if finals.len() > 1 {
            p.findings.push(format!("L9 {name}: finals differ {finals:#?}"));
        }
    }
    // two lumened rods in one pocketed bore: each bore contact, then the other
    let block = slab(vec![
        rect(-2.0, -2.0, 2.0, 2.0),
        circle((0.0, 0.0), 1.0, PI / 2.0),
        circle((1.5, 1.5), 0.2, 0.0),
    ]);
    let r0 = slab(vec![circle((0.5, 0.0), 0.5, 0.3), circle((0.2, 0.2), 0.08, 0.0)]);
    let r1 = slab(vec![circle((-0.5, 0.0), 0.5, 0.3), circle((-0.2, -0.2), 0.08, 0.0)]);
    for (name, body) in [
        ("(block+r0)+r1", try_union(&block, &r0).and_then(|x| try_union(&x, &r1))),
        ("r1+(r0+block)", try_union(&r0, &block).and_then(|x| try_union(&r1, &x))),
        ("(r0+r1)+block", try_union(&r0, &r1).and_then(|x| try_union(&x, &block))),
    ] {
        let Some(body) = body else {
            eprintln!("RR4 L9 bore {name}: union refused");
            continue;
        };
        let bores: Vec<Contact> = line_contacts(&body).into_iter().filter(|c| describe(&body, *c).contains("r1.00")).collect();
        eprintln!("RR4 L9 bore {name}: {} bore contacts of {}", bores.len(), line_contacts(&body).len());
        for (i, &first) in bores.iter().enumerate() {
            let Some((one, _)) = p.run(&format!("L9 bore {name} first={i}"), &body, first, 0.05, Some(2.0 * bore_horn(0.05)), None) else {
                continue;
            };
            p.findings.retain(|f| !(f.contains(&format!("L9 bore {name} first={i}:")) && f.contains("solids 2")));
            let Some(next) = line_contacts(&one).into_iter().find(|c| describe(&one, *c).contains("r1.00")) else {
                p.findings.push(format!("L9 bore {name} first={i}: no second bore contact"));
                continue;
            };
            p.run(&format!("L9 bore {name} first={i}, then the other"), &one, next, 0.05, Some(2.0 * bore_horn(0.05)), Some(8));
        }
    }
    p.done("L9");
}

fn try_slab_h(loops: Vec<ProfileLoop<f64>>, h: f64) -> Option<AtRestBody<f64>> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| slab_h(loops, h))).ok()
}

/// L10: a lumen a hair inside the dying cap's rim, at the rim's own seam
/// vertices (a bridge chord of length `d`), and the L1 layout at two scales.
#[test]
fn rr4_l10_a_short_bridge_and_scales() {
    let mut p = Probe { findings: Vec::new() };
    for d in [1e-2, 1e-4, 1e-6, 1e-7, 3e-8, 1e-8, 3e-9] {
        for seam in [PI / 2.0, 2.0] {
            let (s, k) = seam.sin_cos();
            let near = |c: (f64, f64), sign: f64| {
                // a lumen r 0.2 whose seam vertex stands `d` inside the rim's seam vertex
                let m = sign * (1.0 - d - 0.2);
                circle((c.0 + m * k, c.1 + m * s), 0.2, seam)
            };
            let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
            let Some(pipe) = try_slab_h(vec![circle((0.0, 1.0), 1.0, seam), near((0.0, 1.0), 1.0), near((0.0, 1.0), -1.0)], 1.0) else {
                eprintln!("RR4 L10 d={d:e} seam={seam}: the pipe does not construct");
                continue;
            };
            p.both_orders(&format!("L10 thin d={d:e} seam={seam:.2} on plate"), &plate, &pipe, 0.2, Some(2.0 * rod_horn(0.2)), Some(4));
            let Some(pipe2) = try_slab_h(vec![circle((2.0, 0.0), 1.0, seam), near((2.0, 0.0), 1.0), near((2.0, 0.0), -1.0)], 1.0) else {
                continue;
            };
            let Some(pipe1) = try_slab_h(vec![circle((0.0, 0.0), 1.0, seam), near((0.0, 0.0), 1.0), near((0.0, 0.0), -1.0)], 1.0) else {
                continue;
            };
            p.both_orders(&format!("L10 thin d={d:e} seam={seam:.2} two pipes"), &pipe1, &pipe2, 0.05, Some(2.0 * tube_horn(0.05)), Some(8));
        }
    }
    for sc in [1e-4, 1e3] {
        let sr = |x0: f64, y0: f64, x1: f64, y1: f64| rect(x0 * sc, y0 * sc, x1 * sc, y1 * sc);
        let scirc = |c: (f64, f64), r: f64, seam: f64| circle((c.0 * sc, c.1 * sc), r * sc, seam);
        let plate = try_slab_h(
            vec![
                sr(-2.0, -1.0, 8.0, 0.0),
                scirc((2.0, -0.5), 0.4, 0.0),
                scirc((4.0, -0.5), 0.4, 0.0),
                scirc((6.0, -0.5), 0.4, 0.0),
            ],
            sc,
        );
        let rod = try_slab_h(vec![scirc((0.0, 1.0), 1.0, 0.3), scirc((0.0, 1.4), 0.3, PI / 2.0), scirc((0.5, 0.9), 0.15, 0.0)], sc);
        let (Some(plate), Some(rod)) = (plate, rod) else {
            eprintln!("RR4 L10 scale {sc:e}: does not construct");
            continue;
        };
        p.both_orders(&format!("L10 scale {sc:e}"), &plate, &rod, 0.2 * sc, None, Some(10));
    }
    p.done("L10");
}

/// L11: three mutual touches with rings everywhere (two lumened rods kissing
/// on a pocketed plate), every first pick; a Held contact is passed over.
#[test]
fn rr4_l11_three_mutual_touches_with_rings() {
    let mut p = Probe { findings: Vec::new() };
    for seam in [0.3, PI / 2.0, 2.5] {
        let plate = slab(vec![rect(-3.0, -1.0, 5.0, 0.0), circle((1.0, -0.5), 0.3, 0.0), circle((-2.0, -0.5), 0.3, 0.0)]);
        let ra = slab(vec![circle((0.0, 1.0), 1.0, seam), circle((-0.2, 1.2), 0.3, 0.0)]);
        let rb = slab(vec![circle((2.0, 1.0), 1.0, seam), circle((2.2, 1.2), 0.3, 0.0), circle((2.0, 0.5), 0.1, 0.0)]);
        for (name, body) in [
            ("(plate+a)+b", try_union(&plate, &ra).and_then(|x| try_union(&x, &rb))),
            ("(a+b)+plate", try_union(&ra, &rb).and_then(|x| try_union(&x, &plate))),
            ("(b+plate)+a", try_union(&rb, &plate).and_then(|x| try_union(&x, &ra))),
        ] {
            let Some(body) = body else {
                eprintln!("RR4 L11 seam={seam} {name}: union refused");
                continue;
            };
            let n0 = line_contacts(&body).len();
            let mut finals = Vec::new();
            for first in 0..n0 {
                let mut cur = body.clone();
                let (mut pick, mut held, mut step) = (first, 0, 0);
                loop {
                    let lcs = line_contacts(&cur);
                    if lcs.is_empty() {
                        break;
                    }
                    if held == lcs.len() {
                        p.findings.push(format!("L11 seam={seam} {name} first={first}: every contact left refuses"));
                        break;
                    }
                    let c = lcs[pick % lcs.len()];
                    let tag = format!("L11 seam={seam:.2} {name} first={first} step={step} [{}]", describe(&cur, c));
                    match p.run(&tag, &cur, c, 0.05, None, None) {
                        Some((b, _)) => {
                            cur = b;
                            pick = 0;
                            held = 0;
                        }
                        None => {
                            pick += 1;
                            held += 1;
                        }
                    }
                    step += 1;
                    if step > 12 {
                        break;
                    }
                }
                finals.push(format!("{} | vol {:.9}", signature(&cur), volume("final", &cur)));
            }
            eprintln!("RR4 L11 seam={seam:.2} {name}: finals {finals:#?}");
            finals.dedup();
            if finals.len() > 1 {
                p.findings.push(format!("L11 seam={seam} {name}: finals differ {finals:#?}"));
            }
        }
    }
    p.done("L11");
}
