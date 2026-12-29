//! **A body read back from STEP shells where its inset slides a seam**: the
//! file states each face's surface and each edge's curve on its own, and
//! the import makes records of its own from them, so the cuts that the
//! offset takes off and lays again are not the ones a boolean left.
//!
//! The wall is held to the drawing: the body less the same body drawn with
//! every radius and free end inset, neither of which an offset makes.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Affine3, Point2, Point3, Tol, Vec3, WorkAllowance};
use step_import::{StepImport, import_step};
use sweep::test_support::crossed_run::{Cross, Run, crossing};
use sweep::test_support::keyed_shaft::{OUT, Shaft, Slot, keyway};
use sweep::test_support::{finished, prism_at};
use topo::{AtRestBody, Body, BooleanResult};

use crate::common;

/// The thick rod's radius, and half its length.
const BIG: f64 = 0.010;
const HALF: f64 = 0.030;

/// Two rods that cross: how the thick one is turned about itself, the thin
/// one's turn and tilt, its radius, how far off its axis stands, and
/// whether it is a hole or a branch.
struct Pair {
    label: &'static str,
    turn: f64,
    spin: f64,
    tilt: f64,
    thin: f64,
    off: f64,
    hole: bool,
    half: f64,
    wall: f64,
}

/// A rod of radius `r` about `z` over `span`, turned `spin` about itself,
/// tilted `tilt` about `y`, moved `off` along `y`.
fn rod(r: f64, span: (f64, f64), spin: f64, tilt: f64, off: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let round = vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)];
    let turned = |axis, by| Affine3::rotation_about_axis(Point3::origin(), axis, by);
    let m = Affine3::translation(Vec3::new(0.0, off, 0.0))
        * turned(Vec3::unit_y(), tilt)
        * turned(Vec3::unit_z(), spin);
    let body = prism_at(round, span.0, span.1 - span.0, tol);
    let m = geom_core::test_support::rigid(&m, tol);
    finished("a rod", topo::transform_rigid(&body, &m).unwrap(), tol)
}

/// `pair` with every radius and free end inset by `inset`.
fn drawn(pair: &Pair, inset: f64) -> AtRestBody<f64> {
    let half = pair.half - inset;
    let big = rod(BIG - inset, (-half, half), pair.turn, 0.0, 0.0);
    let (thin, span) = if pair.hole {
        (pair.thin + inset, (-pair.half, pair.half))
    } else {
        (pair.thin - inset, (0.0, half))
    };
    let thin = rod(thin, span, pair.spin, pair.tilt, pair.off);
    let tol = Tol::witness();
    let made = if pair.hole {
        topo::subtract(&big, &thin, tol)
    } else {
        topo::union(&big, &thin, tol)
    };
    match made {
        Ok(BooleanResult::Body(made)) => made.body,
        other => panic!("{}: it builds, got {other:?}", pair.label),
    }
}

/// `body`'s volume and area.
fn measured(body: &AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let e = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure;
    (e.volume, e.surface_area)
}

/// `body` written to STEP and read back. `None` at a coarse ε where the
/// import cannot tell an edge's end from a step of its section's march, or
/// how a short edge's section runs beside its end
/// (`work/importgate/an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-some-bands.md`).
fn read_back(label: &str, body: &AtRestBody<f64>) -> Option<AtRestBody<f64>> {
    let tol = Tol::witness();
    let text = step_export::step_string(body, &step_export::StepOptions::default(), tol)
        .unwrap_or_else(|e| panic!("{label}: it exports, got {e:?}"));
    match import_step(&text, &common::own_import_options(), tol) {
        Ok(StepImport::Solid { body, .. }) => Some(body),
        Ok(other) => panic!("{label}: no solid, {other:?}"),
        Err(e) => {
            let said = e.render();
            let undecided = [
                "has gone past the edge's own end is undecided",
                "how the edge's two surfaces meet is undecided",
            ];
            let undecided = undecided.iter().any(|words| said.contains(words));
            assert!(
                undecided && tol.eps() > 1e-7,
                "{label}: it reads back, got {said}"
            );
            test_utils::vacuity::stood_down(label, "its import at a coarse ε");
            None
        }
    }
}

fn a_read_back_body_shells(pair: &Pair) -> Option<Body<f64>> {
    let made = drawn(pair, 0.0);
    let want = measured(&made).0 - measured(&drawn(pair, pair.wall)).0;
    shells_read_back(pair.label, &made, (pair.wall, want))
}

/// The cavity of `pair`, a hole through, in the shell `body`: each of the two
/// loops where its walls meet runs once about the hole's axis and never turns
/// back. So neither loop crosses itself, nor does either wall between them.
fn loops_wind_once(pair: &Pair, body: &Body<f64>) {
    let label = pair.label;
    let axis = Vec3::new(pair.tilt.sin(), 0.0, pair.tilt.cos());
    let side = Vec3::unit_y();
    let up = axis.cross(side);
    let foot = Point3::new(0.0, pair.off, 0.0);
    // A loop's edges are fits, within ε of both walls.
    let on = |got: f64, want: f64| (got - want).abs() <= 1e-9 + 10.0 * Tol::witness().eps();
    let mut turned = [0.0_f64; 2];
    for (key, _) in body.edges() {
        let curve = body.edge(key).unwrap().certified().unwrap();
        let (t0, t1) = curve.params();
        let points: Vec<Vec3<f64>> = (0..=256)
            .map(|i| curve.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 256.0) - foot)
            .collect();
        let of_both = points.iter().all(|&p| {
            let run = p + (foot - Point3::origin());
            on(p.reject_from(axis).norm(), pair.thin + pair.wall)
                && on(run.reject_from(Vec3::unit_z()).norm(), BIG - pair.wall)
        });
        if !of_both {
            continue;
        }
        let about = |p: Vec3<f64>| (p.dot(side), p.dot(up));
        let steps: Vec<f64> = points
            .windows(2)
            .map(|w| {
                let ((a, b), (c, d)) = (about(w[0]), about(w[1]));
                (a * d - b * c).atan2(a * c + b * d)
            })
            .collect();
        assert!(
            steps.iter().all(|s| *s > 0.0) || steps.iter().all(|s| *s < 0.0),
            "{label}: {key:?} turns back"
        );
        let end = usize::from(points[128].dot(axis) > 0.0);
        turned[end] += steps.iter().sum::<f64>().abs();
    }
    for turn in turned {
        assert!((turn - 2.0 * PI).abs() < 1e-6, "{label}: {turned:?}");
    }
}

/// `run`, read back, shells by `t` to the drawing's own volume.
fn a_read_back_run_shells(label: &str, run: &Run, t: f64) {
    let made = run
        .inset(0.0, Tol::witness())
        .unwrap_or_else(|e| panic!("{label}: it builds, got {e:?}"));
    shells_read_back(label, &made, (t, run.volume(0.0) - run.volume(t)));
}

/// `made`, read back, shells by `t` to a wall of volume `want`, each cell of
/// its cavity what it is said to be and as many as `made`'s own cavity has.
fn shells_read_back(
    label: &str,
    made: &AtRestBody<f64>,
    (t, want): (f64, f64),
) -> Option<Body<f64>> {
    let tol = Tol::witness();
    let back = read_back(label, made)?;
    let shell = |body| {
        topo::shell(body, t, tol, WorkAllowance::ONE)
            .unwrap_or_else(|e| panic!("{label}: it shells, got {e:?}"))
    };
    let shelled = shell(&back);
    let got = shelled.body;
    let said = topo::test_support::SaidOrigins::of_shell(&shelled.naming);
    // The farthest that a corner here moves is 5.27 walls, on the hole at 25°.
    let stand = topo::test_support::origins_stand(&back, &got, &said, 6.0 * t, tol);
    assert_eq!(stand, Ok(()), "{label}");
    assert_eq!(topo::validate_geometric(&got, tol), Ok(()), "{label}");
    let (volume, area) = measured(&got);
    let rel = 1e-9 + 6e-3 * tol.eps() / want;
    assert!(
        (volume - want).abs() <= rel * want,
        "{label}: volume {volume}, want {want}"
    );
    let delta = 1e-4;
    let mesh = mesh::tessellate(&got, delta, tol)
        .unwrap_or_else(|e| panic!("{label}: it meshes, got {e:?}"));
    assert_eq!(mesh::validate::check_mesh(&mesh), Ok(()), "{label}");
    mesh::validate::check_volume(&mesh, want, area, delta)
        .unwrap_or_else(|e| panic!("{label}: the mesh's volume, {e:?}"));
    let cells = |body: &AtRestBody<f64>| (body.faces().count(), body.edges().count());
    assert_eq!(cells(&got), cells(&shell(made).body), "{label}");
    Some(got.into_body())
}

/// **Two branches on a run of three arcs, read back.** The surface of each
/// branch's wall comes off the line of a ruling on the run's far side, where
/// neither branch is.
#[test]
fn a_read_back_run_of_three_arcs_with_two_branches_shells() {
    let branches = [
        crossing(false, -0.017, 144.8),
        crossing(false, 0.017, 335.2),
    ];
    let run = Run {
        half: 0.035,
        arcs: 3,
        seam: 0.0,
        crosses: &branches,
    };
    a_read_back_run_shells("two branches on three arcs", &run, 0.001);
}

/// **A hole that takes two cuts off a run of three arcs, read back.**
#[test]
fn a_read_back_run_of_three_arcs_with_a_hole_shells() {
    let hole = Cross {
        r: 0.0045,
        through: true,
        ..crossing(true, 0.0, 0.0)
    };
    let run = Run {
        half: HALF,
        arcs: 3,
        seam: -30.0,
        crosses: &[hole],
    };
    a_read_back_run_shells("a hole in three arcs", &run, 0.001);
}

/// **A read-back seam that a far wall's surface leaves stays on.** The seam
/// runs through one branch; the surface of the other, which leaves on the
/// run's other side, comes off the seam's line where that branch is not. The
/// file's arcs would not join again were the seam taken off.
#[test]
fn a_read_back_seam_that_a_far_wall_leaves_stays() {
    let far = 180.0 + 0.5 * ((5.0_f64 / 9.0).asin() + 0.6_f64.asin()).to_degrees();
    let run = Run {
        half: HALF,
        arcs: 2,
        seam: 0.0,
        crosses: &[crossing(false, -0.013, 0.0), crossing(false, 0.013, far)],
    };
    a_read_back_run_shells("a far wall", &run, 0.001);
}

/// **A cross whose seams pass on one side alone, read back.**
#[test]
fn a_read_back_cross_keeps_its_corners_on_their_sides() {
    let branch = Cross {
        r: 0.005978,
        off: -0.0007746,
        spin: 167.078,
        through: true,
        ..crossing(false, 0.0, 0.0)
    };
    let run = Run {
        half: HALF,
        arcs: 2,
        seam: 2.347,
        crosses: &[branch],
    };
    a_read_back_run_shells("a cross", &run, 0.0009746);
}

/// **A seam runs into the hole on the inset wall**, which it stood clear
/// of: at 40.1° it is 6.44 mm off the axis of a hole of 6 mm, and on the
/// inset wall 5.80 mm off one of 7 mm.
#[test]
fn a_read_back_seam_that_slides_into_a_hole_is_cut_by_it() {
    a_read_back_body_shells(&Pair {
        label: "a drilled rod",
        turn: 40.1_f64.to_radians(),
        spin: 0.0,
        tilt: FRAC_PI_2,
        thin: 0.006,
        off: 0.0,
        hole: true,
        half: HALF,
        wall: 0.001,
    });
}

/// **A branch's seam slides past the run's along their loop.** The
/// branch's axis is 2 mm off the run's and its seam turned 0.37, so the
/// seam meets the loop at `y = 2 − 6·sin 0.37 = −0.17` mm, and on the inset
/// branch at `+0.19` mm; the run's stays at 0.
#[test]
fn a_read_back_seam_that_slides_past_another_shells() {
    a_read_back_body_shells(&Pair {
        label: "a tee",
        turn: 0.0,
        spin: 0.37,
        tilt: FRAC_PI_2,
        thin: 0.006,
        off: 0.002,
        hole: false,
        half: HALF,
        wall: 0.001,
    });
}

/// **The same body with the branch's outline drawn from its other side
/// shells.** The first cut that comes off leaves a corner between two arcs
/// that do not join, and the other cut comes off in its place.
#[test]
fn a_read_back_seam_that_slides_past_another_shells_by_either_cut() {
    for (turn, spin) in [(0.0, 0.37 + PI), (PI, 0.37)] {
        a_read_back_body_shells(&Pair {
            label: "a tee drawn from its other side",
            turn,
            spin,
            tilt: FRAC_PI_2,
            thin: 0.006,
            off: 0.002,
            hole: false,
            half: HALF,
            wall: 0.001,
        });
    }
}

/// **A seam that leaves the loop runs whole**: the run's, 5.95 mm off the
/// axis of a branch of 6 mm, and on the inset walls 5.65 mm off one of 5.5.
#[test]
fn a_read_back_seam_that_leaves_the_loop_runs_whole() {
    a_read_back_body_shells(&Pair {
        label: "a tee off its loop",
        turn: 0.595_f64.asin(),
        spin: 0.3,
        tilt: FRAC_PI_2,
        thin: 0.006,
        off: 0.0,
        hole: false,
        half: HALF,
        wall: 0.0005,
    });
}

/// **Two seams that pass each other on a slanted loop shell**, and the cavity's
/// loops are whole: the corner that the hole's seam left slides past the run's.
#[test]
fn read_back_seams_that_pass_on_a_slanted_loop_shell() {
    for (label, tilt, wall) in [("at 25°", 25.0_f64, 0.0005), ("at 60°", 60.0, 0.0025)] {
        let pair = Pair {
            label,
            turn: 0.1,
            spin: 0.6,
            tilt: tilt.to_radians(),
            thin: 0.0015,
            off: 0.0,
            hole: true,
            half: 0.080,
            wall,
        };
        if let Some(shelled) = a_read_back_body_shells(&pair) {
            loops_wind_once(&pair, &shelled);
        }
    }
}

/// **Two arcs that no cut leaves joined refuse by the cut**, once the body is
/// read back, where the body as it was made shells. A rod of five arcs with a
/// hole of four: a cut comes off, and the two arcs that it parted are splines
/// of their own in the file, which do not join. *Not yet*
/// (`work/honejoin/two-arcs-that-a-file-states-on-splines-of-their-own-do-not-join.md`).
#[test]
fn a_read_back_rod_whose_arcs_do_not_join_refuses_by_the_cut() {
    let (label, tol, t) = ("five arcs and four", Tol::witness(), 0.000_389_9);
    let hole = Cross {
        r: 0.005_830_2,
        through: true,
        off: -0.001_306_5,
        spin: 47.7959,
        arcs: 4,
        ..crossing(true, 0.0, 246.8163)
    };
    let run = Run {
        half: 0.030,
        arcs: 5,
        seam: 30.0249,
        crosses: &[hole],
    };
    let made = run.inset(0.0, tol).expect("it builds");
    let shell = |body: &AtRestBody<f64>| topo::shell(body, t, tol, WorkAllowance::ONE);
    let of_made = shell(&made).unwrap_or_else(|e| panic!("{label}: as made it shells, got {e:?}"));
    let (got, want) = (measured(&of_made.body).0, run.volume(0.0) - run.volume(t));
    let rel = 1e-9 + 6e-3 * tol.eps() / want;
    assert!(
        (got - want).abs() <= rel * want,
        "{label}: {got}, want {want}"
    );
    let Some(back) = read_back(label, &made) else {
        return;
    };
    let got = shell(&back).map(|_| ());
    let Err(topo::ShellError::Face { error, .. }) = got else {
        panic!("{label}: a face of it refuses, got {got:?}")
    };
    assert!(
        matches!(
            *error,
            topo::ReplaceFaceError::CutNotLaid {
                why: topo::CutTrouble::ArcsUnjoined,
                ..
            }
        ),
        "{label}: {error:?}"
    );
}

/// `shaft`, read back, shells by 1 mm to the drawing's own volume.
fn a_read_back_shaft_shells(shaft: &Shaft) {
    let (label, t) = (format!("{shaft:?}"), 0.001);
    let made = shaft
        .inset(0.0, Tol::witness())
        .unwrap_or_else(|e| panic!("{label}: it builds, got {e:?}"));
    shells_read_back(&label, &made, (t, shaft.volume(0.0) - shaft.volume(t)));
}

/// **A keyed shaft, read back**: a keyway between two ends and one out of an
/// end, each with a seam that the inset slides into it, and one that it
/// leaves clear.
#[test]
fn a_read_back_keyed_shaft_shells() {
    let out = Slot {
        span: (0.0, OUT),
        ..keyway(0.0)
    };
    for (slot, seam) in [(keyway(0.0), 20.0), (keyway(0.0), 90.0), (out, 25.0)] {
        a_read_back_shaft_shells(&Shaft {
            arcs: 2,
            seam,
            slots: &[slot],
        });
    }
}

/// **A flat and six splines, read back**: shafts whose wall has no seam.
#[test]
fn a_read_back_shaft_with_a_flat_or_splines_shells() {
    let along = (-OUT, OUT);
    let flat = Slot {
        half: None,
        floor: 0.007,
        turn: 0.0,
        span: along,
    };
    let splines: Vec<Slot> = (0..6)
        .map(|k| Slot {
            half: Some(0.0012),
            floor: 0.008,
            turn: 60.0 * f64::from(k),
            span: along,
        })
        .collect();
    for (slots, seam) in [(&[flat][..], 47.0), (&splines, 9.0)] {
        a_read_back_shaft_shells(&Shaft {
            arcs: 2,
            seam,
            slots,
        });
    }
}
