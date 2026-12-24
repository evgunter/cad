//! Hand-built proxy: a closed spline band between two coaxial cylinders of
//! radii R1 and R2, whose two long edges are space curves on the cylinders.
//!
//! `P(t, v) = (rho(v) cos t, y(v) + a sin^2 t, rho(v) sin t)`: the wave moves
//! each point along the axis, so a row with constant `rho` lies on its cylinder
//! and a row whose `rho'` is zero is tangent to it all along. The chart is a
//! quintic spline in `t` interpolating at `N` spans, so each row is off its
//! cylinder by the interpolation error (printed), as a fitted band's is.
use crate::witness::{carrier_name, dump, faces_of, kind, tol};
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, SurfacePair};
use geom_core::spline::KnotVector;
use geom_core::{Point2, Point3};
use std::sync::Arc;
use std::time::Instant;
use topo::construction::{Construct, FaceSurface};
use topo::{AtRestBody, Body, EdgeKey, FaceKey};

pub const R1: f64 = 0.010;
pub const R2: f64 = 0.007;
pub const H: f64 = 0.004;
pub const L: f64 = 0.030;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Join {
    /// Tangent to both cylinders all along.
    Smooth,
    /// A ruled band, creased against both.
    Creased,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slot {
    Nurbs,
    Approx,
}

fn basis(k: &[f64], p: usize, i: usize, x: f64) -> f64 {
    if p == 0 {
        let last = k[k.len() - 1];
        return if (k[i] <= x && x < k[i + 1]) || (x == last && k[i] < x && k[i + 1] == last) {
            1.0
        } else {
            0.0
        };
    }
    let mut s = 0.0;
    if k[i + p] > k[i] {
        s += (x - k[i]) / (k[i + p] - k[i]) * basis(k, p - 1, i, x);
    }
    if k[i + p + 1] > k[i + 1] {
        s += (k[i + p + 1] - x) / (k[i + p + 1] - k[i + 1]) * basis(k, p - 1, i + 1, x);
    }
    s
}

pub fn clamped(p: usize, n: usize) -> Vec<f64> {
    let mut k = vec![0.0; p];
    k.extend((0..=n).map(|i| i as f64 / n as f64));
    k.extend(vec![1.0; p]);
    k
}

/// Coefficients of the degree-`p` interpolants of `fs` on `n` spans, at Greville points.
pub fn interp(p: usize, n: usize, fs: &[&dyn Fn(f64) -> f64]) -> Vec<Vec<f64>> {
    let k = clamped(p, n);
    let m = n + p;
    let g: Vec<f64> = (0..m)
        .map(|i| k[i + 1..=i + p].iter().sum::<f64>() / p as f64)
        .collect();
    let mut a: Vec<Vec<f64>> = g
        .iter()
        .map(|&x| {
            let mut r: Vec<f64> = (0..m).map(|i| basis(&k, p, i, x)).collect();
            r.extend(fs.iter().map(|f| f(x)));
            r
        })
        .collect();
    for c in 0..m {
        let piv = (c..m)
            .max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))
            .unwrap();
        a.swap(c, piv);
        for r in 0..m {
            if r != c {
                let f = a[r][c] / a[c][c];
                if f != 0.0 {
                    for j in c..m + fs.len() {
                        let q = a[c][j];
                        a[r][j] -= f * q;
                    }
                }
            }
        }
    }
    (0..fs.len())
        .map(|j| (0..m).map(|i| a[i][m + j] / a[i][i]).collect())
        .collect()
}

/// `FLIP=1` runs the band's chart from its top rim down, the way the revolve's seam runs.
fn flipped() -> bool {
    env("FLIP", 0) == 1
}

/// The band's profile control points `(rho, y)` and its degree.
fn profile(join: Join) -> (usize, Vec<(f64, f64)>) {
    let (p, mut points) = upward(join);
    if flipped() {
        points.reverse();
    }
    (p, points)
}

fn upward(join: Join) -> (usize, Vec<(f64, f64)>) {
    match join {
        Join::Smooth => (
            3,
            vec![(R1, 0.0), (R1, H / 3.0), (R2, 2.0 * H / 3.0), (R2, H)],
        ),
        Join::Creased => (1, vec![(R1, 0.0), (R2, H)]),
    }
}

pub fn band_net(join: Join, wave: f64, spans: usize, turn: f64) -> NurbsSurface<f64> {
    use core::f64::consts::TAU;
    let (pv, prof) = profile(join);
    let c = interp(
        5,
        spans,
        &[&|u| (TAU * u).cos(), &|u| (TAU * u).sin() * turn, &|u| {
            (TAU * u).sin().powi(2)
        }],
    );
    let m = spans + 5;
    let mut c = c;
    // The seam is tangent-continuous to the bit: the chart is even about it.
    let s1 = 0.5 * (c[1][1] - c[1][m - 2]);
    c[1][1] = s1;
    c[1][m - 2] = -s1;
    for (k, held) in [(0, 1.0), (2, 0.0)] {
        c[k][1] = held;
        c[k][m - 2] = held;
    }
    let mut control = Vec::new();
    for i in 0..m {
        let end = i == 0 || i == m - 1;
        let (cs, sn, w) = if end {
            (1.0, 0.0, 0.0)
        } else {
            (c[0][i], c[1][i], c[2][i])
        };
        for &(rho, y) in &prof {
            control.push(Point3::new(rho * cs, y + wave * w, rho * sn));
        }
    }
    let n = control.len();
    NurbsSurface::new(
        KnotVector::clamped(clamped(5, spans), 5).unwrap(),
        KnotVector::clamped(clamped(pv, 1), pv).unwrap(),
        control,
        vec![1.0; n],
    )
    .unwrap()
}

/// The exact rational band of revolution: four quarter arcs, each knot of full multiplicity.
pub fn rational_net(join: Join, turn: f64) -> NurbsSurface<f64> {
    let (pv, prof) = profile(join);
    let w = core::f64::consts::FRAC_1_SQRT_2;
    let ring = [
        (1., 0.),
        (1., 1.),
        (0., 1.),
        (-1., 1.),
        (-1., 0.),
        (-1., -1.),
        (0., -1.),
        (1., -1.),
        (1., 0.),
    ];
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for (i, (x, z)) in ring.into_iter().enumerate() {
        for &(rho, y) in &prof {
            control.push(Point3::new(rho * x, y, rho * z * turn));
            weights.push(if i % 2 == 1 { w } else { 1.0 });
        }
    }
    let ku = vec![0., 0., 0., 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1., 1., 1.];
    NurbsSurface::new(
        KnotVector::clamped(ku, 2).unwrap(),
        KnotVector::clamped(clamped(pv, 1), pv).unwrap(),
        control,
        weights,
    )
    .unwrap()
}

/// The surface `at(u, v)` interpolated at Greville points, quintic both ways,
/// closed in `u` with a tangent-continuous seam.
pub fn tensor(at: &dyn Fn(f64, f64) -> Point3<f64>, nu: usize, nv: usize) -> NurbsSurface<f64> {
    let p = 5;
    let (ku, kv) = (clamped(p, nu), clamped(p, nv));
    let (mu, mv) = (nu + p, nv + p);
    let gv: Vec<f64> = (0..mv)
        .map(|i| kv[i + 1..=i + p].iter().sum::<f64>() / p as f64)
        .collect();
    // Along u at each v station, then along v at each u coefficient.
    let along: Vec<Vec<Vec<f64>>> = gv
        .iter()
        .map(|&v| interp(p, nu, &[&|u| at(u, v).x, &|u| at(u, v).y, &|u| at(u, v).z]))
        .collect();
    let unit: Vec<Vec<f64>> = {
        // The inverse of the v collocation, column by column.
        let hats: Vec<Box<dyn Fn(f64) -> f64>> = gv
            .iter()
            .map(|&g| {
                Box::new(move |v: f64| f64::from(u8::from(v == g))) as Box<dyn Fn(f64) -> f64>
            })
            .collect();
        let refs: Vec<&dyn Fn(f64) -> f64> = hats.iter().map(|b| &**b).collect();
        interp(p, nv, &refs)
    };
    let mut control = Vec::new();
    for i in 0..mu {
        for j in 0..mv {
            let q = |k: usize| (0..mv).map(|s| unit[s][j] * along[s][k][i]).sum::<f64>();
            control.push(Point3::new(q(0), q(1), q(2)));
        }
    }
    for j in 0..mv {
        let (a, b) = (control[j], control[mv + j]);
        let (c, d) = (control[(mu - 2) * mv + j], control[(mu - 1) * mv + j]);
        let end = a + (d - a) * 0.5;
        let step = ((b - a) + (d - c)) * 0.5;
        control[j] = end;
        control[(mu - 1) * mv + j] = end;
        control[mv + j] = end + step;
        control[(mu - 2) * mv + j] = end - step;
    }
    let n = control.len();
    NurbsSurface::new(
        KnotVector::clamped(ku, p).unwrap(),
        KnotVector::clamped(kv, p).unwrap(),
        control,
        vec![1.0; n],
    )
    .unwrap()
}

pub fn row(s: &NurbsSurface<f64>, last: bool) -> NurbsCurve3<f64> {
    let m = s.knots_u_f64_interim().control_count();
    let nv = s.control().len() / m;
    let j = if last { nv - 1 } else { 0 };
    NurbsCurve3::new(
        s.knots_u_f64_interim().clone(),
        (0..m).map(|i| s.control()[i * nv + j]).collect(),
        (0..m).map(|i| s.weights()[i * nv + j]).collect(),
    )
    .unwrap()
}

/// The slot: the net itself, or an `Approx` whose fit it is, described as the
/// offset by `d` of a base fitted `d` under it.
fn slot(
    join: Join,
    s: &NurbsSurface<f64>,
    spans: usize,
    which: Slot,
) -> Result<topo::SurfaceSlot<f64>, String> {
    if which == Slot::Nurbs {
        return Ok(topo::SurfaceSlot::plain(Surface::Nurbs(Arc::new(s.clone()))).unwrap());
    }
    let _ = (join, spans);
    // The fit door's own fit of the band's offset by a small distance: the band is the
    // base, and the fit is refitted by the kernel.
    Err("built separately".into())
}

pub struct Proxy {
    pub body: Body<f64>,
    pub band: FaceKey,
    pub rings: [EdgeKey; 2],
    pub seam: EdgeKey,
    pub walls: [FaceKey; 2],
}

/// How a ring edge is described.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Said {
    Tangent,
    Witness,
    Chart,
    OnPair,
    /// The band's own boundary row, its image stated.
    Iso,
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

pub fn spec_of(
    said: Said,
    wall: geom_brep::SurfaceKey,
    band: geom_brep::SurfaceKey,
    carrier: &Curve3<f64>,
) -> EdgeCurveSpec<f64> {
    let pair = SurfacePair::new(wall, band);
    let witness = carrier.eval(0.5);
    let description = match said {
        Said::Tangent => EdgeDescriptionSpec::TangentIntersection { pair, witness },
        Said::Witness => EdgeDescriptionSpec::Intersection {
            pair,
            selector: CurveSelector::Witness(witness),
        },
        Said::Chart => EdgeDescriptionSpec::Chart {
            surface: band,
            image: None,
            wrap: false,
            declared: None,
        },
        Said::Iso => {
            let v = if near(carrier.eval(0.0).y, 0.0) == flipped() {
                1.0
            } else {
                0.0
            };
            EdgeDescriptionSpec::chart_image(
                band,
                geom_brep::Pcurve::iso_row(v, (0.0, 1.0), (0.0, 1.0)),
            )
        }
        Said::OnPair => EdgeDescriptionSpec::on_pair(pair),
    };
    EdgeCurveSpec {
        description,
        carrier: carrier.clone(),
        param_start: 0.0,
        param_end: 1.0,
    }
}

pub fn short(s: impl std::fmt::Debug) -> String {
    let s = format!("{s:?}");
    if s.len() > 900 {
        format!("{} ...", s.chars().take(900).collect::<String>())
    } else {
        s
    }
}

pub fn proxy(
    join: Join,
    wave: f64,
    spans: usize,
    which: Slot,
    said: Said,
) -> Result<Proxy, String> {
    let p = |x, y| (Point2::new(x, y), 0.0);
    let mut body = sweep::test_support::revolved_about_y(
        vec![
            p(0.0, -L),
            p(R1, -L),
            p(R1, 0.0),
            p(R2, H),
            p(R2, L),
            p(0.0, L),
        ],
        sweep::Revolution::Full,
        tol(),
    );
    let band = body
        .faces()
        .map(|(k, _)| k)
        .find(|k| kind(body.face_surface(*k).unwrap()) == "Cone")
        .expect("the cone band");
    let old_sense = body.get_face(band).unwrap().sense;
    let around: Vec<EdgeKey> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|e| faces_of(&body, *e).contains(&band))
        .collect();
    let carrier = |b: &Body<f64>, e: EdgeKey| {
        let c = b
            .get_curve_geom(b.get_edge(e).unwrap().curve)
            .and_then(topo::CurveGeom::certified)
            .unwrap();
        (c.carrier().clone(), c.params())
    };
    let mut rings: Vec<EdgeKey> = around
        .iter()
        .copied()
        .filter(|e| matches!(carrier(&body, *e).0, Curve3::Circle(_)))
        .collect();
    let y_at = |b: &Body<f64>, e: EdgeKey| {
        let (c, t) = carrier(b, e);
        c.eval(t.0).y
    };
    rings.sort_by(|a, b| y_at(&body, *a).total_cmp(&y_at(&body, *b)));
    let seam = *around.iter().find(|e| !rings.contains(e)).unwrap();
    let turns: Vec<f64> = rings
        .iter()
        .map(|e| {
            let (c, t) = carrier(&body, *e);
            c.eval(t.0 + (t.1 - t.0) * 0.25).z.signum()
        })
        .collect();
    assert_eq!(turns[0], turns[1], "both rings turn one way");
    let net = if spans == 0 {
        rational_net(join, turns[0])
    } else {
        band_net(join, wave, spans, turns[0])
    };
    // The new normal against the old outward side.
    let j = net.ders(0.125, 0.5);
    let at = net.eval(0.125, 0.5);
    let outward = j.du.cross(j.dv).x * at.x + j.du.cross(j.dv).z * at.z > 0.0;
    let sense = FaceSense::of_same_sense(outward);
    let _ = old_sense;
    let mut worst: f64 = 0.0;
    for i in 0..997 {
        let u = f64::from(i) / 997.0;
        for (v, r) in if flipped() {
            [(0.0, R2), (1.0, R1)]
        } else {
            [(0.0, R1), (1.0, R2)]
        } {
            let q = net.eval(u, v);
            worst = worst.max((q.x.hypot(q.z) - r).abs());
        }
    }
    println!("  rows off their cylinders by at most {worst:e}");
    let slot = match which {
        Slot::Nurbs => slot(join, &net, spans, which)?,
        Slot::Approx => approx_slot(&net)?,
    };
    let fit = match slot.described().unwrap() {
        Surface::Approx(a) => a.fit().clone(),
        Surface::Nurbs(n) => (**n).clone(),
        _ => unreachable!(),
    };
    let slot = if env("PLAIN", 0) == 1 {
        topo::SurfaceSlot::plain(Surface::Nurbs(Arc::new(fit.clone()))).unwrap()
    } else {
        slot
    };
    let sb = body
        .set_face_surface_unvouched_for_tests(band, FaceSurface::Slot { slot, sense })
        .map_err(|e| format!("slot: {}", short(e)))?;
    let mut walls = Vec::new();
    for (i, &ring) in rings.iter().enumerate() {
        let wall = *faces_of(&body, ring).iter().find(|f| **f != band).unwrap();
        walls.push(wall);
        let sw = body.get_face(wall).unwrap().surface;
        let c = Curve3::Nurbs(Arc::new(row(&fit, (i == 1) != flipped())));
        let t = Instant::now();
        body.set_edge_curve(ring, spec_of(said, sw, sb, &c), tol())
            .map_err(|e| {
                format!(
                    "ring {i} as {said:?} refused after {:?}: {}",
                    t.elapsed(),
                    short(e)
                )
            })?;
        println!("  ring {i} certified as {said:?} in {:?}", t.elapsed());
    }
    // The seam: the column u = 0, a wrap edge.
    let (old, (t0, t1)) = carrier(&body, seam);
    let up = (old.eval(t1).y > old.eval(t0).y) != flipped();
    let nv = fit.knots_v_f64_interim().control_count();
    println!("  the seam runs {}", if up { "up" } else { "down" });
    let col = Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            fit.knots_v_f64_interim().clone(),
            fit.control()[..nv].to_vec(),
            fit.weights()[..nv].to_vec(),
        )
        .unwrap(),
    ));
    let c = if up {
        col
    } else {
        let mut cp: Vec<Point3<f64>> = fit.control()[..nv].to_vec();
        cp.reverse();
        let kv: Vec<f64> = fit
            .knots_v_f64_interim()
            .knots()
            .iter()
            .rev()
            .map(|k| 1.0 - k)
            .collect();
        Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(
                KnotVector::clamped(kv, fit.knots_v_f64_interim().degree()).unwrap(),
                cp,
                vec![1.0; nv],
            )
            .unwrap(),
        ))
    };
    let (v0, v1, s0, s1) = if up {
        (0.0, 1.0, 0.0, 1.0)
    } else {
        (1.0, 0.0, 0.0, 1.0)
    };
    body.set_edge_curve(
        seam,
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::wrap_iso(sb, 0.0, v0, v1, s0, s1),
            carrier: c,
            param_start: s0,
            param_end: s1,
        },
        tol(),
    )
    .map_err(|e| format!("seam refused: {}", short(e)))?;
    let t = Instant::now();
    topo::mint_pcurves(&mut body, tol())
        .map_err(|e| format!("pcurve mint refused after {:?}: {}", t.elapsed(), short(e)))?;
    println!("  pcurves minted in {:?}", t.elapsed());
    Ok(Proxy {
        body,
        band,
        rings: [rings[0], rings[1]],
        seam,
        walls: [walls[0], walls[1]],
    })
}

/// The kernel's own fit of the offset by `D` of a base standing `D` under `net`.
pub const D: f64 = 0.0001;
fn approx_slot(net: &NurbsSurface<f64>) -> Result<topo::SurfaceSlot<f64>, String> {
    let band = geom_core::Band::linear(tol()).unwrap();
    let eps = tol().eps();
    let n = net.clone();
    let base = Arc::new(tensor(
        &move |u, v| {
            let j = n.ders(u, v);
            n.eval(u, v) - j.du.cross(j.dv).normalize() * D
        },
        env("SPANS", 32),
        env("VSPANS", 6),
    ));
    let t = Instant::now();
    let fit = geom_brep::approx_offset_surface_at(base, D, eps / env("FITDIV", 4) as f64, band);
    println!(
        "  the offset fit: {} in {:?}",
        fit.as_ref().map_or_else(short, |f| format!(
            "{} control points",
            f.fit().control().len()
        )),
        t.elapsed()
    );
    let fit = fit.map_err(|_| "the offset fit refuses".to_string())?;
    let at = geom::OffsetClassification {
        tolerance: eps,
        band,
    };
    topo::SurfaceSlot::forged_for_tests(fit.spec(), |d, f, w| {
        geom_brep::certify_offset_over_at(d, f, w, eps, band).map(|c| (c, at))
    })
    .map_err(short)
}

pub fn finish(p: &Proxy) -> Result<AtRestBody<f64>, String> {
    let t = Instant::now();
    let r = <f64 as topo::AtRestPolicy>::finish(topo::Built::of(p.body.clone()), tol());
    let dt = t.elapsed();
    match r {
        Ok(b) => {
            println!("  FINISHES in {dt:?}");
            Ok(b)
        }
        Err(e) => Err(format!(
            "finish refused after {dt:?}: {}",
            short(e.into_findings())
        )),
    }
}

/// Spans of the chart around the loop, and of the `Approx` base each way, from
/// the environment, so a run can be coarsened with its tolerance.
pub fn env(name: &str, or: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(or)
}

fn run(join: Join, wave: f64, spans: usize, which: Slot, said: Said) {
    println!("== {join:?} wave {wave} spans {spans} {which:?} said {said:?}");
    match proxy(join, wave, spans, which, said) {
        Err(e) => println!("  BUILD: {e}"),
        Ok(p) => {
            dump("proxy", &p.body);
            if let Err(e) = finish(&p) {
                println!("  {e}");
            }
        }
    }
    let _ = carrier_name::<f64>;
}

#[test]
fn proxy_smooth_nurbs() {
    for said in [Said::Iso] {
        run(Join::Smooth, 0.002, env("SPANS", 32), Slot::Nurbs, said);
    }
}
#[test]
fn proxy_creased_nurbs() {
    for said in [Said::Witness, Said::Iso] {
        run(Join::Creased, 0.002, env("SPANS", 32), Slot::Nurbs, said);
    }
}
#[test]
fn proxy_smooth_approx() {
    for said in [Said::Iso] {
        run(Join::Smooth, 0.002, env("SPANS", 32), Slot::Approx, said);
    }
}
#[test]
fn proxy_creased_approx() {
    for said in [Said::Witness] {
        run(Join::Creased, 0.002, env("SPANS", 32), Slot::Approx, said);
    }
}
#[test]
fn proxy_flat_rims() {
    run(
        Join::Smooth,
        0.0,
        env("SPANS", 32),
        Slot::Nurbs,
        Said::Tangent,
    );
    run(
        Join::Creased,
        0.0,
        env("SPANS", 32),
        Slot::Nurbs,
        Said::Witness,
    );
}
