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
        return if (k[i] <= x && x < k[i + 1]) || (x == last && k[i] < x && k[i + 1] == last) { 1.0 } else { 0.0 };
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
    let g: Vec<f64> = (0..m).map(|i| k[i + 1..=i + p].iter().sum::<f64>() / p as f64).collect();
    let mut a: Vec<Vec<f64>> = g
        .iter()
        .map(|&x| {
            let mut r: Vec<f64> = (0..m).map(|i| basis(&k, p, i, x)).collect();
            r.extend(fs.iter().map(|f| f(x)));
            r
        })
        .collect();
    for c in 0..m {
        let piv = (c..m).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs())).unwrap();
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
    (0..fs.len()).map(|j| (0..m).map(|i| a[i][m + j] / a[i][i]).collect()).collect()
}

/// The band's profile control points `(rho, y)` and its degree.
fn profile(join: Join) -> (usize, Vec<(f64, f64)>) {
    match join {
        Join::Smooth => (3, vec![(R1, 0.0), (R1, H / 3.0), (R2, 2.0 * H / 3.0), (R2, H)]),
        Join::Creased => (1, vec![(R1, 0.0), (R2, H)]),
    }
}

pub fn band_net(join: Join, wave: f64, spans: usize, turn: f64) -> NurbsSurface<f64> {
    use core::f64::consts::TAU;
    let (pv, prof) = profile(join);
    let c = interp(
        5,
        spans,
        &[&|u| (TAU * u).cos(), &|u| (TAU * u).sin() * turn, &|u| (TAU * u).sin().powi(2)],
    );
    let m = spans + 5;
    let mut control = Vec::new();
    for i in 0..m {
        let end = i == 0 || i == m - 1;
        let (cs, sn, w) = if end { (1.0, 0.0, 0.0) } else { (c[0][i], c[1][i], c[2][i]) };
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

pub fn row(s: &NurbsSurface<f64>, spans: usize, last: bool) -> NurbsCurve3<f64> {
    let m = spans + 5;
    let nv = s.control().len() / m;
    let j = if last { nv - 1 } else { 0 };
    NurbsCurve3::new(
        KnotVector::clamped(clamped(5, spans), 5).unwrap(),
        (0..m).map(|i| s.control()[i * nv + j]).collect(),
        vec![1.0; m],
    )
    .unwrap()
}

/// The slot: the net itself, or an `Approx` whose fit it is, described as the
/// offset by `d` of a base fitted `d` under it.
fn slot(join: Join, s: &NurbsSurface<f64>, spans: usize, which: Slot) -> Result<topo::SurfaceSlot<f64>, String> {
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
}

pub fn spec_of(said: Said, wall: geom_brep::SurfaceKey, band: geom_brep::SurfaceKey, carrier: &Curve3<f64>) -> EdgeCurveSpec<f64> {
    let pair = SurfacePair::new(wall, band);
    let witness = carrier.eval(0.5);
    let description = match said {
        Said::Tangent => EdgeDescriptionSpec::TangentIntersection { pair, witness },
        Said::Witness => EdgeDescriptionSpec::Intersection { pair, selector: CurveSelector::Witness(witness) },
        Said::Chart => EdgeDescriptionSpec::Chart { surface: band, image: None, wrap: false, declared: None },
        Said::OnPair => EdgeDescriptionSpec::on_pair(pair),
    };
    EdgeCurveSpec { description, carrier: carrier.clone(), param_start: 0.0, param_end: 1.0 }
}

pub fn short(s: impl std::fmt::Debug) -> String {
    let s = format!("{s:?}");
    if s.len() > 900 { format!("{} ...", s.chars().take(900).collect::<String>()) } else { s }
}

pub fn proxy(join: Join, wave: f64, spans: usize, which: Slot, said: Said) -> Result<Proxy, String> {
    let p = |x, y| (Point2::new(x, y), 0.0);
    let mut body = sweep::test_support::revolved_about_y(
        vec![p(0.0, -L), p(R1, -L), p(R1, 0.0), p(R2, H), p(R2, L), p(0.0, L)],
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
        let c = b.get_curve_geom(b.get_edge(e).unwrap().curve).and_then(topo::CurveGeom::certified).unwrap();
        (c.carrier().clone(), c.params())
    };
    let mut rings: Vec<EdgeKey> = around.iter().copied().filter(|e| matches!(carrier(&body, *e).0, Curve3::Circle(_))).collect();
    let y_at = |b: &Body<f64>, e: EdgeKey| { let (c, t) = carrier(b, e); c.eval(t.0).y };
    rings.sort_by(|a, b| y_at(&body, *a).total_cmp(&y_at(&body, *b)));
    let seam = *around.iter().find(|e| !rings.contains(e)).unwrap();
    let turns: Vec<f64> = rings.iter().map(|e| { let (c, t) = carrier(&body, *e); c.eval(t.0 + (t.1 - t.0) * 0.25).z.signum() }).collect();
    assert_eq!(turns[0], turns[1], "both rings turn one way");
    let net = band_net(join, wave, spans, turns[0]);
    // The new normal against the old outward side.
    let j = net.ders(0.125, 0.5);
    let at = net.eval(0.125, 0.5);
    let outward = j.du.cross(j.dv).x * at.x + j.du.cross(j.dv).z * at.z > 0.0;
    let sense = FaceSense::of_same_sense(outward);
    let _ = old_sense;
    let mut worst: f64 = 0.0;
    for i in 0..997 {
        let u = f64::from(i) / 997.0;
        for (v, r) in [(0.0, R1), (1.0, R2)] {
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
    let sb = body
        .set_face_surface_unvouched_for_tests(band, FaceSurface::Slot { slot, sense })
        .map_err(|e| format!("slot: {}", short(e)))?;
    let mut walls = Vec::new();
    for (i, &ring) in rings.iter().enumerate() {
        let wall = *faces_of(&body, ring).iter().find(|f| **f != band).unwrap();
        walls.push(wall);
        let sw = body.get_face(wall).unwrap().surface;
        let c = Curve3::Nurbs(Arc::new(row(&fit, spans, i == 1)));
        let t = Instant::now();
        body.set_edge_curve(ring, spec_of(said, sw, sb, &c), tol())
            .map_err(|e| format!("ring {i} as {said:?} refused after {:?}: {}", t.elapsed(), short(e)))?;
        println!("  ring {i} certified as {said:?} in {:?}", t.elapsed());
    }
    // The seam: the column u = 0, a wrap edge.
    let (old, (t0, t1)) = carrier(&body, seam);
    let up = old.eval(t1).y > old.eval(t0).y;
    let (pv, prof) = profile(join);
    let mut cp: Vec<Point3<f64>> = prof.iter().map(|&(r, y)| Point3::new(r, y, 0.0)).collect();
    if !up { cp.reverse(); }
    let n = cp.len();
    let c = NurbsCurve3::new(KnotVector::clamped(clamped(pv, 1), pv).unwrap(), cp, vec![1.0; n]).unwrap();
    let (v0, v1) = if up { (0.0, 1.0) } else { (1.0, 0.0) };
    body.set_edge_curve(
        seam,
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::wrap_iso(sb, 0.0, v0, v1, 0.0, 1.0),
            carrier: Curve3::Nurbs(Arc::new(c)),
            param_start: 0.0,
            param_end: 1.0,
        },
        tol(),
    )
    .map_err(|e| format!("seam refused: {}", short(e)))?;
    let t = Instant::now();
    topo::mint_pcurves(&mut body, tol()).map_err(|e| format!("pcurve mint refused after {:?}: {}", t.elapsed(), short(e)))?;
    println!("  pcurves minted in {:?}", t.elapsed());
    Ok(Proxy { body, band, rings: [rings[0], rings[1]], seam, walls: [walls[0], walls[1]] })
}

/// An `Approx` whose fit is `net`: described as a hair's offset of itself.
fn approx_slot(net: &NurbsSurface<f64>) -> Result<topo::SurfaceSlot<f64>, String> {
    let band = geom_core::Band::linear(tol()).unwrap();
    let eps = tol().eps();
    let base = Arc::new(net.clone());
    let window = geom::ApproxWindow::of(&*base);
    let spec = geom::SurfaceSpec {
        description: geom::SurfaceDescription::Offset { base, d: 0.25 * eps },
        fit: net.clone(),
        window,
    };
    let at = geom::OffsetClassification { tolerance: eps, band };
    let t = Instant::now();
    let r = topo::SurfaceSlot::forged_for_tests(spec.clone(), |d, f, w| {
        geom_brep::certify_offset_over_at(d, f, w, eps, band).map(|c| (c, at))
    });
    println!("  the offset certifier on the fit: {} in {:?}", r.as_ref().map_or_else(short, |_| "certifies".into()), t.elapsed());
    Ok(match r {
        Ok(s) => s,
        Err(_) => return Err("the offset certificate refuses this description".into()),
    })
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
        Err(e) => Err(format!("finish refused after {dt:?}: {}", short(e.into_findings()))),
    }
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
    for said in [Said::Tangent, Said::Witness, Said::Chart, Said::OnPair] {
        run(Join::Smooth, 0.002, 32, Slot::Nurbs, said);
    }
}
#[test]
fn proxy_creased_nurbs() {
    for said in [Said::Witness, Said::Tangent, Said::Chart, Said::OnPair] {
        run(Join::Creased, 0.002, 32, Slot::Nurbs, said);
    }
}
#[test]
fn proxy_smooth_approx() {
    for said in [Said::Tangent, Said::Chart] {
        run(Join::Smooth, 0.002, 32, Slot::Approx, said);
    }
}
#[test]
fn proxy_creased_approx() {
    for said in [Said::Witness, Said::Chart] {
        run(Join::Creased, 0.002, 32, Slot::Approx, said);
    }
}
#[test]
fn proxy_flat_rims() {
    run(Join::Smooth, 0.0, 32, Slot::Nurbs, Said::Tangent);
    run(Join::Creased, 0.0, 32, Slot::Nurbs, Said::Witness);
}
