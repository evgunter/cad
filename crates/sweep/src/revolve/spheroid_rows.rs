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

/// What a revolve about the y axis, moved by a shift along x and turned by
/// a tilt, answers of the ellipse arc of `drawn`, a [`zone`]: the segment's
/// own reading, the axis moved under it, since a whole loop's would meet
/// its straight sides' first.
fn arc_verdict(drawn: &ProfileLoop<f64>) -> impl Fn((f64, f64)) -> String + use<> {
    let square = classified(drawn, axis((0.0, 0.0), UP), Revolution::Full).unwrap();
    let j = (square.loops[0].iter())
        .position(|s| matches!(s.kind.get(), SweptKind::Ellipse(_)))
        .unwrap();
    let ends = [j, (j + 1) % 4].map(|k| square.classes[0].verts[k]);
    move |(shift, tilt)| {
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
    }
}

/// **The two verdicts, each at zero, in the band and off**, on either
/// spelling of the principal direction. The tilt is the angle at the
/// semi-axes' difference, which is what it moves the arc by, and the
/// centre's distance is read with it: two that each read zero are in the
/// band together.
///
/// Mutants: the tilt levered at the lesser or the greater semi-axis; the
/// centre's verdict skipped; the second verdict without the centre's
/// distance.
#[test]
fn each_verdict_is_zero_in_band_or_off() {
    let within = 0.5 * band().zero();
    let past = 10.0 * band().escalate();
    // The tilt that moves a 10:1 ellipse by the band's zero.
    let most = band().zero() / 0.9;
    for (a, c) in [(1.0, 0.1), (0.1, 1.0)] {
        for along in [true, false] {
            let read = arc_verdict(&zone(a, c, along, 0.4));
            let said = [
                (0.0, 0.0),
                (within, 0.0),
                (in_band(), 0.0),
                (past, 0.0),
                (0.0, within),
                (0.0, in_band()),
                (0.0, past),
                (0.0, 0.98 * most),
                (0.0, 1.02 * most),
                (0.45 * band().zero(), 0.45 * most),
                (0.95 * band().zero(), 0.95 * most),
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
                    "a spheroid",
                    "EllipsePrincipal in band",
                    "a spheroid",
                    "EllipsePrincipal in band",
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

/// **An arc across the axis crosses it wherever its ellipse stands**, and
/// one that does not is refused for its wall alone: off centre and askew,
/// an arc that passes its ellipse's point of least radius beyond the axis,
/// one that stops short of it, and a whole ellipse clear of the axis.
///
/// Mutants: either reading of the crossing left out.
#[test]
fn an_arc_across_the_axis_crosses_it_wherever_its_ellipse_stands() {
    let arc = |x: f64, tilt: f64, start: f64, sweep: f64| {
        let e = Ellipse2 {
            centre: Point2::new(x, 0.0),
            principal: UnitVec2::of_angle(tilt),
            sweep,
            ..ellipse(1.0, 0.5, false, sweep)
        };
        let a = e.on_phase(UnitVec2::of_angle(start));
        let closing = (sweep < TAU).then(|| (e.landing(a), Segment::Line));
        RawLoop::new(
            [Some((a, Segment::Ellipse(e))), closing]
                .into_iter()
                .flatten(),
        )
    };
    let round = TAU - 1.8;
    let off = |off| Some(off);
    for (what, lp, unbuilt) in [
        ("off centre, across", arc(0.5, 0.0, 0.9, round), None),
        (
            "off centre, short of it",
            arc(0.5, 0.0, -0.9, 1.8),
            off(EllipseOffAxis::Centre),
        ),
        (
            "whole, clear",
            arc(3.0, 0.4, 0.0, TAU),
            off(EllipseOffAxis::Centre),
        ),
        ("whole, across", arc(0.5, 0.0, 0.0, TAU), None),
        ("askew, across", arc(0.0, 0.5, 0.5, TAU - 0.3), None),
        (
            "askew, short of it",
            arc(0.0, 0.5, -0.9, 1.4),
            off(EllipseOffAxis::Principal),
        ),
    ] {
        for turn in TURNS {
            let got = classified(&lp, axis((0.0, 0.0), UP), turn);
            let said = match got {
                Err(RevolveError::ArcCrossesAxis {
                    loop_index: 0,
                    segment_index: 0,
                }) => None,
                Err(RevolveError::EllipseUnbuilt {
                    loop_index: 0,
                    segment_index: 0,
                    off,
                }) => Some(off),
                other => panic!("{what}, {turn:?}: {:?}", other.err()),
            };
            assert_eq!(said, unbuilt, "{what}, {turn:?}");
        }
    }
}

/// **One ellipse has one wall in either spelling**, however near a circle:
/// its principal direction named along the axis or across it, longer along
/// the axis or across it, the axis written either way, and over an
/// enclosure of its semi-axes. The profile stores the roundest as a
/// circle's arc, whose wall is a sphere.
///
/// Mutant: the named direction taken for the nearer.
#[test]
fn one_ellipse_has_one_wall_in_either_spelling() {
    use geom_core::Bounds as _;
    let zero = band().zero();
    for k in [0.45, 0.6, 1.5, 9.9, 10.0, 10.03, 100.0] {
        for longer in [1.0, -1.0] {
            for along in [true, false] {
                let (a, c) = (1.0, 1.0 + longer * k * zero);
                let drawn = half(a, c, along);
                for dir in [UP, (0.0, -1.0)] {
                    let case = format!("{k} longer by {longer}, along {along}, {dir:?}");
                    for turn in &TURNS[..2] {
                        let got = classified(&drawn, axis((0.0, 0.0), dir), *turn)
                            .unwrap_or_else(|e| panic!("{case}, {turn:?}: {e}"));
                        match &walls(&got)[..] {
                            [(Surface::Sphere { .. }, _)] if k < 0.5 => {}
                            [(Surface::Spheroid { radii, .. }, _)] if k > 0.5 => {
                                let held = (radii.equatorial_radius(), radii.polar_radius());
                                assert_eq!(held, (a, c), "{case}, {turn:?}");
                            }
                            other => panic!("{case}, {turn:?}: {other:?}"),
                        }
                    }
                    if dir != UP || ![1.5, 10.0].contains(&k) {
                        continue;
                    }
                    let boxed = |x: f64| Interval::from_bounds(x - 0.02 * zero, x + 0.02 * zero);
                    let exact = Interval::from_f64;
                    let lp = drawn.fixture_at(|x| if x.abs() > 0.5 { boxed(x) } else { exact(x) });
                    let vp = Profile::new(SketchPlane::xy(), vec![lp])
                        .validate(tol())
                        .unwrap_or_else(|e| panic!("{case}, boxed: {e}"));
                    let about = RevolveAxis {
                        origin: Point2::new(exact(0.0), exact(0.0)),
                        dir: Vec2::new(exact(0.0), exact(1.0)),
                    };
                    let got = Classified::of(&vp, about, Revolution::Full, tol())
                        .unwrap_or_else(|e| panic!("{case}, boxed: {e}"));
                    let walls = walls(&got);
                    let [(Surface::Spheroid { radii, .. }, _)] = &walls[..] else {
                        panic!("{case}, boxed: {walls:?}");
                    };
                    for (radius, want) in
                        [(radii.equatorial_radius(), a), (radii.polar_radius(), c)]
                    {
                        let (held, want) = (radius.ends().unwrap(), boxed(want).ends().unwrap());
                        let ends = |e: &geom_core::Ends| (e.lo(), e.hi());
                        assert_eq!(ends(&held), ends(&want), "{case}, boxed");
                    }
                }
            }
        }
    }
}

/// **At half a right angle neither of the ellipse's axes is nearer**, and
/// a nearly round arc is on its spheroid all the same: by the tilt's
/// displacement alone at the angle itself, where either axis serves, and a
/// hair off it, where the band cannot say which, refused for that. Past
/// the band's zero the displacement refuses first.
///
/// Mutant: the undecided direction taken as the named one.
#[test]
fn at_half_a_right_angle_a_nearly_round_arc_is_read_by_its_displacement() {
    let half_right = 0.5 * FRAC_PI_2;
    // The sines part by √2 of the turn off half a right angle.
    let hair = in_band() / core::f64::consts::SQRT_2;
    for along in [true, false] {
        for longer in [1.0, -1.0] {
            let read = |k: f64| {
                let read = arc_verdict(&zone(1.0, 1.0 + longer * k * band().zero(), along, 0.4));
                [-hair, 0.0, hair].map(|off| read((0.0, half_right + off)))
            };
            let case = format!("along {along}, longer by {longer}");
            let near = "NearerPrincipal in band";
            for k in [0.6, 0.9, 1.4] {
                assert_eq!(read(k), [near, "a spheroid", near], "{k}, {case}");
            }
            for k in [1.5, 3.0, 9.9, 14.0] {
                assert_eq!(read(k), ["EllipsePrincipal in band"; 3], "{k}, {case}");
            }
            for k in [14.3, 1e3] {
                assert_eq!(read(k), ["Principal off"; 3], "{k}, {case}");
            }
        }
    }
}

/// **A nearly round arc stands askew on its wall**: turned by up to a
/// twentieth of a radian, further than any tilt of a drawn ellipse the
/// band would pass, the half ellipse moves by less than the band's zero,
/// so its wall is a spheroid with both poles, whichever direction names
/// the ellipse. Every point of the arc is on the wall within that zero,
/// and the placed meridian meets both vertices, its phases turned with it.
///
/// Mutant: the tilt levered at either semi-axis.
#[test]
fn a_nearly_round_arc_stands_askew_on_its_wall() {
    let zero = band().zero();
    for tilt in [1e-3, 1e-2, 0.05] {
        for (along, wider) in [(true, 1.0), (false, 1.0), (true, -1.0), (false, -1.0)] {
            let apart = wider * 0.9 * zero / tilt;
            let square = ellipse(1.0, 1.0 + apart, along, PI);
            // The principal direction turned by the tilt, and the ends put
            // back on the axis: the phase whose point is at x = 0 below.
            let askew = Ellipse2 {
                principal: if along {
                    UnitVec2::of_angle(FRAC_PI_2 + tilt)
                } else {
                    UnitVec2::of_angle(tilt)
                },
                ..square
            };
            let (p, q) = (askew.principal.get(), askew.principal.quarter_turn().get());
            let start = (askew.semi_u * p.x).atan2(-askew.semi_v * q.x);
            let start = [start, start + PI]
                .into_iter()
                .find(|&t| askew.semi_u * t.cos() * p.y + askew.semi_v * t.sin() * q.y < 0.0)
                .unwrap();
            let foot = Point2::new(0.0, askew.on_phase(UnitVec2::of_angle(start)).y);
            let lp = RawLoop::new([
                (foot, Segment::Ellipse(askew)),
                (Point2::new(0.0, -foot.y), Segment::Line),
            ]);
            for turn in TURNS {
                let case = format!("{tilt}, along {along}, {apart:e}, {turn:?}");
                let got = classified(&lp, axis((0.0, 0.0), UP), turn)
                    .unwrap_or_else(|e| panic!("{case}: {e:?}"));
                assert!(got.classes[0].verts.iter().all(|v| v.pinned), "{case}");
                let walls = walls(&got);
                let [(Surface::Spheroid { radii, .. }, _)] = &walls[..] else {
                    panic!("{case}: {walls:?}");
                };
                let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
                assert_eq!((a, c), (1.0, 1.0 + apart), "{case}");
                for k in 0..=64 {
                    let at = askew.point_from(foot, f64::from(k) / 64.0);
                    let (x, y) = (at.x / a, at.y / c);
                    let off = 0.5 * (x * x + y * y - 1.0) / (x / a).hypot(y / c);
                    assert!(off.abs() < zero, "{case}: {off:e} at {k}");
                }
                let seg = got.loops[0]
                    .iter()
                    .find(|s| matches!(s.kind.get(), SweptKind::Ellipse(_)))
                    .unwrap();
                let place = crate::swept::Placing::from(got.frame.motion);
                let spec = placed_segment_spec(seg, place, place.point(seg.a), tol());
                for (t, end) in [(spec.param_start, seg.a), (spec.param_end, seg.b)] {
                    let off = spec.carrier.eval(t).distance(place.point(end));
                    assert!(off < 1e-15, "{case}: {off:e}");
                }
            }
        }
    }
}

/// **A band clear of its equator lies on its own side of the axis**, drawn
/// on either: its arc's least and greatest radii are its ends', and not
/// the whole ellipse's.
///
/// Mutant: the least radius taken over the whole ellipse.
#[test]
fn a_band_clear_of_its_equator_lies_on_its_own_side() {
    for along in [true, false] {
        for side in [1.0, -1.0] {
            let arc = ellipse(1.0, 1.5, along, 0.9 * side);
            let on = |t: f64| Point2::new(side * t.cos(), 1.5 * t.sin());
            let (low, high) = (on(0.3), on(1.2));
            let lp = RawLoop::new([
                (Point2::new(0.0, low.y), Segment::Line),
                (low, Segment::Ellipse(arc)),
                (high, Segment::Line),
                (Point2::new(0.0, high.y), Segment::Line),
            ]);
            for turn in TURNS {
                let got = classified(&lp, axis((0.0, 0.0), UP), turn);
                let got = got.unwrap_or_else(|e| panic!("{along}, {side}, {turn:?}: {e:?}"));
                let spheroids = walls(&got)
                    .iter()
                    .filter(|(s, _)| matches!(s, Surface::Spheroid { .. }))
                    .count();
                assert_eq!(spheroids, 1, "{along}, {side}, {turn:?}");
            }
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

/// **Two arcs of different ellipses are two walls**, though they meet
/// tangent at the equator they share and turn the same way.
///
/// Mutant: the cosurface margin of two ellipse arcs read as zero.
#[test]
fn arcs_of_two_ellipses_are_two_walls() {
    let quarter = |c: f64| Segment::Ellipse(ellipse(1.0, c, false, FRAC_PI_2));
    let lp = RawLoop::new([
        (Point2::new(0.0, -0.4), quarter(0.4)),
        (Point2::new(1.0, 0.0), quarter(0.6)),
        (Point2::new(0.0, 0.6), Segment::Line),
    ]);
    for turn in TURNS {
        let got = classified(&lp, axis((0.0, 0.0), UP), turn).unwrap();
        let col = runs::collapse_runs(&got.loops[0], &got.classes[0], 0, got.band).unwrap();
        let mut polar: Vec<f64> = (col.cls.walls.iter())
            .filter_map(|wall| match wall.kind() {
                Some(axis::WallKind::Spheroid { radii, .. }) => Some(radii.polar_radius()),
                _ => None,
            })
            .collect();
        polar.sort_by(f64::total_cmp);
        assert_eq!(polar, [0.4, 0.6], "{turn:?}");
    }
}

/// **The wall rests on the Zeros it was read on** (`geom_core::sym::resting`):
/// the centre's on the axis, and the radii's on the arc standing on its
/// wall, each an identity where the arc is drawn exactly and true at one
/// value where it is not. A run's arc rests on its members being of one
/// ellipse, and no member does. *Not yet:* that Zero is no identity even
/// where the two are one ellipse by construction
/// (`work/ovoid/a-run-of-one-ellipse-rests-on-a-zero-no-identity-discharges.md`).
///
/// Mutants: any of the three left unmarked.
#[test]
fn a_spheroid_rests_on_the_zeros_it_was_read_on() {
    use geom_core::sym::deferred::{rests_or_why, with_deferred_session};
    use geom_core::sym::resting::Rests;
    use geom_core::{ParamSymbol, Sym, SymBudget, SymRetry, SymRules};
    type S = Sym<f64>;
    let p = |name: &str| S::param(ParamSymbol::new(test_utils::symbol_id(name)), 0.0);
    let identities = |rests: Rests| rests_or_why(rests).is_ok();
    // Whether the wall's centre and radii, and an arc's ellipse before and
    // after its run is collapsed, rest on identities alone.
    let read = |x: &dyn Fn() -> S, tilt: &dyn Fn() -> S| {
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 128,
        };
        with_deferred_session(budget, SymRules::shipped(), SymRetry::none(), || {
            let polar = S::from_f64(1.5);
            let quarter = Segment::Ellipse(Ellipse2 {
                centre: Point2::new(x(), S::zero()),
                principal: UnitVec2::of_angle(tilt()),
                semi_u: S::one(),
                semi_v: polar,
                sweep: S::pi() * S::from_f64(0.5),
            });
            let lp = RawLoop::new([
                (Point2::new(S::zero(), -polar), quarter),
                (Point2::new(S::one(), S::zero()), quarter),
                (Point2::new(S::zero(), polar), Segment::Line),
            ]);
            let vp = Profile::new(SketchPlane::xy(), vec![lp])
                .validate(tol())
                .unwrap();
            let about = RevolveAxis {
                origin: Point2::new(S::zero(), S::zero()),
                dir: Vec2::new(S::zero(), S::one()),
            };
            let got = Classified::of(&vp, about, Revolution::Full, tol()).unwrap();
            let col = runs::collapse_runs(&got.loops[0], &got.classes[0], 0, got.band).unwrap();
            let arc = |segs: &[SweptSeg<S>]| {
                (segs.iter())
                    .find_map(|s| match s.kind.get() {
                        SweptKind::Ellipse(arc) => Some(identities(Rests::of_all(&arc.ellipse))),
                        _ => None,
                    })
                    .unwrap()
            };
            let (centre, radii) = (got.classes[0].walls.iter())
                .find_map(|wall| match wall.kind() {
                    Some(axis::WallKind::Spheroid { center_sk, radii }) => Some((
                        identities(Rests::of_all(center_sk)),
                        identities(Rests::of_all(radii)),
                    )),
                    _ => None,
                })
                .unwrap();
            (centre, radii, arc(&got.loops[0]), arc(&col.segs))
        })
        .0
    };
    let zero = &S::zero as &dyn Fn() -> S;
    assert_eq!(read(zero, zero), (true, true, true, false));
    assert_eq!(read(&|| p("x"), zero), (false, false, true, false));
    assert_eq!(read(zero, &|| p("t")), (true, false, true, false));
}

/// **A placed meridian is the arc carried by its station**, point for
/// point in the anomaly, either winding, at the sketch's station and at a
/// turned one, and far from the origin.
///
/// Mutant: the start phase's sine kept where the arc winds back.
#[test]
fn a_placed_meridian_is_the_drawn_arc_carried() {
    for shift in [0.0, 990.0] {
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
