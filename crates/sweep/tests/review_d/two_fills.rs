//! Two balls, each with a thin post, and the foot of each post filleted. The
//! solids are apart, no wall of one is in the other's fill, and the two fills
//! overlap, each a saddle there. `C B C2 B2 F F2` are posts' and balls' radii
//! over the fillet's, and the angles down the two fills at which they meet.
use crate::a_fillet_along_two_crossing_cylinders_is_carved::{plane, rod, united};
use crate::common::beside::said;
use geom_core::{Band, Point3, Tol, Vec3};
use sweep::blend::fillet_edges;
use sweep::test_support::at_rest;
use topo::{AtRestBody, EdgeKey, FinishedBody};

const R: f64 = 0.01;
fn tol() -> Tol {
    Tol::witness()
}

/// A ball about `o` with a post up `d`, `off` beside the axis along `u`.
fn stood(
    o: Vec3<f64>,
    [u, v]: [[f64; 3]; 2],
    (c, big, high): (f64, f64, f64),
    off: f64,
) -> AtRestBody<f64> {
    let ball = at_rest(&sweep::test_support::ball_poled_z(big, o, tol()), tol());
    let at = [o.x + off * u[0], o.y + off * u[1], o.z + off * u[2]];
    united(&ball, &rod(plane(at, u, v), c, high))
}

fn pole([a, b, c]: [f64; 3], [x, y, z]: [f64; 3]) -> Vec3<f64> {
    Vec3::new(a, b, c).cross(Vec3::new(x, y, z))
}

fn foot(b: &AtRestBody<f64>) -> Vec<EdgeKey> {
    b.edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (f, g) = topo::readback::edge_sides(b, e).unwrap().faces();
            let ball = |f| matches!(b.face_surface(f).unwrap(), geom::Surface::Sphere { .. });
            let post = |f| matches!(b.face_surface(f).unwrap(), geom::Surface::Cylinder { .. });
            (ball(f) && post(g)) || (ball(g) && post(f))
        })
        .collect()
}

fn holds(b: &AtRestBody<f64>, at: Point3<f64>) -> topo::SolidContainment {
    topo::point_in_solid(b, at, Band::linear(tol()).unwrap(), tol()).unwrap()
}

/// A small ball beside a large one, and two alike.
const UNLIKE: [f64; 6] = [
    0.033803029096750974,
    1.792972673144402,
    0.03503612355227366,
    0.6149908446767931,
    0.4721336522820684,
    0.4725594896339829,
];
const ALIKE: [f64; 6] = [
    0.030494539820169024,
    1.2583209934652395,
    0.030421616461981722,
    1.3680749292945922,
    0.27300418686643413,
    0.2772832796427916,
];

fn run(of: [f64; 6], off: f64, sink: f64) {
    let [c, b, c2, b2] = [of[0], of[1], of[2], of[3]].map(|x| x * R);
    let (f, f2) = (of[4], of[5]);
    let geo = |c: f64, b: f64| ((b + R).powi(2) - (c + R).powi(2)).sqrt();
    let (z, z2) = (geo(c, b), geo(c2, b2));
    let n = Vec3::new(f.cos(), 0.0, f.sin());
    let y = Vec3::new(0.0, 1.0, 0.0);
    let x = Vec3::new(c + R * (1.0 - f.cos()), 0.0, z - R * f.sin()) - n * (sink * R);
    let d = n * -f2.sin() + y * f2.cos();
    let e = n * -f2.cos() - y * f2.sin();
    let m = d.cross(e);
    let o = x - e * (c2 + R * (1.0 - f2.cos())) - d * (z2 - R * f2.sin());
    let arr = |v: Vec3<f64>| [v.x, v.y, v.z];
    let p = stood(
        Vec3::new(0.0, 0.0, 0.0),
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        (c, b, z + 0.02 * R),
        off * R,
    );
    let q = stood(
        Vec3::new(0.0, 0.0, 0.0),
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        (c2, b2, z2 + 0.02 * R),
        off * R,
    );
    // The turn that takes x, y and z to e, m and d, and then to o.
    let turn = ((e.x + m.y + d.z - 1.0) / 2.0).acos();
    let about = Vec3::new(m.z - d.y, d.x - e.z, e.y - m.x) * (1.0 / (2.0 * turn.sin()));
    let zero = Point3::new(0.0, 0.0, 0.0);
    let motion =
        geom_core::RigidMotion::rotation_about_axis(zero, geom_core::UnitVec3::along(about), turn)
            .unwrap()
            .translated(o)
            .unwrap();
    let q = at_rest(&topo::transform_rigid(&*q, &motion).unwrap(), tol());
    let (ep, eq) = (foot(&p), foot(&q));
    println!(
        "off {off} sink {sink}: foot edges {} {}",
        ep.len(),
        eq.len()
    );
    let mut both = topo::Assembled::<f64>::new();
    let kp = both.graft_finished(&p, None, tol()).unwrap();
    let picked_p: Vec<_> = ep.iter().map(|&e| kp.edge(e).unwrap()).collect();
    let kq = both.graft_finished(&q, None, tol()).unwrap();
    let picked: Vec<_> = picked_p
        .iter()
        .copied()
        .chain(eq.iter().map(|&e| kq.edge(e).unwrap()))
        .collect();
    let before = topo::finish_assembled(both, tol()).unwrap();
    println!(
        "  apart as they stand: {} findings, {} records",
        before.findings.len(),
        FinishedBody::records(&before.body).rows().len()
    );
    let p1 = fillet_edges(&p, &ep, R, tol()).map(|b| b.body);
    let q1 = fillet_edges(&q, &eq, R, tol()).map(|b| b.body);
    match (&p1, &q1) {
        (Ok(p1), Ok(q1)) => {
            let mid = x + n * (0.5 * sink * R);
            let mid = Point3::new(mid.x, mid.y, mid.z);
            println!(
                "  a place: in p {:?} q {:?}; in fillet(p) {:?} fillet(q) {:?}",
                holds(&p, mid),
                holds(&q, mid),
                holds(p1, mid),
                holds(q1, mid)
            );
            let mut both = topo::Assembled::<f64>::new();
            both.graft_finished(p1, None, tol()).unwrap();
            both.graft_finished(q1, None, tol()).unwrap();
            match topo::finish_assembled(both, tol()) {
                Ok(a) => {
                    println!("  fillet(p) + fillet(q): {} findings", a.findings.len());
                    for f in &a.findings {
                        println!("    {:.300}", format!("{f:?}"));
                    }
                }
                Err(e) => println!("  fillet(p) + fillet(q) refuses {:.300}", format!("{e:?}")),
            }
        }
        _ => println!(
            "  alone: {:.400} {:.400}",
            format!("{:?}", p1.err().map(|e| e.error)),
            format!("{:?}", q1.err().map(|e| e.error))
        ),
    }
    match fillet_edges(&before.body, &picked, R, tol()) {
        Ok(w) => println!(
            "  fillet(p + q): says {:?}\n    {:.1500}",
            said(&w.made),
            format!("{:?}", w.made)
        ),
        Err(e) => println!("  fillet(p + q) refuses {:.500}", format!("{:?}", e.error)),
    }
}

#[test]
#[ignore = "a probe"]
fn coaxial() {
    run(UNLIKE, 0.0, 0.04);
    run(ALIKE, 0.0, 0.02);
}
#[test]
#[ignore = "a probe"]
fn beside_the_axis() {
    run(ALIKE, 0.002, 0.02);
}
