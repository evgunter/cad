//! MEASUREMENT ONLY: the notched half rod through the door.
#![allow(dead_code, unused_imports)]
use geom_core::{Band, Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Real, Tol};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Side};
use topo::{Body, LeafBody as _};

trait Scalar:
    Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>>
{
}
impl<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>>
    Scalar for T
{
}
fn tol() -> Tol {
    Tol::witness()
}
fn band() -> Band {
    Band::linear(tol()).unwrap()
}
fn embedding<T: Scalar + geom_core::Certifies>(body: &Body<T>) -> topo::clearance::EmbeddingReport {
    let side = Side { body, faces: body.faces().map(|(k, _)| k).collect() };
    topo::clearance::embedded(&side, band(), Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 })
}
fn moved<T: Scalar>(b: &topo::AtRestBody<T>, m: &geom_core::Affine3<f64>) -> topo::AtRestBody<T> {
    let rigid = geom_core::test_support::rigid(m, tol()).map_scalar(T::from_f64);
    sweep::test_support::finished("moved", topo::transform_rigid(b, &rigid).unwrap(), tol())
}
fn mirrored<T: Scalar>(b: &topo::AtRestBody<T>) -> topo::AtRestBody<T> {
    let at = T::from_f64;
    let reflection = topo::Reflection::across(
        Point3::new(at(0.1), at(-0.2), at(0.4)),
        geom_core::Vec3::new(at(1.0), at(2.0), at(3.0)),
        tol(),
    )
    .unwrap();
    sweep::test_support::finished("mirror", topo::mirror_body(b, &reflection).unwrap(), tol())
}
fn built<T: topo::AtRestPolicy<Finished = topo::AtRestBody<T>> + Real>(
    r: Result<topo::BooleanResult<T>, topo::BooleanError>,
) -> topo::AtRestBody<T> {
    match r {
        Ok(topo::BooleanResult::Body(b)) => b.body,
        other => panic!("the op builds: {other:?}"),
    }
}
fn generic_turn() -> geom_core::Affine3<f64> {
    geom_core::Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        geom_core::Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
        0.7,
    )
}
fn notched_half_rod<T: Scalar>(s: f64) -> topo::AtRestBody<T> {
    use sweep::test_support::{brick, finished, prism_at};
    let at = T::from_f64;
    let half = finished(
        "the half rod",
        prism_at(
            vec![(Point2::new(T::zero(), at(s)), T::one()), (Point2::new(T::zero(), at(-s)), T::zero())],
            T::zero(),
            at(2.0 * s),
            tol(),
        ),
        tol(),
    );
    let notch = finished("the notch", brick::<T>((-2.0 * s, s), (0.5 * s, 2.0 * s), (s, 3.0 * s), tol()), tol());
    built(topo::subtract(&half, &notch, tol()))
}
fn stepped_rod<T: Scalar>(s: f64) -> topo::AtRestBody<T> {
    use sweep::test_support::{finished, prism_at};
    let at = T::from_f64;
    let rod = finished(
        "the rod",
        prism_at(
            vec![(Point2::new(at(-s), T::zero()), T::one()), (Point2::new(at(s), T::zero()), T::one())],
            T::zero(),
            at(s),
            tol(),
        ),
        tol(),
    );
    let half = finished(
        "the half rod",
        prism_at(
            vec![(Point2::new(T::zero(), at(s)), T::one()), (Point2::new(T::zero(), at(-s)), T::zero())],
            at(0.5 * s),
            at(s),
            tol(),
        ),
        tol(),
    );
    built(topo::union(&rod, &half, tol()))
}
#[test]
fn tmp_notched_half_rod_probe() {
    let only = std::env::var("PROBE_POSE").ok();
    let far = geom_core::Affine3::translation(geom_core::Vec3::new(60.0, -80.0, 0.0));
    type Pair = (topo::AtRestBody<f64>, topo::AtRestBody<Interval>);
    let which = std::env::var("PROBE_BODY").unwrap_or_default();
    let body = move |s: f64| -> Pair {
        if which == "stepped" { (stepped_rod(s), stepped_rod(s)) } else { (notched_half_rod(s), notched_half_rod(s)) }
    };
    let poses: Vec<(&str, Box<dyn Fn() -> Pair>)> = vec![
        ("as-built-generic", Box::new(move || body(1.0))),
        ("as-built", Box::new(|| (notched_half_rod(1.0), notched_half_rod(1.0)))),
        ("turned", Box::new(|| (moved(&notched_half_rod(1.0), &generic_turn()), moved(&notched_half_rod(1.0), &generic_turn())))),
        ("far", Box::new(move || (moved(&notched_half_rod(1.0), &far), moved(&notched_half_rod(1.0), &far)))),
        ("mirrored", Box::new(|| (mirrored(&notched_half_rod(1.0)), mirrored(&notched_half_rod(1.0))))),
        ("non-dyadic", Box::new(|| (notched_half_rod(1.1), notched_half_rod(1.1)))),
    ];
    for (what, make) in poses {
        if only.as_deref().is_some_and(|o| o != what) {
            continue;
        }
        let (f, i) = make();
        let (f, i) = (f.into_body(), i.into_body());
        println!("PROBE {what} f64: {:?}", embedding(&f));
        println!("PROBE {what} Interval: {:?}", embedding(&i));
    }
}

fn wrect<T: Scalar>(r0: f64, r1: f64, y0: f64, y1: f64) -> Vec<(Point2<T>, T)> {
    let at = T::from_f64;
    vec![
        (Point2::new(at(r0), at(y0)), T::zero()),
        (Point2::new(at(r1), at(y0)), T::zero()),
        (Point2::new(at(r1), at(y1)), T::zero()),
        (Point2::new(at(r0), at(y1)), T::zero()),
    ]
}
fn wcollar<T: Scalar>() -> topo::AtRestBody<T> {
    sweep::test_support::finished(
        "c",
        sweep::test_support::revolved_about_y_at(wrect::<T>(0.5, 1.5, 1.0, 2.0), sweep::Revolution::Full, tol()),
        tol(),
    )
}
fn wwedge<T: Scalar>(r: (f64, f64), y: (f64, f64), angle: f64) -> topo::AtRestBody<T> {
    sweep::test_support::finished(
        "w",
        sweep::test_support::revolved_about_y_at(wrect::<T>(r.0, r.1, y.0, y.1), sweep::Revolution::Partial(T::from_f64(angle)), tol()),
        tol(),
    )
}
fn wop<T: Scalar>(op: usize, r: (f64, f64), y: (f64, f64), angle: f64) -> topo::AtRestBody<T> {
    let (c, w) = (wcollar::<T>(), wwedge::<T>(r, y, angle));
    built(match op {
        0 => topo::union(&c, &w, tol()),
        1 => topo::intersect(&c, &w, tol()),
        2 => topo::subtract(&c, &w, tol()),
        _ => topo::subtract(&w, &c, tol()),
    })
}
#[test]
fn tmp_wedge_matrix_probe() {
    use core::f64::consts::PI;
    for r in [(0.3, 0.9), (0.2, 0.7), (0.4, 1.2), (0.3, 1.8)] {
        for y in [(1.2, 1.8), (0.5, 1.5), (1.5, 2.5), (0.5, 2.5)] {
            for angle in [PI / 2.0, 1.0, 4.0] {
                for op in 0..4 {
                    let b = wop::<f64>(op, r, y, angle).into_body();
                    let v = embedding(&b).verdict;
                    if !matches!(v, topo::clearance::Embedding::Embedded) {
                        println!("WEDGE r{r:?} y{y:?} a{angle:.3} op{op}: {v:?}");
                    }
                }
            }
        }
    }
}
#[test]
fn tmp_wedge_poses_probe() {
    use core::f64::consts::PI;
    let far = geom_core::Affine3::translation(geom_core::Vec3::new(60.0, -80.0, 0.0));
    let k = |s: f64| (wop::<f64>(0, (0.3 * s, 0.9 * s), (0.5 * s, 1.5 * s), PI / 2.0), wop::<Interval>(0, (0.3 * s, 0.9 * s), (0.5 * s, 1.5 * s), PI / 2.0));
    let poses: Vec<(&str, Box<dyn Fn() -> (topo::AtRestBody<f64>, topo::AtRestBody<Interval>)>)> = vec![
        ("as-built", Box::new(move || k(1.0))),
        ("turned", Box::new(move || { let (a, b) = k(1.0); (moved(&a, &generic_turn()), moved(&b, &generic_turn())) })),
        ("far", Box::new(move || { let (a, b) = k(1.0); (moved(&a, &far), moved(&b, &far)) })),
        ("mirrored", Box::new(move || { let (a, b) = k(1.0); (mirrored(&a), mirrored(&b)) })),
        ("non-dyadic", Box::new(move || k(1.1))),
    ];
    for (what, make) in poses {
        let s = std::time::Instant::now();
        let (f, i) = make();
        let (f, i) = (f.into_body(), i.into_body());
        println!("WPOSE {what} f64 {:?} | Interval {:?} | {:?}", embedding(&f).verdict, embedding(&i).verdict, s.elapsed());
    }
}
