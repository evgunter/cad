//! **A rational spline wall's volume holds its closed form at every
//! degree.** The solid is the quarter cylinder's segment: the unit
//! quarter arc and its chord, risen `h()`, the arc's wall one rational
//! Bézier net. The net is the degree-2 arc's homogeneous net times
//! positive polynomials, which move no point, so the volume is
//! V whatever the bidegree. (Past a
//! price in both degrees and the spans, the lane refuses for its cost,
//! `PropsError::WallCostly`.)
//!
//! The wall's quadrature reads its flux's second partials over the fifth
//! power of the weight, `5p` in each direction: at bidegree (13, 2) that
//! is degree 65 and at (21, 1) 105, whose binomials no `f64` holds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{
    CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve, SurfacePair,
};
use geom_core::lift::Embed;
use geom_core::spline::KnotVector;
use geom_core::spline::derivative::row_product;
use geom_core::{CertifiedBounds, Decide, Interval, Point3, Real, Tol, Vec3};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite, Rechart};
use topo::test_support::Finishing as _;
use topo::{AtRestBody, AtRestPolicy, Body, CertifiedPolicy, SurfaceKey};

/// The solid's height.
thread_local! {static HH: std::cell::Cell<f64> = const { std::cell::Cell::new(2.0) };}
fn h() -> f64 {
    HH.with(|x| x.get())
}

fn tol() -> Tol {
    Tol::witness()
}

/// An uneven factor's coefficients, in turn, so that no elevation alone
/// gives the net.
const UNEVEN: [f64; 3] = [1.0, 1.25, 0.875];

/// The quarter wall at bidegree `(p, q)`, `p ≥ 2`, `q ≥ 1`: `u` along the
/// arc, `v` up it, both over `[0, 1]`, its net the arc's times factors of
/// the coefficients `factor` in turn.
fn wall((p, q): (usize, usize), factor: [f64; 3]) -> NurbsSurface<f64> {
    let mul = |a: &[f64], b: &[f64]| row_product(a, b).unwrap();
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let factor = |n: usize| -> Vec<f64> { (0..=n).map(|i| factor[i % 3]).collect() };
    let (gu, gv) = (factor(p - 2), factor(q - 1));
    let [x, y, wu] = [[1.0, s, 0.0], [0.0, s, 1.0], [1.0, s, 1.0]].map(|r| mul(&r, &gu));
    let (z, wv) = (mul(&[0.0, h()], &gv), mul(&[1.0, 1.0], &gv));
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for i in 0..=p {
        for j in 0..=q {
            control.push(Point3::new(x[i] / wu[i], y[i] / wu[i], z[j] / wv[j]));
            weights.push(wu[i] * wv[j]);
        }
    }
    let kv = |p| KnotVector::bezier(p, (0.0, 1.0)).unwrap();
    NurbsSurface::new(kv(p), kv(q), control, weights).unwrap()
}

/// The wall's boundary at `v = 0` or `1` (`row`), or at `u = 0` or `1`,
/// run from 0 to 1 and stated as its image on the wall.
fn side<T: Real>(
    key: SurfaceKey,
    net: &NurbsSurface<f64>,
    row: bool,
    end: bool,
) -> EdgeCurveSpec<T> {
    let level = T::from_f64(if end { 1.0 } else { 0.0 });
    let (zero, one) = (T::zero(), T::one());
    let (curve, image) = if row {
        (
            geom_brep::boundary_iso_v(net, end).unwrap(),
            Pcurve::iso_row(level, (zero, one), (zero, one)),
        )
    } else {
        (
            geom_brep::boundary_iso_u(net, end).unwrap(),
            Pcurve::iso_column(level, (zero, one), (zero, one)),
        )
    };
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, image),
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(curve)).fixture_at(Embed)),
        param_start: zero,
        param_end: one,
    }
}

/// The solid at the scalar `T`.
fn segment<T: Decide + AtRestPolicy>(net: &NurbsSurface<f64>) -> Body<T> {
    let p = |x: f64, y: f64, z: f64| Point3::new(x, y, z).map(T::from_f64);
    let (a0, b0) = (p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0));
    let (a1, b1) = (p(1.0, 0.0, h()), p(0.0, 1.0, h()));
    let mut body = Body::<T>::new();
    let seed = body.mvfs(a0, FaceSense::ALONG).unwrap();
    let surface = Surface::Nurbs(Arc::new(net.clone())).fixture_at(Embed);
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface,
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let chords = |he1, he2| MefSite::Chords { he1, he2 };
    let start = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let foot = body
        .mev(start, b0, side(key, net, true, false), tol())
        .unwrap();
    let floor = body
        .mef(
            chords(foot.he_minus, foot.he_plus),
            EdgeCurveSpec::line_between(b0, a0),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    let up_a = body
        .mev(fan(foot.he_plus), a1, side(key, net, false, false), tol())
        .unwrap();
    let up_b = body
        .mev(fan(floor.he_plus), b1, side(key, net, false, true), tol())
        .unwrap();
    let arc = body
        .mef(
            chords(up_a.he_minus, up_b.he_minus),
            side(key, net, true, true),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    let flat = body
        .mef(
            chords(up_b.he_minus, arc.he_plus),
            EdgeCurveSpec::line_between(b1, a1),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    let plane = |at: Point3<T>, n: Vec3<f64>, u: Vec3<f64>| Surface::Plane {
        frame: geom::Frame::new(at, n.map(T::from_f64), u.map(T::from_f64)),
    };
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
    let planes = body
        .set_face_surfaces_describing(
            vec![
                Rechart::new(plane(a0, -z, x), floor.face, FaceSense::ALONG),
                Rechart::new(plane(a1, z, x), seed.face, FaceSense::ALONG),
                Rechart::new(
                    plane(a0, Vec3::new(-s, -s, 0.0), z),
                    flat.face,
                    FaceSense::ALONG,
                ),
            ],
            &[],
            tol(),
        )
        .unwrap();
    // The chords, each the line its cap and the flat side meet in.
    for (edge, cap, from, to) in [
        (floor.edge, planes[0], b0, a0),
        (flat.edge, planes[1], b1, a1),
    ] {
        let mut spec = EdgeCurveSpec::line_between(from, to);
        spec.description = EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(cap, planes[2]),
            selector: CurveSelector::Witness(from.lerp(to, T::from_f64(0.5))),
        };
        body.set_edge_curve(edge, spec, tol()).unwrap();
    }
    topo::mint_pcurves(&mut body, tol()).unwrap();
    body
}

use geom_core::Bounds as _;
use topo::{Budget, Settle};

fn ask(body: &AtRestBody<f64>, what: &str, settle: Settle<f64>, budget: Budget) {
    let t = std::time::Instant::now();
    let read = topo::mass_properties(body, tol(), settle.within(budget));
    let ms = t.elapsed().as_secs_f64() * 1e3;
    match read {
        Ok(m) => {
            let v = m.enclosure.enclosure().volume.map(|e| e.pair());
            let a = m.enclosure.area_bracket().ends().map(|e| e.pair());
            println!("{what}: {:?} V={v:?} A={a:?} {ms:.0} ms", m.stop);
        }
        Err(e) => {
            let s = format!("{e:?}");
            println!(
                "{what}: ERR {} {ms:.0} ms",
                s.chars().take(420).collect::<String>()
            );
        }
    }
}

fn tilted(body: Body<f64>, angle: f64, about: [f64; 3]) -> Body<f64> {
    let m = geom_core::Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(about[0], about[1], about[2]),
        angle,
    );
    topo::transform_rigid(&body, &geom_core::test_support::rigid(&m, tol())).unwrap()
}

fn at_most(bound: f64, tolerance: f64) -> Settle<f64> {
    Settle::AtMost {
        bound,
        tolerance,
        name: geom_core::test_support::StandIn::Reading.erased(),
    }
}

fn kernel() -> Budget {
    Budget::work(geom_brep::props::quad::KERNEL_QUESTION_WORK)
}

fn res(len: f64) -> Settle<f64> {
    topo::test_support::resolution(len).settle
}

fn vol() -> f64 {
    (core::f64::consts::FRAC_PI_4 - 0.5) * h()
}

/// The witness turned: no plane of it is along an axis.
#[test]
fn p1_tilted() {
    for (deg, f) in [((5, 1), [1.0, 200.0, 0.01]), ((8, 1), [1.0, 20.0, 0.05])] {
        for (angle, about) in [
            (0.0, [0.0, 0.0, 1.0]),
            (0.7, [1.0, 2.0, 3.0]),
            (core::f64::consts::FRAC_PI_2, [1.0, 0.0, 0.0]),
        ] {
            let body = segment::<f64>(&wall(deg, f));
            let body = if angle == 0.0 {
                body
            } else {
                tilted(body, angle, about)
            };
            let body = body.finished("tilted", tol());
            let w = format!("{deg:?} {f:?} turned {angle:.2} about {about:?}");
            ask(
                &body,
                &format!("{w}: first reading"),
                res(1e6),
                Budget::readings(1.0),
            );
            ask(
                &body,
                &format!("{w}: V<=0.9"),
                at_most(0.9 * vol(), 1e-3 * vol()),
                kernel(),
            );
            ask(
                &body,
                &format!("{w}: V<=1.1"),
                at_most(1.1 * vol(), 1e-3 * vol()),
                kernel(),
            );
            ask(&body, &format!("{w}: 2e-6"), res(2e-6), kernel());
        }
    }
}

/// A claim at the volume itself: the model does not determine it.
#[test]
fn p2_at_the_volume() {
    for (height, deg, f) in [
        (2.0, (2, 1), UNEVEN),
        (2.0, (5, 1), [1.0, 200.0, 0.01]),
        (1e-3, (5, 1), [1.0, 200.0, 0.01]),
        (1e-4, (5, 1), [1.0, 200.0, 0.01]),
        (1e-3, (5, 1), [1.0, 100.0, 0.02]),
        (1e-3, (8, 1), [1.0, 20.0, 0.05]),
    ] {
        HH.with(|x| x.set(height));
        let body = segment::<f64>(&wall(deg, f)).finished("at the volume", tol());
        ask(
            &body,
            &format!("H={height} {deg:?} {f:?}: first"),
            res(1e6),
            Budget::readings(1.0),
        );
        ask(
            &body,
            &format!("H={height} {deg:?} {f:?}: V<=V0"),
            at_most(vol(), 0.0),
            kernel(),
        );
        ask(
            &body,
            &format!("H={height} {deg:?} {f:?}: 2e-6"),
            res(2e-6),
            kernel(),
        );
    }
    HH.with(|x| x.set(2.0));
}

/// Steeper and steeper.
#[test]
fn p3_steeper() {
    for (deg, f) in [
        ((5, 1), [1.0, 1e3, 1e-3]),
        ((5, 1), [1.0, 1e4, 1e-4]),
        ((5, 2), [1.0, 1e3, 1e-3]),
        ((8, 1), [1.0, 200.0, 0.01]),
        ((11, 1), [1.0, 20.0, 0.05]),
        ((3, 1), [1.0, 1e6, 1.0]),
    ] {
        let net = wall(deg, f);
        let made = std::panic::catch_unwind(|| segment::<f64>(&net).finished("steeper", tol()));
        let Ok(body) = made else {
            println!("{deg:?} {f:?}: no body");
            continue;
        };
        ask(
            &body,
            &format!("{deg:?} {f:?}: first"),
            res(1e6),
            Budget::readings(1.0),
        );
        ask(
            &body,
            &format!("{deg:?} {f:?}: V<=0.9"),
            at_most(0.9 * vol(), 1e-3 * vol()),
            kernel(),
        );
        ask(&body, &format!("{deg:?} {f:?}: 2e-6"), res(2e-6), kernel());
    }
}

/// A chart cut into tiles: what its first reading is charged, flux and area.
#[test]
fn p4_tiles() {
    use geom_brep::props::quad::{CellRounds, PatchNet, nurbs_patch_face_cells};
    let pt = Interval::from_f64;
    let kv = |p: usize| KnotVector::bezier(p, (0.0, 1.0)).unwrap();
    for (name, p, q, w) in [("polynomial", 3, 1, 1.0), ("rational", 2, 1, 0.7)] {
        let (ku, kq) = (kv(p), kv(q));
        let (mut c, mut ws) = (vec![], vec![]);
        for i in 0..=p {
            for j in 0..=q {
                let (x, y) = (i as f64 / p as f64, j as f64);
                c.push([pt(x), pt(y), pt((2.0 * x).sin())]);
                ws.push(if i == 1 { w } else { 1.0 });
            }
        }
        let net = PatchNet::new(&ku, &kq, &c, &ws).unwrap();
        let band = geom_core::Band::linear(tol()).unwrap();
        for n in [1usize, 2, 4, 8] {
            let (mut flux, mut area, mut lo, mut hi) = (0, 0, 0.0, 0.0);
            for k in 0..n {
                let rect = (k as f64 / n as f64, (k + 1) as f64 / n as f64, 0.0, 1.0);
                let run =
                    nurbs_patch_face_cells::<f64>(&net, rect, 4.0, 0.0, band, CellRounds::Every(0))
                        .unwrap();
                flux += run.cells.iter().flatten().map(|c| c.spent).sum::<usize>();
                let a = run.area.unwrap();
                area += a.spent();
                let e = a.enclosure().ends().unwrap().pair();
                lo += e.0;
                hi += e.1;
            }
            println!(
                "TILES {name} {n}: flux work {flux}, area work {area}, area width {:.3e}",
                hi - lo
            );
        }
    }
}

#[test]
fn a1_covered() {
    geom_brep::props::quad::plover_area::plover_covered();
}
#[test]
fn a2_sums() {
    geom_brep::props::quad::plover_area::plover_sums();
}
#[test]
fn a3_refines() {
    geom_brep::props::quad::plover_area::plover_refines();
}

/// One claim, by `PLOVER_BODY=p,q,a,b,c,share`.
#[test]
fn p5_one() {
    let Ok(s) = std::env::var("PLOVER_BODY") else {
        return;
    };
    let x: Vec<f64> = s.split(',').map(|x| x.parse().unwrap()).collect();
    let body = segment::<f64>(&wall((x[0] as usize, x[1] as usize), [x[2], x[3], x[4]]))
        .finished("one", tol());
    ask(
        &body,
        &format!("{s}"),
        at_most(x[5] * vol(), 1e-3 * vol()),
        kernel(),
    );
}
