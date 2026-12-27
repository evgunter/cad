//! Reviewer probe: bodies whose elliptic wall holds spline edges.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    missing_docs
)]
#[path = "review_a_common.rs"]
mod common;
use common::*;
use core::f64::consts::{PI, TAU};
use geom::Curve3;
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec};
use geom_core::{Affine3, Arc2, Band, Point2, Point3, RigidMotion, Tol, Vec2, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::{Extrusion, extrude};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::test_support::{
    mass_properties_with_face_areas, mass_properties_with_face_terms, resolution,
};
use topo::{AtRestBody, Body, ContactRecords, FaceKey, SolidContainment};

const R: f64 = 0.5;
const CX: f64 = 0.2;
const CY: f64 = 0.1;
const PHASE: f64 = 0.7;

fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(d)
}
fn finish(what: &str, b: Body<f64>, tol: Tol) -> AtRestBody<f64> {
    sweep::test_support::finished(what, b, tol)
}
fn circle(t: f64) -> Point3<f64> {
    Point3::new(CX + R * t.cos(), CY + R * t.sin(), 0.0)
}
/// The wall's curve over the path `(t, h)`.
fn on_wall(n: usize, v: Vec3<f64>, path: &dyn Fn(f64) -> (J, J)) -> Curve3<f64> {
    spline(n, &|s| {
        let (t, h) = path(s);
        [
            t.cos().k(R).add(J::c(CX)).add(h.k(v.x)),
            t.sin().k(R).add(J::c(CY)).add(h.k(v.y)),
            h.k(v.z),
        ]
    })
}
fn spans(turn: f64) -> usize {
    let e = Tol::witness().eps();
    let per = if e < 1e-10 {
        170.0
    } else if e < 1e-7 {
        54.0
    } else {
        20.0
    } * env("RA_FINE", 1.0);
    ((turn.abs() / TAU + 0.3) * per).ceil() as usize
}
fn pin(v: Vec3<f64>, tol: Tol) -> sweep::Extruded<f64> {
    let centre = Point2::new(CX, CY);
    let disc = RawLoop::new([(
        centre + Vec2::new(PHASE.cos(), PHASE.sin()) * R,
        Segment::Arc(Arc2 {
            centre,
            radius: R,
            sweep: TAU,
        }),
    )]);
    let disc = Profile::new(SketchPlane::xy(), vec![disc])
        .validate(tol)
        .unwrap();
    extrude(&disc, Extrusion::Vector(v), tol).unwrap()
}
fn lean(ratio: f64, phi: f64, h: f64) -> Vec3<f64> {
    let l = (ratio * ratio - 1.0).sqrt();
    Vec3::new(l * phi.cos() * h, l * phi.sin() * h, h)
}
fn seamed(
    v: Vec3<f64>,
    turns: i32,
    wob: f64,
    wave: f64,
    tol: Tol,
) -> Result<AtRestBody<f64>, String> {
    let built = pin(v, tol);
    let wall = &built.walls[0][0];
    let mut body = built.body.clone().into_body();
    let surface = body.get_face(wall.face).unwrap().surface;
    let c = body.edge(wall.strut).unwrap().certified().unwrap();
    let up = c.carrier().eval(c.params().0).z.abs() < 0.5 * v.z;
    let path = |s: f64| {
        let s = if up { J::var(s) } else { J(1.0 - s, -1.0, 0.0) };
        (
            J::c(PHASE)
                .add(s.k(TAU * f64::from(turns)))
                .add(s.k(TAU).sin().k(wob)),
            s.add(s.k(2.0 * TAU).sin().k(wave)),
        )
    };
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::wrap(surface),
        carrier: on_wall(
            spans(TAU * f64::from(turns) + 9.0 * wob.abs() + 12.0 * wave),
            v,
            &path,
        ),
        param_start: 0.0,
        param_end: 1.0,
    };
    body.set_edge_curve(wall.strut, spec, tol)
        .map_err(|e| format!("set_edge_curve: {e}"))?;
    Ok(finish("pin", body, tol))
}
fn simpson(a: f64, b: f64, f: &dyn Fn(f64) -> f64) -> f64 {
    let n = 20000;
    let h = (b - a) / n as f64;
    (0..=n)
        .map(|i| {
            f(a + h * i as f64)
                * if i == 0 || i == n {
                    1.0
                } else if i % 2 == 1 {
                    4.0
                } else {
                    2.0
                }
        })
        .sum::<f64>()
        * h
        / 3.0
}
fn dc(t: f64) -> Vec3<f64> {
    Vec3::new(-R * t.sin(), R * t.cos(), 0.0)
}
fn motion(g: &mut Rng, tol: Tol) -> RigidMotion<f64> {
    let m = Affine3::translation(g.unit() * g.r(0.0, 5.0))
        * Affine3::rotation_about_axis(Point3::origin(), g.unit(), g.r(-PI, PI));
    geom_core::test_support::rigid(&m, tol)
}

/// Pins with a spline seam: volume, area, mesh, sides; moved; a plate's three Booleans.
#[test]
fn seams() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut g = Rng(env("RA_SEED", 1));
    let n: usize = env("RA_N", 24);
    let (mut ok, mut bad) = (0, 0);
    for case in 0..n {
        let ratio = [2.0, 5.0, 20.0, 1.0][case % 4];
        let (turns, wob, wave) = [
            (1, 0.0, 0.0),
            (0, 1.4, 0.0),
            (0, -0.7, 0.05),
            (1, 0.0, 0.15),
            (0, 2.9, 0.0),
            (-1, 0.1, 0.05),
        ][(case / 4) % 6];
        let v = lean(ratio, g.r(-PI, PI), g.r(0.6, 1.5));
        let what = format!("case {case} ratio {ratio} turns {turns} wob {wob} wave {wave}");
        let start = std::time::Instant::now();
        let body = match catch_unwind(AssertUnwindSafe(|| seamed(v, turns, wob, wave, tol))) {
            Ok(Ok(b)) => b,
            Ok(Err(e)) => {
                println!("REFUSED {what}: {}", &e[..e.len().min(700)]);
                bad += 1;
                continue;
            }
            Err(e) => {
                let e = e.downcast_ref::<String>().cloned().unwrap_or_default();
                println!("PANIC {what}: {}", &e[..e.len().min(900)]);
                bad += 1;
                continue;
            }
        };
        let base = PI * R * R;
        let around = simpson(0.0, TAU, &|t| dc(t).cross(v).norm());
        let m = if case % 2 == 0 {
            None
        } else {
            Some(motion(&mut g, tol))
        };
        let body = match &m {
            None => body,
            Some(m) => match body.moved_by(&topo::Isometry::Proper(*m), tol) {
                Ok(b) => b,
                Err(e) => {
                    println!("MOVE REFUSED {what}: {e:?}");
                    bad += 1;
                    continue;
                }
            },
        };
        if let Err(e) = topo::validate_pseudomanifold(&body, &ContactRecords::default(), tol) {
            println!("INVALID {what}: {e:?}");
            bad += 1;
            continue;
        }
        let put = |p: Point3<f64>| m.map_or(p, |m| m.transform_point(p));
        let check = |what: &str, body: &AtRestBody<f64>, vol: f64, area: Option<f64>| -> bool {
            for res in [tol.eps(), 1e-5] {
                match topo::mass_properties(body, tol, resolution(res)).map(|x| x.met()) {
                    Ok(Ok(got)) => {
                        let slack = 2e-12
                            * (1.0 + v.norm() * 4.0)
                            * if tol.eps() > 1e-7 { 1e3 } else { 1.0 };
                        let dv = (got.volume - vol).abs();
                        let da = area.map_or(0.0, |a| (got.surface_area - a).abs());
                        if dv > got.volume_pad + slack || da > got.area_pad + slack {
                            println!(
                                "WRONG MEASURE {what} at {res:e}: dv {dv:e} pad {:e}; da {da:e} pad {:e}",
                                got.volume_pad, got.area_pad
                            );
                            return false;
                        }
                    }
                    Ok(Err(e)) => {
                        println!("UNMET {what} at {res:e}: {e}");
                        return res < 1e-6;
                    }
                    Err(e) => {
                        println!("MEASURE REFUSED {what}: {e}");
                        return false;
                    }
                }
            }
            true
        };
        let mut good = check(&what, &body, base * v.z, Some(2.0 * base + around));
        // Sides.
        for _ in 0..60 {
            let (t, h) = (g.r(0.0, TAU), g.r(0.02, 0.98));
            let k = if g.next() < 0.5 { 0.98 } else { 1.02 };
            let q =
                Point3::new(CX, CY, 0.0) + Vec3::new(R * k * t.cos(), R * k * t.sin(), 0.0) + v * h;
            let want = if k < 1.0 {
                SolidContainment::In
            } else {
                SolidContainment::Out
            };
            match topo::point_in_solid(&body, put(q), band, tol) {
                Ok(got) if got == want => {}
                Ok(got) => {
                    println!("WRONG SIDE {what} t {t} h {h} k {k}: {got:?}");
                    good = false
                }
                Err(e) => {
                    println!("SIDE REFUSED {what} t {t} h {h} k {k}: {e:?}");
                    good = false
                }
            }
        }
        // Mesh.
        let delta = 5e-3;
        match mesh::tessellate(&body, delta, tol) {
            Err(e) => {
                println!("MESH REFUSED {what}: {e:?}");
                good = false
            }
            Ok(msh) => {
                if let Err(e) = mesh::validate::check_mesh(&msh) {
                    println!("MESH BAD {what}: {e:?}");
                    good = false
                }
                if let Err(e) =
                    mesh::validate::check_volume(&msh, base * v.z, 2.0 * base + around, delta)
                {
                    println!("MESH VOLUME {what}: {e:?}");
                    good = false
                }
            }
        }
        // The plate.
        if env("RA_BOOL", 1) == 1 {
            let (z0, z1) = (0.37 * v.z, 0.61 * v.z);
            let w = v.norm() + 2.0;
            let plate = finish(
                "plate",
                sweep::test_support::brick::<f64>((-w, w), (-w, w), (z0, z1), tol),
                tol,
            );
            let plate = match &m {
                None => plate,
                Some(m) => plate.moved_by(&topo::Isometry::Proper(*m), tol).unwrap(),
            };
            let (slab, th) = (4.0 * w * w * (z1 - z0), z1 - z0);
            for (op, made, vol) in [
                (
                    "union",
                    topo::union(&plate, &body, tol),
                    slab + (v.z - th) * base,
                ),
                ("meet", topo::intersect(&plate, &body, tol), th * base),
                ("cut", topo::subtract(&plate, &body, tol), slab - th * base),
                (
                    "rcut",
                    topo::subtract(&body, &plate, tol),
                    (v.z - th) * base,
                ),
            ] {
                match made {
                    Ok(topo::BooleanResult::Body(b)) => {
                        let what = format!("{what} {op}");
                        if let Err(e) = topo::validate_pseudomanifold(&b.body, &b.contacts(), tol) {
                            println!("INVALID {what}: {e:?}");
                            good = false
                        }
                        good &= check(&what, &b.body, vol, None);
                    }
                    Ok(_) => {
                        println!("EMPTY {what} {op}");
                        good = false
                    }
                    Err(e) => {
                        println!("BOOLEAN REFUSED {what} {op}: {e} ||| {}", {
                            let s = format!("{e:?}");
                            s[..s.len().min(400)].to_string()
                        });
                        good = false
                    }
                }
            }
        }
        if good {
            ok += 1
        } else {
            bad += 1
        }
        println!(
            "{} {what} moved {} in {:?}",
            if good { "ok " } else { "BAD" },
            m.is_some(),
            start.elapsed()
        );
    }
    println!("seams: eps {:e}: {ok} ok, {bad} not", tol.eps());
}

/// A closed spline imprinted on the wall bounds a hole in it and a patch.
#[test]
fn holes() {
    let tol = Tol::witness();
    let mut g = Rng(env("RA_SEED", 1));
    let n: usize = env("RA_N", 24);
    let (mut ok, mut bad) = (0, 0);
    for case in 0..n {
        let ratio = [2.0, 5.0, 20.0, 1.0][case % 4];
        let v = lean(ratio, g.r(-PI, PI), g.r(0.6, 1.5));
        let half = [0.3, 1.2, 2.9, 0.02, 3.1][(case / 4) % 5];
        let tc = PHASE + PI + if half < 1.0 { g.r(-2.0, 2.0) } else { 0.0 };
        let (hc, q) = (g.r(0.45, 0.55), g.r(0.05, 0.4));
        let what = format!("case {case} ratio {ratio} half {half} q {q:.3}");
        let r = (|| -> Result<(Body<f64>, FaceKey, FaceKey), String> {
            let built = pin(v, tol);
            let wall = &built.walls[0][0];
            let start = Point3::new(CX + R * PHASE.cos(), CY + R * PHASE.sin(), 0.0);
            let mut err = String::new();
            let surface = built.body.get_face(wall.face).unwrap().surface;
            let hes = built.body.face(wall.face).unwrap().half_edges();
            for h in hes {
                let mut body = built.body.clone().into_body();
                let vtx = body.get_half_edge(h).unwrap().start;
                let p = *body.get_point(body.get_vertex(vtx).unwrap().point).unwrap();
                if p.distance(start) > 1e-6 {
                    continue;
                }
                let chart = |c| EdgeCurveSpec {
                    description: EdgeDescriptionSpec::Chart {
                        surface,
                        image: None,
                        wrap: false,
                        declared: None,
                    },
                    carrier: c,
                    param_start: 0.0,
                    param_end: 1.0,
                };
                // a strut to the loop's lowest point
                let strut = on_wall(spans(tc - PHASE), v, &|s| {
                    (
                        J::var(s).k(tc - PHASE).add(J::c(PHASE)),
                        J::var(s).k(hc - q),
                    )
                });
                let tip = strut.eval(1.0);
                let r = (|| {
                    let made = body
                        .mev(MevSite::Fan { he1: h, he2: h }, tip, chart(strut), tol)
                        .map_err(|e| format!("mev {e}"))?;
                    let ring = on_wall(spans(9.0 * half + 5.0), v, &|s| {
                        let a = J::var(s).k(-TAU).add(J::c(-PI / 2.0));
                        (a.cos().k(half).add(J::c(tc)), a.sin().k(q).add(J::c(hc)))
                    });
                    let f = body
                        .mef(
                            MefSite::Chords {
                                he1: made.he_minus,
                                he2: made.he_minus,
                            },
                            chart(ring),
                            FaceSurface::Inherit,
                            tol,
                        )
                        .map_err(|e| format!("mef {e}"))?;
                    body.kemr(made.he_plus, made.he_minus)
                        .map_err(|e| format!("kemr {e}"))?;
                    topo::mint_pcurves(&mut body, tol).map_err(|e| format!("mint {e:?}"))?;
                    Ok::<_, String>(f.face)
                })();
                match r {
                    Err(e) => err += &format!(" [{}]", &e[..e.len().min(400)]),
                    Ok(face) => return Ok((body, face, wall.face)),
                }
            }
            Err(err)
        })();
        let (body, patch, rest) = match r {
            Ok(x) => x,
            Err(e) => {
                println!("REFUSED {what}: {e}");
                bad += 1;
                continue;
            }
        };
        let m = if case % 2 == 0 {
            None
        } else {
            Some(motion(&mut g, tol))
        };
        let body = match &m {
            None => body,
            Some(m) => topo::transform_rigid(&body, m).unwrap(),
        };
        let mut good = true;
        match topo::validate_pseudomanifold(&body, &ContactRecords::default(), tol) {
            Err(f)
                if f.iter()
                    .all(|e| matches!(e, topo::ValidationError::MergeableFacesAtRest { .. })) => {}
            Ok(()) => {}
            other => {
                println!("VALIDATE {what}: {other:?}");
                good = false
            }
        }
        let width = |t: f64| {
            let x = (t - tc) / half;
            2.0 * q * (1.0 - x * x).max(0.0).sqrt()
        };
        // substitution t = tc + half sin a removes the ends' roots
        let over = |f: &dyn Fn(f64) -> f64| {
            simpson(-PI / 2.0, PI / 2.0, &|a| {
                let t = tc + half * a.sin();
                f(t) * width(t) * half * a.cos()
            })
        };
        let area = over(&|t| dc(t).cross(v).norm());
        let around = simpson(0.0, TAU, &|t| dc(t).cross(v).norm());
        let put = |p: Point3<f64>| m.map_or(p, |m| m.inverse().unwrap().transform_point(p));
        for res in [tol.eps().max(1e-9), 1e-4] {
            match mass_properties_with_face_areas(&body, tol, resolution(res)) {
                Err(e) => {
                    println!("MEASURE REFUSED {what} {res:e}: {e:?}");
                    good = false
                }
                Ok((meas, areas)) => {
                    let slack = 1e-11 * (1.0 + v.norm()) * if tol.eps() > 1e-7 { 1e3 } else { 1.0 };
                    if let Ok(got) = meas.met() {
                        let d = (got.volume - PI * R * R * v.z).abs();
                        if d > got.volume_pad + slack {
                            println!("WRONG VOLUME {what}: {d:e} pad {:e}", got.volume_pad);
                            good = false
                        }
                    } else {
                        println!("UNMET {what} {res:e}");
                    }
                    for (f, want) in [(patch, area), (rest, around - area)] {
                        let &(_, a, pad) = areas.iter().find(|x| x.0 == f).unwrap();
                        if (a - want).abs() > pad + slack {
                            println!(
                                "WRONG AREA {what} {res:e}: {a} want {want} off {:e} pad {pad:e}",
                                (a - want).abs()
                            );
                            good = false
                        }
                    }
                }
            }
            if let Ok((_, terms)) = mass_properties_with_face_terms(&body, tol, resolution(res)) {
                // about one of the body's vertices
                let mut best = (f64::MAX, 0.0);
                for (_, vx) in body.vertices() {
                    let r = put(*body.get_point(vx.point).unwrap());
                    let dens = |t: f64| (circle(t) - r).dot(dc(t).cross(v));
                    let (p, w) = (over(&dens), simpson(0.0, TAU, &dens));
                    let mut off = 0.0_f64;
                    let mut pads = 0.0_f64;
                    for (f, want) in [(patch, p), (rest, w - p)] {
                        let &(_, a, pad) = terms.iter().find(|x| x.0 == f).unwrap();
                        off = off.max((a - want).abs());
                        pads = pads.max(pad);
                    }
                    if off < best.0 {
                        best = (off, pads)
                    }
                }
                if best.0
                    > best.1 + 1e-10 * (1.0 + v.norm()) * if tol.eps() > 1e-7 { 1e3 } else { 1.0 }
                {
                    println!("FLUX? {what} {res:e}: off {:e} pad {:e}", best.0, best.1);
                    good = false
                }
            }
        }
        // sides across the patch and round it
        let band = Band::linear(tol).unwrap();
        for _ in 0..40 {
            let (t, h) = (g.r(0.0, TAU), g.r(0.02, 0.98));
            let k = if g.next() < 0.5 { 0.98 } else { 1.02 };
            let q =
                Point3::new(CX, CY, 0.0) + Vec3::new(R * k * t.cos(), R * k * t.sin(), 0.0) + v * h;
            let q = m.map_or(q, |m| m.transform_point(q));
            let want = if k < 1.0 {
                SolidContainment::In
            } else {
                SolidContainment::Out
            };
            match topo::point_in_solid(&body, q, band, tol) {
                Ok(got) if got == want => {}
                other => {
                    println!("SIDE {what} t {t} h {h} k {k}: {other:?}");
                    good = false
                }
            }
        }
        if good {
            ok += 1
        } else {
            bad += 1
        }
        println!(
            "{} {what} moved {}",
            if good { "ok " } else { "BAD" },
            m.is_some()
        );
    }
    println!("holes: eps {:e}: {ok} ok, {bad} not", tol.eps());
}

/// One path on walls of every ratio: how often a level plate's meet refuses.
#[test]
fn cuts() {
    let tol = Tol::witness();
    let n: usize = env("RA_N", 30);
    let mut g = Rng(env("RA_SEED", 1));
    let mut tally = std::collections::BTreeMap::<String, [usize; 3]>::new();
    for case in 0..n {
        let (turns, wob, wave) = [
            (1, 0.0, 0.0),
            (0, 1.4, 0.0),
            (0, 0.3, 0.0),
            (1, 0.0, 0.15),
            (0, 2.9, 0.0),
            (-1, 0.1, 0.05),
        ][case % 6];
        let (phi, h, z) = (g.r(-PI, PI), g.r(0.6, 1.5), g.r(0.1, 0.7));
        for ratio in [1.0, 1.3, 2.0, 5.0, 20.0] {
            let v = lean(ratio, phi, h);
            let slot = tally
                .entry(format!("turns {turns} wob {wob} wave {wave} ratio {ratio}"))
                .or_default();
            let Ok(Ok(body)) = catch_unwind(AssertUnwindSafe(|| seamed(v, turns, wob, wave, tol)))
            else {
                slot[2] += 1;
                continue;
            };
            let w = v.norm() + 2.0;
            let plate = finish(
                "plate",
                sweep::test_support::brick::<f64>(
                    (-w, w),
                    (-w, w),
                    (z * v.z, (z + 0.2) * v.z),
                    tol,
                ),
                tol,
            );
            match topo::intersect(&plate, &body, tol) {
                Ok(topo::BooleanResult::Body(b)) => {
                    let Ok(got) = topo::mass_properties(&b.body, tol, resolution(1e-6))
                        .map_err(|e| format!("{e}"))
                        .and_then(|x| x.met().map_err(|e| format!("{e}")))
                        .map_err(|e| println!("UNMET {case} {ratio}: {e}"))
                    else {
                        slot[0] += 1;
                        continue;
                    };
                    let d = (got.volume - 0.2 * v.z * PI * R * R).abs();
                    if d > got.volume_pad + 1e-9 {
                        println!("WRONG {case} {ratio}: {d:e}")
                    }
                    slot[0] += 1;
                }
                Ok(_) => println!("EMPTY"),
                Err(e) => {
                    slot[1] += 1;
                    let s = format!("{e:?}");
                    println!(
                        "case {case} ratio {ratio} z {z}: {}",
                        &s[..s.len().min(300)]
                    )
                }
            }
        }
    }
    for (k, v) in tally {
        println!("{k}: [cut, refused, no body] {v:?}");
    }
}

/// Where the mesh folds: the plain pin and seams of splines, by the ratio.
#[test]
fn folds() {
    let tol = Tol::witness();
    for (name, turns, wob) in [
        ("plain", 0, f64::NAN),
        ("straight spline", 0, 0.0),
        ("wob 0.4", 0, 0.4),
        ("wob 1.4", 0, 1.4),
        ("turn", 1, 0.0),
    ] {
        for ratio in [1.0, 2.0, 5.0, 8.0, 12.0, 20.0] {
            let mut line = String::new();
            for delta in [2e-2, 5e-3, 1e-3, 2e-4] {
                let (mut ok, mut no, mut said) = (0, 0, String::new());
                for k in 0..8 {
                    let v = lean(ratio, 0.4 + 0.77 * k as f64, 1.0);
                    let body = if wob.is_nan() {
                        finish("p", pin(v, tol).body.clone().into_body(), tol)
                    } else {
                        let Ok(Ok(b)) =
                            catch_unwind(AssertUnwindSafe(|| seamed(v, turns, wob, 0.0, tol)))
                        else {
                            continue;
                        };
                        b
                    };
                    match mesh::tessellate(&body, delta, tol) {
                        Ok(_) => ok += 1,
                        Err(e) => {
                            no += 1;
                            said = format!("{e}")
                        }
                    }
                }
                line += &format!(" {delta:e}:{ok}/{}", ok + no);
                if no > 0 && ratio == 20.0 {
                    println!("   said: {said}")
                }
            }
            println!("{name} ratio {ratio}:{line}");
        }
    }
}
