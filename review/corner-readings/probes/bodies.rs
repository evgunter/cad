//! review probe: natural bodies, base against head
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Affine3, Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Real, Tol, Vec3};
use profile::{Profile, RawLoop as _, SketchPlane};
use sweep::test_support::{brick, finished, taken};
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::LeafBody as _;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH};
use topo::{AtRestBody, Body, EdgeKey};
fn tol() -> Tol { Tol::witness() }
trait S: Decide + Bounds + CertifiedBounds + Real + geom_core::Certifies + topo::CertifiedPolicy + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>> {}
impl<T: Decide + Bounds + CertifiedBounds + Real + geom_core::Certifies + topo::CertifiedPolicy + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>> S for T {}
fn c<T: S>(x: f64) -> T { T::from_f64(x) }
fn bx<T: S>(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<T> { finished("box", brick::<T>(x, y, z, tol()), tol()) }
fn rod<T: S>(r: f64, phase: f64, l: f64) -> AtRestBody<T> {
    let at = Point2::new(c::<T>(r * phase.cos()), c(r * phase.sin()));
    let lp = profile::ProfileLoop::new([(at, profile::Segment::Arc(geom_core::Arc2 { centre: Point2::new(c(0.0), c(0.0)), radius: c(r), sweep: c(core::f64::consts::TAU) }))]);
    let p = Profile::new(SketchPlane::<T>::xy(), vec![lp]).validate(tol()).unwrap();
    taken::<T>(extrude(&p, Extrusion::Distance { depth: c(l), side: ExtrudeSide::Along, slide: geom_core::Vec2::new(c(0.0), c(0.0)) }, tol()).unwrap().body, tol()).unwrap()
}
fn rev<T: S>(pts: &[(f64, f64, f64)], turn: Option<f64>) -> AtRestBody<T> {
    let lp = profile::test_support::bulge_loop(pts.iter().map(|&(x, y, b)| (Point2::new(c::<T>(x), c(y)), c(b))).collect());
    let p = Profile::new(SketchPlane::<T>::xy(), vec![lp]).validate(tol()).unwrap();
    let axis = RevolveAxis { origin: Point2::new(c(0.0), c(0.0)), dir: geom_core::Vec2::new(c(0.0), c(1.0)) };
    let by = turn.map_or(Revolution::Full, |t| Revolution::Partial(c(t)));
    taken::<T>(revolve(&p, axis, by, tol()).unwrap().body, tol()).unwrap()
}
fn moved<T: S>(b: &AtRestBody<T>, m: &Affine3<f64>) -> AtRestBody<T> {
    finished("moved", topo::transform_rigid(b, &geom_core::test_support::rigid(m, tol()).fixture_at(T::from_f64)).unwrap(), tol())
}
fn spin(a: f64) -> Affine3<f64> { Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.1), Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0), a) }
fn built<T: S>(r: Result<topo::BooleanResult<T>, topo::BooleanError>) -> Result<AtRestBody<T>, String> {
    match r { Ok(topo::BooleanResult::Body(b)) => Ok(b.body), Ok(_) => Err("no body".into()), Err(e) => { let e = format!("{e:?}"); Err(e[..e.len().min(80)].into()) } }
}
fn bodies<T: S>(part: usize, emit: &dyn Fn(String, Result<AtRestBody<T>, String>)) {
    let block = bx::<T>((-1.0, 1.0), (-0.8, 0.9), (0.0, 0.7));
    if part == 0 {
    let drill = moved(&rod::<T>(0.31, 0.0, 3.0), &Affine3::translation(Vec3::new(0.1, 0.05, -1.0)));
    let drill2 = moved(&rod::<T>(0.31, 1.1, 3.0), &Affine3::translation(Vec3::new(0.1, 0.05, -1.0)));
    emit("drilled block".into(), built(topo::subtract(&block, &drill, tol())));
    emit("drilled block, seam 1.1".into(), built(topo::subtract(&block, &drill2, tol())));
    let lean = moved(&drill, &Affine3::rotation_about_axis(Point3::new(0.1, 0.05, 0.3), Vec3::new(0.0, 1.0, 0.0), 0.4));
    emit("block drilled at a lean".into(), built(topo::subtract(&block, &lean, tol())));
    }
    let r1 = rod::<T>(0.5, 0.0, 2.0);
    if part == 1 {
    let across = moved(&moved(&rod::<T>(0.3, 0.3, 3.0), &Affine3::translation(Vec3::new(0.0, 0.0, -1.5))), &Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), core::f64::consts::FRAC_PI_2));
    let across = moved(&across, &Affine3::translation(Vec3::new(0.0, 0.0, 1.0)));
    emit("rod cross-drilled".into(), built(topo::subtract(&r1, &across, tol())));
    emit("rods united".into(), built(topo::union(&r1, &across, tol())));
    }
    if part == 2 {
    for turn in [0.3, 1.0, 2.1] {
        emit(format!("bend {turn}"), Ok(rev::<T>(&[(1.7, 0.0, 1.0), (2.3, 0.0, 1.0)], Some(turn))));
        emit(format!("stepped sector {turn}"), Ok(rev::<T>(&[(0.5, 0.0, 0.0), (1.5, 0.0, 0.0), (1.5, 0.4, 0.0), (1.0, 0.4, 0.2), (0.8, 1.0, 0.0), (0.5, 1.0, 0.0)], Some(turn))));
        let sector = rev::<T>(&[(0.5, 0.0, 0.0), (1.5, 0.0, 0.0), (1.5, 1.0, 0.0), (0.5, 1.0, 0.0)], Some(turn));
        let half = turn / 2.0;
        let bar = moved(&bx::<T>((1.2, 1.8), (0.5, 1.5), (-0.7, 0.0)), &Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), half));
        emit(format!("sector {turn} notched at half its turn"), built(topo::subtract(&sector, &bar, tol())));
        let torus = rev::<T>(&[(1.7, 0.0, 1.0), (2.3, 0.0, 1.0)], Some(turn));
        let bar = moved(&bx::<T>((1.5, 2.5), (0.1, 1.5), (-0.9, 0.0)), &Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), half));
        emit(format!("bend {turn} notched at half its turn"), built(topo::subtract(&torus, &bar, tol())));
    }
    }
    if part == 3 {
    let ring = rev::<T>(&[(0.5, 0.0, 0.0), (1.5, 0.0, 0.0), (1.5, 0.4, 0.0), (1.0, 0.4, 0.2), (0.8, 1.0, 0.0), (0.5, 1.0, 0.0)], None);
    emit("stepped ring".into(), Ok(ring));
    let vertical: Vec<EdgeKey> = block.edges().map(|(k, _)| k).collect();
    for (what, r) in [("block fillet all", 0.12), ("block fillet all small", 0.02)] {
        emit(what.into(), sweep::blend::fillet_edges(&block, &vertical, c::<T>(r), tol()).map(|f| f.body).map_err(|_| "refused".into()));
    }
    emit("block chamfer all".into(), sweep::blend::chamfer_edges(&block, &vertical, c::<T>(0.1), tol()).map(|f| f.body).map_err(|_| "refused".into()));
    let rims: Vec<EdgeKey> = r1.edges().map(|(k, _)| k).collect();
    emit("rod fillet all".into(), sweep::blend::fillet_edges(&r1, &rims, c::<T>(0.1), tol()).map(|f| f.body).map_err(|_| "refused".into()));
    emit("rod chamfer all".into(), sweep::blend::chamfer_edges(&r1, &rims, c::<T>(0.1), tol()).map(|f| f.body).map_err(|_| "refused".into()));
    }
}
fn run<T: S>(scalar: &str, part: usize) {
    bodies::<T>(part, &|name, body| {
        let body = match body { Ok(b) => b, Err(e) => { println!("ZB|{scalar}|{name}|-|not built {e}|0|0"); return } };
        let mut poses: Vec<(&str, Body<T>)> = vec![("as built", body.clone().into_body()), ("turned", moved(&body, &spin(0.7)).into_body()), ("far", moved(&body, &Affine3::translation(Vec3::new(60.0, -80.0, 0.0))).into_body())];
        let mirror = topo::Reflection::across(Point3::new(0.1, -0.2, 0.4).map(T::from_f64), Vec3::new(1.0, 2.0, 3.0).map(T::from_f64), tol()).unwrap();
        if let Ok(m) = topo::mirror_body(&body, &mirror, tol()) { if let Ok(m) = topo::test_support::completed(m, tol()) { poses.push(("mirrored", m)); } }
        for (pose, b) in poses {
            let Ok(of) = topo::geometric(&b, tol()) else { println!("ZB|{scalar}|{name}|{pose}|tier3|0|0"); continue };
            let t = std::time::Instant::now();
            let r = topo::clearance::embedded(&of, b.faces().map(|(k, _)| k).collect(), geom_core::Band::linear(tol()).unwrap(), Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 });
            let v = format!("{:?}", r.verdict);
            println!("ZB|{scalar}|{name}|{pose}|{}|{}|{}", &v[..v.len().min(110)], r.receipt.splits, t.elapsed().as_millis());
        }
    });
}
#[test]
fn zz_bodies_f64_0() { run::<f64>("f64", 0); }
#[test]
fn zz_bodies_f64_1() { run::<f64>("f64", 1); }
#[test]
fn zz_bodies_f64_2() { run::<f64>("f64", 2); }
#[test]
fn zz_bodies_f64_3() { run::<f64>("f64", 3); }
#[test]
fn zz_bodies_interval_0() { run::<Interval>("Interval", 0); }
#[test]
fn zz_bodies_interval_1() { run::<Interval>("Interval", 1); }
#[test]
fn zz_bodies_interval_2() { run::<Interval>("Interval", 2); }
#[test]
fn zz_bodies_interval_3() { run::<Interval>("Interval", 3); }
