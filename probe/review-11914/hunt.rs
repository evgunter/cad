//! Drawn cuts by tools of solids that touch, each held tool face checked
//! against points placed in the result's face and in the tool's.
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{prism_at, revolved_about_y};
use topo::{Body, BooleanResult, FaceContainment, FaceKey, Held, RegionCell};

pub struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn f(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    fn n(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn coin(&mut self) -> bool { self.n(2) == 0 }
}
fn tol() -> Tol { Tol::witness() }
fn band() -> Band { Band::linear(tol()).unwrap() }
type B = Body<f64>;

fn p2(x: f64, y: f64) -> Point2<f64> { Point2::new(x, y) }
fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> B {
    prism_at(vec![(p2(x.0, y.0), 0.), (p2(x.1, y.0), 0.), (p2(x.1, y.1), 0.), (p2(x.0, y.1), 0.)], z.0, z.1 - z.0, tol())
}
/// A sector of a disc about the z axis, `sweep` under a full turn.
fn sector(r: f64, from: f64, sweep: f64, z: (f64, f64)) -> B {
    let at = |a: f64| p2(r * a.cos(), r * a.sin());
    let k = if sweep > PI + 0.1 { 2 } else { 1 };
    let b = (sweep / k as f64 / 4.0).tan();
    let mut v: Vec<_> = (0..k).map(|i| (at(from + sweep * i as f64 / k as f64), b)).collect();
    v.push((at(from + sweep), 0.0));
    if (sweep - PI).abs() > 1e-9 { v.push((p2(0., 0.), 0.0)); }
    prism_at(v, z.0, z.1 - z.0, tol())
}
fn placed(b: &B, m: &Affine3<f64>) -> B {
    topo::transform_rigid(b, &geom_core::test_support::rigid(m, tol())).unwrap()
}
/// `(r, z)` profile about the z axis, by `turn`, its bulges as given.
fn revolved(profile: Vec<((f64, f64), f64)>, turn: Revolution<f64>) -> B {
    let b = revolved_about_y(profile.into_iter().map(|((r, z), b)| (p2(r, z), b)).collect(), turn, tol());
    placed(&b, &Affine3::rotation_about_axis(Point3::new(0., 0., 0.), Vec3::new(1., 0., 0.), FRAC_PI_2))
}
fn joined(bodies: &[B]) -> B {
    let mut it = bodies.iter();
    let mut out = it.next().unwrap().clone();
    for b in it { topo::graft_disjoint_all_keyed(&mut out, b).unwrap(); }
    out
}
type Fin = topo::AtRestBody<f64>;
fn finish(b: B) -> Result<Fin, String> {
    let bare = topo::test_support::finished("a body", b, tol());
    let groups: BTreeMap<_, u32> = bare.solids().map(|(s, _)| s).zip(0..).collect();
    let rec = topo::record_at_rest(&bare, &topo::ContactRecords::default(),
        |r| topo::validate_pseudomanifold(&bare, r, tol()).err().unwrap_or_default(),
        &|s| groups.get(&s).copied(), band());
    let body: B = (*bare).clone();
    let built = topo::Built::of(body).recording(rec.records);
    <f64 as topo::AtRestPolicy>::finish(built, tol()).map_err(|e| format!("finish {e:?}"))
}
fn finish_caught(b: B) -> Result<Fin, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| finish(b))).unwrap_or_else(|_| Err("panic".into()))
}

/// Points that may lie in `f`: a grid of its plane about its boundary, or of
/// its surface.
fn points(body: &B, f: FaceKey, n: usize) -> Vec<Point3<f64>> {
    let mut rim = Vec::new();
    let edges: BTreeSet<_> = body.face(f).unwrap().loops().filter_map(|(_, l, _)| match l.boundary {
        topo::LoopBoundary::Cycle { first } => body.loop_cycle(first), _ => None })
        .flatten().map(|h| body.get_half_edge(h).unwrap().edge).collect();
    for e in edges {
        let r = body.edge(e).unwrap();
        let c = r.certified().unwrap();
        let (a, b) = c.params();
        for i in 0..=24 { rim.push(c.carrier().eval(a + (b - a) * i as f64 / 24.0)); }
    }
    let s = body.face_surface(f).unwrap();
    let range = |g: &dyn Fn(&Point3<f64>) -> f64| rim.iter().map(g).fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
    let (u, v) = match s {
        geom::Surface::Plane { frame } => {
            let (o, a, b) = (frame.origin(), frame.u_ref(), frame.v_ref());
            (range(&|p| (*p - o).dot(a)), range(&|p| (*p - o).dot(b)))
        }
        geom::Surface::Cylinder { frame, .. } => ((0., 2. * PI), range(&|p| (*p - frame.origin()).dot(frame.axis()))),
        geom::Surface::Sphere { .. } => ((0., 2. * PI), (-FRAC_PI_2, FRAC_PI_2)),
        geom::Surface::Cone { .. } => {
            // Its parameter along the axis, by the surface's own points.
            let (p0, p1) = (s.eval(0., 0.), s.eval(PI, 0.));
            let (q0, q1) = (s.eval(0., 1.), s.eval(PI, 1.));
            let mid = |a: Point3<f64>, b: Point3<f64>| a + (b - a) * 0.5;
            let (o, d) = (mid(p0, p1), mid(q0, q1) - mid(p0, p1));
            ((0., 2. * PI), range(&|p| (*p - o).dot(d) / d.dot(d)))
        }
        _ => return vec![],
    };
    // Of a round face, the angles its rim spans, where that is under half a turn.
    let fr = match s { geom::Surface::Cylinder { frame, .. } | geom::Surface::Sphere { frame, .. } => Some((frame.origin(), frame.u_ref(), frame.v_ref())),
        geom::Surface::Cone(_) => { let e = |u: f64| s.eval(u, 1.0); let m = e(0.) + (e(PI) - e(0.)) * 0.5; Some((m, (e(0.) - m).normalize(), (e(FRAC_PI_2) - m).normalize())) }
        _ => None };
    let (u, v) = match fr { None => (u, v), Some((o, a, b)) => {
        let at = |p: &Point3<f64>| ((*p - o).dot(b)).atan2((*p - o).dot(a));
        let (x, y) = rim.iter().map(at).fold((0., 0.), |(x, y), a: f64| (x + a.cos(), y + a.sin())); let mid = y.atan2(x);
        let off = range(&|p| { let d = at(p) - mid; d.sin().atan2(d.cos()) });
        if off.1 - off.0 < 2.8 { ((mid + off.0, mid + off.1), v) } else { (u, v) } } };
    let mut out = Vec::new();
    for i in 0..n { for j in 0..n {
        let t = |(a, b): (f64, f64), i: usize, s: f64| a + (b - a) * (i as f64 + s) / n as f64;
        out.push(s.eval(t(u, i, 0.4637), t(v, j, 0.5211)));
    } }
    out
}
fn inside(body: &B, f: FaceKey, p: Point3<f64>) -> bool {
    matches!(topo::test_support::face_holds(body, f, p, band()), Ok(Some(FaceContainment::In)))
}
fn same_carrier(a: &geom::Surface<f64>, b: &geom::Surface<f64>) -> bool {
    match (a, b) {
        (geom::Surface::Plane { frame: f }, geom::Surface::Plane { frame: g }) =>
            f.axis().cross(g.axis()).norm() < 1e-7 && (f.origin() - g.origin()).dot(f.axis()).abs() < 1e-6,
        _ => a.kind() == b.kind(),
    }
}

#[derive(Default, Debug)]
struct Tally { drawn: usize, no_input: usize, refused: usize, built: usize, fused: usize, faces: usize, merged: usize,
    round: usize, wrong: usize, left: usize, unread: usize, uncut: usize, lost: usize, lost_wrong: usize, lost_left: usize, parts_bad: usize, parts_err: usize, curved_faces: usize, several: usize, descent: usize }

fn check(name: &str, part: &Fin, tool: &Fin, t: &mut Tally, why: &mut BTreeMap<String, usize>, verbose: bool) {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::subtract(part, tool, tol())));
    let out = match r {
        Err(_) => { t.refused += 1; *why.entry("PANIC in subtract".into()).or_default() += 1; println!("PANIC {name}"); return; }
        Ok(Err(e)) => { t.refused += 1; let text: String = e.to_string().chars().filter(|c| !c.is_ascii_digit()).take(330).collect(); *why.entry(format!("{:?}: {text}", e.kind())).or_default() += 1; return; }
        Ok(Ok(BooleanResult::Body(o))) => o,
        Ok(Ok(_)) => { t.refused += 1; *why.entry("empty".into()).or_default() += 1; return; }
    };
    t.built += 1;
    if out.naming.fused_tool.is_none() { return; }
    t.fused += 1;
    t.uncut += out.naming.uncut.len();
    if !out.naming.uncut.is_empty() {
        println!("UNCUT {name}: {:?} -> {:?}", out.naming.uncut, out.holdings.uncut_rows());
    }
    let descent = topo::FaceDescent::of(&out.naming);
    let ops: [&B; 2] = [part, tool];
    let solid = |f: FaceKey| { let s = tool.solid_of_face(f).unwrap(); tool.solids().position(|(x, _)| x == s).unwrap() };
    // Which of the tool's faces share area with face `f` of `body`.
    let meets = |body: &B, f: FaceKey, n: usize, only: Option<&BTreeSet<FaceKey>>| -> BTreeSet<FaceKey> {
        let s = body.face_surface(f).unwrap();
        let pts: Vec<_> = points(body, f, n).into_iter().filter(|p| inside(body, f, *p)).collect();
        tool.faces().map(|(g, _)| g).filter(|g| only.is_none_or(|o| o.contains(g)))
            .filter(|&g| same_carrier(s, tool.face_surface(g).unwrap()))
            .filter(|&g| pts.iter().any(|p| inside(tool, g, *p))).collect()
    };
    let judge = |body: &B, f: FaceKey, held: &BTreeSet<FaceKey>| -> (BTreeSet<FaceKey>, BTreeSet<FaceKey>) {
        let coarse = meets(body, f, 14, None);
        let open: BTreeSet<_> = held.difference(&coarse).copied().collect();
        let fine = if open.is_empty() { open.clone() } else { meets(body, f, std::env::var("FINE").ok().and_then(|v| v.parse().ok()).unwrap_or(45), Some(&open)) };
        let boxes = |b: &B, f: FaceKey, fr: &geom::Surface<f64>| -> Option<[(f64, f64); 2]> { let geom::Surface::Plane { frame } = fr else { return None };
            let ps: Vec<_> = b.loop_vertices(b.get_face(f)?.outer)?.into_iter().map(|v| *b.get_point(b.get_vertex(v).unwrap().point).unwrap() - frame.origin()).collect();
            let r = |d: Vec3<f64>| ps.iter().map(|p| p.dot(d)).fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
            Some([r(frame.u_ref()), r(frame.v_ref())]) };
        let sur = body.face_surface(f).unwrap();
        let near: BTreeSet<_> = open.difference(&fine).copied().filter(|&g| match (boxes(body, f, sur), boxes(tool, g, sur)) {
            (Some(x), Some(y)) => { let c = |i: usize| (x[i].0.max(y[i].0), x[i].1.min(y[i].1)); let (u, v) = (c(0), c(1));
                (0..40).any(|i| (0..40).any(|j| { let p = sur.eval(u.0 + (u.1 - u.0) * (i as f64 + 0.47) / 40., v.0 + (v.1 - v.0) * (j as f64 + 0.53) / 40.); inside(body, f, p) && inside(tool, g, p) })) }
            _ => false }).collect();
        (open.difference(&fine).filter(|g| !near.contains(g)).copied().collect(), coarse.difference(held).copied().collect())
    };
    for (f, held) in out.holdings.faces() {
        t.faces += 1;
        let Held::Faces(h) = held else { t.unread += 1; println!("UNREAD {name}: {held:?}"); continue; };
        let b: BTreeSet<FaceKey> = h.iter().filter(|m| m.0 == 1).map(|m| m.1).collect();
        match descent.held(f) {
            Ok(d) => {
                let d: BTreeSet<_> = d.into_iter().map(|s| s.member_face()).collect();
                if !d.is_subset(h) { t.descent += 1; println!("DESCENT {name}: {f:?} {d:?} {h:?}"); }
            }
            Err(e) => { t.descent += 1; println!("DESCENT-ERR {name}: {e:?}"); }
        }
        if b.len() > 1 { t.several += 1; }
        if !b.is_empty() && !matches!(out.body.face_surface(f).unwrap(), geom::Surface::Plane { .. }) { t.curved_faces += 1; }
        let (wrong, left) = judge(&out.body, f, &b);
        if !wrong.is_empty() { t.wrong += 1; if verbose { println!("WRONG {name}: {f:?} {:?} holds solids {:?}, not met {:?}", out.body.face_surface(f).unwrap().kind(), b.iter().map(|&g| solid(g)).collect::<Vec<_>>(), wrong.iter().map(|&g| solid(g)).collect::<Vec<_>>());
            if let geom::Surface::Plane { frame } = out.body.face_surface(f).unwrap() { let show = |b: &B, f: FaceKey| b.loop_vertices(b.get_face(f).unwrap().outer).unwrap().into_iter().map(|v| { let p = *b.get_point(b.get_vertex(v).unwrap().point).unwrap() - frame.origin(); format!("({:.4},{:.4})", p.dot(frame.u_ref()), p.dot(frame.v_ref())) }).collect::<Vec<_>>().join(" ");
                println!("   face {}", show(&out.body, f)); for &g in &b { println!("   solid {} {}", solid(g), show(tool, g)); } } } }
        if !left.is_empty() { t.left += 1; println!("LEFT {name}: {f:?} holds {h:?}, meets {left:?} too"); }
    }
    for (i, row) in out.naming.discards.iter().enumerate() {
        let held = out.holdings.lost(i).unwrap();
        t.lost += 1;
        let Held::Faces(h) = held else { t.unread += 1; println!("UNREAD-LOST {name}: {held:?}"); continue; };
        let parts = out.lost.parts(i);
        let keys: BTreeSet<_> = parts.keys().copied().collect();
        if (h.len() > 1 && &keys != h) || (h.len() <= 1 && !keys.is_empty()) { t.parts_bad += 1; if verbose { println!("PARTS {name}: row {i} united {:?} holds {h:?} parts {keys:?}", row.united); } }
        for p in parts.values() { if let Err(e) = p { t.parts_err += 1; println!("PARTS-ERR {name}: {e:?}"); } }
        if row.operand == topo::Operand::B && let RegionCell::Face(f) = row.region {
            let r = out.lost.of(row);
            let b: BTreeSet<FaceKey> = h.iter().filter(|m| m.0 == 1).map(|m| m.1).collect();
            let (wrong, left) = judge(r.body(), f, &b);
            // A tool's face on the carrier and in the region, seat faces apart.
            let left: BTreeSet<_> = left.into_iter().filter(|g| row.united.is_none() && {
                let n = |b: &B, f| match b.face_surface(f).unwrap() { geom::Surface::Plane { frame } => Some(frame.axis()), _ => None };
                match (n(tool, *g), b.first().and_then(|x| n(tool, *x))) { (Some(x), Some(y)) => x.dot(y) > 0.0, _ => true } }).collect();
            if !wrong.is_empty() { t.lost_wrong += 1; if verbose { println!("LOST-WRONG {name}: row {i} united {:?} {wrong:?}", row.united); } }
            if !left.is_empty() { t.lost_left += 1; println!("LOST-LEFT {name}: row {i} united {:?} holds {h:?} meets {left:?}", row.united); }
        }
    }
    let _ = ops;
}

fn pose(r: &mut Rng) -> Affine3<f64> {
    if r.coin() { return Affine3::rotation_about_axis(Point3::new(0., 0., 0.), Vec3::new(0., 0., 1.), 0.0); }
    let ax = Vec3::new(r.f(-1., 1.), r.f(-1., 1.), r.f(0.2, 1.)).normalize();
    Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.7), ax, r.f(0.1, 3.0))
}
fn shuffled(mut v: Vec<B>, r: &mut Rng) -> Vec<B> { for i in (1..v.len()).rev() { let j = r.n(i + 1); v.swap(i, j); } v }

/// The tool's solids by family.
fn tool(kind: &str, r: &mut Rng) -> Vec<B> {
    let half = |a: f64| (PI / 8.0).tan() * a;
    match kind {
        // Sectors of one cylinder, two, three or four.
        "sectors" => {
            let n = 2 + r.n(3);
            let from = if r.coin() { 0.0 } else { r.f(0., 6.) };
            let mut cuts: Vec<f64> = (0..n).map(|i| 2. * PI * i as f64 / n as f64).collect();
            if n > 2 && r.coin() { cuts[1] += r.f(-0.4, 0.4); }
            (0..n).map(|i| { let to = if i + 1 == n { 2. * PI } else { cuts[i + 1] }; sector(1.0, from + cuts[i], to - cuts[i], (-2., 2.)) }).collect()
        }
        // Coaxial discs, flush on their wall.
        "discs" => {
            let n = 2 + r.n(3);
            let mut z: Vec<f64> = (0..=n).map(|i| -2. + 4. * i as f64 / n as f64).collect();
            for i in 1..n { z[i] += r.f(-0.3, 0.3); }
            (0..n).map(|i| revolved(vec![((0., z[i]), 0.), ((1., z[i]), 0.), ((1., z[i + 1]), 0.), ((0., z[i + 1]), 0.)], Revolution::Full)).collect()
        }
        // One cone in stacked frustums, or in halves.
        "cones" => {
            let rad = |z: f64| 1.0 + 0.2 * z;
            if r.coin() {
                let n = 2 + r.n(2);
                let z: Vec<f64> = (0..=n).map(|i| -2. + 4. * i as f64 / n as f64).collect();
                (0..n).map(|i| revolved(vec![((0., z[i]), 0.), ((rad(z[i]), z[i]), 0.), ((rad(z[i + 1]), z[i + 1]), 0.), ((0., z[i + 1]), 0.)], Revolution::Full)).collect()
            } else {
                let h = revolved(vec![((0., -2.), 0.), ((rad(-2.), -2.), 0.), ((rad(2.), 2.), 0.), ((0., 2.), 0.)], Revolution::Partial(PI));
                let o = placed(&h, &Affine3::rotation_about_axis(Point3::new(0., 0., 0.), Vec3::new(0., 0., 1.), PI));
                vec![h, o]
            }
        }
        // A ball's halves about its equator.
        "balls" => {
            let s = 1.3;
            vec![revolved(vec![((0., 0.), 0.), ((s, 0.), half(1.0)), ((0., s), 0.)], Revolution::Full),
                 revolved(vec![((0., -s), half(1.0)), ((s, 0.), 0.), ((0., 0.), 0.)], Revolution::Full)]
        }
        // A chain of boxes along y with their undersides flush, seats of
        // different extents.
        "chain" => {
            let n = 2 + r.n(4);
            let mut y = -3.0; let mut v = Vec::new();
            for _ in 0..n { let w = [0.5, 1.0, 1.5, 2.0][r.n(4)]; let x0 = [-3., -2., -1.][r.n(3)]; let x1 = [1., 2., 3.][r.n(3)];
                v.push(boxed((x0, x1), (y, y + w), (0., [1., 2.][r.n(2)]))); y += w; }
            v
        }
        // Four boxes round a hole.
        "ring" => {
            let (a, b) = (r.f(0.5, 1.5), r.f(0.5, 1.5));
            vec![boxed((-a - 1., a), (-b - 1., -b), (0., 2.)), boxed((a, a + 1.), (-b - 1., b), (0., 2.)),
                 boxed((-a, a + 1.), (b, b + 1.), (0., 2.)), boxed((-a - 1., -a), (-b, b + 1.), (0., 2.))]
        }
        // Boxes on a grid of cells: some meet at an edge alone.
        "cells" => {
            let mut v = Vec::new();
            for i in 0..3 { for j in 0..3 { if r.n(3) != 0 { v.push(boxed((i as f64 - 1.5, i as f64 - 0.5), (j as f64 - 1.5, j as f64 - 0.5), (0., [1., 1., 1.5][r.n(3)]))); } } }
            if v.len() < 2 { v = vec![boxed((0., 1.), (0., 1.), (0., 1.)), boxed((1., 2.), (0.5, 1.5), (0., 1.))]; }
            v
        }
        // Boxes that overlap in a stretch, flush beneath.
        "laps" => {
            let n = 2 + r.n(2);
            let mut v = Vec::new(); let mut y = -2.0;
            for i in 0..n { let w = r.f(1.2, 2.); let d = 0.1 * i as f64; v.push(boxed((-2. - d, 2. - 0.7 * d), (y, y + w), (0., 1. + d))); y += w - r.f(0.1, 0.5); }
            v
        }
        // A chain whose undersides climb by less than the band each.
        "stairs" => {
            let n = 3 + r.n(3); let e = tol().eps(); let mut y = -3.0; let up = r.f(0.3, 0.95) * if r.coin() { 1. } else { -1. };
            (0..n).map(|i| { let w = 6.0 / n as f64; y += w; boxed((-3., 3.), (y - w, y), (i as f64 * up * e, 2.)) }).collect()
        }
        // Round solids that overlap, so that their walls merge: a cylinder's,
        // a cone's and a ball's, two or three in a chain.
        "lapround" => {
            let turned = |b: &B, a: f64| placed(b, &Affine3::rotation_about_axis(Point3::new(0., 0., 0.), Vec3::new(0., 0., 1.), a));
            let n = 2 + r.n(2); let w = r.f(1.0, 1.5); let from = r.f(0., 6.);
            let cone = |z: (f64, f64)| revolved(vec![((0., z.0), 0.), ((1. + 0.2 * z.0, z.0), 0.), ((1. + 0.2 * z.1, z.1), 0.), ((0., z.1), 0.)], Revolution::Partial(w));
            let ball = || revolved(vec![((0., -1.3), 1.0), ((0., 1.3), 0.)], Revolution::Partial(w));
            let k = r.n(4); println!("LAP {k} of {n}");
            (0..n).map(|i| { let a = from + i as f64 * w * 0.8; let d = 0.13 * i as f64;
                match k { 0 => sector(1., a, w, (-2. - d, 2. - 0.5 * d)), 1 => turned(&cone((-2. - d, 2. - 0.5 * d)), a), 2 => turned(&ball(), a),
                    _ => { let z = -2. + 1.3 * i as f64; sector(1., from + d, w + 1.0, (z, z + 1.6)) } } }).collect()
        }
        "saddle" => if r.coin() { vec![sector(1., 0., 1.6, (-2., 2.)), sector(1., 0.9, 1.7, (-2.5, 2.3))] } else {
            let slot = |x: (f64, f64), z: (f64, f64)| prism_at(vec![(p2(x.0, -1.), 0.), (p2(x.1, -1.), 1.), (p2(x.1, 1.), 0.), (p2(x.0, 1.), 0.)], z.0, z.1 - z.0, tol());
            vec![slot((-2., 0.), (-2., 0.3)), slot((-1.5, 0.), (0., 2.))] },
        // One round wall from two solids, in many makings.
        "round" => {
            let (a, b) = (r.f(-0.4, 0.4), r.f(0.3, 1.2));
            let dee = |from: f64, z: (f64, f64)| sector(1.0, from, PI, z);
            let slot = |x: (f64, f64), z: (f64, f64)| prism_at(vec![(p2(x.0, -1.), 0.), (p2(x.1, -1.), 1.), (p2(x.1, 1.), 0.), (p2(x.0, 1.), 0.)], z.0, z.1 - z.0, tol());
            let k = r.n(9); println!("MAKING {k}");
            match k {
                0 => vec![dee(0., (-2., a)), dee(0., (a, 2.))],
                1 => vec![slot((-2., 0.), (-2., a)), slot((-2., 0.), (a, 2.))],
                2 => vec![slot((-2., 0.), (-2., a)), slot((-1., 0.), (a, 2.))],
                3 => vec![dee(0., (-2., 2.)), dee(PI, (-2. - b, 2. + b))],
                4 => vec![sector(1., 0., FRAC_PI_2, (-2., 2.)), sector(1., FRAC_PI_2, FRAC_PI_2, (-2., 2.))],
                5 => vec![sector(1., 0., FRAC_PI_2, (-2., 2.)), sector(1., FRAC_PI_2, FRAC_PI_2, (-2. - b, 2. + b))],
                6 => vec![sector(1., 0., b, (-2., a)), sector(1., 0.1, b + 0.3, (a, 2.))],
                7 => vec![slot((-2., 0.), (-2., a + 0.2)), slot((-1.5, 0.), (a, 2.))],
                _ => vec![sector(1., 0., 1.2, (-2., 2.)), sector(1., 0.9, 1.5, (-2.5, 2.3))],
            }
        }
        // A tube in halves or in lengths, about a rod.
        "bore" => {
            let half = |z: (f64, f64)| prism_at(vec![(p2(2., 0.), 1.), (p2(-2., 0.), 0.), (p2(-1., 0.), -1.), (p2(1., 0.), 0.)], z.0, z.1 - z.0, tol());
            let turn = |b: &B| placed(b, &Affine3::rotation_about_axis(Point3::new(0., 0., 0.), Vec3::new(0., 0., 1.), PI));
            let tube = |a: f64, b: f64| revolved(vec![((1., a), 0.), ((2., a), 0.), ((2., b), 0.), ((1., b), 0.)], Revolution::Full);
            if r.coin() { let h = half((-2., 2.)); vec![turn(&h), h] } else { let z = r.f(-0.5, 0.5); vec![tube(-2., z), tube(z, 2.)] }
        }
        // Two boxes whose undersides stand apart by less than the band, the
        // second longer or not than the first.
        "step" => { let e = tol().eps(); let up = r.f(-0.97, 0.97) * e; let y = [0., 0.3, -0.7][r.n(3)]; let x = [3., 2.][r.n(2)]; vec![boxed((-3., 3.), (-3., y), (0., 2.)), boxed((-x, 3.), (y, 3.), (up, 2.))] }
        // As the chain, sectors and discs, a seat near the part's walls.
        "nearbox" => { let y = r.f(-12., 12.) * tol().eps(); vec![boxed((-3., 3.), (-3., y), (0., 2.)), boxed((-3., 3.), (y, 3.), (0., 2.))] }
        "neardisc" => { let z = r.f(-12., 12.) * tol().eps(); vec![revolved(vec![((0., -2.), 0.), ((1., -2.), 0.), ((1., z), 0.), ((0., z), 0.)], Revolution::Full), revolved(vec![((0., z), 0.), ((1., z), 0.), ((1., 2.), 0.), ((0., 2.), 0.)], Revolution::Full)] }
        "nearsector" => { let a = r.f(-12., 12.) * tol().eps(); vec![sector(1.0, a, PI, (-2., 2.)), sector(1.0, a + PI, PI, (-2., 2.))] }
        _ => panic!("{kind}"),
    }
}
/// The part: blocks apart from one another that the tool's wall or underside
/// runs through.
fn part(kind: &str, r: &mut Rng) -> Vec<B> {
    let grid = r.coin();
    let g = |x: f64| if grid { (x * 2.0).round() / 2.0 } else { x };
    let mut v = Vec::new();
    match kind {
        "lapround" => {
            // Bars all round, at stations along z.
            let mut z = r.f(-1.7, -1.2);
            while z < 1.3 { let h = r.f(0.3, 0.9);
                match r.n(3) { 0 => v.push(boxed((-1.8, 1.8), (-1.7, 1.6), (z, z + h))),
                    1 => for (x, y) in [(1., 1.), (-1., 1.), (1., -1.), (-1., -1.)] { let o = |s: f64, a: f64, b: f64| if s > 0. { (a, b) } else { (-b, -a) }; v.push(boxed(o(x, 0.1, 1.7), o(y, 0.12, 1.6), (z, z + h))) },
                    _ => { let y = r.f(-0.7, 0.2); v.push(boxed((-1.8, 1.7), (y, y + r.f(0.2, 0.5)), (z, z + h))) } }
                z += h + r.f(0.1, 0.5); }
        }
        "round" | "sectors" | "discs" | "cones" | "balls" => {
            // Bars through the round wall at stations along z, or a plate with it all.
            let mut z = r.f(-2.6, -1.8);
            while z < 2.0 {
                let h = r.f(0.3, 1.3);
                match r.n(4) {
                    0 => v.push(boxed((-1.8, 1.8), (-1.7, 1.6), (z, z + h))),
                    1 => { v.push(boxed((0.3, 1.8), (r.f(-0.9, -0.1), r.f(0.1, 0.9)), (z, z + h))); v.push(boxed((-1.8, -0.4), (r.f(-0.9, -0.1), r.f(0.1, 0.9)), (z, z + h))); }
                    2 => v.push(boxed((r.f(-0.8, -0.1), r.f(0.1, 0.8)), (0.4, 1.7), (z, z + h))),
                    _ => { let y = r.f(-0.7, 0.2); v.push(boxed((-1.8, 1.7), (y, y + r.f(0.2, 0.5)), (z, z + h))) }
                }
                z += h + r.f(0.1, 0.7);
            }
        }
        "saddle" => {
            let (a0, w) = (r.f(0.1, 0.9), r.f(0.3, 0.6)); let (z0, z1) = (r.f(-1.6, -0.2), r.f(0.4, 1.6));
            let at = |q: f64, a: f64| p2(q * a.cos(), q * a.sin()); let b = (w / 4.0).tan();
            v.push(prism_at(vec![(at(1., a0 + w), -b), (at(1., a0), 0.), (at(1.7, a0), b), (at(1.7, a0 + w), 0.)], z0, z1 - z0, tol()));
        }
        "bore" => { let (a, b) = (r.f(-1.9, -0.8), r.f(0.8, 1.9)); if r.coin() { v.push(revolved(vec![((0., a), 0.), ((1., a), 0.), ((1., b), 0.), ((0., b), 0.)], Revolution::Full)) } else { v.push(sector(1.0, 0.7, PI, (a, b))) } }
        // A wall of each block on the seat's nominal place.
        "nearbox" => { v.push(boxed((-1., 1.), (-2., 0.), (-1., 1.))); v.push(boxed((-1., 1.), (0.5, 2.), (-1., 1.))); v.push(boxed((1.5, 2.5), (0., 2.), (-1., 1.))); }
        "neardisc" => { v.push(boxed((0.3, 1.8), (-0.5, 0.5), (-1., 0.))); v.push(boxed((-1.8, -0.3), (-0.5, 0.5), (0., 1.))); }
        "nearsector" => { v.push(boxed((0.3, 1.8), (0., 0.5), (-1., 0.5))); v.push(boxed((-1.8, -0.3), (-0.5, 0.), (-1., 0.5))); }
        _ => {
            let mut x = -3.2;
            while x < 2.8 {
                let w = g(r.f(0.4, 2.5)).max(0.5);
                let mut y = r.f(-3.3, -2.0); if grid { y = g(y); }
                while y < 3.0 {
                    let h = g(r.f(0.4, 3.0)).max(0.5);
                    v.push(boxed((x, x + w), (y, y + h), (-1., [0.5, 0.5, 0.0, 1.0, 3.0][r.n(5)])));
                    y += h + 0.5;
                }
                x += w + 0.5;
            }
        }
    }
    v
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "price" { return price(); }
    let (kind, from, n) = (a[1].as_str(), a[2].parse::<u64>().unwrap(), a[3].parse::<u64>().unwrap());
    let verbose = a.get(4).is_some();
    let mut t = Tally::default();
    let mut why = BTreeMap::new();
    let start = std::time::Instant::now();
    for seed in from..from + n {
        if start.elapsed().as_secs_f64() > std::env::var("SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(70.0) { break; }
        let mut r = Rng(seed.wrapping_mul(7919) ^ 0x5eed);
        t.drawn += 1;
        let m = pose(&mut r);
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let ts = tool(kind, &mut r); let ts = shuffled(ts, &mut r); let ps = part(kind, &mut r);
            (placed(&joined(&ps), &m), placed(&joined(&ts), &m))
        }));
        let Ok((p, b)) = made else { t.no_input += 1; *why.entry("INPUT build".into()).or_default() += 1; continue };
        match (finish_caught(p), finish_caught(b)) {
            (Ok(p), Ok(b)) => check(&format!("{kind}/{seed}"), &p, &b, &mut t, &mut why, verbose),
            (p, b) => { t.no_input += 1; let e = p.err().or(b.err()).unwrap(); *why.entry(format!("INPUT {}", &e[..e.len().min(90)])).or_default() += 1; }
        }
    }
    println!("SUM {kind} {:.1}s {t:?}\n  {why:?}", start.elapsed().as_secs_f64());
}

fn cpu() -> f64 { let s = std::fs::read_to_string("/proc/self/schedstat").unwrap(); s.split(' ').next().unwrap().parse::<f64>().unwrap() / 1e9 }
/// The cut of a comb by a row of touching boxes, timed: the least of a few, in CPU.
fn price() {
    for n in [std::env::args().nth(2).unwrap().parse::<usize>().unwrap()] {
        let ts: Vec<B> = (0..n).map(|i| boxed((-1., 3.), (i as f64, i as f64 + 1.), (0., 2.))).collect();
        for posts in [true, false] {
            let ps: Vec<B> = if posts { (0..n).map(|i| boxed((0., 2.), (i as f64 + 0.2, i as f64 + 0.8), (-1., 1.))).collect() } else { vec![boxed((0., 2.), (0.2, n as f64 - 0.2), (-1., 1.))] };
            let (p, t) = (finish(joined(&ps)).unwrap(), finish(joined(&ts)).unwrap());
            let mut best = f64::MAX;
            for _ in 0..(if n > 8 { 2 } else { 5 }) { let s = cpu(); let r = topo::subtract(&p, &t, tol()); best = best.min(cpu() - s); assert!(r.is_ok(), "{:?}", r.err()); }
            println!("PRICE boxes={n} posts={posts} {:.1} ms", best * 1e3);
        }
    }
}
