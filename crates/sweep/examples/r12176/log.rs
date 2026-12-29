//! Claim 7: a corner beside a pole, read with the log open: an answer, and an
//! escalation left on the log beside it.
use geom::NurbsSurface;
use geom_core::spline::KnotVector;
use geom_core::{Band, Bounds, Decide, Interval, Point3, Tol, UnitVec3, Vec3};

fn chart<T: Decide>(scale: f64, dip: f64) -> NurbsSurface<T> {
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let mut p = vec![];
    let mut w = vec![];
    for (x, y, wu) in [(1.0, 0.0, 1.0), (1.0, 1.0, h), (0.0, 1.0, 1.0)] {
        for (r, z) in [
            (0.0, 0.0),
            (scale, 0.0),
            (1.2 * scale, 0.7 * scale),
            (0.6 * scale, dip),
        ] {
            p.push(Point3::new(r * x, r * y, z));
            w.push(wu);
        }
    }
    NurbsSurface::new(
        KnotVector::bezier(2, (0.0, 1.0)).unwrap(),
        KnotVector::bezier(3, (0.0, 1.0)).unwrap(),
        p,
        w,
    )
    .unwrap()
    .fixture_at(T::from_f64)
}
fn ask<T: Decide + Bounds>(lane: &str, scale: f64, off: f64, band: Band) {
    let f = T::from_f64;
    let c = chart::<T>(scale, 1.4 * scale);
    let v = off * band.zero() / (3.0 * scale);
    let w = geom_brep::ChartWindow {
        u_min: f(0.0),
        u_max: f(1.0),
        v_min: f(0.0),
        v_max: f(1.0),
    };
    let base = Point3::new(f(0.0), f(0.0), f(0.0));
    let edge = |v: Vec3<T>| {
        (
            UnitVec3::along(v),
            geom_brep::EdgeReach::of_chord(base, base + v),
        )
    };
    let ((a, ra), (b, rb)) = (edge(Vec3::unit_x()), edge(Vec3::unit_y()));
    let reach = geom_brep::ExtentBall::of_cover_from(
        geom::cover::Cover::net(c.control().to_vec()).as_ref(),
        base,
    )
    .lever();
    let bracket = geom_core::k_stats::Bracket::open();
    let got = geom_brep::chart_normal_beside(
        &c,
        geom_brep::FaceSense::ALONG,
        (f(0.4), f(v)),
        [&w, &w],
        ((a, b), geom_brep::sector_shape::CornerArm::of(ra, rb)),
        reach,
        band,
    );
    let log = bracket.finish();
    let said: Vec<String> = log
        .escalations
        .iter()
        .map(|e| format!("{:?} terminal {}", e.predicate(), e.source.terminal_sliver))
        .collect();
    println!(
        "{lane} size {scale} off {off} eps: {} | escalations left: {said:?}",
        if got.is_ok() { "ANSWERS" } else { "refuses" }
    );
}
pub fn run(_: &[String]) {
    let band = Band::linear(Tol::witness()).unwrap();
    for off in [0.0, 0.5, 2.0, 5.0, 9.0, 20.0, 1e4] {
        ask_section(off, band);
        ask_section(-off, band);
    }
    for scale in [1.0, 0.1, 10.0] {
        for off in [0.5, 2.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 9.9, 11.0, 20.0] {
            ask::<f64>("f64", scale, off, band);
            ask::<Interval>("interval", scale, off, band);
        }
    }
}

/// The section of a quarter wall whose arc is cut in two at a knot, by planes
/// about the axis turned `off` ε from the knot's own column.
fn ask_section(off: f64, band: Band) {
    type T = f64;
    let lane = "f64";
    let f = <T as geom_core::Real>::from_f64;
    let (mut p, mut w) = (vec![], vec![]);
    // Two eighth turns, to one knot of the full multiplicity.
    let q = core::f64::consts::FRAC_PI_8;
    for k in 0..5 {
        let a = q * f64::from(k);
        let (s, c) = a.sin_cos();
        let (r0, wu) = if k % 2 == 0 {
            (1.0, 1.0)
        } else {
            (1.0 / q.cos(), q.cos())
        };
        for (r, z) in [(0.0, -1.0), (1.0, -1.0), (1.2, 0.7), (0.0, 1.4)] {
            p.push(Point3::new(r * r0 * c, r * r0 * s, z));
            w.push(wu);
        }
    }
    let wall = NurbsSurface::<f64>::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
        KnotVector::bezier(3, (0.0, 1.0)).unwrap(),
        p,
        w,
    )
    .unwrap()
    .fixture_at(f);
    let (s, c) = (2.0 * q + off * band.zero()).sin_cos();
    let o = Point3::new(f(0.0), f(0.0), f(0.0));
    let plane = geom::Surface::Plane {
        frame: geom::Frame::new(
            o,
            Vec3::new(f(-s), f(c), f(0.0)),
            Vec3::new(f(c), f(s), f(0.0)),
        ),
    };
    let bracket = geom_core::k_stats::Bracket::open();
    let got = geom_brep::pair_section(
        &plane,
        &geom::Surface::Nurbs(std::sync::Arc::new(wall)),
        None,
        Some(geom_brep::SsiLane::marched()),
        band,
    );
    let log = bracket.finish();
    let said: Vec<String> = log
        .escalations
        .iter()
        .map(|e| format!("{:?} terminal {}", e.predicate(), e.source.terminal_sliver))
        .collect();
    let got: String = match &got {
        Ok(_) => "ANSWERS".into(),
        Err(e) => format!("refuses {e:?}").chars().take(160).collect(),
    };
    println!("section {lane} {off} eps off a knot's column: {got} | escalations left: {said:?}");
}
