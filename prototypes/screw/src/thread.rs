//! An M6 x 1 rod built straight from its section: a flat loop of four
//! curves in the plane square to the axis, carried by a screw. In
//! metres. Each wall is one tensor-product fit in closed form.
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense};
use geom_core::spline::KnotVector;
use geom_core::{Point3, RigidMotion, Tol, Vec3};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::{Body, EdgeKey, FaceKey};

pub const R: f64 = 3e-3;
pub const P: f64 = 1e-3;
pub const DEPTH: f64 = 0.541_265_877e-3;

type C = (f64, f64);
fn mul(a: C, b: C) -> C { (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0) }
fn cis(a: f64) -> C { (a.cos(), a.sin()) }

fn basis(p: usize, u: &[f64], i: usize, t: f64) -> f64 {
    if p == 0 { return f64::from(u8::from(u[i] <= t && t < u[i + 1])); }
    (t - u[i]) / (u[i + p] - u[i]) * basis(p - 1, u, i, t)
        + (u[i + p + 1] - t) / (u[i + p + 1] - u[i + 1]) * basis(p - 1, u, i + 1, t)
}

/// The degree-`p` spline on `n` even spans of `[0, 1]`, clamped, that
/// stands for `exp(i·w·t)`, and the most it is off by. On even knots its
/// poles are `λ·exp(i·w·g_j)`, so one span's error is every span's; the
/// ends are clamped by inserting knots, which moves no point.
pub fn turn(p: usize, n: usize, w: f64) -> (Vec<f64>, Vec<C>, f64) {
    let h = 1.0 / n as f64;
    let mut u: Vec<f64> = (0..n + 2 * p + 1).map(|k| (k as f64 - p as f64) * h).collect();
    let g = |u: &[f64], j: usize| u[j + 1..=j + p].iter().sum::<f64>() / p as f64;
    let sum = |t: f64| (0..n + p).fold((0.0, 0.0), |s, j| {
        let (b, e) = (basis(p, &u, j, t), cis(w * (g(&u, j) - t)));
        (s.0 + b * e.0, s.1 + b * e.1)
    });
    // Even spans' error is one-signed in modulus: centre it.
    let probe: Vec<f64> = (0..=32).map(|k| sum(h * k as f64 / 32.0 * 0.999_999).0).collect();
    let (lo, hi) = probe.iter().fold((f64::MAX, f64::MIN), |a, &x| (a.0.min(x), a.1.max(x)));
    let lam = 2.0 / (lo + hi);
    let err = (0..=256).map(|k| {
        let s = sum(h * k as f64 / 256.0 * 0.999_999);
        (lam * s.0 - 1.0).hypot(lam * s.1)
    }).fold(0.0, f64::max);
    let mut q: Vec<C> = (0..n + p).map(|j| { let e = cis(w * g(&u, j)); (lam * e.0, lam * e.1) }).collect();
    for end in [0.0, 1.0] {
        for _ in 0..p - 1 {
            // The knot is in `u` already; Boehm's insertion of one more.
            let k = if end == 0.0 { u.iter().rposition(|&x| x <= 1e-15).unwrap() } else { u.iter().position(|&x| x >= 1.0 - 1e-12).unwrap() - 1 };
            let t = if end == 0.0 { 0.0 } else { 1.0 };
            let old = q.clone();
            q = (0..=old.len()).map(|i| {
                if i + p <= k { old[i] } else if i > k { old[i - 1] } else {
                    let a = (t - u[i]) / (u[i + p] - u[i]);
                    (a * old[i].0 + (1.0 - a) * old[i - 1].0, a * old[i].1 + (1.0 - a) * old[i - 1].1)
                }
            }).collect();
            u.insert(k + 1, t);
        }
    }
    // Drop what stands outside the clamped ends.
    let a = u.iter().position(|&x| x >= -1e-15).unwrap();
    let b = u.iter().rposition(|&x| x <= 1.0 + 1e-12).unwrap();
    let mut kn = vec![0.0];
    kn.extend(u[a..=b].iter().map(|&x| if x.abs() < 1e-15 { 0.0 } else if (x - 1.0).abs() < 1e-12 { 1.0 } else { x }));
    kn.push(1.0);
    let first = a - 1;
    let q = q[first..first + kn.len() - p - 1].to_vec();
    (kn, q, err)
}

/// One curve of the flat section: radius and angle both even in `t`.
#[derive(Clone, Copy, Debug)]
pub struct Piece { pub r: C, pub a: C }

pub fn m6() -> Vec<Piece> {
    let r1 = R - DEPTH;
    let (c, f) = (PI / 8.0, 0.75 * PI);
    vec![
        Piece { r: (R, R), a: (-c, c) },
        Piece { r: (R, r1), a: (c, f) },
        Piece { r: (r1, r1), a: (f, TAU - f) },
        Piece { r: (r1, R), a: (TAU - f, TAU - c) },
    ]
}

#[derive(Clone, Copy, Debug)]
pub struct Fit { pub p: usize, pub per_turn: usize }

/// The spline of `r(t)·exp(i·a(t))`: the turn's, raised one degree where
/// the radius changes (by solving at the Greville points).
fn flat(piece: Piece) -> (usize, Vec<f64>, Vec<C>, f64) {
    let w = piece.a.1 - piece.a.0;
    // A cap's area is exact to degree 5 (`props`), and the product with a
    // line raises one: so a flank's angle is fitted at 4, on finer spans.
    let (deg, per) = if piece.r.0 == piece.r.1 { (5, 24) } else { (4, 48) };
    let n = ((w.abs() / TAU * per as f64).ceil() as usize).max(1);
    let (kn, q, err) = turn(deg, n, w);
    let s = cis(piece.a.0);
    let q: Vec<C> = q.into_iter().map(|c| mul(s, c)).collect();
    let rmax = piece.r.0.max(piece.r.1);
    if piece.r.0 == piece.r.1 {
        return (deg, kn, q.iter().map(|c| (piece.r.0 * c.0, piece.r.0 * c.1)).collect(), err * rmax);
    }
    // Product with a line: pole i of degree p+1 is the blossom's mean.
    let p = deg;
    let mut k2 = Vec::new();
    let mut i = 0;
    while i < kn.len() { let m = kn.iter().filter(|&&x| x == kn[i]).count(); k2.extend(std::iter::repeat_n(kn[i], m + 1)); i += m; }
    let blossom = |args: &[f64]| -> C {
        let mid = args.iter().sum::<f64>() / args.len() as f64;
        let mut k = kn.iter().rposition(|&x| x <= mid && x < 1.0).unwrap();
        k = k.min(kn.len() - p - 2);
        let mut d: Vec<C> = q[k - p..=k].to_vec();
        for r in 1..=p { for j in (r..=p).rev() {
            let (lo, hi) = (kn[j + k - p], kn[j + 1 + k - r]);
            let al = (args[r - 1] - lo) / (hi - lo);
            d[j] = ((1.0 - al) * d[j - 1].0 + al * d[j].0, (1.0 - al) * d[j - 1].1 + al * d[j].1);
        } }
        d[p]
    };
    let line = |t: f64| piece.r.0 + (piece.r.1 - piece.r.0) * t;
    let out = (0..k2.len() - p - 2).map(|i| {
        let win = &k2[i + 1..=i + p + 1];
        let mut s = (0.0, 0.0);
        for o in 0..win.len() {
            let rest: Vec<f64> = (0..win.len()).filter(|&j| j != o).map(|j| win[j]).collect();
            let b = blossom(&rest);
            s = (s.0 + line(win[o]) * b.0, s.1 + line(win[o]) * b.1);
        }
        (s.0 / win.len() as f64, s.1 / win.len() as f64)
    }).collect();
    (p + 1, k2, out, err * rmax)
}

pub struct Rod { pub body: Body<f64>, pub walls: Vec<FaceKey>, pub caps: [FaceKey; 2], pub err: f64, pub poles: usize }

pub fn wall(piece: Piece, a0: f64, z: C, fit: Fit) -> (NurbsSurface<f64>, f64) {
    let (pu, ku, qu, eu) = flat(piece);
    let turns = (z.1 - z.0) / P;
    let n = ((turns.abs() * fit.per_turn as f64).ceil() as usize).max(fit.p);
    let (kv, qv, ev) = turn(fit.p, n, TAU * turns);
    let s = cis(a0 + TAU * z.0 / P);
    let grev = |j: usize| kv[j + 1..=j + fit.p].iter().sum::<f64>() / fit.p as f64;
    let mut net = Vec::with_capacity(qu.len() * qv.len());
    for &a in &qu { for (j, &b) in qv.iter().enumerate() {
        let c = mul(mul(s, a), b);
        let zz = if j == 0 { z.0 } else if j + 1 == qv.len() { z.1 } else { z.0 + (z.1 - z.0) * grev(j) };
        net.push(Point3::new(c.0, c.1, zz));
    } }
    let w = vec![1.0; net.len()];
    let s = NurbsSurface::new(KnotVector::clamped(ku, pu).unwrap(), KnotVector::clamped(kv, fit.p).unwrap(), net, w).unwrap();
    (s, eu + ev * piece.r.0.max(piece.r.1))
}

fn curve(c: NurbsCurve3<f64>, d: EdgeDescriptionSpec<f64>) -> EdgeCurveSpec<f64> {
    EdgeCurveSpec { description: d, carrier: Curve3::Nurbs(Arc::new(c)), param_start: 0.0, param_end: 1.0 }
}

/// The rod over `z`, its thread's crest at angle `a0` at height 0.
pub fn rod(section: &[Piece], at: C, a0: f64, z: C, fit: Fit, tol: Tol) -> Result<Rod, topo::EulerOpError> {
    let n = section.len();
    let mut err: f64 = 0.0;
    let mut walls: Vec<NurbsSurface<f64>> = section.iter().map(|&p| { let (s, e) = wall(p, a0, z, fit); err = err.max(e); s }).collect();
    // Neighbours hold their shared column bit for bit.
    for j in 0..n {
        let (nu, nv) = walls[j].control_counts();
        let col = walls[(j + 1) % n].control()[..nv].to_vec();
        walls[j] = walls[j].map_points_indexed(|i, p| if i >= (nu - 1) * nv { col[i - (nu - 1) * nv] } else { p });
    }
    let screw = geom::surfaces::Screw { axis: at, rate: TAU / P, z, err };
    let tag = std::env::var_os("GENERAL").is_none();
    let walls: Vec<_> = walls.into_iter().map(|w| {
        let w = w.map_points(|p| Point3::new(p.x + at.0, p.y + at.1, p.z));
        if tag { w.with_screw(screw) } else { w }
    }).collect();
    let poles = walls.iter().map(|w| w.control().len()).sum();
    let walls: Vec<Arc<NurbsSurface<f64>>> = walls.into_iter().map(Arc::new).collect();
    let nv = walls[0].control_counts().1;
    let (lo, hi): (Vec<_>, Vec<_>) = walls.iter().map(|w| (w.control()[0], w.control()[nv - 1])).unzip();
    let cap = |z: f64, up: f64| FaceSurface::New {
        surface: Surface::Plane { frame: geom::Frame::new(Point3::new(at.0, at.1, z), Vec3::new(0.0, 0.0, up), Vec3::new(1.0, 0.0, 0.0)) },
        sense: FaceSense::ALONG,
    };
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(lo[0], FaceSense::ALONG)?;
    let mut base = Vec::new();
    let mut prev = body.mev_line(MevSite::Lone { r#loop: seed.r#loop }, lo[1], tol)?;
    let mut bottom_edges = vec![prev.edge];
    base.push(prev.he_plus);
    for &p in &lo[2..] {
        let m = body.mev_line(MevSite::Fan { he1: prev.he_minus, he2: prev.he_minus }, p, tol)?;
        base.push(m.he_plus); bottom_edges.push(m.edge);
        prev = m;
    }
    let line = EdgeCurveSpec::line_between;
    let close = body.mef(MefSite::Chords { he1: prev.he_minus, he2: base[0] }, line(lo[n - 1], lo[0]), cap(z.0, -1.0), tol)?;
    base.push(close.he_plus); bottom_edges.push(close.edge);
    let bottom = close.face;
    let mut struts = Vec::new(); let mut top = Vec::new();
    for j in 0..n {
        let m = body.mev_line(MevSite::Fan { he1: base[j], he2: base[j] }, hi[j], tol)?;
        struts.push(m.edge); top.push(m.he_minus);
    }
    let mut faces = Vec::new(); let mut top_edges: Vec<EdgeKey> = Vec::new();
    for j in 0..n {
        let m = body.mef(MefSite::Chords { he1: top[j], he2: top[(j + 1) % n] }, line(hi[j], hi[(j + 1) % n]),
            FaceSurface::New { surface: Surface::Nurbs(Arc::clone(&walls[j])), sense: FaceSense::ALONG }, tol)?;
        faces.push(m.face); top_edges.push(m.edge); top[j] = m.he_plus;
    }
    body.set_face_surface(seed.face, cap(z.1, 1.0))?;
    let key = |b: &Body<f64>, f: FaceKey| b.get_face(f).unwrap().surface;
    for j in 0..n {
        let (k, kp) = (key(&body, faces[j]), key(&body, faces[(j + n - 1) % n]));
        let col = geom_brep::boundary_iso_u(&walls[j], false).unwrap();
        let image = |u: f64| geom_brep::Pcurve::iso_column(u, (0.0, 1.0), (0.0, 1.0));
        let pair = geom_brep::SurfacePair::new(k, kp);
        let row = geom_brep::SharedRow::new(pair, (k, image(0.0)), (kp, image(1.0))).unwrap();
        body.set_edge_curve(struts[j], curve(col, EdgeDescriptionSpec::Intersection { pair, selector: geom_brep::CurveSelector::Structural(geom_brep::Structural::SharedRow(row)) }), tol)?;
        for (end, edge, cap) in [(false, bottom_edges[j], bottom), (true, top_edges[j], seed.face)] {
            let c = geom_brep::boundary_iso_v(&walls[j], end).unwrap();
            let _ = cap;
            let d = EdgeDescriptionSpec::chart_image(k, geom_brep::Pcurve::iso_row(if end { 1.0 } else { 0.0 }, (0.0, 1.0), (0.0, 1.0)));
            body.set_edge_curve(edge, curve(c, d), tol)?;
        }
    }
    Ok(Rod { body, walls: faces, caps: [bottom, seed.face], err, poles })
}
