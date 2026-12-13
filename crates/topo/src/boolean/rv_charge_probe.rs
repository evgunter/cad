//! Review probe: a bound charged against a spline face answers at a dual
//! as its base build does (`charge_lever` through `ChartLever`).
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]
use super::*;
use geom_core::spline::KnotVector;
use geom_core::{Dual64, DualInterval, Interval, Tol};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn bump() -> geom::Surface<f64> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control: Vec<_> = [(0.0, 1.0), (0.5, 1.2), (1.0, 1.0)]
        .into_iter()
        .flat_map(|(x, z)| [0.0, 1.0].map(|y| Point3::new(x, y, z)))
        .collect();
    geom::Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap(),
    ))
}

fn sector<T: geom_brep::ScalarLanes>(
    lift: &(impl Fn(f64) -> T + Copy),
    (start, end): (Vec3<f64>, Vec3<f64>),
    normal: Vec3<f64>,
    arm: f64,
    n: u64,
    bend: FaceBend<T>,
) -> BoolSector<T> {
    let key = slotmap::KeyData::from_ffi((1 << 32) | n);
    let o = Point3::new(0.0, 0.0, 0.0).map(lift);
    let chord = |d: Vec3<f64>| BoundSupport::Chord {
        base: o,
        far: (Point3::new(0.0, 0.0, 0.0) + d * arm).map(lift),
    };
    BoolSector {
        carried: None,
        he: HalfEdgeKey::from(key),
        start: start.map(lift),
        end: end.map(lift),
        start_reach: chord(start),
        end_reach: chord(end),
        face: FaceKey::from(key),
        at_vertex: StarFace::Tangent(OutwardNormal::from_chart(normal.map(lift), true)),
        arm: geom_core::test_support::fixture_lever(lift(arm)),
        bend,
    }
}

fn charged<T: geom_brep::ScalarLanes>(
    lift: impl Fn(f64) -> T + Copy,
    theta: f64,
) -> Result<SideCode, BooleanError> {
    let surface = bump().map_scalar(geom_core::lift::Stated(lift));
    let at = Point3::new(0.5, 0.5, 1.1).map(lift);
    let lever = ChartLever::new(
        (Operand::B, FaceKey::default()),
        &surface,
        at,
        Some(lift(0.1)),
    )
    .unwrap();
    let face = BoolSector {
        carried: Some(std::sync::Arc::new(BoundCarriers {
            start: None,
            end: None,
            face: Some(surface),
            at,
            arm: Some(lever),
        })),
        ..sector(
            &lift,
            (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
            Vec3::new(0.0, 0.0, 1.0),
            0.1,
            1,
            FaceBend::Fitted,
        )
    };
    let rising = sector(
        &lift,
        (
            Vec3::new(theta.cos(), 0.0, theta.sin()),
            Vec3::new(0.0, -1.0, 0.0),
        ),
        Vec3::new(theta.sin(), 0.0, -theta.cos()),
        0.1,
        2,
        FaceBend::Plane,
    );
    bound_code(&rising, Which::Start, &face, band())
}

/// The charge at `Dual64` is the `f64` build's, and at `Dual<Interval>`
/// the `Interval` build's, over a rise that reads out, one the charge
/// ties, and one that falls.
#[test]
fn rv_a_spline_charge_answers_at_a_dual_as_its_base_build() {
    let b = band();
    let tie = (b.zero() / 0.025).sqrt() / 3.0;
    let tangent = |x: f64| 1e3 * (0.37 - x) * (0.9 + x);
    let pt = |x: f64| Interval::from_bounds(x, x);
    for theta in [0.1, tie, -0.1, 1e-3, 0.0] {
        let at_f64 = charged::<f64>(|x| x, theta);
        let at_dual = charged::<Dual64>(|x| Dual64::new(x, tangent(x)), theta);
        println!("RVCHARGE theta={theta:e} f64={at_f64:?}");
        assert_eq!(
            format!("{at_dual:?}"),
            format!("{at_f64:?}"),
            "theta {theta}"
        );
        let at_i = charged::<Interval>(pt, theta);
        let at_di = charged::<DualInterval>(|x| DualInterval::new(pt(x), pt(tangent(x))), theta);
        println!("RVCHARGE theta={theta:e} interval={at_i:?}");
        assert_eq!(format!("{at_di:?}"), format!("{at_i:?}"), "theta {theta}");
    }
}
