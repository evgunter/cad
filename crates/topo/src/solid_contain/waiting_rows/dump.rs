//! **The count reading on demand against the count reading every place
//! first, over whole bodies**, and boxes against their members: rays
//! passed within a few bands of an L-shaped prism's and a cylinder's
//! vertices and edges, from outside, inside and beside them, at `f64` and
//! over a box of the body's stations.

use super::*;
use crate::construction::{Construct as _, MefSite, MevSite};
use crate::test_support_fixtures::prism_z;
use geom::Curve3;
use geom_brep::EdgeCurveSpec;
use test_utils::fuzz::{self, Rng};

/// The L's stations: its two widths, its two depths and its height.
type Stations<T> = [T; 5];

/// The middle of the stations' boxes.
const MIDDLE: Stations<f64> = [1.0, 0.4, 0.5, 1.2, 0.9];

/// The L-shaped prism `[0, w] × [0, d]` less `[v, w] × [e, d]`, `h` tall,
/// turned: every plane's normal is the middle member's own.
fn ell<T: Decide + crate::props::AtRestPolicy>([w, v, e, d, h]: Stations<T>, turn: Turn, tol: Tol) -> Body<T> {
    let profile = [(0.0, 0.0), (3.0, 0.0), (3.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)];
    let x_at = |x: f64| if x == 3.0 { w } else if x == 1.0 { v } else { T::zero() };
    let y_at = |y: f64| if y == 2.0 { d } else if y == 1.0 { e } else { T::zero() };
    let vector = |v: Vec3<f64>| {
        let [x, y, z] = turned(turn, [v.x, v.y, v.z]).map(T::from_f64);
        Vec3::new(x, y, z)
    };
    let twin = prism_z::<f64>(&profile, 0.0, 1.0, tol).body;
    let mut body = Body::<T>::new();
    prism_ops(
        &mut body,
        &profile,
        (0.0, 1.0),
        |x, y, z| {
            let at = [x_at(x), y_at(y), if z == 1.0 { h } else { T::zero() }];
            let [x, y, z] = core::array::from_fn(|k| {
                let [a, b, c] = turn[k].map(T::from_f64);
                a * at[0] + b * at[1] + c * at[2]
            });
            Point3::new(x, y, z)
        },
        FaceGeometry::Declined,
        tol,
    );
    for (face, _) in twin.faces() {
        let Surface::Plane { frame, .. } = *twin.proven_face(face).expect_described() else {
            panic!("a prism's face is planar");
        };
        let corner = body.proven_face(face).edges()[0].ends[0];
        let origin = *body
            .get_vertex(corner)
            .and_then(|v| body.get_point(v.point))
            .expect("the turned prism shares the twin's keys");
        let frame = geom::Frame::new(origin, vector(frame.axis()), vector(frame.u_ref()));
        body.set_face_surface(
            face,
            FaceSurface::New { surface: Surface::Plane { frame }, sense: geom_brep::FaceSense::ALONG },
        )
        .expect("the face takes its plane");
    }
    body
}

/// The cylinder of `radius` about `z` over `[0, top]`, its wall seamed.
fn cylinder<T: Decide + crate::props::AtRestPolicy>(radius: T, top: T, tol: Tol) -> Body<T> {
    let (zero, one) = (T::zero(), T::one());
    let (x, z) = (Vec3::new(one, zero, zero), Vec3::new(zero, zero, one));
    let mut body = Body::<T>::new();
    let along = geom_brep::FaceSense::ALONG;
    let seed = body.mvfs(Point3::new(radius, zero, zero), along).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), z, x),
                radius: geom::Radius::fixture(radius, tol),
            },
            sense: along,
        },
    )
    .unwrap();
    let rim = |at: T, axis: Vec3<T>| {
        let circle = Curve3::circle(Point3::new(zero, zero, at), axis, geom_core::Size::fixture(radius), x);
        EdgeCurveSpec::arc_of_circle(circle, T::zero(), T::tau()).unwrap()
    };
    let cap = |at: T, normal: Vec3<T>| FaceSurface::New {
        surface: Surface::Plane { frame: geom::Frame::new(Point3::new(zero, zero, at), normal, x) },
        sense: along,
    };
    let bottom = body
        .mef(MefSite::Lone { r#loop: seed.r#loop }, rim(zero, z), cap(zero, z * -one), tol)
        .unwrap();
    let seam = body
        .mev_line(MevSite::Fan { he1: bottom.he_plus, he2: bottom.he_plus }, Point3::new(radius, zero, top), tol)
        .unwrap();
    body.mef(
        MefSite::Chords { he1: seam.he_minus, he2: seam.he_minus },
        rim(top, z * -one),
        cap(top, z),
        tol,
    )
    .unwrap();
    body
}

fn unit(rng: &mut Rng) -> [f64; 3] {
    loop {
        let v = [0; 3].map(|_| rng.range(-1.0, 1.0));
        let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        if (0.1..=1.0).contains(&n) {
            return v.map(|x| x / n);
        }
    }
}

fn any_turn(rng: &mut Rng) -> Turn {
    let [a, b] = [unit(rng), unit(rng)];
    let k = Vec3::new(a[0], a[1], a[2]);
    let u = k.cross(Vec3::new(b[0], b[1], b[2])).normalize();
    let w = k.cross(u);
    [[k.x, u.x, w.x], [k.y, u.y, w.y], [k.z, u.z, w.z]]
}

/// A ray through a point some bands or a stretch off `at`, itself a point
/// of the body's boundary: along a drawn direction, or nearly along
/// `beside`, from a drawn distance before it.
fn aimed(rng: &mut Rng, at: [f64; 3], beside: [f64; 3], eps: f64) -> ([f64; 3], [f64; 3], f64) {
    let off = [0.0, 0.7, 5.0, 14.0, 60.0, 0.03 / eps][rng.below(6)] * eps;
    let (side, d) = (unit(rng), unit(rng));
    let lean = [1e-1, 1e-3, 1e-5][rng.below(3)];
    let d = if rng.below(4) == 0 {
        core::array::from_fn(|k| beside[k] + lean * d[k])
    } else {
        d
    };
    let n = d.iter().map(|x| x * x).sum::<f64>().sqrt();
    let d = d.map(|x| x / n);
    let back = [30.0 * eps, 1e-3, 0.3, 0.9, 3.0][rng.below(5)] * rng.range(0.5, 1.5);
    (core::array::from_fn(|k| at[k] + off * side[k] - back * d[k]), d, back)
}

/// A point of the L's vertices or edges, and its edge's direction.
fn on_ell(rng: &mut Rng, [w, v, e, d, h]: Stations<f64>, turn: Turn) -> ([f64; 3], [f64; 3]) {
    let ring = [[0.0, 0.0], [w, 0.0], [w, e], [v, e], [v, d], [0.0, d]];
    let k = rng.below(6);
    let (a, b) = (ring[k], ring[(k + 1) % 6]);
    let x = if rng.below(2) == 0 { 0.0 } else { rng.unit() };
    let z = if rng.below(2) == 0 { h } else { 0.0 };
    let (p, t) = if rng.below(3) == 0 {
        ([a[0], a[1], x * h], [0.0, 0.0, 1.0])
    } else {
        (
            [a[0] + x * (b[0] - a[0]), a[1] + x * (b[1] - a[1]), z],
            [b[0] - a[0], b[1] - a[1], 0.0],
        )
    };
    (turned(turn, p), turned(turn, t))
}

/// A point of the cylinder's rims or seam, and the tangent there.
fn on_drum(rng: &mut Rng, (r, h): (f64, f64)) -> ([f64; 3], [f64; 3]) {
    let u = [0.0, 0.0, rng.range(0.0, core::f64::consts::TAU)][rng.below(3)];
    let (s, c) = u.sin_cos();
    match rng.below(4) {
        0 => ([r, 0.0, rng.unit() * h], [0.0, 0.0, 1.0]),
        k => ([r * c, r * s, if k == 1 { 0.0 } else { h }], [-s, c, 0.0]),
    }
}


/// Prints one line a ray, for another tree's lines to be read against.
#[test]
#[ignore = "a dump, read against another tree's"]
fn dump_schedule_rays() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let mut rng = Rng::from_seed(20251224);
    for i in 0..80 {
        let turn = any_turn(&mut rng);
        let stations = MIDDLE.map(|x| x + rng.range(-0.05, 0.05));
        let body = ell(stations, turn, tol);
        let drum = (rng.range(0.5, 1.5), rng.range(0.5, 1.5));
        let round = cylinder(drum.0, drum.1, tol);
        for k in 0..60 {
            for (what, body, (at, beside)) in [
                ("L", &body, on_ell(&mut rng, stations, turn)),
                ("C", &round, on_drum(&mut rng, drum)),
            ] {
                let (q, d, _) = aimed(&mut rng, at, beside, eps);
                let sel = SolidFaces::of_body(body).unwrap();
                let geos: Vec<_> = sel.faces().iter()
                    .map(|&f| (f, face_geo(body, f, &sel.charts, band).unwrap())).collect();
                let q3 = Point3::new(q[0], q[1], q[2]);
                let ball = selection_ball(body, sel.faces(), q3, band).unwrap();
                let d = UnitVec3::squared(Vec3::new(d[0], d[1], d[2]));
                let side = cast_ray(body, &geos, ball, d, band).map_err(|f| format!("{f:?}"));
                let aim = crate::side_reader::each_aim_report(body, band);
                let whole = point_in_solid_faces(&sel, q3, band, tol).map_err(|e| format!("{e:?}"));
                let aim = if k == 0 { format!("{aim:?}") } else { String::new() };
                println!("RAY {i} {k} {what} {side:?} | {whole:?} | {aim}");
            }
        }
    }
}
