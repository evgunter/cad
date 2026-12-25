//! A probe, not for main: a wall that comes back through the plane its body
//! rests on, by what is recorded. Writes its table to `$PROBE_OUT`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::TAU;
use geom_core::{Point2, Point3, RigidMotion, Tol, Vec3};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use std::io::Write as _;
use sweep::test_support::{brick, revolved_about_y};
use topo::{Body, Cell, Cited, Cites, Contact, ContactRecords};

fn tol() -> Tol {
    Tol::witness()
}

fn tube() -> Result<Body<f64>, String> {
    let b = (TAU / 12.0).tan();
    let section = || {
        let c = (0..3)
            .map(|i| {
                let t = TAU / 6.0 + TAU * f64::from(i) / 3.0;
                (Point2::new(0.2 * t.cos(), 0.2 * t.sin()), b)
            })
            .collect();
        vec![bulge_loop(c)]
    };
    let path: [(f64, f64, f64, f64); 7] = [
        (0.0, 1.0, 0.0, 1.0),
        (0.1, 1.6, 0.4, 0.9),
        (0.6, 1.9, 1.0, 0.0),
        (1.1, 1.5, 0.6, -0.8),
        (1.6, 1.15, 1.0, 0.0),
        (2.1, 1.5, 0.6, 0.8),
        (2.3, 2.2, 0.0, 1.0),
    ];
    let places: Vec<_> = path
        .iter()
        .map(|&(x, z, tx, tz)| {
            SketchPlane::from_frame(RigidMotion::squared(
                Point3::new(x, 0.0, z),
                Vec3::new(tx, 0.0, tz),
                Vec3::new(tz, 0.0, -tx),
            ))
        })
        .collect();
    let sections: Vec<_> = (0..7).map(|_| section()).collect();
    sweep::loft_body(&sections, &places, &sweep::LoftMatch::InOrder, 3, tol())
        .map(|l| l.body.into_body())
        .map_err(|e| format!("{e:?}"))
}

fn ring(bulge: f64) -> Body<f64> {
    let p = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
    revolved_about_y(
        vec![
            p(0.0, 1.0, 0.0),
            p(0.3, 1.0, bulge),
            p(0.9, 1.2, 0.0),
            p(0.9, 1.6, 0.0),
            p(0.0, 1.6, 0.0),
        ],
        sweep::Revolution::Full,
        tol(),
    )
}

fn ask(
    f: &mut std::fs::File,
    what: &str,
    slab: &Body<f64>,
    post: &Body<f64>,
    up: fn(Point3<f64>) -> f64,
) {
    let plane = |body: &Body<f64>, not: Option<topo::FaceKey>| {
        body.faces()
            .map(|(k, _)| k)
            .find(|&k| {
                Some(k) != not
                    && matches!(body.face_surface(k), Ok(geom::Surface::Plane { frame, .. })
                        if (up(frame.origin()) - 1.0).abs() < 1e-9
                            && up(Point3::new(0.0, 0.0, 0.0) + frame.axis()).abs() > 0.5)
            })
            .unwrap()
    };
    for (k, _) in post.faces() {
        let s = post.face_surface(k).unwrap();
        if matches!(s, geom::Surface::Plane { .. }) {
            continue;
        }
        let mut low = (f64::MAX, 0.0);
        for i in 0..=200 {
            for j in 0..=200 {
                let (u, v) = (f64::from(i) / 200.0, f64::from(j) / 200.0);
                let k = if matches!(s, geom::Surface::Nurbs(_)) {
                    1.0
                } else {
                    TAU
                };
                let q = s.eval(k * u, k * v);
                if up(q) < low.0 {
                    low = (up(q), q.x);
                }
            }
        }
        writeln!(f, "{what}: a wall's carrier is lowest at {low:?}").unwrap();
    }
    let mut body = slab.clone();
    let top = plane(&body, None);
    topo::graft_disjoint_all_keyed(&mut body, post).unwrap();
    let foot = plane(&body, Some(top));
    let of = |cells: Vec<(Cell, Cell)>| {
        let mut r = ContactRecords::default();
        r.extend(
            cells
                .into_iter()
                .map(|(a, b)| Cited::new(Contact::new(&body, a, b).unwrap(), Cites::decided(0))),
        );
        r
    };
    let joints: Vec<_> = body
        .vertex_points()
        .filter(|(v, p)| (up(*p) - 1.0).abs() < 1e-9 && !slab.vertex_points().any(|(w, _)| w == *v))
        .map(|(v, _)| (Cell::Vertex(v), Cell::Face(top)))
        .collect();
    let pair = vec![(Cell::Face(top), Cell::Face(foot))];
    for (how, r) in [
        ("nothing", vec![]),
        ("pair", pair.clone()),
        ("joints", joints.clone()),
        ("pair and joints", [pair, joints].concat()),
    ] {
        let got = topo::validate_pseudomanifold(&body, &of(r.clone()), tol());
        writeln!(
            f,
            "{what}, {how} ({}): {}",
            r.len(),
            match got {
                Ok(()) => "PASSES".into(),
                Err(e) => {
                    let all: Vec<_> = e
                        .iter()
                        .map(|e| format!("{e:?}").chars().take(150).collect::<String>())
                        .collect();
                    format!("{} findings\n    {}", e.len(), all.join("\n    "))
                }
            }
        )
        .unwrap();
    }
}

#[test]
fn probe_wall() {
    let mut f = std::fs::File::create(
        std::env::var("PROBE_OUT").unwrap_or_else(|_| "probe-wall.txt".into()),
    )
    .unwrap();
    let flat = brick::<f64>((-3.0, 3.0), (0.0, 1.0), (-3.0, 3.0), tol());
    for (what, b) in [("ring sunk", 0.8), ("ring clear", -0.2)] {
        ask(&mut f, what, &flat, &ring(b), |p| p.y);
    }
    let floor = brick::<f64>((-3.0, 4.0), (-3.0, 3.0), (0.0, 1.0), tol());
    match tube() {
        Ok(t) => ask(&mut f, "tube", &floor, &t, |p| p.z),
        Err(e) => writeln!(f, "tube refused: {e}").unwrap(),
    }
}
