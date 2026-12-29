//! **A certified carrier runs its section's arc once** (C2's limb 3,
//! `ssi::onward`): one that backs up along the section by more than ε
//! refuses typed, and one that backs up by less certifies, at every door
//! that reads the uniqueness of an arc.
//!
//! The carriers are the segment of a straight section on a C¹ quadratic
//! whose two turns are hairpins `0.8 ε` wide, so each lies within ε of
//! both surfaces everywhere, and its speed is never zero. Only which way
//! it runs differs.
//!
//! A carrier has room beside its section: ε where the surfaces cross
//! square, and ε over the sine of their angle elsewhere. So it may run
//! back while it crosses that room, square to the section at the middle of
//! each span (the slants and the chevrons), and a second turn may lie wide
//! of the first by more than 2 ε. Only the section's own direction and the
//! tube's sine tell either.
//!
//! Red under:
//!
//! - the reading left out (every reversal), or taken at the carrier's
//!   stations alone (every reversal between them);
//! - a carrier refused for backing up at all (`0.9 ε`, and the chevrons'
//!   half);
//! - the reading taken along each span's own tangent (the slants);
//! - the reading left out at the stated tube, or at a wall's (its
//!   chevron);
//! - the tube's sine left out of how far apart two turns can lie (the
//!   spiral).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::test_support::hairpin::{flat_and_bowl, hairpin, rounds};
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::ssi::OneArcRefusal;
use geom_brep::{AnalyticRung3Refusal, PlaneNurbsRefusal};
use geom_core::spline::KnotVector;
use geom_core::test_support::fixture_lever;
use geom_core::{Point3, Vec3};

use crate::shared::tol::band;

/// The segment every carrier runs, on the planes `x = 0` and `y = 0`.
const SEGMENT: (Point3<f64>, Point3<f64>) =
    (Point3::new(0.0, 0.0, 0.25), Point3::new(0.0, 0.0, 1.25));

fn plane(normal: Vec3<f64>, along: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), normal, along),
    }
}

/// A flat bilinear wall through four corners, rows then columns.
fn wall(corners: [Point3<f64>; 4]) -> NurbsSurface<f64> {
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    NurbsSurface::new(knots(), knots(), corners.to_vec(), vec![1.0; 4]).unwrap()
}

/// Two walls crossing square along the diagonal [`DIAGONAL`], off both
/// charts' rows: the flat unit square, and a vertical one.
fn walls() -> (NurbsSurface<f64>, NurbsSurface<f64>) {
    let flat = |x, y| Point3::new(x, y, 0.0);
    let up = |t: f64, z| Point3::new(0.1 + 0.6 * t, 0.1 + 0.8 * t, z);
    (
        wall([
            flat(0.0, 0.0),
            flat(0.0, 1.0),
            flat(1.0, 0.0),
            flat(1.0, 1.0),
        ]),
        wall([up(-0.1, -0.5), up(-0.1, 0.5), up(1.1, -0.5), up(1.1, 0.5)]),
    )
}

/// The segment the two walls' carriers run.
const DIAGONAL: (Point3<f64>, Point3<f64>) =
    (Point3::new(0.1, 0.1, 0.0), Point3::new(0.7, 0.9, 0.0));

/// The 45° cone about `z` whose ruling in `y = 0` is the segment turned
/// onto it.
fn cone() -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
    ))
}

/// What a door said of how the carrier runs: that it certified, or the
/// cause it refused the arc by; [`None`] where an earlier limb refused.
type Said = Result<(), Option<OneArcRefusal>>;

/// Whether an earlier limb refused, at the least ε, where a few of these
/// poses lie under what the limbs before the arc's resolve: the padding of
/// a tube's boxes, and the rounds of knots in a wall's image.
fn unread_at_the_least_eps(said: &Said) -> bool {
    matches!(said, Err(None)) && band().zero() <= test_utils::least_eps()
}

fn analytic(c: &NurbsCurve3<f64>, a: &Surface<f64>, b: &Surface<f64>) -> Said {
    let certified = geom_brep::analytic_rung3(c, (0.0, 1.0), a, b, band());
    certified.map(|_| ()).map_err(|e| match e {
        AnalyticRung3Refusal::TubeNotOneArc { cause, .. } => Some(cause),
        _ => None,
    })
}

fn chart(got: Result<geom_brep::PlaneNurbsLimbs<f64>, PlaneNurbsRefusal>) -> Said {
    got.map(|_| ()).map_err(|e| match e {
        PlaneNurbsRefusal::TubeNotOneArc { cause, .. } => Some(cause),
        _ => None,
    })
}

/// Whether a door refuses the carrier for how it runs: surely back, or not
/// surely once.
fn not_once(said: &Said) -> bool {
    matches!(
        said,
        Err(Some(
            OneArcRefusal::ComesBack { .. } | OneArcRefusal::TurnsBack { .. }
        ))
    )
}

/// The four tubes' doors on one reversal, by name: two planes, whose
/// section states its tube; a cone and a plane through a ruling, whose
/// tube is the ℝ³ chain; a plane and a wall; two walls.
fn doors(back: f64, from: f64) -> [(&'static str, Said); 4] {
    let width = 0.8 * band().zero();
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let straight = hairpin(SEGMENT, x, width, back, from);
    let turned = |p: Point3<f64>| Point3::new(p.z, 0.0, p.z);
    let ruling = hairpin((turned(SEGMENT.0), turned(SEGMENT.1)), y, width, back, from);
    let (flat, upright) = walls();
    let diagonal = Curve3::Nurbs(Arc::new(hairpin(DIAGONAL, z, width, back, from)));
    let across = Surface::Plane {
        frame: geom::Frame::new(
            DIAGONAL.0,
            Vec3::new(0.8, -0.6, 0.0),
            Vec3::new(0.6, 0.8, 0.0),
        ),
    };
    let lever = || fixture_lever(1.0);
    [
        (
            "two planes",
            analytic(&straight, &plane(x, y), &plane(y, z)),
        ),
        (
            "a cone and a plane",
            analytic(&ruling, &cone(), &plane(y, z)),
        ),
        (
            "a plane and a wall",
            chart(geom_brep::plane_nurbs_limbs(
                &diagonal,
                (0.0, 1.0),
                &across,
                &flat,
                lever(),
                band(),
            )),
        ),
        (
            "two walls",
            chart(geom_brep::nurbs_pair_limbs(
                &diagonal,
                (0.0, 1.0),
                &flat,
                &upright,
                lever(),
                band(),
            )),
        ),
    ]
}

/// A reversal past ε refuses at every door, naming a fall past ε
/// and no more than the reversal; the straight carrier and one that backs up within ε
/// certify.
#[test]
fn a_carrier_backs_up_by_eps_at_most() {
    let eps = band().zero();
    for back in [0.0, 0.9 * eps] {
        for (door, said) in doors(back, 0.5) {
            assert_eq!(said, Ok(()), "{door}, backing up {:.1} ε", back / eps);
        }
    }
    for back in [2.0 * eps, 1e-3, 0.2] {
        for (door, said) in doors(back, 0.5) {
            let Err(Some(OneArcRefusal::ComesBack { by })) = said else {
                panic!("{door} refuses a carrier backing up {back:e} m: {said:?}");
            };
            assert!(
                by > eps && by <= back + eps,
                "{door} reads {by:e} m of a reversal of {back:e} m"
            );
        }
    }
}

/// The same beside either end of the carrier.
#[test]
fn a_carrier_does_not_back_up_beside_an_end() {
    for from in [0.0, 0.875] {
        for back in [2.0 * band().zero(), 0.05] {
            for (door, said) in doors(back, from) {
                assert!(
                    matches!(said, Err(Some(OneArcRefusal::ComesBack { .. }))),
                    "{door} refuses a reversal of {back:e} m at {from} of the way: {said:?}"
                );
            }
        }
    }
}

/// Half the angle the shallow pairs cross at.
const TILT: f64 = 0.05;

/// The segment [`SEGMENT`] run by a chevron across the section at its
/// middle: it leans over, turns back along the section by `fall` ε while
/// it crosses 30 ε to the other side, and goes on. `along` and `across`
/// place it; it stays within ε of both surfaces that lean [`TILT`] either
/// way from holding `across`.
fn chevron(along: Vec3<f64>, across: Vec3<f64>, fall: f64) -> NurbsCurve3<f64> {
    let eps = band().zero();
    let m = 0.75;
    let net = [
        (0.25, -19.0),
        (m - 8.0 * eps, -19.0),
        (m + fall * eps, -11.0),
        (m, 19.0),
        (1.25, 19.0),
    ];
    let control = net
        .iter()
        .map(|&(a, w)| Point3::origin() + along * a + across * (w * eps))
        .collect();
    let knots = vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0];
    NurbsCurve3::new(
        KnotVector::clamped(knots, 1).unwrap(),
        control,
        vec![1.0; 5],
    )
    .unwrap()
}

/// At a shallow crossing a carrier that turns back along the section by
/// more than ε, and never comes back beside itself, refuses at a section
/// that states its tube and at a wall's; at half that fall it certifies.
/// An ℝ³ chain and two walls' refuse this carrier on their own boxes,
/// whose axis its second leg turns nearly square to the section.
#[test]
fn a_carrier_turns_back_along_no_shallow_section() {
    let (y, z) = (Vec3::unit_y(), Vec3::unit_z());
    let (sin, cos) = TILT.sin_cos();
    // Two planes about the `z` axis, leaning either way from `x = 0`.
    let leaning = |sign: f64| plane(Vec3::new(cos, sign * sin, 0.0), z);
    let at = |a: f64, w: f64| Point3::new(sin * w, cos * w, a);
    let sheet = wall([at(0.0, -1.0), at(0.0, 1.0), at(2.0, -1.0), at(2.0, 1.0)]);
    let doors = |fall: f64| -> [(&'static str, Said); 2] {
        let net = chevron(z, y, fall);
        let carrier = Curve3::Nurbs(Arc::new(net.clone()));
        [
            ("two planes", analytic(&net, &leaning(1.0), &leaning(-1.0))),
            (
                "a plane and a wall",
                chart(geom_brep::plane_nurbs_limbs(
                    &carrier,
                    (0.0, 1.0),
                    &leaning(1.0),
                    &sheet,
                    fixture_lever(1.0),
                    band(),
                )),
            ),
        ]
    };
    for (door, said) in doors(0.6) {
        assert_eq!(said, Ok(()), "{door}, falling back 0.6 ε");
    }
    for (door, said) in doors(1.2) {
        assert!(not_once(&said), "{door}, falling back 1.2 ε: {said:?}");
    }
}

/// Two turns of a section, the second wide of the first by more than two
/// points within ε of a square crossing could be, refuse; one turn
/// certifies.
#[test]
fn a_carrier_runs_no_second_turn_wide_of_the_first() {
    let eps = band().zero();
    // A flat cone about `z`, a metre under its apex's plane at radius 1.
    let half = core::f64::consts::FRAC_PI_2 - 2.0 * TILT;
    let z = 1.0 / half.tan();
    let flat = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(half),
    ));
    let at = Point3::new(0.0, 0.0, z);
    let level = Surface::Plane {
        frame: geom::Frame::new(at, Vec3::unit_z(), Vec3::unit_x()),
    };
    // From `from` ε wide of the circle to `to`.
    let spiral = |turns: f64, arcs: usize, (from, to): (f64, f64)| {
        let axes = (Vec3::unit_x(), Vec3::unit_y());
        let c = rounds(at, axes, 1.0, turns * core::f64::consts::TAU, arcs);
        let last = (c.control().len() - 1) as f64;
        let wide = |(i, p): (usize, &Point3<f64>)| {
            let grown = 1.0 + eps * (from + (to - from) * i as f64 / last);
            // Along the bisector of the two surfaces.
            let up = eps * (from + (to - from) * i as f64 / last) * TILT.tan();
            Point3::new(p.x * grown, p.y * grown, p.z + up)
        };
        NurbsCurve3::new(
            c.knot_values().clone(),
            c.control().iter().enumerate().map(wide).collect(),
            c.weights().to_vec(),
        )
        .unwrap()
    };
    assert_eq!(
        analytic(&spiral(1.0, 12, (0.0, 0.0)), &level, &flat),
        Ok(())
    );
    // On one side of the section, and from one edge of the tube to the
    // other, `1 / sin(θ/2)` ε either way.
    let edge = 0.9 / TILT.sin();
    for wide in [(0.0, 8.0), (-edge, edge)] {
        let two = analytic(&spiral(2.0, 24, wide), &level, &flat);
        assert!(not_once(&two), "two turns, {wide:?} ε wide: {two:?}");
    }
}

/// The segment [`SEGMENT`] with one cubic span in its middle that runs
/// back along `along` by `(2 w - eta) / slope` while it crosses from `-w`
/// to `w` along `across`, and at whose middle parameter the tangent is
/// nearly square to `along`, and slightly forward: monotone along that
/// tangent, and backward everywhere else. Returned with its fall.
fn slant(along: Vec3<f64>, across: Vec3<f64>, w: f64, slope: f64) -> (NurbsCurve3<f64>, f64) {
    let eta = 0.5 * w;
    let fall = (2.0 * w - eta) / slope;
    let m = 0.75;
    // `B0 + D (4 (s - 1/2)^3 + 1/2) + E s` over the middle span.
    let (d, e) = ((-fall, slope * fall), (0.5 * slope * eta, eta));
    let from = (m + 0.5 * fall, -w);
    let span = [(0.0, 0.0), (1.0, 1.0 / 3.0), (0.0, 2.0 / 3.0), (1.0, 1.0)]
        .map(|(a, b)| (from.0 + a * d.0 + b * e.0, from.1 + a * d.1 + b * e.1));
    let line = |p: (f64, f64), q: (f64, f64)| {
        [1.0 / 3.0, 2.0 / 3.0].map(|t| (p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1)))
    };
    let (start, end) = ((0.25, -w), (1.25, w));
    let mut net = vec![start];
    net.extend(line(start, span[0]));
    net.extend(span);
    net.extend(line(span[3], end));
    net.push(end);
    let control: Vec<_> = net
        .iter()
        .map(|&(a, b)| Point3::origin() + along * a + across * b)
        .collect();
    let mut knots = vec![0.0; 4];
    // Between two of the cover's own cuts, which are thirty-seconds.
    knots.extend([0.38; 3]);
    knots.extend([0.4; 3]);
    knots.extend([1.0; 4]);
    let weights = vec![1.0; control.len()];
    let knots = KnotVector::clamped(knots, 3).unwrap();
    (NurbsCurve3::new(knots, control, weights).unwrap(), fall)
}

/// **A fall is not hidden by the room a carrier has beside the section.**
/// A span that runs back along the section, and at its middle runs nearly
/// square to it, refuses at every tube, where the surfaces cross square
/// and where they cross at 0.1, 0.01 and 0.001 rad.
#[test]
fn a_carrier_that_backs_up_while_it_crosses_the_tube_refuses() {
    let eps = band().zero();
    let (y, z) = (Vec3::unit_y(), Vec3::unit_z());
    let mut missed = Vec::new();
    for (tilt, slope) in [
        (core::f64::consts::FRAC_PI_4, 1e-2),
        (core::f64::consts::FRAC_PI_4, 1e-4),
        (0.05, 2.5),
        (0.05, 0.1),
        (0.005, 2.5),
        (0.0005, 2.5),
    ] {
        let (sin, cos) = f64::sin_cos(tilt);
        let leaning = |sign: f64| plane(Vec3::new(cos, sign * sin, 0.0), z);
        let at = |sign: f64, a: f64, w: f64| Point3::new(-sign * sin * w, cos * w, a);
        let sheet = |sign: f64| {
            let at = |a, w| at(sign, a, w);
            wall([at(0.0, -1.0), at(0.0, 1.0), at(2.0, -1.0), at(2.0, 1.0)])
        };
        let (net, fall) = slant(z, y, 0.9 * eps / sin, slope);
        let carrier = Curve3::Nurbs(Arc::new(net.clone()));
        let (one, two) = (leaning(1.0), leaning(-1.0));
        let lever = || fixture_lever(1.0);
        let doors = [
            ("two planes", analytic(&net, &one, &two)),
            (
                "a plane and a wall",
                chart(geom_brep::plane_nurbs_limbs(
                    &carrier,
                    (0.0, 1.0),
                    &one,
                    &sheet(-1.0),
                    lever(),
                    band(),
                )),
            ),
            (
                "two walls",
                chart(geom_brep::nurbs_pair_limbs(
                    &carrier,
                    (0.0, 1.0),
                    &sheet(1.0),
                    &sheet(-1.0),
                    lever(),
                    band(),
                )),
            ),
        ];
        for (door, said) in doors {
            let by = fall / eps;
            // Two walls' tube is not proved one arc about this carrier's
            // images, and says that first.
            let named = matches!(said, Err(Some(OneArcRefusal::ComesBack { .. })))
                || (door == "two walls" && said.is_err())
                || unread_at_the_least_eps(&said);
            missed.extend(
                (!named).then(|| format!("{door}, tilt {tilt}, falls {by:.1} ε: {said:?}")),
            );
        }
    }
    assert!(missed.is_empty(), "not refused for its fall: {missed:#?}");
}

/// The circle two spline charts cross in, where neither chart's period
/// would show a second turn: one turn is an edge, run either way, and so is
/// one past its own start by less than ε; past ε it is not, nor a second
/// turn.
#[test]
fn a_loop_on_two_charts_runs_one_turn() {
    use core::f64::consts::TAU;
    let eps = band().zero();
    let [flat, bowl] = flat_and_bowl();
    let read = |turn: f64| {
        let axes = (Vec3::unit_x(), Vec3::unit_y());
        let arcs = (24.0 * turn.abs() / TAU).ceil() as usize;
        let net = rounds(Point3::origin(), axes, 1.0, turn, arcs);
        chart(geom_brep::nurbs_pair_limbs(
            &Curve3::Nurbs(Arc::new(net)),
            (0.0, 1.0),
            &flat,
            &bowl,
            fixture_lever(1.0),
            band(),
        ))
    };
    for turn in [TAU, -TAU, TAU + 0.5 * eps, TAU + 0.9 * eps] {
        let said = read(turn);
        let past = turn > TAU;
        assert!(
            said.is_ok() || (past && unread_at_the_least_eps(&said)),
            "{turn} rad: {said:?}"
        );
    }
    for turn in [TAU + 1.1 * eps, TAU + 2.0 * eps, 2.0 * TAU] {
        let said = read(turn);
        assert!(
            matches!(said, Err(Some(OneArcRefusal::ComesBack { .. })))
                || (turn < 2.0 * TAU && unread_at_the_least_eps(&said)),
            "{turn} rad: {said:?}"
        );
    }
}
