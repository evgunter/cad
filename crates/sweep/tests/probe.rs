#![allow(warnings, clippy::all)]
#[path = "revolve_common/mod.rs"]
mod revolve_common;
use geom_core::*; use profile::*; use profile::test_support::bulge_loop; use topo::*; use sweep::*;
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use revolve_common::{axis_y, donut_profile, validated};
use sweep::{Revolution, revolve, test_support::finished};
use topo::clearance::{Budgets, embedded};
#[test]
fn probe() {
    let t = revolve(&validated(vec![donut_profile()]), axis_y(), Revolution::Full, Tol::witness()).unwrap().body;
    let d = finished("donut", t, Tol::witness());
    let case = std::env::var("CASE").unwrap_or("b3".into());
    let sq = |h: f64| vec![(-h, -h), (h, -h), (h, h), (-h, h)];
    let tri = |h: f64, a: f64| { let a = a.to_radians(); vec![(0.0, 0.0), (h, 0.0), (h * a.cos(), h * a.sin())] };
    let (o, dir) = (Point3::new(0.0, 0.25, 2.0), Vec3::new(0.0, 0.3, 1.0));
    let ob = Vec3::new(0.35, 0.3, 1.0);
    let b = match case.as_str() {
        "b3" => prism_at(o, dir, -1.0, 1.0, sq(0.01), 0.0),
        "big" => prism_at(o, dir, -1.0, 1.0, sq(0.05), 0.0),
        "roll" => prism_at(o, ob, -1.0, 1.0, sq(0.03), 20.0),
        "tri60" => prism_at(o, ob, -1.0, 1.0, tri(0.08, 60.0), 10.0),
        "tri20" => prism_at(o, ob, -1.0, 1.0, tri(0.1, 20.0), 10.0),
        "tri130" => prism_at(o, ob, -1.0, 1.0, tri(0.05, 130.0), 10.0),
        "cap" => prism_at(Point3::new(0.05, 0.47, 2.0), Vec3::new(0.2, 1.0, 0.7), -0.0, 1.0, tri(0.3, 50.0), 15.0),
        "s3" => prism_at(Point3::new(1.8, 0.0, 0.0), Vec3::unit_x(), 0.0, 12.0, sq(6.0), 0.0),
        "o1" | "o2" | "off3" => {
            let (y, a) = match case.as_str() { "o1" => (0.1, 20.0f64), "o2" => (0.0, 70.0), _ => (0.2, 3.0) };
            let n = Vec3::new(a.to_radians().sin(), a.to_radians().cos(), 0.0);
            prism_at(Point3::new(0.0, y, 0.0), n, 0.0, 12.0, sq(6.0), 0.0)
        }
        "halfrod" => prism_loop(o, ob, -1.0, 1.0, bulge_loop(vec![(Point2::new(-0.04, 0.0), 1.0), (Point2::new(0.04, 0.0), 0.0)]), 25.0),
        c => panic!("{c}"),
    };
    let b = finished("bar", b, Tol::witness());
    for op in std::env::var("OPS").unwrap_or("sub".into()).split(",") {
        let r = match op {
            "sub" => topo::subtract(&d, &b, Tol::witness()),
            "meet" => topo::intersect(&d, &b, Tol::witness()),
            "rsub" => topo::subtract(&b, &d, Tol::witness()),
            _ => topo::union(&d, &b, Tol::witness()),
        };
        let body = r.unwrap_or_else(|e| panic!("{op}: {e:?}"));
        let _ = &body;
        ask(op, body.body().unwrap().body.clone());
    }
}
fn ask(op: &str, body: AtRestBody<f64>) {
    let band = Band::linear(Tol::witness()).unwrap();
    let b: &Body<f64> = &body;
    let g = body.geometric();
    let fs: Vec<_> = b.faces().map(|(k, f)| (k, f)).collect();
    println!("== {op}: {} faces", fs.len());
    if std::env::var_os("PAIRS").is_some() {
        for i in 0..fs.len() { for j in i..fs.len() {
            let c = std::time::Instant::now();
            let r = embedded(&g, vec![fs[i].0, fs[j].0], band, budgets());
            let v = format!("{:?}", r.verdict);
            println!("{op} {:?} {:?}: {:?}", fs[i].0, fs[j].0, c.elapsed());
            println!("   {} {:?}", &v[..v.len().min(300)], r.receipt);
        } }
        return;
    }
    let all = fs.iter().map(|x| x.0).collect();
    let t = std::time::Instant::now();
    let r = embedded(&g, all, band, budgets());
    println!("{op} whole: {:?} {:?} {:?}", r.verdict, r.receipt, t.elapsed());
}
fn budgets() -> Budgets {
    Budgets { max_cell_depth: 40, max_cell_pairs: 65536 }
}

pub fn framed_bar(o: Point3<f64>, d: geom_core::Vec3<f64>, t0: f64, t1: f64, w: f64) -> Body<f64> {
    use geom_core::{Affine3, Mat3, Vec3};
    let d = d.normalize();
    let u = d.cross(Vec3::new(0.0, 1.0, 0.0)).normalize();
    let v = d.cross(u);
    let h = w / 2.0;
    let lp = ProfileLoop::polygon([
        Point2::new(-h, -h),
        Point2::new(h, -h),
        Point2::new(h, h),
        Point2::new(-h, h),
    ]);
    let start = o + d * t0;
    let plane = profile::SketchPlane::from_frame(geom_core::test_support::rigid(
        &Affine3::from_parts(Mat3::from_cols(u, v, d), start - Point3::origin()),
        geom_core::Tol::witness(),
    ));
    let vp = profile::Profile::new(plane, vec![lp])
        .validate(Tol::witness())
        .expect("the framed bar's profile validates");
    sweep::extrude(
        &vp,
        sweep::Extrusion::Distance {
            depth: t1 - t0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the framed bar extrudes")
    .body
    .into_body()
}

fn prism_at(o: Point3<f64>, d: Vec3<f64>, t0: f64, t1: f64, pts: Vec<(f64, f64)>, roll: f64) -> Body<f64> {
    let lp = ProfileLoop::polygon(pts.into_iter().map(|(x, y)| Point2::new(x, y)).collect::<Vec<_>>());
    prism_loop(o, d, t0, t1, lp, roll)
}
fn prism_loop(o: Point3<f64>, d: Vec3<f64>, t0: f64, t1: f64, lp: ProfileLoop<f64>, roll: f64) -> Body<f64> {
    use geom_core::{Affine3, Mat3, Vec3};
    let d = d.normalize();
    let u0 = d.cross(Vec3::new(0.0, 1.0, 0.0)).normalize();
    let v0 = d.cross(u0);
    let (c, s) = (roll.to_radians().cos(), roll.to_radians().sin());
    let u = u0 * c + v0 * s;
    let v = d.cross(u);
    let start = o + d * t0;
    let plane = profile::SketchPlane::from_frame(geom_core::test_support::rigid(
        &Affine3::from_parts(Mat3::from_cols(u, v, d), start - Point3::origin()), Tol::witness()));
    let vp = profile::Profile::new(plane, vec![lp]).validate(Tol::witness()).unwrap();
    sweep::extrude(&vp, sweep::Extrusion::Distance { depth: t1 - t0, side: ExtrudeSide::Along }, Tol::witness())
        .unwrap().body.into_body()
}
