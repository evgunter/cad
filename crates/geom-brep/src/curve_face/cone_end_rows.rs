//! **An arc's end beside a crossing of a cone** (C5's end rule and its end
//! pass; `cross::owed_ends`, `Span::place_root`): the end is read by the
//! cone's elevation, and the run from a root to it by the cone's reach over
//! that run (`carrier_distance::reach_over`), so an end on the cone holds its
//! meeting and an end in the band's gap is refused. A random arc seldom ends
//! near a crossing, and an arc that a split leaves always does, so these arcs
//! are aimed at the crossings. Each answer is judged against the exact oracle
//! ([`settled_outside`]).

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_4, TAU};

use geom::{Curve3, Surface};
use geom_core::{Band, Point3, Size, Vec3};
use test_utils::fuzz;

use super::conic_oracle::{exact, settled_outside, unit};
use super::cross::{CrossRefusal, Crossings, MeetingKind};
use super::{Pose, cross};
use crate::curve_pair::Span;

pub(super) fn band(eps: f64) -> Band {
    Band::new(eps, 10.0 * eps).unwrap()
}

pub(super) fn cone(apex: Point3<f64>, axis: Vec3<f64>, half_angle: f64) -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(apex, axis, axis.orthonormal_basis().0),
        geom::ConeSlope::fixture_half_angle(half_angle),
    ))
}

/// The circle or ellipse of semi-axes `a` along `u` and `b`.
pub(super) fn conic(centre: [f64; 3], u: [f64; 3], v: [f64; 3], (a, b): (f64, f64)) -> Curve3<f64> {
    let (u, v) = (Vec3::from_array(u), Vec3::from_array(v));
    let frame = geom::Frame::new(Point3::from_array(centre), u.cross(v).normalize(), u);
    if a.to_bits() == b.to_bits() {
        return Curve3::Circle(geom::Circle::new(frame, Size::fixture(a)));
    }
    Curve3::Ellipse(geom::Ellipse::new(
        frame,
        Size::fixture(a),
        Size::fixture(b),
    ))
}

/// Whether what `cross` answers on `arc` holds against the oracle: `Ok(true)`
/// answered, `Ok(false)` refused. An end within a five hundredth of the
/// band's zero reads either side.
pub(super) fn judged(
    read: &Result<Crossings<f64>, CrossRefusal<f64>>,
    (carrier, surface): (&Curve3<f64>, &Surface<f64>),
    arc: (f64, f64),
    eps: f64,
) -> Result<bool, String> {
    let truth = exact::truth(carrier, surface);
    let Ok(answer) = read else {
        return Ok(false);
    };
    if matches!(answer.pose, Pose::Lies(_)) {
        let at = |k: u32| arc.0 + (arc.1 - arc.0) * f64::from(k) / 64.0;
        let far = (0..=64).map(|k| truth.distance_at(at(k)).abs());
        let far = far.fold(0.0, f64::max);
        return (far <= 1.002 * eps)
            .then_some(true)
            .ok_or_else(|| format!("lies on the cone, {far:e} m off it"));
    }
    let edge = Band::new(1.002 * eps, 10.0 * eps).unwrap();
    let distance = |t| truth.distance_at(t);
    settled_outside(
        &answer.meetings,
        &[],
        (&truth.roots, distance),
        carrier,
        arc,
        edge,
    )
    .map(|()| true)
}

/// **An arc that starts in the band's gap of a cone is refused at that end,
/// and nowhere else**: a unit circle level with the unit section of a cone
/// of slope 1, set off by its radius, so the two cross steeply at `2π/3`.
/// The arc starts three bands off the cone, short of the crossing or past it.
///
/// Mutant: a conic's end in the gap of a cone read as off it, red.
#[test]
fn an_arc_starting_in_the_gap_of_a_cone_is_refused_at_that_end() {
    use crate::curve_pair::SpanEnd;
    let surface = cone(Point3::origin(), Vec3::unit_z(), FRAC_PI_4);
    let circle = conic(
        [1.0, 0.0, 1.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        (1.0, 1.0),
    );
    for eps in [1e-6, 1e-9, 1.37e-12] {
        for side in [-1.0, 1.0] {
            // The distance from the cone falls by `√(3/8)` a radian there.
            let start = TAU / 3.0 + side * 3.0 * eps / 0.375_f64.sqrt();
            let read = cross(
                &Span::new(&circle, (start, start + 0.3)),
                &surface,
                band(eps),
            );
            let Err(super::cross::CrossRefusal { windows, .. }) = read else {
                panic!("ε {eps:e}, side {side}: the start is in the gap, {read:?}")
            };
            assert!(
                matches!(
                    windows.as_slice(),
                    [super::Undecided {
                        why: super::CrossWhy::End {
                            end: SpanEnd::Start,
                            ..
                        },
                        ..
                    }]
                ),
                "ε {eps:e}, side {side}: {windows:?}"
            );
        }
    }
}

/// **Three arcs of the conic roots' review**, each ending beside a shallow
/// crossing. The first starts in the band's gap and is refused on its root's
/// own reading, which is in the gap too
/// ([`an_arc_starting_in_the_gap_of_a_cone_is_refused_at_that_end`] is the end
/// refused alone). The other two start and stop on
/// the cone, and each end holds its meeting.
///
/// Mutant: a cone's end and run unread, red on the last two.
#[test]
fn an_arc_ending_at_a_shallow_crossing_of_a_cone_owes_its_ends() {
    let circle = conic(
        [
            -0.0856405144854824,
            -0.1215590063855613,
            0.02681833984377382,
        ],
        [0.5070042095537607, -0.33542525453273014, 0.7940003967986538],
        [-0.5610850109122344, 0.5708464041782848, 0.5994313917091263],
        (2.5601555795793143, 2.5601555795793143),
    );
    let flat = cone(
        Point3::new(
            0.16854928332801913,
            0.1943419513930899,
            -0.028861720558194966,
        ),
        Vec3::new(
            -0.6543172415058799,
            -0.7494154930570386,
            0.10121939653155376,
        ),
        1.4111611639981985,
    );
    let arc = (9.22358583036649, 9.22391871775135);
    let read = cross(&Span::new(&circle, arc), &flat, band(1.37e-12));
    // It refuses on its root's own split from the one beside it.
    let why = format!("{:?}", read.as_ref().map_err(|e| &e.windows));
    assert!(why.contains("ConicQuadricRead::SplitLead"), "{why}");
    for (eps, carrier, surface, arc) in [
        (
            1.37e-12,
            conic(
                [-8.729251158869888, -11.12623460722577, 1.6382397175125403],
                [
                    -0.24726175090793906,
                    -0.8877606385410031,
                    -0.3882559403218589,
                ],
                [0.67809223894473, -0.4447657721143103, 0.5851276129516403],
                (7.3154260300246685, 4.770795556658669),
            ),
            cone(
                Point3::new(
                    0.03692185537921353,
                    0.05857967796772251,
                    -0.01892241812561326,
                ),
                Vec3::new(-0.6619568396490746, -0.715523921907268, 0.22324573819056673),
                0.3496553363905259,
            ),
            (12.566433091316263, 18.84949344373357),
        ),
        (
            1e-9,
            conic(
                [-21.439170607285085, 7.758059408538777, 10.629306564342155],
                [-0.8229417599254666, 0.05204214635963304, 0.565737107474009],
                [
                    -0.3037077714007298,
                    -0.8818643570799289,
                    -0.3606616770642616,
                ],
                (24.125422148505177, 12.461309669295469),
            ),
            cone(
                Point3::new(-4.863754571457519, 7.1474070712365725, -1.8354780782627622),
                Vec3::new(0.3679670949487497, -0.4577376004502638, 0.8093679671008808),
                1.4169065057673451,
            ),
            (1.465748179688214, 4.817437127099455),
        ),
    ] {
        let read = cross(&Span::new(&carrier, arc), &surface, band(eps));
        assert_eq!(
            judged(&read, (&carrier, &surface), arc, eps),
            Ok(true),
            "{arc:?}"
        );
    }
}

/// **An arc aimed at a crossing is answered truly, or refused** (a
/// counterexample search, at ε 1e-6, 1e-9 and the least admitted). A circle
/// near square to a cone crosses it from 3ε to a third of its radius deep,
/// and each arc starts or stops at a crossing or up to 20ε off the cone
/// beside one. A third of them at least are answered, for a refusal is not
/// judged and a door that refused every arc would pass; the least share over
/// 40 seeds is 58%, so no seed comes near the floor.
///
/// Mutant: a cone's end and run unread, red at each ε.
#[test]
fn an_arc_aimed_at_a_crossing_of_a_cone_is_answered_truly_or_refused() {
    let mut rng = fuzz::start("cone_end_rows::aimed_arcs");
    for eps in [1e-6, 1e-9, 1.37e-12] {
        let (mut answered, mut refused) = (0, 0);
        for _ in 0..fuzz::scaled(40) {
            let (r, rho) = (rng.log_uniform(0.05, 5.0), rng.log_uniform(0.05, 5.0));
            let axis = unit(|lo, hi| rng.range(lo, hi));
            let across = axis.orthonormal_basis().0;
            let half_angle = rng.range(0.15, 1.42);
            let apex = Point3::origin() + unit(|lo, hi| rng.range(lo, hi));
            let deep = rng.log_uniform(3.0 * eps, 0.3 * r.min(1.0));
            let centre = apex + axis * (r / half_angle.tan()) + across * (r + deep - rho).abs();
            let lean = (4.0 * r * eps * rng.range(0.0, 1.0)).sqrt() / rho;
            let normal = (axis + unit(|lo, hi| rng.range(lo, hi)) * lean.min(0.5)).normalize();
            let carrier = Curve3::Circle(geom::Circle::new(
                geom::Frame::new(centre, normal, normal.orthonormal_basis().0),
                Size::fixture(rho),
            ));
            let surface = cone(apex, axis, half_angle);
            let truth = exact::truth(&carrier, &surface);
            for &root in &truth.roots {
                let step = 1e-7 / rho;
                let rise = truth.distance_at(root + step) - truth.distance_at(root - step);
                let slope = (rise / (2.0 * step)).abs().max(1e-9 * rho);
                let off = rng.log_uniform(1e-2, 20.0) * eps / slope;
                let aimed = root + [0.0, off, -off][rng.below(3)];
                let length = rng.range(0.02, 5.0);
                let arc = if rng.below(2) == 0 {
                    (aimed, aimed + length)
                } else {
                    (aimed - length, aimed)
                };
                let read = cross(&Span::new(&carrier, arc), &surface, band(eps));
                match judged(&read, (&carrier, &surface), arc, eps) {
                    Ok(true) => answered += 1,
                    Ok(false) => refused += 1,
                    Err(why) => panic!(
                        "ε {eps:e}: {carrier:?} against {surface:?} on {arc:?}: {why} — {}",
                        fuzz::replay()
                    ),
                }
            }
        }
        println!("ε {eps:e}: {answered} answered, {refused} refused");
        assert!(
            2 * answered >= refused,
            "{answered} answered, {refused} refused"
        );
    }
}

/// **Two crossings with less than ε between them are one touch**: a circle
/// nearly along a cone's parallel crosses it twice, 0.0016 rad apart, and is
/// 0.48ε past it between. The reader answers the double root that the band
/// reads, and its stretch holds both crossings.
///
/// Mutant: a touch that accounts for one true root, as a crossing does, red.
#[test]
fn two_crossings_under_eps_apart_in_depth_are_one_touch() {
    let eps = 1e-6;
    let frame = |origin, axis, u| {
        geom::Frame::new(
            Point3::from_array(origin),
            Vec3::from_array(axis),
            Vec3::from_array(u),
        )
    };
    let carrier = Curve3::Circle(geom::Circle::new(
        frame(
            [-0.4828722961419425, 0.850226146789207, 0.21488834910749643],
            [0.5288994485223543, 0.6535053772354928, -0.5414758492094044],
            [
                -0.7153655726934891,
                -2.7755575615628914e-17,
                -0.6987503827583326,
            ],
        ),
        Size::fixture(0.5656656274549028),
    ));
    let surface = Surface::Cone(geom::Cone::at_apex(
        frame(
            [-0.22098530721187967, 0.7766134655208022, 0.5899466239993586],
            [0.5290116597537898, 0.6533412062567221, -0.5415643378690587],
            [-0.715348552308106, 0.0, -0.6987678074372753],
        ),
        geom::ConeSlope::fixture(1.0316435143793938),
    ));
    let arc = (3.1347264822997976, 3.532574195640327);
    let roots = exact::truth(&carrier, &surface).roots;
    assert_eq!(roots.len(), 2, "{roots:?}");
    let read = cross(&Span::new(&carrier, arc), &surface, band(eps));
    assert_eq!(judged(&read, (&carrier, &surface), arc, eps), Ok(true));
    let met = read.unwrap().meetings;
    let [touch] = met.as_slice() else {
        panic!("{met:?}");
    };
    let MeetingKind::Touch { arc: (from, to) } = touch.kind else {
        panic!("{touch:?}");
    };
    assert!(roots.iter().all(|&r| from < r && r < to), "{roots:?}");
}

/// **A closed circle through a cone's apex is answered from a seam beside
/// it**: both ends stand on the cone within the band of the apex, which is
/// the pose's singular point a turn from one of them, and neither is owed a
/// meeting.
///
/// Mutant: the apex's run read from the copy the pose names, red.
#[test]
fn a_circle_through_the_apex_owes_no_meeting_at_a_seam_beside_it() {
    let surface = cone(Point3::origin(), Vec3::unit_z(), FRAC_PI_4);
    // Its tangent at the apex is square to the axis, out of the cone.
    let carrier = conic(
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        (1.0, 1.0),
    );
    for eps in [1e-6, 1e-9, 1.37e-12] {
        for off in [0.0, 0.3, -0.3] {
            for turn in [0.0, TAU, 2.0 * TAU] {
                let from = turn + off * eps;
                let span = Span::new(&carrier, (from, from + TAU));
                let read = cross(&span, &surface, band(eps));
                let Ok(answer) = &read else {
                    panic!(
                        "ε {eps:e}, {off}ε, from {turn}: {:?}",
                        read.unwrap_err().leading()
                    );
                };
                assert!(matches!(answer.pose, Pose::Through(_)));
                assert_eq!(answer.meetings.len(), 0, "ε {eps:e}, {off}ε");
            }
        }
    }
}
