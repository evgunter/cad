//! Review probes for the coaxial blends: random curved-triangle turnings
//! against an oracle that knows only the profile, with small cavities put
//! in and beside the material a band takes.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
use geom_core::{Bounds, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use sweep::blend::{BlendError, Blended};
use sweep::test_support::{RevolvedBody, assert_naming_totality, at_rest};
use topo::{Body, EdgeKey, validate_geometric};

use crate::{band_chamfer_frustum, coaxial_blends, common};

type P = (f64, f64);
type V = (f64, f64, f64);

fn tol() -> Tol {
    Tol::witness()
}

fn turned(loops: &[Vec<V>]) -> Result<RevolvedBody<f64>, String> {
    let loops = loops
        .iter()
        .map(|l| bulge_loop(l.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect()))
        .collect();
    let (pf, st) = Profile::new(SketchPlane::<f64>::xy(), loops)
        .validate_recording(tol())
        .map_err(|e| format!("profile {e:?}"))?;
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    sweep::revolve(&pf, axis, sweep::Revolution::Full, tol())
        .map(|r| RevolvedBody::new(r, st))
        .map_err(|e| format!("revolve {e:?}"))
}

fn blend(
    b: &Body<f64>,
    edges: &[EdgeKey],
    fillet: bool,
    s: f64,
) -> Result<Blended<f64>, BlendError> {
    let b = at_rest(b, tol());
    if fillet {
        sweep::fillet::fillet_edges(&b, edges, s, tol())
    } else {
        sweep::chamfer::chamfer_edges(&b, edges, s, tol())
    }
    .map_err(|r| r.error)
}

fn volume(body: &Body<f64>) -> Result<f64, String> {
    let p = topo::mass_properties(
        &topo::test_support::finished("measured", body.clone(), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .map_err(|e| format!("mass {e:?}"))?;
    Ok(0.5 * (p.enclosure.volume.lo() + p.enclosure.volume.hi()))
}

fn kind(e: &BlendError) -> String {
    let s = format!("{e:?}");
    let head: String = s.chars().take_while(|c| c.is_alphanumeric()).collect();
    match e {
        BlendError::Escalated { decision, .. } => format!("{head}({decision:?})"),
        BlendError::FaceClearance { bounded, .. } => format!("{head}(bounded {bounded})"),
        _ => head,
    }
}

fn sub(a: P, b: P) -> P {
    (a.0 - b.0, a.1 - b.1)
}
fn len(a: P) -> f64 {
    a.0.hypot(a.1)
}

/// Points of one side, `n + 1` of them.
fn side(a: P, b: P, bulge: f64, n: usize) -> Vec<P> {
    if bulge == 0.0 {
        return (0..=n)
            .map(|i| {
                let t = i as f64 / n as f64;
                (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1))
            })
            .collect();
    }
    let (c, r, turn) = circle(a, b, bulge);
    let t0 = (a.1 - c.1).atan2(a.0 - c.0);
    (0..=n)
        .map(|i| {
            let t = t0 + turn * i as f64 / n as f64;
            (c.0 + r * t.cos(), c.1 + r * t.sin())
        })
        .collect()
}

/// Centre, radius and signed turn of an arc.
fn circle(a: P, b: P, bulge: f64) -> (P, f64, f64) {
    let turn = 4.0 * bulge.atan();
    let d = sub(b, a);
    let l = len(d);
    let r = l / (2.0 * (turn / 2.0).sin().abs());
    let h = l / (2.0 * (turn / 2.0).tan());
    let c = (
        (a.0 + b.0) / 2.0 - d.1 / l * h,
        (a.1 + b.1) / 2.0 + d.0 / l * h,
    );
    (c, r, turn)
}

/// `(∮ x²/2 dy, ∮ x dy)` of a closed polygon.
fn moment(poly: &[P]) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            (b.1 - a.1) * (a.0 * a.0 + a.0 * b.0 + b.0 * b.0) / 6.0
        })
        .sum::<f64>()
        .abs()
        * TAU
}

fn inside(poly: &[P], q: P) -> bool {
    let n = poly.len();
    let mut c = false;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.1 > q.1) != (b.1 > q.1) && q.0 < (b.0 - a.0) * (q.1 - a.1) / (b.1 - a.1) + a.0 {
            c = !c;
        }
    }
    c
}

fn dist(poly: &[P], q: P) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            let d = sub(b, a);
            let l2 = d.0 * d.0 + d.1 * d.1;
            let t = if l2 == 0.0 {
                0.0
            } else {
                (((q.0 - a.0) * d.0 + (q.1 - a.1) * d.1) / l2).clamp(0.0, 1.0)
            };
            len((q.0 - a.0 - t * d.0, q.1 - a.1 - t * d.1))
        })
        .fold(f64::INFINITY, f64::min)
}

/// What the definition says of a blend in the wedge at `p`.
enum Truth {
    /// The region between the edge and the band, as a polygon.
    Fits(Vec<P>),
    Stops(&'static str),
    Close,
}

const N: usize = 1500;

/// `fore` and `aft`: the two sides' points running AWAY from the corner;
/// `whole` the wedge's closed boundary.
fn truth(fore: &[P], aft: &[P], whole: &[P], fillet: bool, s: f64) -> Truth {
    let p = fore[0];
    let near = 2e-3 * s;
    let walk = |w: &[P]| -> Option<usize> { w.iter().position(|q| len(sub(*q, p)) >= s) };
    if !fillet {
        let (Some(i), Some(j)) = (walk(fore), walk(aft)) else {
            return Truth::Stops("a side ends");
        };
        let cut = |w: &[P], i: usize| {
            let (a, b) = (w[i - 1], w[i]);
            let (la, lb) = (len(sub(a, p)), len(sub(b, p)));
            let t = (s - la) / (lb - la);
            (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1))
        };
        let (fa, fb) = (cut(fore, i), cut(aft, j));
        let mut least = f64::INFINITY;
        for k in 4..60 {
            let t = k as f64 / 64.0;
            let q = (fa.0 + t * (fb.0 - fa.0), fa.1 + t * (fb.1 - fa.1));
            let d = dist(whole, q);
            let (lo, hi) = (len(sub(q, fa)), len(sub(q, fb)));
            if !inside(whole, q) {
                return if d < near {
                    Truth::Close
                } else {
                    Truth::Stops("the band leaves")
                };
            }
            least = least.min(d / lo.min(hi));
        }
        if least < 5e-3 {
            return Truth::Close;
        }
        let mut r: Vec<P> = fore[..i].to_vec();
        r.push(fa);
        r.push(fb);
        r.extend(aft[1..j].iter().rev());
        return Truth::Fits(r);
    }
    // The ball: its centre marched along the wedge, equidistant from both
    // sides, by a two-variable Newton on polygon distances.
    let nearest = |w: &[P], q: P| -> (f64, P, usize) {
        let mut best = (f64::INFINITY, p, 0);
        for i in 0..w.len() - 1 {
            let (a, b) = (w[i], w[i + 1]);
            let d = sub(b, a);
            let l2 = d.0 * d.0 + d.1 * d.1;
            let t = (((q.0 - a.0) * d.0 + (q.1 - a.1) * d.1) / l2).clamp(0.0, 1.0);
            let f = (a.0 + t * d.0, a.1 + t * d.1);
            let l = len(sub(q, f));
            if l < best.0 {
                best = (l, f, i);
            }
        }
        best
    };
    let unit = |a: P| (a.0 / len(a), a.1 / len(a));
    let (ua, ub) = (unit(sub(fore[1], p)), unit(sub(aft[1], p)));
    let bis = unit((ua.0 + ub.0, ua.1 + ub.1));
    let half = (ua.0 * ub.0 + ua.1 * ub.1).clamp(-1.0, 1.0).acos() / 2.0;
    let steps = 60;
    let mut c = p;
    for k in 1..=steps {
        let t = s * k as f64 / steps as f64;
        let dt = s / steps as f64;
        if k == 1 {
            c = (p.0 + bis.0 * dt / half.sin(), p.1 + bis.1 * dt / half.sin());
        }
        for _ in 0..12 {
            let (da, fa, _) = nearest(fore, c);
            let (db, fb, _) = nearest(aft, c);
            let (na, nb) = (unit(sub(c, fa)), unit(sub(c, fb)));
            let det = na.0 * nb.1 - na.1 * nb.0;
            if det.abs() < 1e-3 {
                return Truth::Close;
            }
            let (ea, eb) = (t - da, t - db);
            c = (
                c.0 + (ea * nb.1 - eb * na.1) / det,
                c.1 + (na.0 * eb - nb.0 * ea) / det,
            );
            if !(len(sub(c, p)) < 1e3) {
                return Truth::Stops("the centre runs off");
            }
        }
        let (da, _, i) = nearest(fore, c);
        let (db, _, j) = nearest(aft, c);
        if i + 3 >= fore.len() || j + 3 >= aft.len() {
            return Truth::Stops("a side ends");
        }
        if (da - t).abs() > 1e-4 * s || (db - t).abs() > 1e-4 * s {
            return Truth::Stops("no ball");
        }
    }
    if c.0 < s * 1.001 {
        return if c.0 < s * 0.999 {
            Truth::Stops("no ring")
        } else {
            Truth::Close
        };
    }
    let (_, fa, i) = nearest(fore, c);
    let (_, fb, j) = nearest(aft, c);
    let mut r: Vec<P> = fore[..=i].to_vec();
    r.push(fa);
    let (t0, mut t1) = (
        (fa.1 - c.1).atan2(fa.0 - c.0),
        (fb.1 - c.1).atan2(fb.0 - c.0),
    );
    while t1 - t0 > PI {
        t1 -= TAU;
    }
    while t0 - t1 > PI {
        t1 += TAU;
    }
    for k in 1..400 {
        let t = t0 + (t1 - t0) * k as f64 / 400.0;
        r.push((c.0 + s * t.cos(), c.1 + s * t.sin()));
    }
    r.push(fb);
    r.extend(aft[1..=j].iter().rev());
    // The band's own arc stays in the wedge, clear of the third side.
    for k in 20..380 {
        let t = t0 + (t1 - t0) * k as f64 / 400.0;
        let q = (c.0 + s * t.cos(), c.1 + s * t.sin());
        if !inside(whole, q) {
            return if dist(whole, q) < near {
                Truth::Close
            } else {
                Truth::Stops("the band leaves")
            };
        }
    }
    Truth::Fits(r)
}

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
}

fn env(k: &str, d: u64) -> u64 {
    std::env::var(k)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(d)
}

fn bump(m: &mut BTreeMap<String, u32>, k: String) -> u32 {
    let e = m.entry(k).or_default();
    *e += 1;
    *e
}

/// The whole falsifier. `cavity`: put a small void in or by the band.
fn sweep_random(cavity: bool, count: u64, seed: u64) -> (BTreeMap<String, u32>, Vec<String>) {
    let mut g = Rng(seed | 1);
    let mut tally = BTreeMap::new();
    let mut bad = Vec::new();
    let mut done = 0;
    while done < count {
        // A curved triangle, counterclockwise.
        let p = (g.r(0.6, 3.0), g.r(-1.0, 1.0));
        let d0 = g.r(0.0, TAU);
        let wedge = if g.u() < 0.35 {
            g.r(0.08, 0.6)
        } else {
            g.r(0.3, 3.0)
        };
        let (l1, l2) = (g.r(0.5, 1.6), g.r(0.5, 1.6));
        let mut a = (p.0 + l1 * d0.cos(), p.1 + l1 * d0.sin());
        let mut b = (p.0 + l2 * (d0 + wedge).cos(), p.1 + l2 * (d0 + wedge).sin());
        for q in [&mut a, &mut b] {
            match (g.u() * 6.0) as u32 {
                0 => q.0 = p.0,
                1 => q.1 = p.1,
                _ => {}
            }
        }
        if a.0 < 0.15 || b.0 < 0.15 {
            continue;
        }
        let mut bulge = |x: P, y: P| -> f64 {
            match (g.u() * 5.0) as u32 {
                0 => 0.0,
                // A sphere's: the centre on the axis.
                1 if (y.1 - x.1).abs() > 0.05 => {
                    let y0 =
                        ((y.0 * y.0 + y.1 * y.1) - (x.0 * x.0 + x.1 * x.1)) / (2.0 * (y.1 - x.1));
                    let at = |q: P| (q.1 - y0).atan2(q.0);
                    ((at(y) - at(x)) / 4.0).tan()
                }
                _ => (g.r(-2.6, 2.6) / 4.0).tan(),
            }
        };
        let (mut b0, b1, mut b2) = (bulge(p, a), 0.0, bulge(b, p));
        if std::env::var("RV_FIN").is_ok() {
            b0 = -(g.r(0.3, 1.8) / 4.0).tan();
            b2 = (g.r(0.3, 1.8) / 4.0).tan();
            if g.u() < 0.5 {
                (b0, b2) = (-b0, -b2);
            }
        }
        if std::env::var("RV_CREST").is_ok() {
            b0 = (g.r(0.6, 3.0) / 4.0).tan();
            b2 = if g.u() < 0.4 {
                0.0
            } else {
                (g.r(0.6, 3.0) / 4.0).tan()
            };
            if g.u() < 0.5 {
                (b0, b2) = (b2, b0);
            }
        }
        let tri: Vec<V> = vec![(p.0, p.1, b0), (a.0, a.1, b1), (b.0, b.1, b2)];
        let s0 = side(p, a, b0, N);
        let s1 = side(a, b, b1, 40);
        let s2 = side(b, p, b2, N);
        let whole: Vec<P> = s0[..N]
            .iter()
            .chain(&s1[..40])
            .chain(&s2[..N])
            .copied()
            .collect();
        let area: f64 = (0..whole.len())
            .map(|i| (whole[i], whole[(i + 1) % whole.len()]))
            .map(|(a, b)| a.0 * b.1 - a.1 * b.0)
            .sum();
        if area < 0.0 {
            continue;
        }
        if whole.iter().any(|q| q.0 < 0.1) {
            continue;
        }
        let aft: Vec<P> = s2.iter().rev().copied().collect();
        // The wedge at the corner lies inside the triangle, under a half turn.
        let (ua, ub) = (sub(s0[1], p), sub(aft[1], p));
        let cross = ua.0 * ub.1 - ua.1 * ub.0;
        let turn = cross.atan2(ua.0 * ub.0 + ua.1 * ub.1);
        if !(0.03..3.1).contains(&turn) {
            continue;
        }
        // Simple: no point of one side strictly by another's middle.
        let away = |w: &[P], o: &[P]| {
            w.iter().step_by(25).skip(2).all(|q| {
                let d = len(sub(*q, p));
                o.iter()
                    .step_by(5)
                    .all(|r| len(sub(*q, *r)) > 2e-3 * d.min(1.0))
            })
        };
        if !away(&s0[..N * 97 / 100], &aft)
            || !away(&aft[..N * 97 / 100], &s0)
            || !away(&s0[..N * 95 / 100], &s1)
            || !away(&aft[..N * 95 / 100], &s1)
        {
            continue;
        }
        let fillet = g.u() < 0.5;
        let s = if fillet {
            g.r(0.02, 0.35)
        } else {
            g.r(0.05, 1.0)
        };
        let t = truth(&s0, &aft, &whole, fillet, s);
        let concave = !cavity && g.u() < 0.5;
        let (mut loops, on) = if concave {
            let ys: Vec<f64> = whole.iter().map(|q| q.1).collect();
            let xs: Vec<f64> = whole.iter().map(|q| q.0).collect();
            let hi = |v: &[f64]| v.iter().copied().fold(f64::MIN, f64::max) + 0.3;
            let lo = |v: &[f64]| v.iter().copied().fold(f64::MAX, f64::min);
            let (x0, x1, y0, y1) = (lo(&xs) * 0.5, hi(&xs), lo(&ys) - 0.3, hi(&ys));
            (
                vec![
                    vec![(x0, y0, 0.0), (x1, y0, 0.0), (x1, y1, 0.0), (x0, y1, 0.0)],
                    tri.clone(),
                ],
                1,
            )
        } else {
            (vec![tri.clone()], 0)
        };
        // A small square void at a random point of the triangle near `p`.
        let mut hit = None;
        if cavity {
            let Truth::Fits(region) = &t else { continue };
            let h = 0.004;
            let mut at = None;
            for _ in 0..200 {
                let q = (
                    p.0 + g.r(-1.2, 1.2) * s * 1.5,
                    p.1 + g.r(-1.2, 1.2) * s * 1.5,
                );
                if inside(&whole, q) && dist(&whole, q) > 2.0 * h {
                    at = Some(q);
                    break;
                }
            }
            let Some(q) = at else { continue };
            loops.push(vec![
                (q.0 - h, q.1 - h, 0.0),
                (q.0 + h, q.1 - h, 0.0),
                (q.0 + h, q.1 + h, 0.0),
                (q.0 - h, q.1 + h, 0.0),
            ]);
            let d = dist(region, q);
            hit = Some(if d < 1.6 * h {
                None
            } else {
                Some(inside(region, q))
            });
        }
        let spindle = [(p, a, b0), (b, p, b2)].iter().any(|&(x, y, b)| {
            b != 0.0 && {
                let (c, r, _) = circle(x, y, b);
                c.0.abs() > 1e-9 && c.0 < r
            }
        });
        if spindle && std::env::var("RV_SPINDLE").is_err() {
            bump(&mut tally, "skipped: a spindle wall".into());
            continue;
        }
        let source = match turned(&loops) {
            Ok(x) => x,
            Err(e) => {
                bump(&mut tally, format!("fixture: {}", &e[..e.len().min(40)]));
                continue;
            }
        };
        done += 1;
        let rim = source.one_edge_rim(on, 0);
        let verb = if fillet { "fillet" } else { "chamfer" };
        let out = blend(&source.body, &[rim], fillet, s);
        let label = format!(
            "{verb} {} s={s} tri={tri:?} loops={loops:?}",
            if concave { "concave" } else { "convex" }
        );
        match (&t, &out) {
            (Truth::Fits(region), Ok(o)) => {
                if hit == Some(Some(true)) {
                    let v = validate_geometric(&o.body, tol());
                    let dv = volume(&o.body).and_then(|x| volume(&source.body).map(|y| x - y));
                    bump(&mut tally, format!("{verb} FALSE PASS: a void in the band"));
                    bad.push(format!(
                        "FALSE PASS tier3={:?} dv={dv:?} want-without-void={} {label}",
                        v.is_ok(),
                        moment(region)
                    ));
                    continue;
                }
                if hit == Some(None) {
                    bump(&mut tally, format!("{verb} built, void near the boundary"));
                    continue;
                }
                let v = validate_geometric(&o.body, tol());
                let dv = volume(&o.body).unwrap() - volume(&source.body).unwrap();
                let want = if concave {
                    moment(region)
                } else {
                    -moment(region)
                };
                let off = (dv - want).abs() / want.abs().max(1e-3);
                assert_naming_totality(&source.body, o, &[rim], &label);
                if v.is_err() || off > 2e-4 {
                    bump(&mut tally, format!("{verb} WRONG BODY"));
                    bad.push(format!("WRONG tier3={v:?} dv={dv} want={want} {label}"));
                } else {
                    let k = o.body.face_surface(o.band_faces[0]).unwrap().kind();
                    bump(&mut tally, format!("{verb} builds right ({k:?})"));
                }
            }
            (Truth::Fits(_), Err(e)) => {
                let why = if hit == Some(Some(true)) {
                    "void in it, "
                } else if hit == Some(None) {
                    "void on its boundary, "
                } else if hit.is_some() {
                    "void clear, "
                } else {
                    ""
                };
                let n = bump(&mut tally, format!("{verb} fits, {why}refused {}", kind(e)));
                if hit != Some(Some(true)) && n <= 2 {
                    bad.push(format!("REFUSED {e} :: {label}"));
                }
            }
            (Truth::Stops(w), Ok(o)) => {
                bump(&mut tally, format!("{verb} STOPS ({w}) BUT BUILT"));
                bad.push(format!(
                    "BUILT PAST {w} tier3={:?} {label}",
                    validate_geometric(&o.body, tol()).is_ok()
                ));
            }
            (Truth::Stops(w), Err(e)) => {
                bump(
                    &mut tally,
                    format!("{verb} stops ({w}), refused {}", kind(e)),
                );
            }
            (Truth::Close, r) => {
                bump(
                    &mut tally,
                    format!("{verb} too close to call, built {}", r.is_ok()),
                );
            }
        }
    }
    (tally, bad)
}

fn report(what: &str, (tally, bad): (BTreeMap<String, u32>, Vec<String>)) {
    println!("== {what}");
    for (k, v) in tally {
        println!("{v:6} {k}");
    }
    for b in bad.iter().take(env("RV_SHOW", 25) as usize) {
        println!("  {b}");
    }
}

#[test]
fn p1_random_corners() {
    report(
        "plain",
        sweep_random(
            false,
            env("RV_N", 600),
            env("RV_SEED", 0x9e37_79b9_7f4a_7c15),
        ),
    );
}

#[test]
fn p2_random_corners_with_a_void() {
    report(
        "void",
        sweep_random(
            true,
            env("RV_N", 600),
            env("RV_SEED", 0x9e37_79b9_7f4a_7c15),
        ),
    );
}

/// The curved fin: two walls that leave the crest nearly together and
/// curve one way, with a small void in the material the band takes.
fn fin(r: f64, open: f64, void: Option<P>, bead: f64) -> Result<RevolvedBody<f64>, String> {
    let turn = 0.8f64;
    let p = (4.0, 2.0);
    let b_end = (p.0 - r + r * turn.cos(), p.1 - r * turn.sin());
    let c = (p.0 - r * open.cos(), p.1 - r * open.sin());
    let a_end = (c.0 + r * (open - turn).cos(), c.1 + r * (open - turn).sin());
    let bulge = (turn / 4.0).tan();
    let mut loops = vec![vec![
        (0.5, 0.0, 0.0),
        (5.0, 0.0, 0.0),
        (5.0, a_end.1 - 0.3, 0.0),
        (a_end.0, a_end.1, bulge),
        (p.0, p.1, -bulge),
        (b_end.0, b_end.1, 0.0),
        (0.5, b_end.1 - 0.3, 0.0),
    ]];
    if let Some(q) = void {
        let h = bead;
        loops.push(vec![
            (q.0 - h, q.1 - h, 0.0),
            (q.0 + h, q.1 - h, 0.0),
            (q.0 + h, q.1 + h, 0.0),
            (q.0 - h, q.1 + h, 0.0),
        ]);
    }
    turned(&loops)
}

#[test]
fn p3_a_void_in_a_curved_fin() {
    for (open, d) in [(0.14f64, 0.5f64), (0.3, 0.5), (0.6, 0.5)] {
        for (fillet, s) in [(false, d), (true, 0.02)] {
            for depth in [0.1f64, 0.2, 0.3, 0.38] {
                // Midway between the walls at angle `depth` down the fin.
                let b = (3.0 + depth.cos(), 2.0 - depth.sin());
                let c = (4.0 - open.cos(), 2.0 - open.sin());
                let a = (c.0 + (open - depth).cos(), c.1 + (open - depth).sin());
                let mid = (0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1));
                let gap = len(sub(a, b));
                let made = match fin(1.0, open, Some(mid), gap * 0.12) {
                    Ok(m) => m,
                    Err(e) => {
                        println!("open {open} depth {depth}: fixture {e}");
                        continue;
                    }
                };
                let rim = made.one_edge_rim(0, 4);
                match blend(&made.body, &[rim], fillet, s) {
                    Ok(o) => {
                        let plain = fin(1.0, open, None, 0.0).unwrap();
                        let q = blend(&plain.body, &[plain.one_edge_rim(0, 4)], fillet, s).unwrap();
                        println!(
                            "open {open} fillet {fillet} depth {depth}: BUILT, tier3 {:?}, shells {}, dv {:?}, without the void {:?}, void {:?}",
                            validate_geometric(&o.body, tol()).map_err(|e| format!("{e:?}")
                                .chars()
                                .take(160)
                                .collect::<String>()),
                            o.body.shells().count(),
                            volume(&o.body).and_then(|x| volume(&made.body).map(|y| x - y)),
                            volume(&q.body).and_then(|x| volume(&plain.body).map(|y| x - y)),
                            volume(&plain.body).and_then(|x| volume(&made.body).map(|y| x - y)),
                        );
                    }
                    Err(e) => println!(
                        "open {open} fillet {fillet} depth {depth}: refused {} {e}",
                        kind(&e)
                    ),
                }
            }
        }
    }
}

/// The room's sign against the angles, sampled over every smaller setback.
#[test]
fn p4_the_room_is_lost_once() {
    use geom_brep::SurfaceSide::{Inner, Outer};
    use sweep::blend::arms::{SupportTrace, setback_room};
    let mut g = Rng(env("RV_SEED", 77) | 1);
    let p = Point3::new(0.0, 0.0, 0.0);
    let (mut off, mut lost_n, mut ok_n) = (0, 0, 0);
    for _ in 0..200_000 {
        let w = g.r(0.005, PI - 0.005);
        let mut wall = |into: Vec3<f64>| {
            let k = (g.u() * 5.0) as u32;
            if k == 0 {
                return (
                    SupportTrace::Straight {
                        normal: into * -1.0,
                        side: Inner,
                    },
                    0.0,
                    1e300,
                );
            }
            let r = 10f64.powf(g.r(-1.0, 1.0));
            let (side, t) = if k < 3 { (Inner, 1.0) } else { (Outer, -1.0) };
            (
                SupportTrace::Round {
                    center: p + into * (t * r),
                    radius: r,
                    side,
                },
                t,
                r,
            )
        };
        let (a, sa, ra) = wall(Vec3::new(0.0, 1.0, 0.0));
        let (b, sb, rb) = wall(Vec3::new(w.sin(), -w.cos(), 0.0));
        let top = (2.0 * ra.min(rb)).min(20.0);
        let (mut seen, mut near) = (true, false);
        for k in 1..=200 {
            let d = top * f64::from(k) / 201.0;
            let (x, y) = ((d / 2.0 / ra).asin(), (d / 2.0 / rb).asin());
            let open = w - sa * x - sb * y;
            let mut m = open.min(PI - open);
            if sa < 0.0 {
                m = m.min(PI - open - 2.0 * x);
            }
            if sb < 0.0 {
                m = m.min(PI - open - 2.0 * y);
            }
            near |= m.abs() < 2e-3;
            seen &= m > 0.0;
            let room = setback_room(
                p,
                [
                    (a, Vec3::new(1.0, 0.0, 0.0)),
                    (b, Vec3::new(w.cos(), w.sin(), 0.0)),
                ],
                d,
            );
            if !near && (room > 0.0) != seen {
                off += 1;
                if off < 5 {
                    println!("w {w} a {sa} {ra} b {sb} {rb} d {d}: room {room}, grown {seen}");
                }
            }
            if room > 0.0 { ok_n += 1 } else { lost_n += 1 }
        }
    }
    println!("room: with {ok_n}, without {lost_n}, disagreeing with the grown angles {off}");
}

/// A convex round into a hollow one, a few degrees off smooth, chamfered
/// past where the hollow's chord line, run back past the edge, stands over
/// the round. An obstacle in that sliver.
#[test]
fn show_p14_a_sliver_behind_the_hollows_chord() {
    p14_a_sliver_behind_the_hollows_chord();
    panic!("shown");
}

fn p14_a_sliver_behind_the_hollows_chord() {
    let (off, r, big, d) = (5f64.to_radians(), 1.0f64, 2.6f64, 1.8f64);
    // The round leaves p downward, bending toward -x; the hollow leaves it
    // upward, bending toward +x.
    let p = (6.0f64, 0.0f64);
    let c = (p.0 - r, p.1);
    let round = |t: f64| (c.0 + r * t.cos(), c.1 - r * t.sin());
    let h = (p.0 + big * off.cos(), p.1 + big * off.sin());
    let hollow = |t: f64| (h.0 - big * (off - t).cos(), h.1 - big * (off - t).sin());
    let _ = hollow;
    let (tr, th) = (2.6f64, 0.95f64);
    // Leaves p at `off` from straight up, toward -x, and turns to +x.
    let up = |t: f64| (h.0 - big * (off + t).cos(), h.1 - big * (off + t).sin());
    let down = |t: f64| (h.0 - big * (off - t).cos(), h.1 - big * (off - t).sin());
    let far = if up(0.1).1 > p.1 { up(th) } else { down(th) };
    let (e, _) = (round(tr), ());
    for concave in [false, true] {
        for depth in [None, Some(0.4f64), Some(0.15)] {
            let part: Vec<V> = vec![
                (e.0, e.1, (tr / 4.0).tan()),
                (p.0, p.1, -(th / 4.0).tan()),
                (far.0, far.1, 0.0),
                (2.0, far.1, 0.0),
                (2.0, e.1, 0.0),
            ];
            let mut loops = if concave {
                vec![
                    vec![
                        (1.0, -3.0, 0.0),
                        (9.0, -3.0, 0.0),
                        (9.0, 4.0, 0.0),
                        (1.0, 4.0, 0.0),
                    ],
                    part,
                ]
            } else {
                vec![part]
            };
            let mut bead = None;
            if let Some(depth) = depth {
                // Beside the round's face, `t` radians below the edge.
                let t = 0.27f64;
                let q = (
                    c.0 + (r - depth * 0.04) * t.cos(),
                    c.1 - (r - depth * 0.04) * t.sin(),
                );
                let b = 0.002;
                let sq = vec![
                    (q.0 - b, q.1 - b, 0.0),
                    (q.0 + b, q.1 - b, 0.0),
                    (q.0 + b, q.1 + b, 0.0),
                    (q.0 - b, q.1 + b, 0.0),
                ];
                if concave {
                    bead = Some(sq)
                } else {
                    loops.push(sq)
                }
            }
            if bead.is_some() {
                continue;
            }
            let m = match turned(&loops) {
                Ok(m) => m,
                Err(e) => {
                    println!("sliver fixture {e}");
                    continue;
                }
            };
            for d in [0.6, 1.2, d] {
                println!(
                    "sliver concave {concave} void {depth:?} d {d}: {}",
                    match blend(
                        &m.body,
                        &[m.one_edge_rim(usize::from(concave), 1)],
                        false,
                        d
                    ) {
                        Ok(o) => format!(
                            "BUILT tier3 {} dv {:.6}",
                            validate_geometric(&o.body, tol()).is_ok(),
                            volume(&o.body).unwrap() - volume(&m.body).unwrap()
                        ),
                        Err(e) => format!(
                            "{} {}",
                            kind(&e),
                            format!("{e}").chars().take(190).collect::<String>()
                        ),
                    }
                );
            }
        }
    }
}

/// Small setbacks on a cusp, and a wedge near flat: does "smaller" help?
#[test]
fn p5_small_setbacks() {
    for open in [0.0f64, 1e-5, 1e-3] {
        let made = match fin2(open) {
            Ok(m) => m,
            Err(e) => {
                println!("cusp {open}: fixture {e}");
                continue;
            }
        };
        for d in [3e-1, 1e-1, 1e-2, 1e-3, 1e-4, 3e-5, 1e-5] {
            match blend(&made.body, &[made.one_edge_rim(0, 3)], false, d) {
                Ok(o) => println!(
                    "cusp open {open} d {d}: builds tier3 {}",
                    validate_geometric(&o.body, tol()).is_ok()
                ),
                Err(e) => println!("cusp open {open} d {d}: {} {e}", kind(&e)),
            }
        }
    }
}

/// A crest where a sphere-like torus wall runs into a cone along its tangent.
fn fin2(open: f64) -> Result<RevolvedBody<f64>, String> {
    let turn = 1.0f64;
    let p = (4.0, 2.0);
    let b_end = (3.0 + turn.cos(), 2.0 - turn.sin());
    let a_end = (4.0 + 1.0 * open.sin(), 1.0);
    turned(&[vec![
        (0.5, 0.0, 0.0),
        (5.0, 0.0, 0.0),
        (a_end.0, a_end.1, 0.0),
        (p.0, p.1, -(turn / 4.0).tan()),
        (b_end.0, b_end.1, 0.0),
        (0.5, 0.8, 0.0),
    ]])
}

/// Flat and cylindrical chamfers, near and at the form's edge, and the
/// blends that can follow on a flat ring.
#[test]
fn p6_forms() {
    let ridge = |rise: f64| {
        vec![vec![
            (0.5, 0.0, 0.0),
            (2.0, 0.0, 0.0),
            (2.0, 1.0, 0.0),
            (1.6, 1.0, 0.0),
            (1.3, 1.3, 0.0),
            (1.0, 1.0 + rise, 0.0),
            (0.5, 1.0 + rise, 0.0),
        ]]
    };
    for rise in [
        0.0, 1e-12, 1e-10, 1e-9, 3e-9, 1e-8, 3e-8, 1e-7, 1e-6, 1e-4, -1e-9, -1e-8, -1e-7,
    ] {
        let m = turned(&ridge(rise)).unwrap();
        match blend(&m.body, &[m.one_edge_rim(0, 4)], false, 0.07) {
            Ok(o) => {
                let s = o.body.face_surface(o.band_faces[0]).unwrap().clone();
                let ang = if let geom::Surface::Cone { half_angle, .. } = &s {
                    format!("half-angle {half_angle:?}")
                } else {
                    String::new()
                };
                println!(
                    "rise {rise:e}: {:?} {ang} tier3 {} vol {:?}",
                    s.kind(),
                    validate_geometric(&o.body, tol()).is_ok(),
                    volume(&o.body).is_ok()
                );
                if rise == 0.0 {
                    // Both edges of the flat ring, blended again.
                    let f = o.band_faces[0];
                    let es = sweep::test_support::face_edges(&o.body, f);
                    println!(
                        "  ring has {} edges, rings {}",
                        es.len(),
                        o.body.get_face(f).unwrap().rings.len()
                    );
                    for fillet in [true, false] {
                        for set in [vec![es[0]], vec![es[1]], es.clone()] {
                            match blend(&o.body, &set, fillet, 0.01) {
                                Ok(q) => println!(
                                    "  again fillet {fillet} x{}: tier3 {}",
                                    set.len(),
                                    validate_geometric(&q.body, tol()).is_ok()
                                ),
                                Err(e) => println!(
                                    "  again fillet {fillet} x{}: {} {e}",
                                    set.len(),
                                    kind(&e)
                                ),
                            }
                        }
                    }
                }
            }
            Err(e) => println!("rise {rise:e}: {} {e}", kind(&e)),
        }
    }
    // The flat ring on every side of the material and of the edge: the
    // ridge and the groove, looking up and down.
    for (what, dy, up) in [
        ("ridge up", 0.3, true),
        ("groove up", -0.3, true),
        ("ridge down", 0.3, false),
        ("groove down", -0.3, false),
    ] {
        let y = |h: f64| if up { h } else { -h };
        let mut v: Vec<V> = vec![
            (0.5, y(0.0), 0.0),
            (2.0, y(0.0), 0.0),
            (2.0, y(1.0), 0.0),
            (1.6, y(1.0), 0.0),
            (1.3, y(1.0 + dy), 0.0),
            (1.0, y(1.0), 0.0),
            (0.5, y(1.0), 0.0),
        ];
        if !up {
            v.reverse();
        }
        let m = turned(&[v]).unwrap();
        let o = blend(
            &m.body,
            &[m.one_edge_rim(0, if up { 4 } else { 2 })],
            false,
            0.07,
        );
        println!(
            "{what}: {:?}",
            o.map(|o| (
                o.body.face_surface(o.band_faces[0]).unwrap().kind(),
                validate_geometric(&o.body, tol()).is_ok(),
                volume(&o.body).unwrap() - volume(&m.body).unwrap()
            ))
            .map_err(|e| kind(&e))
        );
    }
    // A cone whose generator all but reaches the axis: the feet far apart
    // off the axis, and the apex just past the inner one.
    for x in [0.02f64, 0.002, 1e-5] {
        let m = turned(&[vec![
            (0.0, 0.0, 0.0),
            (1.0, 0.0, 0.0),
            (0.3, 0.5, 0.0),
            (0.0, 0.5, 0.0),
        ]])
        .unwrap();
        match blend(&m.body, &[m.one_edge_rim(0, 2)], false, 0.3 - x) {
            Ok(o) => println!(
                "cap {x}: builds tier3 {}",
                validate_geometric(&o.body, tol()).is_ok()
            ),
            Err(e) => println!("cap {x}: {} {e}", kind(&e)),
        }
    }
}

/// Which arm: poses read by the sheet itself, and partly turned rims.
#[test]
fn p7_selection() {
    use geom_brep::SurfaceSide::Inner;
    use sweep::blend::arms::Meridian;
    let band = geom_core::Band::linear(tol()).unwrap();
    let axis = geom::Line {
        origin: Point3::new(0.0, 0.0, 0.0),
        dir: geom_core::UnitVec3::squared(Vec3::new(0.0, 0.0, 1.0)),
    };
    let sheet = Meridian::new(axis, Point3::new(1.0, 0.0, 0.0), band).unwrap();
    for (what, o, z) in [
        ("same", (0.0, 0.0), (0.0, 0.0, 1.0)),
        ("antiparallel", (0.0, 0.0), (0.0, 0.0, -1.0)),
        ("slid along", (0.0, 5.0), (0.0, 0.0, 1.0)),
        ("off by 1e-10", (1e-10, 0.0), (0.0, 0.0, 1.0)),
        ("off by 1e-7", (1e-7, 0.0), (0.0, 0.0, 1.0)),
        ("tilted 1e-7", (0.0, 0.0), (1e-7, 0.0, 1.0)),
        ("parallel, off 0.3", (0.3, 0.0), (0.0, 0.0, 1.0)),
        ("square", (0.0, 0.0), (1.0, 0.0, 0.0)),
    ] {
        let u = if z.0 > 0.5 {
            Vec3::new(0.0, 1.0, 0.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let frame = geom::Frame::new(Point3::new(o.0, 0.0, o.1), Vec3::new(z.0, z.1, z.2), u);
        let ring = geom::RingTorus::fixture_at(1.0, 0.25, tol());
        println!(
            "{what}: {:?}",
            sheet.trace(&geom::Surface::Torus { frame, ring }, Inner)
        );
    }
    for turn in [1.0, 3.5, 6.0] {
        let part = sweep::test_support::keyed::revolved_about_y(
            vec![
                (Point2::new(0.5, 0.0), 0.0),
                (Point2::new(2.0, 0.0), 0.0),
                (Point2::new(2.0, 1.0), 0.0),
                (Point2::new(1.4, 1.0), -1.0),
                (Point2::new(1.0, 1.0), 0.0),
                (Point2::new(0.5, 1.0), 0.0),
            ],
            sweep::Revolution::Partial(turn),
            tol(),
        );
        for fillet in [true, false] {
            match blend(&part.body, &[part.rim_seed(0, 3)], fillet, 0.05) {
                Ok(o) => println!(
                    "partial {turn} fillet {fillet}: builds tier3 {}",
                    validate_geometric(&o.body, tol()).is_ok()
                ),
                Err(e) => println!("partial {turn} fillet {fillet}: {} {e}", kind(&e)),
            }
        }
    }
}

/// Rims a boolean made, split by the operands' own seams: a groove cut
/// round a slab, and two cones' crest whose chamfer is flat.
#[test]
fn p8_boolean_rims() {
    use topo::BooleanOp;
    let part = |v: Vec<V>| turned(&[v]).unwrap().body;
    let cone = part(vec![
        (0.0, 0.0, 0.0),
        (2.0, 0.0, 0.0),
        (0.5, 1.5, 0.0),
        (0.0, 1.5, 0.0),
    ]);
    let bowl = part(vec![
        (0.0, 1.8, 0.0),
        (0.0, 1.0, 0.0),
        (0.9, 1.0 - 0.1, 0.0),
        (1.8, 1.8, 0.0),
    ]);
    let ring = part(vec![(1.2, 1.2, 1.0), (0.8, 1.2, 1.0)]);
    let slab = part(vec![
        (0.0, 0.0, 0.0),
        (2.0, 0.0, 0.0),
        (2.0, 1.2, 0.0),
        (0.0, 1.2, 0.0),
    ]);
    for (name, a, b) in [
        ("cone less bowl", &cone, &bowl),
        ("slab less ring", &slab, &ring),
    ] {
        for op in [BooleanOp::Subtract, BooleanOp::Union] {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                sweep::test_support::realized(op, a, b, tol())
            }));
            let Ok(body) = r else {
                println!("{name} {op:?}: no boolean");
                continue;
            };
            for e in topo::query::all_edges(&body) {
                let s = topo::readback::edge_sides(&body, e).unwrap();
                if s.plus.face == s.minus.face {
                    continue;
                }
                let rim = topo::query::rim_of(&body, e);
                let k = |f| body.face_surface(f).unwrap().kind();
                let Ok(rim) = rim else { continue };
                for fillet in [true, false] {
                    match blend(&body, &rim, fillet, 0.04) {
                        Ok(o) => println!(
                            "{name} {op:?} {:?}-{:?} x{} fillet {fillet}: {:?} tier3 {}",
                            k(s.plus.face),
                            k(s.minus.face),
                            rim.len(),
                            o.body.face_surface(o.band_faces[0]).unwrap().kind(),
                            validate_geometric(&o.body, tol()).is_ok()
                        ),
                        Err(e) => println!(
                            "{name} {op:?} {:?}-{:?} x{} fillet {fillet}: {}",
                            k(s.plus.face),
                            k(s.minus.face),
                            rim.len(),
                            kind(&e)
                        ),
                    }
                }
            }
        }
    }
}

/// A gentle crest: a cylinder into a convex round, `open` off smooth.
#[test]
fn p9_a_gentle_crest() {
    for off in [10.0f64, 20.0, 40.0] {
        let (r, o) = (0.6f64, off.to_radians());
        let turn = 1.4f64;
        let c = (2.0 - r * o.cos(), 1.0 - r * o.sin());
        let e = (c.0 + r * (o + turn).cos(), c.1 + r * (o + turn).sin());
        let part = vec![
            (0.5, 0.0, 0.0),
            (2.0, 0.0, 0.0),
            (2.0, 1.0, (turn / 4.0).tan()),
            (e.0, e.1, 0.0),
            (0.5, e.1, 0.0),
        ];
        let m = turned(&[part]).unwrap();
        let stop = 2.0 * r * o.sin();
        for d in [0.5 * stop, 0.95 * stop, 1.05 * stop, 1.5 * stop, 0.5] {
            match blend(&m.body, &[m.one_edge_rim(0, 2)], false, d) {
                Ok(o) => println!(
                    "crest {off} deg, d {d:.4} (second crossing {stop:.4}): builds tier3 {}",
                    validate_geometric(&o.body, tol()).is_ok()
                ),
                Err(e) => println!(
                    "crest {off} deg, d {d:.4} (second crossing {stop:.4}): {} {e}",
                    kind(&e)
                ),
            }
        }
    }
}

#[test]
fn p10_replay() {
    let tri: Vec<V> = vec![
        (2.717242906655781, -0.29037795290752033, -0.4107009092059593),
        (2.4099662108871684, 0.4490751097531397, 0.0),
        (2.2129084330609237, 0.2661104921586275, 0.3806661777621027),
    ];
    let voids: Vec<Vec<V>> = vec![vec![
        (2.3110730072942633, 0.21026382859617265, 0.0),
        (2.3190730072942634, 0.21026382859617265, 0.0),
        (2.3190730072942634, 0.21826382859617266, 0.0),
        (2.3110730072942633, 0.21826382859617266, 0.0),
    ]];
    for loops in [vec![tri.clone()], [vec![tri.clone()], voids].concat()] {
        let m = turned(&loops).unwrap();
        for d in [0.1, 0.3, 0.45, 0.55, 0.6, 0.63, 0.6547936072956011] {
            println!(
                "replay x{} d {d}: {:?}",
                loops.len(),
                blend(&m.body, &[m.one_edge_rim(0, 0)], false, d)
                    .map(|o| (
                        validate_geometric(&o.body, tol()).is_ok(),
                        volume(&o.body).unwrap() - volume(&m.body).unwrap()
                    ))
                    .map_err(|e| format!("{e}"))
            );
        }
    }
}

/// A void straddling the band a chamfer builds across a curved fin.
#[test]
fn p11_a_void_across_the_band() {
    let (open, r) = (0.14f64, 1.0f64);
    for d in [0.3f64, 0.5] {
        let x = 2.0 * (d / 2.0 / r).asin();
        let c = (4.0 - open.cos(), 2.0 - open.sin());
        let fa = (c.0 + (open - x).cos(), c.1 + (open - x).sin());
        let fb = (3.0 + x.cos(), 2.0 - x.sin());
        let gap = len(sub(fa, fb));
        let mid = (0.5 * (fa.0 + fb.0), 0.5 * (fa.1 + fb.1));
        let n = ((fb.1 - fa.1) / gap, -(fb.0 - fa.0) / gap);
        for off in [-0.24f64, -0.12, -0.06, 0.0, 0.06, 0.12, 0.24, 0.4] {
            let q = (mid.0 - n.0 * off * gap, mid.1 - n.1 * off * gap);
            let q = if off == 0.0 { mid } else { q };
            let up = (q.0 - mid.0) * (4.0 - mid.0) + (q.1 - mid.1) * (2.0 - mid.1);
            for deep in [false, true] {
                let m = match fin(r, open, Some(q), gap * if deep { 0.15 } else { 0.08 }) {
                    Ok(m) => m,
                    Err(e) => {
                        println!("d {d} off {off}: {e}");
                        continue;
                    }
                };
                let out = blend(&m.body, &[m.one_edge_rim(0, 4)], false, d);
                println!(
                    "d {d} void half {} at {:.3} of the gap {} the band: {}",
                    if deep { 0.15 } else { 0.08 },
                    off.abs(),
                    if up > 0.0 { "past" } else { "short of" },
                    match out {
                        Ok(o) => format!(
                            "BUILT tier3 {:?}",
                            validate_geometric(&o.body, tol()).map_err(|e| format!("{e:?}")
                                .chars()
                                .take(200)
                                .collect::<String>())
                        ),
                        Err(e) => format!("{} {e}", kind(&e)),
                    }
                );
            }
        }
    }
}

/// A notch, or a rib, that runs up a curved fin or slot from its open end
/// into what the band takes: one shell, so no cavity to misplace.
#[test]
fn p12_a_rib_up_a_curved_slot() {
    let turn = 0.8f64;
    for open in [0.14f64, 0.3] {
        for concave in [true, false] {
            for (fillet, s) in [
                (false, 0.5f64),
                (true, if open < 0.2 { 0.02 } else { 0.05 }),
                (true, if open < 0.2 { 0.045 } else { 0.05 }),
            ] {
                for top in [0.6f64, 0.42, 0.3, 0.2] {
                    let p = (4.0, 2.0);
                    let c = (4.0 - open.cos(), 2.0 - open.sin());
                    let a = |t: f64| (c.0 + (open - t).cos(), c.1 + (open - t).sin());
                    let b = |t: f64| (3.0 + t.cos(), 2.0 - t.sin());
                    let at = |t: f64, w: f64| {
                        let (x, y) = (a(t), b(t));
                        (y.0 + w * (x.0 - y.0), y.1 + w * (x.1 - y.1))
                    };
                    let bulge = (turn / 4.0).tan();
                    let (ae, be) = (a(turn), b(turn));
                    // The rib's own sides curve with the walls.
                    let (r1, r2, r3, r4) =
                        (at(turn, 0.6), at(top, 0.6), at(top, 0.4), at(turn, 0.4));
                    let rb = ((turn - top) / 4.0).tan();
                    let t: Vec<V> = vec![
                        (p.0, p.1, -bulge),
                        (be.0, be.1, 0.0),
                        (r4.0, r4.1, rb),
                        (r3.0, r3.1, 0.0),
                        (r2.0, r2.1, -rb),
                        (r1.0, r1.1, 0.0),
                        (ae.0, ae.1, bulge),
                    ];
                    let loops = if concave {
                        vec![
                            vec![
                                (1.0, 0.0, 0.0),
                                (6.0, 0.0, 0.0),
                                (6.0, 3.0, 0.0),
                                (1.0, 3.0, 0.0),
                            ],
                            t,
                        ]
                    } else {
                        vec![t]
                    };
                    let m = match turned(&loops) {
                        Ok(m) => m,
                        Err(e) => {
                            println!("fixture {e}");
                            continue;
                        }
                    };
                    let out = blend(
                        &m.body,
                        &[m.one_edge_rim(usize::from(concave), 0)],
                        fillet,
                        s,
                    );
                    println!(
                        "open {open} concave {concave} fillet {fillet} rib to {top}: {}",
                        match out {
                            Ok(o) => format!(
                                "BUILT tier3 {:?} dv {:?} mesh {:?}",
                                validate_geometric(&o.body, tol()).map_err(|e| format!("{e:?}")
                                    .chars()
                                    .take(200)
                                    .collect::<String>()),
                                volume(&o.body).unwrap() - volume(&m.body).unwrap(),
                                mesh::tessellate(
                                    &topo::test_support::finished(
                                        "x",
                                        o.body.clone().into_body(),
                                        tol()
                                    ),
                                    5e-3,
                                    tol()
                                )
                                .map(|x| mesh::validate::check_mesh(&x).is_ok())
                                .map_err(|e| format!("{e:?}").chars().take(80).collect::<String>())
                            ),
                            Err(e) => format!("{} {e}", kind(&e)),
                        }
                    );
                }
            }
        }
    }
}

/// One side of a wedge from its corner: a line's far end, or a circle and
/// the way round it.
#[derive(Clone, Copy)]
enum Leg {
    To(P),
    Arc(P, f64, f64),
}

impl Leg {
    /// The point of the leg at straight-line distance `s` from `p`.
    fn at(self, p: P, s: f64) -> P {
        match self {
            Self::To(q) => {
                let l = len(sub(q, p));
                (p.0 + (q.0 - p.0) * s / l, p.1 + (q.1 - p.1) * s / l)
            }
            Self::Arc(c, r, way) => {
                let t = (p.1 - c.1).atan2(p.0 - c.0) + way * 2.0 * (s / 2.0 / r).asin();
                (c.0 + r * t.cos(), c.1 + r * t.sin())
            }
        }
    }
    fn bulge(self, s: f64) -> f64 {
        match self {
            Self::To(_) => 0.0,
            Self::Arc(_, r, way) => way * ((s / 2.0 / r).asin() / 2.0).tan(),
        }
    }
}

/// Wedges whose own link might misplace a side: a cone's far nappe, cusps
/// and knives. A rib up the middle to `top`, both material sides.
#[test]
fn p13_a_rib_in_odd_wedges() {
    let q = (4.0, 2.0);
    let hat = (2.0, 0.0);
    let families: [(&str, P, [Leg; 2], f64, &[(bool, f64)]); 5] = [
        (
            "two cones, over one's apex",
            hat,
            [Leg::To((0.0, 0.5)), Leg::To((0.0, 1.5))],
            1.9,
            &[(false, 1.2), (false, 1.4), (false, 1.6), (true, 0.2)],
        ),
        (
            "a cone and a plane",
            hat,
            [Leg::To((0.0, 0.5)), Leg::To((0.0, 0.0))],
            1.9,
            &[(false, 1.2), (false, 1.6)],
        ),
        (
            "a cusp curving one way",
            q,
            [
                Leg::Arc((3.0, 2.0), 1.0, -1.0),
                Leg::Arc((3.4, 2.0), 0.6, -1.0),
            ],
            0.9,
            &[(false, 0.5), (true, 0.02)],
        ),
        (
            "a knife between two rounds",
            q,
            [
                Leg::Arc((3.0, 2.0), 1.0, -1.0),
                Leg::Arc((4.6, 2.0), 0.6, 1.0),
            ],
            0.9,
            &[(false, 0.5), (true, 0.05)],
        ),
        (
            "a wide cusp into a big round",
            q,
            [
                Leg::Arc((1.0, 2.0), 3.0, -1.0),
                Leg::Arc((3.5, 2.0), 0.5, -1.0),
            ],
            0.9,
            &[(false, 0.5), (true, 0.05)],
        ),
    ];
    for (name, p, legs, end, verbs) in families {
        let at = |s: f64, w: f64| {
            let (x, y) = (legs[0].at(p, s), legs[1].at(p, s));
            (x.0 + w * (y.0 - x.0), x.1 + w * (y.1 - x.1))
        };
        for concave in [false, true] {
            for &(fillet, size) in verbs {
                for top in [1.1f64, 0.92, 0.8, 0.6, 0.4] {
                    let tip = if fillet {
                        end * 0.95 * top / 1.1
                    } else {
                        size * top
                    };
                    if tip >= end * 0.97 {
                        continue;
                    }
                    let (a, b) = (at(end, 0.0), at(end, 1.0));
                    let mut t: Vec<V> = vec![(p.0, p.1, legs[0].bulge(end)), (a.0, a.1, 0.0)];
                    let steps = 4;
                    let s = |i: i32| end + (tip - end) * f64::from(i) / f64::from(steps);
                    t.extend((0..=steps).map(|i| at(s(i), 0.45)).map(|c| (c.0, c.1, 0.0)));
                    t.extend(
                        (0..=steps)
                            .rev()
                            .map(|i| at(s(i), 0.55))
                            .map(|c| (c.0, c.1, 0.0)),
                    );
                    t.push((b.0, b.1, -legs[1].bulge(end)));
                    let loops = if concave {
                        vec![
                            vec![
                                (0.02, -1.0, 0.0),
                                (6.0, -1.0, 0.0),
                                (6.0, 3.0, 0.0),
                                (0.02, 3.0, 0.0),
                            ],
                            t,
                        ]
                    } else {
                        vec![t]
                    };
                    let m = match turned(&loops) {
                        Ok(m) => m,
                        Err(e) => {
                            println!(
                                "{name}: fixture {}",
                                e.chars().take(120).collect::<String>()
                            );
                            continue;
                        }
                    };
                    let out = blend(
                        &m.body,
                        &[m.one_edge_rim(usize::from(concave), 0)],
                        fillet,
                        size,
                    );
                    println!(
                        "{name}, concave {concave}, {} {size}, rib to {tip:.3}: {}",
                        if fillet { "fillet" } else { "chamfer" },
                        match out {
                            Ok(o) => format!(
                                "BUILT tier3 {} dv {:.6}",
                                validate_geometric(&o.body, tol()).is_ok(),
                                volume(&o.body).unwrap() - volume(&m.body).unwrap()
                            ),
                            Err(e) => format!(
                                "{} {}",
                                kind(&e),
                                format!("{e}").chars().take(150).collect::<String>()
                            ),
                        }
                    );
                }
            }
        }
    }
}

/// A thin hat between two cones. A cone's distance counts both nappes, so
/// past the lower cone's apex the band's side of it reads as the other.
/// The rib stands up through the band there, near the upper cone.
#[test]
fn show_p15_past_a_cones_apex() {
    p15_past_a_cones_apex();
    panic!("shown");
}

fn p15_past_a_cones_apex() {
    let p = (2.0f64, 0.0f64);
    let legs = [Leg::To((0.0, 0.5)), Leg::To((0.0, 1.5))];
    let at = |s: f64, w: f64| {
        let (x, y) = (legs[0].at(p, s), legs[1].at(p, s));
        (x.0 + w * (y.0 - x.0), x.1 + w * (y.1 - x.1))
    };
    let end = 1.9;
    for concave in [false, true] {
        for (fillet, size, w0, w1, tips) in [
            (false, 1.6, 0.75, 0.85, [1.7, 1.5, 1.45]),
            (true, 0.25, 0.86, 0.94, [1.8, 1.5, 1.45]),
        ] {
            for tip in tips.map(Some).into_iter().chain([None]) {
                let mut t: Vec<V> = vec![(p.0, p.1, 0.0)];
                let mut run = vec![(end, 0.0)];
                if let Some(tip) = tip {
                    run.extend([(end, w0), (tip, w0), (tip, w1), (end, w1)]);
                }
                run.push((end, 1.0));
                t.extend(
                    run.into_iter()
                        .map(|(s, w)| at(s, w))
                        .map(|c| (c.0, c.1, 0.0)),
                );
                let mut loops = vec![t];
                if concave {
                    let block = [(0.02, -1.0), (6.0, -1.0), (6.0, 3.0), (0.02, 3.0)];
                    loops.insert(0, block.map(|(x, y)| (x, y, 0.0)).to_vec());
                }
                let m = turned(&loops).unwrap();
                let rim = [m.one_edge_rim(usize::from(concave), 0)];
                println!(
                    "hat, concave {concave}, fillet {fillet} {size}, rib to {tip:?}: {}",
                    match blend(&m.body, &rim, fillet, size) {
                        Ok(o) => format!(
                            "BUILT tier3 {} dv {:.6} mesh {:?}",
                            validate_geometric(&o.body, tol()).is_ok(),
                            volume(&o.body).unwrap() - volume(&m.body).unwrap(),
                            mesh::tessellate(
                                &topo::test_support::finished(
                                    "x",
                                    o.body.clone().into_body(),
                                    tol()
                                ),
                                5e-3,
                                tol()
                            )
                            .map(|x| mesh::validate::check_mesh(&x).is_ok())
                            .is_ok()
                        ),
                        Err(e) => format!(
                            "{} {}",
                            kind(&e),
                            format!("{e}").chars().take(190).collect::<String>()
                        ),
                    }
                );
            }
        }
    }
}

/// A prism of an outline of the plane `z = 0`, `depth` high, lifted `foot`.
fn slab(outline: &[V], foot: f64, depth: f64) -> Body<f64> {
    let l = bulge_loop(
        outline
            .iter()
            .map(|&(x, y, b)| (Point2::new(x, y), b))
            .collect(),
    );
    let pf = Profile::new(SketchPlane::<f64>::xy(), vec![l])
        .validate_recording(tol())
        .unwrap()
        .0;
    let side = sweep::ExtrudeSide::Along;
    let made = sweep::extrude(&pf, sweep::Extrusion::Distance { depth, side }, tol()).unwrap();
    let up = geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, foot)).unwrap();
    topo::transform_rigid(&made.body.into_body(), &up).unwrap()
}

fn boxed(c: Point3<f64>, h: f64) -> Body<f64> {
    slab(
        &[
            (c.x - h, c.y - h, 0.0),
            (c.x + h, c.y - h, 0.0),
            (c.x + h, c.y + h, 0.0),
            (c.x - h, c.y + h, 0.0),
        ],
        c.z - h,
        2.0 * h,
    )
}

fn minus(a: &Body<f64>, b: &Body<f64>) -> Body<f64> {
    sweep::test_support::realized(topo::BooleanOp::Subtract, a, b, tol())
}

/// `body` without what lies past the plane through `at` with normal `n`.
fn cut(body: &Body<f64>, at: Point3<f64>, n: Vec3<f64>) -> Body<f64> {
    let k = 40.0;
    let tool = slab(
        &[(-k, -k, 0.0), (k, -k, 0.0), (k, k, 0.0), (-k, k, 0.0)],
        0.0,
        80.0,
    );
    let to = geom_core::RigidMotion::aimed(at, geom_core::UnitVec3::squared(n)).unwrap();
    minus(body, &topo::transform_rigid(&tool, &to).unwrap())
}

fn edge_on(body: &Body<f64>, on: impl Fn(Point3<f64>) -> bool) -> EdgeKey {
    topo::query::all_edges(body)
        .into_iter()
        .find(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            let p = |v| topo::readback::vertex_point(body, v).unwrap();
            on(p(a)) && on(p(b))
        })
        .expect("the edge")
}

fn said(body: &Body<f64>, out: &Result<Blended<f64>, BlendError>) -> String {
    match out {
        Ok(o) => format!(
            "BUILT tier3 {} dv {:.6}",
            validate_geometric(&o.body, tol()).is_ok(),
            volume(&o.body).unwrap() - volume(body).unwrap()
        ),
        Err(e) => format!(
            "{} {}",
            kind(e),
            format!("{e}").chars().take(170).collect::<String>()
        ),
    }
}

/// An obstacle in the band is met; whatever builds is valid. Counts, and
/// prints each row that is neither.
fn tell(
    t: &mut BTreeMap<String, u32>,
    hit: bool,
    what: &str,
    body: &Body<f64>,
    out: &Result<Blended<f64>, BlendError>,
) {
    let s = said(body, out);
    let head: String = s
        .chars()
        .take(22)
        .collect::<String>()
        .split(" dv")
        .next()
        .unwrap()
        .to_string();
    bump(
        t,
        format!("{} : {head}", if hit { "in the band" } else { "clear" }),
    );
    let fine = match out {
        Ok(o) => !hit && validate_geometric(&o.body, tol()).is_ok(),
        Err(BlendError::NotFinished { .. }) => false,
        Err(_) => true,
    };
    if !fine {
        println!("  WRONG {what} (in the band {hit}): {s}");
    }
}

/// Random straight-legged wedges about the axis, their extensions' apexes
/// anywhere, and a rib at a random place across them.
#[test]
fn show_p17_random_cone_wedges() {
    p17_random_cone_wedges();
    panic!("shown");
}

fn p17_random_cone_wedges() {
    let mut g = Rng(env("RV_SEED", 5) | 1);
    let mut t = BTreeMap::new();
    let mut n = 0;
    while n < env("RV_N", 120) {
        let up = if g.u() < 0.5 { 1.0 } else { -1.0 };
        let p = (2.0f64, 0.0f64);
        // From the axis's side: angles from `-x`, both upward legs.
        let a0 = g.r(-0.2, 0.7);
        let wedge = g.r(0.25, 1.9);
        let dir = |a: f64| (p.0 - a.cos() * 8.0, up * a.sin() * 8.0);
        let legs = [Leg::To(dir(a0)), Leg::To(dir(a0 + wedge))];
        let end = (1.93 / a0.cos().max((a0 + wedge).cos()).max(0.2)).min(2.2);
        let at = |s: f64, w: f64| {
            let (x, y) = (legs[0].at(p, s), legs[1].at(p, s));
            (x.0 + w * (y.0 - x.0), x.1 + w * (y.1 - x.1))
        };
        let foot = g.r(0.5, 0.95) * end;
        let w0 = g.r(0.1, 0.8);
        let w1 = w0 + 0.08;
        let tip = g.r(0.5, 0.98) * end;
        let fillet = g.u() < 0.5;
        let h = wedge / 2.0;
        let size = if fillet { foot * h.tan() } else { foot };
        let c = (
            p.0 - foot / h.cos() * (a0 + h).cos(),
            up * foot / h.cos() * (a0 + h).sin(),
        );
        let along = |leg: Leg, q: P| {
            let u = sub(leg.at(p, 1.0), p);
            u.0 * (q.0 - p.0) + u.1 * (q.1 - p.1)
        };
        // How deep the rib's tip is in the band.
        let depth = (0..=20)
            .map(|i| at(tip, w0 + (w1 - w0) * f64::from(i) / 20.0))
            .map(|q| {
                if fillet {
                    (len(sub(q, c)) - size)
                        .min(foot - along(legs[0], q))
                        .min(foot - along(legs[1], q))
                } else {
                    (foot - tip) * h.cos()
                }
            })
            .fold(f64::MIN, f64::max);
        if depth.abs() < 0.01 {
            continue;
        }
        n += 1;
        let concave = g.u() < 0.5;
        let outline: Vec<V> = [
            p,
            at(end, 0.0),
            at(end, w0),
            at(tip, w0),
            at(tip, w1),
            at(end, w1),
            at(end, 1.0),
        ]
        .iter()
        .map(|q| (q.0, q.1, 0.0))
        .collect();
        let mut loops = vec![outline];
        if concave {
            loops.insert(
                0,
                vec![
                    (0.02, -5.0, 0.0),
                    (7.0, -5.0, 0.0),
                    (7.0, 5.0, 0.0),
                    (0.02, 5.0, 0.0),
                ],
            );
        }
        let Ok(m) = turned(&loops) else {
            bump(&mut t, "fixture".into());
            continue;
        };
        let out = blend(
            &m.body,
            &[m.one_edge_rim(usize::from(concave), 0)],
            fillet,
            size,
        );
        tell(
            &mut t,
            depth > 0.0,
            &format!(
                "up {up} a0 {a0} wedge {wedge} end {end} foot {foot} rib {w0}..{w1} tip {tip} fillet {fillet} concave {concave}"
            ),
            &m.body,
            &out,
        );
    }
    println!("cones {t:#?}");
}

/// Voids just inside a round that runs into a hollow, nearly smooth, and
/// the same with a loose ring in a groove of that shape.
#[test]
fn show_p18_behind_the_hollows_chord() {
    p18_behind_the_hollows_chord();
    panic!("shown");
}

fn p18_behind_the_hollows_chord() {
    let mut g = Rng(env("RV_SEED", 6) | 1);
    let mut t = BTreeMap::new();
    let mut n = 0;
    while n < env("RV_N", 60) {
        let (off, big, d) = (g.r(0.01, 0.25), g.r(1.6, 4.0), g.r(1.0, 1.9));
        let (x, y) = ((d / 2.0f64).asin(), (d / 2.0 / big).asin());
        let e = y - off;
        if e < 0.12 || -off - x + 3.0 * y > -0.02 || 2.0 * y > 1.5 {
            continue;
        }
        n += 1;
        let (tr, th) = (2.85f64, 2.0 * y + 0.1);
        let c = (5.0f64, 0.0f64);
        let p = (6.0f64, 0.0f64);
        let bottom = (c.0 + tr.cos(), -tr.sin());
        let h = (p.0 + big * off.cos(), big * off.sin());
        let top = (h.0 - big * (off - th).cos(), h.1 - big * (off - th).sin());
        let part: Vec<V> = vec![
            (bottom.0, bottom.1, (tr / 4.0).tan()),
            (p.0, p.1, -(th / 4.0).tan()),
            (top.0, top.1, 0.0),
            (2.0, top.1, 0.0),
            (2.0, bottom.1, 0.0),
        ];
        let turn = g.r(0.4, 1.6) * e;
        let sag = 2.0 * (turn / 2.0).sin() * (e - turn / 2.0).sin();
        let r = 1.0 - g.r(0.2, 0.8) * sag;
        let b = 0.1 * sag;
        let q = (c.0 + r * turn.cos(), -r * turn.sin());
        let sq: Vec<V> = vec![
            (q.0 - b, q.1 - b, 0.0),
            (q.0 + b, q.1 - b, 0.0),
            (q.0 + b, q.1 + b, 0.0),
            (q.0 - b, q.1 + b, 0.0),
        ];
        let ring = g.u() < 0.5;
        let what = format!("off {off} big {big} d {d} turn {turn} r {r} loose ring {ring}");
        if ring {
            let block: Vec<V> = vec![
                (1.0, -4.0, 0.0),
                (12.0, -4.0, 0.0),
                (12.0, 6.0, 0.0),
                (1.0, 6.0, 0.0),
            ];
            let (Ok(m), Ok(bead)) = (turned(&[block, part]), turned(&[sq])) else {
                bump(&mut t, "fixture".into());
                continue;
            };
            let both =
                sweep::test_support::realized(topo::BooleanOp::Union, &m.body, &bead.body, tol());
            let rim = edge_on(&both, |q| {
                (q.x.hypot(q.z) - 6.0).abs() < 1e-9 && q.y.abs() < 1e-9
            });
            tell(&mut t, true, &what, &both, &blend(&both, &[rim], false, d));
        } else {
            let Ok(m) = turned(&[part, sq]) else {
                bump(&mut t, "fixture".into());
                continue;
            };
            tell(
                &mut t,
                true,
                &what,
                &m.body,
                &blend(&m.body, &[m.one_edge_rim(0, 1)], false, d),
            );
        }
    }
    println!("hollows {t:#?}");
}

/// A loose ring in a plain groove, in the band and past it.
#[test]
fn show_p19_a_loose_ring_in_a_groove() {
    p19_a_loose_ring_in_a_groove();
    panic!("shown");
}

fn p19_a_loose_ring_in_a_groove() {
    let mut t = BTreeMap::new();
    for fillet in [false, true] {
        for s in [0.05, 0.12, 0.2, 0.7] {
            let block = vec![
                (1.0, 0.0, 0.0),
                (5.0, 0.0, 0.0),
                (5.0, 2.0, 0.0),
                (4.0, 2.0, 0.0),
                (4.0, 1.0, 0.0),
                (2.0, 1.0, 0.0),
                (2.0, 2.0, 0.0),
                (1.0, 2.0, 0.0),
            ];
            let (x, y, b) = (2.0 + s, 1.0 + s, 0.01);
            let sq = vec![
                (x - b, y - b, 0.0),
                (x + b, y - b, 0.0),
                (x + b, y + b, 0.0),
                (x - b, y + b, 0.0),
            ];
            let (m, bead) = (turned(&[block]).unwrap(), turned(&[sq]).unwrap());
            let both =
                sweep::test_support::realized(topo::BooleanOp::Union, &m.body, &bead.body, tol());
            let rim = edge_on(&both, |q| {
                (q.x.hypot(q.z) - 2.0).abs() < 1e-9 && (q.y - 1.0).abs() < 1e-9
            });
            let size = if fillet { 1.0 } else { 0.5 };
            tell(
                &mut t,
                s < 0.24,
                &format!("ring at {s} fillet {fillet}"),
                &both,
                &blend(&both, &[rim], fillet, size),
            );
        }
    }
    println!("rings {t:#?}");
}

/// A short straight edge between two ends that lean any way, and a small
/// cavity in or past the band; the pocket of the same shape too, with a
/// loose block in it.
#[test]
fn show_p16_leaning_ends() {
    p16_leaning_ends();
    panic!("shown");
}

fn p16_leaning_ends() {
    let mut g = Rng(env("RV_SEED", 7) | 1);
    let mut t = BTreeMap::new();
    let mut n = 0;
    while n < env("RV_N", 120) {
        let w = g.r(0.3, 1.5);
        let mut lean = || [g.r(-2.5, 2.5), g.r(-2.5, 2.5)];
        let ends = [lean(), lean()];
        // The ends at (y, z): x from `l` to `r`.
        let l = |y: f64, z: f64| ends[0][0] * y + ends[0][1] * z;
        let r = |y: f64, z: f64| w + ends[1][0] * y + ends[1][1] * z;
        let s = g.r(0.2, 0.9);
        let fillet = g.u() < 0.5;
        let (y, z) = (g.r(0.05, 1.0) * s, g.r(0.05, 1.0) * s);
        let h = 0.012;
        let room = |y: f64, z: f64| r(y, z) - l(y, z) > 0.15;
        if !room(s, 0.0) || !room(0.0, s) || !room(y, z) {
            continue;
        }
        let deep = if fillet {
            (s - y).hypot(s - z) - s
        } else {
            (s - y - z) / 2f64.sqrt()
        };
        if deep.abs() < 0.03 {
            continue;
        }
        n += 1;
        let k = 1.2;
        let mut bar = slab(
            &[
                (-9.0, 0.0, 0.0),
                (9.0, 0.0, 0.0),
                (9.0, k, 0.0),
                (-9.0, k, 0.0),
            ],
            0.0,
            k,
        );
        bar = cut(
            &bar,
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(-1.0, ends[0][0], ends[0][1]),
        );
        bar = cut(
            &bar,
            Point3::new(w, 0.0, 0.0),
            Vec3::new(1.0, -ends[1][0], -ends[1][1]),
        );
        let f = g.r(0.1, 0.9);
        let x = l(y, z) + 0.06 + f * (r(y, z) - l(y, z) - 0.12);
        bar = minus(&bar, &boxed(Point3::new(x, y, z), h));
        let pocket = g.u() < 0.3;
        if pocket {
            bar = minus(
                &slab(
                    &[
                        (-12.0, -2.0, 0.0),
                        (12.0, -2.0, 0.0),
                        (12.0, 3.0, 0.0),
                        (-12.0, 3.0, 0.0),
                    ],
                    -2.0,
                    5.0,
                ),
                &bar,
            );
        }
        let edge = edge_on(&bar, |q| q.y.abs() < 1e-9 && q.z.abs() < 1e-9);
        let out = blend(&bar, &[edge], fillet, s);
        tell(
            &mut t,
            deep > 0.0,
            &format!(
                "w {w} ends {ends:?} size {s} fillet {fillet} cavity {x} {y} {z} pocket {pocket}"
            ),
            &bar,
            &out,
        );
    }
    println!("leaning {t:#?}");
}

/// A ruling fillet of a flatted rod, its end leaning: the far foot runs
/// farther from the edge than the ball's centre stands, and so farther
/// along the lean than the window's pad.
#[test]
fn show_p20_a_rod_with_a_leaning_end() {
    p20_a_rod_with_a_leaning_end();
    panic!("shown");
}

fn p20_a_rod_with_a_leaning_end() {
    let turn = 4.0 * std::f64::consts::PI / 3.0;
    let x = 0.75f64.sqrt();
    for lean in [0.0f64, 1.0, 2.0] {
        for (r, up) in [
            (0.745, None),
            (0.745, Some(1.18f64)),
            (0.745, Some(0.9)),
            (0.745, Some(0.3)),
            (0.2, Some(1.18)),
        ] {
            let rod = slab(&[(-x, -0.5, 0.0), (x, -0.5, (turn / 4.0).tan())], 0.0, 9.0);
            let mut rod = if lean == 0.0 {
                rod
            } else {
                cut(
                    &rod,
                    Point3::new(0.0, -0.5, 3.0),
                    Vec3::new(0.0, -lean, 1.0),
                )
            };
            let foot = if lean == 0.0 { 8.0 } else { 3.0 };
            if let Some(up) = up {
                let y = -0.5 + up;
                let c = (-(0.255f64.powi(2) - 0.245f64.powi(2)).sqrt(), 0.245);
                let wall = -(1.0f64 - y * y).sqrt();
                let ball = c.0 - (0.745f64.powi(2) - (y - c.1).powi(2)).max(0.0).sqrt();
                rod = minus(
                    &rod,
                    &boxed(
                        Point3::new(0.5 * (wall + ball), y, foot + lean * up - 0.09),
                        0.008,
                    ),
                );
            }
            let edge = edge_on(&rod, |q| (q.x + x).abs() < 1e-9 && (q.y + 0.5).abs() < 1e-9);
            println!(
                "rod, lean {lean}, fillet {r}, cavity up {up:?}: {}",
                said(&rod, &blend(&rod, &[edge], true, r))
            );
        }
    }
}

/// The same rod, with a cavity that runs across the band's face, and the
/// pocket of its shape with a loose bar there: neither is all in the band.
#[test]
fn show_p21_across_the_band_past_the_windows_pad() {
    p21_across_the_band_past_the_windows_pad();
    panic!("shown");
}

fn p21_across_the_band_past_the_windows_pad() {
    let turn = 4.0 * std::f64::consts::PI / 3.0;
    let x = 0.75f64.sqrt();
    let (lean, up, r) = (2.0f64, 1.18f64, 0.745);
    for pocket in [false, true] {
        for (from, to) in [(-0.71, -0.45), (-0.62, -0.45)] {
            let rod = slab(&[(-x, -0.5, 0.0), (x, -0.5, (turn / 4.0).tan())], 0.0, 9.0);
            let rod = cut(
                &rod,
                Point3::new(0.0, -0.5, 3.0),
                Vec3::new(0.0, -lean, 1.0),
            );
            let y = -0.5 + up;
            let z = 3.0 + lean * up - 0.09;
            let b = 0.008;
            let bar = slab(
                &[
                    (from, y - b, 0.0),
                    (to, y - b, 0.0),
                    (to, y + b, 0.0),
                    (from, y + b, 0.0),
                ],
                z - b,
                2.0 * b,
            );
            let mut rod = minus(&rod, &bar);
            if pocket {
                rod = minus(
                    &slab(
                        &[
                            (-3.0, -3.0, 0.0),
                            (3.0, -3.0, 0.0),
                            (3.0, 3.0, 0.0),
                            (-3.0, 3.0, 0.0),
                        ],
                        -1.0,
                        12.0,
                    ),
                    &rod,
                );
            }
            let edge = edge_on(&rod, |q| (q.x + x).abs() < 1e-9 && (q.y + 0.5).abs() < 1e-9);
            let out = blend(&rod, &[edge], true, r);
            println!(
                "rod, pocket {pocket}, bar x {from}..{to}: {}",
                said(&rod, &out)
            );
            if let Ok(o) = &out {
                let done = topo::test_support::finished("x", o.body.clone().into_body(), tol());
                println!(
                    "  mesh {:?}",
                    mesh::tessellate(&done, 5e-3, tol())
                        .map(|m| mesh::validate::check_mesh(&m).is_ok())
                        .map_err(|e| format!("{e:?}"))
                );
            }
        }
    }
}

/// The orchestrator's three cases and their generator (`h3_turned`,
/// SEED=9 N=300): a turned wedge with a small void in or past the ball's
/// band, read by the reach alone, and by the public door where it is clear.
#[test]
fn show_p22_h3_turned() {
    p22_h3_turned();
    panic!("shown");
}

fn p22_h3_turned() {
    use std::f64::consts::FRAC_PI_2;
    const MM: f64 = 1e-3;
    let mut g = Rng(env("SEED", 9).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 0..10 {
        g.u();
    }
    let (mut hit, mut clear_in, mut out, mut refused_out, mut other) = (0, 0, 0, 0, 0);
    let cr = |a: P, b: P| a.0 * b.1 - a.1 * b.0;
    let to = |a: P, b: P| (b.0 - a.0, b.1 - a.1);
    for case in 0..env("N", 300) {
        let th = g.r(0.12, 2.9);
        let dir = g.r(0.0, 6.283);
        let r = if g.u() < 0.5 { 1.0 } else { 0.2 };
        let ex = r / (th / 2.0).tan();
        let l = [ex * g.r(1.05, 1.6), ex * g.r(1.05, 1.6)];
        let u = [(dir.cos(), dir.sin()), ((dir + th).cos(), (dir + th).sin())];
        let big = l[0].max(l[1]);
        let x0 = if g.u() < 0.5 {
            big * 1.02 + 0.02
        } else {
            big + 20.0
        };
        let p = (x0, 0.0);
        let q = [
            (p.0 + l[0] * u[0].0, l[0] * u[0].1),
            (p.0 + l[1] * u[1].0, l[1] * u[1].1),
        ];
        let mid = ((dir + th / 2.0).cos(), (dir + th / 2.0).sin());
        let f = (r / (th / 2.0).sin() + 1.3 * r).max(big * 1.05);
        let far = (p.0 + f * mid.0, f * mid.1);
        if far.0 < 0.01 || q.iter().any(|q| q.0 < 0.01) {
            continue;
        }
        if cr(to(p, q[0]), to(q[0], far)) <= 1e-3
            || cr(to(q[0], far), to(far, q[1])) <= 1e-3
            || cr(to(far, q[1]), to(q[1], p)) <= 1e-3
        {
            continue;
        }
        let inside = g.u() < 0.5;
        let rho = r * g.u().sqrt();
        let gap = 10f64.powf(g.r(-2.5, -0.3)) * r;
        let hs = 0.004 * r;
        let ph = g.r(-1.0, 1.0) * (FRAC_PI_2 - th / 2.0);
        let rr = if inside { rho } else { r };
        let c = (
            p.0 + rr / (th / 2.0).sin() * mid.0,
            rr / (th / 2.0).sin() * mid.1,
        );
        let back = dir + th / 2.0 + PI + ph;
        let k = if inside { rho } else { r - gap - hs * 1.415 };
        let x = (c.0 + k * back.cos(), c.1 + k * back.sin());
        let d = to(p, x);
        if cr(u[0], d).min(cr(d, u[1])) < hs * 2.0 || x.0 < 0.02 {
            continue;
        }
        let ring = |v: &[P]| -> Vec<V> { v.iter().map(|&(x, y)| (x * MM, y * MM, 0.0)).collect() };
        let sq = [
            (x.0 - hs, x.1 - hs),
            (x.0 + hs, x.1 - hs),
            (x.0 + hs, x.1 + hs),
            (x.0 - hs, x.1 + hs),
        ];
        let Ok(m) = turned(&[ring(&[p, q[0], far, q[1]]), ring(&sq)]) else {
            other += 1;
            continue;
        };
        let rim = edge_on(&m.body, |q| {
            q.y.abs() < 1e-9 && (q.x.hypot(q.z) - p.0 * MM).abs() < 1e-9
        });
        // The final ball's centre, and whether the void's corners are all
        // outside it and between the contacts.
        let c1 = (
            p.0 + r / (th / 2.0).sin() * mid.0,
            r / (th / 2.0).sin() * mid.1,
        );
        let along = |v: P, w: P| (w.0 - p.0) * v.0 + (w.1 - p.1) * v.1;
        let truly = sq
            .iter()
            .all(|&w| len(sub(w, c1)) > r && along(u[0], w) < ex && along(u[1], w) < ex);
        let body = at_rest(&m.body, tol());
        let req = sweep::blend::BlendRequest {
            body: &body,
            records: &topo::ContactRecords::default(),
            meets: vec![sweep::blend::Meet::Edge(rim)],
            size: geom_core::Size::given(r * MM).unwrap(),
        };
        let band = geom_core::Band::linear(tol()).unwrap();
        let got = sweep::test_support::band_reach(&req, band);
        let named = env("SEED", 9) == 9 && [33, 84, 220].contains(&case);
        if inside {
            hit += 1;
            clear_in += u32::from(got.is_ok());
        } else {
            out += 1;
            refused_out += u32::from(got.is_err());
        }
        if named || inside && got.is_ok() || inside != truly {
            println!(
                "case {case} th {th:.4} dir {dir:.4} r {r} x0 {x0:.3} rho {rho:.4} ph {ph:.3} inside {inside} (by the final ball {truly}): reach {}; door {}",
                match &got {
                    Ok(()) => "CLEAR".into(),
                    Err(e) => format!(
                        "{} {}",
                        kind(e),
                        format!("{e}").chars().take(140).collect::<String>()
                    ),
                },
                said(&m.body, &blend(&m.body, &[rim], true, r * MM))
            );
        }
    }
    println!(
        "h3: inside {hit}, read clear {clear_in}; outside {out}, refused {refused_out}; no fixture {other}"
    );
}

/// p19's clear fillet: the same groove with no ring, and a size the wall
/// has room for.
#[test]
fn show_p23_the_groove_with_no_ring() {
    p23_the_groove_with_no_ring();
    panic!("shown");
}

fn p23_the_groove_with_no_ring() {
    for size in [1.0, 0.999, 0.9] {
        for ring in [None, Some(0.7)] {
            let block = vec![
                (1.0, 0.0, 0.0),
                (5.0, 0.0, 0.0),
                (5.0, 2.0, 0.0),
                (4.0, 2.0, 0.0),
                (4.0, 1.0, 0.0),
                (2.0, 1.0, 0.0),
                (2.0, 2.0, 0.0),
                (1.0, 2.0, 0.0),
            ];
            let mut body = turned(&[block]).unwrap().body;
            if let Some(s) = ring {
                let (x, y, b) = (2.0 + s, 1.0 + s, 0.01);
                let bead = turned(&[vec![
                    (x - b, y - b, 0.0),
                    (x + b, y - b, 0.0),
                    (x + b, y + b, 0.0),
                    (x - b, y + b, 0.0),
                ]])
                .unwrap();
                body =
                    sweep::test_support::realized(topo::BooleanOp::Union, &body, &bead.body, tol());
            }
            let rim = edge_on(&body, |q| {
                (q.x.hypot(q.z) - 2.0).abs() < 1e-9 && (q.y - 1.0).abs() < 1e-9
            });
            println!(
                "GROOVE fillet {size} ring {ring:?}: {}",
                said(&body, &blend(&body, &[rim], true, size))
            );
        }
    }
}
