//! Probe: a torus patch between two Villarceau arcs on splines, through the
//! crest, as a body, asked through `cell_region`.
use super::*;
use crate::construction::FaceSurface;
use crate::euler::{MefSite, MevSite};
use geom::{Curve3, Frame};
use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::{Tol, Vec3};
use core::f64::consts::{FRAC_PI_2, TAU};

const BIG: f64 = 2.0;
const SMALL: f64 = 0.5;

fn torus(dr: f64) -> Surface<f64> {
    Surface::Torus {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(BIG, SMALL + dr, Tol::witness()),
    }
}
fn chart(p: Point3<f64>) -> (f64, f64) {
    (p.y.atan2(p.x), p.z.atan2(p.x.hypot(p.y) - BIG))
}
/// The Villarceau circle turned `phi`, run either way.
fn circle(phi: f64, back: bool) -> Curve3<f64> {
    let t = |x: f64, y: f64, z: f64| {
        let (s, c) = phi.sin_cos();
        Vec3::new(c * x - s * y, s * x + c * y, z)
    };
    let sin = SMALL / BIG;
    let cos = (1.0 - sin * sin).sqrt();
    let axis = t(-sin, 0.0, cos);
    Curve3::circle(
        Point3::origin() + t(0.0, SMALL, 0.0),
        if back { -axis } else { axis },
        geom_core::Size::fixture(BIG),
        t(cos, 0.0, sin),
    )
}
fn wrap(d: f64) -> f64 { d - TAU * (d / TAU).round() }
fn at_v(c: &Curve3<f64>, v: f64) -> f64 {
    let gap = |t: f64| wrap(chart(c.eval(t)).1 - v);
    let at = |i: i32| f64::from(i) * TAU / 64.0 + 0.0137;
    let (mut lo, mut hi) = (0..64).map(|i| (at(i), at(i + 1)))
        .find(|&(a, b)| gap(a) * gap(b) <= 0.0 && gap(a).abs() < 1.0).unwrap();
    let rises = gap(hi) > gap(lo);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if (gap(mid) < 0.0) == rises { lo = mid } else { hi = mid }
    }
    lo
}
/// The circle's arc on a cubic through `n + 1` of its points.
fn spline(c: &Curve3<f64>, (a, b): (f64, f64)) -> Curve3<f64> {
    let n = 240;
    let pts: Vec<_> = (0..=n).map(|i| c.eval(a + (b - a) * f64::from(i) / f64::from(n))).collect();
    let s = geom::NurbsCurve3::interpolate(&pts, 3).unwrap();
    let worst = (0..4000).map(|i| {
        let (t0, t1) = s.domain();
        let p = s.eval(t0 + (t1 - t0) * (f64::from(i) + 0.5) / 4000.0);
        let (rho, z) = (p.x.hypot(p.y), p.z);
        ((rho - BIG).hypot(z) - SMALL).abs()
    }).fold(0.0, f64::max);
    println!("SPLINE fit off the torus by {worst:e}");
    Curve3::Nurbs(std::sync::Arc::new(s))
}
fn dom(c: &Curve3<f64>) -> (f64, f64) { let Curve3::Nurbs(n) = c else { unreachable!() }; n.domain() }
fn begin(c: &Curve3<f64>) -> Point3<f64> { c.eval(dom(c).0) }
fn finish(c: &Curve3<f64>) -> Point3<f64> { c.eval(dom(c).1) }

fn run(sections: bool, half: f64) {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let width = 0.7;
    let (z, x) = (Vec3::<f64>::unit_z(), Vec3::<f64>::unit_x());
    let (v0, v1) = (FRAC_PI_2 - half, FRAC_PI_2 + half);
    // The first arc up in v, the second down.
    let up = |phi: f64| {
        let c = circle(phi, false);
        let (a, b) = (at_v(&c, v0), at_v(&c, v1));
        let d = wrap(b - a);
        if d > 0.0 { (spline(&c, (a, a + d)), c) } else {
            let c = circle(phi, true);
            let (a, b) = (at_v(&c, v0), at_v(&c, v1));
            (spline(&c, (a, a + wrap(b - a))), c)
        }
    };
    let down = |phi: f64| {
        let c = circle(phi, true);
        let (a, b) = (at_v(&c, v1), at_v(&c, v0));
        let d = wrap(b - a);
        if d > 0.0 { (spline(&c, (a, a + d)), c) } else {
            let c = circle(phi, false);
            let (a, b) = (at_v(&c, v1), at_v(&c, v0));
            (spline(&c, (a, a + wrap(b - a))), c)
        }
    };
    let (sa, ca) = up(0.0);
    let (sb, cb) = down(width);
    let parallel = |v: f64, a: f64, b: f64| {
        EdgeCurveSpec::arc_of_circle(
            Curve3::circle(
                Point3::new(0.0, 0.0, SMALL * v.sin()),
                if b > a { z } else { -z },
                geom_core::Size::fixture(BIG + SMALL * v.cos()),
                Vec3::new(a.cos(), a.sin(), 0.0),
            ),
            0.0,
            (b - a).abs(),
        )
        .unwrap()
    };
    let mut body = crate::test_support_fixtures::fresh_keyed_body::<f64>();
    let seed = body.mvfs(begin(&sa), geom_brep::FaceSense::ALONG).unwrap();
    let tk = body.add_surface(torus(0.0));
    let spec = |body: &mut Body<f64>, carrier: &Curve3<f64>, c: &Curve3<f64>| {
        let description = if sections {
            let Curve3::Circle(k) = c else { unreachable!() };
            let plane = body.add_surface(Surface::Plane { frame: k.frame() });
            EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(tk, plane),
                selector: CurveSelector::Witness(carrier.eval(0.5 * (dom(carrier).0 + dom(carrier).1))),
            }
        } else {
            let twin = body.add_surface(Surface::Torus { frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_y()), ring: geom::RingTorus::fixture(BIG, SMALL, Tol::witness()) });
            EdgeDescriptionSpec::on_pair(SurfacePair::new(tk, twin))
        };
        EdgeCurveSpec { description, carrier: carrier.clone(), param_start: dom(carrier).0, param_end: dom(carrier).1 }
    };
    let ea = spec(&mut body, &sa, &ca);
    let e1 = match body.mev(MevSite::Lone { r#loop: seed.r#loop }, finish(&sa), ea, tol) {
        Ok(e) => e,
        Err(e) => { println!("SPLINE sections {sections} half {half}: the edge does not certify: {e:?}"); return; }
    };
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let (a1, b1) = (chart(finish(&sa)).0, chart(finish(&sa)).0 + width);
    let e2 = body.mev(fan(e1.he_minus), begin(&sb), parallel(v1, a1, b1), tol).unwrap();
    let eb = spec(&mut body, &sb, &cb);
    let e3 = body.mev(fan(e2.he_minus), finish(&sb), eb, tol).unwrap();
    let a0 = chart(begin(&sa)).0;
    let made = body.mef(
        MefSite::Chords { he1: e3.he_minus, he2: e1.he_plus },
        parallel(v0, a0 + width, a0),
        FaceSurface::Shared { key: tk, sense: geom_brep::FaceSense::ALONG },
        tol,
    ).unwrap();
    let _ = x;
    let mut total = [[0usize; 3]; 2];
    let mut banded_total = [[0usize; 3]; 2];
    let mut worst = 0.0_f64;
    for (which, face, inward) in [("made", made.face, 1.0), ("seed", seed.face, -1.0)] {
        for dr in [0.0, 0.9, -0.9] {
            let mut b = body.clone();
            b.set_face_surface_unvouched_for_tests(
                face,
                FaceSurface::New { surface: torus(dr * eps), sense: geom_brep::FaceSense::ALONG },
            ).unwrap();
            let stops = lift_boundary(&b, face, band);
            let certified = stops.iter().filter(|s| matches!(s,
                BoundaryStop::Vertex(_, StopError::Certified(_)) | BoundaryStop::Arc(_, StopError::Certified(_)))).count();
            let placed = placement_band(&torus(dr * eps), &stops, band);
            let banded: Vec<_> = stops.iter().map(|s| match s {
                BoundaryStop::Vertex(p, _) => BoundaryStop::Vertex(*p, StopError::Band),
                BoundaryStop::Arc(a, _) => BoundaryStop::Arc(a.clone(), StopError::Band),
                BoundaryStop::Unreadable => BoundaryStop::Unreadable,
            }).collect();
            let stored = torus(dr * eps);
            let lifted = geom_core::scalar_map::Reads::read_brackets(&stored);
            let mut t = [0usize; 3];
            let mut tb = [0usize; 3];
            for dv in [3e-4, 1e-3, 1e-2, 0.08, -3e-4, -1e-3, -1e-2, -0.08] {
                let v = FRAC_PI_2 + dv;
                if dv.abs() > 0.8 * half { continue; }
                for (n, c) in [(0, &ca), (1, &cb)] {
                    let ts = at_v(c, v);
                    let u0 = chart(c.eval(ts)).0;
                    for k in [1.5, 4.0, 10.0, 20.0, 50.0, 100.0, 300.0, 1000.0, 1e4, 1e5] {
                        for side in [1.0, -1.0] {
                            let uu = u0 + side * k * eps / (BIG + SMALL * v.cos());
                            let q = torus(dr * eps).eval_at(uu, v);
                            let off = |s: f64| {
                                let (a, b) = chart(c.eval(ts + s));
                                (torus(dr * eps).eval_at(a, b) - q).norm()
                            };
                            let (mut lo, mut hi) = (-1e-3, 1e-3);
                            for _ in 0..80 {
                                let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                                if off(a) < off(b) { hi = b } else { lo = a }
                            }
                            let far = off(lo);
                            if far <= 1.02 * eps { continue; }
                            let h = 1e-4 * eps;
                            let got = cell_region(&b, face, (uu - h, uu + h), (v - h, v + h), band);
                            let inside = ((side > 0.0) == (n == 0)) == (inward > 0.0);
                            let want = if inside { CellRegion::Inside } else { CellRegion::Outside };
                            let i = if got == CellRegion::Undecided { 2 } else { usize::from(got != want) };
                            if i == 1 { worst = worst.max(far); }
                            t[i] += 1;
                            let got = cell_region_lifted(&b, face, (&stored, &lifted, &banded), (uu - h, uu + h), (v - h, v + h), band);
                            tb[if got == CellRegion::Undecided { 2 } else { usize::from(got != want) }] += 1;
                        }
                    }
                }
            }
            for i in 0..3 { total[usize::from(dr != 0.0)][i] += t[i]; banded_total[usize::from(dr != 0.0)][i] += tb[i]; }
            println!("SPLINE sections {sections} {which} moved {dr:+}: stops certified {certified} of {}, placed at ({:e}, {:e}): right {} wrong {} undecided {}; every stop at the band: {tb:?}",
                stops.len(), placed.zero(), placed.escalate(), t[0], t[1], t[2]);
        }
    }
    println!("SPLINE TOTAL half {half} sections {sections}: exact {:?} moved {:?} (right, wrong, undecided), farthest wrong {worst:e}; every stop at the band: exact {:?} moved {:?}", total[0], total[1], banded_total[0], banded_total[1]);
}

#[test]
fn a_spline_edge_on_its_chart() { for half in [0.35, 0.12, 0.02] { run(false, half); } }
#[test]
fn a_spline_edge_as_a_section() { for half in [0.2, 0.12] { run(true, half); } }
