//! MEASUREMENT ONLY (horn-beside-vertex-fix probe): the pipe ∪ bar body
//! in the five poses at both scalars, whole and pair by pair.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{
    Affine3, Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Real, Tol, Vec3,
};
use profile::{Profile, SketchPlane};
use sweep::test_support::{brick, finished};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::LeafBody as _;
use topo::clearance::{Budgets, Embedding};
use topo::{AtRestBody, Body};

fn tol() -> Tol {
    Tol::witness()
}

trait Scalar:
    Decide
    + Bounds
    + CertifiedBounds
    + Real
    + geom_core::Certifies
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>>
{
}
impl<
    T: Decide
        + Bounds
        + CertifiedBounds
        + Real
        + geom_core::Certifies
        + topo::CertifiedPolicy
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
> Scalar for T
{
}

fn pipe<T: Scalar>() -> AtRestBody<T> {
    let lp = profile::circle(Point2::new(T::zero(), T::zero()), T::one(), tol()).unwrap();
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, -2.0).map(T::from_f64));
    let profile = Profile::new(plane, vec![lp.into()])
        .validate(tol())
        .unwrap();
    let body = extrude(
        &profile,
        Extrusion::Distance {
            depth: T::from_f64(4.0),
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .unwrap()
    .body;
    finished("the pipe", body.into_body(), tol())
}

fn bar<T: Scalar>() -> AtRestBody<T> {
    finished(
        "the bar",
        brick::<T>((-3.0, 3.0), (-1.0, 1.0), (-0.3, 0.3), tol()),
        tol(),
    )
}

fn moved<T: Scalar>(b: &AtRestBody<T>, m: &Affine3<f64>) -> AtRestBody<T> {
    let rigid = geom_core::test_support::rigid(m, tol()).map_scalar(T::from_f64);
    finished("moved", topo::transform_rigid(b, &rigid).unwrap(), tol())
}

fn mirrored<T: Scalar>(b: &AtRestBody<T>) -> Body<T> {
    let across = topo::Reflection::across(
        Point3::new(0.1, -0.2, 0.4).map(T::from_f64),
        Vec3::new(1.0, 2.0, 3.0).map(T::from_f64),
        tol(),
    )
    .unwrap();
    topo::test_support::completed(topo::mirror_body(b, &across).unwrap(), tol())
        .expect("the mirror image's rows complete")
}

fn poses<T: Scalar>(body: &AtRestBody<T>) -> Vec<(&'static str, Body<T>)> {
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
        0.7,
    );
    vec![
        ("as built", body.clone().into_body()),
        ("turned", moved(body, &turn).into_body()),
        (
            "a hundred units out",
            moved(body, &Affine3::translation(Vec3::new(60.0, -80.0, 0.0))).into_body(),
        ),
        (
            "non-dyadic",
            moved(body, &Affine3::translation(Vec3::new(0.1, 0.2, 0.3))).into_body(),
        ),
        ("mirrored", mirrored(body)),
    ]
}

fn kind<T: Real>(body: &Body<T>, f: topo::FaceKey) -> &'static str {
    match body.face_surface(f) {
        Ok(geom::Surface::Plane { .. }) => "plane",
        Ok(geom::Surface::Cylinder { .. }) => "cyl",
        _ => "other",
    }
}

fn table<T: Scalar>(scalar: &str, out: &mut String) {
    let budgets = || Budgets {
        max_cell_pairs: 1 << 16,
        ..Budgets::MIN_SEPARATION
    };
    let band = geom_core::Band::linear(tol()).unwrap();
    for (op, a, b) in [
        ("pipe ∪ bar", pipe::<T>(), bar::<T>()),
        ("bar ∪ pipe", bar::<T>(), pipe::<T>()),
    ] {
        let built = match topo::union(&a, &b, tol()) {
            Ok(topo::BooleanResult::Body(o)) => o.body,
            other => {
                out.push_str(&format!("{scalar} {op}: NO BODY {other:?}\n"));
                continue;
            }
        };
        for (pose, body) in poses(&built) {
            let t0 = std::time::Instant::now();
            let of = match topo::geometric(&body, tol()) {
                Ok(of) => of,
                Err(e) => {
                    out.push_str(&format!("{scalar} {op} {pose}: tier 3 {e:?}\n"));
                    continue;
                }
            };
            let faces: Vec<topo::FaceKey> = body.faces().map(|(k, _)| k).collect();
            let whole = topo::clearance::embedded(&of, faces.clone(), band, budgets());
            out.push_str(&format!(
                "{scalar} {op} {pose}: WHOLE {:?} ({:?})\n",
                whole.verdict,
                t0.elapsed()
            ));
            let (mut emb, mut n) = (0, 0);
            for (i, &fa) in faces.iter().enumerate() {
                for &fb in &faces[i + 1..] {
                    n += 1;
                    let got = topo::clearance::embedded(&of, vec![fa, fb], band, budgets());
                    if got.verdict == Embedding::Embedded {
                        emb += 1;
                    } else {
                        out.push_str(&format!(
                            "{scalar} {op} {pose}:   PAIR {fa:?} {} x {fb:?} {}: {:?}\n",
                            kind(&body, fa),
                            kind(&body, fb),
                            got.verdict
                        ));
                    }
                }
            }
            out.push_str(&format!(
                "{scalar} {op} {pose}: {emb} of {n} pairs Embedded ({:?})\n",
                t0.elapsed()
            ));
        }
    }
}

#[test]
fn fix_probe_body_f64() {
    let mut out = String::new();
    table::<f64>("f64", &mut out);
    panic!("FIX BODY\n{out}");
}

#[test]
fn fix_probe_body_interval() {
    let mut out = String::new();
    table::<Interval>("Interval", &mut out);
    panic!("FIX BODY\n{out}");
}
