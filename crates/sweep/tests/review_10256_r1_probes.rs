//! Review probes for the rounded-box shell: tables printed, nothing asserted.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::blend::fillet_edges;
use sweep::test_support::{brick, finished, prism};
use topo::{Body, EdgeKey, FinishedBody};

type Bx = [(f64, f64); 3];
type Fin = topo::AtRestBody<f64>;

/// `"zx-+"`: the edge along axis 0 at (y,z) sides... spelled as axis then the
/// two other axes' sides in xyz order.
fn on_edge(b: Bx, name: &str, p: Point3<f64>) -> bool {
    let c = [p.x, p.y, p.z];
    let mut it = name.chars();
    let axis = match it.next().unwrap() { 'x' => 0, 'y' => 1, _ => 2 };
    (0..3).filter(|&i| i != axis).all(|i| {
        let want = if it.next().unwrap() == '-' { b[i].0 } else { b[i].1 };
        (c[i] - want).abs() < 1e-9
    })
}

fn rounded(b: Bx, groups: &[(&[&str], f64)]) -> Result<Fin, String> {
    let tol = Tol::witness();
    let mut body: Fin = finished("block", brick::<f64>(b[0], b[1], b[2], tol), tol);
    for (names, r) in groups {
        let pts: std::collections::BTreeMap<_, _> = body.vertex_points().collect();
        let edges: Vec<EdgeKey> = body.edges().map(|(k, _)| k).filter(|&e| {
            let Some((a, c)) = body.edge_vertices(e) else { return false };
            names.iter().any(|n| on_edge(b, n, pts[&a]) && on_edge(b, n, pts[&c]))
        }).collect();
        if edges.len() != names.len() { return Err(format!("{} edges of {}", edges.len(), names.len())); }
        let f = fillet_edges(&body, &edges, *r, tol).map_err(|e| format!("fillet: {e}"))?;
        body = finished("rounded", Body::clone(&f.body), tol);
    }
    Ok(body)
}

fn vol(b: &Fin) -> (f64, f64) {
    let tol = Tol::witness();
    let p = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).unwrap().enclosure;
    (p.volume, p.volume_pad)
}

fn guarded<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|e| {
        let m = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| (*s).into())).unwrap_or_default();
        format!("PANIC {m}")
    })
}

fn posed(b: Fin, pose: u8) -> Fin {
    let tol = Tol::witness();
    let axis = Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14.0_f64.sqrt());
    let turn = Affine3::rotation_about_axis(Point3::origin(), axis, 0.7);
    let far = Affine3::translation(Vec3::new(60.0, -80.0, 33.3));
    let go = |b: Fin, m| b.moved(&geom_core::test_support::rigid(&m, tol), tol).expect("moves");
    match pose { 0 => b, 1 => go(b, turn), 2 => go(b, far), _ => go(go(b, turn), far) }
}

/// Shell `body` with the faces whose plane origin/normal `open` picks (read at home), report.
fn report(label: &str, body: &Fin, t: f64, open: Option<(usize, bool, f64)>, want: Option<f64>, pose: u8) {
    let tol = Tol::witness();
    let faces: Vec<_> = open.map(|(ax, up, at)| {
        body.faces().map(|(k, _)| k).filter(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. }) if {
            let (o, n) = (frame.origin(), frame.axis());
            let (o, n) = ([o.x, o.y, o.z], [n.x, n.y, n.z]);
            let _ = up;
            (o[ax] - at).abs() < 1e-9 && n[ax].abs() > 0.5
        })).collect()
    }).unwrap_or_default();
    if open.is_some() && faces.is_empty() { println!("{label}: NO FACE"); return; }
    let start = std::time::Instant::now();
    let got = guarded(|| {
        let body = posed(body.clone(), pose);
        topo::shell_open(&body, t, &faces, tol).map(|s| {
            let ok = topo::validate_geometric(&s.body, tol).is_ok();
            (ok, vol(&s.body))
        }).map_err(|e| format!("{e}"))
    });
    let secs = start.elapsed().as_secs_f32();
    match got {
        Err(p) => println!("{label}: {p} [{secs:.1}s]"),
        Ok(Err(e)) => println!("{label}: refused: {e} [{secs:.1}s]"),
        Ok(Ok((ok, (v, pad)))) => match want {
            Some(w) => println!("{label}: {} valid={ok} diff={:.2e} pad={pad:.1e} rel={:.1e} [{secs:.1}s]",
                if (v - w).abs() <= 1e-12 * w.abs() + pad { "RIGHT" } else { "*** WRONG" }, v - w, (v - w) / w),
            None => println!("{label}: built valid={ok} v={v:e} NO ORACLE [{secs:.1}s]"),
        },
    }
}

const B: Bx = [(0.0, 0.06), (0.0, 0.04), (0.0, 0.03)];
fn inset(b: Bx, t: f64, open: Option<(usize, bool)>) -> Bx {
    let mut c = b;
    for (i, s) in c.iter_mut().enumerate() { s.0 += t; s.1 -= t; if let Some((a, up)) = open && a == i { if up { s.1 += t } else { s.0 -= t } } }
    c
}

fn block_case(b: Bx, groups: &[(&[&str], f64)], t: f64, open: Option<(usize, bool)>, pose: u8) {
    let label = format!("{groups:?} t={t} open={open:?} pose={pose}");
    let body = match guarded(|| rounded(b, groups)) { Ok(Ok(b)) => b, Ok(Err(e)) | Err(e) => { println!("{label}: operand {e}"); return; } };
    let small: Vec<(&[&str], f64)> = groups.iter().map(|(n, r)| (*n, r - t)).collect();
    let want = guarded(|| rounded(inset(b, t, open), &small)).ok().and_then(Result::ok).map(|c| vol(&body).0 - vol(&c).0);
    report(&label, &body, t, open.map(|(a, up)| (a, up, if up { b[a].1 } else { b[a].0 })), want, pose);
}

const TOP: Option<(usize, bool)> = Some((2, true));

#[test]
fn p5_selections() {
    let sets: &[&[(&[&str], f64)]] = &[
        &[(&["x--", "x+-"], 0.004)],                       // two opposite bottom edges
        &[(&["z--", "z+-"], 0.004)],                       // two verticals sharing a wall
        &[(&["z--", "z++"], 0.004)],                       // two diagonal verticals
        &[(&["z--", "z+-", "z++"], 0.004)],                // three verticals
        &[(&["z--", "z+-", "z++", "z-+"], 0.004)],         // four verticals
        &[(&["z--", "x--"], 0.004)],                       // vertical and a bottom edge meeting it
        &[(&["z--", "x+-"], 0.004)],                       // vertical and a bottom edge away from it
        &[(&["z--", "x--", "y--"], 0.004)],                // one ball corner
        &[(&["x--", "x+-", "y--"], 0.004)],                // three bottom edges
        &[(&["x--", "x++"], 0.004)],                       // bottom front, top back: diagonal parallels
        &[(&["x--", "y-+"], 0.004)],                       // bottom front, top left: skew
        &[(&["x--"], 0.004), (&["y--"], 0.006)],           // unequal at one corner
        &[(&["z--"], 0.006), (&["x--", "y--"], 0.004)],    // unequal vertical over a bottom pair
        &[(&["z--"], 0.004), (&["z+-"], 0.007)],           // unequal, apart
        &[(&["x--", "x+-", "y--", "y+-", "z--"], 0.004)],  // bottom loop and one vertical
    ];
    for s in sets { for open in [None, TOP] { block_case(B, s, 0.002, open, 0); } }
}

#[test]
fn p5_thickness() {
    let sets: &[&[(&[&str], f64)]] = &[
        &[(&["x--"], 0.004)], &[(&["z--"], 0.004)], &[(&["x--", "y--"], 0.004)],
        &[(&["x--", "x+-", "y--", "y+-"], 0.004)],
        &[(&["z--", "z+-", "z++", "z-+", "x--", "x+-", "y--", "y+-"], 0.004)],
    ];
    for s in sets { for t in [1e-6, 0.0005, 0.0039, 0.004 - 1e-6, 0.004 - 2e-9, 0.004, 0.004 + 2e-9, 0.005, 0.009, 0.016] {
        block_case(B, s, t, TOP, 0);
        if t != 0.0039 { continue }
        block_case(B, s, t, None, 0);
    } }
}

#[test]
fn p6_poses() {
    let sets: &[&[(&[&str], f64)]] = &[
        &[(&["x--"], 0.004)], &[(&["z--"], 0.004)], &[(&["x--", "y--"], 0.004)],
        &[(&["x--", "x+-", "y--", "y+-"], 0.004)],
        &[(&["z--", "z+-", "z++", "z-+", "x--", "x+-", "y--", "y+-"], 0.004)],
    ];
    for s in sets { for pose in [1, 2, 3] { for open in [None, TOP] { block_case(B, s, 0.002, open, pose); } } }
}

/// Signed area of a bulged loop.
fn area(v: &[(f64, f64, f64)]) -> f64 {
    let n = v.len();
    (0..n).map(|i| {
        let (a, b) = (v[i], v[(i + 1) % n]);
        let shoelace = (a.0 * b.1 - b.0 * a.1) / 2.0;
        let th = 4.0 * a.2.atan();
        let c2 = (b.0 - a.0).powi(2) + (b.1 - a.1).powi(2);
        let seg = if a.2 == 0.0 { 0.0 } else { let r2 = c2 / (4.0 * (th / 2.0).sin().powi(2)); r2 / 2.0 * (th - th.sin()) };
        shoelace + seg
    }).sum()
}

fn prism_case(label: &str, h: f64, t: f64, open: bool, outer: Vec<(f64, f64, f64)>, inner: Vec<(f64, f64, f64)>) {
    let tol = Tol::witness();
    let label = format!("{label} t={t} open={open}");
    let mk = || finished("prism", prism::<f64>(outer.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect(), h, tol), tol);
    let body = match guarded(mk) { Ok(b) => b, Err(e) => { println!("{label}: operand {e}"); return } };
    let want = area(&outer) * h - area(&inner) * (h - if open { t } else { 2.0 * t });
    report(&label, &body, t, open.then_some((2, true, h)), Some(want), 0);
}

/// Prisms whose rounds are all about one axis, or one concave.
#[test]
fn p4_prisms() {
    let q = (PI / 8.0).tan();
    for open in [false, true] { for t in [0.0005, 0.002, 0.0039, 0.004, 0.006] {
        // An L with its inside corner filleted at r: concave.
        let l = |t: f64| { let r = 0.004 + t; let c = 0.02 - t; let hi = 0.06 - t;
            vec![(t, t, 0.0), (hi, t, 0.0), (hi, c, 0.0), (c + r, c, -q), (c, c + r, 0.0), (c, hi, 0.0), (t, hi, 0.0)] };
        prism_case("L, inside round", 0.03, t, open, l(0.0), l(t));
    }
    for t in [0.0005, 0.002, 0.0039, 0.006] {
        // A bent sheet: two concentric rounds, r = 4 inside, 24 outside, thickness 20.
        let s = |t: f64| { let (ri, ro) = (0.004 + t, 0.024 - t); let (c, hi) = (0.024, 0.06 - t);
            // centre (c, c); sheet's outer corner toward the origin.
            vec![(c, c - ro, 0.0), (hi, c - ro, 0.0), (hi, c - ri, 0.0), (c, c - ri, -q), (c - ri, c, 0.0), (c - ri, hi, 0.0), (c - ro, hi, 0.0), (c - ro, c, q)] };
        prism_case("bent sheet", 0.03, t, open, s(0.0), s(t));
        // A quarter pie with one straight side tangent: a D half-slot, one end round, r = 10.
        let slot = |t: f64| { let r = 0.01 - t; vec![(0.0, -r, 0.0), (0.05 - t, -r, 0.0), (0.05 - t, r, 0.0), (0.0, r, 1.0)] };
        prism_case("half slot", 0.03, t, open, slot(0.0), slot(t));
        // A round met by a tangent wall and by a chord: tangent at one end only.
        let hook = |t: f64| { let r = 0.02 - t; let y = 0.01 - t; let x = (r * r - y * y).sqrt();
            let sweep = PI / 2.0 + (y / r).asin();
            vec![(-0.04 + t, -r, 0.0), (0.0, -r, (sweep / 4.0).tan()), (x, y, 0.0), (-0.04 + t, y, 0.0)] };
        prism_case("tangent and chord", 0.03, t, open, hook(0.0), hook(t));
    } }
}

/// Every chart moved inward by `t`, but for the faces `pick` names, by `odd`.
fn uneven(label: &str, body: &Fin, t: f64, odd: f64, pick: &dyn Fn(&geom::Surface<f64>) -> bool) {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let mut by: std::collections::BTreeMap<_, (Vec<_>, f64)> = std::collections::BTreeMap::new();
    let mut n = 0;
    for (k, f) in body.faces() {
        let odd_here = pick(body.face_surface(k).unwrap());
        n += usize::from(odd_here);
        by.entry(f.surface).or_insert((vec![], f.sense.signed(-if odd_here { odd } else { t }))).0.push(k);
    }
    let moves: Vec<_> = by.into_values().map(|(faces, distance)| topo::ChartMove { faces, distance }).collect();
    for door in ["general", "axial"] {
        let mut b = Body::clone(body);
        let got = guarded(|| {
            let r = if door == "general" { topo::offset_surfaces_together(&mut b, &moves, band, tol).map(|_| ()) }
                else { topo::offset_charts_together(&mut b, &moves, band, tol).map(|_| ()) };
            r.map(|()| (guarded(|| finished("moved", topo::Body::clone(&b), tol)).map(|_| ()), topo::Body::clone(&b))).map_err(|e| format!("{e}"))
        });
        match got {
            Err(p) => println!("{label} {door} odd={odd:e} n={n}: {p}"),
            Ok(Err(e)) => println!("{label} {door} odd={odd:e} n={n}: refused: {e}"),
            Ok(Ok((Err(e), _))) => println!("{label} {door} odd={odd:e} n={n}: BUILT INVALID {}", &e[..e.len().min(300)]),
            Ok(Ok((Ok(()), b))) => { let v = guarded(|| vol(&finished("moved", b, tol)).0); println!("{label} {door} odd={odd:e} n={n}: valid v={v:?}"); }
        }
    }
}

#[test]
fn p3_uneven() {
    let left = |s: &geom::Surface<f64>| matches!(s, geom::Surface::Plane { frame, .. } if frame.origin().x.abs() < 1e-9 && frame.axis().x.abs() > 0.5);
    let floor = |s: &geom::Surface<f64>| matches!(s, geom::Surface::Plane { frame, .. } if frame.origin().z.abs() < 1e-9 && frame.axis().z.abs() > 0.5);
    let round = |s: &geom::Surface<f64>| matches!(s, geom::Surface::Cylinder { .. });
    let odds = [0.0, 0.001, 0.0019, 0.002 - 1e-6, 0.002 - 1e-8, 0.002 - 2e-9, 0.002 - 5e-10, 0.002, 0.002 + 5e-10, 0.002 + 2e-9, 0.002 + 1e-8, 0.002 + 1e-6, 0.0021, 0.003, -0.001];
    let sets: &[(&str, &[(&[&str], f64)])] = &[
        ("one vertical", &[(&["z--"], 0.004)]),
        ("two bottom", &[(&["x--", "y--"], 0.004)]),
        ("ball corner", &[(&["z--", "x--", "y--"], 0.004)]),
    ];
    for (name, s) in sets { let b = rounded(B, s).unwrap(); for odd in odds {
        uneven(&format!("{name}/left"), &b, 0.002, odd, &left);
        uneven(&format!("{name}/floor"), &b, 0.002, odd, &floor);
        uneven(&format!("{name}/rounds"), &b, 0.002, odd, &round);
    } }
    // One chart alone.
    for (name, s) in sets { let b = rounded(B, s).unwrap(); for odd in [0.001, -0.001, 1e-10] {
        for (what, pick) in [("left", &left as &dyn Fn(&_) -> bool), ("floor", &floor)] {
            uneven(&format!("{name}/{what} ALONE"), &b, 0.0, odd, pick);
        }
    } }
}

#[test]
fn p6_interval() {
    use geom_core::{Interval, Real};
    let tol = Tol::witness();
    let iv = |x: f64| <Interval as Real>::from_f64(x);
    let sets: &[&[&str]] = &[&["x--"], &["z--"], &["x--", "y--"], &["x--", "x+-", "y--", "y+-"],
        &["z--", "z+-", "z++", "z-+", "x--", "x+-", "y--", "y+-"]];
    for names in sets {
        let home = finished("b", brick::<f64>(B[0], B[1], B[2], tol), tol);
        let pts: std::collections::BTreeMap<_, _> = home.vertex_points().collect();
        let edges: Vec<EdgeKey> = home.edges().map(|(k, _)| k).filter(|&e| { let (a, c) = home.edge_vertices(e).unwrap();
            names.iter().any(|n| on_edge(B, n, pts[&a]) && on_edge(B, n, pts[&c])) }).collect();
        let r = guarded(|| {
            let sharp = finished("b", brick::<Interval>(B[0], B[1], B[2], tol), tol);
            let f = fillet_edges(&sharp, &edges, iv(0.004), tol).map_err(|e| format!("fillet {e}"))?;
            let body = finished("r", Body::clone(&f.body), tol);
            let t0 = std::time::Instant::now();
            let s = topo::shell(&body, iv(0.002), tol).map_err(|e| { let d = format!("{e:?}"); format!("shell {e} ## {}", &d[..d.len().min(700)]) })?;
            let p = topo::mass_properties(&s.body, tol, topo::test_support::pinned_resolution(tol)).map_err(|e| format!("{e:?}"))?.enclosure;
            Ok::<_, String>(format!("built v={:?} [{:.1}s]", p.volume, t0.elapsed().as_secs_f32()))
        });
        println!("interval {names:?}: {r:?}");
    }
}

/// `poly` (counter-clockwise) with every side moved in by `t`.
fn inset_poly(poly: &[(f64, f64)], t: f64) -> Vec<(f64, f64)> {
    let n = poly.len();
    let line = |i: usize| { let (a, b) = (poly[i], poly[(i + 1) % n]); let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = dx.hypot(dy);
        let m = (-dy / l, dx / l); (m, m.0 * a.0 + m.1 * a.1 + t) };
    (0..n).map(|i| { let ((a, b), c) = line((i + n - 1) % n); let ((d, e), f) = line(i); let det = a * e - b * d;
        ((c * e - b * f) / det, (a * f - c * d) / det) }).collect()
}

/// The prism over `poly` from `z0` to `z1`, the sides `which` rounded at `r` along `z = z0`.
fn floor_round(poly: &[(f64, f64)], z0: f64, z1: f64, which: &[usize], r: f64) -> Result<Fin, String> {
    let tol = Tol::witness();
    let n = poly.len();
    let body = finished("prism", sweep::test_support::prism_at::<f64>(poly.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect(), z0, z1 - z0, tol), tol);
    let pts: std::collections::BTreeMap<_, _> = body.vertex_points().collect();
    let near = |p: Point3<f64>, q: (f64, f64)| (p.x - q.0).hypot(p.y - q.1) < 1e-9 && (p.z - z0).abs() < 1e-9;
    let edges: Vec<EdgeKey> = body.edges().map(|(k, _)| k).filter(|&e| { let (a, c) = body.edge_vertices(e).unwrap(); let (a, c) = (pts[&a], pts[&c]);
        which.iter().any(|&i| { let (p, q) = (poly[i], poly[(i + 1) % n]); (near(a, p) && near(c, q)) || (near(a, q) && near(c, p)) }) }).collect();
    if edges.len() != which.len() { return Err(format!("{} edges", edges.len())); }
    let f = fillet_edges(&body, &edges, r, tol).map_err(|e| format!("fillet: {e}"))?;
    Ok(finished("rounded", Body::clone(&f.body), tol))
}

#[test]
fn p2_corners() {
    let ngon = |n: usize, r: f64| (0..n).map(|i| { let a = 2.0 * PI * i as f64 / n as f64 + 0.1; (r * a.cos(), r * a.sin()) }).collect::<Vec<_>>();
    let ell = vec![(0.0, 0.0), (0.06, 0.0), (0.06, 0.02), (0.02, 0.02), (0.02, 0.06), (0.0, 0.06)];
    let kite = vec![(0.0, 0.0), (0.06, -0.01), (0.08, 0.05), (-0.01, 0.03)];
    let shapes: Vec<(&str, Vec<(f64, f64)>, Vec<Vec<usize>>)> = vec![
        ("triangle", ngon(3, 0.04), vec![vec![0, 1, 2], vec![0, 1]]),
        ("hexagon", ngon(6, 0.04), vec![(0..6).collect(), vec![0, 1], vec![0, 2]]),
        ("16-gon", ngon(16, 0.04), vec![(0..16).collect()]),
        ("kite", kite, vec![(0..4).collect(), vec![1, 2]]),
        ("ell", ell, vec![(0..6).collect(), vec![2, 3], vec![1, 2], vec![2]]),
    ];
    for (name, poly, sets) in &shapes { for which in sets { for t in [0.0005, 0.002, 0.0035] { for open in [false, true] {
        let label = format!("{name} {which:?} t={t} open={open}");
        let body = match guarded(|| floor_round(poly, 0.0, 0.03, which, 0.004)) { Ok(Ok(b)) => b, Ok(Err(e)) | Err(e) => { println!("{label}: operand {e}"); continue } };
        let small = guarded(|| floor_round(&inset_poly(poly, t), t, if open { 0.03 } else { 0.03 - t }, which, 0.004 - t));
        let want = small.ok().and_then(Result::ok).map(|c| vol(&body).0 - vol(&c).0);
        report(&label, &body, t, open.then_some((2, true, 0.03)), want, 0);
    } } } }
}

/// A block with a square pocket whose floor edges `which` are filled at `r`: concave rounds.
fn pocket(b: Bx, p: Bx, which: &[&str], r: f64) -> Result<Fin, String> {
    let tol = Tol::witness();
    let block = finished("block", brick::<f64>(b[0], b[1], b[2], tol), tol);
    let tool = finished("tool", brick::<f64>(p[0], p[1], (p[2].0, b[2].1 + 0.01), tol), tol);
    let cut = topo::subtract(&block, &tool, tol).map_err(|e| format!("subtract {e:?}"))?;
    let body: Fin = finished("pocketed", Body::clone(&cut.body().expect("a body").body), tol);
    let pts: std::collections::BTreeMap<_, _> = body.vertex_points().collect();
    let edges: Vec<EdgeKey> = body.edges().map(|(k, _)| k).filter(|&e| { let (a, c) = body.edge_vertices(e).unwrap();
        which.iter().any(|n| on_edge(p, n, pts[&a]) && on_edge(p, n, pts[&c])) }).collect();
    if edges.len() != which.len() { return Err(format!("{} edges", edges.len())); }
    let f = fillet_edges(&body, &edges, r, tol).map_err(|e| format!("fillet: {e}"))?;
    Ok(finished("rounded", Body::clone(&f.body), tol))
}

#[test]
fn p2_pockets() {
    let b: Bx = [(0.0, 0.08), (0.0, 0.07), (0.0, 0.05)];
    let p: Bx = [(0.02, 0.06), (0.02, 0.05), (0.02, 0.05)];
    for which in [&["x--"][..], &["x--", "y--"], &["x--", "x+-", "y--", "y+-"], &["z--"], &["z--", "x--", "y--"],
        &["z--", "z+-", "z++", "z-+", "x--", "x+-", "y--", "y+-"]] { for t in [0.0005, 0.002, 0.005] {
        let label = format!("pocket {which:?} t={t}");
        let body = match guarded(|| pocket(b, p, which, 0.004)) { Ok(Ok(b)) => b, Ok(Err(e)) | Err(e) => { println!("{label}: operand {e}"); continue } };
        let out = [(p[0].0 - t, p[0].1 + t), (p[1].0 - t, p[1].1 + t), (p[2].0 - t, p[2].1)];
        let want = guarded(|| pocket(inset(b, t, None), out, which, 0.004 + t)).ok().and_then(Result::ok).map(|c| vol(&body).0 - vol(&c).0);
        report(&label, &body, t, None, want, 0);
    } }
}

/// Flats that the inset uses up (`t > w - r`): nothing may build there.
#[test]
fn p5_narrow() {
    let sets: &[&[(&[&str], f64)]] = &[
        &[(&["x--"], 0.004)], &[(&["z--"], 0.004)], &[(&["x--", "y--"], 0.004)],
        &[(&["z--", "x--"], 0.004)], &[(&["z--", "x--", "y--"], 0.004)],
        &[(&["z--", "z++"], 0.004)],
    ];
    for s in sets { for d in [0.0045, 0.005, 0.0055, 0.0065] { for t in [0.0004, 0.0009, 0.0011, 0.0016, 0.0022] {
        if 2.0 * t >= d { continue }
        println!("flat left {:+.4}", d - 0.004 - t);
        block_case([(0.0, 0.06), (0.0, d), (0.0, 0.03)], s, t, None, 0);
    } } }
}

/// The creased bar, `extra` rounding a second, tangent corner so that no one axis carries it.
#[test]
fn p4_creases() {
    for extra in [false, true] { for crease in [5.0_f64, 30.0, 60.0, 70.0, 78.0, 78.46, 78.47, 79.0, 80.0, 85.0] { for t in [0.05, 0.2, 0.6] {
        let shape = |t: f64| -> Option<Vec<(f64, f64, f64)>> {
            let turn0 = (90.0 - crease).to_radians();
            let (l, r, x1) = (3.0, 1.0 - t, 3.0 + turn0.sin() - t);
            let u = x1 - l;
            if u <= 0.0 { return None }
            let turn = (u / r).asin();
            let mut v = vec![(l, t, (turn / 4.0).tan()), (x1, t + r - r * turn.cos(), 0.0), (x1, 3.0 - t, 0.0)];
            if extra { let q = (PI / 8.0).tan(); v.extend([(1.0, 3.0 - t, q), (t, 2.0, 0.0), (t, t, 0.0)]); } else { v.extend([(t, 3.0 - t, 0.0), (t, t, 0.0)]); }
            Some(v)
        };
        let outer = shape(0.0).unwrap();
        match shape(t) {
            Some(inner) => prism_case(&format!("crease {crease} extra={extra}"), 2.0, t, false, outer, inner),
            None => { print!("MUST REFUSE "); prism_case(&format!("crease {crease} extra={extra}"), 2.0, t, false, outer.clone(), outer) }
        }
    } } }
}
