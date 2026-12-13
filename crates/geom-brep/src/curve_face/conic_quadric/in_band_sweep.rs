//! **The half-angle door answers no pose inside the band, and places
//! every root it certifies within the zero band.** Circles tilted to a
//! cylinder wall — the poses the ladder arm takes — decided at
//! `ε = 1e-6, 1e-9, 1e-12` against the exact oracle
//! ([`crate::curve_face::conic_oracle::exact`]):
//!
//! - a circle tangent to the wall, or crossing or clearing it by less
//!   than `Kε` in the residual the band classifies (`d + d²/2r` at a
//!   distance `d`, `crate::implicit_residual`), at any tilt, is
//!   escalated or `Unsettled`, never a `Miss` or a certified count (D1's
//!   trilean), unless the span read stands clear of its touch (its
//!   residual over the span one-signed past `Kε`, a `Miss` of the span),
//!   and `On` only where it lies on the wall to within the band all
//!   round;
//! - a circle within the band of square to the wall's axis, which the
//!   first-harmonic arm takes, whose extreme is aimed at the zero band's
//!   or the gap's edge, is answered only where its residual clears `Kε`,
//!   and then truly;
//! - a circle of radius 1500 against a unit wall, whose harmonics' noise
//!   reads in the band's escalation gap at the default band, has each
//!   certified root within the zero band of a true one, and no `Miss` on
//!   a true crossing.

test_utils::gated_to![
    "crates/geom-brep/src/curve_face/conic_quadric.rs",
    "crates/geom-brep/src/curve_face/circle_roots.rs",
    "crates/geom-brep/src/half_angle.rs",
    "crates/geom-brep/src/quartic.rs",
    "crates/geom-core/src/bisect.rs",
    "crates/geom-brep/src/curve_face/conic_oracle.rs",
    "crates/geom-brep/src/curve_face/conic_oracle/",
    "crates/topo/src/solid_contain.rs",
    "crates/geom-brep/src/implicit.rs",
    "crates/geom-core/src/predicate.rs",
    "crates/geom-core/src/running.rs",
    "crates/geom-core/src/real.rs",
];

use core::f64::consts::{PI, TAU};

use super::*;
use crate::curve_face::conic_oracle::{exact, graze};
use geom_core::{Point3, Vec3};
use test_utils::fuzz;

const EPS_ROWS: [f64; 3] = [1e-6, 1e-9, 1e-12];

/// The unit-axis wall of radius `r` about the `z` axis.
fn wall(r: f64) -> geom::Surface<f64> {
    geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// [`graze`]'s point at `θ = 0`, its plane's normal and the direction
/// from its centre to that point.
fn graze_point(
    on: Point3<f64>,
    normal: Vec3<f64>,
    tangent: Vec3<f64>,
    (depth, b): (f64, f64),
) -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
    let toward = (normal * b.cos() + normal.cross(tangent) * b.sin()).normalize();
    (
        on + normal * depth,
        toward.cross(tangent).normalize(),
        toward,
    )
}

/// [`graze`] against the wall of radius `r` at `(r, 0, 0)`, tangent in
/// the direction `ŷ cos g + ẑ sin g`: `b` and `g` set its tilt to the
/// wall's axis, from square (`g = 0`, `b = 0`) to through it.
fn tangent_circle(r: f64, rho: f64, depth: f64, g: f64, b: f64) -> geom::Curve3<f64> {
    graze(
        Point3::new(r, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, g.cos(), g.sin()),
        (rho, depth, b),
    )
}

/// The arc length between the parameters `a` and `b` on a circle of
/// radius `rho`, each taken to its representative in `(−π, π]` first.
/// Moving one past `π` by `TAU` is exact (Sterbenz), so the difference
/// rounds at its own scale, not at the spacing near `2π`. Both must lie
/// within `π` of `0` once moved: the door reports within `π` of the
/// arc's midpoint (`geom_core::period::Period::near`), `[−1, 1]` here.
fn arc_between(a: f64, b: f64, rho: f64) -> f64 {
    let centred = |x: f64| if x > PI { x - TAU } else { x };
    (centred(a) - centred(b)).abs() * rho
}

/// The carrier's farthest distance from the wall of radius `r`, sampled
/// round the turn.
fn farthest(c: &geom::Curve3<f64>, r: f64) -> f64 {
    (0..4096)
        .map(|k| {
            let p = c.eval(TAU * f64::from(k) / 4096.0);
            (p.x.hypot(p.y) - r).abs()
        })
        .fold(0.0, f64::max)
}

/// The door's ladder noise meter's reading for `c` against the wall of
/// radius `r` (metres), from the frame the door builds.
fn noise_reading(c: &geom::Curve3<f64>, r: f64) -> f64 {
    let conic = c.conic().unwrap();
    quadric_ladder(&conic, &wall(r), (-1.0, 1.0))
        .unwrap()
        .frame
        .noise_reading()
}

/// Whether the band permits `got`, the door's answer on an arc of the
/// circle `c` against the wall of radius `r`, of the pose whose truth is
/// `truth` (module docs): `Unsettled` or an escalation always, `On`
/// where the circle lies within `Kε` of the wall all round, and a `Miss`
/// or a count only on a pose clear of `Kε` in the residual, and true.
fn permitted(
    got: &Result<Result<CircleRoots<f64>, Unsettled>, ConicQuadricRefusal>,
    truth: &exact::Truth,
    c: &geom::Curve3<f64>,
    (r, span): (f64, (f64, f64)),
    eps: f64,
) -> bool {
    use crate::curve_face::conic_oracle::{arc_truth, holds_on_arc};
    // Judged on the arc alone: a graze off it leaves the arc's own
    // reading to be answered.
    let on_arc = || {
        arc_truth(
            |t| crate::implicit_residual(&wall(r), c.eval(t)),
            span,
            &truth.roots,
            10.0 * eps,
        )
    };
    match got {
        Ok(Err(Unsettled::AtApex)) => false,
        Ok(Err(_)) | Err(_) => true,
        Ok(Ok(CircleRoots::On(_))) => farthest(c, r) <= 10.0 * eps,
        Ok(Ok(CircleRoots::Miss)) => holds_on_arc(&[], &on_arc(), span, 10.0 * eps).unwrap_or(true),
        Ok(Ok(CircleRoots::Certified(found))) => {
            holds_on_arc(found.roots(), &on_arc(), span, 10.0 * eps).unwrap_or(true)
        }
    }
}

/// **No in-band pose is answered** (module docs). Each pose crosses,
/// grazes or clears the wall by a depth drawn inside the zero band,
/// inside its escalation gap, or zero (an exact tangency), at a tilt
/// drawn over the whole turn — from square to the axis, which the
/// first-harmonic arm takes, through every tilt the ladder arm takes —
/// and is judged where the exact oracle reads its shallowest extreme
/// inside `Kε`. The ladder alone certified a `Miss` on crossings up to
/// `0.41ε` deep and on exact tangencies tilted past `1.01ε`.
#[test]
fn no_pose_inside_the_band_is_answered() {
    let mut rng = fuzz::start("conic_quadric_in_band_sweep");
    let n = fuzz::scaled(100);
    let mut wrong = Vec::new();
    for eps in EPS_ROWS {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for i in 0..3 * n {
            let r = rng.log_uniform(0.01, 100.0);
            let rho = rng.log_uniform(0.01, 2000.0);
            let (g, b) = (rng.range(0.0, TAU), rng.range(0.0, TAU));
            let side = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
            let depth = match i % 3 {
                0 => side * rng.range(0.0, eps),
                1 => side * rng.range(eps, 10.0 * eps),
                _ => 0.0,
            };
            let c = tangent_circle(r, rho, depth, g, b);
            let (m, h) = (rng.range(-PI, PI), rng.range(0.01, PI));
            let truth = exact::truth(&c, &wall(r));
            if truth.residual_depth >= 10.0 * eps {
                continue;
            }
            // The door's test reader, and beside it the production reading
            // (`cross`), each judged the same way.
            let production = Ok(crate::curve_face::conic_oracle::cross_reading(
                &c,
                (m - h, m + h),
                &wall(r),
                band,
            )
            .as_door());
            for got in [
                conic_quadric_roots(&c, m - h, m + h, &wall(r), band),
                production,
            ] {
                if permitted(&got, &truth, &c, (r, (m - h, m + h)), eps) {
                    continue;
                }
                wrong.push(format!(
                    "ε {eps:e}, depth {depth:e} (true {:.3e}, residual {:.3e}, {} true roots): \
                     {got:?}\n  {c:?} wall r {r}",
                    truth.depth,
                    truth.residual_depth,
                    truth.roots.len()
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} in-band poses answered ({}):\n{}",
        wrong.len(),
        fuzz::replay(),
        wrong.join("\n")
    );
}

/// A circle `(centre, axis, ρ, û)` against the wall of radius `r`.
type Pose = ([f64; 3], [f64; 3], f64, [f64; 3], f64);

/// Poses [`no_pose_inside_the_band_is_answered`] drew whose true distance
/// from the wall is in the gap at `ε = 1e-6`, each answered `Miss`.
/// The first six take the first-harmonic arm, whose extremes read past
/// `Kε` only bare of the second harmonic their noise carries; the last
/// three take the ladder from outside the wall, where the residual
/// `d + d²/2r` reads past `Kε` though `d` does not.
const GAP_WITNESSES: [Pose; 9] = [
    (
        [
            70.86155278926769,
            0.00027419437321786835,
            0.0006195764874900972,
        ],
        [0.052157748280677596, 0.4041414718003223, 0.9132082128766467],
        0.012990167364053808,
        [
            0.9986388582937725,
            -0.021107839917183423,
            -0.047695804844253176,
        ],
        70.8745352665677,
    ),
    (
        [
            95.58358796773345,
            0.00420888096162203,
            0.0002245026191379071,
        ],
        [0.29292297857725236, 0.9547787475595925, 0.05092810451967077],
        0.014388984566334313,
        [
            0.956136040854768,
            -0.29250715658348014,
            -0.015602394880815457,
        ],
        95.59735547353998,
    ),
    (
        [
            29.925057056160696,
            -0.006476549623384285,
            -0.0016731588685498797,
        ],
        [
            0.6552300908306994,
            -0.7314161569562029,
            -0.18895484490589987,
        ],
        0.01020890535743639,
        [0.7554293666981668, 0.6344019654043148, 0.16389209322340462],
        29.932778434349324,
    ),
    (
        [
            3.9496123832118526,
            -0.0005186744695551243,
            0.0032386832317805856,
        ],
        [
            -0.3082326362143074,
            -0.15043530224655058,
            0.9393411849857152,
        ],
        0.010641160947759434,
        [
            -0.951311012220703,
            0.04874228217216605,
            -0.30435431318821576,
        ],
        3.939479577920323,
    ),
    (
        [
            37.549801162461165,
            -0.00619725708532496,
            0.0007373802793424104,
        ],
        [0.5389020362142505, -0.8364681398597229, 0.09952711371154073],
        0.011580901655802736,
        [0.8423684439508254, 0.5351273389166341, -0.06367209577096598],
        37.559566442640616,
    ),
    (
        [
            38.15427008431802,
            0.0013396930029388537,
            -0.011719068108253254,
        ],
        [-0.6994357793627936, 0.0811734178467544, -0.7100707477302792],
        0.016864156776229062,
        [
            -0.7146954530057972,
            -0.07944026023448876,
            0.6949098175351354,
        ],
        38.14220817189306,
    ),
    (
        [
            -0.24244944920625458,
            0.08343253614355985,
            -1.0225101464360302,
        ],
        [-0.949015772808044, -0.02563613020061992, 0.3141844232133222],
        1.0810235207384276,
        [0.3152285884267972, -0.07717920520967814, 0.9458722468291643],
        0.0983100695346417,
    ),
    (
        [4.86690321316172, 1.8795845186086484, 1.6381272602194554],
        [0.4579462547744164, -0.6701744206284314, -0.5840817354389981],
        5.444417636256535,
        [
            -0.888979880389925,
            -0.3452315094440496,
            -0.30088199871194976,
        ],
        0.02691547462631648,
    ),
    (
        [
            0.23351335985187624,
            -0.11229949652659002,
            0.07776952755777634,
        ],
        [
            -0.9476475130634834,
            -0.26251507614313174,
            0.18179666053632812,
        ],
        0.14414532810344757,
        [
            -0.31931832234401325,
            0.7790713580810401,
            -0.5395216659534338,
        ],
        0.1874751157386494,
    ),
];

/// **The sweep's gap witnesses are judged in the residual** (an edge
/// table of [`GAP_WITNESSES`], so no search): each lies within `Kε` of
/// the wall at `ε = 1e-6`, and is answered only where its true residual
/// is at least `Kε` — then truly — on three arcs.
#[test]
fn the_sweeps_gap_witnesses_are_judged_in_the_residual() {
    let eps = 1e-6;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let mut wrong = Vec::new();
    let mut past = 0;
    for (i, (center, axis, radius, u_ref, r)) in GAP_WITNESSES.into_iter().enumerate() {
        let c = geom::Curve3::circle(
            Point3::new(center[0], center[1], center[2]),
            Vec3::new(axis[0], axis[1], axis[2]),
            geom_core::Size::fixture(radius),
            Vec3::new(u_ref[0], u_ref[1], u_ref[2]),
        );
        let truth = exact::truth(&c, &wall(r));
        assert!(
            truth.depth < 10.0 * eps,
            "witness {i}: true distance {:e}",
            truth.depth
        );
        let in_band = truth.residual_depth < 10.0 * eps;
        past += usize::from(!in_band);
        for (t0, t1) in [(-1.0, 1.0), (-3.0, 3.0), (2.0, 4.0)] {
            let got = conic_quadric_roots(&c, t0, t1, &wall(r), band);
            if !permitted(&got, &truth, &c, (r, (t0, t1)), eps) {
                wrong.push(format!(
                    "witness {i} on [{t0}, {t1}], residual {:e}: {got:?}",
                    truth.residual_depth
                ));
            }
        }
    }
    assert_eq!(past, 3, "the ladder witnesses' residual reads past Kε");
    assert!(
        wrong.is_empty(),
        "{} gap witnesses answered:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// **A first-harmonic extreme at the band's edges is answered truly or
/// not at all** (module docs). Each pose is a circle tilted off square to
/// the wall by `α`, `(ρ·sin α)²/4r = A₂` drawn up to `ε`, so the door
/// drops a second harmonic of up to the zero band and reads the rest on
/// its extremes; one extreme is the point `θ = 0` of [`tangent_circle`],
/// placed so the residual there is aimed at `±Kε`, at `±ε`, or at
/// `±(Kε ± 2A₂)`, where an extreme read bare of `A₂` lands on the far
/// side of the gap's edge from the true one. Every answer is judged
/// against the exact oracle by [`permitted`].
#[test]
fn a_first_harmonic_extreme_at_the_bands_edges_is_answered_truly_or_not_at_all() {
    let mut rng = fuzz::start("conic_quadric_first_harmonic_edge_sweep");
    let n = fuzz::scaled(170);
    let aims: [fn(f64, f64) -> f64; 8] = [
        |eps, _| 10.0 * eps,
        |eps, _| -10.0 * eps,
        |eps, _| eps,
        |eps, _| -eps,
        |eps, a2| 10.0 * eps + 2.0 * a2,
        |eps, a2| 10.0 * eps - 2.0 * a2,
        |eps, a2| -10.0 * eps - 2.0 * a2,
        |eps, a2| -10.0 * eps + 2.0 * a2,
    ];
    let (mut answered, mut posed) = (0, 0);
    let mut wrong = Vec::new();
    for eps in EPS_ROWS {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for aim in aims {
            for _ in 0..n {
                let r = rng.log_uniform(1e-3, 1e3);
                let rho = rng.log_uniform(1e-3, 2e3);
                let a2 = rng.range(0.0, eps);
                let tilt = (2.0 * (r * a2).sqrt() / rho).min(1.0).asin();
                let tilt = if rng.below(2) == 0 { tilt } else { -tilt };
                // The centre inward or outward of `θ = 0`, which is then
                // the circle's farthest or nearest point from the axis.
                let flip = if rng.below(2) == 0 { 0.0 } else { PI };
                let (g, b) = if rng.below(2) == 0 {
                    (0.0, flip + tilt)
                } else {
                    (tilt, flip)
                };
                let target = aim(eps, a2) + rng.range(-0.01, 0.01) * eps;
                // The depth `d` whose residual `d + d²/2r` is `target`.
                let depth = 2.0 * target / (1.0 + (1.0 + 2.0 * target / r).sqrt());
                let c = tangent_circle(r, rho, depth, g, b);
                let (m, h) = (rng.range(-PI, PI), rng.range(0.01, PI));
                let truth = exact::truth(&c, &wall(r));
                let got = conic_quadric_roots(&c, m - h, m + h, &wall(r), band);
                posed += 1;
                answered += usize::from(!matches!(got, Ok(Err(_)) | Err(_)));
                if !permitted(&got, &truth, &c, (r, (m - h, m + h)), eps) {
                    wrong.push(format!(
                        "ε {eps:e}, aimed {target:e}, A₂ {a2:e} (residual {:.6e}, {} true \
                         roots): {got:?}\n  {c:?} wall r {r}",
                        truth.residual_depth,
                        truth.roots.len()
                    ));
                }
            }
        }
    }
    println!("{answered} of {posed} poses answered");
    assert!(
        wrong.is_empty(),
        "{} first-harmonic poses answered wrongly ({}):\n{}",
        wrong.len(),
        fuzz::replay(),
        wrong.join("\n")
    );
}

/// **An exact tangency is escalated at every tilt** (an edge table, so
/// no search): a circle touching a wall at `(r, 0, 0)` — from outside,
/// from inside, and crossing its normal section — its plane tilted to
/// square by an arc `s = ρ·sin α` from just past the zero band
/// (`1.01ε`, where the ladder alone certified `Miss`) through to a
/// circle whose plane holds the wall's axis. Square to the axis the
/// first-harmonic arm escalates it on the exact range; tilted, the
/// subdivision splits the piece holding the double root down to the
/// band's width and refuses `Unsettled`.
#[test]
fn an_exact_tangency_is_escalated_at_every_tilt() {
    let mut wrong = Vec::new();
    for eps in EPS_ROWS {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for (r, rho) in [
            (1.0, 2.0),
            (1.0, 0.3),
            (5.0, 50.0),
            (0.1, 3.0),
            (1.0, 1500.0),
        ] {
            for s in [1.01, 10.0, 1e3, 1e6]
                .map(|k| k * eps)
                .into_iter()
                .chain([0.1 * rho, rho])
            {
                let tilt = (s / rho).min(1.0).asin();
                for b in [0.0, PI, 0.5 * PI] {
                    let c = tangent_circle(r, rho, 0.0, tilt, b);
                    let got = conic_quadric_roots(&c, -1.0, 1.0, &wall(r), band);
                    if !matches!(got, Ok(Err(_)) | Err(_)) {
                        wrong.push(format!(
                            "ε {eps:e}, wall r {r}, ρ {rho}, tilt arc {s:e}, b {b}: {got:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} tangencies answered:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// **A circle of radius 700 reads its noise in the band's escalation gap,
/// and that reading licenses a true answer**: at the default band the
/// ladder's noise meter reads this crossing's form in the gap and lets
/// the ladder run, and the answer is the subdivision's — two roots, each
/// within the zero band of the exact oracle's.
#[test]
fn a_circle_of_radius_700_reading_its_noise_in_the_gap_is_answered_truly() {
    let (rho, eps) = (700.0, 1e-9);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let c = tangent_circle(1.0, rho, -1e-6, 1.1, 0.7);
    let noise = noise_reading(&c, 1.0);
    assert!(
        decide(LADDER_ROWS.noise(), Margin::of(noise), band).is_err(),
        "the noise reading {noise:e} m lies in the gap of the band [1e-9, 1e-8]"
    );
    let truth = exact::truth(&c, &wall(1.0));
    assert_eq!(truth.roots.len(), 2, "the pose crosses the wall twice");
    let got = conic_quadric_roots(&c, -1.0, 1.0, &wall(1.0), band);
    let Ok(Ok(CircleRoots::Certified(found))) = got else {
        panic!("two certified crossings, got {got:?}");
    };
    let thetas: [_; 2] = found.roots().try_into().unwrap();
    for &t in &thetas {
        let off = truth
            .roots
            .iter()
            .map(|&x| arc_between(t, x, rho))
            .fold(f64::INFINITY, f64::min);
        assert!(off <= eps, "root {t} lies {off:e} m from the truth");
    }
}

/// **A root whose slack reads in the band's gap is refused**: a crossing
/// of the ρ = 1500 family `5.4e-8` m deep at `ε = 1e-9`, whose bisected
/// roots read ON the wall but whose slack meter cannot place them inside
/// the zero band. The answer is refused `Unsettled`; a meter that accepted the
/// gap reading certifies both roots `2.05e-9` m from the truth.
#[test]
fn a_root_whose_slack_reads_in_the_gap_is_refused() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let c = tangent_circle(
        1.0,
        1500.0,
        -5.443_654_349_587_092_4e-8,
        1.326_311_202_638_081_4,
        0.083_739_547_232_657_34,
    );
    assert_eq!(
        exact::truth(&c, &wall(1.0)).roots.len(),
        2,
        "the pose crosses the wall twice"
    );
    let got = conic_quadric_roots(&c, -1.0, 1.0, &wall(1.0), band);
    assert!(matches!(got, Ok(Err(_))), "refused, got {got:?}");
}

/// **A circle of radius 1500 against a unit wall places every certified
/// root within the zero band of a true one** (module docs), at depths
/// from a hundredth of the zero band to 0.1 m either side and at any
/// tilt, on a reading of its harmonics' noise that lies in the band's
/// gap at the default band. The ladder alone certified roots 1.09ε to
/// 1.23ε off at ε = 1e-9 on that reading.
///
/// The judge is the zero band plus the oracle's own rounding of a root's
/// parameter, `ρ·8u` (`u = 2⁻⁵³`; `1.3e-12` m), which only the `1e-12`
/// row feels. The oracle reads `θ = φ₀ + 2·atan t` in `f64` and wraps it
/// into `[0, TAU)`, and the door's roots sit near `θ = 0`. On the anchor
/// `φ₀ = 0`, a root below zero is wrapped up next to `TAU` (`≤ 4u`, half
/// the spacing there), and `t` and `atan` round at the root's own scale
/// (`≤ 3u`, `|θ| ≤ 1`). On `φ₀ = π/2` the sum cancels exactly, and the
/// anchor's offset from `π/2` (`0.55u`), `t` near `±1` (`≤ u`), `2·atan`
/// (`≤ 2u`) and the wrap (`≤ 4u`) add to `7.6u`. On `φ₀ = 3π/2` the sum
/// lands next to `2π` (`≤ 4u`) beside the same `3u`, and the anchor's
/// offset (`1.65u` low) and `TAU`'s from `2π` (`2.21u` low) leave
/// `0.55u`: `7.6u` again. The anchor `π` puts its pole on the roots, so
/// the oracle never takes it. [`arc_between`] adds no rounding at the
/// spacing near `2π`.
#[test]
fn a_circle_of_radius_1500_places_its_roots_within_the_zero_band() {
    let rho = 1500.0;
    let mut rng = fuzz::start("conic_quadric_rho_1500_sweep");
    let n = fuzz::scaled(150);
    let judge = 8.0 * rho * (f64::EPSILON / 2.0);
    let mut wrong = Vec::new();
    for eps in EPS_ROWS {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for _ in 0..n {
            let side = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
            let depth = side * rng.log_uniform(1e-2 * eps, 1e-1);
            let (g, b) = (rng.range(0.0, TAU), rng.range(0.0, TAU));
            let c = tangent_circle(1.0, rho, depth, g, b);
            let truth = exact::truth(&c, &wall(1.0));
            let got = conic_quadric_roots(&c, -1.0, 1.0, &wall(1.0), band);
            match got {
                Ok(Ok(CircleRoots::Miss)) if !truth.roots.is_empty() => wrong.push(format!(
                    "ε {eps:e}, depth {depth:e}, g {g}, b {b}: Miss on {} true roots",
                    truth.roots.len()
                )),
                Ok(Ok(CircleRoots::Certified(found))) => {
                    let (count, thetas) = (found.count(), found.roots());
                    if count != truth.roots.len() {
                        wrong.push(format!(
                            "ε {eps:e}, depth {depth:e}, g {g}, b {b}: {count} certified, {} true",
                            truth.roots.len()
                        ));
                    }
                    for &t in &thetas[..count] {
                        let off = truth
                            .roots
                            .iter()
                            .map(|&x| arc_between(t, x, rho))
                            .fold(f64::INFINITY, f64::min);
                        if off > eps + judge {
                            wrong.push(format!(
                                "ε {eps:e}, depth {depth:e}, g {g}, b {b}: root {t} lies {off:e} m \
                                 from the truth"
                            ));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong answers ({}):\n{}",
        wrong.len(),
        fuzz::replay(),
        wrong.join("\n")
    );
}

/// The near-gap poses of the ρ = 1500 family against the wall of radius 1
/// at ε = 1e-9: depths 0.5–2 µm into it, four tilts, each crossing twice.
/// The carrier at a pose is a circle, or an ellipse of semi-axes `ρ` and
/// `ρ·ratio` seamed at the vertex that grazes, held as its [`Family`]
/// says.
fn near_gap_family(family: Family) -> Vec<geom::Curve3<f64>> {
    let rho = 1500.0;
    let mut out = Vec::new();
    for depth in [
        -0.5e-6, -0.6e-6, -0.7e-6, -0.8e-6, -0.9e-6, -1e-6, -1.1e-6, -1.2e-6, -1.5e-6, -2e-6,
    ] {
        for (g, b) in [(1.2_f64, 0.7), (1.1, 0.7), (1.2, 0.6), (1.3, 0.8)] {
            let (at, axis, toward) = graze_point(
                Point3::new(1.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, g.cos(), g.sin()),
                (depth, b),
            );
            out.push(match family {
                Family::Circle => tangent_circle(1.0, rho, depth, g, b),
                Family::EllipseAtCentre(k) => geom::Curve3::Ellipse(geom::Ellipse::new(
                    geom::Frame::new(at - toward * rho, axis, toward),
                    geom_core::Size::fixture(rho),
                    geom_core::Size::fixture(rho * k),
                )),
                Family::EllipseOnArc(k) => geom::Curve3::Ellipse(geom::Ellipse::anchored(
                    at,
                    axis,
                    toward,
                    geom_core::Size::fixture(rho),
                    geom_core::Size::fixture(rho * k),
                )),
            });
        }
    }
    out
}

/// A [`near_gap_family`]'s carrier: a circle, which is held at its
/// centre, 1500 m from the wall, or an ellipse of the given ratio held
/// there or on its arc at the point that grazes.
#[derive(Clone, Copy, Debug)]
enum Family {
    Circle,
    EllipseAtCentre(f64),
    EllipseOnArc(f64),
}

/// How many of `family` the door certifies at ε = 1e-9, each certified
/// root checked within the zero band of the exact oracle's; every other
/// pose must refuse the typed `Unsettled::Meter`, or this panics.
fn certified_near_gap(family: &[geom::Curve3<f64>]) -> usize {
    let eps = 1e-9;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    family
        .iter()
        .filter(|c| {
            let found = match conic_quadric_roots(c, -1.0, 1.0, &wall(1.0), band) {
                Ok(Ok(CircleRoots::Certified(found))) => found,
                Ok(Err(Unsettled::Meter { .. })) => return false,
                other => panic!("{c:?}: answered neither certified nor `Meter`: {other:?}"),
            };
            let truth = exact::truth(c, &wall(1.0));
            for &t in found.roots() {
                let off = truth
                    .roots
                    .iter()
                    .map(|&x| arc_between(t, x, 1500.0))
                    .fold(f64::INFINITY, f64::min);
                assert!(off <= eps, "{c:?}: root {t} lies {off:e} m from the truth");
            }
            true
        })
        .count()
}

/// **The near-gap ρ = 1500 families certify by how they are held**: of
/// the 40 poses of [`near_gap_family`], the circles and the ellipses at
/// each ratio, the door answers at least the measured count, each root
/// true, and refuses the rest `Meter`, typed.
///
/// Held on its arc at the point that grazes the wall, every pose of
/// every ellipse family certifies: the walk and its running meter read
/// each carrier's own point, which stands at its anchor's scale. Held at
/// their centre, 1500 m off, the same poses certify 7 (circle, ellipse
/// 1.25 / 0.999 / 1.001) and 1 (ellipse 0.8): the point is summed from
/// terms 1500 long and the meter's bound is theirs. Red if the
/// root-slack meter's charge grows.
#[test]
fn the_near_gap_families_certify_by_their_stored_form() {
    let mut families = vec![(Family::Circle, 7)];
    for (ratio, at_centre) in [(1.25, 7), (0.999, 7), (1.001, 7), (0.8, 1)] {
        families.push((Family::EllipseAtCentre(ratio), at_centre));
        families.push((Family::EllipseOnArc(ratio), 40));
    }
    for (family, floor) in families {
        let got = certified_near_gap(&near_gap_family(family));
        assert!(
            got >= floor,
            "{family:?}: {got} of 40 certified, below the measured {floor}"
        );
    }
}

/// Review 9150-r2 probe (not a row): the noise reading and the door's
/// answer on the radius family, head vs main.
#[test]
fn review_9150_r2_noise_family() {
    for rho in [300.0, 500.0, 700.0, 1000.0, 1200.0, 1500.0, 3000.0] {
        for (depth, g, b) in [(-1e-6, 1.1, 0.7), (-1e-5, 0.4, 0.2), (-3e-7, 1.3, 1.1)] {
            let eps = 1e-9;
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let c = tangent_circle(1.0, rho, depth, g, b);
            let noise = noise_reading(&c, 1.0);
            let meter = decide(LADDER_ROWS.noise(), Margin::of(noise), band);
            let truth = exact::truth(&c, &wall(1.0));
            let got = conic_quadric_roots(&c, -1.0, 1.0, &wall(1.0), band);
            let verdict = match &got {
                Ok(Ok(CircleRoots::Certified(found))) => {
                    let worst = found.roots().iter().map(|&t| truth.roots.iter().map(|&x| arc_between(t, x, rho)).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max);
                    format!("certified {} (truth {}), worst off {worst:e}", found.roots().len(), truth.roots.len())
                }
                other => format!("{other:?}").chars().take(90).collect(),
            };
            println!("NOISE rho {rho} depth {depth:e}: noise {noise:e} meter {meter:?} -> {verdict}");
        }
    }
}
