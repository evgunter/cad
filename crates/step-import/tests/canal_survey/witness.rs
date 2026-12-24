//! The two witnesses, at f64 and at Interval.
use geom::Curve3;
use geom_brep::{EdgeDescription, FaceSense};
use geom_core::{Arc2, Bounds, Decide, Interval, Point2, Point3, Real, Tol};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use std::time::Instant;
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestPolicy, Body, EdgeKey};

pub fn tol() -> Tol {
    Tol::witness()
}

/// A one-segment circle rod of radius `r` about `plane`'s normal, `h` long.
pub fn rod<T: Decide + AtRestPolicy + Bounds>(
    plane: SketchPlane<T>,
    r: f64,
    h: f64,
) -> T::Finished {
    let f = T::from_f64;
    let circle = RawLoop::new([(
        Point2::new(f(r), f(0.0)),
        Segment::Arc(Arc2 {
            centre: Point2::new(f(0.0), f(0.0)),
            radius: f(r),
            sweep: T::pi() * f(2.0),
        }),
    )]);
    let profile = Profile::new(plane, vec![circle]).validate(tol()).unwrap();
    let body = extrude(
        &profile,
        Extrusion::Distance {
            depth: f(h),
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .unwrap()
    .body;
    let leaf: T::Leaf = body;
    let taken = topo::take::<T>(&std::sync::Arc::new(leaf), tol()).unwrap();
    T::Finished::clone(&taken)
}

pub fn kind(s: &geom::Surface<impl Real>) -> String {
    format!("{:?}", s.kind())
}

pub fn carrier_name<T: Real>(c: &Curve3<T>) -> String {
    match c {
        Curve3::Line(_) => "Line".into(),
        Curve3::Circle(_) => "Circle".into(),
        Curve3::Ellipse(_) => "Ellipse".into(),
        Curve3::Nurbs(n) => format!("Nurbs(deg {}, {} cp)", n.degree(), n.control().len()),
        other => format!("{other:?}").chars().take(70).collect(),
    }
}

pub fn faces_of<T: Real>(b: &Body<T>, e: EdgeKey) -> Vec<topo::FaceKey> {
    let edge = b.get_edge(e).unwrap();
    [edge.he_plus, edge.he_minus]
        .into_iter()
        .map(|h| {
            b.get_loop(b.get_half_edge(h).unwrap().parent_loop)
                .unwrap()
                .face
        })
        .collect()
}

pub fn describe_name<T: Real>(d: &EdgeDescription<T>) -> String {
    let s = match d {
        EdgeDescription::Intersection { selector, .. } => match selector {
            geom_brep::CurveSelector::Witness(_) => "Intersection/Witness",
            geom_brep::CurveSelector::Structural(_) => "Intersection/Structural",
        },
        EdgeDescription::TangentIntersection { .. } => "TangentIntersection",
        EdgeDescription::OnPair { .. } => "OnPair",
        EdgeDescription::Chart(c) => {
            return format!("Chart(wrap={})", c.wrap);
        }
        EdgeDescription::Scaffold(_) => "Scaffold",
    };
    s.into()
}

pub fn pcurve_name<T: Real>(p: &geom_brep::Pcurve<T>) -> String {
    format!("{p:?}")
        .split(['(', ' ', '{'])
        .next()
        .unwrap()
        .into()
}

pub fn dump<T: Real>(what: &str, b: &Body<T>) {
    println!(
        "[{what}] faces {} edges {} vertices {} loops {}",
        b.faces().count(),
        b.edges().count(),
        b.vertices().count(),
        b.loops().count()
    );
    for (e, edge) in b.edges() {
        let kinds: Vec<String> = faces_of(b, e)
            .iter()
            .map(|f| kind(b.face_surface(*f).unwrap()))
            .collect();
        let (v0, v1) = b.edge_vertices(e).unwrap();
        let c = b
            .get_curve_geom(edge.curve)
            .and_then(topo::CurveGeom::certified);
        let (d, k, iv) = c.map_or(("?".into(), "?".into(), String::new()), |c| {
            (
                describe_name(c.description()),
                carrier_name(c.carrier()),
                format!("{:?}", c.params()),
            )
        });
        let rows: Vec<String> = [edge.he_plus, edge.he_minus]
            .iter()
            .map(|h| b.pcurve(*h).map_or("-".into(), |r| pcurve_name(r.pcurve())))
            .collect();
        println!(
            "  {e:?} {} | {k} | {d} | closed={} | rows {rows:?} | t {iv}",
            kinds.join("x"),
            v0 == v1
        );
    }
}

pub fn cyl_cyl<T: Real>(b: &Body<T>) -> Vec<EdgeKey> {
    b.edges()
        .filter(|(e, _)| {
            let f = faces_of(b, *e);
            let s = |i: usize| b.get_face(f[i]).unwrap().surface;
            s(0) != s(1)
                && f.iter()
                    .all(|f| kind(b.face_surface(*f).unwrap()) == "Cylinder")
        })
        .map(|(e, _)| e)
        .collect()
}

pub fn tee<T: Decide + AtRestPolicy + Bounds>() -> Result<topo::BooleanResult<T>, topo::BooleanError>
{
    let f = T::from_f64;
    let run = rod::<T>(
        SketchPlane::xy_at(Point3::new(f(0.0), f(0.0), f(-0.040))),
        0.010,
        0.080,
    );
    let branch = rod::<T>(SketchPlane::yz(), 0.006, 0.040);
    topo::union(&run, &branch, tol())
}

pub fn shaft<T: Decide + AtRestPolicy + Bounds>()
-> Result<topo::BooleanResult<T>, topo::BooleanError> {
    let f = T::from_f64;
    let run = rod::<T>(
        SketchPlane::xy_at(Point3::new(f(0.0), f(0.0), f(-0.040))),
        0.010,
        0.080,
    );
    let yz = SketchPlane::<T>::yz();
    let back = geom_core::RigidMotion::translation(geom_core::Vec3::new(f(-0.020), f(0.0), f(0.0)))
        .unwrap();
    let hole = topo::transform_rigid(&*rod::<T>(yz, 0.003, 0.040), &back).unwrap();
    let hole = topo::test_support::finished("hole", hole, tol());
    topo::subtract(&run, &hole, tol())
}

fn report<T: Decide + AtRestPolicy + Bounds>(
    what: &str,
    make: fn() -> Result<topo::BooleanResult<T>, topo::BooleanError>,
) -> Option<T::Finished> {
    let t = Instant::now();
    let r = make();
    let dt = t.elapsed();
    match r {
        Err(e) => {
            println!("[{what}] REFUSED after {dt:?}: {e:?}");
            None
        }
        Ok(r) => {
            println!("[{what}] builds in {dt:?}");
            Some(r.body().unwrap().body.clone())
        }
    }
}

fn blend(what: &str, b: &topo::AtRestBody<f64>, meets: &[EdgeKey], size: f64, fillet: bool) {
    let t = Instant::now();
    let r = if fillet {
        sweep::blend::fillet_edges(b, meets, size, tol()).map(|_| ())
    } else {
        sweep::chamfer::chamfer_edges(b, meets, size, tol()).map(|_| ())
    };
    println!(
        "[{what}] {} edge(s): {:?} in {:?}",
        meets.len(),
        r.as_ref()
            .map_err(|e| (e.to_string(), format!("{:?}", e.error))),
        t.elapsed()
    );
}

#[test]
fn witness_tee_f64() {
    let Some(b) = report::<f64>("tee f64", tee) else {
        return;
    };
    dump("tee f64", &b);
    let all: Vec<EdgeKey> = b.edges().map(|(e, _)| e).collect();
    blend("tee, every edge, 1 mm", &b, &all, 0.001, true);
    let seam = cyl_cyl(&b);
    blend("tee, seam only, 1 mm", &b, &seam, 0.001, true);
    blend("tee, seam only, chamfer 1 mm", &b, &seam, 0.001, false);
}

#[test]
fn witness_shaft_f64() {
    let Some(b) = report::<f64>("shaft f64", shaft) else {
        return;
    };
    dump("shaft f64", &b);
    let rims = cyl_cyl(&b);
    blend("shaft, two rims, chamfer 0.5 mm", &b, &rims, 0.0005, false);
    blend("shaft, two rims, fillet 0.5 mm", &b, &rims, 0.0005, true);
    blend(
        "shaft, one rim, chamfer 0.5 mm",
        &b,
        &rims[..1],
        0.0005,
        false,
    );
}

#[test]
fn witness_tee_interval() {
    if let Some(b) = report::<Interval>("tee Interval", tee) {
        println!("faces {}", b.faces().count());
    }
}

#[test]
fn witness_shaft_interval() {
    if let Some(b) = report::<Interval>("shaft Interval", shaft) {
        println!("faces {}", b.faces().count());
    }
}

const _: FaceSense = FaceSense::ALONG;
