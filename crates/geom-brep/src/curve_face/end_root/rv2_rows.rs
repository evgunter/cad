//! Second review: an end root's window over a box against its members, drawn
//! wider than the row beside the door.

use super::*;
use geom_core::test_support::members::{Draw, Tally, trial};
use geom_core::{Interval, Real as _, Tol};

fn unit(d: &mut Draw) -> f64 {
    f64::from(u32::try_from(d.word() % 100_000).unwrap()) / 100_000.0
}

/// What a caller goes on from.
fn said<T: Decide>(w: Result<EndWindow<T>, EndRootRefusal>, ask: u8) -> Option<(bool, u32, u32)> {
    let w = w.ok()?;
    Some(match ask {
        0 => (true, 0, 0),
        1 => (w.whole, 0, 0),
        _ => (w.whole, w.order, w.pivot),
    })
}

/// An arc of radius `rho` tangent to a unit wall, a quarter turn and `past`.
fn flare<T: Decide>(rho: T, past: T, out: bool, ask: u8) -> Option<(bool, u32, u32)> {
    let f = T::from_f64;
    let side = if out { T::one() } else { -T::one() };
    let arc = Curve3::circle(
        Point3::new(T::one() + side * rho, T::zero(), T::zero()),
        Vec3::unit_y(),
        geom_core::Size::fixture(rho),
        Vec3::unit_x() * -side,
    );
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(T::one(), Tol::witness()),
    };
    let span = (T::zero(), f(core::f64::consts::FRAC_PI_2) + past);
    let b = Band::linear(Tol::witness()).unwrap();
    said(end_window(&arc, span, SpanEnd::Start, &wall, b), ask)
}

/// A pipe's ruling `long` up to an elbow's bend, at azimuth `az`.
fn elbow<T: Decide>(az: T, long: T, ask: u8) -> Option<(bool, u32, u32)> {
    let f = T::from_f64;
    let ruling = Curve3::Line(geom::Line {
        origin: Point3::new(az.cos(), az.sin(), T::zero()),
        dir: geom_core::UnitVec3::exact_z(),
    });
    let bend = Surface::Torus {
        frame: geom::Frame::new(
            Point3::new(f(3.0), f(0.0), f(2.0)),
            Vec3::unit_y(),
            Vec3::unit_x(),
        ),
        ring: geom::RingTorus::fixture(f(3.0), f(1.0), Tol::witness()),
    };
    let b = Band::linear(Tol::witness()).unwrap();
    said(
        end_window(&ruling, (f(2.0) - long, f(2.0)), SpanEnd::Stop, &bend, b),
        ask,
    )
}

fn run(ask: u8) -> [Tally; 2] {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut d = Draw(0x0a11 + u64::from(ask));
    let mut flares = Tally::default();
    // The radii at which the run stops being shown.
    let turns = |out: bool| {
        let whole = |rho: f64| flare(rho, 0.0, out, 1).map(|w| w.0);
        let mut found = vec![];
        let mut rho = 0.05;
        while rho < 4.0 {
            let next = rho * 1.03;
            if whole(rho) != whole(next) {
                let (mut lo, mut hi) = (rho, next);
                for _ in 0..60 {
                    let mid = f64::midpoint(lo, hi);
                    if whole(mid) == whole(lo) {
                        lo = mid
                    } else {
                        hi = mid
                    }
                }
                found.push(lo);
            }
            rho = next;
        }
        found
    };
    let turned = [turns(true), turns(false)];
    println!("turns {turned:?}");
    for _ in 0..6000 {
        let k = d.pick(&[0usize, 1]);
        let out = k == 0;
        let Some(&lo) = turned[k].get(d.pick(&[0, 1, 2]) % turned[k].len().max(1)) else {
            continue;
        };
        let half = (d.pick(&[0.1, 1.0, 10.0, 1e3, 1e5, 1e6, 1e7]) * eps).min(0.1);
        let mid = lo + half * (unit(&mut d) * 4.0 - 2.0);
        let past = d.pick(&[
            -3.0, 0.5, 0.999, 1.001, 2.0, 5.0, 9.0, 9.99, 10.001, 10.1, 10.5, 11.0, 13.0, 19.0,
            21.0, 30.0,
        ]) * eps
            * d.pick(&[1.0, 1.0, 1.0 + 1e-3, 1.02])
            / mid;
        // The length moving too.
        let j = d.pick(&[0.0, 0.0, 1.0, -1.0, 0.1]) * (eps / half).min(1.0);
        trial(
            &mut flares,
            (half, tol),
            |p| {
                flare(
                    Interval::from_f64(mid) + p,
                    Interval::from_f64(past) + Interval::from_f64(j) * p,
                    out,
                    ask,
                )
            },
            |p| flare(mid + p, past + j * p, out, ask),
            || format!("flare out {out} radius {mid} past {past:e} j {j} ±{half:e}"),
        );
    }
    let mut elbows = Tally::default();
    for _ in 0..12000 {
        let quarter = core::f64::consts::FRAC_PI_2;
        // About the neutral point, or about where the window turns.
        let (az, long) = match d.pick(&[0, 1, 2]) {
            0 => (
                quarter + d.pick(&[1.0, -1.0]) * 10f64.powf(-6.0 + 6.0 * unit(&mut d)),
                2.0 * unit(&mut d) + 0.1,
            ),
            1 => (0.3, 2.394 + (unit(&mut d) - 0.5) * 1e-2),
            _ => (unit(&mut d) * 3.0, 0.05 + 3.5 * unit(&mut d)),
        };
        let half = d.pick(&[0.1, 10.0, 1e2, 1e3, 1e4, 1e6]) * eps;
        let half = half.min(0.05);
        let (ka, kl) = d.pick(&[(1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
        trial(
            &mut elbows,
            (half, tol),
            |p| {
                let f = Interval::from_f64;
                elbow(f(az) + f(ka) * p, f(long) + f(kl) * p, ask)
            },
            |p| elbow(az + ka * p, long + kl * p, ask),
            || format!("elbow az {az} long {long} ({ka},{kl}) ±{half:e}"),
        );
    }
    [flares, elbows]
}

/// No member refuses where a box answers.
#[test]
fn a_window_over_a_wide_box_refuses_at_no_member() {
    let [f, e] = run(0);
    println!("flares {f:#?}\nelbows {e:#?}");
    assert_eq!((f.refused, e.refused), (0, 0));
}

/// What a caller goes on from: a tally, asserting nothing.
#[test]
fn what_a_caller_goes_on_from() {
    for ask in [1, 2] {
        let [f, e] = run(ask);
        println!("ask {ask}: flares {f:#?}\nelbows {e:#?}");
    }
}

/// Whether a member shown an earlier pivot's window has the narrower one.
#[test]
fn a_member_at_an_earlier_pivot_may_have_the_narrower_window() {
    fn at<T: Decide>(az: T, long: f64) -> Option<(EndWindow<T>, u32)> {
        let f = T::from_f64;
        let ruling = Curve3::Line(geom::Line {
            origin: Point3::new(az.cos(), az.sin(), T::zero()),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let bend = Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(f(3.0), f(0.0), f(2.0)),
                Vec3::unit_y(),
                Vec3::unit_x(),
            ),
            ring: geom::RingTorus::fixture(f(3.0), f(1.0), Tol::witness()),
        };
        let b = Band::linear(Tol::witness()).unwrap();
        let w = end_window(&ruling, (f(2.0 - long), f(2.0)), SpanEnd::Stop, &bend, b).ok()?;
        Some((w, w.pivot))
    }
    let mut d = Draw(0x91);
    let (mut parted, mut narrower, mut first) = (0, 0, String::new());
    for _ in 0..4000 {
        let az = core::f64::consts::FRAC_PI_2
            + d.pick(&[1.0, -1.0]) * 10f64.powf(-5.0 + 5.0 * unit(&mut d));
        let long = 0.1 + 1.8 * unit(&mut d);
        let half = d.pick(&[1e-9, 1e-7, 1e-5, 1e-3]);
        let frame = geom_core::k_stats::Bracket::open();
        let got = at(
            Interval::from_f64(az) + Interval::from_bounds(-half, half),
            long,
        );
        let open = frame.finish().escalations.len();
        let Some((w, p)) = got else { continue };
        for j in -4..=4 {
            let Some((m, mp)) = at(az + half * f64::from(j) / 4.0, long) else {
                continue;
            };
            if mp != p {
                parted += 1;
                let boxs = geom_core::spline::SpanLocate::structure_ends(w.at)
                    .unwrap()
                    .hi();
                if m.at > boxs + 1e-6 {
                    narrower += 1;
                    if first.len() < 900 {
                        first += &format!(
                            "az {az} long {long} ±{half:e}: box pivot {p} whole {} at ..{boxs} spread {:?}, member pivot {mp} whole {} at {} spread {:e}, open {open}\n",
                            w.whole, w.spread, m.whole, m.at, m.spread
                        );
                    }
                }
            }
        }
    }
    println!("pivots part {parted}, member narrower {narrower}\n{first}");
}
