//! **Rays nearly along a line edge** ([`edge_meets`]): the gap between the
//! two lines is enclosed by its rounding over the sine of their angle, so
//! the edge may be passed some bands off by an enclosure that reaches zero.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::construction::FaceSurface;
use crate::test_support_fixtures::{FaceGeometry, prism_ops, prism_z};
use geom_core::Tol;

type Turn = [[f64; 3]; 3];

fn turned(turn: Turn, p: [f64; 3]) -> [f64; 3] {
    turn.map(|r| r[0] * p[0] + r[1] * p[1] + r[2] * p[2])
}

/// The L's stations: its two widths, its two depths and its height.
type Stations<T> = [T; 5];

/// The middle of the stations' boxes.
const MIDDLE: Stations<f64> = [1.0, 0.4, 0.5, 1.2, 0.9];

/// The L-shaped prism `[0, w] × [0, d]` less `[v, w] × [e, d]`, `h` tall,
/// turned: every plane's normal is the middle member's own.
fn ell<T: Decide + crate::props::AtRestPolicy>(
    [w, v, e, d, h]: Stations<T>,
    turn: Turn,
    tol: Tol,
) -> Body<T> {
    let profile = [
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    let x_at = |x: f64| {
        if x == 3.0 {
            w
        } else if x == 1.0 {
            v
        } else {
            T::zero()
        }
    };
    let y_at = |y: f64| {
        if y == 2.0 {
            d
        } else if y == 1.0 {
            e
        } else {
            T::zero()
        }
    };
    let vector = |v: Vec3<f64>| {
        let [x, y, z] = turned(turn, [v.x, v.y, v.z]).map(T::from_f64);
        Vec3::new(x, y, z)
    };
    let twin = prism_z::<f64>(&profile, 0.0, 1.0, tol).body;
    let mut body = Body::<T>::new();
    prism_ops(
        &mut body,
        &profile,
        (0.0, 1.0),
        |x, y, z| {
            let at = [x_at(x), y_at(y), if z == 1.0 { h } else { T::zero() }];
            let [x, y, z] = core::array::from_fn(|k| {
                let [a, b, c] = turn[k].map(T::from_f64);
                a * at[0] + b * at[1] + c * at[2]
            });
            Point3::new(x, y, z)
        },
        FaceGeometry::Declined,
        tol,
    );
    for (face, _) in twin.faces() {
        let Surface::Plane { frame, .. } = *twin.proven_face(face).expect_described() else {
            panic!("a prism's face is planar");
        };
        let corner = body.proven_face(face).edges()[0].ends[0];
        let origin = *body
            .get_vertex(corner)
            .and_then(|v| body.get_point(v.point))
            .expect("the turned prism shares the twin's keys");
        let frame = geom::Frame::new(origin, vector(frame.axis()), vector(frame.u_ref()));
        body.set_face_surface(
            face,
            FaceSurface::New {
                surface: Surface::Plane { frame },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("the face takes its plane");
    }
    body
}

/// `q` against the L: inside, and how far from the nearest face's plane.
fn in_ell([w, v, e, d, h]: Stations<f64>, turn: Turn, q: [f64; 3]) -> (bool, f64) {
    let p: [f64; 3] =
        core::array::from_fn(|k| turn[0][k] * q[0] + turn[1][k] * q[1] + turn[2][k] * q[2]);
    let inside = p[2] > 0.0
        && p[2] < h
        && p[0] > 0.0
        && p[1] > 0.0
        && ((p[0] < w && p[1] < e) || (p[0] < v && p[1] < d));
    let off = [
        p[0],
        p[0] - w,
        p[0] - v,
        p[1],
        p[1] - e,
        p[1] - d,
        p[2],
        p[2] - h,
    ];
    (
        inside,
        off.into_iter().fold(f64::INFINITY, |m, x| m.min(x.abs())),
    )
}

/// How a ray leans off the L's edge, toward `y` and toward `z`.
type Lean = (f64, f64);

/// Where beside the edge a ray passes: how far along it, how far off it,
/// and the angle about it.
type Beside = (f64, f64, f64);

/// A point 11ε to 200ε beside the L's top edge along `x`, and a metre and a
/// half back along the schedule's first ray, in the L turned so that the
/// ray leans off that edge by `lean`: the turn and the point.
fn beside_the_edge(lean: Lean, (x, off, about): Beside) -> (Turn, [f64; 3]) {
    let k = Vec3::new(1.0, lean.0, lean.1).normalize();
    let u = k.cross(Vec3::new(0.0, 0.0, 1.0)).normalize();
    let w = k.cross(u);
    let turn = [[k.x, -u.x, -w.x], [k.y, -u.y, -w.y], [k.z, -u.z, -w.z]];
    let (s, c) = about.sin_cos();
    let at = turned(turn, [x, off * c, MIDDLE[4] + off * s]);
    (turn, [at[0] - 1.5, at[1], at[2]])
}

type Boxed = geom_core::Sym<geom_core::Interval>;

/// `q`'s side of the L over its height within `half` of the middle.
fn read_over(
    half: f64,
    turn: Turn,
    q: [f64; 3],
    band: Band,
) -> Result<SolidContainment, PointInSolidError> {
    use geom_core::{Interval, ParamSymbol, Sym, SymBudget, SymRules};
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        let c = Boxed::from_f64;
        let [w, v, e, d, h] = MIDDLE;
        let (lo, hi) = (h - half, h + half);
        let h = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("near_parallel_height")),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        );
        let body = ell([c(w), c(v), c(e), c(d), h], turn, Tol::witness());
        point_in_solid_faces(
            &SolidFaces::of_body(&body)?,
            Point3::new(c(q[0]), c(q[1]), c(q[2])),
            band,
            Tol::witness(),
        )
    })
    .0
}

/// **A point whose first ray runs nearly along a line edge reads its own
/// side**, against the L's half-spaces, which cast no ray. The leans run over
/// the angles at which the gap's rounding is some bands wide.
///
/// Red where the edge is met on the lower end of the lines' gap alone: some
/// of these points then read `In` a metre and a half outside.
#[test]
fn a_point_whose_first_ray_runs_nearly_along_an_edge_reads_its_side() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let mut rng = test_utils::fuzz::start("near_parallel_edges");
    let (mut asked, mut refused, mut wrong) = (0, 0, 0);
    let turns = test_utils::fuzz::scaled(200);
    for _ in 0..turns {
        let mut lean = || rng.log_uniform(3e-19 / eps, 3e-16 / eps) * [-1.0, 1.0][rng.below(2)];
        let lean = (lean(), lean());
        let body = ell(MIDDLE, beside_the_edge(lean, (0.0, 0.0, 0.0)).0, tol);
        let sel = SolidFaces::of_body(&body).unwrap();
        for _ in 0..40 {
            let beside = (
                rng.range(0.0, 0.9),
                rng.range(11.0, 200.0) * eps,
                rng.range(0.0, core::f64::consts::TAU),
            );
            let (turn, q) = beside_the_edge(lean, beside);
            let (inside, clear) = in_ell(MIDDLE, turn, q);
            if clear < 20.0 * eps {
                continue;
            }
            asked += 1;
            let want = if inside {
                SolidContainment::In
            } else {
                SolidContainment::Out
            };
            match point_in_solid_faces(&sel, Point3::new(q[0], q[1], q[2]), band, tol) {
                Ok(read) if read != want => {
                    wrong += 1;
                    println!("WRONG {read:?}: lean {lean:?}, beside {beside:?}");
                }
                Ok(_) => {}
                Err(_) => refused += 1,
            }
        }
    }
    println!("asked {asked}, wrong {wrong}, refused {refused}");
    assert_eq!(
        (wrong, refused),
        (0, 0),
        "of {asked} ({})",
        test_utils::fuzz::replay()
    );
}

/// Rays nearly along the L's top edge that the lower end of the gap alone
/// reads as meeting it, though they pass it: the lean times ε, and where
/// beside the edge ([`beside_the_edge`]), in ε. The first three are of ε
/// 1e-9, the last two of the least ε, 1.37e-12.
const MISREAD: [(Lean, Beside); 5] = [
    (
        (-5.378_959_460_576_553e-17, -1.937_007_392_379_836_5e-17),
        (
            0.398_489_486_179_798_1,
            36.472_501_559_659_676,
            4.502_284_127_834_734,
        ),
    ),
    (
        (1.168_511_404_416_085_3e-17, 7.567_251_926_045_403e-17),
        (
            0.390_355_719_647_498_05,
            28.767_100_948_525_623,
            5.816_745_293_394_864,
        ),
    ),
    (
        (1.194_727_690_690_303e-17, 7.017_627_371_364_427e-17),
        (
            0.770_178_779_991_575,
            27.276_565_887_116_806,
            5.359_614_311_907_030_5,
        ),
    ),
    (
        (7.026_039_287_677_127e-18, -5.217_866_187_822_24e-19),
        (
            0.000_152_398_060_918_423_9,
            99.315_725_665_535_37,
            1.885_275_048_517_976_1,
        ),
    ),
    (
        (3.820_828_605_023_623_5e-18, -1.937_064_138_984_778_8e-17),
        (
            0.000_023_752_671_463_905_808,
            121.893_777_080_202_24,
            3.789_951_431_879_725,
        ),
    ),
];

fn misread(eps: f64) -> impl Iterator<Item = (Turn, [f64; 3])> {
    MISREAD.into_iter().map(move |((a, b), (x, off, about))| {
        beside_the_edge((a / eps, b / eps), (x, off * eps, about))
    })
}

/// **The points a lower bound misread are outside.**
///
/// Red where the edge is met on the lower end of the gap alone: at each of
/// the two ε its own points read `In`.
#[test]
fn the_points_a_lower_bound_misread_are_outside() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    for (turn, q) in misread(eps) {
        let body = ell(MIDDLE, turn, tol);
        let sel = SolidFaces::of_body(&body).unwrap();
        let read = point_in_solid_faces(&sel, Point3::new(q[0], q[1], q[2]), band, tol);
        assert_eq!(read.ok(), Some(SolidContainment::Out), "{q:?}");
    }
}

/// **They are outside over a box too**, of the L's height 3ε either way.
/// Red as [`the_points_a_lower_bound_misread_are_outside`] is.
#[test]
fn the_points_a_lower_bound_misread_are_outside_over_a_box() {
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    for (turn, q) in misread(eps) {
        let over = read_over(3.0 * eps, turn, q, band);
        assert_eq!(over.ok(), Some(SolidContainment::Out), "{q:?}");
    }
}

/// **A block a metre and a half from a prism is kept by their union, and
/// by the block less the prism.** An uncut shell is sided by one of its
/// vertices (`boolean::shell_witness`), here a point whose first ray runs
/// nearly along an edge of the prism.
///
/// Red where that edge is met on the lower end of the gap alone: the block
/// is read inside the prism, and both results lose it.
#[test]
fn a_block_beside_a_prism_is_not_lost_from_their_boolean() {
    use crate::test_support::finished;
    use crate::test_support_fixtures::{brick, describe_as_intersections};
    let tol = Tol::witness();
    for (turn, q) in misread(Band::linear(tol).unwrap().zero()) {
        let mut prism = ell(MIDDLE, turn, tol);
        describe_as_intersections(&mut prism, tol);
        let prism = finished("the prism", prism, tol);
        let [x, y, z] = q.map(|at| (at - 0.1, at));
        let mut block = brick::<f64>(x, y, z, tol);
        describe_as_intersections(&mut block, tol);
        let block = finished("the block", block, tol);
        for (what, built, want) in [
            ("joined", crate::union(&prism, &block, tol), 2),
            ("less the prism", crate::subtract(&block, &prism, tol), 1),
        ] {
            let built = built.unwrap();
            let solids = built.body().map_or(0, |b| b.body.solids().count());
            assert_eq!(solids, want, "{what}, {q:?}");
        }
    }
}

/// **A gap enclosed across the band's edge is unplaced**: its upper end past
/// the band and its lower end not, however near zero that one is; within,
/// where the upper end is. Red where the lower end alone is read.
#[test]
fn a_gap_whose_upper_end_is_past_the_band_meets_nothing() {
    use geom_core::k_stats::decide_magnitude_reported;
    use geom_core::test_support::StandIn::Reading;
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    let read = |lo: f64, hi: f64| {
        let least = decide_magnitude_reported(Reading, Margin::of(lo * eps), band)
            .map_err(geom_core::Escalation::erased);
        Gap::enclosed(Reading, least, hi * eps, band).map(Gap::is_zero)
    };
    assert_eq!(read(0.0, 0.5), Ok(true));
    assert_eq!(read(0.5, 5.0), Ok(false));
    assert_eq!(read(5.0, 5.0), Ok(false));
    assert!(read(0.0, 32.0).is_err());
    assert!(read(5.0, 32.0).is_err());
}
