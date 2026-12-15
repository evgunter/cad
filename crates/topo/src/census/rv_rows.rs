//! Review probe rows (not for merge): the one edge-pair reading at its boundary.
#![allow(clippy::all, clippy::pedantic, missing_docs)]
use geom_core::{Band, Decide, Point3, Tol, Vec3};

use super::{EdgesMeeting, EdgesUnread, Meeting, edges_meet, ee_meeting, segment, snapshot};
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
        Some(Some(Meeting::Overlap(..))) => "ALONG".into(),
        Some(None) => "none".into(),
        None => "ESC".into(),
    }
}

fn lone<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    curve: &geom::Curve3<T>,
    (t0, t1): (f64, f64),
    tol: Tol,
) -> Result<EdgeKey, String> {
    let (t0, t1) = (T::from_f64(t0), T::from_f64(t1));
    let born = body.mvfs(curve.eval(t0), true).map_err(|e| format!("{e:?}"))?;
    let spec = match curve {
        geom::Curve3::Line(_) => EdgeCurveSpec::line_between(curve.eval(t0), curve.eval(t1)),
        _ => EdgeCurveSpec::arc_of_circle(curve.clone(), t0, t1).ok_or("no arc")?,
    };
    body.mev(MevSite::Lone { r#loop: born.r#loop }, curve.eval(t1), spec, tol)
        .map(|m| m.edge)
        .map_err(|e| format!("{e:?}").chars().take(40).collect())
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

/// The reading of the pair (a, b), `a` born first unless `b_first`, asked
/// as (a, b) unless `swap`.
fn reading<T: Decide + crate::props::AtRestPolicy + geom::StoresFoot>(
    a: (C, (f64, f64)),
    b: (C, (f64, f64)),
    b_first: bool,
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
    let (ea, eb) = if b_first {
        let eb = make(b);
        (make(a), eb)
    } else {
        (make(a), make(b))
    };
    let (ea, eb) = match (ea, eb) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(e), _) | (_, Err(e)) => return format!("NOBODY[{e}]"),
    };
    let pair = if swap { (eb, ea) } else { (ea, eb) };
    match edges_meet(&body, &snapshot(&body), pair, band) {
        Ok(read) => match read.meeting {
            EdgesMeeting::Nowhere => "none".into(),
            EdgesMeeting::Along(_) => "ALONG".into(),
            EdgesMeeting::Point(_) => "POINT".into(),
        },
        Err(EdgesUnread::NotOne) => "NOTONE".into(),
        Err(EdgesUnread::Finding(crate::ValidationError::CensusEscalated { .. })) => "ESC".into(),
        Err(EdgesUnread::Finding(other)) => format!("ERR[{}]", format!("{other:?}").chars().take(60).collect::<String>()),
    }
}

fn four(what: &str, a: (C, (f64, f64)), b: (C, (f64, f64))) {
    use geom_core::Interval as I;
    // a born first: asked (a,b), (b,a); b born first: asked (a,b), (b,a).
    let f = [
        reading::<f64>(a, b, false, false),
        reading::<f64>(a, b, false, true),
        reading::<f64>(a, b, true, false),
        reading::<f64>(a, b, true, true),
    ];
    let i = [
        reading::<I>(a, b, false, false),
        reading::<I>(a, b, false, true),
        reading::<I>(a, b, true, false),
        reading::<I>(a, b, true, true),
    ];
    let flag = if f[0] != f[1] || f[2] != f[3] || i[0] != i[1] || i[2] != i[3] {
        " ASK-ORDER-DIFFERS"
    } else if f[0] != f[2] || i[0] != i[2] {
        " BIRTH-ORDER-DIFFERS"
    } else if f[0] != i[0] || f[2] != i[2] {
        " LANES-DIFFER"
    } else {
        ""
    };
    println!(
        "ROW {what:<50} f64 a-first={}/{} b-first={}/{} | iv a-first={}/{} b-first={}/{}{flag}",
        f[0], f[1], f[2], f[3], i[0], i[1], i[2], i[3]
    );
}

fn seg(a: [f64; 2], b: [f64; 2]) -> (C, (f64, f64)) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
    (C::Line(a, [d[0] / len, d[1] / len]), (0.0, len))
}

#[test]
fn rv_line_rows() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = tol.eps();
    println!("eps={eps:e} zero={:e} escalate={:e}", band.zero(), band.escalate());
    let both = |what: &str, a: [[f64; 2]; 2], b: [[f64; 2]; 2]| {
        let z = |p: [[f64; 2]; 2]| [[p[0][0], p[0][1], 0.0], [p[1][0], p[1][1], 0.0]];
        println!(
            "LANE {what:<50} f64(a,b)={} f64(b,a)={} iv(a,b)={} iv(b,a)={}",
            arm::<f64>(z(a), z(b), band),
            arm::<f64>(z(b), z(a), band),
            arm::<geom_core::Interval>(z(a), z(b), band),
            arm::<geom_core::Interval>(z(b), z(a), band)
        );
        four(what, seg(a[0], a[1]), seg(b[0], b[1]));
    };
    for th in [1e-1, 1e-3, 1e-6, 1e-7, 3e-8, 1e-8, 5e-9, 2e-9, 1e-9, 5e-10, 1e-10] {
        let (c, s) = (f64::cos(th), f64::sin(th));
        both(&format!("unit edges crossing at {th:e} rad"), [[-0.5, 0.0], [0.5, 0.0]], [[-0.5 * c, -0.5 * s], [0.5 * c, 0.5 * s]]);
    }
    for k in [1e6, 1e3, 100.0, 30.0, 10.0, 6.0, 4.0, 3.0, 2.0, 1.0] {
        let len = k * eps;
        both(&format!("edges {k} eps long crossing at 90deg"), [[-len / 2.0, 0.0], [len / 2.0, 0.0]], [[0.0, -len / 2.0], [0.0, len / 2.0]]);
    }
    for k in [1e3, 100.0, 30.0, 20.0, 10.0, 8.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0] {
        let len = k * eps;
        both(&format!("unit edge x edge {k} eps long at 90deg"), [[-0.5, 0.0], [0.5, 0.0]], [[0.0, -len / 2.0], [0.0, len / 2.0]]);
    }
    // A unit edge crossed by a short edge whose near end is h off the unit edge's line.
    for k in [100.0, 10.0, 3.0, 2.0, 1.0, 0.5] {
        let h = k * eps;
        both(&format!("unit edge x 1e-3 edge poking {k} eps through"), [[-0.5, 0.0], [0.5, 0.0]], [[0.0, -h], [0.0, 1e-3]]);
    }
    for k in [1e8, 1e3, 100.0, 30.0, 10.0, 3.0, 1.0, 0.5, 0.0] {
        let d = k * eps;
        both(&format!("collinear unit edges overlapping {k} eps"), [[0.0, 0.0], [1.0, 0.0]], [[1.0 - d, 0.0], [2.0 - d, 0.0]]);
    }
    for k in [0.0, 0.5, 1.0, 2.0, 3.0, 10.0, 30.0, 1e3] {
        let g = k * eps;
        both(&format!("parallel edges half over, {k} eps apart"), [[0.0, 0.0], [1.0, 0.0]], [[0.5, g], [1.5, g]]);
    }
}

#[test]
fn rv_curved_rows() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let unit = (C::Circle([0.0, 0.0], 1.0), (0.3, 2.9));
    // A line tangent to the unit circle at (0, 1), lifted g (negative: a secant).
    for k in [1e5, 30.0, 3.0, 1.0, 0.5, 0.0, -0.5, -1.0, -2.0, -3.0, -10.0, -30.0, -1e3, -1e5] {
        let g = k * eps;
        four(&format!("line tangent to circle, lifted {k} eps"), unit, (C::Line([-1.0, 1.0 + g], [1.0, 0.0]), (0.0, 2.3)));
    }
    for th in [1e-1, 1e-3, 1e-4, 3e-5, 1e-5] {
        let (c, s) = (f64::cos(th), f64::sin(th));
        four(&format!("line crossing circle at {th:e} rad"), unit, (C::Line([-0.2 * c, 1.0 - 0.2 * s], [c, s]), (0.0, 0.4)));
    }
    four("unit circles kissing outside", (C::Circle([0.0, 0.0], 1.0), (-0.5, 0.5)), (C::Circle([2.0, 0.0], 1.0), (2.6, 3.6)));
    four("half circle kissing inside", (C::Circle([0.0, 0.0], 1.0), (-0.5, 0.5)), (C::Circle([0.5, 0.0], 0.5), (-0.5, 0.5)));
    for k in [1e6, 1e4, 1e3, 1e2, 30.0, 10.0, 3.0, 1.0] {
        four(&format!("kissing inside, radii {k:e} eps apart"), (C::Circle([0.0, 0.0], 1.0), (-0.5, 0.5)), (C::Circle([k * eps, 0.0], 1.0 - k * eps), (-0.5, 0.5)));
    }
    // Circles overlapping by k eps at the kiss: two crossings sqrt(k eps) apart.
    for k in [-3.0, -1.0, 0.5, 1.0, 3.0, 10.0, 1e3, 1e6] {
        four(&format!("unit circles pushed {k:e} eps into each other"), (C::Circle([0.0, 0.0], 1.0), (-0.5, 0.5)), (C::Circle([2.0 - k * eps, 0.0], 1.0), (2.6, 3.6)));
    }
    for w in [1e-1, 1e-4, 1e-6, 1e-7, 3e-8, 1e-8, 3e-9, 1e-9, 5e-10] {
        four(&format!("arcs of one circle together over {w:e}"), (C::Circle([0.0, 0.0], 1.0), (0.0, 1.0)), (C::Circle([0.0, 0.0], 1.0), (1.0 - w, 2.0)));
    }
    for k in [0.5, 1.0, 3.0, 10.0, 30.0] {
        four(&format!("concentric arcs {k} eps apart"), (C::Circle([0.0, 0.0], 1.0), (0.3, 2.9)), (C::Circle([0.0, 0.0], 1.0 + k * eps), (0.5, 3.1)));
    }
    // Two meetings inside both spans.
    four("secant y=0.5 across a half circle", (C::Circle([0.0, 0.0], 1.0), (0.0, 3.14)), (C::Line([-1.5, 0.5], [1.0, 0.0]), (0.0, 3.0)));
    four("two unit circles' arcs crossing twice", (C::Circle([0.0, 0.0], 1.0), (-1.5, 1.5)), (C::Circle([1.0, 0.0], 1.0), (1.6, 4.6)));
    // Two crossings on the carriers, one of them outside one span.
    four("secant, second crossing off the arc", (C::Circle([0.0, 0.0], 1.0), (0.0, 1.5)), (C::Line([-1.5, 0.5], [1.0, 0.0]), (0.0, 3.0)));
    // Second crossing exactly at / k eps from an arc's end.
    let t_end = core::f64::consts::PI - (0.5f64).asin();
    for k in [-1e3, -10.0, -3.0, -1.0, 0.0, 1.0, 3.0, 10.0, 1e3] {
        four(&format!("secant, 2nd crossing {k:e} eps inside arc end"), (C::Circle([0.0, 0.0], 1.0), (0.0, t_end + k * eps)), (C::Line([-1.5, 0.5], [1.0, 0.0]), (0.0, 3.0)));
    }
    // One crossing, k eps inside the arc's end (negative: past it).
    for k in [-1e3, -30.0, -10.0, -3.0, -1.0, 0.0, 1.0, 3.0, 10.0, 30.0, 1e3] {
        four(&format!("radial line crossing arc {k:e} eps inside its end"), (C::Circle([0.0, 0.0], 1.0), (0.0, 1.0 + k * eps)), (C::Line([0.5 * f64::cos(1.0), 0.5 * f64::sin(1.0)], [f64::cos(1.0), f64::sin(1.0)]), (0.0, 1.0)));
    }
}

#[test]
fn rv_short_run_rows() {
    for w in [5e-8, 3e-8, 2.5e-8, 2e-8, 1.5e-8, 1.2e-8, 1e-8, 8e-9, 6e-9, 5e-9, 4e-9, 3e-9, 2e-9, 1.5e-9, 1e-9] {
        four(&format!("arcs of one circle together over {w:e}"), (C::Circle([0.0, 0.0], 1.0), (0.0, 1.0)), (C::Circle([0.0, 0.0], 1.0), (1.0 - w, 2.0)));
    }
}
