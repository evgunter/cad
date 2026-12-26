//! **What a revolve reads of an ellipse arc**: the two verdicts that make
//! its wall a spheroid, the spheroid they make, and the carrier its
//! meridian is placed on.

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom::Surface;
use geom_core::{Ellipse2, Interval, UnitVec2, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};

use super::*;
use crate::swept::{SweptKind, placed_segment_spec};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// A size between the band's zero and its escalation.
fn in_band() -> f64 {
    0.5 * (band().zero() + band().escalate())
}

fn axis(origin: (f64, f64), dir: (f64, f64)) -> RevolveAxis<f64> {
    RevolveAxis {
        origin: Point2::new(origin.0, origin.1),
        dir: Vec2::new(dir.0, dir.1),
    }
}

/// The ellipse of radii `a` across y and `c` along it, about the origin,
/// its principal direction on y where `along` and on x otherwise.
fn ellipse(a: f64, c: f64, along: bool, sweep: f64) -> Ellipse2<f64> {
    let (principal, semi_u, semi_v) = if along {
        (UnitVec2::exact_x().quarter_turn(), c, a)
    } else {
        (UnitVec2::exact_x(), a, c)
    };
    Ellipse2 {
        centre: Point2::new(0.0, 0.0),
        principal,
        semi_u,
        semi_v,
        sweep,
    }
}

/// The half of that ellipse at `x ≥ 0`, closed along the y axis.
fn half(a: f64, c: f64, along: bool) -> ProfileLoop<f64> {
    RawLoop::new([
        (
            Point2::new(0.0, -c),
            Segment::Ellipse(ellipse(a, c, along, PI)),
        ),
        (Point2::new(0.0, c), Segment::Line),
    ])
}

/// The band of that ellipse between the anomalies `∓at`, closed by a
/// straight inner side at half its width there.
fn zone(a: f64, c: f64, along: bool, at: f64) -> ProfileLoop<f64> {
    let (x, y) = (a * at.cos(), c * at.sin());
    RawLoop::new([
        (Point2::new(0.5 * x, -y), Segment::Line),
        (
            Point2::new(x, -y),
            Segment::Ellipse(ellipse(a, c, along, 2.0 * at)),
        ),
        (Point2::new(x, y), Segment::Line),
        (Point2::new(0.5 * x, y), Segment::Line),
    ])
}

fn validated<T: geom::StoresFoot>(lp: &ProfileLoop<f64>) -> ValidatedProfile<T> {
    Profile::new(SketchPlane::xy(), vec![lp.fixture_at(T::from_f64)])
        .validate(tol())
        .unwrap()
}

fn classified(
    lp: &ProfileLoop<f64>,
    axis: RevolveAxis<f64>,
    revolution: Revolution<f64>,
) -> Result<Classified<f64>, RevolveError> {
    Classified::of(&validated(lp), axis, revolution, tol())
}

/// Each walled segment of the outer loop: its surface and its sense.
fn walls<T: Decide>(got: &Classified<T>) -> Vec<(Surface<T>, geom_brep::FaceSense)> {
    got.loops[0]
        .iter()
        .zip(&got.classes[0].walls)
        .filter_map(|(seg, wall)| match wall {
            axis::WallClass::OnAxis => None,
            axis::WallClass::Wall { kind, sense } => {
                Some((surfaces::wall_surface(kind, seg, &got.frame), *sense))
            }
        })
        .collect()
}

const UP: (f64, f64) = (0.0, 1.0);
const TURNS: [Revolution<f64>; 3] = [
    Revolution::Full,
    Revolution::Partial(1.0),
    Revolution::Partial(-1.0),
];

/// **The wall is the spheroid drawn**: its radii are the arc's own
/// semi-axes, the one along the axis the polar, whichever of them the
/// principal direction names and whichever is longer; its frame stands at
/// the arc's centre about the authored axis; its normal is the solid's,
/// and both ends are poles. Whichever way the axis is written, and
/// whichever way and however far it turns.
///
/// Mutant: the two radii swapped, in either form.
#[test]
fn a_half_ellipse_on_its_axis_is_the_spheroid_drawn() {
    for (a, c) in [(1.0, 1.5), (1.5, 1.0), (0.1, 1.0), (1.0, 0.1)] {
        for along in [true, false] {
            for dir in [UP, (0.0, -1.0)] {
                for turn in TURNS {
                    let case = format!("({a}, {c}), along {along}, {dir:?}, {turn:?}");
                    let got = classified(&half(a, c, along), axis((0.0, 0.3), dir), turn).unwrap();
                    let walls = walls(&got);
                    let [(Surface::Spheroid { frame, radii }, sense)] = &walls[..] else {
                        panic!("{case}: {walls:?}");
                    };
                    let held = (radii.equatorial_radius(), radii.polar_radius());
                    assert_eq!(held, (a, c), "{case}");
                    let at = frame.origin();
                    assert!((at - Point3::origin()).norm() < 1e-15, "{case}: {at:?}");
                    let (w, u) = (frame.axis(), frame.u_ref());
                    assert_eq!((w.x, w.y, w.z), (0.0, dir.1, 0.0), "{case}");
                    assert_eq!((u.x, u.y, u.z), (1.0, 0.0, 0.0), "{case}");
                    assert_eq!(*sense, geom_brep::FaceSense::of_same_sense(true), "{case}");
                    let poles: Vec<bool> = got.classes[0].verts.iter().map(|v| v.pinned).collect();
                    assert_eq!(poles, [true, true], "{case}");
                }
            }
        }
    }
}

/// **A pit's wall faces its centre**: the bowl an ellipse arc cuts into
/// the top of a cylinder holds the spheroid against its normal, and one
/// pole.
///
/// Mutant: the sense held `true` for an ellipse arc.
#[test]
fn a_bowl_cut_in_a_top_holds_its_spheroid_from_inside() {
    let bowl = |along: bool| {
        let arc = Ellipse2 {
            centre: Point2::new(0.0, 2.0),
            ..ellipse(1.0, 0.5, along, -FRAC_PI_2)
        };
        RawLoop::new([
            (Point2::new(0.0, 0.0), Segment::Line),
            (Point2::new(2.0, 0.0), Segment::Line),
            (Point2::new(2.0, 2.0), Segment::Line),
            (Point2::new(1.0, 2.0), Segment::Ellipse(arc)),
            (Point2::new(0.0, 1.5), Segment::Line),
        ])
    };
    for along in [true, false] {
        for turn in TURNS {
            let got = classified(&bowl(along), axis((0.0, 0.0), UP), turn).unwrap();
            let walls = walls(&got);
            let [spheroid] = &walls
                .iter()
                .filter(|(s, _)| matches!(s, Surface::Spheroid { .. }))
                .collect::<Vec<_>>()[..]
            else {
                panic!("{turn:?}: {walls:?}");
            };
            assert_eq!(
                spheroid.1,
                geom_brep::FaceSense::of_same_sense(false),
                "{turn:?}"
            );
            assert!((spheroid.0.frame().unwrap().origin().y - 2.0).abs() < 1e-15);
        }
    }
}

/// **The two verdicts, each at zero, in the band and off**, on either
/// spelling of the principal direction. The tilt is the angle at the
/// GREATER semi-axis: on the flat zone, whose polar semi-axis is a tenth
/// of the other, a tilt that moves its rim by more than the band's zero is
/// not zero.
///
/// Mutants: the tilt levered at the lesser semi-axis; the centre's
/// verdict skipped.
#[test]
fn each_verdict_is_zero_in_band_or_off() {
    let within = 0.5 * band().zero();
    let past = 10.0 * band().escalate();
    for (a, c) in [(1.0, 0.1), (0.1, 1.0)] {
        for along in [true, false] {
            // The ellipse arc's own reading, the axis moved under it: a
            // whole loop's would meet its straight sides' first.
            let drawn = zone(a, c, along, 0.4);
            let square = classified(&drawn, axis((0.0, 0.0), UP), Revolution::Full).unwrap();
            let j = (square.loops[0].iter())
                .position(|s| matches!(s.kind.get(), SweptKind::Ellipse(_)))
                .unwrap();
            let ends = [j, (j + 1) % 4].map(|k| square.classes[0].verts[k]);
            let read = |(shift, tilt): (f64, f64)| {
                let about = axis((shift, 0.0), (tilt.sin(), tilt.cos()));
                let frame = axis::AxisFrame::build(SketchPlane::xy(), &about, band()).unwrap();
                let got = axis::classify_segment(
                    &square.loops[0][j],
                    &ends[0],
                    &ends[1],
                    &frame,
                    0,
                    square.reverse,
                    band(),
                );
                match got {
                    Ok(axis::WallClass::Wall {
                        kind: axis::WallKind::Spheroid { .. },
                        ..
                    }) => "a spheroid".to_owned(),
                    Err(RevolveError::SliverAxisClearance {
                        segment_index: 1,
                        decision,
                        ..
                    }) => format!("{decision:?} in band"),
                    Err(RevolveError::EllipseUnbuilt {
                        loop_index: 0,
                        segment_index: 1,
                        off,
                    }) => format!("{off:?} off"),
                    other => panic!("{other:?}"),
                }
            };
            let said = [
                (0.0, 0.0),
                (within, 0.0),
                (in_band(), 0.0),
                (past, 0.0),
                (0.0, within),
                (0.0, in_band()),
                (0.0, past),
            ]
            .map(read);
            assert_eq!(
                said,
                [
                    "a spheroid",
                    "a spheroid",
                    "ArcCenter in band",
                    "Centre off",
                    "a spheroid",
                    "EllipsePrincipal in band",
                    "Principal off",
                ],
                "({a}, {c}), along {along}"
            );
        }
    }
}

/// **An arc that passes the axis's far side crosses it**: a whole ellipse
/// centred on the axis, which is the one such arc whose ends are clear.
#[test]
fn a_whole_ellipse_about_its_axis_crosses_it() {
    for along in [true, false] {
        let whole = RawLoop::new([(
            Point2::new(1.0, 0.0),
            Segment::Ellipse(ellipse(1.0, 0.5, along, TAU)),
        )]);
        for turn in TURNS {
            let got = classified(&whole, axis((0.0, 0.0), UP), turn);
            assert!(
                matches!(
                    got,
                    Err(RevolveError::ArcCrossesAxis {
                        loop_index: 0,
                        segment_index: 0
                    })
                ),
                "{:?}",
                got.err()
            );
        }
    }
}

/// **The poles a full turn touches the axis at**: a half ellipse's are
/// the ends of its one run along the axis, a band's arc has none, and a
/// pole no run reaches pinches the solid.
#[test]
fn a_pole_is_an_end_of_a_run_on_the_axis_or_a_pinch() {
    let contact = |lp: &ProfileLoop<f64>| {
        let got = classified(lp, axis((0.0, 0.0), UP), Revolution::Full).unwrap();
        axis::analyze_contact(&got.loops[0], &got.classes[0], 0)
            .map(|runs| runs.iter().map(|r| r.len).collect::<Vec<_>>())
    };
    for along in [true, false] {
        assert_eq!(contact(&half(1.0, 1.5, along)).unwrap(), [1]);
        assert_eq!(contact(&zone(1.0, 1.5, along, 0.4)).unwrap(), [0; 0]);
        // Over a quarter of the ellipse, whose pole is all it has on the
        // axis.
        let over = RawLoop::new([
            (Point2::new(1.0, 0.0), Segment::Line),
            (Point2::new(2.0, 0.0), Segment::Line),
            (Point2::new(2.0, 1.5), Segment::Line),
            (
                Point2::new(0.0, 1.5),
                Segment::Ellipse(ellipse(1.0, 1.5, along, -FRAC_PI_2)),
            ),
        ]);
        let refused = contact(&over);
        assert!(
            matches!(
                refused,
                Err(RevolveError::NonManifoldAxisContact {
                    loop_index: 0,
                    vertex_index: 3
                })
            ),
            "{refused:?}"
        );
    }
}

/// **The radial reach is the arc's own**, against its points sampled:
/// tilted ellipses clear of the axis, arcs that hold an extreme inside
/// and arcs that end short of it, either winding.
///
/// Along the axis it is the whole ellipse's, which bounds the arc.
///
/// Mutant: the reach taken over the whole ellipse.
#[test]
fn the_reach_is_the_arcs_farthest_points() {
    let mut inside = 0;
    for tilt in [0.0, 0.4, 1.9] {
        for start in [0.0, 1.0, 2.0, 3.5, 5.0] {
            for sweep in [1.0, 2.5, -1.0, -2.5] {
                let arc = Ellipse2 {
                    centre: Point2::new(5.0, 1.0),
                    principal: UnitVec2::of_angle(tilt),
                    semi_u: 2.0,
                    semi_v: 0.5,
                    sweep,
                };
                let a = arc.on_phase(UnitVec2::of_angle(start));
                let b = arc.landing(a);
                let lp = RawLoop::new([(a, Segment::Ellipse(arc)), (b, Segment::Line)]);
                let vp = Profile::new(SketchPlane::xy(), vec![lp])
                    .validate(tol())
                    .unwrap();
                let frame = axis::AxisFrame::build(*vp.plane(), &axis((0.0, 0.0), UP), band());
                let got = axis::RadialReach::of(&vp, &frame.unwrap()).extent();
                let most = (0..=2_000)
                    .map(|k| arc.point_from(a, f64::from(k) / 2_000.0).x)
                    .fold(f64::MIN, f64::max);
                assert!(
                    (got - most).abs() < 1e-6,
                    "{tilt}, {start}, {sweep}: {got} against {most}"
                );
                let whole = Ellipse2 { sweep: TAU, ..arc };
                let high = (0..=2_000)
                    .map(|k| whole.point_from(a, f64::from(k) / 2_000.0).y)
                    .fold(f64::MIN, f64::max);
                let along = arc.centre.y + axis::ellipse_reach(arc, Vec2::new(0.0, 1.0));
                assert!(
                    (along - high).abs() < 1e-5,
                    "{tilt}: {along} against {high}"
                );
                inside += usize::from(most > a.x.max(b.x) + 1e-3);
            }
        }
    }
    assert!((10..50).contains(&inside), "both kinds of arc: {inside}");
}

/// **A run of two arcs of one ellipse is one wall and one arc**, though
/// the two name the ellipse by different principal directions, and its
/// phases are the run's own.
///
/// Mutant: the run's end phase taken as the next arc names it.
#[test]
fn two_arcs_of_one_ellipse_are_one_wall() {
    let (a, c) = (1.0, 1.5);
    let lp = RawLoop::new([
        (
            Point2::new(0.0, -c),
            Segment::Ellipse(ellipse(a, c, false, FRAC_PI_2)),
        ),
        (
            Point2::new(a, 0.0),
            Segment::Ellipse(ellipse(a, c, true, FRAC_PI_2)),
        ),
        (Point2::new(0.0, c), Segment::Line),
    ]);
    for turn in TURNS {
        let got = classified(&lp, axis((0.0, 0.0), UP), turn).unwrap();
        let col = runs::collapse_runs(&got.loops[0], &got.classes[0], 0, got.band).unwrap();
        assert_eq!(col.segs.len(), 2, "{turn:?}: one arc and the axis");
        let arcs: Vec<_> = col
            .segs
            .iter()
            .filter_map(|s| match s.kind.get() {
                SweptKind::Ellipse(arc) => Some((*s, arc)),
                _ => None,
            })
            .collect();
        let [(seg, arc)] = arcs[..] else {
            panic!("{turn:?}: one ellipse arc");
        };
        assert!((arc.ellipse.sweep.abs() - PI).abs() < 1e-15, "{turn:?}");
        for (phase, end) in arc.phases.into_iter().zip([seg.a, seg.b]) {
            let off = arc.ellipse.on_phase(phase).distance(end);
            assert!(off < 1e-15, "{turn:?}: {off}");
        }
    }
}

/// **A placed meridian is the arc carried by its station**, point for
/// point in the anomaly, either winding, at the sketch's station and at a
/// turned one, and at a kilometre from the origin.
///
/// Mutant: the start phase's sine kept where the arc winds back.
#[test]
fn a_placed_meridian_is_the_drawn_arc_carried() {
    for shift in [0.0, 1e3] {
        let plane = SketchPlane::xy_at(Point3::new(shift, -shift, 0.5 * shift));
        for along in [true, false] {
            for turn in TURNS {
                let lp = zone(1.0, 1.5, along, 0.4);
                let vp = Profile::new(plane, vec![lp]).validate(tol()).unwrap();
                let got = Classified::of(&vp, axis((0.0, 0.0), UP), turn, tol()).unwrap();
                let frame = &got.frame;
                let near = crate::swept::Placing::from(frame.motion);
                let far =
                    crate::swept::Placing::turned(frame.motion, frame.origin3, frame.axis, 0.7);
                for place in [near, far.unwrap()] {
                    let seg = got.loops[0]
                        .iter()
                        .find(|s| matches!(s.kind.get(), SweptKind::Ellipse(_)))
                        .unwrap();
                    let SweptKind::Ellipse(arc) = seg.kind.get() else {
                        unreachable!("found above");
                    };
                    let spec = placed_segment_spec(seg, place, place.point(seg.a), tol());
                    assert!((spec.param_end - 0.8).abs() < 1e-14);
                    for k in 0..=8 {
                        let s = f64::from(k) / 8.0;
                        let on = spec.carrier.eval(s * spec.param_end);
                        let want = place.point(arc.ellipse.point_from(seg.a, s));
                        assert!(
                            on.distance(want) < 1e-15 + 1e-15 * shift,
                            "{turn:?} at {s}: {on:?} against {want:?}"
                        );
                    }
                }
            }
        }
    }
}

/// **The verdicts answer over an enclosure**: the half ellipse's wall at
/// `Interval` is the spheroid at `f64`, its radii the same numbers.
#[test]
fn the_wall_is_read_over_an_enclosure() {
    use geom_core::Bounds as _;
    for along in [true, false] {
        let about = RevolveAxis {
            origin: Point2::new(Interval::zero(), Interval::zero()),
            dir: Vec2::new(Interval::zero(), Interval::one()),
        };
        let vp = validated::<Interval>(&half(1.0, 1.5, along));
        let got = Classified::of(&vp, about, Revolution::Full, tol()).unwrap();
        let walls = walls(&got);
        let [(Surface::Spheroid { radii, .. }, _)] = &walls[..] else {
            panic!("{walls:?}");
        };
        for (radius, want) in [
            (radii.equatorial_radius(), 1.0),
            (radii.polar_radius(), 1.5),
        ] {
            let ends = radius.ends().unwrap();
            assert_eq!((ends.lo(), ends.hi()), (want, want));
        }
    }
}
