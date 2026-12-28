//! **A fitted band against the ball it stands for**, and the smallest body
//! whose rim no closed form covers for its angle alone: a rod cut off just
//! out of square. The first is a check of a body that evaluates its
//! surface, so it routes beside [`super::orient`]; the ball's path is the
//! caller's, written without the kernel.
//!
//! What this module deliberately did NOT absorb, as the whole list:
//! nothing.

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::Profile;
use profile::test_support::bulge_loop;
use sweep::blend::{BlendRequest, Meet, fillet_edges, run_battery};
use sweep::test_support::{disc_of_arcs, finished, sketch_from_axes};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::EdgeKey;

/// How far `p` is from `path`.
fn from_path(p: Point3<f64>, path: Path<'_>) -> f64 {
    let away = |a: f64| (p - path(a)).norm();
    let steps = 360;
    let step = std::f64::consts::TAU / f64::from(steps);
    let near = (0..steps)
        .map(|k| step * f64::from(k))
        .min_by(|a, b| away(*a).total_cmp(&away(*b)))
        .unwrap();
    let (mut lo, mut hi) = (near - step, near + step);
    for _ in 0..80 {
        let third = (hi - lo) / 3.0;
        if away(lo + third) < away(hi - third) {
            hi -= third;
        } else {
            lo += third;
        }
    }
    away(0.5 * (lo + hi))
}

/// A closed path of period `2π`.
pub type Path<'a> = &'a dyn Fn(f64) -> Point3<f64>;

/// The band's surface is within ε of the ball of radius `ball` whose centre
/// runs on `centre`, and each of its two edges within ε of the ball's
/// contact with a support, which runs on one of `feet`: at a grid of the
/// band's points.
///
/// A ball too large by δ still touches both supports, so between contacts a
/// right angle apart the surface moves by `(√2 − 1)δ` at most; its contacts
/// move along the supports by δ there.
pub fn assert_rolled(
    what: &str,
    band: &geom::ApproxSurface<f64>,
    ball: f64,
    centre: Path<'_>,
    feet: [Path<'_>; 2],
) {
    let window = band.window();
    let at = |(a, b): (f64, f64), i: i32, n: i32| a + (b - a) * f64::from(i) / f64::from(n);
    let worst = (0..=96)
        .flat_map(|i| (0..=8).map(move |j| (i, j)))
        .map(|(i, j)| {
            let p = band.fit().eval(at(window.u, i, 96), at(window.v, j, 8));
            (from_path(p, centre) - ball).abs()
        })
        .fold(0.0, f64::max);
    let edge = |v: f64, foot: Path<'_>| {
        (0..=96)
            .map(|i| from_path(band.fit().eval(at(window.u, i, 96), v), foot))
            .fold(0.0, f64::max)
    };
    let [a, b] = feet;
    let (v0, v1) = window.v;
    let strayed = edge(v0, a)
        .max(edge(v1, b))
        .min(edge(v0, b).max(edge(v1, a)));
    println!("{what}: the band is within {worst} of the ball, its edges {strayed} of the feet");
    // 1e-15 m is the arithmetic of the two readings.
    let eps = Tol::witness().eps() + 1e-15;
    assert!(
        worst <= eps,
        "{what}: the band strays {worst} from the ball"
    );
    assert!(
        strayed <= eps,
        "{what}: the band's edges stray {strayed} from the ball's contacts"
    );
}

/// **A rod cut off out of square is filleted round its cut**: a rod of
/// radius 0.5 whose circle is `arcs` arcs, cut by a plane that departs from
/// square by `departure` at the rod's radius, and a ball of 0.05. No arm
/// takes the rim, and the body built is at rest under every tier, its one
/// band on the ball.
pub fn assert_a_cut_out_of_square_is_filleted(arcs: usize, departure: f64) {
    let tol = Tol::witness();
    let (radius, ball, height) = (0.5, 0.05, 0.75);
    let (sin, cos) = (departure / radius).asin().sin_cos();
    let past = {
        let corners = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
        let square = bulge_loop(corners.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec());
        let plane = sketch_from_axes(
            Point3::new(0.0, 0.0, height),
            Vec3::new(cos, 0.0, sin),
            Vec3::new(0.0, 1.0, 0.0),
            tol,
        );
        let profile = Profile::new(plane, vec![square]).validate(tol).unwrap();
        let depth = Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
            slide: None,
        };
        extrude(&profile, depth, tol).unwrap().body
    };
    let rod = finished("the rod", disc_of_arcs(arcs, radius, 1.0, tol), tol);
    let cut = topo::subtract(&rod, &topo::test_support::finished("past", past, tol), tol).unwrap();
    let cut = cut.body().unwrap().body.clone();
    let rim: Vec<EdgeKey> = cut
        .edges()
        .filter(|(e, d)| {
            let (f, g) = topo::readback::edge_sides(&cut, *e).unwrap().faces();
            let on = |f| cut.face_surface(f).unwrap();
            let kinds = [on(f), on(g)];
            let curve = cut.get_curve_geom(d.curve).unwrap().certified().unwrap();
            let raised = curve.carrier().eval(curve.params().0).z > 0.5 * height;
            raised
                && kinds
                    .iter()
                    .any(|s| matches!(s, geom::Surface::Plane { .. }))
        })
        .map(|(e, _)| e)
        .collect();
    assert_eq!(rim.len(), arcs, "the cut's rim is the rod's arcs");
    let asked = BlendRequest {
        body: &cut,
        records: &topo::ContactRecords::default(),
        meets: Meet::edges(rim.clone()),
        size: geom_core::Size::fixture(ball),
    };
    let band = geom_core::Band::linear(tol).unwrap();
    let verdict = run_battery(&asked, band).expect("the rim grows into a fillet");
    assert!(verdict.chains.is_empty(), "no arm takes the rim");
    let what = "a rod cut off out of square";
    let made = fillet_edges(&cut, &rim, ball, tol)
        .unwrap_or_else(|e| panic!("{what} fillets: {}: {:?}", e, e.error));
    let body = &made.body;
    assert_eq!(topo::validate(body), Ok(()), "{what}");
    assert_eq!(topo::validate_closed(body), Ok(()), "{what}");
    assert_eq!(topo::validate_geometric(body, tol), Ok(()), "{what}");
    let [face] = made.band_faces[..] else {
        panic!("{what}: one band: {:?}", made.band_faces);
    };
    let surface = body.face_surface(face).unwrap().approx().unwrap();
    let centre = |a: f64| {
        let (x, y) = ((radius - ball) * a.cos(), (radius - ball) * a.sin());
        Point3::new(x, y, height + (x * sin - ball) / cos)
    };
    let on_wall = |a: f64| Point3::new(radius * a.cos(), radius * a.sin(), centre(a).z);
    let on_cut = |a: f64| centre(a) + Vec3::new(-sin, 0.0, cos) * ball;
    assert_rolled(what, surface, ball, &centre, [&on_wall, &on_cut]);
}
