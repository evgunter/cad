//! Review probes for PR 10073: the stated chart images of a mirrored body.
#![allow(clippy::all, dead_code, unused)]
use core::f64::consts::{FRAC_PI_2, FRAC_PI_3, PI, TAU};
use geom::{Curve3, Surface};
use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescription, EdgeDescriptionSpec, Pcurve, Structural};
use geom_core::{Band, Bounds, Interval, Point2, Point3, Real, Tol, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, SketchPlane};
use sweep::{PathLeg, RevolveAxis, path_sweep};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::{Body, EdgeKey, FinishedBody as _, Reflection};

fn tol() -> Tol { Tol::witness() }

pub trait S: geom_core::Decide + topo::AtRestPolicy + Bounds + geom_core::Certifies + geom_core::CertifiedBounds {}
impl<T: geom_core::Decide + topo::AtRestPolicy + Bounds + geom_core::Certifies + geom_core::CertifiedBounds> S for T {}

fn mirror<T: S>(b: &Body<T>, r: &Reflection<T>) -> Result<Body<T>, topo::TransformError> {
    topo::mirror_body(b, r, tol())
}

fn p<T: Real>(x: f64, y: f64) -> Point2<T> { Point2::new(T::from_f64(x), T::from_f64(y)) }

fn planes<T: S>() -> Vec<(&'static str, Reflection<T>)> {
    [
        ("x=0", [0.0; 3], [1.0, 0.0, 0.0]),
        ("y=0", [0.0; 3], [0.0, 1.0, 0.0]),
        ("z=.25", [0.0, 0.0, 0.25], [0.0, 0.0, 1.0]),
        ("obl", [0.1, -0.2, 0.4], [1.0, 2.0, 3.0]),
        ("gen", [0.2, -0.1, 0.3], [0.3, -0.5, 0.81]),
    ]
    .into_iter()
    .map(|(n, o, d)| {
        (n, Reflection::across(
            Point3::new(o[0], o[1], o[2]).map(T::from_f64),
            Vec3::new(d[0], d[1], d[2]).map(T::from_f64),
            tol(),
        ).unwrap())
    })
    .collect()
}

fn chain<T: S>(pts: Vec<(f64, f64, f64)>, legs: &[(u8, f64, f64, f64, f64)]) -> Option<Body<T>> {
    let lp = bulge_loop(pts.into_iter().map(|(x, y, b)| (p(x, y), T::from_f64(b))).collect());
    let prof = Profile::new(SketchPlane::<T>::xy(), vec![lp]).validate(tol()).unwrap();
    let legs: Vec<PathLeg<T>> = legs.iter().map(|&(k, a, ang, dx, dy)| if k == 0 {
        PathLeg::Line { length: T::from_f64(a) }
    } else {
        PathLeg::Turn { axis: RevolveAxis { origin: p(a, 0.0), dir: Vec2::new(T::from_f64(dx), T::from_f64(dy)) }, angle: T::from_f64(ang) }
    }).collect();
    match path_sweep(&prof, &legs, tol()) {
        Ok(t) => Some((*t.body).clone()),
        Err(e) => { println!("   chain does not build: {e}"); None }
    }
}

fn bodies<T: S>() -> Vec<(&'static str, Body<T>)> {
    let d = || vec![(-0.5, -0.5, 0.0), (0.5, -0.5, 0.0), (0.5, 0.5, 0.0), (-0.5, 0.5, 1.0)];
    let circ = |c: f64| vec![(c - 0.5, 0.0, 1.0), (c + 0.5, 0.0, 1.0)];
    let tri = || vec![(-0.5, -0.4, 0.0), (0.7, -0.3, 0.0), (0.1, 0.6, 0.0)];
    let mut v = vec![
        ("L of D", chain(d(), &[(0, 2.0, 0.0, 0.0, 0.0), (1, 3.0, FRAC_PI_2, 0.0, 1.0), (0, 2.0, 0.0, 0.0, 0.0)])),
        ("L of tri (cones)", chain(tri(), &[(0, 1.0, 0.0, 0.0, 0.0), (1, 2.5, 1.1, 0.0, 1.0), (0, 1.0, 0.0, 0.0, 0.0)])),
        ("S of disc (tori)", chain(circ(0.0), &[(1, 3.0, 2.2, 0.0, 1.0), (1, -2.0, -1.9, 0.0, 1.0)])),
        ("S of tri", chain(tri(), &[(1, 3.0, 2.2, 0.0, 1.0), (1, -2.0, -1.9, 0.0, 1.0)])),
        ("long turn disc", chain(circ(0.0), &[(0, 0.5, 0.0, 0.0, 0.0), (1, 1.6, 4.0, 0.0, 1.0), (0, 0.4, 0.0, 0.0, 0.0)])),
    ].into_iter().filter_map(|(n, b)| b.map(|b| (n, b))).collect::<Vec<_>>();
    v
}

fn plate<T: S>(r: f64) -> Option<Body<T>> {
    // a small rounded plate, every edge filleted
    let (hx, hy, q) = (1.0, 0.6, 0.3);
    let b = (PI / 8.0).tan();
    let pts = vec![
        (-hx + q, -hy, 0.0), (hx - q, -hy, b), (hx, -hy + q, 0.0), (hx, hy - q, b),
        (hx - q, hy, 0.0), (-hx + q, hy, b), (-hx, hy - q, 0.0), (-hx, -hy + q, b),
    ];
    let lp = bulge_loop(pts.into_iter().map(|(x, y, b)| (p(x, y), T::from_f64(b))).collect());
    let body = sweep::test_support::extruded(SketchPlane::<T>::xy(), vec![lp], T::from_f64(0.5), tol());
    let body = topo::test_support::finished("plate", body, tol());
    let mut edges = topo::query::all_edges(&body);
    edges.sort_unstable();
    match sweep::blend::fillet_edges(&body, &edges, T::from_f64(r), tol()) {
        Ok(f) => Some((*f.body).clone()),
        Err(e) => { println!("   plate does not fillet: {e:?}"); None }
    }
}

fn curve_of<T: S>(b: &Body<T>, e: EdgeKey) -> &geom_brep::EdgeCurve<T> {
    b.get_curve_geom(b.get_edge(e).unwrap().curve).unwrap().certified().unwrap()
}

fn mid<T: Bounds>(x: T) -> f64 { 0.5 * (x.lo() + x.hi()) }

/// Tier 3's findings, one per line, or none.
fn findings<T: S>(b: &Body<T>) -> Vec<String> {
    match topo::geometric(b, tol()) { Ok(_) => vec![], Err(f) => f.iter().map(|x| format!("{x:?}").chars().take(230).collect()).collect() }
}

#[derive(Default, Debug)]
struct Tally { rows: usize, projected: usize, on: std::collections::BTreeMap<String, usize>, worst_under: f64, worst_carried: f64, worst_fresh: f64, worst_gap: f64 }

/// Every stated analytic image against the mint's and the half-edge rows'.
fn stated_images<T: S>(b: &Body<T>, t: &mut Tally) {
    let band = Band::linear(tol()).unwrap();
    let edges: Vec<EdgeKey> = b.edges().map(|(k, _)| k).collect();
    for e in edges {
        let c = curve_of(b, e);
        let mut stated: Vec<(geom_brep::SurfaceKey, Pcurve<T>)> = vec![];
        match c.description() {
            EdgeDescription::Intersection { pair, selector: CurveSelector::Structural(Structural::SharedRow(r)) } => {
                for k in pair.keys() { stated.push((k, r.image_on(*pair, k).unwrap().clone())); }
            }
            EdgeDescription::Chart(ch) if matches!(ch.pcurve, Pcurve::Projected(_)) => { t.projected += 1; stated.push((ch.surface, ch.pcurve.clone())) }
            _ => continue,
        }
        let mut analytic = false;
        for (k, img) in &stated {
            let s = b.get_surface(*k).unwrap();
            if matches!(s, Surface::Plane { .. } | Surface::Nurbs(_) | Surface::Approx(_)) { continue }
            analytic = true;
            *t.on.entry(format!("{:?}", s.kind())).or_default() += 1;
            let (t0, t1) = c.params();
            let edge = b.get_edge(e).unwrap();
            for he in [edge.he_plus, edge.he_minus] {
                if b.get_face(b.face_of_half_edge(he).unwrap()).unwrap().surface != *k { continue }
                let row = b.pcurve(he).expect("a completed row");
                for x in [t0, geom::mid_param(t0, t1), t1] {
                    let (q, r) = (img.eval(x), row.pcurve().eval(x));
                    let gap = (mid(q.x) - mid(r.x)).abs().max((mid(q.y) - mid(r.y)).abs());
                    t.worst_gap = t.worst_gap.max(gap);
                }
            }
        }
        if !analytic { continue }
        t.rows += 1;
        // The certificate carried, against the certificate this edge earns.
        let desc = c.restated_spec().description;
        let carried = format!("{:?}", c.certificate());
        let mut fresh = b.clone();
        fresh.restate_stored_edge(e, desc, tol()).unwrap_or_else(|x| panic!("{e:?} does not restate: {x:?}"));
        let fresh = format!("{:?}", curve_of(&fresh, e).certificate());
        let num = |s: &str| -> f64 {
            let t = s.split("max_residual: ").nth(1).unwrap();
            t.split(|c: char| !(c.is_ascii_digit() || ".-e+".contains(c))).filter_map(|w| w.parse::<f64>().ok()).fold(0.0, f64::max)
        };
        let (a, f) = (num(&carried), num(&fresh));
        t.worst_carried = t.worst_carried.max(a);
        t.worst_fresh = t.worst_fresh.max(f);
        t.worst_under = t.worst_under.max(f - a);
    }
}

fn shared_rows<T: S>(scalar: &str) {
    let mut all = bodies::<T>();
    if let Some(b) = plate::<T>(0.1) { all.push(("plate", b)); }
    let mut bad = vec![];
    for (name, body) in &all {
        let src = findings(body);
        let mut s = Tally::default();
        stated_images(body, &mut s);
        println!("[{scalar}] {name}: source findings {}, {s:?}", src.len());
        for (at, r) in planes::<T>() {
            let img = match mirror(body, &r) { Ok(i) => i, Err(e) => { println!("[{scalar}] {name} across {at}: REFUSED BY THE MAP {e:?}"); bad.push(format!("{name}/{at} map")); continue } };
            let img = match topo::test_support::completed(img, tol()) { Ok(i) => i, Err(e) => { println!("[{scalar}] {name} across {at}: rows {e:?}"); bad.push(format!("{name}/{at} rows")); continue } };
            let f = findings(&img);
            let mut t = Tally::default();
            if f.is_empty() { stated_images(&img, &mut t); }
            println!("[{scalar}] {name} across {at}: findings {} {:?}; {t:?}", f.len(), f.first());
            if f.len() > src.len() { bad.push(format!("{name}/{at} tier3")); }
            // back again
            if let Ok(b) = mirror(&img, &r) {
                let b = topo::test_support::completed(b, tol()).unwrap();
                let f = findings(&b);
                if f.len() > src.len() { bad.push(format!("{name}/{at} back {:?}", f.first())); }
            } else { bad.push(format!("{name}/{at} back map")); }
        }
    }
    println!("[{scalar}] BAD {bad:#?}");
}

#[test] fn shared_rows_f64() { shared_rows::<f64>("f64") }
#[test] fn shared_rows_interval() { shared_rows::<Interval>("Interval") }

// ---------------------------------------------------------------- images

fn refl(m: &geom_core::Affine3<f64>, s: &Surface<f64>) -> Surface<f64> {
    let fr = |f: &geom::Frame<f64>| geom::Frame::new(m.transform_point(f.origin()), m.linear * f.axis(), m.linear * f.u_ref());
    match s {
        Surface::Cylinder { frame, radius } => Surface::Cylinder { frame: fr(frame), radius: *radius },
        Surface::Cone { frame, half_angle } => Surface::Cone { frame: fr(frame), half_angle: *half_angle },
        Surface::Sphere { frame, radius } => Surface::Sphere { frame: fr(frame), radius: *radius },
        Surface::Torus { frame, ring } => Surface::Torus { frame: fr(frame), ring: *ring },
        _ => unreachable!(),
    }
}
fn reflc(m: &geom_core::Affine3<f64>, c: &Curve3<f64>) -> Curve3<f64> {
    let fr = |f: &geom::Frame<f64>| geom::Frame::new(m.transform_point(f.origin()), -(m.linear * f.axis()), m.linear * f.u_ref());
    match c {
        Curve3::Circle(k) => Curve3::Circle(geom::Circle::new(fr(&k.frame()), geom_core::Size::fixture(k.radius()))),
        Curve3::Nurbs(n) => {
            let ctl: Vec<_> = n.control().iter().map(|q| m.transform_point(*q)).collect();
            Curve3::Nurbs(std::sync::Arc::new(geom::NurbsCurve3::new(n.knot_values().clone(), ctl, n.weights().to_vec()).unwrap()))
        }
        _ => unreachable!(),
    }
}

/// The oblique circle through `at` on the unit sphere, its plane normal `n`.
fn sphere_circle(at: Vec3<f64>, n: Vec3<f64>) -> Curve3<f64> {
    let n = n.normalize();
    let c = n * at.dot(n);
    let u = at - c;
    Curve3::Circle(geom::Circle::new(geom::Frame::new(Point3::origin() + c, n, u.normalize()), geom_core::Size::fixture(u.norm())))
}

#[test]
fn placed_again_is_the_rows_image() {
    use geom_brep::{PcurveCache, SingularEnds, chart_pcurve_over, chart_pcurve_over_ends};
    let band = Band::linear(tol()).unwrap();
    let up = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let sphere = Surface::Sphere { frame: up, radius: geom::Radius::fixture(1.0, tol()) };
    let ring = Surface::Torus { frame: up, ring: geom::RingTorus::fixture(2.0, 0.5, tol()) };
    let mut cases: Vec<(String, Surface<f64>, Curve3<f64>, (f64, f64), SingularEnds)> = vec![];
    let none = SingularEnds::default();
    for i in 0..60 {
        let f = i as f64;
        let (a, b) = (0.37 * f, 0.7 * (0.9 * f).sin());
        let at = Vec3::new(b.cos() * a.cos(), b.cos() * a.sin(), b.sin());
        let n = Vec3::new((1.3 * f).cos(), (0.7 * f).sin(), 0.8 * (2.1 * f).cos());
        for (t0, t1) in [(0.0, 1.0), (1.0, 4.0), (0.0, TAU), (-2.0, 0.5), (5.0, 9.0)] {
            cases.push((format!("sphere {i} ({t0},{t1})"), sphere.clone(), sphere_circle(at, n), (t0, t1), none));
        }
        // through the pole at t = 0
        let n = Vec3::new((1.3 * f).cos(), (1.3 * f).sin(), 0.2 + 0.1 * (f % 7.0));
        for z in [1.0, -1.0] {
            let c = sphere_circle(Vec3::new(0.0, 0.0, z), n);
            cases.push((format!("pole {z} {i} leaves"), sphere.clone(), c.clone(), (0.0, 1.5), SingularEnds { start: true, end: false }));
            cases.push((format!("pole {z} {i} arrives"), sphere.clone(), c.clone(), (-1.5, 0.0), SingularEnds { start: false, end: true }));
            cases.push((format!("pole {z} {i} whole"), sphere.clone(), c, (0.0, TAU), SingularEnds { start: true, end: true }));
        }
    }
    // Villarceau circles: centre R at the axis plane, radius R, tilt asin(r/R)
    for i in 0..24 {
        let a = i as f64 * TAU / 24.0;
        for s in [1.0, -1.0] {
            let tilt = (0.5f64 / 2.0).asin() * s;
            let dir = Vec3::new(a.cos(), a.sin(), 0.0);
            let side = Vec3::new(-a.sin(), a.cos(), 0.0);
            let n = Vec3::unit_z() * tilt.cos() + dir * tilt.sin();
            let c = Curve3::Circle(geom::Circle::new(geom::Frame::new(Point3::origin() + side * 0.5, n.normalize(), side), geom_core::Size::fixture(2.0)));
            cases.push((format!("villarceau {i} {s}"), ring.clone(), c, (0.3, 2.3), none));
        }
    }
    let (mut kinds, mut worst, mut bad, mut source_refused) = (std::collections::BTreeMap::<String, usize>::new(), 0.0f64, vec![], 0);
    for (what, s, c, (t0, t1), ends) in &cases {
        let src = match chart_pcurve_over_ends(c, *t0, *t1, *ends, s, band) { Ok(p) => p, Err(e) => { source_refused += 1; *kinds.entry(format!("source refused: {}", format!("{e:?}").chars().take(90).collect::<String>())).or_default() += 1; continue } };
        let k0 = PcurveCache::certify(src.clone(), *t0, *t1, c, s, band);
        for (at, r) in planes::<f64>() {
            let m = r.to_affine();
            let (ms, mc) = (refl(&m, s), reflc(&m, c));
            let want = chart_pcurve_over_ends(&mc, *t0, *t1, *ends, &ms, band);
            let got = src.placed_again(&mc, (*t0, *t1), &ms, band);
            match (want, got) {
                (Ok(w), Ok(g)) => {
                    *kinds.entry(format!("{} -> {}", if matches!(src, Pcurve::Projected(_)) { "projected" } else { "closed" }, if matches!(g, Pcurve::Projected(_)) { "projected" } else { "closed" })).or_default() += 1;
                    for x in [0.0, 0.3, 0.5, 0.9, 1.0] {
                        let t = t0 + (t1 - t0) * x;
                        let (a, b) = (w.eval(t), g.eval(t));
                        let d = (a.x - b.x).abs().max((a.y - b.y).abs());
                        worst = worst.max(d);
                        if d > 1e-9 { bad.push(format!("{what} {at}: {a:?} {b:?}")); }
                    }
                    let k1 = PcurveCache::certify(g, *t0, *t1, &mc, &ms, band);
                    if k0.is_ok() != k1.is_ok() { bad.push(format!("{what} {at}: source certifies {} image {:?}", k0.is_ok(), k1.map(|_| ()))); }
                }
                (w, g) => if w.is_ok() || g.is_ok() || true { bad.push(format!("{what} {at}: want {:?} got {:?}", w.map(|_| ()), g.map(|_| ()))) },
            }
        }
    }
    println!("cases {} source refused {source_refused} {kinds:#?} worst {worst:e} bad {} {:#?}", cases.len(), bad.len(), bad.iter().take(12).collect::<Vec<_>>());
}

// ------------------------------------------- a body stating a projected image

/// The unit ball with an oblique circle drawn on its one sphere record,
/// through a vertex made on its seam: a face either side, one surface, so
/// the edge is described in the sphere's chart and its image is projected.
fn drawn_ball<T: S>(lat: f64, tilt: f64) -> Option<Body<T>> {
    let mut body = sweep::test_support::ball_poled_z_at::<T>(T::one(), Vec3::new(T::zero(), T::zero(), T::zero()), tol());
    let seam = body.edges().map(|(k, _)| k).next().unwrap();
    println!("   ball: {} faces {} edges", body.faces().count(), body.edges().count());
    let (t0, t1) = curve_of(&body, seam).params();
    let t = t0 + (t1 - t0) * T::from_f64(lat);
    let made = body.split_edge(seam, t, tol()).unwrap();
    let v = *body.get_point(made.point).unwrap();
    let c = curve_of(&body, seam);
    // the meridian's direction at v, and a circle tangent to it there
    let h = T::from_f64(1e-4);
    let _ = h;
    let vv = Vec3::new(v.x, v.y, v.z);
    let z = Vec3::new(T::zero(), T::zero(), T::one());
    let along = (z - vv * vv.dot(z)).normalize();
    let across = vv.cross(along);
    let n = vv * T::from_f64(tilt.cos()) + across * T::from_f64(tilt.sin());
    let d = vv.dot(n);
    let u = vv - n * d;
    let circle = |n: Vec3<T>, u: Vec3<T>| Curve3::Circle(geom::Circle::new(geom::Frame::new(Point3::origin() + n * d, n, u.normalize()), geom_core::Size::new(T::from_f64(tilt.sin().abs())).unwrap()));
    for he in [made.he_plus, body.get_half_edge(made.he_minus).unwrap().next] {
        for flip in [false, true] {
            let mut b = body.clone();
            let key = b.get_face(b.face_of_half_edge(he).unwrap()).unwrap().surface;
            let n = if flip { -n } else { n };
            let c = Curve3::Circle(geom::Circle::new(geom::Frame::new(Point3::origin() + (vv - u), n, u.normalize()), geom_core::Size::new(T::from_f64(tilt.sin().abs())).unwrap()));
            let spec = EdgeCurveSpec { description: EdgeDescriptionSpec::chart(key), carrier: c, param_start: T::zero(), param_end: T::tau() };
            match b.mef(MefSite::Chords { he1: he, he2: he }, spec, FaceSurface::Inherit, tol()) {
                Err(e) => println!("   mef: {}", format!("{e:?}").chars().take(200).collect::<String>()),
                Ok(m) => {
                    let e = m.edge;
                    let image = curve_of(&b, e).description().chart().map(|c| matches!(c.pcurve, Pcurve::Projected(_)));
                    match topo::test_support::completed(b, tol()) {
                        Err(e) => println!("   rows: {}", format!("{e:?}").chars().take(200).collect::<String>()),
                        Ok(b) => {
                            let f = findings(&b);
                            println!("   lat {lat} tilt {tilt} flip {flip}: projected {image:?}; findings {f:?}");
                            if f.iter().all(|x| x.contains("MergeableFacesAtRest") || x.contains("JoinableVertex")) { return Some(b) }
                        }
                    }
                }
            }
        }
    }
    None
}

fn projected_bodies<T: S>(scalar: &str) {
    let mut asked = 0;
    for lat in [0.2, 0.45, 0.7] {
        for tilt in [0.3, -0.3, 0.8, -0.8] {
            let Some(b) = drawn_ball::<T>(lat, tilt) else { println!("[{scalar}] {lat} {tilt}: no body"); continue };
            let src = findings(&b);
            let mut t = Tally::default();
            stated_images(&b, &mut t);
            for (at, r) in planes::<T>() {
                asked += 1;
                match mirror(&b, &r) {
                    Err(e) => println!("[{scalar}] {lat} {tilt} {at}: MAP REFUSED {e:?}"),
                    Ok(i) => match topo::test_support::completed(i, tol()) {
                        Err(e) => println!("[{scalar}] {lat} {tilt} {at}: ROWS {e:?}"),
                        Ok(i) => {
                            let f = findings(&i);
                            let mut u = Tally::default();
                            if f.len() == src.len() { stated_images(&i, &mut u); }
                            println!("[{scalar}] {lat} {tilt} {at}: source {} image {} {}; src {t:?} image {u:?}", src.len(), f.len(), if f.len() == src.len() { "ok".into() } else { format!("RED {f:?}") });
                        }
                    },
                }
            }
        }
    }
    println!("[{scalar}] asked {asked}");
}
#[test] fn projected_bodies_f64() { projected_bodies::<f64>("f64") }
#[test] fn projected_bodies_interval() { projected_bodies::<Interval>("Interval") }

#[test]
fn under_a_motion_on_a_mirrors_refusal() {
    let e = Tol::witness();
    let refusal = topo::MoveError::Map(topo::TransformError::Unplaced {
        edge: EdgeKey::default(),
        refusal: geom_brep::PcurveCertifyError::UnsupportedChart { chart: geom::SurfaceKind::Sphere },
    });
    let got = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| refusal.under_a_motion()));
    println!("under_a_motion on Unplaced: {}", if got.is_err() { "PANICS" } else { "typed" });
}

// --------------------------------------------------- finished doors, end to end

fn short<E: core::fmt::Debug>(e: E) -> String { format!("{e:?}").chars().take(260).collect() }

/// A finished body through `mirrored`, then what readers of the image do.
#[test]
fn finished_mirrors_and_their_readers() {
    let mut all = bodies::<f64>();
    all.push(("plate", plate::<f64>(0.1).unwrap()));
    for (name, b) in all {
        let done = topo::test_support::finished(name, b, tol());
        for (at, r) in planes::<f64>() {
            let img = match done.mirrored(&r, tol()) { Ok(i) => i, Err(e) => { println!("[e2e] {name} {at}: mirrored refuses {}", short(e)); continue } };
            let f = findings(&img);
            println!("[e2e] {name} {at}: `mirrored` answers a finished body; tier 3 on it: {} findings {:?}", f.len(), f.first());
            let m = topo::mass_properties(&img, tol(), topo::test_support::pinned_resolution(tol())).map(|m| m.enclosure.volume);
            let m0 = topo::mass_properties(&done, tol(), topo::test_support::pinned_resolution(tol())).map(|m| m.enclosure.volume);
            println!("      volume {} against {}", short(m), short(m0));
            let away = topo::test_support::finished("far block", sweep::test_support::brick::<f64>((40.0, 41.0), (0.0, 1.0), (0.0, 1.0), tol()), tol());
            let say = |r: Result<topo::boolean::BooleanResult<f64>, topo::boolean::BooleanError>| match r { Ok(_) => "ok".to_string(), Err(e) => short(e) };
            println!("      union far block: source {} image {}", say(topo::union(&done, &away, tol())), say(topo::union(&img, &away, tol())));
            // a block over the body's middle
            let c = img.edges().map(|(e, _)| curve_of(&img, e).mid_point()).fold((Vec3::new(0.0, 0.0, 0.0), 0.0), |(a, n), q| (a + Vec3::new(q.x, q.y, q.z), n + 1.0));
            let c0 = done.edges().map(|(e, _)| curve_of(&done, e).mid_point()).fold((Vec3::new(0.0, 0.0, 0.0), 0.0), |(a, n), q| (a + Vec3::new(q.x, q.y, q.z), n + 1.0));
            let cut = |c: Vec3<f64>| topo::test_support::finished("block", sweep::test_support::brick::<f64>((c.x - 9.0, c.x + 0.013), (c.y - 9.0, c.y + 9.0), (c.z - 9.0, c.z + 9.0), tol()), tol());
            println!("      halved: source {} image {}", say(topo::subtract(&done, &cut(c0.0 * (1.0 / c0.1)), tol())), say(topo::subtract(&img, &cut(c.0 * (1.0 / c.1)), tol())));
            let mv = geom_core::RigidMotion::translation(Vec3::new(0.3, 1.0 / 3.0, -0.7)).unwrap();
            println!("      moved: {:?}", img.moved(&mv, tol()).map(|b| findings(&b).len()).map_err(short));
            println!("      mirrored back: {:?}", img.mirrored(&r, tol()).map(|b| findings(&b).len()).map_err(short));
        }
    }
}

/// `revert` alone, on a body whose shared rows lie on a plane.
#[test]
fn revert_and_a_shared_rows_plane_image() {
    for (name, b) in bodies::<f64>() {
        let r = topo::test_support::completed(b.revert().unwrap(), tol()).unwrap();
        let f: Vec<_> = findings(&r).into_iter().filter(|x| x.contains("EdgeCertification")).collect();
        println!("[revert] {name}: {} edge findings {:?}", f.len(), f.first());
    }
}

/// A source whose stated image is wrong, planted, and its mirror.
#[test]
fn a_wrong_stated_image_mirrored() {
    use geom_brep::{AxisMap, ChartMap, SharedRow};
    let b = plate::<f64>(0.1).unwrap();
    let r = planes::<f64>().remove(4).1;
    for (what, du, dv) in [("u + 0.3", 0.3, 0.0), ("u + 2pi", TAU, 0.0), ("v + 0.01", 0.0, 0.01)] {
        let mut wrong = b.clone();
        let e = b.edges().map(|(k, _)| k).find(|&e| matches!(curve_of(&b, e).description(), EdgeDescription::Intersection { selector: CurveSelector::Structural(_), .. })).unwrap();
        let c = curve_of(&b, e).clone();
        let EdgeDescription::Intersection { pair, selector: CurveSelector::Structural(Structural::SharedRow(row)) } = c.description() else { unreachable!() };
        let [ka, kb] = pair.keys();
        let shift = |p: &Pcurve<f64>| p.map_affine(ChartMap { u: AxisMap::shift(du), v: AxisMap::shift(dv) }).unwrap();
        let bad = SharedRow::new(*pair, (ka, shift(row.image_on(*pair, ka).unwrap())), (kb, row.image_on(*pair, kb).unwrap().clone())).unwrap();
        let bad = c.carried(c.stored_carrier().clone(), 1.0, EdgeDescription::Intersection { pair: *pair, selector: CurveSelector::Structural(Structural::SharedRow(bad)) }, c.authority());
        topo::test_support::plant_curve(&mut wrong, e, bad);
        let src = findings(&wrong);
        let img = topo::test_support::completed(mirror(&wrong, &r).unwrap(), tol()).unwrap();
        println!("[wrong] {what}: source {} {:?}; mirror {} {:?}", src.len(), src.first(), findings(&img).len(), findings(&img).first());
    }
}
