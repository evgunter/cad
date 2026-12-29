//! **The face reading's rows** ([`super::face_crossings`],
//! [`super::window_off_face`], [`super::ball_off_face`]): a window off the
//! face is no event, and every window the face may hold refuses, by the
//! window's own why.

#![allow(clippy::panic, clippy::unwrap_used, clippy::expect_used)]

use super::{FaceCrossings, FaceMeeting, MedialDistance, ball_off_face, face_crossings};
use crate::body::Body;
use crate::boolean::{BooleanError, Operand};
use crate::contain::{CurvedPlacement, FaceContainment};
use crate::entity::FaceKey;
use crate::test_support_fixtures::{CylFrame, cone_cap, cyl_wall_sheet, set_sheet_sense};
use geom::Curve3;
use geom_brep::curve_face::{
    CrossRefusal, CrossWhy, Meeting, MeetingKind, OnSpan, PoseRefusal, PoseRung, Undecided,
};
use geom_brep::curve_pair::Span;
use geom_core::{Band, Point3, Tol, Vec3};

/// The rows' answers are closed forms, whose places are solved: stored as
/// they are.
fn solved(
    place: &geom_brep::curve_face::Place<f64>,
) -> Result<geom_brep::curve_face::Stored<f64>, geom_brep::curve_face::StoreRefusal> {
    let (t, point) = place.solved().expect("a closed form's place is solved");
    Ok(geom_brep::curve_face::Stored::solved(t, point))
}

fn tol() -> Tol {
    Tol::witness()
}

/// The window `window` of `carrier`, read as production reads a window of
/// an edge ([`super::window_off_face`]): of a span whose ends stand a unit
/// past the window's either way.
fn window_off_face(
    y: &Body<f64>,
    face: FaceKey,
    surface: &geom::Surface<f64>,
    carrier: &Curve3<f64>,
    window: (f64, f64),
    band: Band,
) -> Result<bool, BooleanError> {
    let edge = Span::new(carrier, (window.0 - 1.0, window.1 + 1.0));
    super::window_off_face(y, face, surface, &edge, window, band)
}

fn band() -> Band {
    Band::linear(tol()).unwrap_or_else(|e| panic!("the witness band: {e:?}"))
}

/// The unit wall about `z`, as a surface.
fn unit_wall() -> geom::Surface<f64> {
    geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

/// **The wall face**: the unit wall over azimuth `[−½, ½]` and height
/// `[0, 1]`, its sense set so it holds that patch: a point of the wall at
/// azimuth 0 reads `In`, one at azimuth `π` reads `Out` (checked).
fn wall_face() -> (Body<f64>, FaceKey) {
    let mut y = Body::new();
    let face = cyl_wall_sheet(
        &mut y,
        CylFrame::canonical(1.0),
        (-0.5, 0.5),
        (0.0, 1.0),
        tol(),
    );
    set_sheet_sense(&mut y, face, geom_brep::FaceSense::ALONG, tol());
    let at = |u: f64| {
        let p = Point3::new(u.cos(), u.sin(), 0.5);
        let held = crate::held::Held::constructed(p, "a point of the wall");
        crate::contain::placement_on_carrier(&y, face, held, band()).map(|(at, _, _)| at)
    };
    assert!(
        matches!(
            at(0.0),
            Ok(CurvedPlacement::Trim(Some(FaceContainment::In)))
        ),
        "the fixture holds azimuth 0: {:?}",
        at(0.0)
    );
    assert!(
        matches!(
            at(core::f64::consts::PI),
            Ok(CurvedPlacement::Trim(Some(FaceContainment::Out)))
        ),
        "the fixture leaves azimuth π out: {:?}",
        at(core::f64::consts::PI)
    );
    (y, face)
}

/// The line along `y` through `(x, 0, z)`, its parameter `y`.
fn line_along_y(x: f64, z: f64) -> Curve3<f64> {
    Curve3::Line(geom::Line {
        origin: Point3::new(x, 0.0, z),
        dir: geom::stated_direction(Vec3::unit_y()),
    })
}

/// A window's why: a rung read in band (the pose's discriminant).
fn in_band_why() -> CrossWhy {
    CrossWhy::Pose(PoseRefusal::InBand {
        rung: PoseRung::Discriminant,
        diag: geom_brep::curve_face::PoseMargin::fixture(geom_core::Indeterminate {
            margin: geom_core::MarginDiag::value((band().zero() + band().escalate()) / 2.0),
            band: band(),
            predicate: geom_brep::EdgeFacePose::Disc.erased(),
            terminal_sliver: false,
        }),
    })
}

/// `cross`'s refusal with the one window `window` and nothing found.
fn one_window(
    window: (f64, f64),
) -> Result<geom_brep::curve_face::Crossings<f64>, CrossRefusal<f64>> {
    Err(CrossRefusal {
        beside_ends: Vec::new(),
        open_end: false,
        found: Vec::new(),
        windows: vec![Undecided {
            window,
            why: in_band_why(),
        }],
    })
}

/// **A window off the face, its ball clear of the boundary, answers no
/// event.** A line beside the wall at azimuth `π`, half the band outside
/// it, refused over a short window about its nearest point: the window's
/// ball, about its foot at azimuth `π`, holds no vertex or edge of the
/// face and its foot reads `Out`, so the reading sets it aside and the
/// span meets the face nowhere (`Met` with no meeting, windowed).
///
/// Mutant: the boundary check skipped, green here and red on the next
/// row.
#[test]
fn a_window_off_the_face_with_its_ball_clear_of_the_boundary_is_no_event() {
    let (y, face) = wall_face();
    let line = line_along_y(-1.0 - band().zero() / 2.0, 0.5);
    let span = Span::new(&line, (-0.5, 0.5));
    let window = (-0.01, 0.01);
    assert!(
        window_off_face(&y, face, &unit_wall(), &line, window, band())
            .unwrap_or_else(|e| panic!("{e:?}")),
        "the window's ball is off the face"
    );
    let got = face_crossings(
        (&y, Operand::B),
        face,
        &unit_wall(),
        &span,
        one_window(window),
        &solved,
        band(),
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(
        matches!(got, FaceCrossings::Met { ref meetings, windowed: true } if meetings.is_empty()),
        "no event, windowed"
    );
}

/// **A span with a window leaves another record than one with none**: both
/// meet the face nowhere, and only the first asked whether the face may hold a
/// window. The caller goes on from which it was (`windowed`), so this reading's
/// record says it (`wall_crossing`'s, which says one thing for both, is
/// another). Red where the question is asked of no window at all.
#[test]
fn a_span_with_no_window_is_not_asked_whether_the_face_holds_one() {
    let (y, face) = wall_face();
    let line = line_along_y(-1.0 - band().zero() / 2.0, 0.5);
    let span = Span::new(&line, (-0.5, 0.5));
    let asked = |answer| {
        let bracket = geom_core::k_stats::Bracket::open();
        let wall = unit_wall();
        let got = face_crossings(
            (&y, Operand::B),
            face,
            &wall,
            &span,
            answer,
            &solved,
            band(),
        )
        .unwrap_or_else(|e| panic!("{e:?}"));
        let log = bracket.finish();
        let FaceCrossings::Met { meetings, windowed } = got else {
            panic!("the span meets the face nowhere")
        };
        assert!(meetings.is_empty());
        let held = super::FaceReadingRead::WindowHeld.erased();
        (
            windowed,
            log.verdicts.iter().filter(|v| v.predicate == held).count(),
        )
    };
    let none = CrossRefusal {
        beside_ends: Vec::new(),
        open_end: false,
        found: Vec::new(),
        windows: Vec::new(),
    };
    assert_eq!(asked(one_window((-0.01, 0.01))), (true, 1));
    assert_eq!(asked(Err(none)), (false, 0));
}

/// **A window whose ball meets a boundary edge refuses, naming the
/// window's decision.** A line beside the wall at azimuth `½ + δ`, `δ`
/// a tenth of `√escalate` past the face's edge at `½` (inside the run the
/// line stays within the band of the wall, `√(2·escalate)` about the
/// touch), refused over a window about the touch: the cluster about the
/// touch cannot be cut finer than that run, so its ball reaches back
/// across the edge. The foot reads `Out`, but the edge is inside the
/// ball, so the reading refuses with the window, its why the pose's
/// in-band discriminant.
///
/// Mutant: the boundary check skipped (the foot's `Out` read alone), red.
#[test]
fn a_window_whose_ball_meets_a_boundary_edge_refuses_with_its_why() {
    let (y, face) = wall_face();
    let u = 0.5 + 0.1 * band().escalate().sqrt();
    // The line tangent to the wall at azimuth `u`, half the band off it,
    // its parameter the arc length from the touch.
    let normal = Vec3::new(u.cos(), u.sin(), 0.0);
    let line = Curve3::Line(geom::Line {
        origin: Point3::origin() + normal * (1.0 + band().zero() / 2.0) + Vec3::new(0.0, 0.0, 0.5),
        dir: geom::stated_direction(Vec3::new(-u.sin(), u.cos(), 0.0)),
    });
    let span = Span::new(&line, (-0.5, 0.5));
    let window = (-0.05, 0.05);
    assert!(
        !window_off_face(&y, face, &unit_wall(), &line, window, band())
            .unwrap_or_else(|e| panic!("{e:?}")),
        "the ball holds the edge at azimuth ½"
    );
    let got = face_crossings(
        (&y, Operand::B),
        face,
        &unit_wall(),
        &span,
        one_window(window),
        &solved,
        band(),
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    let FaceCrossings::Refused(w) = got else {
        panic!("the window refuses");
    };
    assert_eq!(w.window, window);
    assert!(matches!(
        w.why,
        CrossWhy::Pose(PoseRefusal::InBand {
            rung: PoseRung::Discriminant,
            ..
        })
    ));
}

/// **A window on a cone face refuses.** The cone carries no distance and
/// foot here (its medial axis reaches its apex), so every window refuses,
/// however far from the face: a window about a point half the band off
/// the far nappe, below a cap that holds only the near one.
///
/// Mutant: a cone given a distance (its elevation and the foot along the
/// meridian, its reach unbounded), red: the far nappe's ball reads off
/// the cap.
#[test]
fn a_window_on_a_cone_face_refuses() {
    let alpha = core::f64::consts::FRAC_PI_4;
    let (y, face) = cone_cap(alpha, 1.0, tol());
    let cone = y.proven_face(face).expect_described().clone();
    // A line square to the far nappe's meridian at height −1, half the
    // band outside it.
    let r = alpha.tan();
    let line = Curve3::Line(geom::Line {
        origin: Point3::new(r + band().zero(), 0.0, -1.0),
        dir: geom::stated_direction(Vec3::unit_y()),
    });
    let span = Span::new(&line, (-0.5, 0.5));
    let window = (-0.01, 0.01);
    assert!(
        !window_off_face(&y, face, &cone, &line, window, band())
            .unwrap_or_else(|e| panic!("{e:?}")),
        "a cone window is held"
    );
    assert!(matches!(
        face_crossings(
            (&y, Operand::B),
            face,
            &cone,
            &span,
            one_window(window),
            &solved,
            band()
        ),
        Ok(FaceCrossings::Refused(_))
    ));
}

/// **A ball whose radius reads in band against the carrier's reach
/// refuses.** About a foot at azimuth `π`, far from the face, a ball of
/// radius `ρ` less a gap in the band's escalation gap, and one past it:
/// the first may meet the carrier in more than one disc and is not read
/// off; the second, decided below `ρ`, is.
///
/// Mutant: the gap read as fitting (the reach's in-band reading taken as
/// clear), red.
#[test]
fn a_ball_whose_radius_reads_in_band_against_the_reach_refuses() {
    let (y, face) = wall_face();
    let b = band();
    let foot = Point3::new(-1.0, 0.0, 0.5);
    let gap = (b.zero() + b.escalate()) / 2.0;
    let rho = MedialDistance::Bounded(1.0);
    let off = |radius: f64| {
        ball_off_face(&y, face, foot, radius, rho, b).unwrap_or_else(|e| panic!("{e:?}"))
    };
    assert!(
        !off(1.0 - gap),
        "a radius in band against ρ is not read off"
    );
    assert!(off(0.5), "a radius decided below ρ is");
}

/// **A touch whose point is `Out` but whose arc reaches the boundary
/// refuses.** A line touching the unit wall just past the face's edge at
/// `½`, by half the touch's in-band half-width `w = √(2ε)` (the line's
/// residual `t²/2` reaches the band's zero there), its touch meeting
/// carrying the arc `(−w, w)`: the touch point reads `Out`, but the arc
/// runs back across the edge within the band of the wall, so the piece
/// there holds the edge and the reading keeps the touch on the face
/// (`TouchOnFace`).
///
/// Mutant: the touch read at its point (placed alone), red: the point is
/// `Out`.
#[test]
fn a_touch_whose_arc_reaches_the_boundary_is_held() {
    let (y, face) = wall_face();
    let w = (2.0 * band().zero()).sqrt();
    let u = 0.5 + w / 2.0;
    let normal = Vec3::new(u.cos(), u.sin(), 0.0);
    let line = Curve3::Line(geom::Line {
        origin: Point3::origin() + normal + Vec3::new(0.0, 0.0, 0.5),
        dir: geom::stated_direction(Vec3::new(-u.sin(), u.cos(), 0.0)),
    });
    let span = Span::new(&line, (-0.5, 0.5));
    let touch = Meeting {
        place: geom_brep::curve_face::Place::Solved {
            t: 0.0,
            point: line.eval(0.0),
        },
        on_span: OnSpan::Inside,
        kind: MeetingKind::Touch { arc: (-w, w) },
        chart: None,
    };
    let answer = Err(CrossRefusal {
        beside_ends: Vec::new(),
        open_end: false,
        found: vec![touch],
        windows: Vec::new(),
    });
    let got = face_crossings(
        (&y, Operand::B),
        face,
        &unit_wall(),
        &span,
        answer,
        &solved,
        band(),
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(
        matches!(got, FaceCrossings::Met { ref meetings, .. } if matches!(meetings.as_slice(), [FaceMeeting::TouchOnFace(_)])),
        "the touch is held on the face"
    );
}

/// **A fault window fails loud**, never set aside, even where its ball is
/// off the face.
#[test]
fn a_fault_window_fails_loud() {
    let (y, face) = wall_face();
    let line = line_along_y(-1.5, 0.5);
    let span = Span::new(&line, (-0.5, 0.5));
    let answer = Err(CrossRefusal {
        beside_ends: Vec::new(),
        open_end: false,
        found: Vec::new(),
        windows: vec![Undecided {
            window: (-0.01, 0.01),
            why: CrossWhy::Pose(PoseRefusal::Fault("a row's fault")),
        }],
    });
    assert!(matches!(
        face_crossings(
            (&y, Operand::B),
            face,
            &unit_wall(),
            &span,
            answer,
            &solved,
            band()
        ),
        Err(BooleanError::ClassificationInvariant {
            what: "a row's fault"
        })
    ));
}

/// **A whole-span window off the face is read by its clusters** where one
/// ball cannot hold it: a line beside the wall at azimuth `π`, half the
/// band outside it, refused over a window four metres long. Its one ball
/// (radius about 2) passes the wall's reach `ρ = 1`; bisected, the pieces
/// far from the wall hold no meeting (`curve_face_window_piece_clear`)
/// and the cluster about its touch reads off the face by its ball, so
/// the window is off the face.
///
/// Mutant: the window read whole (no bisection), red.
#[test]
fn a_long_window_off_the_face_is_read_by_its_pieces() {
    let (y, face) = wall_face();
    let line = line_along_y(-1.0 - band().zero() / 2.0, 0.5);
    let off = window_off_face(&y, face, &unit_wall(), &line, (-2.0, 2.0), band())
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(off, "every piece of the window is off the face");
}

/// **A long window one of whose clusters reaches a boundary edge keeps
/// the window**: a line tangent to the wall at azimuth `½ + δ`, `δ` a
/// tenth of `√escalate` past the face's edge, read over a window two
/// metres long. The walk settles the pieces far from the wall, but the
/// cluster about the touch holds the edge however far it is cut, so the
/// window is held, and rests on the pieces that read in band.
///
/// Mutants: a cluster whose ball does not clear read as off the face, red;
/// the walk dropped beside a held window, red.
#[test]
fn a_tiled_window_whose_piece_reaches_the_boundary_is_held() {
    let (y, face) = wall_face();
    let u = 0.5 + 0.1 * band().escalate().sqrt();
    let normal = Vec3::new(u.cos(), u.sin(), 0.0);
    let line = Curve3::Line(geom::Line {
        origin: Point3::origin() + normal * (1.0 + band().zero() / 2.0) + Vec3::new(0.0, 0.0, 0.5),
        dir: geom::stated_direction(Vec3::new(-u.sin(), u.cos(), 0.0)),
    });
    let frame = geom_core::k_stats::Bracket::open();
    assert!(
        !window_off_face(&y, face, &unit_wall(), &line, (-1.0, 1.0), band())
            .unwrap_or_else(|e| panic!("{e:?}")),
        "the piece about the touch holds the edge at azimuth ½"
    );
    assert!(!frame.finish().escalations.is_empty(), "what it rests on");
}

/// The least distance, found by sampling `(lo, hi)` and refining each
/// sampled minimum by bisection on the slope, from the line `line` to a
/// point of the wall face over azimuth `[−½, ½]` and height `[0, 1]`: the
/// nearest point of the unit wall to each line point, its azimuth and
/// height clamped into the face (a point OF the face, so the distance is
/// one a face point stands at).
fn least_to_face(line: &Curve3<f64>, (lo, hi): (f64, f64)) -> f64 {
    let to_face = |t: f64| {
        let q = line.eval(t);
        let az = q.y.atan2(q.x).clamp(-0.5, 0.5);
        let h = q.z.clamp(0.0, 1.0);
        (q - Point3::new(az.cos(), az.sin(), h)).norm()
    };
    let n = 4000;
    let at = |k: usize| lo + (hi - lo) * k as f64 / n as f64;
    let mut least = f64::INFINITY;
    for k in 0..=n {
        let here = to_face(at(k));
        if here < least {
            least = here;
            // Refine about this sample by golden section.
            let (mut a, mut b) = (at(k.saturating_sub(1)), at((k + 1).min(n)));
            for _ in 0..80 {
                let (x1, x2) = (b - 0.618 * (b - a), a + 0.618 * (b - a));
                if to_face(x1) < to_face(x2) {
                    b = x2;
                } else {
                    a = x1;
                }
            }
            least = least.min(to_face(geom::mid_param(a, b)));
        }
    }
    least
}

/// **The tiled reading never sets aside a window a face point stands
/// in.** Random lines tangent-ish to the unit wall about the face's
/// boundary edges and corners (azimuth drawn about `±½`, height about 0
/// and 1, the touch inside or outside by up to `3ε`), each read over a
/// random window about the touch. Wherever the reading answers off the
/// face, no point of the face, sampled and bisected (`least_to_face`),
/// stands within the band's escalation of the window. At the band rows
/// the run reads (`CAD_TOLERANCE_EPS`).
///
/// Mutant: a piece's clearance read without its reach (`|dist| −
/// escalate`), red.
#[test]
fn the_tiled_reading_never_sets_aside_a_window_a_face_point_stands_in() {
    let (y, face) = wall_face();
    let b = band();
    let mut rng = test_utils::fuzz::start("face-reading-tiling");
    let (mut off, mut held) = (0, 0);
    for case in 0..test_utils::fuzz::scaled(300) {
        let edge = [-0.5, 0.5][case % 2];
        let u = edge + rng.range(-0.15, 0.15);
        let z = if case % 3 == 0 {
            rng.range(-0.2, 1.2)
        } else {
            [0.0, 1.0][case % 2] + rng.range(-0.1, 0.1)
        };
        let normal = Vec3::new(u.cos(), u.sin(), 0.0);
        let tilt = rng.range(-1.0, 1.0);
        let along = (Vec3::new(-u.sin(), u.cos(), 0.0) + Vec3::unit_z() * tilt).normalize();
        let depth = rng.range(-3.0, 3.0) * b.zero();
        let line = Curve3::Line(geom::Line {
            origin: Point3::origin() + normal * (1.0 + depth) + Vec3::unit_z() * z,
            dir: geom::stated_direction(along),
        });
        let half = rng.log_uniform(1e-4, 1.5);
        let centre = rng.range(-half, half);
        let window = (centre - half, centre + half);
        let Ok(read) = window_off_face(&y, face, &unit_wall(), &line, window, b) else {
            held += 1;
            continue;
        };
        if !read {
            held += 1;
            continue;
        }
        off += 1;
        let least = least_to_face(&line, window);
        assert!(
            least > b.escalate(),
            "case {case}: the window {window:?} read off the face, a face point {least:e} from it ({})",
            test_utils::fuzz::replay()
        );
    }
    assert!(off > 20 && held > 20, "{off} read off, {held} held");
}

/// A line tangent to the unit wall at azimuth `u` and height ½, `off`
/// outside it, its parameter the arc length from the touch.
fn tangent_line(u: f64, off: f64) -> Curve3<f64> {
    let normal = Vec3::new(u.cos(), u.sin(), 0.0);
    Curve3::Line(geom::Line {
        origin: Point3::origin() + normal * (1.0 + off) + Vec3::new(0.0, 0.0, 0.5),
        dir: geom::stated_direction(Vec3::new(-u.sin(), u.cos(), 0.0)),
    })
}

/// **A line or a circle tangent to the wall just past the face's edge is
/// read off the face, over a long window**: tangent at azimuth `½ + δ`,
/// `δ` from 0.05 down to 0.001 past the edge (those past three of the
/// touch's in-band runs, `√(2·escalate)`), half the band outside the
/// wall: a line read over four metres about the touch, and a circle of
/// radius 3 in the plane `z = ½`, tangent there from outside, read over
/// its whole turn. The cluster about the touch is cut down to the
/// tangency floor, far inside `δ`, and its ball stands clear of the edge,
/// so the window is off the face at every `δ`.
///
/// Mutants: the second-order bound dropped, or the halving stopped at a
/// fixed depth of eight, red (the ball about the touch stays wider than
/// `δ`).
#[test]
fn a_touch_just_past_the_faces_edge_is_off_the_face_over_a_long_window() {
    let (y, face) = wall_face();
    let off = band().zero() / 2.0;
    // A touch's in-band run reaches about `√(2·escalate)` either side of
    // it, and no localizer cuts finer than that run: the rows past three
    // runs from the edge are the ones the band can resolve (all six at
    // the default ε and at 1e-12, the two widest at 1e-6).
    let run = (2.0 * band().escalate()).sqrt();
    let deltas: Vec<f64> = [0.05, 0.02, 0.01, 0.005, 0.002, 0.001]
        .into_iter()
        .filter(|&d| d > 3.0 * run)
        .collect();
    assert!(deltas.len() >= 2, "{deltas:?}");
    for delta in deltas {
        let u = 0.5 + delta;
        let line = tangent_line(u, off);
        assert!(
            window_off_face(&y, face, &unit_wall(), &line, (-2.0, 2.0), band())
                .unwrap_or_else(|e| panic!("δ {delta}: {e:?}")),
            "δ {delta}: the line's window is off the face"
        );
        let normal = Vec3::new(u.cos(), u.sin(), 0.0);
        let circle = Curve3::circle(
            Point3::origin() + normal * (4.0 + off) + Vec3::new(0.0, 0.0, 0.5),
            Vec3::unit_z(),
            geom_core::Size::fixture(3.0),
            Vec3::new(-u.cos(), -u.sin(), 0.0),
        );
        assert!(
            window_off_face(
                &y,
                face,
                &unit_wall(),
                &circle,
                (-core::f64::consts::PI, core::f64::consts::PI),
                band()
            )
            .unwrap_or_else(|e| panic!("δ {delta}: {e:?}")),
            "δ {delta}: the circle's whole turn is off the face"
        );
    }
}

/// **An end-touch's arc inside the span is the span's** (the face
/// reading's touch rule): a line dipping half the band into the wall at
/// azimuth `½ + δ`, `δ` a tenth of `√escalate` past the face's edge, so
/// its touch's in-band arc reaches back across the edge onto the face.
/// Read on a span with the touch strictly inside, the touch is held
/// (`TouchOnFace`). Read on the span ending at the touch, the end's
/// point is the vertex's, but the arc's stretch inside the span still
/// reaches the face: held too, never passed as the end's.
///
/// Mutant: an end-touch read as the end's alone (its arc unread), red.
#[test]
fn an_end_touchs_arc_inside_the_span_is_read_against_the_face() {
    let (y, face) = wall_face();
    let u = 0.5 + 0.1 * band().escalate().sqrt();
    let line = tangent_line(u, -band().zero() / 2.0);
    for span in [(-0.5, 0.5), (-0.5, 0.0)] {
        let span = Span::new(&line, span);
        let answer = geom_brep::curve_face::cross(&span, &unit_wall(), band());
        let got = face_crossings(
            (&y, Operand::B),
            face,
            &unit_wall(),
            &span,
            answer,
            &solved,
            band(),
        )
        .unwrap_or_else(|e| panic!("{:?}: {e:?}", span.params()));
        let held = match got {
            FaceCrossings::Met { meetings, .. } => meetings
                .iter()
                .any(|m| matches!(m, FaceMeeting::TouchOnFace(_))),
            FaceCrossings::Refused(_) | FaceCrossings::BesideTrim(_) => true,
            FaceCrossings::Lies | FaceCrossings::Apart => false,
            FaceCrossings::Unstored(why) => panic!("a closed form is stored: {why:?}"),
        };
        assert!(
            held,
            "{:?}: the touch's arc reaches the face",
            span.params()
        );
    }
}

/// **A ball is read against a ring torus's reach, `min(r, R − r)`**: a
/// ball of radius 0.6 about a point far off the wall face (azimuth `π`),
/// against the reach of a torus of tube radius 1 about a spine of radius
/// 1.5, `0.5`: past it, the ball is not read off the face, whatever the
/// face. Against a torus of spine radius 3 (reach 1), the same ball is.
///
/// Mutant: the torus's reach read as its tube radius `r`, red.
#[test]
fn a_ball_is_read_against_a_ring_toruss_reach() {
    let (y, face) = wall_face();
    let torus = |major: f64| geom::Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(major, 1.0, geom_core::Tol::witness()),
    };
    let foot = Point3::new(-1.0, 0.0, 0.5);
    let read = |major: f64| {
        let rho = super::reach(&torus(major)).unwrap_or_else(|| panic!("a torus has a reach"));
        ball_off_face(&y, face, foot, 0.6, rho, band()).unwrap_or_else(|e| panic!("{e:?}"))
    };
    assert!(!read(1.5), "a ball past the reach 0.5 is not read off");
    assert!(read(3.0), "a ball within the reach 1 is read off the face");
}

/// **A piece is cleared of the carrier where it stands past the band
/// from it, and only there**: a line beside the wall at azimuth 0, the
/// middle of the face, read over a short window about its nearest point.
/// At `1.5·escalate` outside the wall every piece is decided past the
/// band, so the window holds no meeting; at `escalate/2`, in the band's
/// gap, the piece at the touch does not clear, and the cluster's ball,
/// about a foot the face holds, keeps the window.
///
/// Mutant: the piece test read past `2·escalate` (the window reader's
/// before the two localizations became one), red at `1.5·escalate`.
#[test]
fn a_piece_is_cleared_of_the_carrier_past_the_band_and_only_there() {
    let (y, face) = wall_face();
    let read = |lift: f64| {
        let line = tangent_line(0.0, lift * band().escalate());
        window_off_face(&y, face, &unit_wall(), &line, (-0.01, 0.01), band())
            .unwrap_or_else(|e| panic!("{e:?}"))
    };
    assert!(
        read(1.5),
        "the window stands past the band from the carrier"
    );
    assert!(
        !read(0.5),
        "the window stands in the band's gap of the face"
    );
}

/// **A cluster's ball carries the distance of its middle from the
/// carrier**: a line leaving the plane of a slab's top at 45°, from
/// `(1.3, 0, 0)`, 0.3 past the top's edge at `x = 1`, read over the unit
/// window from that point. A line against a plane has no tangency floor
/// (its level sets and the line are both straight), so the window is one
/// cluster: its middle stands `0.354` above the plane, its reach `ℓ` is
/// 0.5, and its ball of radius `ℓ + |dist| + escalate`, about the foot
/// `0.654` from the edge, holds that edge, so the window is held. Read
/// without `|dist|`, the ball (radius 0.5) stands clear of the edge.
///
/// Mutant: the cluster's ball read without its `|dist|` term, red.
#[test]
fn a_clusters_ball_carries_its_middles_distance_from_the_carrier() {
    let tol = tol();
    let prism = crate::test_support_fixtures::prism_z::<f64>(
        &[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)],
        -1.0,
        0.0,
        tol,
    );
    let (y, face) = (prism.body, prism.top_face);
    let plane = y.proven_face(face).expect_described().clone();
    assert!(matches!(plane, geom::Surface::Plane { .. }), "{plane:?}");
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let line = Curve3::Line(geom::Line {
        origin: Point3::new(1.3, 0.0, 0.0),
        dir: geom::stated_direction(Vec3::new(s, 0.0, s)),
    });
    assert!(
        !window_off_face(&y, face, &plane, &line, (0.0, 1.0), band())
            .unwrap_or_else(|e| panic!("{e:?}")),
        "the cluster's ball, `ℓ + |dist|` wide, holds the top's edge"
    );
}

/// The least distance from a point to the sphere cap of
/// [`crate::test_support_fixtures::sphere_cap`] at rim height `zr` (the
/// unit sphere below `z = zr`): the radial foot where it lies in the cap,
/// else the rim circle's nearest point, the nearer of the two.
fn to_cap(q: Point3<f64>, zr: f64) -> f64 {
    let r = (1.0 - zr * zr).sqrt();
    let xy = (q.x * q.x + q.y * q.y).sqrt();
    let rim = if xy > 0.0 {
        Point3::new(r * q.x / xy, r * q.y / xy, zr)
    } else {
        Point3::new(r, 0.0, zr)
    };
    let mut least = (q - rim).norm();
    let n = (q - Point3::origin()).norm();
    if n > 0.0 && q.z / n <= zr {
        least = least.min((n - 1.0).abs());
    }
    least
}

/// The least of `to_face` over the carrier's window `(lo, hi)`, sampled
/// and refined about each sampled minimum by golden section.
fn least_over(
    carrier: &Curve3<f64>,
    (lo, hi): (f64, f64),
    to_face: impl Fn(Point3<f64>) -> f64,
) -> f64 {
    let at = |t: f64| to_face(carrier.eval(t));
    let n = 6000;
    let t = |k: usize| lo + (hi - lo) * k as f64 / n as f64;
    let mut least = f64::INFINITY;
    for k in 0..=n {
        let here = at(t(k));
        let left = at(t(k.saturating_sub(1)));
        let right = at(t((k + 1).min(n)));
        if here <= left && here <= right || here < least {
            let (mut a, mut b) = (t(k.saturating_sub(1)), t((k + 1).min(n)));
            for _ in 0..90 {
                let (x1, x2) = (b - 0.618 * (b - a), a + 0.618 * (b - a));
                if at(x1) < at(x2) {
                    b = x2;
                } else {
                    a = x1;
                }
            }
            least = least.min(here).min(at(geom::mid_param(a, b)));
        }
    }
    least
}

/// **The face reading never sets aside a window a face point stands
/// within the escalation of, on a sphere cap or a wall's corners and
/// seams.** A sphere cap (the unit sphere below `z = 0.3`), drawn about
/// its rim, about its pole and over its high cap; the unit wall face over
/// azimuth `[−½, ½]` and height `[0, 1]`, drawn about its corners and its
/// two seams. At each drawn point `p` of the carrier, a line or a circle
/// grazes it at a depth up to `±3000·ε` along the normal: a line along a
/// random tangent, tilted; a circle in the plane of that tangent and the
/// normal, of radius from 0.05 to 3, curving away from the carrier or
/// towards it. Each is read over a window about the graze up to a full
/// turn of a circle. Wherever the reading answers off the face, no point
/// of the face, sampled and golden-refined (`to_cap` exact on the cap; on
/// the wall, the nearest wall point with its azimuth and height clamped
/// into the face), stands within the band's escalation of the window. At
/// the band rows the run reads (`CAD_TOLERANCE_EPS`).
///
/// Mutants, each red: the second-order bound without the level sets'
/// curvature `1/(ρ − |dist| − ℓ)`; without its `ℓ²·H/2` term.
#[test]
fn the_face_reading_never_sets_aside_a_window_a_face_point_stands_in_on_a_cap_or_a_wall() {
    let b = band();
    let zr = 0.3;
    let (cap_body, cap) = crate::test_support_fixtures::sphere_cap(zr, tol());
    let sphere = cap_body.proven_face(cap).expect_described().clone();
    let (wall_body, wall) = wall_face();
    let mut rng = test_utils::fuzz::start("face-reading-cap-and-wall");
    let (mut off, mut held) = ([0_usize; 2], [0_usize; 2]);
    for case in 0..test_utils::fuzz::scaled(600) {
        let on_cap = case % 2 == 0;
        // A point of the carrier near the face's boundary or on it, and
        // the carrier's unit normal there.
        let (p, n) = if on_cap {
            let polar = match case % 6 {
                0 => zr.acos() + rng.range(-0.15, 0.15),
                2 => core::f64::consts::PI - rng.range(0.0, 0.3),
                _ => rng.range(zr.acos() - 0.4, zr.acos()),
            };
            let az = rng.range(0.0, core::f64::consts::TAU);
            let n = Vec3::new(polar.sin() * az.cos(), polar.sin() * az.sin(), polar.cos());
            (Point3::origin() + n, n)
        } else {
            let u = [-0.5, 0.5][case % 4 / 2] + rng.range(-0.15, 0.15);
            let z = if case % 3 == 0 {
                rng.range(-0.2, 1.2)
            } else {
                [0.0, 1.0][case % 4 / 2] + rng.range(-0.1, 0.1)
            };
            let n = Vec3::new(u.cos(), u.sin(), 0.0);
            (Point3::origin() + n + Vec3::unit_z() * z, n)
        };
        let (t1, t2) = n.orthonormal_basis();
        let ang = rng.range(0.0, core::f64::consts::TAU);
        let along = t1 * ang.cos() + t2 * ang.sin();
        let depth = rng.range(-3000.0, 3000.0) * b.zero() * rng.log_uniform(1e-3, 1.0);
        let graze = p + n * depth;
        let (carrier, window) = if rng.unit() < 0.5 {
            let tilt = rng.range(-0.3, 0.3);
            let dir = (along + n * tilt).normalize();
            let half = rng.log_uniform(1e-3, 1.5);
            let centre = rng.range(-half, half);
            (
                Curve3::Line(geom::Line {
                    origin: graze,
                    dir: geom::stated_direction(dir),
                }),
                (centre - half, centre + half),
            )
        } else {
            let radius = rng.log_uniform(0.05, 3.0);
            // Curving away from the carrier (centre outward) or towards it.
            let out = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
            let centre = graze + n * (out * radius);
            let axis = n.cross(along).normalize();
            let circle = Curve3::circle(
                centre,
                axis,
                geom_core::Size::fixture(radius),
                (graze - centre) * (1.0 / radius),
            );
            let half = rng.range(0.01, core::f64::consts::PI);
            let mid = rng.range(-half, half) * 0.2;
            (circle, (mid - half, mid + half))
        };
        let (body, face, surface) = if on_cap {
            (&cap_body, cap, sphere.clone())
        } else {
            (&wall_body, wall, unit_wall())
        };
        let Ok(read) = window_off_face(body, face, &surface, &carrier, window, b) else {
            held[usize::from(on_cap)] += 1;
            continue;
        };
        if !read {
            held[usize::from(on_cap)] += 1;
            continue;
        }
        off[usize::from(on_cap)] += 1;
        let least = if on_cap {
            least_over(&carrier, window, |q| to_cap(q, zr))
        } else {
            least_over(&carrier, window, |q| {
                let az = q.y.atan2(q.x).clamp(-0.5, 0.5);
                let h = q.z.clamp(0.0, 1.0);
                (q - Point3::new(az.cos(), az.sin(), h)).norm()
            })
        };
        assert!(
            least > b.escalate(),
            "case {case} ({}): the window {window:?} of {carrier:?} read off the face, a face \
             point {least:e} from it ({})",
            if on_cap { "cap" } else { "wall" },
            test_utils::fuzz::replay()
        );
    }
    assert!(
        off.iter().all(|&o| o > 30) && held.iter().all(|&h| h > 30),
        "{off:?} read off, {held:?} held (wall, cap)"
    );
}

/// **A crossing past the first the face holds is never stored**, so a
/// door that would refuse it refuses nothing. A line along `−x` at height
/// `½` crosses the wall at azimuth `0`, in the face, and then at azimuth
/// `π`, off it. The reading places the first and stops there; a store
/// that refuses the second is never asked of it.
///
/// Mutant: every inside crossing stored before any is placed, red: the
/// reading answers the second's refusal.
#[test]
fn a_crossing_past_the_first_the_face_holds_is_never_stored() {
    let (y, face) = wall_face();
    let line = Curve3::Line(geom::Line {
        origin: Point3::new(1.5, 0.0, 0.5),
        dir: geom::stated_direction(-Vec3::unit_x()),
    });
    let span = Span::new(&line, (0.0, 3.0));
    let crossing = |t: f64| Meeting {
        place: geom_brep::curve_face::Place::Solved {
            t,
            point: line.eval(t),
        },
        on_span: OnSpan::Inside,
        kind: MeetingKind::Cross,
        chart: None,
    };
    let answer = Err(CrossRefusal {
        beside_ends: Vec::new(),
        open_end: false,
        found: vec![crossing(0.5), crossing(2.5)],
        windows: Vec::new(),
    });
    let store = |place: &geom_brep::curve_face::Place<f64>| match place.solved() {
        Some((t, _)) if t > 1.0 => Err(geom_brep::curve_face::StoreRefusal::Desync),
        Some((t, point)) => Ok(geom_brep::curve_face::Stored::solved(t, point)),
        None => panic!("the row's places are solved"),
    };
    let got = face_crossings(
        (&y, Operand::B),
        face,
        &unit_wall(),
        &span,
        answer,
        &store,
        band(),
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(
        matches!(&got, FaceCrossings::Met { meetings, .. }
            if matches!(meetings.as_slice(), [FaceMeeting::Inside { t, .. }] if *t == 0.5)),
        "the first crossing is the face's, and the second is never stored: {}",
        match got {
            FaceCrossings::Unstored(why) => format!("unstored {why:?}"),
            _ => "another answer".to_owned(),
        }
    );
}

/// **A spline edge's crossing is asked of the spline against the face's
/// trim edge.** The quadratic arc `x = 2t`, `y = 4t(1 − t)·H` rises
/// through a brick's face at `x = ½` at a slope of `H = 10⁻²`.
///
/// With the trim edge two escalations past the crossing, the crossing's
/// own point reads `In`, and the arc passes a fifth of the band's zero over
/// the edge: the two are one meeting, on the edge. With the trim edge
/// through the crossing it reads on the edge at its own point. With the
/// trim edge a unit away the crossing is inside the face.
#[test]
fn a_spline_crossing_on_the_trim_reads_the_edge() {
    use crate::boolean::reduce::Placed;
    const H: f64 = 1e-2;
    let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(1.0, 2.0 * H, 0.0),
        Point3::new(2.0, 0.0, 0.0),
    ];
    let net = geom::NurbsCurve3::new(kv, control, vec![1.0; 3]).unwrap();
    let carrier = Curve3::Nurbs(std::sync::Arc::new(net));
    let span = Span::new(&carrier, (0.0, 0.5));
    let at = carrier.eval(0.25);
    let read = |x1: f64| {
        let y: Body<f64> =
            crate::test_support::brick((-0.5, x1), (at.y, at.y + 3.0), (-1.0, 1.0), tol());
        let face = y
            .faces()
            .map(|(k, _)| k)
            .find(|&k| {
                crate::face_normal::face_plane(&y, k)
                    .is_some_and(|plane| plane.normal.dot(Vec3::unit_y()) < -0.5)
            })
            .expect("the brick has the face");
        let surface = y.proven_face(face).expect_described().clone();
        let alone = super::place_meeting(&y, Operand::B, face, &surface, at, None, band());
        let answer = geom_brep::curve_face::cross(&span, &surface, band());
        let got = face_crossings(
            (&y, Operand::B),
            face,
            &surface,
            &span,
            answer,
            &|place| place.stored(&span, &surface, band()),
            band(),
        );
        (alone, got)
    };
    let one = |got: &Result<FaceCrossings<f64>, crate::boolean::BooleanError>,
               want: fn(&FaceContainment) -> bool| {
        matches!(
            got,
            Ok(FaceCrossings::Met { meetings, windowed: false })
                if matches!(
                    &meetings[..],
                    [FaceMeeting::Inside { placed: Placed::At(at, _), .. }] if want(at)
                )
        )
    };
    let (alone, near) = read(0.5 + 2.0 * band().escalate());
    assert!(
        matches!(alone, Ok(Placed::At(FaceContainment::In, _)))
            && one(&near, |at| matches!(at, FaceContainment::OnEdge(_))),
        "two escalations inside the edge the arc passes over, the crossing is the edge's"
    );
    let (alone, over) = read(0.5);
    assert!(
        matches!(alone, Ok(Placed::At(FaceContainment::OnEdge(_), _)))
            && one(&over, |at| matches!(at, FaceContainment::OnEdge(_))),
        "on the trim edge, the crossing reads on it: {:?}",
        over.as_ref().err()
    );
    let (_, far) = read(1.5);
    assert!(
        matches!(
            far,
            Ok(FaceCrossings::Met { ref meetings, windowed: false })
                if matches!(
                    meetings[..],
                    [FaceMeeting::Inside { placed: Placed::At(FaceContainment::In, _), .. }]
                )
        ),
        "a trim edge a unit away leaves the crossing inside the face"
    );
}

/// **A crossing's side of a trim edge, by how far over the edge its
/// curve passes** (`geom-core`'s README, DL5.2). The curve is a line or a
/// straight cubic at a sine of `10⁻³` to the brick's face `y = 0`, and the
/// face's trim edge stands where the curve is `over` zero bands above the
/// plane, so the crossing stands `10³·over` zero bands inside the edge
/// (outside, where `over` is negative). The face's other edge stands far
/// behind the crossing, or where the curve is `behind` zero bands under
/// the plane.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls face_crossings, which
// carries it; reads no bracket of its own
fn beside_the_trim<T>(spline: bool, over: f64, behind: Option<f64>) -> String
where
    T: geom_core::Certifies
        + geom_core::Bounds
        + geom_brep::curve_face::StoresCrossing
        + crate::props::AtRestPolicy,
{
    const SINE: f64 = 1e-3;
    let at = |x: f64| Point3::new(x, SINE * x, 0.0);
    let point = |x: f64| at(x).map(T::from_f64);
    let carrier = if spline {
        let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
        let knots = geom_core::spline::Knots::from(
            geom_core::spline::KnotVector::clamped(knots, 3).unwrap(),
        );
        let control = [-0.12, -0.02, 0.08, 0.18].map(point).to_vec();
        let net = geom::NurbsCurve3::new(knots.fixture_at(T::from_f64), control, vec![T::one(); 4])
            .unwrap();
        Curve3::Nurbs(std::sync::Arc::new(net))
    } else {
        let dir = geom::stated_direction((at(1.0) - Point3::origin()).normalize());
        Curve3::Line(geom::Line {
            origin: point(-0.12),
            dir: dir.fixture_at(T::from_f64),
        })
    };
    let span = Span::new(
        &carrier,
        (T::zero(), T::from_f64(if spline { 1.0 } else { 0.3 })),
    );
    let x1 = over * band().zero() / SINE;
    let x0 = behind.map_or(-0.5, |behind| -behind * band().zero() / SINE);
    let brick = ((x0, x1), (0.0, 1.0), (-1.0, 1.0));
    let y: Body<T> = crate::test_support::brick(brick.0, brick.1, brick.2, tol());
    // The face's place among the faces, found once on an `f64` brick: the
    // builder orders them alike for every size and scalar.
    static NTH: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let nth = *NTH.get_or_init(|| {
        let witness: Body<f64> = crate::test_support::brick(brick.0, brick.1, brick.2, tol());
        witness
            .faces()
            .position(|(k, _)| {
                crate::face_normal::face_plane(&witness, k)
                    .is_some_and(|plane| plane.normal.dot(Vec3::unit_y()) < -0.5)
            })
            .expect("the brick has the face")
    });
    let (face, _) = y.faces().nth(nth).expect("the bricks' faces agree");
    let surface = y.proven_face(face).expect_described().clone();
    let answer = geom_brep::curve_face::cross(&span, &surface, band());
    let got = face_crossings(
        (&y, Operand::B),
        face,
        &surface,
        &span,
        answer,
        &|place| place.stored(&span, &surface, band()),
        band(),
    );
    side_read(got, |p| {
        let gap = (p.x - T::from_f64(x1)).abs();
        assert!(
            geom_core::Margin::of(gap)
                .value()
                .point_value()
                .is_none_or(|gap| gap <= band().zero()),
            "the meeting stands at the edge, not at the root: {gap:?}"
        );
    })
}

/// How a face reading placed its one crossing: the side of the trim, "in
/// band" for a refusal at the band, or what else it said. `at_edge` is
/// asked of the point of a meeting on an edge.
fn side_read<T: geom_core::Decide>(
    got: Result<FaceCrossings<T>, BooleanError>,
    at_edge: impl Fn(Point3<T>),
) -> String {
    use crate::boolean::reduce::Placed;
    match got {
        Ok(FaceCrossings::Met { meetings, .. }) => match &meetings[..] {
            [FaceMeeting::End] => "end".to_owned(),
            [FaceMeeting::Inside { p, placed, .. }] => match placed {
                Placed::At(FaceContainment::OnEdge(_), _) => {
                    at_edge(*p);
                    "edge".to_owned()
                }
                Placed::At(FaceContainment::OnVertex(_), _) => "vertex".to_owned(),
                Placed::At(FaceContainment::In, _) => "in".to_owned(),
                Placed::Out => "out".to_owned(),
                _ => "another placement".to_owned(),
            },
            _ => format!("{} meetings", meetings.len()),
        },
        Ok(FaceCrossings::Refused(why)) => match why.why {
            CrossWhy::Method { fault, .. } => match fault.kind() {
                geom_brep::curve_pair::MeetKind::Escalated(_)
                | geom_brep::curve_pair::MeetKind::Touch(_) => "in band".to_owned(),
                _ => format!("{fault:?}"),
            },
            why => format!("{why:?}"),
        },
        Ok(FaceCrossings::BesideTrim(super::TrimWhy::InBand(_))) => "in band".to_owned(),
        Ok(FaceCrossings::BesideTrim(super::TrimWhy::End(end, _))) => format!("{end:?} in band"),
        Ok(FaceCrossings::BesideTrim(super::TrimWhy::Unread(why))) => format!("{why:?}"),
        Ok(_) => "another reading".to_owned(),
        Err(why) => format!("{why:?}"),
    }
}

/// By how far over the trim edge a curve passes, in zero bands, how its
/// crossing reads: within the zero the crossing and the edge are one
/// meeting, in the band's gap it is refused, and past it the root's own
/// side.
const BESIDE_THE_TRIM: [(f64, &str); 9] = [
    (0.0, "edge"),
    (0.5, "edge"),
    (-0.5, "edge"),
    (1.5, "in band"),
    (5.0, "in band"),
    (9.0, "in band"),
    (-5.0, "in band"),
    (15.0, "in"),
    (-15.0, "out"),
];

/// **A crossing's side is asked of its curve against the trim edge, not
/// read at its own point** ([`super::trim_side`]): the table above, for a
/// line and for a straight spline. Half a zero band over the edge, the
/// root stands hundreds of zero bands from it.
///
/// Mutants: the pass's meeting not taken, red at half a band; the
/// crossing's own point read wherever it is off the boundary, red at five.
#[test]
fn a_crossing_is_read_against_the_trim_by_how_near_its_curve_passes() {
    let mut wrong = Vec::new();
    for (over, want) in BESIDE_THE_TRIM {
        for (what, got) in [
            ("a line", beside_the_trim::<f64>(false, over, None)),
            ("a spline", beside_the_trim::<f64>(true, over, None)),
        ] {
            if got != want {
                wrong.push(format!("{what}, {over} over: {want}, got {got}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **On a curved face too**: a line and a straight spline leaving the
/// wall across its bottom rim at a sine of `10⁻³`, by how far inside the
/// wall they pass the rim, read as the table above says. In the band's
/// gap the points of the curve near the rim stand off the wall by more
/// than the band's zero, and none of them is handed on as a point of it.
///
/// Mutant: a point beside the rim placed as one held on the wall, red (the
/// held point's own check panics).
#[test]
fn a_crossing_of_a_wall_is_read_against_its_rim_by_how_near_its_curve_passes() {
    const SINE: f64 = 1e-3;
    let (y, face) = wall_face();
    let surface = unit_wall();
    let out = Vec3::new(0.2f64.cos(), 0.2f64.sin(), 0.0);
    let d = (out * SINE + Vec3::unit_z()).normalize();
    let mut wrong = Vec::new();
    for spline in [false, true] {
        for (over, want) in BESIDE_THE_TRIM {
            let start = Point3::origin() + out * (1.0 - over * band().zero()) - d * 0.12;
            let carrier = if spline {
                let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
                let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
                let control = [0.0, 0.1, 0.2, 0.3].map(|s| start + d * s).to_vec();
                let net = geom::NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap();
                Curve3::Nurbs(std::sync::Arc::new(net))
            } else {
                Curve3::Line(geom::Line {
                    origin: start,
                    dir: geom::stated_direction(d),
                })
            };
            let span = Span::new(&carrier, (0.0, if spline { 1.0 } else { 0.3 }));
            let answer = geom_brep::curve_face::cross(&span, &surface, band());
            let read = face_crossings(
                (&y, Operand::B),
                face,
                &surface,
                &span,
                answer,
                &|place| place.stored(&span, &surface, band()),
                band(),
            );
            let got = side_read(read, |p| assert!(p.z.abs() <= band().zero(), "{p:?}"));
            if got != want {
                wrong.push(format!("spline {spline}, {over} over: {want}, got {got}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **A crossing whose curve comes within the band of two opposite edges of
/// the face refuses**: the edges stand a thousand zero bands apart, so the
/// crossing is not one meeting with both, and neither is it shown apart
/// from either. Past the band of one of them, it is the other's.
///
/// At `Interval` alike, where the pass reads neither edge against the
/// spline
/// (`work/cpair/a-straight-spline-against-a-line-exhausts-the-walk-at-interval.md`)
/// and the points come from the search beside each edge.
///
/// Mutants: the first point of the list taken whatever else is on it, red;
/// the search stopped at the first edge it finds, red at `Interval`.
#[test]
fn a_crossing_near_two_edges_of_the_trim_refuses() {
    for spline in [false, true] {
        let got = beside_the_trim::<f64>(spline, 0.5, Some(0.5));
        assert_eq!(got, "TwoPlaces", "spline {spline}");
        let got = beside_the_trim::<geom_core::Interval>(spline, 0.5, Some(0.5));
        assert_eq!(got, "TwoPlaces", "spline {spline} at Interval");
        let got = beside_the_trim::<f64>(spline, 0.5, Some(15.0));
        assert_eq!(got, "edge", "spline {spline}, clear of the edge behind");
        // The edge behind in the band's gap: the crossing is one meeting
        // with the edge its curve comes within the band of.
        let got = beside_the_trim::<f64>(spline, 0.5, Some(5.0));
        assert_eq!(got, "edge", "spline {spline}, the edge behind in the gap");
    }
}

/// **At `Interval` a line's crossing reads the trim as the table above
/// says, and a straight spline's does but for the refusal's words in the
/// gap**: the pair walk runs out of budget on a straight spline against a
/// line
/// (`work/cpair/a-straight-spline-against-a-line-exhausts-the-walk-at-interval.md`),
/// so there it refuses as unread. Within the zero it reads the edge at a
/// point of the spline that stands on it.
#[test]
fn an_interval_crossing_is_read_against_the_trim_or_refused_as_unread() {
    let mut wrong = Vec::new();
    for spline in [false, true] {
        for (over, want) in BESIDE_THE_TRIM {
            let got = beside_the_trim::<geom_core::Interval>(spline, over, None);
            let unread = spline && want == "in band" && got == "Member";
            if got != want && !unread {
                wrong.push(format!("spline {spline}, {over} over: {want}, got {got}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **A circle's bisected crossing that lands on the face's trim edge
/// reads the edge.** The circle leans out of every plane the wall's axis
/// names, so its crossing of the wall is bisected, and it passes through
/// the wall at a point of the face's bottom rim. The crossing is stored
/// inside the bracket the bisection closed on, two adjacent scalars, and
/// its own point reads the rim: `OnEdge`, as a closed form's would read.
#[test]
fn a_circles_bisected_crossing_on_the_trim_edge_reads_the_edge() {
    use crate::boolean::reduce::Placed;
    use geom_brep::curve_face::{Candidates, Place};
    let (y, face) = wall_face();
    let surface = unit_wall();
    let on_rim = Point3::new(0.2f64.cos(), 0.2f64.sin(), 0.0);
    let axis = Vec3::new(0.3, -0.5, 1.0).normalize();
    let u = axis.cross(Vec3::unit_y()).normalize();
    let radius = 1.3;
    // The circle's point at `θ = π` is `on_rim`.
    let circle = Curve3::circle(
        on_rim + u * radius,
        axis,
        geom_core::Size::fixture(radius),
        u,
    );
    let pi = core::f64::consts::PI;
    let span = Span::new(&circle, (pi - 0.2, pi + 0.2));
    let answer = geom_brep::curve_face::cross(&span, &surface, band());
    let found = answer.as_ref().expect("the circle crosses the wall");
    let [m] = found.meetings[..] else {
        panic!("one crossing in the span: {:?}", found.meetings);
    };
    let Place::Proposed(found) = m.place else {
        panic!("the crossing is bisected: {m:?}");
    };
    assert!(
        matches!(m.on_span, OnSpan::Inside),
        "inside the span: {m:?}"
    );
    let (lo, hi) = found.bracket();
    assert!(
        hi.to_bits() == lo.next_up().to_bits(),
        "bisected to two adjacent scalars: [{lo}, {hi}]"
    );
    let stored = m.place.stored(&span, &surface, band()).expect("the door");
    let (t, p, candidates) = stored.into_parts();
    assert!(
        (t - pi).abs() < 1e-12 && (p - on_rim).norm() < 1e-12,
        "the crossing is the rim's point: {t} {p:?}"
    );
    assert!(
        matches!(
            candidates,
            Candidates::Within(reach)
                if radius * (hi - lo) <= geom_core::test_support::metres_of(reach.along())
                    && geom_core::test_support::metres_of(reach.along()) <= radius * (hi - lo) * (1.0 + 1e-9)
        ),
        "stored with the circle's length over its bracket, {}, for its reach: {candidates:?}",
        radius * (hi - lo)
    );
    let got = face_crossings(
        (&y, Operand::B),
        face,
        &surface,
        &span,
        answer,
        &|place| place.stored(&span, &surface, band()),
        band(),
    );
    assert!(
        matches!(
            got,
            Ok(FaceCrossings::Met { ref meetings, windowed: false })
                if matches!(
                    meetings[..],
                    [FaceMeeting::Inside { placed: Placed::At(FaceContainment::OnEdge(_), _), .. }]
                )
        ),
        "the crossing on the rim reads the rim's edge: {}",
        match &got {
            Ok(FaceCrossings::Met { meetings, windowed }) => format!(
                "met, windowed {windowed}: {:?}",
                meetings
                    .iter()
                    .map(|m| match m {
                        FaceMeeting::Inside {
                            placed: Placed::At(at, _),
                            ..
                        } => format!("{at:?}"),
                        FaceMeeting::Inside { .. } => "not placed in the trim".to_owned(),
                        FaceMeeting::End => "an end".to_owned(),
                        FaceMeeting::TouchOnFace(_) => "a touch".to_owned(),
                    })
                    .collect::<Vec<_>>()
            ),
            Ok(FaceCrossings::Refused(refused)) => format!("refused: {:?}", refused.why),
            Ok(_) => "another reading".to_owned(),
            Err(why) => format!("{why:?}"),
        }
    );
}

/// **The wall face on a spline chart**: [`wall_face`] recharted onto the
/// exact rational quadratic arc over azimuth `[−½, ½]` times `z` over
/// `[−1, 2]`, its knots on `[base, base + 1]` both ways. The face's
/// bottom rim is a trim edge inside the chart, as it is on the wall.
fn spline_wall_face(base: f64) -> (Body<f64>, FaceKey, geom::Surface<f64>) {
    use geom_core::spline::Knots;
    let (mut y, face) = wall_face();
    let a = 0.5f64;
    let mut control = Vec::new();
    for (x, w) in [
        (a.cos(), -a.sin()),
        (1.0 / a.cos(), 0.0),
        (a.cos(), a.sin()),
    ] {
        for z in [-1.0, 2.0] {
            control.push(Point3::new(x, w, z));
        }
    }
    let weights = vec![1.0, 1.0, a.cos(), a.cos(), 1.0, 1.0];
    let kv = |p: usize| {
        let m = core::num::NonZeroUsize::new(p + 1).unwrap();
        Knots::new(vec![(base, m), (base + 1.0, m)], p).unwrap()
    };
    let chart = geom::NurbsSurface::new(kv(2), kv(1), control, weights).unwrap();
    let surface = geom::Surface::Nurbs(std::sync::Arc::new(chart));
    // Lifts `RechartUnvouched`: the face keeps the wall's own rim arcs,
    // which lie on the chart but which no edge vouches on it; the row's
    // premise is a spline face trimmed by them.
    y.lifting_rechart_refusals_for_tests(|y| {
        y.set_face_surfaces_describing(
            vec![crate::construction::Rechart::new(
                surface.clone(),
                face,
                geom_brep::FaceSense::ALONG,
            )],
            &[],
            tol(),
        )
    })
    .unwrap_or_else(|e| panic!("the rechart: {e:?}"));
    (y, face, surface)
}

/// The line through the spline wall at azimuth `0.2` and height `z`,
/// leaning in and up out of every plane the wall's axis names, crossing
/// the wall at `t = 1` of the span `[0, 1.5]`; and that point. At
/// `z = 0` it is on the face's bottom rim.
fn line_through_the_wall(z: f64) -> (Curve3<f64>, Point3<f64>) {
    let at = Point3::new(0.2f64.cos(), 0.2f64.sin(), z);
    let d = Vec3::new(-0.6, 0.3, 0.7).normalize();
    (Curve3::line(at - d, geom::stated_direction(d)), at)
}

/// **A line's closed crossing of a spline chart that lands on the
/// face's trim edge reads the edge**, as
/// [`a_circles_bisected_crossing_on_the_trim_edge_reads_the_edge`] reads
/// a circle's. The line arm closes on the crossing to a few scalars, so
/// its reach is far inside the band's zero and the boundary reading at
/// its point is every candidate's: `OnEdge`.
///
/// The recharted face is one production cannot make: its rim arcs are
/// not vouched on the chart, and its trim reads only on its boundary
/// (crossings at `z = 0.5`, `10⁻⁷` and `1.5` each read
/// `Placed::Unplaced`, where [`wall_face`] reads `In`, `In`, `Out`). The
/// `OnEdge` here is the 3-D boundary pre-pass's; a real spline wall's
/// rim, a vouched edge, may read differently.
///
/// Mutant: the advance read off the cell the walk found the crossing in
/// rather than the region its closing kept, the bracket is the cell's
/// (`6·10⁻⁸` here), not a few scalars.
#[test]
fn a_lines_closed_crossing_on_a_spline_charts_trim_edge_reads_the_edge() {
    use crate::boolean::reduce::Placed;
    use geom_brep::curve_face::{Candidates, Place};
    let (y, face, surface) = spline_wall_face(0.0);
    let (line, on_rim) = line_through_the_wall(0.0);
    let span = Span::new(&line, (0.0, 1.5));
    let answer = geom_brep::curve_face::cross(&span, &surface, band());
    let found = answer.as_ref().expect("the line crosses the chart");
    let [m] = found.meetings[..] else {
        panic!("one crossing in the span: {:?}", found.meetings);
    };
    let Place::Proposed(proposal) = m.place else {
        panic!("the line arm proposes its crossing: {m:?}");
    };
    assert!(
        matches!(m.on_span, OnSpan::Inside),
        "inside the span: {m:?}"
    );
    let (lo, hi) = proposal.bracket();
    assert!(
        hi.to_bits() - lo.to_bits() <= 4,
        "closed to a few scalars: [{lo}, {hi}]"
    );
    let few = 4.0 * f64::EPSILON;
    assert!(
        lo - few <= 1.0 && 1.0 <= hi + few,
        "about the crossing: [{lo}, {hi}]"
    );
    let (t, p, candidates) = m
        .place
        .stored(&span, &surface, band())
        .expect("the door")
        .into_parts();
    assert!(
        (t - 1.0).abs() < 1e-12 && (p - on_rim).norm() < 1e-12,
        "the crossing is the rim's point: {t} {p:?}"
    );
    assert!(
        matches!(
            candidates,
            Candidates::Within(reach) if hi - lo <= geom_core::test_support::metres_of(reach.along())
                && geom_core::test_support::metres_of(reach.along()) <= (hi - lo).next_up()
        ),
        "stored with its bracket's length, rounded outward, for its reach, {}: {candidates:?}",
        hi - lo
    );
    let got = face_crossings(
        (&y, Operand::B),
        face,
        &surface,
        &span,
        answer,
        &|place| place.stored(&span, &surface, band()),
        band(),
    );
    assert!(
        matches!(
            got,
            Ok(FaceCrossings::Met { ref meetings, windowed: false })
                if matches!(
                    meetings[..],
                    [FaceMeeting::Inside { placed: Placed::At(FaceContainment::OnEdge(_), _), .. }]
                )
        ),
        "the crossing on the rim reads the rim's edge"
    );
}

/// **A line's crossing of a spline chart on knots at `10¹⁰` is not
/// stored: on the face's trim edge, inside the face, or outside it.** The
/// same wall and lines, its knots on `[10¹⁰, 10¹⁰ + 1]`, where one step of
/// a parameter is about `2·10⁻⁶`. The line arm's closing reads no cut
/// once its parts' rectangles have no area, so each crossing keeps the
/// region its narrowing left (`line_patch`'s
/// `a_crossing_the_charts_parameters_do_not_resolve_keeps_its_region`),
/// far wider than the few scalars it closes to on knots at zero, and
/// still holding the crossing.
///
/// The storing door's check refuses it (DL5.2), and not for the
/// bracket's width: with the closing let run on parts of no area, every
/// bracket closes to a few scalars on the root and the door still
/// refuses (`geom_brep::StoredRootRead::SplineFaceOn`). The refusal is the door's
/// foot check at this knot magnitude, whose foot parameters are as
/// coarse as the chart's: the candidate is `Off`, or its projection's
/// best iterate does not read as a foot at the band (`NoFoot`), the
/// residual along the chart a parameter step there. The face reading
/// hands it back rather than placing a point the door did not admit.
#[test]
fn a_lines_crossing_of_a_spline_chart_on_far_knots_is_unstored() {
    use geom_brep::curve_face::{Place, StoreRefusal};
    let (y, face, surface) = spline_wall_face(1e10);
    for z in [0.0, 0.5, 1.5] {
        let (line, _) = line_through_the_wall(z);
        let span = Span::new(&line, (0.0, 1.5));
        let answer = geom_brep::curve_face::cross(&span, &surface, band());
        let found = answer.as_ref().expect("the line crosses the chart");
        let [m] = found.meetings[..] else {
            panic!("z {z}: one crossing in the span: {:?}", found.meetings);
        };
        let Place::Proposed(proposal) = m.place else {
            panic!("z {z}: the line arm proposes its crossing: {m:?}");
        };
        let (lo, hi) = proposal.bracket();
        assert!(
            lo <= 1.0 + 1e-12 && 1.0 - 1e-12 <= hi && hi.to_bits() - lo.to_bits() > 1000,
            "z {z}: the bracket holds the crossing, a thousand scalars wider than a \
             closed one: [{lo}, {hi}]"
        );
        assert!(
            matches!(
                m.place.stored(&span, &surface, band()),
                Err(StoreRefusal::Unadmitted(_) | StoreRefusal::NoFoot)
            ),
            "z {z}: the door's check refuses the crossing: {:?}",
            m.place.stored(&span, &surface, band())
        );
        let got = face_crossings(
            (&y, Operand::B),
            face,
            &surface,
            &span,
            answer,
            &|place| place.stored(&span, &surface, band()),
            band(),
        );
        assert!(
            matches!(
                got,
                Ok(FaceCrossings::Unstored(
                    StoreRefusal::Unadmitted(_) | StoreRefusal::NoFoot
                ))
            ),
            "z {z}: the face reading hands the door's refusal back"
        );
    }
}

/// The face `y = 0` of a brick, facing `−y`.
fn low_y_face(y: &Body<f64>) -> FaceKey {
    y.faces()
        .map(|(k, _)| k)
        .find(|&k| {
            crate::face_normal::face_plane(y, k)
                .is_some_and(|plane| plane.normal.dot(Vec3::unit_y()) < -0.5)
        })
        .expect("the brick has the face")
}

/// How [`face_crossings`] reads each crossing of `carrier` over `run`
/// with the brick's face `y = 0`, and the point each stands at.
fn each_side(
    y: &Body<f64>,
    carrier: &Curve3<f64>,
    run: (f64, f64),
) -> Result<Vec<(Point3<f64>, String)>, String> {
    let face = low_y_face(y);
    let surface = y.proven_face(face).expect_described().clone();
    let span = Span::new(carrier, run);
    let answer = geom_brep::curve_face::cross(&span, &surface, band());
    let got = face_crossings(
        (y, Operand::B),
        face,
        &surface,
        &span,
        answer,
        &|place| place.stored(&span, &surface, band()),
        band(),
    );
    match got {
        Ok(FaceCrossings::Met { meetings, .. }) => Ok(meetings
            .into_iter()
            .filter_map(|m| match m {
                FaceMeeting::Inside { p, placed, .. } => Some((
                    p,
                    match placed {
                        crate::boolean::reduce::Placed::At(at, _) => format!("{at:?}"),
                        crate::boolean::reduce::Placed::Out => "Out".to_owned(),
                        _ => "another placement".to_owned(),
                    },
                )),
                _ => None,
            })
            .collect()),
        Ok(FaceCrossings::Refused(why)) => Err(format!("refused: {:?}", why.why)),
        Ok(_) => Err("another reading".to_owned()),
        Err(why) => Err(format!("{why:?}")),
    }
}

/// **A crossing is not one meeting with a trim edge its curve reaches only
/// after it has left the face's carrier past the band.** A unit circle
/// rises through the face `y = 0`, stands `over` zero bands above it at its
/// top, and comes down through the face's trim edge. Past the escalation
/// at its top, its first crossing stands deep inside the face, hundreds of
/// microns from the trim edge, and reads `In` there.
///
/// The part read about the crossing ends short of the edge at each of these,
/// so they do not hold what drops an edge that the part does reach:
/// [`a_dip_the_doubled_points_step_over_is_told_by_the_way_there`] does.
#[test]
fn a_crossing_is_told_apart_from_the_curves_next_crossing_on_the_trim() {
    let mut wrong = Vec::new();
    for over in [12.0, 15.0, 19.0, 21.0, 25.0, 40.0] {
        let h = over * band().zero();
        // The half chord the circle cuts on `y = 0`.
        let c = (h * (2.0 - h)).sqrt();
        let y: Body<f64> = crate::test_support::brick((-1.0, c), (0.0, 1.0), (-1.0, 1.0), tol());
        let circle = Curve3::Circle(geom::Circle::new(
            geom::Frame::new(
                Point3::new(0.0, h - 1.0, 0.0),
                -Vec3::unit_z(),
                Vec3::new(0.0, -1.0, 0.0),
            ),
            geom_core::Size::fixture(1.0),
        ));
        // From `−y` up over the top at `π` and down again.
        let read = each_side(
            &y,
            &circle,
            (std::f64::consts::PI - 0.5, std::f64::consts::PI + 0.5),
        );
        let good = matches!(&read, Ok(all) if matches!(
            all.first(),
            Some((p, at)) if at == "In" && (p.x + c).abs() < 0.1 * c
        ));
        if !good {
            wrong.push(format!("{over} over, half chord {c:e}: {read:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// How the first crossing of `carrier` over `run` reads against `face` of
/// `y`, read alone. The crossings are found at a gap narrower than the
/// run's, at which a curve within the band's own gap of the surface refuses
/// as a graze.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls face_crossings, which
// carries the bound; reads no bracket of its own
fn first_side<T>((y, face): (&Body<T>, FaceKey), carrier: &Curve3<T>, run: (T, T)) -> String
where
    T: geom_core::Certifies
        + geom_core::Bounds
        + geom_brep::curve_face::StoresCrossing
        + crate::props::AtRestPolicy,
{
    let surface = y.proven_face(face).expect_described().clone();
    let span = Span::new(carrier, run);
    let zero = band().zero();
    let narrow = Band::new(zero, 1.25 * zero).unwrap();
    let mut answer = geom_brep::curve_face::cross(&span, &surface, narrow)
        .expect("the curve crosses the surface twice");
    assert_eq!(answer.meetings.len(), 2, "two crossings");
    answer.meetings.truncate(1);
    let got = face_crossings(
        (y, Operand::B),
        face,
        &surface,
        &span,
        Ok(answer),
        &|place| place.stored(&span, &surface, band()),
        band(),
    );
    side_read(got, |_| ())
}

/// How far past a crossing a span runs, at least a tenth, so that a point
/// that `curve_face::Stored::part_about` asks stands `at` of `half` past the
/// crossing, and the next one twice that. With `half` half the way to the
/// next crossing, points at 0.7 and 1.4 step over the middle of the way.
fn over_the_dip(half: f64, at: f64) -> f64 {
    let mut reach = at * half;
    while reach < 0.1 {
        reach *= 2.0;
    }
    reach
}

/// **What the pass cannot read past the crossing's own stretch does not
/// speak against it.** A chord dips ten and a half zero bands inside a unit
/// wall and comes out some five zero bands past the wall's upright trim edge,
/// in the band's gap: the pass does not read that edge, at a window beside
/// it. The points that choose the part read step over the dip
/// ([`over_the_dip`]), so the part holds the edge. The chord's first crossing
/// is inside the face, and between the two the chord is decided off the wall,
/// so the first reads `In`.
///
/// Mutant: an unread member past the stretch not told off, red.
#[test]
fn a_member_unread_past_the_crossings_stretch_does_not_refuse_it() {
    let zero = band().zero();
    let dip = (1.0 - 10.5 * zero).acos();
    let mut y = Body::<f64>::new();
    let face = cyl_wall_sheet(
        &mut y,
        CylFrame::canonical(1.0),
        (-1.0, dip - 5.0 * zero / dip),
        (-1.0, 1.0),
        tol(),
    );
    set_sheet_sense(&mut y, face, geom_brep::FaceSense::ALONG, tol());
    let chord = Curve3::line(
        Point3::new(dip.cos(), 0.0, 0.0),
        geom_core::UnitVec3::exact_y(),
    );
    let half = dip.sin();
    let run = (-0.1, over_the_dip(half, 0.7) - half);
    assert_eq!(first_side((&y, face), &chord, run), "in");
}

/// **A trim edge met over a stretch that leaves the surface, or may, is not
/// the crossing's.** A unit circle stands `over` zero bands above the face
/// `y = 0` at its top and meets the face's edge at its second crossing; its
/// first is read.
///
/// - Ten and a half over, with the face's opposite edge in the band's gap at
///   the first crossing: each edge is searched beside, and the point found on
///   the far one is the second crossing's. In band, by the near one. The
///   points that choose the part read step over the dip ([`over_the_dip`]),
///   so the part holds the far edge.
/// - Five over: the stretch rises into the band's gap, so the crossing and
///   the edge are neither one meeting nor shown apart. In band.
///
/// Mutants: a point the search finds past the stretch taken, red at the
/// first; an undecided stretch passed over, red at the second.
#[test]
fn an_edge_met_past_the_crossings_stretch_or_over_an_undecided_one_is_not_its() {
    let zero = band().zero();
    for (over, behind) in [(10.5, Some(5.0)), (5.0, None)] {
        let h: f64 = over * zero;
        let c = (h * (2.0 - h)).sqrt();
        let lo = behind.map_or(-1.0, |b: f64| -c - b * zero / c);
        let y: Body<f64> = crate::test_support::brick((lo, c), (0.0, 1.0), (-1.0, 1.0), tol());
        let circle = Curve3::Circle(geom::Circle::new(
            geom::Frame::new(
                Point3::new(0.0, h - 1.0, 0.0),
                -Vec3::unit_z(),
                Vec3::new(0.0, -1.0, 0.0),
            ),
            geom_core::Size::fixture(1.0),
        ));
        let first = std::f64::consts::PI - c.asin();
        let run = (first - 0.25, first + over_the_dip(c.asin(), 0.7));
        let got = first_side((&y, low_y_face(&y)), &circle, run);
        assert_eq!(got, "in band", "{over} over, {behind:?} behind");
    }
}

/// **Nor is such an edge passed over at `Interval`, where another edge is
/// met.** A chord stated as a cubic dips five zero bands inside a wall, and
/// stands half a zero band outside it at both upright edges, each just past
/// a crossing. The first crossing is one meeting with the near edge; the way
/// to the far one dips into the band's gap, so whether that is the same
/// meeting is not known. In band.
///
/// The wall's radius is a centimetre: on one of a metre the chord runs so
/// nearly along it that a crossing's place is past what is read as real
/// numbers, and neither `f64` nor `Interval` stores it.
///
/// Mutant: an undecided stretch passed over, red (`edge`). The pass meets
/// both edges here, so the search beside an unread one is not reached
/// (`work/oneround/no-row-reaches-the-search-beside-an-edge-over-an-undecided-stretch.md`).
#[test]
fn an_edge_over_an_undecided_stretch_is_not_passed_over_at_interval() {
    use geom_core::{Interval, Real};
    let zero = band().zero();
    let radius = 0.01;
    let x = radius - 5.0 * zero;
    // The chord's radius at azimuth `a` is `x / cos a`.
    let edge = (x / (radius + 0.5 * zero)).acos();
    let mut y = Body::<Interval>::new();
    let face = cyl_wall_sheet(
        &mut y,
        CylFrame::canonical(radius),
        (-edge, edge),
        (-1.0, 1.0),
        tol(),
    );
    set_sheet_sense(&mut y, face, geom_brep::FaceSense::ALONG, tol());
    let knots = geom_core::spline::Knots::from(
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
            .unwrap(),
    );
    let control = [-0.0036, -0.0006, 0.0024, 0.0054]
        .map(|along| Point3::new(x, along, 0.0).map(Interval::from_f64))
        .to_vec();
    let net = geom::NurbsCurve3::new(
        knots.fixture_at(Interval::from_f64),
        control,
        vec![Interval::one(); 4],
    );
    let chord = Curve3::Nurbs(std::sync::Arc::new(net.unwrap()));
    let run = (Interval::zero(), Interval::one());
    assert_eq!(first_side((&y, face), &chord, run), "in band");
}

/// **A crossing is not read as a boundary meeting its curve reaches only
/// by leaving the band of the surface.** A line dips through the wall: it
/// enters at `A`, a fraction of a millimetre inside the face, and leaves at
/// `B` on the bottom rim. Between them it stands 2.1 escalations inside the
/// wall, decided off it, so `A` and the rim are not one meeting, and `A`
/// reads `In` at its own point. The part read about `A` ends in the dip,
/// short of the rim.
#[test]
fn a_crossing_is_not_read_as_a_meeting_past_a_dip() {
    use crate::boolean::reduce::Placed;
    let esc = band().escalate();
    let h = 2.1 * esc;
    let c = (1.0 - (1.0 - h) * (1.0 - h)).sqrt();
    for cos in [0.9, 0.6] {
        let dir = Vec3::new(0.0, cos, -f64::sqrt(1.0 - cos * cos));
        let b = Point3::new(1.0 - h, c, 0.0);
        let a = b - dir * (2.0 * c / cos);
        let carrier = Curve3::Line(geom::Line {
            origin: a - dir * 0.1,
            dir: geom::stated_direction(dir),
        });
        let span = Span::new(&carrier, (0.0, 0.3));
        let (y, face) = wall_face();
        let surface = unit_wall();
        let answer = geom_brep::curve_face::cross(&span, &surface, band());
        let read = face_crossings(
            (&y, Operand::B),
            face,
            &surface,
            &span,
            answer,
            &|place| place.stored(&span, &surface, band()),
            band(),
        );
        let Ok(FaceCrossings::Met { meetings, .. }) = read else {
            panic!("cosine {cos}: the dip is read");
        };
        let Some(FaceMeeting::Inside { p, placed, .. }) = meetings.first() else {
            panic!("cosine {cos}: a crossing inside the span");
        };
        assert!(
            matches!(placed, Placed::At(FaceContainment::In, _)) && (*p - a).norm() <= esc,
            "cosine {cos}: the first crossing is A, inside the face, {:e} m above the rim; \
             read at height {:e}, {:e} m from A",
            a.z,
            p.z,
            (*p - a).norm()
        );
    }
}

/// **A dip that the doubled points step over is read off by the way there
/// alone.** A unit circle stands ten and a half zero bands over the face
/// `y = 0` at its top and comes down through the face's trim edge. It is
/// past the escalation only over the middle fifth of the way between its
/// crossings, and the span's far end is set so that the points
/// `curve_face::Stored::part_about` asks from the first crossing stand at
/// 0.7 and 1.4 half chords, either side of that. So the part holds the
/// second crossing, the pass meets the trim edge there, and only
/// `curve_face::Stored::until` tells the first crossing from it. The first
/// is deep inside the face and reads `In`. With the points at the half
/// chord itself the part ends short of the edge, and the same body reads
/// `In` whatever `until` says.
///
/// Mutant: a meeting past the crossing's own stretch taken, red at 0.7.
#[test]
fn a_dip_the_doubled_points_step_over_is_told_by_the_way_there() {
    use geom_core::{Interval, Real};
    let h = 10.5 * band().zero();
    // The half chord, and half the angle the circle turns between its two
    // crossings, whose first stands at `π − half`.
    let c = (h * (2.0 - h)).sqrt();
    let half = c.asin();
    let sides = ((-1.0, c), (0.0, 1.0), (-1.0, 1.0));
    let y: Body<f64> = crate::test_support::brick(sides.0, sides.1, sides.2, tol());
    let boxed: Body<Interval> = crate::test_support::brick(sides.0, sides.1, sides.2, tol());
    let face = low_y_face(&y);
    fn circle<T: geom_core::Decide>(h: f64) -> Curve3<T> {
        Curve3::Circle(geom::Circle::new(
            geom::Frame::new(
                Point3::new(T::zero(), T::from_f64(h - 1.0), T::zero()),
                -Vec3::unit_z(),
                Vec3::new(T::zero(), -T::one(), T::zero()),
            ),
            geom_core::Size::fixture(T::one()),
        ))
    }
    for at in [1.0, 0.7] {
        let first = std::f64::consts::PI - half;
        let run = (first - 0.25, first + over_the_dip(half, at));
        let plain = first_side((&y, face), &circle::<f64>(h), run);
        let run = (Interval::from_f64(run.0), Interval::from_f64(run.1));
        let point = first_side((&boxed, face), &circle::<Interval>(h), run);
        assert_eq!(
            (plain.as_str(), point.as_str()),
            ("in", "in"),
            "a point asked at {at} of the half chord"
        );
    }
}

/// **Each crossing of a curve that passes the surface twice answers for
/// itself.** A chord crosses the unit wall at `y = ±sin a`, a millimetre
/// inside it between, and an upright edge of the trim stands beside each
/// crossing, or beside one alone. `over` is how far past its edge the chord
/// passes, in zero bands: within the zero the crossing is one meeting with
/// its own edge and stands there, and past the band it reads its own
/// point's side. The part read about a crossing ends short of the other's
/// edge. The reading ends at the first crossing the face holds, so the chord
/// is read both ways.
///
/// Mutant: the pass's meeting not taken, red.
#[test]
fn each_of_two_crossings_is_read_against_the_edge_beside_it() {
    let a = 0.05f64;
    let mut wrong = Vec::new();
    // By where the trim's lower edge stands, how the crossing beside it
    // reads: as `over` says at `−a`, and inside the face past it.
    for (lower, beside) in [(-a, true), (-0.3, false)] {
        for (over, side) in [(0.0, "OnEdge"), (0.5, "OnEdge"), (15.0, "In")] {
            let mut y = Body::new();
            let frame = CylFrame::canonical(1.0);
            let face = cyl_wall_sheet(&mut y, frame, (lower, a), (0.0, 1.0), tol());
            set_sheet_sense(&mut y, face, geom_brep::FaceSense::ALONG, tol());
            let surface = unit_wall();
            for (way, want) in [(1.0, if beside { side } else { "In" }), (-1.0, side)] {
                let carrier = Curve3::Line(geom::Line {
                    origin: Point3::new(a.cos() + over * band().zero(), 0.0, 0.5),
                    dir: geom::stated_direction(Vec3::unit_y() * way),
                });
                let span = Span::new(&carrier, (-0.2, 0.2));
                let read = face_crossings(
                    (&y, Operand::B),
                    face,
                    &surface,
                    &span,
                    geom_brep::curve_face::cross(&span, &surface, band()),
                    &|place| place.stored(&span, &surface, band()),
                    band(),
                );
                let got = match read {
                    Ok(FaceCrossings::Met { meetings, .. }) => match meetings.first() {
                        Some(FaceMeeting::Inside {
                            p,
                            placed: crate::boolean::reduce::Placed::At(at, _),
                            ..
                        }) => Some((p.y, format!("{at:?}"))),
                        _ => None,
                    },
                    _ => None,
                };
                // Passing `over` past the edge slides the crossing along
                // the chord by that over the sine it crosses at.
                let near = 1e-3 * a + over * band().zero() / a.sin();
                let good = got.as_ref().is_some_and(|(at, got)| {
                    (at + way * a.sin()).abs() < near && got.starts_with(want)
                });
                if !good {
                    wrong.push(format!(
                        "lower edge {lower}, {over} over, way {way}: want {want}, got {got:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **What stands in the band's gap at a curve's second crossing does not
/// refuse its first.** A unit circle rises through a brick's face, stands
/// 46 mm over it and comes down again `over` zero bands from the face's
/// upright edge. The first crossing is 0.6 m from that edge, inside the
/// face. The edge is as long as the circle is wide, so the window the pass
/// leaves it unread over holds the first crossing too, and only the part of
/// the circle about the crossing says that the edge is not its. At `f64`, at
/// a point `Interval`, and over a box of the circle's place, where nothing
/// may be left undecided either.
///
/// Mutant: the part about the crossing not asked, red (in band).
#[test]
fn an_edge_in_band_at_a_curves_second_crossing_does_not_refuse_its_first() {
    use geom_core::{Interval, Real};
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls face_crossings, which
    // carries the bound; reads no bracket of its own
    fn read<T>(over: f64, x: T) -> (String, usize)
    where
        T: geom_core::Certifies
            + geom_core::Bounds
            + geom_brep::curve_face::StoresCrossing
            + crate::props::AtRestPolicy,
    {
        let c = 0.3f64;
        let sides = ((-1.0, c + over * band().zero()), (0.0, 1.0), (-1.0, 1.0));
        let face = low_y_face(&crate::test_support::brick(
            sides.0,
            sides.1,
            sides.2,
            tol(),
        ));
        let y: Body<T> = crate::test_support::brick(sides.0, sides.1, sides.2, tol());
        let circle = Curve3::Circle(geom::Circle::new(
            geom::Frame::new(
                Point3::new(x, -T::from_f64((1.0 - c * c).sqrt()), T::zero()),
                -Vec3::unit_z(),
                Vec3::new(T::zero(), -T::one(), T::zero()),
            ),
            geom_core::Size::fixture(T::one()),
        ));
        let turn = std::f64::consts::PI;
        let run = (T::from_f64(turn - 0.6), T::from_f64(turn + 0.6));
        let surface = y.proven_face(face).expect_described().clone();
        let span = Span::new(&circle, run);
        let mut answer = geom_brep::curve_face::cross(&span, &surface, band()).expect("crosses");
        assert_eq!(answer.meetings.len(), 2, "two crossings");
        answer.meetings.truncate(1);
        let bracket = geom_core::k_stats::Bracket::open();
        let got = face_crossings(
            (&y, Operand::B),
            face,
            &surface,
            &span,
            Ok(answer),
            &|place| place.stored(&span, &surface, band()),
            band(),
        );
        (side_read(got, |_| ()), bracket.finish().escalations.len())
    }
    let within = Interval::from_bounds(-1e-10, 1e-10);
    let mut wrong = Vec::new();
    for over in [-15.0, -5.0, 5.0, 9.0, 15.0] {
        for (at, (side, undecided)) in [
            ("f64", read(over, 0.0)),
            ("a point", read(over, Interval::zero())),
            ("a box", read(over, within)),
        ] {
            if side != "in" || undecided != 0 {
                wrong.push(format!(
                    "{over} over at {at}: {side}, {undecided} undecided"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **Over a box whose members part on the way to a trim edge, the crossing
/// refuses, and its undecided reading stays on the record.** A unit circle
/// stands some zero bands over the face `y = 0` at its top and comes down
/// beside the face's edge; its first crossing is read. Over a box from 14 to
/// 16 the circle has left the face at every member before it comes back to
/// the edge, and the crossing reads `In`. Over one from 5 to 25 it has left
/// at some and is in the band's gap throughout at others, so no side holds
/// at every member. Choosing how much of the span to read is off the
/// record, so the reading that refuses has to be on it.
///
/// Mutant: an undecided stretch passed over, red at the wide box.
#[test]
fn a_box_whose_members_part_on_the_way_to_the_trim_refuses_on_the_record() {
    use geom_core::{Interval, Real};
    let zero = band().zero();
    let c = (2.0 * 15.0 * zero).sqrt();
    let sides = ((-1.0, c), (0.0, 1.0), (-1.0, 1.0));
    let face = low_y_face(&crate::test_support::brick(
        sides.0,
        sides.1,
        sides.2,
        tol(),
    ));
    let y: Body<Interval> = crate::test_support::brick(sides.0, sides.1, sides.2, tol());
    let turn = std::f64::consts::PI;
    let run = (
        Interval::from_f64(turn - 0.5),
        Interval::from_f64(turn + 0.5),
    );
    for (from, to, sided) in [(14.0, 16.0, true), (5.0, 25.0, false)] {
        let circle = Curve3::Circle(geom::Circle::new(
            geom::Frame::new(
                Point3::new(
                    Interval::zero(),
                    Interval::from_bounds(from * zero - 1.0, to * zero - 1.0),
                    Interval::zero(),
                ),
                -Vec3::unit_z(),
                Vec3::new(Interval::zero(), -Interval::one(), Interval::zero()),
            ),
            geom_core::Size::fixture(Interval::one()),
        ));
        let bracket = geom_core::k_stats::Bracket::open();
        let got = first_side((&y, face), &circle, run);
        let undecided = bracket.finish().escalations;
        assert_eq!(
            got == "in",
            sided,
            "a box from {from} to {to} zero bands reads {got}"
        );
        assert!(
            sided || !["edge", "vertex", "out"].contains(&got.as_str()),
            "a side that does not hold at every member: {got}"
        );
        assert_eq!(
            undecided.is_empty(),
            sided,
            "a refusal stands on the record, and an answer leaves none: {undecided:?}"
        );
    }
}

/// **A crossing that stands clear of the trim over a box leaves nothing
/// undecided.** A line crosses a brick's face at its middle, at a sine that
/// runs from 0.55 to 0.65 over the box, so at every member the crossing is
/// one point, a metre inside the trim. How far the line runs before it has
/// left the face differs between members and moves no side, so a leaf over
/// the box has nothing to refuse. Red where the reading searches for that
/// place on the record: some probe stands off the face at one member and
/// not at another.
#[test]
fn a_crossing_clear_of_the_trim_over_a_box_leaves_nothing_undecided() {
    use geom_core::{Interval, Real};
    let sides = ((-1.0, 1.0), (0.0, 1.0), (-1.0, 1.0));
    let face = low_y_face(&crate::test_support::brick(
        sides.0,
        sides.1,
        sides.2,
        tol(),
    ));
    let y: Body<Interval> = crate::test_support::brick(sides.0, sides.1, sides.2, tol());
    let about = |x: f64| match x {
        0.0 => Interval::zero(),
        x => Interval::from_bounds(x - 0.05, x + 0.05),
    };
    let carrier = Curve3::Line(geom::Line {
        origin: Point3::origin(),
        dir: geom::stated_direction(Vec3::new(0.8, 0.6, 0.0)).fixture_at(about),
    });
    let half = Interval::from_f64(0.5);
    let bracket = geom_core::k_stats::Bracket::open();
    let side = one_side((&y, face), &carrier, (-half, half), |_| ());
    let undecided = bracket.finish().escalations;
    assert_eq!(side, "in");
    assert!(
        undecided.is_empty(),
        "nothing is left undecided: {undecided:?}"
    );
}

/// How the one crossing of `carrier` over `run` reads against `face` of `y`,
/// and what `at` says of the point it is placed at.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls face_crossings, which
// carries the bound; reads no bracket of its own
fn one_side<T>(
    (y, face): (&Body<T>, FaceKey),
    carrier: &Curve3<T>,
    run: (T, T),
    at: impl Fn(Point3<T>),
) -> String
where
    T: geom_core::Certifies
        + geom_core::Bounds
        + geom_brep::curve_face::StoresCrossing
        + crate::props::AtRestPolicy,
{
    let surface = y.proven_face(face).expect_described().clone();
    let span = Span::new(carrier, run);
    let answer = geom_brep::curve_face::cross(&span, &surface, band());
    let got = face_crossings(
        (y, Operand::B),
        face,
        &surface,
        &span,
        answer,
        &|place| place.stored(&span, &surface, band()),
        band(),
    );
    side_read(got, at)
}

/// A cone cap, the point `over` zero bands over its rim (radius 1, height 1)
/// away from the rim's vertex, and a line's direction that crosses the cone
/// at a sine of `10⁻²` there: along the generator and in. (At `10⁻³` the
/// cone's root is no longer known to the band at ε 1e-12, and refuses.)
fn past_the_cone_cap(over: f64) -> (Body<f64>, FaceKey, Point3<f64>, Vec3<f64>) {
    let (y, face) = cone_cap(core::f64::consts::FRAC_PI_4, 1.0, tol());
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let round = Vec3::new(0.7f64.cos(), 0.7f64.sin(), 0.0);
    let up = (round + Vec3::unit_z()) * h;
    let out = (round - Vec3::unit_z()) * h;
    let rim = Point3::origin() + round + Vec3::unit_z() + out * (over * band().zero());
    (y, face, rim, (up + out * 1e-2).normalize())
}

/// **On a cone too**: a line leaving a cone cap across its rim at a sine of
/// `10⁻²` reads as the table above says. A cone's distance is its elevation.
///
/// Mutant: the cone read with no distance, red inside the zero band.
#[test]
fn a_crossing_of_a_cone_is_read_against_its_rim_by_how_near_its_curve_passes() {
    let mut wrong = Vec::new();
    for (over, want) in BESIDE_THE_TRIM {
        let (y, face, rim, d) = past_the_cone_cap(over);
        let line = Curve3::line(rim, geom::stated_direction(d));
        let got = one_side((&y, face), &line, (-0.1, 0.1), |p| {
            assert!((p.z - 1.0).abs() <= band().zero(), "{p:?}");
        });
        if got != want {
            wrong.push(format!("{over} over: {want}, got {got}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// How the crossing of a line reads that ends half a zero band off the face's
/// carrier after crossing it at a sine of `10⁻²`, some fifty zero bands before: the
/// line heads along `up`, past the face's boundary at `rim`, whose normal is
/// `out`, and ends `beyond` zero bands past it.
fn ending_past_the_rim(
    (y, face): (&Body<f64>, FaceKey),
    (rim, up, out): (Point3<f64>, Vec3<f64>, Vec3<f64>),
    beyond: f64,
) -> String {
    let end = rim + up * (beyond * band().zero()) + out * (0.5 * band().zero());
    let line = Curve3::line(end, geom::stated_direction((up + out * 1e-2).normalize()));
    one_side((y, face), &line, (-0.1, 0.0), |_| ())
}

/// **A crossing whose run joins it to the span's end is that end's meeting,
/// on a plane, a cylinder and a cone alike** (C5's end rule), and is read
/// through the trim along its run:
///
/// - the end 150 zero bands short of the boundary, on it, or 1,200 past it,
///   where the line stood ten zero bands within the carrier: the end
///   vertex's;
/// - the end 25 zero bands past it, so that the boundary lies between the end
///   and a root on the face: the edge;
/// - the end 120 past it, so that the boundary lies past the root, the line
///   still on the carrier there: the end vertex's.
///
/// On the cone, the same line over the mirror nappe, which the face does not
/// hold, is the end vertex's at every place.
///
/// Mutant: a cone given no reach over the run, red at every place.
#[test]
fn a_crossing_joined_to_the_spans_end_reads_alike_on_every_carrier() {
    let brick = crate::test_support::brick((-1.0, 0.0), (0.0, 1.0), (-1.0, 1.0), tol());
    let low = low_y_face(&brick);
    let mut wall = Body::new();
    let sheet = cyl_wall_sheet(
        &mut wall,
        CylFrame::canonical(1.0),
        (0.1, 1.3),
        (0.0, 1.0),
        tol(),
    );
    set_sheet_sense(&mut wall, sheet, geom_brep::FaceSense::ALONG, tol());
    let (cap, cone) = cone_cap(core::f64::consts::FRAC_PI_4, 1.0, tol());
    let round = Vec3::new(0.7f64.cos(), 0.7f64.sin(), 0.0);
    let (rim, z) = (Point3::origin() + round + Vec3::unit_z(), Vec3::unit_z());
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let (up, out) = ((round + z) * h, (round - z) * h);
    let level = (Point3::origin(), Vec3::unit_x(), -Vec3::unit_y());
    let mut wrong = Vec::new();
    for (beyond, want) in [
        (-150.0, "end"),
        (0.0, "end"),
        (25.0, "edge"),
        (120.0, "end"),
        (1200.0, "end"),
    ] {
        for (name, face, at, want) in [
            ("the plane", (&brick, low), level, want),
            ("the cylinder", (&wall, sheet), (rim, z, round), want),
            ("the cone", (&cap, cone), (rim, up, out), want),
            (
                "the mirror nappe",
                (&cap, cone),
                (Point3::origin() - (rim - Point3::origin()), -up, -out),
                "end",
            ),
        ] {
            let got = ending_past_the_rim(face, at, beyond);
            if got != want {
                wrong.push(format!("{name}, {beyond}: {got}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **Nor is an end the search beside an unread edge comes to**: a line
/// ending on a plane face's trim edge, half a zero band over it, its
/// crossing some five hundred zero bands before, with the face's opposite
/// edge in the band's gap. The pass does not read the opposite edge, so
/// each edge is searched beside; the search stops at the span's end, which
/// reads on the first edge and splits nothing.
///
/// The end rule gives this crossing to the end on a plane. The row hands the
/// reading the crossing as strictly inside the span, as a carrier whose run
/// is not read does (a spline).
///
/// Mutant: a point the search finds at an end taken, red (`edge`).
#[test]
fn an_end_the_search_stops_at_is_not_the_crossings() {
    let edge = |over: f64| over * band().zero() / 1e-3;
    let y: Body<f64> =
        crate::test_support::brick((edge(-5.0), edge(0.5)), (0.0, 1.0), (-1.0, 1.0), tol());
    let face = low_y_face(&y);
    let surface = y.proven_face(face).expect_described().clone();
    let d = Vec3::new(1.0, 1e-3, 0.0).normalize();
    let line = Curve3::line(
        Point3::new(edge(0.5), 1e-3 * edge(0.5), 0.0),
        geom::stated_direction(d),
    );
    let span = Span::new(&line, (-0.1, 0.0));
    let mut answer =
        geom_brep::curve_face::cross(&span, &surface, band()).expect("the line crosses the plane");
    let [m] = &mut answer.meetings[..] else {
        panic!("one crossing: {:?}", answer.meetings);
    };
    assert!(
        matches!(m.on_span, OnSpan::Joined { .. }),
        "the end rule gives it to the end: {m:?}"
    );
    m.on_span = OnSpan::Inside;
    let got = face_crossings(
        (&y, Operand::B),
        face,
        &surface,
        &span,
        Ok(answer),
        &|place| place.stored(&span, &surface, band()),
        band(),
    );
    assert_eq!(side_read(got, |_| ()), "in band");
}

/// **A lone vertex of the face is a member of its boundary**: a line
/// crossing the face at a sine of `10⁻³` passes half a zero band over the
/// vertex, some five hundred from its root, and the crossing reads the
/// vertex. The span's ends stand `5·10⁻⁵` off the face, decided off at
/// every `ε` the rows run at, so neither is owed a meeting.
///
/// Mutant: the prune dropping every lone vertex, red.
#[test]
fn a_crossing_over_a_lone_vertex_reads_the_vertex() {
    let (y, face, vertex) = crate::test_support_fixtures::box_with_a_lone_ring(tol());
    let at = y
        .vertex_points()
        .find_map(|(v, p)| (v == vertex).then_some(p))
        .expect("the vertex has a point");
    let normal = crate::face_normal::face_plane(&y, face)
        .expect("a plane face")
        .normal;
    let along = normal.cross(Vec3::new(0.3, 0.5, 0.7)).normalize();
    let d = (along + normal * 1e-3).normalize();
    let line = Curve3::line(
        at + normal * (0.5 * band().zero()),
        geom::stated_direction(d),
    );
    let got = one_side((&y, face), &line, (-0.05, 0.05), |_| ());
    assert_eq!(got, "vertex");
}

/// **A crossing read at the trim's edge is split at a parameter that
/// carries the model's tangent**, at a dual over either base. The curve of
/// [`beside_the_trim`] slides along `x` past the edge `x = x₁`, half a zero
/// band over it, with the face's opposite edge out of reach or in the band's
/// gap, so the parameter is the pass's or the search's. The nearest point to
/// the edge is at `x₁` within the band, so the parameter falls by the slide
/// over the curve's speed: `1/√(1 + s²)` on the line, `1/(0.3·(1 + s²))` on
/// the spline.
///
/// Mutant: the parameter handed on as the pass or the search left it, red
/// on the spline at `Dual<Interval>`, whose search is `f64` structure: a zero
/// tangent.
#[test]
fn a_crossing_at_the_trims_edge_is_split_with_the_models_tangent() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Bounds, Dual, Interval, Real, TangentSlot};
    const SINE: f64 = 1e-3;
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls face_crossings, which
    // carries the bound; reads no bracket of its own
    fn slid<B>(slide: Dual<B>, spline: bool, behind: f64) -> Dual<B>
    where
        B: Real,
        Dual<B>: Bounds
            + geom_brep::ScalarLanes
            + geom_brep::curve_face::StoresCrossing
            + crate::props::AtRestPolicy,
    {
        let c = <Dual<B> as Real>::from_f64;
        let at = |x: f64| Point3::new(c(x) + slide, c(SINE * x), c(0.0));
        let carrier = if spline {
            let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
            let knots = geom_core::spline::Knots::from(
                geom_core::spline::KnotVector::clamped(knots, 3).unwrap(),
            );
            let control = [-0.12, -0.02, 0.08, 0.18].map(at).to_vec();
            let net = geom::NurbsCurve3::new(knots.fixture_at(c), control, vec![c(1.0); 4]);
            Curve3::Nurbs(std::sync::Arc::new(net.unwrap()))
        } else {
            let d = Vec3::new(c(1.0), c(SINE), c(0.0)).normalize();
            Curve3::Line(geom::Line {
                origin: at(-0.12),
                dir: geom_core::UnitVec3::new(d, geom_core::test_support::StandIn::Reading, band())
                    .unwrap(),
            })
        };
        let edge = |over: f64| over * band().zero() / SINE;
        let brick = ((edge(-behind), edge(0.5)), (0.0, 1.0), (-1.0, 1.0));
        let y: Body<Dual<B>> = crate::test_support::brick(brick.0, brick.1, brick.2, tol());
        let witness: Body<f64> = crate::test_support::brick(brick.0, brick.1, brick.2, tol());
        let low = low_y_face(&witness);
        let nth = witness.faces().position(|(k, _)| k == low).unwrap();
        let (face, _) = y.faces().nth(nth).expect("the bricks' faces agree");
        let surface = y.proven_face(face).expect_described().clone();
        let span = Span::new(&carrier, (c(0.0), c(if spline { 1.0 } else { 0.3 })));
        let answer = geom_brep::curve_face::cross(&span, &surface, band());
        let got = face_crossings(
            (&y, Operand::B),
            face,
            &surface,
            &span,
            answer,
            &|place| place.stored(&span, &surface, band()),
            band(),
        );
        let Ok(FaceCrossings::Met { meetings, .. }) = got else {
            panic!("spline {spline}, behind {behind}: the crossing is read");
        };
        let [
            FaceMeeting::Inside {
                t,
                placed: crate::boolean::reduce::Placed::At(FaceContainment::OnEdge(_), _),
                ..
            },
        ] = meetings[..]
        else {
            panic!("spline {spline}, behind {behind}: one crossing, on the edge");
        };
        t
    }
    for spline in [false, true] {
        let want = if spline {
            -1.0 / (0.3 * (1.0 + SINE * SINE))
        } else {
            -1.0 / (1.0 + SINE * SINE).sqrt()
        };
        for behind in [500.0, 5.0] {
            let slot = TangentSlot(0);
            let at_f64 = slid::<f64>(Dual::variable(0.0), spline, behind);
            let at_f64 = at_f64.slot(slot).expect("one slot");
            assert!(
                (at_f64 - want).abs() < 1e-9,
                "spline {spline}, behind {behind}, over f64: {at_f64} for {want}"
            );
            let zero = Dual::variable(Interval::from_f64(0.0));
            let family = slid::<Interval>(zero, spline, behind);
            let family = family.slot(slot).expect("one slot");
            assert!(
                (family.lo() - want).abs() < 1e-9 && (family.hi() - want).abs() < 1e-9,
                "spline {spline}, behind {behind}, over Interval: {family:?} for {want}"
            );
        }
    }
}

// ===== Review probes for PR 12113 (probe branch only, never merged) =====

fn r_run_rows(filters: &[&str], kmask: u8, limit_s: u64) -> String {
    let exe = std::env::current_exe().unwrap();
    let path = std::env::temp_dir().join(format!("r12113_rows_{}_{kmask}.txt", std::process::id()));
    let file = std::fs::File::create(&path).unwrap();
    let mut c = std::process::Command::new(exe);
    c.args(filters)
        .args(["--skip", "r12113_", "--test-threads", "3"])
        .env("R12113_KMASK", kmask.to_string())
        .stdout(std::process::Stdio::from(file))
        .stderr(std::process::Stdio::null());
    let mut child = c.spawn().unwrap();
    let start = std::time::Instant::now();
    let finished = loop {
        if child.try_wait().unwrap().is_some() {
            break true;
        }
        if start.elapsed().as_secs() > limit_s {
            let _ = child.kill();
            let _ = child.wait();
            break false;
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    };
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let mut ok = 0;
    let mut failed = Vec::new();
    for l in text.lines() {
        if let Some(rest) = l.strip_prefix("test ") {
            if rest.ends_with("... ok") {
                ok += 1;
            } else if rest.ends_with("... FAILED") {
                failed.push(rest.trim_end_matches(" ... FAILED").to_string());
            }
        }
    }
    format!(
        "kmask {kmask}: finished {finished} in {} s, ok {ok}, failed {}: {failed:?}",
        start.elapsed().as_secs(),
        failed.len()
    )
}

fn r_drive_existing(filters: &[&str]) {
    let out: Vec<String> = std::thread::scope(|s| {
        let handles: Vec<_> = [0_u8, 8, 1, 2, 4]
            .into_iter()
            .map(|m| s.spawn(move || r_run_rows(filters, m, 1500)))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    panic!("R12113 existing rows\n{}", out.join("\n"));
}

#[test]
fn r12113_drive_existing() {
    r_drive_existing(&[
        "region_rows",
        "stretch_reading",
        "face_reading",
        "carrier_touch",
        "section_table",
    ]);
}

/// A circle of radius 3 in the plane `z = ½`, dipping half the band's zero
/// into the unit wall at azimuth `±(½ + k·√escalate)`, just past an edge of
/// the wall face, read as a whole turn whose seam is the touch.
#[test]
fn r12113_a_whole_turns_seam_touch_against_the_face() {
    let (y, face) = wall_face();
    let tau = core::f64::consts::TAU;
    let mut lines = Vec::new();
    for mask in [0_u8, 4] {
        geom_brep::REVIEW_12113_MUTANT.store(mask, core::sync::atomic::Ordering::Relaxed);
        for sign in [1.0, -1.0] {
            for k in [0.1, 0.5, 3.0] {
                let u = sign * (0.5 + k * band().escalate().sqrt());
                let normal = Vec3::new(u.cos(), u.sin(), 0.0);
                let off = -band().zero() / 2.0;
                let circle = Curve3::circle(
                    Point3::origin() + normal * (4.0 + off) + Vec3::new(0.0, 0.0, 0.5),
                    Vec3::unit_z(),
                    geom_core::Size::fixture(3.0),
                    Vec3::new(-u.cos(), -u.sin(), 0.0),
                );
                // The touch strictly inside the span, half the edge's distance
                // from the seam: `eta` as a parameter of the radius-3 circle.
                let eta = 0.5 * k * band().escalate().sqrt() / 3.0;
                for params in [
                    (0.0, tau),
                    (-tau, 0.0),
                    (-3.0, tau - 3.0),
                    (-0.5, 0.5),
                    (-eta, tau - eta),
                    (eta - tau, eta),
                ] {
                    let span = Span::new(&circle, params);
                    let answer = geom_brep::curve_face::cross(&span, &unit_wall(), band());
                    let asked = match &answer {
                        Ok(c) => c
                            .meetings
                            .iter()
                            .map(|m| format!("{:?} {:?}", m.on_span, m.kind))
                            .collect::<Vec<_>>()
                            .join("; "),
                        Err(_) => "cross refused".to_string(),
                    };
                    let got = face_crossings(
                        (&y, Operand::B),
                        face,
                        &unit_wall(),
                        &span,
                        answer,
                        &solved,
                        band(),
                    );
                    let read = match got {
                        Ok(FaceCrossings::Met { meetings, .. }) => format!(
                            "Met {:?}",
                            meetings
                                .iter()
                                .map(|m| match m {
                                    FaceMeeting::End => "End",
                                    FaceMeeting::Inside { .. } => "Inside",
                                    FaceMeeting::TouchOnFace(_) => "TouchOnFace",
                                })
                                .collect::<Vec<_>>()
                        ),
                        Ok(FaceCrossings::Refused(_)) => "Refused".to_string(),
                        Ok(FaceCrossings::BesideTrim(_)) => "BesideTrim".to_string(),
                        Ok(FaceCrossings::Lies) => "Lies".to_string(),
                        Ok(FaceCrossings::Apart) => "Apart".to_string(),
                        Ok(FaceCrossings::Unstored(_)) => "Unstored".to_string(),
                        Err(e) => format!("Err {e:?}"),
                    };
                    lines.push(format!(
                        "mask {mask} side {sign} k {k} span {params:?}: {read}   [pose: {asked}]"
                    ));
                }
            }
        }
    }
    geom_brep::REVIEW_12113_MUTANT.store(0, core::sync::atomic::Ordering::Relaxed);
    panic!("R12113 seam touch\n{}", lines.join("\n"));
}
