//! **Rays nearly along a line edge** ([`edge_meets`]): the gap between the
//! two lines is enclosed by its rounding over the sine of their angle, so
//! the edge may be passed some bands off by an enclosure that reaches zero.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::construction::FaceSurface;
use crate::test_support_fixtures::{FaceGeometry, prism_ops, prism_z};
use geom_core::Tol;

pub(crate) type Turn = [[f64; 3]; 3];

fn turned(turn: Turn, p: [f64; 3]) -> [f64; 3] {
    turn.map(|r| r[0] * p[0] + r[1] * p[1] + r[2] * p[2])
}

/// The L's stations: its two widths, its two depths and its height.
pub(crate) type Stations<T> = [T; 5];

/// The middle of the stations' boxes.
pub(crate) const MIDDLE: Stations<f64> = [1.0, 0.4, 0.5, 1.2, 0.9];

/// The L-shaped prism `[0, w] × [0, d]` less `[v, w] × [e, d]`, `h` tall,
/// turned: every plane's normal is the middle member's own.
pub(crate) fn ell<T: Decide + crate::props::AtRestPolicy>(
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
pub(crate) fn in_ell([w, v, e, d, h]: Stations<f64>, turn: Turn, q: [f64; 3]) -> (bool, f64) {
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
/// Red at ε 1e-9 where the edge is met on the lower end of the lines' gap
/// alone: 24 of 6,491 then read `In` a metre and a half outside. At the least
/// ε that defect turns about one point in 40,000 here, so a run seldom shows
/// it; at 1e-6 the prism's planes are parallel to these rays, and nothing
/// near the defect is asked.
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

pub(crate) fn misread(eps: f64) -> impl Iterator<Item = (Turn, [f64; 3])> {
    MISREAD.into_iter().map(move |((a, b), (x, off, about))| {
        beside_the_edge((a / eps, b / eps), (x, off * eps, about))
    })
}

/// **The points a lower bound misread are outside.**
///
/// Red where the edge is met on the lower end of the gap alone, at ε 1e-9
/// and at the least ε, each on its own points. At 1e-6 it holds nothing.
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
/// Red as [`the_points_a_lower_bound_misread_are_outside`] is, and at the
/// same ε.
#[test]
fn the_points_a_lower_bound_misread_are_outside_over_a_box() {
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    for (turn, q) in misread(eps) {
        let over = read_over(3.0 * eps, turn, q, band);
        assert_eq!(over.ok(), Some(SolidContainment::Out), "{q:?}");
    }
}

/// **A line edge is passed on its distance's lower bound, met on the
/// upper, and else unplaced** ([`Reach::of_line`]), and only the unplaced
/// one leaves an escalation. At every ε. Red where either bound is read
/// alone, and where the distance is asked for its sign (5 ε is met and
/// leaves one).
#[test]
fn a_distance_is_passed_on_its_lower_bound_and_met_on_its_upper() {
    let band = Band::linear(Tol::witness()).unwrap();
    let read = |lo: f64, hi: f64| {
        let ends = [lo, hi].map(|m| m * band.zero());
        match Reach::of_line(ends, SCHEDULE_ROWS, band) {
            Reach::Past => "past",
            Reach::Within(gap) if gap.is_zero() => "zero",
            Reach::Within(_) => "in band",
            Reach::Unplaced(_) => "unplaced",
        }
    };
    for (lo, hi, want) in [
        (11.0, 32.0, "past"),
        (0.0, 0.5, "zero"),
        (0.5, 5.0, "in band"),
        (5.0, 5.0, "in band"),
        (0.0, 32.0, "unplaced"),
        (5.0, 32.0, "unplaced"),
    ] {
        let frame = geom_core::k_stats::Bracket::open();
        assert_eq!(read(lo, hi), want, "{lo} to {hi}");
        let open = frame.finish().escalations.len();
        assert_eq!(open, usize::from(want == "unplaced"), "{lo} to {hi}");
    }
}

/// **A line edge whose one bound places it over a box leaves no
/// escalation of the other** ([`Reach::of_line`]). An enclosure is met
/// ends by ends, so a loose reading of one pair widens the lower bound
/// upwards and the upper one downwards: a box of cut heights read
/// `[0.5 ε, 0.17]` and `[0, 0.5 ε]` for an edge half an ε off. At every ε.
/// Red where the two bounds are two decisions.
#[test]
fn a_loose_bound_beside_the_one_that_places_the_edge_leaves_nothing() {
    use geom_core::Interval;
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    let of = |lo: f64, hi: f64| Interval::from_bounds(lo * eps, hi * eps);
    for (near, far, want) in [
        (of(0.5, 1e6), of(0.0, 0.5), "met"),
        (of(5.0, 1e6), of(0.0, 5.0), "met"),
        (of(20.0, 1e6), of(0.0, 21.0), "past"),
        (of(0.5, 1e6), of(0.0, 21.0), "unplaced"),
    ] {
        let frame = geom_core::k_stats::Bracket::open();
        let read = match Reach::of_line([near, far], SCHEDULE_ROWS, band) {
            Reach::Past => "past",
            Reach::Within(_) => "met",
            Reach::Unplaced(_) => "unplaced",
        };
        let left = frame.finish();
        assert_eq!(read, want, "{near:?}, {far:?}");
        let open = usize::from(want == "unplaced");
        assert_eq!(left.escalations.len(), open, "{near:?}, {far:?}");
        assert_eq!(left.verdicts.len(), 1 - open, "{near:?}, {far:?}");
    }
}

/// The unit brick, and the ray from `(x, 0, 1)`, a point of the line of its
/// edge along `x`, back along that edge and into the brick, leaning off the
/// edge so little that where the two come closest is enclosed some bands
/// wide about the ray's start. At ε 1e-6 no lean does that and still crosses
/// the brick's planes, and the start is only near the edge's line.
fn from_the_edges_line(x: f64) -> Result<Option<Strict>, RayFault<PointInSolidError>> {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let body = crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let sel = SolidFaces::of_body(&body).unwrap();
    let geos: Vec<_> = sel
        .faces()
        .iter()
        .map(|&f| (f, face_geo(&body, f, &sel.charts, band).unwrap()))
        .collect();
    let q = Point3::new(x, 0.0, 1.0);
    let ball = selection_ball(&body, sel.faces(), q, band).unwrap();
    let lean = (5e-17 / eps).max(50.0 * eps);
    let d = UnitVec3::along(Vec3::new(-1.0, lean, -lean));
    if eps < 1e-7 {
        let kept = 10.0 * eps;
        let straddles = crate::census::line_passes(
            &body,
            (q, d, ball.radius() * 2.0),
            body.edges().map(|(e, _)| e),
        )
        .iter()
        .any(|p| p.gap[0] < kept && p.along[0] < -kept && p.along[1] > kept);
        assert!(straddles, "the edge's line is passed about the start");
    }
    cast_ray(&body, &RayFaces::every(&geos), ball, d, band)
}

/// **An edge whose line the ray may pass at its start, two metres past the
/// edge's end, costs the ray nothing**: it goes on into the brick, and reads
/// its start outside. Red at ε 1e-9 and at the least ε where a straddling
/// start is asked before the edge's ends.
#[test]
fn a_start_straddling_an_edges_line_past_its_end_still_reads_its_side() {
    let read = from_the_edges_line(3.0);
    assert!(matches!(read, Ok(Some(Strict::Out))), "{read:?}");
}

/// **A ray that may meet an edge at its own start ends unsettled**, since a
/// narrower box may place the passage. Red at ε 1e-9 and at the least ε where
/// it ends as a graze, which claims that no member reads a side.
#[test]
fn a_start_straddling_an_edge_it_may_meet_ends_the_ray_unsettled() {
    let read = from_the_edges_line(0.5);
    let straddles = Band::linear(Tol::witness()).unwrap().zero() < 1e-7;
    match read {
        Err(RayFault::Unsettled) => {}
        Err(_) if !straddles => {}
        other => panic!("{other:?}"),
    }
}

/// A brick, a start a few bands from one of its edges, and the ray of the
/// schedule that starts there: the edge anywhere along it, next to a vertex
/// among them, and the brick as thick as it is long or a few bands thin, so
/// that the start is near two edges.
fn beside_a_bricks_edge(
    draw: &mut geom_core::test_support::members::Draw,
    k: usize,
    eps: f64,
) -> ([f64; 3], [f64; 3]) {
    let far = [1.0, 0.7, draw.pick(&[0.4, 0.4, 60.0 * eps, 25.0 * eps])];
    let axis = draw.pick(&[0usize, 1]);
    let mut at: [f64; 3] = core::array::from_fn(|i| draw.pick(&[0.0, far[i]]));
    at[axis] = far[axis] * draw.pick(&[0.2, 0.5, 0.37]);
    if draw.pick(&[true, false]) {
        at[axis] = draw.pick(&[-1.0, 0.0, 1.0, 1.0]) * draw.pick(&[2.0, 8.0, 14.0, 40.0]) * eps;
    }
    let d = SCHEDULE[k].normalize();
    let e = [Vec3::unit_x(), Vec3::unit_y()][axis];
    let n = d.cross(e).normalize()
        * (draw.pick(&[-1.0, 1.0]) * draw.pick(&[0.5, 4.0, 8.0, 9.9, 10.5, 13.0]));
    let back = draw.pick(&[-1.0, 1.0]) * draw.pick(&[0.0, 9.5, 10.0, 10.5, 13.0]);
    let q = Point3::new(at[0], at[1], at[2]) + (n + d * back) * eps;
    (far, [q.x, q.y, q.z])
}

/// **A point's side over a box is every member's, where a ray of it starts
/// about the passage of an edge**: an edge that the first ray runs nearly along,
/// its start from inside the band of the edge to past it, and before the
/// passage, in it and after; and an edge of a brick
/// ([`beside_a_bricks_edge`]). A member's ray that starts in the passage ends
/// unsettled ([`edge_gap::start`]), and another of its rays then has to read
/// the side: a member that none served would refuse inside a box that answers.
#[test]
fn a_start_about_an_edges_passage_reads_over_a_box_as_its_members_do() {
    use geom_core::Interval;
    use geom_core::test_support::members::{Draw, Tally, trial};
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let mut draw = Draw(0x0a0d_1801);
    fn read<T: Decide + crate::props::AtRestPolicy>(
        body: &Body<T>,
        q: Point3<T>,
    ) -> Option<SolidContainment> {
        let tol = Tol::witness();
        let sel = SolidFaces::of_body(body).ok()?;
        point_in_solid_faces(&sel, q, Band::linear(tol).unwrap(), tol).ok()
    }
    let mut tally = Tally::default();
    for _ in 0..300 {
        let mut lean =
            || draw.pick(&[-1.0, 1.0]) * draw.pick(&[1e-18, 3e-18, 1e-17, 3e-17, 1e-16]) / eps;
        let lean = (lean(), lean());
        let width = 1e-16 / lean.0.abs().max(lean.1.abs());
        let off = draw.pick(&[3.0, 9.0, 10.5, 11.0, 12.0, 14.0, 20.0]) * eps;
        // Square to the lean, so that the two lines come closest where the start is.
        let about = lean.1.atan2(lean.0) + draw.pick(&[-1.0, 1.0]) * core::f64::consts::FRAC_PI_2;
        let (turn, [x, y, z]) = beside_the_edge(lean, (0.4, off, about));
        let back = draw.pick(&[-1.0, 1.0]) * draw.pick(&[0.0, 5.0, 10.0, 11.0, 20.0]) * eps
            + draw.pick(&[-1.0, -0.3, 0.0, 0.3, 1.0]) * width;
        let x = x + 1.5 - back;
        let half = draw.pick(&[0.3, 3.0]) * eps;
        let at = |p| Point3::new(x + p, y, z);
        let member = ell(MIDDLE, turn, tol);
        let over = ell(MIDDLE.map(Interval::from_f64), turn, tol);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let c = Interval::from_f64;
                read(&over, Point3::new(c(x) + p, c(y), c(z)))
            },
            |p| read(&member, at(p)),
            || format!("lean {lean:?} off {off:e} about {about} back {back:e} ±{half:e}"),
        );
    }
    // At 1e-6 the prism's planes are parallel to these rays, and few boxes answer.
    tally.holds("a start about a nearly parallel edge's passage", 1);
    let mut tally = Tally::default();
    for _ in 0..500 {
        let (far, q) = beside_a_bricks_edge(&mut draw, 0, eps);
        let half = draw.pick(&[0.05, 0.3, 3.0]) * eps;
        let along = SCHEDULE[0].normalize();
        fn at<T: Decide>(q: [f64; 3], along: Vec3<f64>, p: T) -> Point3<T> {
            let f = T::from_f64;
            Point3::new(
                f(q[0]) + f(along.x) * p,
                f(q[1]) + f(along.y) * p,
                f(q[2]) + f(along.z) * p,
            )
        }
        let ends = far.map(|far| (0.0, far));
        let member = crate::test_support_fixtures::brick::<f64>(ends[0], ends[1], ends[2], tol);
        let over = crate::test_support_fixtures::brick::<Interval>(ends[0], ends[1], ends[2], tol);
        trial(
            &mut tally,
            (half, tol),
            |p| read(&over, at(q, along, p)),
            |p| read(&member, at(q, along, p)),
            || format!("brick {far:?} from {q:?} ±{half:e}"),
        );
    }
    tally.holds("a start about a brick's edge", 50);
}

/// One ray of the schedule cast from `q`, every face read: its side, or
/// which fault ended it, and whether it left an escalation.
fn one_ray<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    body: &Body<T>,
    q: Point3<T>,
    k: usize,
) -> (Result<Option<Strict>, &'static str>, bool) {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let sel = SolidFaces::of_body(body).unwrap();
    let geos: Vec<_> = sel
        .faces()
        .iter()
        .map(|&f| (f, face_geo(body, f, &sel.charts, band).unwrap()))
        .collect();
    let ball = selection_ball(body, sel.faces(), q, band).unwrap();
    let d = UnitVec3::along(SCHEDULE[k].map(T::from_f64));
    let frame = geom_core::k_stats::Bracket::open();
    let read = cast_ray(body, &RayFaces::every(&geos), ball, d, band).map_err(|e| match e {
        RayFault::Graze => "graze",
        RayFault::Unread => "unread",
        RayFault::Unsettled => "unsettled",
        RayFault::InBand(_) => "in band",
        RayFault::Blocked(_) => "blocked",
        RayFault::Fatal(_) => "fatal",
    });
    (read, !frame.finish().escalations.is_empty())
}

/// **No ray answers over a box where the same ray of a member ends at an edge
/// its start straddles.** Each ray is cast alone, over the box and at
/// members placed to a few units in the last place about where the passage's
/// near end turns. So a member that ends there goes on to its next ray as the
/// box does.
#[test]
fn a_ray_that_a_straddling_start_ends_is_no_answer_over_the_box() {
    use geom_core::Interval;
    use geom_core::test_support::members::Draw;
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let c = Interval::from_f64;
    let mut draw = Draw(0x11_234);
    // How the box's ray ended, where a member's ended unsettled; and the
    // other ways that a member refuses a ray the box's answers.
    let mut ends = std::collections::BTreeMap::<String, usize>::new();
    let mut bad = Vec::new();
    let bricks = {
        let b = [(0.0, 1.0), (0.0, 0.7), (0.0, 0.4)];
        (
            crate::test_support_fixtures::brick::<f64>(b[0], b[1], b[2], tol),
            crate::test_support_fixtures::brick::<Interval>(b[0], b[1], b[2], tol),
        )
    };
    for turn_no in 0..200 {
        let leaning = turn_no % 2 == 0;
        // The body, the start, the ray's direction, which ray.
        let (member, over, q, k) = if leaning {
            let mut lean =
                || draw.pick(&[-1.0, 1.0]) * draw.pick(&[3e-18, 1e-17, 1e-16, 1e-15]) / eps;
            let lean = (lean(), lean());
            let slope = f64::hypot(lean.0, lean.1);
            // Closest ahead of the start or behind it, nearer than the start is.
            let off = draw.pick(&[0.5, 3.0, 6.0, 9.0, 10.5, 14.0]) * eps;
            let side = draw.pick(&[-1.0, 1.0]) * core::f64::consts::FRAC_PI_2;
            let (turn, [x, y, z]) = beside_the_edge(lean, (0.5, off, lean.1.atan2(lean.0) + side));
            let along = draw.pick(&[-1.0, 1.0]) * draw.pick(&[0.0, 5.0, 10.0, 15.0]) * eps
                / slope.max(1e-9);
            (
                ell(MIDDLE, turn, tol),
                ell(MIDDLE.map(c), turn, tol),
                [x + 1.5 + along.clamp(-0.4, 0.4), y, z],
                0,
            )
        } else {
            let k = usize::try_from(draw.word() % 16).unwrap();
            let d = SCHEDULE[k].normalize();
            let axis = draw.pick(&[0usize, 1, 2]);
            let far = [1.0, 0.7, 0.4];
            let mut at = [0.0, 1.0, 2.0].map(|_: f64| draw.pick(&[0.0, 1.0]));
            at[axis] = draw.pick(&[0.2, 0.5, 0.37]);
            let at: [f64; 3] = core::array::from_fn(|i| at[i] * far[i]);
            let e = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()][axis];
            let n = d.cross(e);
            if n.norm() < 1e-3 {
                continue;
            }
            let n = n.normalize() * (draw.pick(&[-1.0, 1.0]) * draw.pick(&[0.5, 4.0, 8.0, 9.9]));
            let q = Point3::new(at[0], at[1], at[2]) + (n + d * 10.0) * eps;
            (bricks.0.clone(), bricks.1.clone(), [q.x, q.y, q.z], k)
        };
        let d = SCHEDULE[k].normalize();
        // Where a passage's near end stands at the band's edge behind the start.
        let sel = SolidFaces::of_body(&member).unwrap();
        let start = Point3::new(q[0], q[1], q[2]);
        let reach = selection_ball(&member, sel.faces(), start, band)
            .unwrap()
            .radius();
        let dir = UnitVec3::along(SCHEDULE[k]);
        let turns: Vec<f64> = crate::census::line_passes(
            &member,
            (start, dir, reach * 2.0),
            member.edges().map(|(e, _)| e),
        )
        .iter()
        .filter(|p| p.gap[0] < 10.0 * eps && p.along[0].is_finite())
        .map(|p| p.along[0] + 10.0 * eps)
        .filter(|p| p.abs() < 0.3)
        .collect();
        for p0 in turns {
            for half in [1e-6, 0.1, 1.0, 5.0] {
                let half = half * eps;
                let p = Interval::from_bounds(p0 - half, p0 + half);
                let boxed = Point3::new(
                    c(q[0]) + c(d.x) * p,
                    c(q[1]) + c(d.y) * p,
                    c(q[2]) + c(d.z) * p,
                );
                let (got, open) = one_ray(&over, boxed, k);
                let ulps = (-10..=10).map(|j| f64::from(j) * 3e-16);
                let wide = (-4..=4).map(|j| f64::from(j) * half / 4.0);
                for off in ulps.chain(wide).filter(|o| o.abs() <= half) {
                    let p = p0 + off;
                    let at = Point3::new(q[0] + d.x * p, q[1] + d.y * p, q[2] + d.z * p);
                    let (own, _) = one_ray(&member, at, k);
                    let settled = got.is_ok() && !open;
                    if own == Err("unsettled") {
                        *ends
                            .entry(format!("lean {leaning}: box {got:?} open {open}"))
                            .or_default() += 1;
                    }
                    if settled && own != got && bad.len() < 4 {
                        bad.push(format!(
                            "lean {leaning} ray {k} q {q:?} p {p:e} ±{half:e}: {got:?} / {own:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(ends.keys().all(|k| !k.contains("Ok(")), "{ends:?}, {bad:?}");
}

/// The prism over the triangle `(0, 0) (1, −w) (1, w)`, `h` tall, turned and
/// then moved by `to`: each plane through the corner of its face nearest the
/// world's origin, its normal the turned prism's own.
fn wedge((w, h): (f64, f64), turn: Turn, to: [f64; 3], tol: Tol) -> Body<f64> {
    let profile = [(0.0, 0.0), (1.0, -1.0), (1.0, 1.0)];
    let twin = prism_z::<f64>(&[(0.0, 0.0), (1.0, -w), (1.0, w)], 0.0, 1.0, tol).body;
    let mut body = Body::<f64>::new();
    let point = |x: f64, y: f64, z: f64| {
        let [a, b, c] = turned(turn, [x, y * w, z * h]);
        Point3::new(a + to[0], b + to[1], c + to[2])
    };
    prism_ops(
        &mut body,
        &profile,
        (0.0, 1.0),
        point,
        FaceGeometry::Declined,
        tol,
    );
    let vector = |v: Vec3<f64>| {
        let [x, y, z] = turned(turn, [v.x, v.y, v.z]);
        Vec3::new(x, y, z)
    };
    for (face, _) in twin.faces() {
        let Surface::Plane { frame, .. } = *twin.proven_face(face).expect_described() else {
            panic!("a prism's face is planar");
        };
        let corners = body.proven_face(face).edges();
        let corners = corners.iter().map(|edge| {
            *body
                .get_vertex(edge.ends[0])
                .and_then(|v| body.get_point(v.point))
                .expect("the turned prism shares the twin's keys")
        });
        let out = |p: &Point3<f64>| (*p - Point3::origin()).norm();
        let origin = corners
            .min_by(|a, b| out(a).total_cmp(&out(b)))
            .expect("a face has corners");
        let frame = geom::Frame::new(origin, vector(frame.axis()), vector(frame.u_ref()));
        let surface = Surface::Plane { frame };
        let sense = geom_brep::FaceSense::ALONG;
        body.set_face_surface(face, FaceSurface::New { surface, sense })
            .expect("the face takes its plane");
    }
    body
}

/// A [`wedge`], a point and the ray of the schedule from it that passes the
/// wedge's sharp edge.
pub(crate) struct Passed {
    /// The wedge's width and height.
    size: (f64, f64),
    /// The ray's direction leans off the edge by this sine, toward this
    /// azimuth.
    lean: (f64, f64),
    /// How far up the edge it is passed, how far off, and how far along the
    /// ray.
    at: (f64, f64, f64),
    /// Which ray of the schedule.
    ray: usize,
}

impl Passed {
    /// The body moved by `to`, the point, and how far outside the body it
    /// is, negative inside.
    fn placed(&self, to: [f64; 3], tol: Tol) -> (Body<f64>, [f64; 3], f64) {
        let ((w, h), (lean, azimuth), (up, off, t)) = (self.size, self.lean, self.at);
        let axis = Vec3::<f64>::unit_z();
        let round = Vec3::new(azimuth.cos(), azimuth.sin(), 0.0);
        let d = round * lean + axis * (1.0 - lean * lean).sqrt();
        let q = axis * up + d.cross(axis).normalize() * off - d * t;
        // `d` turned onto the schedule's ray, about it anyhow.
        let along = SCHEDULE[self.ray].normalize();
        let (from, onto) = (d.orthonormal_basis(), along.orthonormal_basis());
        let (from, onto) = ([from.0, from.1, d], [onto.0, onto.1, along]);
        let of = |v: Vec3<f64>| [v.x, v.y, v.z];
        let turn: Turn = core::array::from_fn(|i| {
            core::array::from_fn(|j| (0..3).map(|k| of(onto[k])[i] * of(from[k])[j]).sum())
        });
        let steep = (1.0 + w * w).sqrt();
        let outside = [
            -q.z,
            q.z - h,
            q.x - 1.0,
            (q.y - w * q.x) / steep,
            (-q.y - w * q.x) / steep,
        ]
        .into_iter()
        .fold(f64::NEG_INFINITY, f64::max);
        let q = turned(turn, of(q));
        let q = core::array::from_fn(|k| q[k] + to[k]);
        (wedge(self.size, turn, to, tol), q, outside)
    }
}

/// **A thin wedge and a point whose first ray runs nearly along its sharp
/// edge**, a corner of it up to `far` metres from the origin along each
/// axis: the body, the point, and how far outside it is, negative inside.
/// The ray passes the edge 11 ε to 100 ε off, 0.2 m to 2 m along, at a sine
/// from 12 ε.
pub(crate) fn past_a_wedges_edge(
    rng: &mut test_utils::fuzz::Rng,
    far: f64,
    tol: Tol,
) -> (Body<f64>, [f64; 3], f64) {
    let eps = tol.eps();
    let h = rng.range(0.5, 2.0);
    let passed = Passed {
        size: (rng.log_uniform(40.0 * eps, 1e-1), h),
        lean: (
            rng.log_uniform(12.0 * eps, 3e-2),
            rng.range(0.0, core::f64::consts::TAU),
        ),
        at: (
            rng.range(0.1, 0.9) * h,
            rng.log_uniform(11.0, 100.0) * eps,
            rng.range(0.2, 2.0),
        ),
        ray: 0,
    };
    passed.placed(core::array::from_fn(|_| far * rng.range(-1.0, 1.0)), tol)
}

/// **A blade 800 m long whose far end a ray meets from beside its near
/// one**, which is by the world's origin with each plane's stored point: the
/// ray passes the sharp edge 300 m to 750 m along. It is the schedule's
/// fourth, since a plane's rate along a world axis is one stored number and
/// is not rounded.
fn down_a_blade(rng: &mut test_utils::fuzz::Rng, tol: Tol) -> (Body<f64>, [f64; 3], f64) {
    let t = rng.range(300.0, 750.0);
    let thin = (40.0 * tol.eps()).max(1e-7);
    let passed = Passed {
        size: (rng.log_uniform(thin, 100.0 * thin), 800.0),
        lean: (
            rng.log_uniform(1e-4, 1e-2),
            rng.range(0.0, core::f64::consts::TAU),
        ),
        at: (t, rng.log_uniform(11.0, 1e4) * tol.eps(), t),
        ray: 3,
    };
    passed.placed(core::array::from_fn(|_| rng.range(-0.1, 0.1)), tol)
}

/// **A point by a long blade's near end is not read by its far one**: its
/// ray crosses the blade's two faces hundreds of metres on, closer together
/// than either is placed, and reads its side or nothing. *Breaks if* the
/// order goes by the two advances: a point most of a metre outside then reads
/// as inside (at the least ε).
#[test]
fn a_point_by_a_long_blades_near_end_is_not_read_by_its_far_one() {
    let tol = Tol::witness();
    let mut rng = test_utils::fuzz::Rng::from_seed(5);
    let (mut read, mut wrong) = (0, 0);
    for _ in 0..400 {
        let (body, [x, y, z], outside) = down_a_blade(&mut rng, tol);
        if outside.abs() < 11.0 * tol.eps() {
            continue;
        }
        read += 1;
        let (side, _) = one_ray(&body, Point3::new(x, y, z), 3);
        let truth = if outside > 0.0 {
            Strict::Out
        } else {
            Strict::In
        };
        wrong += usize::from(matches!(side, Ok(Some(got)) if got != truth));
    }
    println!("{read} read, {wrong} wrong");
    assert!(read > 300, "{read}");
    assert_eq!(wrong, 0, "of {read}");
}

/// How `draws` such points read, those clear of the boundary: `[right,
/// refused, wrong]`.
fn sides_past_a_wedges_edge(seed: u64, draws: usize, far: f64) -> [usize; 3] {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut rng = test_utils::fuzz::Rng::from_seed(seed);
    let mut read = [0; 3];
    for _ in 0..draws {
        let (body, [x, y, z], outside) = past_a_wedges_edge(&mut rng, far, tol);
        if outside.abs() < 11.0 * band.zero() {
            continue;
        }
        let truth = if outside > 0.0 {
            SolidContainment::Out
        } else {
            SolidContainment::In
        };
        read[match point_in_solid(&body, Point3::new(x, y, z), band, tol) {
            Ok(got) if got == truth => 0,
            Err(_) => 1,
            Ok(_) => 2,
        }] += 1;
    }
    read
}

/// **A ray past a thin wedge's edge does not order its two faces by
/// rounding**: it crosses them closer together than either crossing is
/// placed along it, at cosines down to 1e-11, and the point reads its side.
/// *Breaks if* two planes' crossings are ordered by their advances, which
/// read the way out before the way in and a point metres outside as inside;
/// or, for a wedge far out, by advances whose levers are counted from the
/// ray's origin, not the world's (at the least ε).
#[test]
fn a_ray_past_a_thin_wedges_edge_does_not_order_its_faces_by_rounding() {
    for (seed, far) in [(3, 0.0), (15, 800.0)] {
        let [right, refused, wrong] = sides_past_a_wedges_edge(seed, 1_000, far);
        println!("out to {far} m: {right} right, {refused} refused, {wrong} wrong");
        assert_eq!(wrong, 0, "out to {far} m");
        assert!(
            right > 900,
            "out to {far} m: {right} right, {refused} refused"
        );
    }
}
