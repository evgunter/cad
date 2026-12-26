//! Review probes (report branch only): bodies with spheroid faces, sound
//! and unsound, asked of tier 3 and of the embedding. Each test prints a
//! table and asserts nothing; the report reads the tables.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;

use geom::{SpheroidRadii, Surface, SurfaceKind};
use geom_core::{
    Arc2, Dual64, Ellipse2, Interval, Point2, Real, RigidMotion, Sym, Tol, UnitVec2, UnitVec3,
    Vec2, Vec3,
};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{Revolution, RevolveAxis};
use topo::{Body, LeafBody as _};

type Found = Result<(), Vec<topo::ValidationError>>;

trait Lane: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy {
    fn tier_3(body: &Body<Self>) -> Found;
}
macro_rules! lane {
    ($scalar:ty, $door:path) => {
        impl Lane for $scalar {
            fn tier_3(body: &Body<Self>) -> Found {
                $door(body, tol())
            }
        }
    };
}
lane!(f64, topo::validate_geometric);
lane!(Interval, topo::validate_geometric);
lane!(Dual64, topo::validate_geometric_structural);
lane!(Sym<f64>, topo::validate_geometric);
lane!(Sym<Interval>, topo::validate_geometric);

fn tol() -> Tol {
    Tol::witness()
}

fn arc<T: Real>(x: f64, (a, c): (f64, f64), sweep: f64) -> Segment<T> {
    let at = T::from_f64;
    let centre = Point2::new(at(x), T::zero());
    if a == c {
        return Segment::Arc(Arc2 {
            centre,
            radius: at(a),
            sweep: at(sweep),
        });
    }
    Segment::Ellipse(Ellipse2 {
        centre,
        principal: UnitVec2::exact_x(),
        semi_u: at(a),
        semi_v: at(c),
        sweep: at(sweep),
    })
}

fn half<T: geom_core::Decide>(x: f64, radii: (f64, f64)) -> ProfileLoop<T> {
    let p = |y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
    RawLoop::new([
        (p(-radii.1), arc(x, radii, PI)),
        (p(radii.1), Segment::Line),
    ])
}

fn dome<T: geom_core::Decide>(x: f64, (a, c): (f64, f64)) -> ProfileLoop<T> {
    let p = |r: f64, y: f64| Point2::new(T::from_f64(x + r), T::from_f64(y));
    RawLoop::new([
        (p(0.0, 0.0), Segment::Line),
        (p(a, 0.0), arc(x, (a, c), PI / 2.0)),
        (p(0.0, c), Segment::Line),
    ])
}

/// The band of the spheroid between the latitudes `lo` and `hi`, closed on
/// two cones `cone` high (planes at zero).
fn zone<T: geom_core::Decide>(
    x: f64,
    (a, c): (f64, f64),
    (lo, hi): (f64, f64),
    cone: f64,
) -> ProfileLoop<T> {
    let p = |r: f64, y: f64| Point2::new(T::from_f64(x + r), T::from_f64(y));
    RawLoop::new([
        (p(0.0, c * lo.sin() - cone), Segment::Line),
        (p(a * lo.cos(), c * lo.sin()), arc(x, (a, c), hi - lo)),
        (p(a * hi.cos(), c * hi.sin()), Segment::Line),
        (p(0.0, c * hi.sin() + cone), Segment::Line),
    ])
}

/// A bowl: the upper half of the spheroid `outer` less that of `inner`.
fn bowl<T: geom_core::Decide>(outer: (f64, f64), inner: (f64, f64)) -> ProfileLoop<T> {
    let p = |r: f64, y: f64| Point2::new(T::from_f64(r), T::from_f64(y));
    RawLoop::new([
        (p(inner.0, 0.0), Segment::Line),
        (p(outer.0, 0.0), arc(0.0, outer, PI / 2.0)),
        (p(0.0, outer.1), Segment::Line),
        (p(0.0, inner.1), arc(0.0, inner, -PI / 2.0)),
    ])
}

fn try_revolved<T: Lane>(lp: ProfileLoop<T>, x: f64, turn: Revolution<f64>) -> Result<Body<T>, String> {
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .map_err(|e| format!("profile: {e:?}"))?;
    let axis = RevolveAxis {
        origin: Point2::new(T::from_f64(x), T::zero()),
        dir: Vec2::new(T::zero(), T::one()),
    };
    let turn = match turn {
        Revolution::Full => Revolution::Full,
        Revolution::Partial(by) => Revolution::Partial(T::from_f64(by)),
    };
    sweep::revolve(&vp, axis, turn, tol())
        .map(|r| r.body.into_body())
        .map_err(|e| format!("revolve: {e:?}"))
}

fn short(s: &str) -> String {
    let s: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    s.chars().take(230).collect()
}

/// Tier 3's answer in a word, and how long it took.
fn asked<T: Lane>(body: &Body<T>) -> (String, f64) {
    let t = Instant::now();
    let got = catch_unwind(AssertUnwindSafe(|| T::tier_3(body)));
    let secs = t.elapsed().as_secs_f64();
    let said = match got {
        Ok(Ok(())) => "PASS".to_string(),
        Ok(Err(found)) => format!(
            "REFUSED x{}: {}",
            found.len(),
            short(&found.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(" || "))
        ),
        Err(_) => "PANIC".to_string(),
    };
    (said, secs)
}

fn embedding(body: &Body<f64>) -> String {
    let got = catch_unwind(AssertUnwindSafe(|| {
        let of = match topo::geometric(body, tol()) {
            Ok(of) => of,
            Err(e) => return format!("no tier 3: {}", short(&format!("{e:?}"))),
        };
        let budgets = topo::clearance::Budgets {
            max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        };
        let faces = body.faces().map(|(face, _)| face).collect();
        let v = topo::clearance::embedded(&of, faces, geom_core::Band::linear(tol()).unwrap(), budgets)
            .verdict;
        short(&format!("{v:?}"))
    }));
    got.unwrap_or_else(|_| "PANIC".to_string())
}

const TURNS: [Revolution<f64>; 3] = [
    Revolution::Full,
    Revolution::Partial(1.0),
    Revolution::Partial(4.0),
];

fn shapes<T: geom_core::Decide>(x: f64, r: (f64, f64)) -> Vec<(&'static str, ProfileLoop<T>)> {
    vec![
        ("whole", half(x, r)),
        ("dome", dome(x, r)),
        ("zone", zone(x, r, (-0.6, 0.6), 0.0)),
        ("high zone", zone(x, r, (0.9, 1.4), 0.0)),
        ("bud", zone(x, r, (-0.6, 0.6), 0.8 * r.1)),
    ]
}

/// The radii the sound bodies are asked at: `(least, ratio)`.
fn radii_grid() -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for least in [1e-3, 0.05, 1.0, 5.0] {
        for ratio in [1.0, 1.5, 10.0, 30.0, 100.0] {
            out.push((least, least * ratio));
            if ratio != 1.0 {
                out.push((least * ratio, least));
            }
        }
    }
    out
}

fn sound_at<T: Lane>(scalar: &str, grid: &[(f64, f64)], xs: &[f64], turns: &[Revolution<f64>]) {
    println!("## sound bodies at {scalar}, eps {:e}", tol().eps());
    for &r in grid {
        for &x in xs {
            for (name, lp) in shapes::<T>(x, r) {
                for &turn in turns {
                    let what = format!("{scalar} | {r:?} | x={x} | {name} | {turn:?}");
                    match catch_unwind(AssertUnwindSafe(|| try_revolved(lp.clone(), x, turn))) {
                        Ok(Ok(body)) => {
                            let (said, secs) = asked(&body);
                            println!("{what} | {secs:.2}s | {said}");
                        }
                        Ok(Err(e)) => println!("{what} | - | BUILD {}", short(&e)),
                        Err(_) => println!("{what} | - | BUILD PANIC"),
                    }
                }
            }
        }
    }
}

#[test]
fn sound_f64() {
    sound_at::<f64>("f64", &radii_grid(), &[0.0], &TURNS);
}

#[test]
fn sound_f64_far() {
    let grid = [(1.0, 1.0), (1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0), (0.05, 5.0), (5.0, 0.05)];
    sound_at::<f64>("f64", &grid, &[990.0, 985.0, 60.0], &TURNS);
}

fn small_grid() -> Vec<(f64, f64)> {
    vec![(1.0, 1.0), (1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0), (1.0, 100.0), (100.0, 1.0), (1e-3, 1e-2)]
}

#[test]
fn sound_interval() {
    sound_at::<Interval>("Interval", &small_grid(), &[0.0], &[Revolution::Full, Revolution::Partial(1.0)]);
}

#[test]
fn sound_dual() {
    sound_at::<Dual64>("Dual64", &small_grid(), &[0.0], &[Revolution::Full, Revolution::Partial(1.0)]);
}

#[test]
fn sound_sym() {
    let grid = [(1.0, 1.0), (1.0, 1.5), (10.0, 1.0)];
    let s: Vec<_> = vec![Revolution::Full, Revolution::Partial(1.0)];
    sound_at::<Sym<f64>>("Sym<f64>", &grid, &[0.0], &s);
}

#[test]
fn sound_sym_interval() {
    let grid = [(1.0, 1.0), (1.0, 1.5)];
    sound_at::<Sym<Interval>>("Sym<Interval>", &grid, &[0.0], &[Revolution::Full]);
}

#[test]
fn sound_tilted_and_embedded() {
    let to = RigidMotion::rotation_about_axis(
        geom_core::Point3::new(0.3, -0.2, 0.5),
        UnitVec3::squared(Vec3::new(1.0, 2.0, -0.7)),
        1.1,
    )
    .unwrap();
    println!("## tilted, and the embedding, eps {:e}", tol().eps());
    for r in [(1.0, 1.0), (1.0, 1.5), (1.0, 10.0), (10.0, 1.0), (1.0, 100.0), (100.0, 1.0), (0.05, 1.5), (1.5, 0.05)] {
        for (name, lp) in shapes::<f64>(0.0, r) {
            for turn in [Revolution::Full, Revolution::Partial(4.0)] {
                let what = format!("{r:?} | {name} | {turn:?}");
                let Ok(Ok(body)) = catch_unwind(AssertUnwindSafe(|| try_revolved(lp.clone(), 0.0, turn))) else {
                    println!("{what} | BUILD fails");
                    continue;
                };
                let tilted = topo::transform_rigid(&body, &to).unwrap();
                println!("{what} | tilted {} | embedded {}", asked(&tilted).0, embedding(&body));
            }
        }
    }
}

/// `body` with each spheroid (or, at equal radii, sphere) restated by `f`
/// of its `(a, c)`.
fn restated(body: &Body<f64>, f: impl Fn(f64, f64) -> (f64, f64), shift: f64) -> Body<f64> {
    let mut out = body.clone();
    for (_, record) in body.faces() {
        let (frame, a, c) = match body.get_surface(record.surface) {
            Ok(&Surface::Spheroid { frame, radii }) => {
                (frame, radii.equatorial_radius(), radii.polar_radius())
            }
            Ok(&Surface::Sphere { frame, radius }) => (frame, radius.get(), radius.get()),
            _ => continue,
        };
        let (a2, c2) = f(a, c);
        let frame = frame.translated(frame.axis() * shift);
        let surface = if a2 == c2 {
            Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(a2, tol()),
            }
        } else {
            Surface::Spheroid {
                frame,
                radii: SpheroidRadii::fixture(a2, c2, tol()),
            }
        };
        assert!(topo::test_support::restate_surface(&mut out, record.surface, surface));
    }
    out
}

/// Claim 1: an edge off its spheroid by `k` eps, in and out.
#[test]
fn unsound_edges_off_the_surface() {
    let eps = tol().eps();
    println!("## edges off their spheroid, eps {eps:e}");
    let ks = [1.5, 3.0, 5.0, 11.0, 20.0, 100.0];
    for r in [(1.0, 1.0), (1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0), (1.0, 100.0), (100.0, 1.0), (0.01, 1.0), (1.0, 0.01), (1e-3, 0.1), (0.1, 1e-3)] {
        let bodies: Vec<(&str, ProfileLoop<f64>, Revolution<f64>)> = vec![
            ("dome full (rim at equator)", dome(0.0, r), Revolution::Full),
            ("zone full (rims between)", zone(0.0, r, (-0.6, 0.6), 0.0), Revolution::Full),
            ("high zone full", zone(0.0, r, (0.9, 1.4), 0.0), Revolution::Full),
            ("near-pole zone full", zone(0.0, r, (1.4, 1.55), 0.0), Revolution::Full),
            ("near-equator zone full", zone(0.0, r, (0.02, 0.15), 0.0), Revolution::Full),
            ("whole wedge (meridians, poles)", half(0.0, r), Revolution::Partial(1.0)),
        ];
        for (name, lp, turn) in bodies {
            let Ok(Ok(body)) = catch_unwind(AssertUnwindSafe(|| try_revolved(lp.clone(), 0.0, turn))) else {
                println!("{r:?} | {name} | BUILD fails");
                continue;
            };
            let base = asked(&body).0;
            println!("{r:?} | {name} | as built | {}", short(&base).chars().take(60).collect::<String>());
            if base != "PASS" {
                continue;
            }
            for k in ks {
                for sign in [1.0, -1.0] {
                    let d = sign * k * eps;
                    let variants: [(&str, Body<f64>); 4] = [
                        ("a,c", restated(&body, |a, c| (a + d, c + d), 0.0)),
                        ("a", restated(&body, |a, c| (a + d, c), 0.0)),
                        ("c", restated(&body, |a, c| (a, c + d), 0.0)),
                        ("shift", restated(&body, |a, c| (a, c), d)),
                    ];
                    for (which, moved) in variants {
                        let (said, _) = asked(&moved);
                        let tag = if said == "PASS" { "ACCEPTED" } else { "refused" };
                        println!("{r:?} | {name} | {which} {:+}eps | {tag} | {}", sign * k, short(&said).chars().take(150).collect::<String>());
                    }
                }
            }
        }
    }
}

/// Claim 1: a face with its sense flipped.
#[test]
fn unsound_flipped_sense() {
    println!("## a face's sense flipped, eps {:e}", tol().eps());
    for r in [(1.0, 1.0), (1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0), (1.0, 100.0), (100.0, 1.0)] {
        for (name, lp) in shapes::<f64>(0.0, r) {
            for turn in [Revolution::Full, Revolution::Partial(1.0)] {
                let Ok(Ok(body)) = catch_unwind(AssertUnwindSafe(|| try_revolved(lp.clone(), 0.0, turn))) else {
                    println!("{r:?} | {name} | {turn:?} | BUILD fails");
                    continue;
                };
                for (face, _) in body.faces() {
                    let kind = body.face_surface(face).unwrap().kind();
                    if !matches!(kind, SurfaceKind::Spheroid | SurfaceKind::Sphere) {
                        continue;
                    }
                    let Some(flipped) = body.flipped_face_sense_for_tests(face, tol()) else {
                        println!("{r:?} | {name} | {turn:?} | no flip");
                        continue;
                    };
                    let (said, _) = asked(&flipped);
                    let tag = if said == "PASS" { "ACCEPTED" } else { "refused" };
                    println!("{r:?} | {name} | {turn:?} | {kind:?} flipped | {tag} | {}", short(&said).chars().take(140).collect::<String>());
                }
            }
        }
    }
}

/// How far the wall `inner` (radii, centre's height) comes through the
/// spheroid `outer` about the origin, over the upper latitudes: the
/// greatest first-order distance outside, in metres.
fn through(outer: (f64, f64), inner: (f64, f64), z0: f64) -> f64 {
    let mut most = f64::NEG_INFINITY;
    for i in 0..=20_000 {
        let v = -1.2 + (PI / 2.0 + 1.2) * f64::from(i) / 20_000.0;
        let (rho, h) = (inner.0 * v.cos(), z0 + inner.1 * v.sin());
        if h < 0.0 {
            continue;
        }
        let s2 = (rho / outer.0).powi(2) + (h / outer.1).powi(2);
        let grad = (rho / outer.0.powi(2)).hypot(h / outer.1.powi(2));
        let s = s2.sqrt();
        most = most.max((s - 1.0) * s / grad);
    }
    most
}

/// Claim 1: a bowl whose inner wall comes through its outer one between
/// its rim and its pole, both of which stay where they were built: the
/// inner wall is restated as the spheroid through its rim and its pole
/// whose centre stands `z0` up the axis.
#[test]
fn unsound_bowl_inner_through_outer() {
    let eps = tol().eps();
    println!("## a bowl's inner wall through its outer, eps {eps:e}");
    for (outer, gap) in [((1.0, 1.5), 1e-3), ((1.5, 1.0), 1e-3), ((1.0, 10.0), 1e-3), ((10.0, 1.0), 1e-3), ((1.0, 1.0), 1e-3), ((1.0, 100.0), 1e-4), ((100.0, 1.0), 1e-4)] {
        let inner = (outer.0 - gap, outer.1 - gap);
        for turn in [Revolution::Full, Revolution::Partial(1.0)] {
            let Ok(Ok(body)) = catch_unwind(AssertUnwindSafe(|| try_revolved(bowl::<f64>(outer, inner), 0.0, turn))) else {
                println!("{outer:?} | {turn:?} | BUILD fails");
                continue;
            };
            println!("{outer:?} | {turn:?} | as built | tier 3 {} | {}", short(&asked(&body).0).chars().take(100).collect::<String>(), embedding(&body));
            // The inner wall's record: the spheroid of the lesser radii.
            let key = body.faces().find_map(|(_, record)| match body.get_surface(record.surface) {
                Ok(&Surface::Spheroid { radii, .. }) if radii.equatorial_radius() < outer.0 - 0.5 * gap => Some(record.surface),
                Ok(&Surface::Sphere { radius, .. }) if radius.get() < outer.0 - 0.5 * gap => Some(record.surface),
                _ => None,
            });
            let Some(key) = key else {
                println!("{outer:?} | {turn:?} | no inner wall found");
                continue;
            };
            let frame = match body.get_surface(key) {
                Ok(&Surface::Spheroid { frame, .. }) | Ok(&Surface::Sphere { frame, .. }) => frame,
                _ => unreachable!(),
            };
            // The family: centre `z0` up, pole kept at `inner.1`, rim kept
            // at `(inner.0, 0)`.
            let member = |z0: f64| {
                let c = inner.1 - z0;
                let a = inner.0 / (1.0 - (z0 / c).powi(2)).sqrt();
                (a, c)
            };
            for k in [-50.0, 2.0, 5.0, 11.0, 30.0, 100.0, 1000.0] {
                // Bisect `z0` for the wall to come `k` eps through.
                let (mut lo, mut hi) = (0.0, 0.3 * inner.1);
                for _ in 0..200 {
                    let mid = 0.5 * (lo + hi);
                    if through(outer, member(mid), mid) < k * eps {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let z0 = 0.5 * (lo + hi);
                let (a, c) = member(z0);
                let got = through(outer, (a, c), z0);
                let mut moved = body.clone();
                let surface = Surface::Spheroid {
                    frame: frame.translated(frame.axis() * z0),
                    radii: SpheroidRadii::fixture(a, c, tol()),
                };
                assert!(topo::test_support::restate_surface(&mut moved, key, surface));
                let (said, _) = asked(&moved);
                let tag = if said == "PASS" { "TIER3-ACCEPTED" } else { "tier3-refused" };
                println!(
                    "{outer:?} | {turn:?} | through {:.1}eps (z0 {z0:.3e}, radii ({a:.6}, {c:.6})) | {tag} | {} | embedding: {}",
                    got / eps,
                    short(&said).chars().take(160).collect::<String>(),
                    embedding(&moved)
                );
            }
        }
    }
}

/// Claim 11: the cost of tier 3 beside the sphere's twin.
#[test]
fn cost() {
    fn timed<T: Lane>(scalar: &str) {
        for (name, r) in [("sphere", (1.0, 1.0)), ("prolate", (1.0, 1.5)), ("oblate", (1.5, 1.0)), ("10:1", (10.0, 1.0)), ("1:10", (1.0, 10.0))] {
            for (shape, lp) in shapes::<T>(0.0, r) {
                for turn in [Revolution::Full, Revolution::Partial(1.0)] {
                    let Ok(Ok(body)) = catch_unwind(AssertUnwindSafe(|| try_revolved(lp.clone(), 0.0, turn))) else {
                        println!("cost | {scalar} | {name} | {shape} | {turn:?} | BUILD fails");
                        continue;
                    };
                    let mut best = f64::INFINITY;
                    let mut said = String::new();
                    for _ in 0..2 {
                        let (s, secs) = asked(&body);
                        best = best.min(secs);
                        said = s;
                    }
                    println!("cost | {scalar} | {name} | {shape} | {turn:?} | {best:.3}s | {}", said.chars().take(40).collect::<String>());
                }
            }
        }
    }
    timed::<f64>("f64");
    timed::<Interval>("Interval");
    timed::<Dual64>("Dual64");
    if std::env::var("M8_SYM").is_ok() {
        timed::<Sym<f64>>("Sym<f64>");
    }
}

/// A bowl bored on its axis: the zone of `outer` from parameter 0 to `top`
/// less the zone of `inner`, so that a full turn has no meridian edge and
/// each wall's edges are its two rims.
fn bored_bowl<T: geom_core::Decide>(outer: (f64, f64), inner: (f64, f64), top: f64) -> ProfileLoop<T> {
    let p = |r: f64, y: f64| Point2::new(T::from_f64(r), T::from_f64(y));
    RawLoop::new([
        (p(inner.0, 0.0), Segment::Line),
        (p(outer.0, 0.0), arc(0.0, outer, top)),
        (p(outer.0 * top.cos(), outer.1 * top.sin()), Segment::Line),
        (p(inner.0 * top.cos(), inner.1 * top.sin()), arc(0.0, inner, -top)),
    ])
}

/// The coaxial spheroid through the circles `(r1, h1)` and `(r2, h2)`
/// whose centre stands `z0` up the axis: its radii, if it is one.
fn through_two((r1, h1): (f64, f64), (r2, h2): (f64, f64), z0: f64) -> Option<(f64, f64)> {
    let (x1, y1, x2, y2) = (r1 * r1, (h1 - z0).powi(2), r2 * r2, (h2 - z0).powi(2));
    let det = x1 * y2 - x2 * y1;
    let (p, q) = ((y2 - y1) / det, (x1 - x2) / det);
    (p > 0.0 && q > 0.0).then(|| (p.sqrt().recip(), q.sqrt().recip()))
}

/// How far the wall `(a, c)` about `z0`, between the heights `h1 < h2`,
/// stands outside the spheroid `outer` about the origin: first order,
/// metres, negative where it is all inside.
fn bulge(outer: (f64, f64), (a, c): (f64, f64), z0: f64, (h1, h2): (f64, f64)) -> f64 {
    let (s1, s2) = (((h1 - z0) / c).clamp(-1.0, 1.0).asin(), ((h2 - z0) / c).clamp(-1.0, 1.0).asin());
    let mut most = f64::NEG_INFINITY;
    for i in 0..=20_000 {
        let s = s1 + (s2 - s1) * f64::from(i) / 20_000.0;
        let (rho, h) = (a * s.cos(), z0 + c * s.sin());
        let sigma = (rho / outer.0).hypot(h / outer.1);
        let grad = (rho / outer.0.powi(2)).hypot(h / outer.1.powi(2));
        most = most.max((sigma - 1.0) * sigma / grad);
    }
    most
}

/// Claim 2: bowls as built, each beside its sphere's twin.
#[test]
fn sound_bowls() {
    let eps = tol().eps();
    println!("## bowls as built, eps {eps:e}");
    for (outer, gap) in [((1.0, 1.0), 1e-3), ((1.0, 1.5), 1e-3), ((1.5, 1.0), 1e-3), ((1.0, 10.0), 1e-3), ((10.0, 1.0), 1e-3), ((1.0, 1.0), 0.2), ((1.0, 1.5), 0.2), ((1.5, 1.0), 0.2), ((1.0, 10.0), 0.2), ((10.0, 1.0), 0.2), ((1.0, 100.0), 0.2), ((100.0, 1.0), 0.2)] {
        let inner = (outer.0 - gap, outer.1 - gap);
        for turn in [Revolution::Full, Revolution::Partial(1.0)] {
            for (name, lp) in [("poled", bowl::<f64>(outer, inner)), ("bored", bored_bowl::<f64>(outer, inner, 1.0))] {
                match catch_unwind(AssertUnwindSafe(|| try_revolved(lp, 0.0, turn))) {
                    Ok(Ok(body)) => println!(
                        "{outer:?} gap {gap} | {name} | {turn:?} | tier 3 {} | embedding {}",
                        short(&asked(&body).0).chars().take(200).collect::<String>(),
                        embedding(&body).chars().take(200).collect::<String>()
                    ),
                    other => println!("{outer:?} gap {gap} | {name} | {turn:?} | BUILD fails {}", short(&format!("{other:?}"))),
                }
            }
        }
    }
}

/// Claim 1: a bored bowl whose inner wall comes through its outer one
/// between its rims, which stay where they were built: the inner wall is
/// restated as the coaxial spheroid through both rims whose centre
/// stands `z0` along the axis.
#[test]
fn unsound_bored_bowl() {
    let eps = tol().eps();
    println!("## a bored bowl's inner wall through its outer, eps {eps:e}");
    let top = 1.0_f64;
    for (outer, gap) in [((1.0, 1.5), 1e-3), ((1.5, 1.0), 1e-3), ((1.0, 1.0), 1e-3), ((1.0, 10.0), 1e-3), ((10.0, 1.0), 1e-3), ((1.0, 100.0), 1e-4), ((100.0, 1.0), 1e-4)] {
        let inner = (outer.0 - gap, outer.1 - gap);
        let (low, high) = ((inner.0, 0.0), (inner.0 * top.cos(), inner.1 * top.sin()));
        let Ok(Ok(body)) = catch_unwind(AssertUnwindSafe(|| try_revolved(bored_bowl::<f64>(outer, inner, top), 0.0, Revolution::Full))) else {
            println!("{outer:?} | BUILD fails");
            continue;
        };
        println!("{outer:?} | as built | tier 3 {} | embedding {}", short(&asked(&body).0).chars().take(100).collect::<String>(), embedding(&body).chars().take(160).collect::<String>());
        let key = body.faces().find_map(|(_, record)| match body.get_surface(record.surface) {
            Ok(&Surface::Spheroid { radii, .. }) if radii.equatorial_radius() < outer.0 - 0.5 * gap => Some(record.surface),
            Ok(&Surface::Sphere { radius, .. }) if radius.get() < outer.0 - 0.5 * gap => Some(record.surface),
            _ => None,
        });
        let Some(key) = key else {
            println!("{outer:?} | no inner wall found");
            continue;
        };
        let frame = match body.get_surface(key) {
            Ok(&Surface::Spheroid { frame, .. }) | Ok(&Surface::Sphere { frame, .. }) => frame,
            _ => unreachable!(),
        };
        let reach = 0.3 * inner.1.min(inner.0);
        let at = |z0: f64| through_two(low, high, z0).map(|r| (r, bulge(outer, r, z0, (low.1, high.1))));
        // The way the centre moves for the wall to bulge outward.
        let way = match (at(reach), at(-reach)) {
            (Some((_, up)), Some((_, down))) => if up > down { 1.0 } else { -1.0 },
            (Some(_), None) => 1.0,
            (None, Some(_)) => -1.0,
            (None, None) => {
                println!("{outer:?} | no member at either reach");
                continue;
            }
        };
        for k in [-20.0, -2.0, 2.0, 5.0, 11.0, 30.0, 100.0, 1000.0] {
            let (mut lo, mut hi) = (0.0, reach);
            for _ in 0..200 {
                let mid = 0.5 * (lo + hi);
                match at(way * mid) {
                    Some((_, b)) if b < k * eps => lo = mid,
                    _ => hi = mid,
                }
            }
            let z0 = way * 0.5 * (lo + hi);
            let Some(((a, c), got)) = at(z0) else {
                println!("{outer:?} | {k} eps | no member");
                continue;
            };
            let mut moved = body.clone();
            let surface = Surface::Spheroid {
                frame: frame.translated(frame.axis() * z0),
                radii: SpheroidRadii::fixture(a, c, tol()),
            };
            assert!(topo::test_support::restate_surface(&mut moved, key, surface));
            let (said, _) = asked(&moved);
            let tag = if said == "PASS" { "TIER3-ACCEPTED" } else { "tier3-refused" };
            println!(
                "{outer:?} | through {:.2}eps (z0 {z0:.3e}, radii ({a:.9}, {c:.9})) | {tag} | {} | embedding: {}",
                got / eps,
                short(&said).chars().take(200).collect::<String>(),
                embedding(&moved).chars().take(300).collect::<String>()
            );
        }
    }
}

/// Claim 1: a bored bowl DRAWN with its inner wall through its outer one
/// between its rims: the inner arc is the ellipse through both rims whose
/// centre stands `z0` along the axis, so every edge of the body lies on
/// its faces, and what is wrong is the two walls alone.
#[test]
fn unsound_drawn_bowl() {
    let eps = tol().eps();
    println!("## a bowl drawn with its inner wall through its outer, eps {eps:e}");
    let top = 1.0_f64;
    for (outer, gap) in [((1.0, 1.5), 1e-3), ((1.5, 1.0), 1e-3), ((1.0, 1.0), 1e-3), ((1.0, 10.0), 1e-3), ((10.0, 1.0), 1e-3), ((1.0, 100.0), 1e-4), ((100.0, 1.0), 1e-4)] {
        let inner = (outer.0 - gap, outer.1 - gap);
        let (low, high) = ((inner.0, 0.0), (inner.0 * top.cos(), inner.1 * top.sin()));
        let reach = 0.3 * inner.1.min(inner.0);
        let at = |z0: f64| through_two(low, high, z0).map(|r| (r, bulge(outer, r, z0, (low.1, high.1))));
        let way = match (at(reach), at(-reach)) {
            (Some((_, up)), Some((_, down))) => if up > down { 1.0 } else { -1.0 },
            (Some(_), None) => 1.0,
            (None, Some(_)) => -1.0,
            (None, None) => {
                println!("{outer:?} | no member at either reach");
                continue;
            }
        };
        for turn in [Revolution::Full, Revolution::Partial(1.0)] {
            for k in [-1000.0, -20.0, -2.0, 0.0, 2.0, 5.0, 11.0, 30.0, 100.0, 1000.0, 1e5] {
                let (mut lo, mut hi) = (0.0, reach);
                for _ in 0..200 {
                    let mid = 0.5 * (lo + hi);
                    match at(way * mid) {
                        Some((_, b)) if b < k * eps => lo = mid,
                        _ => hi = mid,
                    }
                }
                let z0 = way * 0.5 * (lo + hi);
                let Some(((a, c), got)) = at(z0) else {
                    println!("{outer:?} | {k} eps | no member");
                    continue;
                };
                let (s1, s2) = (((low.1 - z0) / c).asin(), ((high.1 - z0) / c).asin());
                let p = |r: f64, y: f64| Point2::new(r, y);
                let lp: ProfileLoop<f64> = RawLoop::new([
                    (p(low.0, low.1), Segment::Line),
                    (p(outer.0, 0.0), arc(0.0, outer, top)),
                    (p(outer.0 * top.cos(), outer.1 * top.sin()), Segment::Line),
                    (
                        p(high.0, high.1),
                        Segment::Ellipse(Ellipse2 {
                            centre: Point2::new(0.0, z0),
                            principal: UnitVec2::exact_x(),
                            semi_u: a,
                            semi_v: c,
                            sweep: s1 - s2,
                        }),
                    ),
                ]);
                let what = format!("{outer:?} | {turn:?} | drawn {:.2}eps through (z0 {z0:.3e})", got / eps);
                match catch_unwind(AssertUnwindSafe(|| try_revolved(lp, 0.0, turn))) {
                    Ok(Ok(body)) => {
                        let (said, _) = asked(&body);
                        let tag = if said == "PASS" { "TIER3-ACCEPTED" } else { "tier3-refused" };
                        println!("{what} | BUILT | {tag} | {} | embedding: {}", short(&said).chars().take(200).collect::<String>(), embedding(&body).chars().take(260).collect::<String>());
                    }
                    Ok(Err(e)) => println!("{what} | not built: {}", short(&e)),
                    Err(_) => println!("{what} | BUILD PANIC"),
                }
            }
        }
    }
}

/// M1's other axis: how thick the wall has to be for the full turn to embed.
#[test]
fn sound_bowls_by_wall() {
    println!("## full bored bowls by wall, eps {:e}", tol().eps());
    for gap in [0.3, 0.1, 0.03, 0.01, 0.003] {
        for outer in [(1.0, 1.0), (1.0, 1.5), (1.5, 1.0)] {
            let inner = (outer.0 - gap, outer.1 - gap);
            match catch_unwind(AssertUnwindSafe(|| try_revolved(bored_bowl::<f64>(outer, inner, 1.0), 0.0, Revolution::Full))) {
                Ok(Ok(body)) => {
                    let t = Instant::now();
                    let e = embedding(&body);
                    println!("{outer:?} wall {gap} | {:.1}s | {}", t.elapsed().as_secs_f64(), e.chars().take(150).collect::<String>());
                }
                other => println!("{outer:?} wall {gap} | BUILD fails {}", short(&format!("{other:?}"))),
            }
        }
    }
}
