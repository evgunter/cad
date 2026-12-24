//! probe
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::Section;
use sweep::test_support::{finished, stacked_at};

fn tol() -> Tol {
    Tol::witness()
}

#[derive(Clone, Copy, Debug)]
enum Shape {
    Square,
    Round,
}

fn section(shape: Shape, r: f64) -> Section {
    let p = Point2::new;
    let lp: ProfileLoop<f64> = match shape {
        Shape::Square => RawLoop::polygon([p(-r, -r), p(r, -r), p(r, r), p(-r, r)]),
        Shape::Round => bulge_loop(vec![(p(r, 0.0), 1.0), (p(-r, 0.0), 1.0)]),
    };
    vec![lp]
}

fn loft(shape: Shape, degree: usize, rs: &[f64]) -> topo::AtRestBody<f64> {
    let sections: Vec<Section> = rs.iter().map(|&r| section(shape, r)).collect();
    let zs: Vec<f64> = (0..rs.len()).map(|i| i as f64).collect();
    let body = sweep::loft_body::<f64>(&sections, &stacked_at(&zs), degree, tol())
        .expect("the loft builds")
        .body
        .into_body();
    finished("the loft", body, tol())
}

fn cut(name: &str, body: &topo::AtRestBody<f64>, at: Point3<f64>, n: Vec3<f64>, want: [f64; 2]) {
    let plane = topo::test_support::split_plane(at, n, tol());
    let t = std::time::Instant::now();
    match topo::split(body, &plane, tol()) {
        Err(e) => println!("{name}: {e:?} | {e} [{:?}]", t.elapsed()),
        Ok(r) => {
            for (side, part, want) in [("above", &r.above, want[0]), ("below", &r.below, want[1])] {
                let Some(b) = part.body() else {
                    println!("{name} {side}: empty");
                    continue;
                };
                let v =
                    topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol()))
                        .unwrap()
                        .enclosure;
                let mesh = mesh::tessellate(b, 0.01, tol());
                let ok = mesh.as_ref().map(|m| mesh::validate::check_mesh(m).is_ok());
                println!(
                    "{name} {side}: {} want {want} mesh {:?} faces {} [{:?}]",
                    v.volume,
                    ok.map_err(|e| e.to_string()),
                    b.faces().count(),
                    t.elapsed()
                );
            }
        }
    }
}
const ACROSS: (Point3<f64>, Vec3<f64>) = (Point3::new(0.0, 0.0, 0.7), Vec3::new(0.0, 0.0, 1.0));
const ALONG: (Point3<f64>, Vec3<f64>) = (Point3::new(0.3, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
const R: [f64; 3] = [1.0, 1.4, 1.0];
#[test]
fn barrel_across() {
    cut(
        "barrel across",
        &loft(Shape::Square, 2, &R),
        ACROSS.0,
        ACROSS.1,
        [8.786657706667, 4.162675626667],
    );
}
#[test]
fn barrel_along() {
    cut(
        "barrel along",
        &loft(Shape::Square, 2, &R),
        ALONG.0,
        ALONG.1,
        [4.954665934888, 7.994667398446],
    );
}
#[test]
fn round_across() {
    cut(
        "round across",
        &loft(Shape::Round, 2, &R),
        ACROSS.0,
        ACROSS.1,
        [6.901024816398, 3.269357787233],
    );
}
#[test]
fn round_along() {
    cut(
        "round along",
        &loft(Shape::Round, 2, &R),
        ALONG.0,
        ALONG.1,
        [3.579665110780, 6.590717548380],
    );
}
#[test]
fn frusta_across() {
    cut(
        "frusta across",
        &loft(Shape::Square, 1, &R),
        ACROSS.0,
        ACROSS.1,
        [7.969493333333, 3.657173333333],
    );
}
#[test]
fn frusta_along() {
    cut(
        "frusta along",
        &loft(Shape::Square, 1, &R),
        ALONG.0,
        ALONG.1,
        [4.373330729189, 7.253335937477],
    );
}
