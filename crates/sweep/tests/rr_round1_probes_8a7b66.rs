//! Review probes for the line-contact blend (PR 8994's frozen head).
//! Each probe reports what the door does with a contact geometry the
//! unit's own pins do not exercise.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use geom::Surface;
use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use sweep::blend::{Meet, chamfer_edges, fillet_edges};
use sweep::test_support::{corners, extruded, finished, sketch_at};
use topo::{AtRestBody, BooleanResult, Cell, Contact, ContactKind, EdgeKey};

fn tol() -> Tol {
    Tol::witness()
}

fn slab_z(loops: Vec<ProfileLoop<f64>>, z0: f64, h: f64) -> AtRestBody<f64> {
    let plane = if z0 == 0.0 {
        SketchPlane::xy()
    } else {
        sketch_at(z0)
    };
    finished("a slab", extruded(plane, loops, h, tol()), tol())
}

fn slab(loops: Vec<ProfileLoop<f64>>) -> AtRestBody<f64> {
    slab_z(loops, 0.0, 1.0)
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

fn xy_of_edge(body: &AtRestBody<f64>, e: EdgeKey) -> [(f64, f64, f64); 2] {
    let (v0, v1) = body.edge_vertices(e).unwrap();
    let p = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    [(p(v0).x, p(v0).y, p(v0).z), (p(v1).x, p(v1).y, p(v1).z)]
}

/// Every record whose cells are no vertex and whose edge cells run in z.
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
                    let [a, b] = xy_of_edge(body, e);
                    (a.2 - b.2).abs() > 0.5
                }
                Cell::Face(_) => true,
                Cell::Vertex(_) => false,
            })
        })
        .collect()
}

/// The line contact whose cells are each an edge through `touch`, a
/// cylinder about one of `centres`, or a plane.
fn contact_at(body: &AtRestBody<f64>, touch: (f64, f64), centres: &[(f64, f64)]) -> Contact {
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1) < 1e-6;
    let found: Vec<Contact> = line_contacts(body)
        .into_iter()
        .filter(|c| {
            c.cells().iter().all(|cell| match *cell {
                Cell::Edge(e) => {
                    let [a, _] = xy_of_edge(body, e);
                    near((a.0, a.1), touch)
                }
                Cell::Face(f) => match body.face_surface(f) {
                    Ok(Surface::Cylinder { frame, .. }) => {
                        let o = frame.origin();
                        centres.iter().any(|c| near((o.x, o.y), *c))
                    }
                    Ok(Surface::Plane { .. }) => true,
                    _ => false,
                },
                Cell::Vertex(_) => false,
            })
        })
        .collect();
    let [c] = found[..] else {
        panic!("one contact at {touch:?}, found {found:?}");
    };
    c
}

fn census(body: &AtRestBody<f64>) -> (usize, usize, usize, usize, usize) {
    (
        body.solids().count(),
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
        body.records().len(),
    )
}

/// The fillet's outcome, as a line of report and the result.
fn try_fillet(
    what: &str,
    operand: &AtRestBody<f64>,
    meets: &[Meet],
    r: f64,
) -> Option<(AtRestBody<f64>, f64)> {
    match fillet_edges(operand, meets, r, tol()) {
        Err(e) => {
            eprintln!("PROBE {what} r={r}: REFUSED {:?}", e.error);
            None
        }
        Ok(out) => {
            let nb = out.blend_faces.len();
            let body = finished(what, out.body, tol());
            let dv = volume(what, &body) - volume(what, operand);
            eprintln!(
                "PROBE {what} r={r}: BUILT bands={nb} dV={dv:.12} census(solids,faces,edges,verts,records) {:?} -> {:?}",
                census(operand),
                census(&body)
            );
            Some((body, dv))
        }
    }
}

/// One horn between circle 1 (centre `c1`, radius `r1`, material inside)
/// and circle 2 (centre `c2`, radius `r2`; `bore` puts its material
/// outside), touching at `t`, filled by a ball of radius `r` on the +y
/// side: by the shoelace over the three sampled arcs.
fn horn(
    c1: (f64, f64),
    r1: f64,
    c2: (f64, f64),
    r2: f64,
    bore: bool,
    t: (f64, f64),
    r: f64,
) -> f64 {
    let (d1, d2) = (r1 + r, if bore { r2 - r } else { r2 + r });
    let (dx, dy) = (c2.0 - c1.0, c2.1 - c1.1);
    let d = dx.hypot(dy);
    let a = (d1 * d1 - d2 * d2 + d * d) / (2.0 * d);
    let h = (d1 * d1 - a * a).sqrt();
    let (ux, uy) = (dx / d, dy / d);
    let mut c = (c1.0 + a * ux - h * uy, c1.1 + a * uy + h * ux);
    if c.1 < t.1 {
        c = (c1.0 + a * ux + h * uy, c1.1 + a * uy - h * ux);
    }
    let unit = |p: (f64, f64), q: (f64, f64)| {
        let n = (q.0 - p.0).hypot(q.1 - p.1);
        ((q.0 - p.0) / n, (q.1 - p.1) / n)
    };
    let u1 = unit(c1, c);
    let f1 = (c1.0 + r1 * u1.0, c1.1 + r1 * u1.1);
    let u2 = unit(c2, c);
    let f2 = (c2.0 + r2 * u2.0, c2.1 + r2 * u2.1);
    let arc = |o: (f64, f64), rad: f64, p: (f64, f64), q: (f64, f64)| {
        let a0 = (p.1 - o.1).atan2(p.0 - o.0);
        let mut da = (q.1 - o.1).atan2(q.0 - o.0) - a0;
        while da > PI {
            da -= 2.0 * PI;
        }
        while da <= -PI {
            da += 2.0 * PI;
        }
        let n = 40000;
        (0..n)
            .map(|i| {
                let a = a0 + da * (i as f64) / (n as f64);
                (o.0 + rad * a.cos(), o.1 + rad * a.sin())
            })
            .collect::<Vec<_>>()
    };
    let mut pts = arc(c1, r1, t, f1);
    pts.extend(arc(c, r, f1, f2));
    pts.extend(arc(c2, r2, f2, t));
    let mut twice = 0.0;
    for i in 0..pts.len() {
        let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
        twice += p.0 * q.1 - q.0 * p.1;
    }
    (twice / 2.0).abs()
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

#[test]
fn p00_horn_oracle_agrees_with_the_closed_form() {
    let got = horn((0.0, 0.0), 1.0, (2.0, 0.0), 1.0, false, (1.0, 0.0), 0.3);
    eprintln!("PROBE oracle: numeric {got} closed {}", tube_horn(0.3));
    assert!((got - tube_horn(0.3)).abs() < 1e-7);
}

#[test]
fn p01_mixed_seams() {
    let a = slab(vec![circle((0.0, 0.0), 1.0, 0.0)]);
    let b = slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
    let kiss = union("mixed", &a, &b);
    let c = contact_at(&kiss, (1.0, 0.0), &[(0.0, 0.0), (2.0, 0.0)]);
    eprintln!(
        "PROBE mixed seams: contact {:?}; want dV {}",
        c.kind(),
        2.0 * tube_horn(0.2)
    );
    try_fillet("mixed seams a-on b-off", &kiss, &[Meet::Contact(c)], 0.2);
    let kiss2 = union("mixed2", &b.clone(), &a);
    let c2 = contact_at(&kiss2, (1.0, 0.0), &[(0.0, 0.0), (2.0, 0.0)]);
    try_fillet(
        "mixed seams, operands swapped",
        &kiss2,
        &[Meet::Contact(c2)],
        0.2,
    );
}

#[test]
fn p02_unequal_radii() {
    for seam in [0.0, PI / 2.0] {
        let a = slab(vec![circle((0.0, 0.0), 1.0, seam)]);
        let b = slab(vec![circle((1.5, 0.0), 0.5, seam)]);
        let kiss = union("unequal", &a, &b);
        let c = contact_at(&kiss, (1.0, 0.0), &[(0.0, 0.0), (1.5, 0.0)]);
        let want = 2.0 * horn((0.0, 0.0), 1.0, (1.5, 0.0), 0.5, false, (1.0, 0.0), 0.2);
        eprintln!("PROBE unequal radii seam={seam}: want dV {want}");
        try_fillet("unequal radii", &kiss, &[Meet::Contact(c)], 0.2);
    }
}

#[test]
fn p03_rod_in_bore_builds() {
    for seam in [0.0, PI / 2.0] {
        let block = slab(vec![
            rect(-2.0, -2.0, 2.0, 2.0),
            circle((0.0, 0.0), 1.0, seam),
        ]);
        let rod = slab(vec![circle((0.5, 0.0), 0.5, seam)]);
        let inside = union("bore", &block, &rod);
        let c = contact_at(&inside, (1.0, 0.0), &[(0.0, 0.0), (0.5, 0.0)]);
        for r in [0.05, 0.2, 0.4] {
            let want = 2.0 * horn((0.5, 0.0), 0.5, (0.0, 0.0), 1.0, true, (1.0, 0.0), r);
            eprintln!("PROBE rod in bore seam={seam} r={r}: want dV {want}");
            try_fillet("rod in bore", &inside, &[Meet::Contact(c)], r);
        }
    }
}

#[test]
fn p04_bridged_ball_reaching_the_block() {
    for seam in [PI / 2.0, 0.0] {
        let a = slab(vec![circle((0.0, 0.0), 1.0, seam)]);
        let b = slab(vec![circle((2.0, 0.0), 1.0, seam)]);
        let block = slab(vec![rect(-0.5, 0.5, 2.5, 1.5)]);
        let bridged = union("bridged", &union("kiss", &a, &b), &block);
        eprintln!(
            "PROBE bridged seam={seam}: line contacts {:?}",
            line_contacts(&bridged)
        );
        let Some(&c) = line_contacts(&bridged).first() else {
            continue;
        };
        for r in [0.05, 0.15, 0.2, 0.3] {
            eprintln!(
                "PROBE bridged seam={seam} r={r}: want dV {} (feet under the block past r=0.1547)",
                2.0 * tube_horn(r)
            );
            try_fillet("bridged", &bridged, &[Meet::Contact(c)], r);
        }
    }
}

fn three() -> (AtRestBody<f64>, [(f64, f64); 3]) {
    let cs = [(0.0, 0.0), (2.0, 0.0), (1.0, 3f64.sqrt())];
    let t: Vec<_> = cs
        .iter()
        .map(|&c| slab(vec![circle(c, 1.0, PI / 2.0)]))
        .collect();
    (union("three", &union("two", &t[0], &t[1]), &t[2]), cs)
}

#[test]
fn p05_three_tubes_one_contact_ball_into_the_third() {
    let (body, cs) = three();
    eprintln!(
        "PROBE three tubes: census {:?} contacts {}",
        census(&body),
        line_contacts(&body).len()
    );
    let ab = contact_at(&body, (1.0, 0.0), &[cs[0], cs[1]]);
    for r in [0.05, 0.1, 0.2, 0.3] {
        eprintln!(
            "PROBE three tubes ab r={r}: want dV {} if clear; ball meets the third tube past r=0.1547",
            2.0 * tube_horn(r)
        );
        try_fillet("three tubes, contact ab", &body, &[Meet::Contact(ab)], r);
    }
}

#[test]
fn p06_three_tubes_all_contacts() {
    let (body, cs) = three();
    let mid = |a: (f64, f64), b: (f64, f64)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let ab = contact_at(&body, mid(cs[0], cs[1]), &[cs[0], cs[1]]);
    let bc = contact_at(&body, mid(cs[1], cs[2]), &[cs[1], cs[2]]);
    let ca = contact_at(&body, mid(cs[2], cs[0]), &[cs[2], cs[0]]);
    let r = 0.05;
    eprintln!("PROBE three tubes all: want dV {}", 6.0 * tube_horn(r));
    try_fillet(
        "three tubes, all three at once",
        &body,
        &[Meet::Contact(ab), Meet::Contact(bc), Meet::Contact(ca)],
        r,
    );
    try_fillet(
        "three tubes, two at once",
        &body,
        &[Meet::Contact(ab), Meet::Contact(bc)],
        r,
    );
    // One after another.
    let Some((one, _)) = try_fillet("three tubes seq 1", &body, &[Meet::Contact(ab)], r) else {
        return;
    };
    eprintln!(
        "PROBE seq after 1: contacts {:?}",
        line_contacts(&one).len()
    );
    let lc = line_contacts(&one);
    let Some(&c2) = lc.first() else { return };
    let Some((two, _)) = try_fillet("three tubes seq 2", &one, &[Meet::Contact(c2)], r) else {
        return;
    };
    let lc = line_contacts(&two);
    eprintln!("PROBE seq after 2: contacts {:?}", lc.len());
    let Some(&c3) = lc.first() else { return };
    try_fillet(
        "three tubes seq 3 (self-contact, arc-sided cap)",
        &two,
        &[Meet::Contact(c3)],
        r,
    );
}

#[test]
fn p07_two_rods_on_one_plate() {
    for (first, second) in [((0.0, 1.0), (4.0, 1.0)), ((4.0, 1.0), (0.0, 1.0))] {
        let plate = slab(vec![rect(-2.0, -1.0, 6.0, 0.0)]);
        let r1 = slab(vec![circle((0.0, 1.0), 1.0, 0.0)]);
        let r2 = slab(vec![circle((4.0, 1.0), 1.0, 0.0)]);
        let body = union("rods", &union("rod1", &plate, &r1), &r2);
        eprintln!(
            "PROBE two rods: census {:?} line contacts {}",
            census(&body),
            line_contacts(&body).len()
        );
        let c1 = contact_at(&body, (first.0, 0.0), &[first]);
        let r = 0.2;
        let Some((one, _)) = try_fillet("two rods, first", &body, &[Meet::Contact(c1)], r) else {
            continue;
        };
        let lc = line_contacts(&one);
        eprintln!(
            "PROBE two rods after first ({first:?}): line contacts left {} (want 1); rows {:?}",
            lc.len(),
            one.records()
                .rows()
                .iter()
                .map(|r| r.record.kind())
                .collect::<Vec<_>>()
        );
        if let Some(&c2) = lc.first() {
            eprintln!(
                "PROBE two rods second {second:?}: want dV {}",
                2.0 * rod_horn(r)
            );
            try_fillet("two rods, second", &one, &[Meet::Contact(c2)], r);
        }
        let c2 = contact_at(&body, (second.0, 0.0), &[second]);
        eprintln!("PROBE two rods both: want dV {}", 4.0 * rod_horn(r));
        try_fillet(
            "two rods, both at once",
            &body,
            &[Meet::Contact(c1), Meet::Contact(c2)],
            r,
        );
    }
}

#[test]
fn p08_narrow_plate() {
    for seam in [0.0, -PI / 2.0] {
        let plate = slab(vec![rect(-0.5, -1.0, 0.5, 0.0)]);
        let rod = slab(vec![circle((0.0, 1.0), 1.0, seam)]);
        let on = union("narrow", &plate, &rod);
        let c = contact_at(&on, (0.0, 0.0), &[(0.0, 1.0)]);
        for r in [0.05_f64, 0.0624, 0.07, 0.2] {
            eprintln!(
                "PROBE narrow plate seam={seam} r={r}: feet at x=±{}; plate half-width 0.5; want dV {} if on the plate",
                2.0 * r.sqrt(),
                2.0 * rod_horn(r)
            );
            try_fillet("narrow plate", &on, &[Meet::Contact(c)], r);
        }
    }
}

#[test]
fn p09_contact_with_edges_in_one_request() {
    let a = slab(vec![circle((0.0, 0.0), 1.0, 0.0)]);
    let b = slab(vec![circle((2.0, 0.0), 1.0, 0.0)]);
    let kiss = union("kiss", &a, &b);
    let c = contact_at(&kiss, (1.0, 0.0), &[(0.0, 0.0), (2.0, 0.0)]);
    // The kiss seams, as edges, beside the contact.
    let seams: Vec<EdgeKey> = kiss
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let [p, q] = xy_of_edge(&kiss, e);
            (p.2 - q.2).abs() > 0.5 && (p.0 - 1.0).abs() < 1e-9 && p.1.abs() < 1e-9
        })
        .collect();
    eprintln!("PROBE mixed request: {} kiss seams", seams.len());
    let mut meets = vec![Meet::Contact(c)];
    meets.extend(seams.iter().map(|&e| Meet::Edge(e)));
    eprintln!(
        "PROBE contact + its seams: want dV {}",
        2.0 * tube_horn(0.1)
    );
    try_fillet("contact + its own kiss seams", &kiss, &meets, 0.1);
    // The top rim of tube a, beside the contact.
    let rims: Vec<EdgeKey> = kiss
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let [p, q] = xy_of_edge(&kiss, e);
            (p.2 - 1.0).abs() < 1e-9
                && (q.2 - 1.0).abs() < 1e-9
                && p.0 < 1.0 + 1e-9
                && q.0 < 1.0 + 1e-9
        })
        .collect();
    eprintln!(
        "PROBE mixed request: {} top rim edges of tube a",
        rims.len()
    );
    let mut meets = vec![Meet::Contact(c)];
    meets.extend(rims.iter().map(|&e| Meet::Edge(e)));
    try_fillet("contact + tube a's top rim", &kiss, &meets, 0.1);
    let only: Vec<Meet> = rims.iter().map(|&e| Meet::Edge(e)).collect();
    try_fillet("tube a's top rim alone", &kiss, &only, 0.1);
    // Twice.
    try_fillet(
        "the contact twice",
        &kiss,
        &[Meet::Contact(c), Meet::Contact(c)],
        0.1,
    );
    // Every other record of the body, one by one.
    for row in kiss.records().rows() {
        if row.record != c {
            eprintln!("PROBE other record {:?}", row.record.kind());
            try_fillet(
                "another record of the kiss",
                &kiss,
                &[Meet::Contact(row.record)],
                0.1,
            );
        }
    }
    match chamfer_edges(&kiss, &[Meet::Contact(c)], 0.1, tol()) {
        Ok(_) => eprintln!("PROBE chamfer at the kiss: BUILT"),
        Err(e) => eprintln!("PROBE chamfer at the kiss: REFUSED {:?}", e.error),
    }
    // A record of another body.
    let other = union(
        "kiss",
        &slab(vec![circle((0.0, 0.0), 1.0, PI / 2.0)]),
        &slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]),
    );
    let foreign = contact_at(&other, (1.0, 0.0), &[(0.0, 0.0), (2.0, 0.0)]);
    try_fillet(
        "a foreign body's contact",
        &kiss,
        &[Meet::Contact(foreign)],
        0.1,
    );
}

#[test]
fn p10_unequal_heights() {
    for seam in [0.0, PI / 2.0] {
        for (z0, h) in [(0.0, 2.0), (-0.5, 2.0), (0.5, 1.0), (0.25, 0.5)] {
            let a = slab(vec![circle((0.0, 0.0), 1.0, seam)]);
            let b = slab_z(vec![circle((2.0, 0.0), 1.0, seam)], z0, h);
            let kiss = union("heights", &a, &b);
            let lc = line_contacts(&kiss);
            eprintln!(
                "PROBE heights seam={seam} b over z=[{z0},{}]: {} line contacts, kinds {:?}",
                z0 + h,
                lc.len(),
                kiss.records()
                    .rows()
                    .iter()
                    .map(|r| r.record.kind())
                    .collect::<Vec<_>>()
            );
            for c in lc {
                try_fillet("unequal heights", &kiss, &[Meet::Contact(c)], 0.1);
            }
        }
    }
}

#[test]
fn p11_seam_inside_the_band() {
    // r = 0.05: the feet stand at ±17.75° (0.3098 rad) about each axis.
    let r = 0.05_f64;
    let alpha = (r * r + 2.0 * r).sqrt().atan();
    for seam in [0.2, alpha, 0.35, 1.0] {
        let a = slab(vec![circle((0.0, 0.0), 1.0, seam)]);
        let b = slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
        let kiss = union("seam", &a, &b);
        let c = contact_at(&kiss, (1.0, 0.0), &[(0.0, 0.0), (2.0, 0.0)]);
        eprintln!(
            "PROBE seam of tube a at {seam} rad (foot at {alpha}): want dV {}",
            2.0 * tube_horn(r)
        );
        try_fillet(
            "a seam inside or at the band's foot",
            &kiss,
            &[Meet::Contact(c)],
            r,
        );
    }
    // A big ball whose foot passes a far seam.
    let a = slab(vec![circle((0.0, 0.0), 1.0, PI / 3.0)]);
    let b = slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
    let kiss = union("seam", &a, &b);
    let c = contact_at(&kiss, (1.0, 0.0), &[(0.0, 0.0), (2.0, 0.0)]);
    for r in [0.3_f64, 2.0] {
        eprintln!(
            "PROBE seam at 60°, r={r}: foot at {}°; want dV {}",
            (r * r + 2.0 * r).sqrt().atan().to_degrees(),
            2.0 * tube_horn(r)
        );
        try_fillet("a far seam under a big ball", &kiss, &[Meet::Contact(c)], r);
    }
}

#[test]
fn p12_forms_agree() {
    let mut seen = Vec::new();
    for seam in [0.0, PI / 2.0, 1.0] {
        let a = slab(vec![circle((0.0, 0.0), 1.0, seam)]);
        let b = slab(vec![circle((2.0, 0.0), 1.0, seam)]);
        let kiss = union("forms", &a, &b);
        let c = contact_at(&kiss, (1.0, 0.0), &[(0.0, 0.0), (2.0, 0.0)]);
        if let Some((body, _)) = try_fillet("forms", &kiss, &[Meet::Contact(c)], 0.1) {
            seen.push((seam, census(&body)));
        }
    }
    eprintln!("PROBE forms: {seen:?}");
}

#[test]
fn p13_row_of_three() {
    let t: Vec<_> = [0.0, 2.0, 4.0]
        .iter()
        .map(|&x| slab(vec![circle((x, 0.0), 1.0, PI / 2.0)]))
        .collect();
    let body = union("row", &union("two", &t[0], &t[1]), &t[2]);
    let ab = contact_at(&body, (1.0, 0.0), &[(0.0, 0.0), (2.0, 0.0)]);
    let bc = contact_at(&body, (3.0, 0.0), &[(2.0, 0.0), (4.0, 0.0)]);
    for r in [0.1, 0.5] {
        eprintln!(
            "PROBE row of three r={r}: want dV {} (feet of the two contacts on tube b cross at r=sqrt2-1=0.414)",
            4.0 * tube_horn(r)
        );
        try_fillet(
            "row of three, both contacts",
            &body,
            &[Meet::Contact(ab), Meet::Contact(bc)],
            r,
        );
    }
}

#[test]
fn p14_mixed_seams_debug() {
    let a = slab(vec![circle((0.0, 0.0), 1.0, 0.0)]);
    let b = slab(vec![circle((2.0, 0.0), 1.0, PI / 2.0)]);
    for (what, kiss) in [
        ("a∪b", union("mixed", &a, &b)),
        ("b∪a", union("mixed", &b, &a)),
    ] {
        eprintln!(
            "PROBE mixed {what}: rows {:?}",
            kiss.records()
                .rows()
                .iter()
                .map(|r| r.record)
                .collect::<Vec<_>>()
        );
        for c in line_contacts(&kiss) {
            eprintln!("PROBE mixed {what}: want dV {}", 2.0 * tube_horn(0.2));
            try_fillet("mixed seams", &kiss, &[Meet::Contact(c)], 0.2);
        }
    }
}

/// **A fillet of one rod's contact keeps the other rod's.** Two rods rest
/// on one plate; the fillet names one contact. The other rod still
/// touches the plate along its line, so its record stays, whichever rod
/// the request names.
#[test]
fn p15_a_contact_fillet_keeps_the_other_touch_on_its_support() {
    let plate = slab(vec![rect(-2.0, -1.0, 6.0, 0.0)]);
    let r1 = slab(vec![circle((0.0, 1.0), 1.0, 0.0)]);
    let r2 = slab(vec![circle((4.0, 1.0), 1.0, 0.0)]);
    let body = union("rods", &union("rod1", &plate, &r1), &r2);
    let mut left = Vec::new();
    for named in [(0.0, 1.0), (4.0, 1.0)] {
        let c = contact_at(&body, (named.0, 0.0), &[named]);
        let (built, _) =
            try_fillet("two rods, one named", &body, &[Meet::Contact(c)], 0.2).unwrap();
        assert_eq!(
            built.solids().count(),
            2,
            "the other rod is still its own solid"
        );
        left.push((named, line_contacts(&built).len(), built.records().len()));
    }
    eprintln!("PROBE p15: (named rod, line contacts left, records left) {left:?}");
    for (named, lines, _) in &left {
        assert_eq!(
            *lines, 1,
            "naming the rod at {named:?}: the other rod's line contact is still recorded"
        );
    }
}

#[test]
fn p16_a_notch_in_the_plate_under_the_band() {
    // The plate's top is notched over x in [x0, x1], 0.1 deep.
    for (x0, x1) in [(0.5, 0.6), (0.85, 0.95), (0.3, 1.5)] {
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
        let rod = slab(vec![circle((0.0, 1.0), 1.0, 0.0)]);
        let on = union("notched", &plate, &rod);
        let c = contact_at(&on, (0.0, 0.0), &[(0.0, 1.0)]);
        eprintln!(
            "PROBE notch [{x0},{x1}] r=0.2 (foot at x=0.894): un-notched dV would be {}",
            2.0 * rod_horn(0.2)
        );
        try_fillet("notched plate", &on, &[Meet::Contact(c)], 0.2);
    }
}

#[test]
fn p17_contact_and_a_far_edge() {
    let plate = slab(vec![rect(-2.0, -1.0, 2.0, 0.0)]);
    let rod = slab(vec![circle((0.0, 1.0), 1.0, 0.0)]);
    let on = union("rod", &plate, &rod);
    let c = contact_at(&on, (0.0, 0.0), &[(0.0, 1.0)]);
    let far: Vec<EdgeKey> = on
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let [p, q] = xy_of_edge(&on, e);
            (p.2 - q.2).abs() > 0.5 && (p.0 + 2.0).abs() < 1e-9 && (p.1 + 1.0).abs() < 1e-9
        })
        .collect();
    let r = 0.2;
    eprintln!(
        "PROBE contact + far edge ({} edges): want dV {}",
        far.len(),
        2.0 * rod_horn(r) - (1.0 - PI / 4.0) * r * r
    );
    let mut meets = vec![Meet::Contact(c)];
    meets.extend(far.iter().map(|&e| Meet::Edge(e)));
    try_fillet("contact + far plate edge", &on, &meets, r);
    meets.reverse();
    try_fillet("far plate edge + contact", &on, &meets, r);
    // The plate's top-left edge: on the contact's support.
    let near: Vec<EdgeKey> = on
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let [p, q] = xy_of_edge(&on, e);
            (p.2 - q.2).abs() > 0.5 && (p.0 + 2.0).abs() < 1e-9 && p.1.abs() < 1e-9
        })
        .collect();
    eprintln!(
        "PROBE contact + support's edge ({} edges): want dV {}",
        near.len(),
        2.0 * rod_horn(r) - (1.0 - PI / 4.0) * r * r
    );
    let mut meets = vec![Meet::Contact(c)];
    meets.extend(near.iter().map(|&e| Meet::Edge(e)));
    try_fillet("contact + its support's far edge", &on, &meets, r);
}

#[test]
fn p18_rod_on_the_plates_edge_and_big_balls() {
    let plate = slab(vec![rect(0.0, -1.0, 2.0, 0.0)]);
    let rod = slab(vec![circle((0.0, 1.0), 1.0, PI / 2.0)]);
    let on = union("edge", &plate, &rod);
    eprintln!(
        "PROBE rod on plate edge: rows {:?}",
        on.records()
            .rows()
            .iter()
            .map(|r| r.record.kind())
            .collect::<Vec<_>>()
    );
    for row in on.records().rows() {
        try_fillet(
            "rod on the plate's edge",
            &on,
            &[Meet::Contact(row.record)],
            0.1,
        );
    }
    let block = slab(vec![
        rect(-2.0, -2.0, 2.0, 2.0),
        circle((0.0, 0.0), 1.0, 0.0),
    ]);
    let rod = slab(vec![circle((0.5, 0.0), 0.5, 0.0)]);
    let inside = union("bore", &block, &rod);
    let c = contact_at(&inside, (1.0, 0.0), &[(0.0, 0.0), (0.5, 0.0)]);
    for r in [0.49, 0.4999, 0.5] {
        eprintln!(
            "PROBE bore near its room r={r}: want dV {}",
            2.0 * horn((0.5, 0.0), 0.5, (0.0, 0.0), 1.0, true, (1.0, 0.0), r)
        );
        try_fillet("rod in bore near the room", &inside, &[Meet::Contact(c)], r);
    }
    let a = slab(vec![circle((0.0, 0.0), 1.0, 0.0)]);
    let b = slab(vec![circle((2.0, 0.0), 1.0, 0.0)]);
    let kiss = union("kiss", &a, &b);
    let c = contact_at(&kiss, (1.0, 0.0), &[(0.0, 0.0), (2.0, 0.0)]);
    for r in [5.0, 50.0] {
        eprintln!("PROBE kiss big ball r={r}: want dV {}", 2.0 * tube_horn(r));
        try_fillet("kiss, big ball", &kiss, &[Meet::Contact(c)], r);
    }
}

#[test]
fn p19_row_of_three_one_after_another() {
    let t: Vec<_> = [0.0, 2.0, 4.0]
        .iter()
        .map(|&x| slab(vec![circle((x, 0.0), 1.0, PI / 2.0)]))
        .collect();
    let body = union("row", &union("two", &t[0], &t[1]), &t[2]);
    for first in [1.0, 3.0] {
        let c = contact_at(
            &body,
            (first, 0.0),
            &[(first - 1.0, 0.0), (first + 1.0, 0.0)],
        );
        let (one, _) = try_fillet("row, first", &body, &[Meet::Contact(c)], 0.1).unwrap();
        let lc = line_contacts(&one);
        eprintln!(
            "PROBE row after {first}: line contacts {} records {}",
            lc.len(),
            one.records().len()
        );
        assert_eq!(lc.len(), 1, "the other kiss is still recorded");
        eprintln!("PROBE row second: want dV {}", 2.0 * tube_horn(0.1));
        try_fillet("row, second", &one, &[Meet::Contact(lc[0])], 0.1);
    }
}

/// The bridged tubes at scale `s`: every length of the fixture times `s`.
#[test]
fn p20_cap_ring_margin_is_an_area() {
    for s in [1.0, 1e-2, 1e-3, 3e-4, 1e-4] {
        let a = slab_z(vec![circle((0.0, 0.0), s, PI / 2.0)], 0.0, s);
        let b = slab_z(vec![circle((2.0 * s, 0.0), s, PI / 2.0)], 0.0, s);
        let kiss = union("kiss", &a, &b);
        let block = slab_z(vec![rect(-0.5 * s, 0.5 * s, 2.5 * s, 1.5 * s)], 0.0, s);
        let bridged = union("bridged", &kiss, &block);
        let r = 0.05 * s;
        let want = 2.0 * tube_horn(0.05) * s * s * s;
        for (what, body) in [("kiss", &kiss), ("bridged", &bridged)] {
            let lc = line_contacts(body);
            eprintln!(
                "PROBE scale {s} {what}: {} line contacts; want dV {want:e}",
                lc.len()
            );
            if let Some(&c) = lc.first() {
                try_fillet(what, body, &[Meet::Contact(c)], r);
            }
        }
    }
}
