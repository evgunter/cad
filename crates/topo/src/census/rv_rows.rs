//! Review probe rows (not for merge): the point/span reading at its boundary.
#![allow(clippy::all, clippy::pedantic, missing_docs)]
use geom_core::{Band, Decide, Point3, Tol, Vec3};

use super::{Meeting, edges_meet_at_a_point, ee_meeting, segment};
use crate::EdgeCurveSpec;
use crate::body::Body;
use crate::construction::MevSite;
use crate::entity::EdgeKey;

fn arm<T: Decide>(a: [[f64; 3]; 2], b: [[f64; 3]; 2], band: Band) -> String {
    let p = |c: [f64; 3]| Point3::<T>::new(T::from_f64(c[0]), T::from_f64(c[1]), T::from_f64(c[2]));
    let (sa, sb) = (segment((p(a[0]), p(a[1]))), segment((p(b[0]), p(b[1]))));
    let mut errors = Vec::new();
    match ee_meeting(&sa, &sb, band, &mut errors) {
        Some(Some(Meeting::Cross(_))) => "POINT".into(),
        Some(Some(Meeting::Overlap(..))) => "SPAN".into(),
        Some(None) => "none".into(),
        None => format!(
            "ESCALATED[{}]",
            errors
                .iter()
                .map(|e| match e {
                    crate::ValidationError::CensusEscalated { cause } => format!("{:?}", cause.predicate),
                    other => format!("{other:?}"),
                })
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}

#[test]
fn rv_line_rows() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = tol.eps();
    println!("eps={eps:e} zero={:e} escalate={:e}", band.zero(), band.escalate());
    let both = |what: &str, a: [[f64; 3]; 2], b: [[f64; 3]; 2]| {
        let rows = [
            arm::<f64>(a, b, band),
            arm::<f64>(b, a, band),
            arm::<geom_core::Interval>(a, b, band),
            arm::<geom_core::Interval>(b, a, band),
        ];
        println!("LINE {what:<44} f64(a,b)={} f64(b,a)={} iv(a,b)={} iv(b,a)={}", rows[0], rows[1], rows[2], rows[3]);
    };
    // Unit edges crossing at their midpoints at angle th.
    for th in [1e-1, 1e-3, 1e-6, 1e-7, 3e-8, 1e-8, 5e-9, 2e-9, 1e-9, 5e-10, 1e-10] {
        let (c, s) = (f64::cos(th), f64::sin(th));
        both(
            &format!("unit edges crossing at {th:e} rad"),
            [[-0.5, 0.0, 0.0], [0.5, 0.0, 0.0]],
            [[-0.5 * c, -0.5 * s, 0.0], [0.5 * c, 0.5 * s, 0.0]],
        );
    }
    // Short edges crossing at right angles.
    for len in [1e-3, 1e-6, 1e-7, 3e-8, 1e-8, 3e-9, 1e-9] {
        both(
            &format!("edges {len:e} long crossing at 90deg"),
            [[-len / 2.0, 0.0, 0.0], [len / 2.0, 0.0, 0.0]],
            [[0.0, -len / 2.0, 0.0], [0.0, len / 2.0, 0.0]],
        );
    }
    // A unit edge crossed at right angles by a short one.
    for len in [1e-6, 3e-8, 1e-8, 3e-9, 1e-9] {
        both(
            &format!("unit edge x edge {len:e} long at 90deg"),
            [[-0.5, 0.0, 0.0], [0.5, 0.0, 0.0]],
            [[0.0, -len / 2.0, 0.0], [0.0, len / 2.0, 0.0]],
        );
    }
    // Collinear unit edges overlapping by d.
    for d in [1e-1, 1e-6, 1e-7, 3e-8, 1e-8, 3e-9, 1e-9, 5e-10, 0.0] {
        both(
            &format!("collinear unit edges overlapping {d:e}"),
            [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
            [[1.0 - d, 0.0, 0.0], [2.0 - d, 0.0, 0.0]],
        );
    }
    // Parallel unit edges overlapping half, g apart sideways.
    for g in [0.0, 5e-10, 1e-9, 3e-9, 1e-8, 3e-8, 1e-6] {
        both(
            &format!("parallel edges half over, {g:e} apart"),
            [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
            [[0.5, g, 0.0], [1.5, g, 0.0]],
        );
    }
}

fn lone<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    curve: &geom::Curve3<T>,
    (t0, t1): (f64, f64),
    tol: Tol,
) -> EdgeKey {
    let (t0, t1) = (T::from_f64(t0), T::from_f64(t1));
    let born = body.mvfs(curve.eval(t0), true).unwrap();
    let spec = match curve {
        geom::Curve3::Line(_) => EdgeCurveSpec::line_between(curve.eval(t0), curve.eval(t1)),
        _ => EdgeCurveSpec::arc_of_circle(curve.clone(), t0, t1).unwrap(),
    };
    body.mev(MevSite::Lone { r#loop: born.r#loop }, curve.eval(t1), spec, tol)
        .unwrap()
        .edge
}

fn circle<T: Decide>(c: [f64; 2], r: f64) -> geom::Curve3<T> {
    geom::Curve3::<T>::circle(
        Point3::new(T::from_f64(c[0]), T::from_f64(c[1]), T::zero()),
        Vec3::unit_z(),
        geom_core::Size::fixture(T::from_f64(r)),
        Vec3::unit_x(),
    )
}

fn line<T: Decide>(o: [f64; 2], d: [f64; 2]) -> geom::Curve3<T> {
    geom::Curve3::Line(geom::Line {
        origin: Point3::new(T::from_f64(o[0]), T::from_f64(o[1]), T::zero()),
        dir: geom_core::UnitVec3::squared(Vec3::new(T::from_f64(d[0]), T::from_f64(d[1]), T::zero())),
    })
}

#[derive(Clone, Copy)]
enum C {
    Circle([f64; 2], f64),
    Line([f64; 2], [f64; 2]),
}

fn curved_arm<T: Decide + crate::props::AtRestPolicy + geom::StoresFoot>(
    a: (C, (f64, f64)),
    b: (C, (f64, f64)),
    swap: bool,
) -> String {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut body = Body::<T>::new();
    let mut make = |(c, span): (C, (f64, f64))| {
        let curve = match c {
            C::Circle(o, r) => circle::<T>(o, r),
            C::Line(o, d) => line::<T>(o, d),
        };
        lone(&mut body, &curve, span, tol)
    };
    let (ea, eb) = (make(a), make(b));
    let pair = if swap { (eb, ea) } else { (ea, eb) };
    match edges_meet_at_a_point(&body, pair, band) {
        Ok(Some(_)) => "POINT".into(),
        Ok(None) => {
            let mut errors = Vec::new();
            match super::curved::interiors_meeting(&body, pair.0, pair.1, band, &mut errors) {
                Some(Some(m)) if m.overlap => "SPAN".into(),
                Some(None) => "none".into(),
                other => format!("?{}", other.is_some()),
            }
        }
        Err(crate::ValidationError::CensusEscalated { cause }) => format!("ESCALATED[{:?}]", cause.predicate),
        Err(other) => format!("ERR[{other:?}]"),
    }
}

#[test]
fn rv_curved_rows() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let both = |what: &str, a: (C, (f64, f64)), b: (C, (f64, f64))| {
        println!(
            "CURVE {what:<52} f64(a,b)={} f64(b,a)={} iv(a,b)={} iv(b,a)={}",
            curved_arm::<f64>(a, b, false),
            curved_arm::<f64>(a, b, true),
            curved_arm::<geom_core::Interval>(a, b, false),
            curved_arm::<geom_core::Interval>(a, b, true),
        );
    };
    let unit = (C::Circle([0.0, 0.0], 1.0), (0.3, 2.9));
    // A line tangent to the unit circle at (0, 1), lifted g.
    for g in [0.0, 5e-10, 3e-9, 3e-8, 1e-4] {
        both(
            &format!("line tangent to circle, lifted {g:e}"),
            unit,
            (C::Line([-1.0, 1.0 + g], [1.0, 0.0]), (0.0, 2.3)),
        );
    }
    // A line crossing the circle at (0,1) at angle th.
    for th in [1e-1, 1e-3, 1e-4, 3e-5, 1e-5] {
        let (c, s) = (f64::cos(th), f64::sin(th));
        both(
            &format!("line crossing circle at {th:e} rad"),
            unit,
            (C::Line([-0.2 * c, 1.0 - 0.2 * s], [c, s]), (0.0, 0.4)),
        );
    }
    // Kissing circles, outside and inside.
    both("unit circles kissing outside", (C::Circle([0.0, 0.0], 1.0), (-0.5, 0.5)), (C::Circle([2.0, 0.0], 1.0), (2.6, 3.6)));
    both("half circle kissing inside", (C::Circle([0.0, 0.0], 1.0), (-0.5, 0.5)), (C::Circle([0.5, 0.0], 0.5), (-0.5, 0.5)));
    for k in [1e6, 1e4, 1e3, 1e2, 30.0, 10.0, 3.0, 1.0] {
        // Radius 1 - k*eps, centre k*eps off: touches at (1,0), the radii k*eps apart.
        both(
            &format!("kissing inside, radii {k:e} eps apart"),
            (C::Circle([0.0, 0.0], 1.0), (-0.5, 0.5)),
            (C::Circle([k * eps, 0.0], 1.0 - k * eps), (-0.5, 0.5)),
        );
    }
    // Arcs of one circle running together over an arc w long.
    for w in [1e-1, 1e-4, 1e-6, 1e-7, 3e-8, 1e-8, 3e-9, 1e-9, 5e-10] {
        both(
            &format!("arcs of one circle together over {w:e}"),
            (C::Circle([0.0, 0.0], 1.0), (0.0, 1.0)),
            (C::Circle([0.0, 0.0], 1.0), (1.0 - w, 2.0)),
        );
    }
    // Concentric arcs dr apart.
    for k in [0.5, 1.0, 3.0, 10.0, 30.0] {
        both(
            &format!("concentric arcs {k} eps apart"),
            (C::Circle([0.0, 0.0], 1.0), (0.3, 2.9)),
            (C::Circle([0.0, 0.0], 1.0 + k * eps), (0.5, 3.1)),
        );
    }
}
