//! **What a claim on a volume is told a move of the boundary changes is
//! at least what one does change** (`docs/DESIGN.md`
//! `[tolerance.measure]`), on each kind of face. The claim is refused as
//! undetermined at the body's own volume, and its refusal carries the
//! bound; the bodies here have a distance function, so the points within ε
//! of them on either side are counted, and the balls and wires have a
//! grown twin whose volume is a closed form.
//!
//! The bodies are a few tens of ε across, where what `ε·A` leaves out is
//! percents of it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Decide, Point2, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{ball_poled_z_at, brick, revolved_about_y, stacked_at};
use topo::{Body, HoldsAt, MassPropsError, Settle, SettleVerdict, Stop};

const NAME: geom_core::Predicate = geom_core::test_support::StandIn::Reading.erased();

/// The stop a claim of `V ≤ bound` within `tolerance` answers with.
fn at_most(body: &Body<f64>, bound: f64, tolerance: f64) -> Result<Stop, MassPropsError> {
    let settle = Settle::AtMost {
        bound,
        tolerance,
        name: NAME,
    };
    // Raw door: the measurement's own refusal is the subject.
    topo::test_support::measure_unvalidated(
        body,
        Tol::witness(),
        settle.within(topo::test_support::pinned_budget()),
    )
    .map(|measured| measured.stop)
}

/// What the claim that `body` has at most its own `volume` is told: the
/// bound on what a move changes, and the least tolerance it would hold
/// with.
fn told(what: &str, body: &Body<f64>, volume: f64) -> (f64, f64) {
    match at_most(body, volume, 0.0) {
        Err(MassPropsError::Undetermined {
            change,
            holds_at: HoldsAt::Tolerance(least),
            ..
        }) => (change, least),
        other => panic!("{what}: a claim at the volume itself is undetermined: {other:?}"),
    }
}

/// A body with its distance function, both in units of ε.
struct Known {
    what: &'static str,
    body: Body<f64>,
    volume: f64,
    area: f64,
    /// Signed distance, negative inside.
    distance: Box<dyn Fn([f64; 3]) -> f64>,
    /// The box that holds it, its low corner and extents.
    within: ([f64; 3], [f64; 3]),
}

fn hypot(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

/// The distance to a solid of revolution about `y` whose half-section is
/// the convex polygon `at`, counterclockwise, its first side on the axis.
fn turned(at: Vec<(f64, f64)>) -> Box<dyn Fn([f64; 3]) -> f64> {
    Box::new(move |[x, y, z]| {
        let p = (hypot(x, z), y);
        let n = at.len();
        let (mut nearest, mut inside) = (f64::INFINITY, true);
        for i in 0..n {
            let (a, b) = (at[i], at[(i + 1) % n]);
            let (d, q) = ((b.0 - a.0, b.1 - a.1), (p.0 - a.0, p.1 - a.1));
            inside &= d.0 * q.1 - d.1 * q.0 >= 0.0;
            if a.0 == 0.0 && b.0 == 0.0 {
                continue;
            }
            let t = ((q.0 * d.0 + q.1 * d.1) / (d.0 * d.0 + d.1 * d.1)).clamp(0.0, 1.0);
            nearest = nearest.min(hypot(q.0 - t * d.0, q.1 - t * d.1));
        }
        if inside { -nearest } else { nearest }
    })
}

/// One body for each kind of face, its sizes in units of ε.
fn known(tol: Tol) -> Vec<Known> {
    let e = tol.eps();
    let p = |x: f64, y: f64| Point2::new(x * e, y * e);
    let round = |verts| revolved_about_y(verts, Revolution::Full, tol);
    let (r, h) = (40.0, 60.0);
    let slant = hypot(r, h);
    let (ring, tube) = (60.0, 20.0);
    // A lemon: the chord of 2·h about the axis, its arc of radius `rho`
    // centred `off` past the axis.
    let bulge = 0.5;
    let (rho, off) = (h * 1.25, h * 0.75);
    let half = (h / rho).asin();
    let circle = |s: f64| bulge_loop(vec![(p(s, 0.0), 1.0), (p(-s, 0.0), 1.0)]);
    let lofted = sweep::loft_body::<f64>(
        &[vec![circle(r)], vec![circle(r)]],
        &stacked_at(&[0.0, h * e]),
        &sweep::LoftMatch::InOrder,
        1,
        tol,
    )
    .expect("the circle lofts")
    .body
    .into_body();
    let rod = turned(vec![(0.0, h), (0.0, 0.0), (r, 0.0), (r, h)]);
    vec![
        Known {
            what: "plane",
            body: brick::<f64>((0.0, r * e), (0.0, r * e), (0.0, r * e), tol),
            volume: r.powi(3),
            area: 6.0 * r * r,
            distance: Box::new(move |q| {
                let d = q.map(|x| (x - r / 2.0).abs() - r / 2.0);
                let out = d.map(|x| x.max(0.0));
                let deep = d[0].max(d[1]).max(d[2]);
                hypot(hypot(out[0], out[1]), out[2]) + deep.min(0.0)
            }),
            within: ([0.0; 3], [r; 3]),
        },
        Known {
            what: "cylinder",
            body: round(vec![
                (p(0.0, 0.0), 0.0),
                (p(r, 0.0), 0.0),
                (p(r, h), 0.0),
                (p(0.0, h), 0.0),
            ]),
            volume: PI * r * r * h,
            area: 2.0 * PI * r * (r + h),
            distance: turned(vec![(0.0, h), (0.0, 0.0), (r, 0.0), (r, h)]),
            within: ([-r, 0.0, -r], [2.0 * r, h, 2.0 * r]),
        },
        Known {
            what: "sphere",
            body: ball_poled_z_at(r * e, Vec3::new(0.0, 0.0, 0.0), tol),
            volume: 4.0 / 3.0 * PI * r.powi(3),
            area: 4.0 * PI * r * r,
            distance: Box::new(move |[x, y, z]| hypot(hypot(x, y), z) - r),
            within: ([-r; 3], [2.0 * r; 3]),
        },
        Known {
            what: "cone",
            body: round(vec![(p(0.0, 0.0), 0.0), (p(r, 0.0), 0.0), (p(0.0, h), 0.0)]),
            volume: PI * r * r * h / 3.0,
            area: PI * r * (r + slant),
            distance: turned(vec![(0.0, h), (0.0, 0.0), (r, 0.0)]),
            within: ([-r, 0.0, -r], [2.0 * r, h, 2.0 * r]),
        },
        Known {
            what: "torus",
            body: round(vec![(p(ring - tube, 0.0), 1.0), (p(ring + tube, 0.0), 1.0)]),
            volume: 2.0 * PI * PI * ring * tube * tube,
            area: 4.0 * PI * PI * ring * tube,
            distance: Box::new(move |[x, y, z]| hypot(hypot(x, z) - ring, y) - tube),
            within: (
                [-ring - tube, -tube, -ring - tube],
                [2.0 * (ring + tube), 2.0 * tube, 2.0 * (ring + tube)],
            ),
        },
        Known {
            what: "spindle",
            body: round(vec![(p(0.0, -h), bulge), (p(0.0, h), 0.0)]),
            volume: 2.0 * PI * (2.0 / 3.0 * h.powi(3) - off * (rho * rho * half - off * h)),
            area: 4.0 * PI * rho * (h - off * half),
            distance: Box::new(move |[x, y, z]| {
                let (x, y) = (hypot(x, z), y.abs());
                if y.atan2(x + off) <= half {
                    hypot(x + off, y) - rho
                } else {
                    hypot(x, y - h)
                }
            }),
            within: ([-h; 3], [2.0 * h; 3]),
        },
        Known {
            what: "spline",
            body: lofted,
            volume: PI * r * r * h,
            area: 2.0 * PI * r * (r + h),
            // The rod's, its axis along z.
            distance: Box::new(move |[x, y, z]| rod([x, z, y])),
            within: ([-r, -r, 0.0], [2.0 * r, 2.0 * r, h]),
        },
    ]
}

/// The volumes within 1 of the boundary, outside and inside it, counted
/// over a grid of `side`³ cells with one point placed at random in each.
fn counted(known: &Known, side: u32) -> (f64, f64) {
    let (low, extent) = known.within;
    let step = extent.map(|x| (x + 2.0) / f64::from(side));
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        #[allow(clippy::cast_precision_loss)]
        let x = (state >> 11) as f64 / (1u64 << 53) as f64;
        x
    };
    let (mut outside, mut inside) = (0u32, 0u32);
    for i in 0..side {
        for j in 0..side {
            for k in 0..side {
                let cell = [i, j, k].map(f64::from);
                let q = [0, 1, 2].map(|a| low[a] - 1.0 + step[a] * (cell[a] + random()));
                let d = (known.distance)(q);
                outside += u32::from(0.0 < d && d < 1.0);
                inside += u32::from(-1.0 < d && d <= 0.0);
            }
        }
    }
    let cell = step[0] * step[1] * step[2];
    (f64::from(outside) * cell, f64::from(inside) * cell)
}

/// **On each kind of face, the bound is at least the volume of the points
/// within ε of the body on either side, and near it.** The count is good
/// to about one part in 200 of the shell.
///
/// Red for each kind whose own term in `geom_brep::boundary_move` is
/// dropped, by the closed forms below where the count's noise hides it.
#[test]
fn the_bound_holds_every_point_within_eps_of_each_kind_of_face() {
    let tol = Tol::witness();
    let cube = tol.eps().powi(3);
    let mut wrong = Vec::new();
    for known in known(tol) {
        let (change, _) = told(known.what, &known.body, known.volume * cube);
        let change = change / cube;
        let (outside, inside) = counted(&known, 96);
        println!(
            "{}: ε·A {:.0}, counted {outside:.0} outside and {inside:.0} inside, bound {change:.0}",
            known.what, known.area
        );
        let most = outside.max(inside);
        if change < 0.99 * most || change < known.area {
            wrong.push(format!("{}: {change} is short of {most}", known.what));
        }
        if change > 1.35 * most {
            wrong.push(format!("{}: {change} is far past {most}", known.what));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **What a claim is told it would hold with is true of every body within
/// ε**: a plate thickened, a ball and a wire grown, each by a hair less
/// than ε all over. The grown body's volume, a closed form, is no more
/// than the tolerance past the first one's; the claim typed back with that
/// tolerance holds of the body.
///
/// Red where the change is `ε·A` alone, on every one of them: by 2/40 on
/// the ball, and more on the wire.
#[test]
fn a_claim_that_holds_is_true_of_the_grown_body() {
    let tol = Tol::witness();
    let (e, by) = (tol.eps(), 0.999);
    let p = |x: f64, y: f64| Point2::new(x * e, y * e);
    let wire = |r: f64, l: f64| PI * r * r * l;
    let ball = |r: f64| 4.0 / 3.0 * PI * r.powi(3);
    let (r, thin, long) = (40.0, 12.0, 400.0);
    for (what, body, volume, grown, area) in [
        (
            "the plate",
            brick::<f64>((0.0, 400.0 * e), (0.0, 400.0 * e), (0.0, thin * e), tol),
            400.0 * 400.0 * thin,
            (400.0 + 2.0 * by) * (400.0 + 2.0 * by) * (thin + 2.0 * by),
            2.0 * 400.0 * 400.0 + 4.0 * 400.0 * thin,
        ),
        (
            "the ball",
            ball_poled_z_at(r * e, Vec3::new(0.0, 0.0, 0.0), tol),
            ball(r),
            ball(r + by),
            4.0 * PI * r * r,
        ),
        (
            "the wire",
            revolved_about_y(
                vec![
                    (p(0.0, 0.0), 0.0),
                    (p(thin, 0.0), 0.0),
                    (p(thin, long), 0.0),
                    (p(0.0, long), 0.0),
                ],
                Revolution::Full,
                tol,
            ),
            wire(thin, long),
            wire(thin + by, long + 2.0 * by),
            2.0 * PI * thin * (thin + long),
        ),
    ] {
        let volume_m3 = volume * e.powi(3);
        let (_, least) = told(what, &body, volume_m3);
        assert_eq!(
            at_most(&body, volume_m3, least),
            Ok(Stop::Settled(SettleVerdict::Holds(true))),
            "{what}: at the tolerance it was told"
        );
        let past = grown - volume;
        assert!(past > area, "{what}: growing passes ε·A: {past} and {area}");
        assert!(
            past <= least / e.powi(3),
            "{what}: grown, it is {past}·ε³ past the bound, and the claim holds within {}·ε³",
            least / e.powi(3)
        );
    }
}

/// **Two boxes joined in either order are held to one volume alike**, at
/// the plain scalar and the certified one: the join's own faces and edges
/// are what is read.
#[test]
fn a_join_is_held_to_its_volume_in_either_order() {
    fn row<T: Decide + topo::CertifiedPolicy + geom_core::CertifiedBounds>() {
        let tol = Tol::witness();
        let c = T::from_f64;
        let boxes = || {
            [(0.0, 0.0), (1.0, 0.5)].map(|(x, z)| {
                topo::test_support::finished(
                    "a box",
                    brick::<T>((x, x + 1.5), (0.0, 1.0), (z, z + 1.0), tol),
                    tol,
                )
            })
        };
        let volume = 2.75;
        let mut told = Vec::new();
        for swap in [false, true] {
            let [mut a, mut b] = boxes();
            if swap {
                core::mem::swap(&mut a, &mut b);
            }
            let joined = topo::union(&a, &b, tol).expect("the boxes join");
            let body = joined.body().expect("a body").body.clone();
            let ask = |tolerance| {
                let settle = Settle::Contains {
                    lo: c(volume - tolerance),
                    hi: c(volume + tolerance),
                    name: NAME,
                };
                // Raw door: the measurement's own refusal is the subject.
                topo::test_support::measure_unvalidated(
                    &body,
                    tol,
                    settle.within(topo::test_support::pinned_budget()),
                )
                .map(|measured| measured.stop)
            };
            let holds = Ok(Stop::Settled(SettleVerdict::Holds(true)));
            // The join's area is 13.5 m².
            assert_eq!(ask(13.51 * tol.eps()), holds, "swapped {swap}");
            match ask(13.49 * tol.eps()) {
                Err(MassPropsError::Undetermined { change, .. }) => told.push(change),
                other => panic!("swapped {swap}: within less than a move changes: {other:?}"),
            }
        }
        assert!(
            (told[0] - told[1]).abs() <= 1e-9 * told[0],
            "one change, whichever is first: {told:?}"
        );
    }
    row::<f64>();
    row::<geom_core::Interval>();
}
