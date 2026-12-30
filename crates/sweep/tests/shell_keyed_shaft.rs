//! **A keyed shaft shells with its seam in the keyway's way.** The inset wall
//! is smaller and the keyway in it wider, so its side stands at a greater angle there: a
//! seam between the two angles is clear of the keyway on the shaft and in the
//! way of it on the inset wall.
//!
//! Each shell is held to the drawing's volume, in which no seam is, and each
//! cell of its cavity to the one it is said to be.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use sweep::test_support::keyed_shaft::{OUT, Shaft, Slot, Turned, keyway};
use topo::{AtRestBody, CutTrouble, ReplaceFaceError, ShellError, Shelled};

use crate::shell_pipe_tee::shells_as_said;

const WALL: f64 = 0.001;

/// `shaft` shelled by [`WALL`], closed.
fn shaft_shells(shaft: &Shaft) -> Shelled<f64> {
    let label = format!("{shaft:?}");
    let want = shaft.volume(0.0) - shaft.volume(WALL);
    shells_to(&label, shaft.inset(0.0, Tol::witness()), want)
}

/// `made` shelled by [`WALL`], closed, to the volume `want`.
fn shells_to(
    label: &str,
    made: Result<AtRestBody<f64>, topo::BooleanError>,
    want: f64,
) -> Shelled<f64> {
    let body = made.unwrap_or_else(|e| panic!("{label}: it builds, got {e:?}"));
    let rel = 1e-9 + 6e-3 * Tol::witness().eps() / want;
    shells_as_said(label, &body, (WALL, 5.0), &[], (want, rel))
}

/// Shells a shaft of two arcs with `slots`, its seam at each of `seams`.
fn shells_at(slots: &[Slot], seams: impl IntoIterator<Item = f64>) {
    for seam in seams {
        shaft_shells(&Shaft {
            arcs: 2,
            seam,
            slots,
        });
    }
}

/// How many cells of a cavity are one of the shaft's own, and how many it has.
fn own(shelled: &Shelled<f64>) -> [(usize, usize); 2] {
    let naming = &shelled.naming;
    let edges = naming.inner_edges.iter();
    let corners = naming.inner_vertices.iter();
    [
        (
            edges.clone().filter(|(_, o)| o.edge().is_some()).count(),
            edges.count(),
        ),
        (
            corners
                .clone()
                .filter(|(_, o)| o.vertex().is_some())
                .count(),
            corners.count(),
        ),
    ]
}

/// **A keyway between two ends, the seam 20° from its middle**: 3.42 mm off
/// it, where the keyway is 3 mm wide, and on the inset wall 3.08 mm off it,
/// where it is 4. The keyway cuts the seam in two there.
#[test]
fn a_seam_the_inset_moves_into_a_keyway_is_cut_by_it() {
    shells_at(&[keyway(0.0)], [20.0, -20.0]);
}

/// **A keyway that runs out of one end**, on either side of its middle and at
/// either end.
#[test]
fn a_keyway_out_of_one_end_shells() {
    for span in [(0.0, OUT), (-OUT, 0.0)] {
        let slot = Slot {
            span,
            ..keyway(0.0)
        };
        shells_at(&[slot], [25.0, -20.0]);
    }
}

/// **A keyed shaft shells with its seams at any of 72 places**, 2.5° apart
/// over half a turn: the two seams are half a turn from each other.
#[test]
fn a_keyed_shaft_shells_with_its_seam_round_it() {
    shells_at(&[keyway(0.0)], (0..72).map(|k| 1.0 + 2.5 * f64::from(k)));
}

/// **Two keyways**: at right angles, where one of the two seams is in the way
/// of each, and across from each other, where one seam is in the way of one
/// and the other of the other.
#[test]
fn a_shaft_with_two_keyways_shells() {
    shells_at(&[keyway(0.0), keyway(90.0)], [20.0, 70.0, 110.0]);
    shells_at(&[keyway(0.0), keyway(180.0)], [20.0, 160.0]);
}

/// How many edges of `body` part one wall.
fn seams(body: &topo::Body<f64>) -> usize {
    let chart = |f| body.get_face(f).map(|f| f.surface);
    let parts = |e| {
        let [a, b] = topo::edge_faces(body, e);
        chart(a) == chart(b)
    };
    body.edges().filter(|&(e, _)| parts(e)).count()
}

/// **A slot along the whole shaft leaves no seam to slide**: the wall between
/// its sides is one face, wherever the round shaft's seams were. A flat, whose
/// edge is 45.6° from its middle and 48.2° on the inset wall, and a spline, its
/// side 6.9° from its middle and 14.1° there, shell with what was a seam
/// between those.
#[test]
fn a_flat_or_splined_shaft_has_no_seam_and_shells() {
    let along = (-OUT, OUT);
    let flat = Slot {
        half: None,
        floor: 0.007,
        turn: 0.0,
        span: along,
    };
    let spline = Slot {
        half: Some(0.0012),
        floor: 0.008,
        ..flat
    };
    for (slot, seam) in [(flat, 47.0), (spline, 9.0)] {
        let shaft = Shaft {
            arcs: 2,
            seam,
            slots: &[slot],
        };
        let body = shaft.inset(0.0, Tol::witness()).unwrap();
        assert_eq!(seams(&body), 0, "{shaft:?}");
        shaft_shells(&shaft);
    }
}

/// Shells `profile` turned with `slot`, its one seam at each of `seams`.
fn turned_shells(profile: &[(f64, f64)], slot: Slot, seams: impl IntoIterator<Item = f64>) {
    for seam in seams {
        let slots = &[slot];
        let shaft = Turned {
            profile,
            seam,
            slots,
        };
        let want = shaft.volume(0.0) - shaft.volume(WALL);
        shells_to(
            &format!("{shaft:?}"),
            shaft.inset(0.0, Tol::witness()),
            want,
        );
    }
}

/// `slot` run out of the shaft's top end.
fn run_out(slot: Slot) -> Slot {
    let span = (slot.span.0, OUT);
    Slot { span, ..slot }
}

/// `slot` run out of the shaft's bottom end.
fn run_in(slot: Slot) -> Slot {
    let span = (-OUT, slot.span.1);
    Slot { span, ..slot }
}

/// Half a shaft of radius 10 mm, and half of 8.5.
const STEPPED: [(f64, f64); 4] = [(0.01, -0.03), (0.01, 0.0), (0.0085, 0.0), (0.0085, 0.03)];
/// A shaft of radius 10 mm, each end chamfered by 2.
const CHAMFERED: [(f64, f64); 4] = [(0.008, -0.03), (0.01, -0.028), (0.01, 0.028), (0.008, 0.03)];
/// A shaft that tapers from radius 12 mm to 9.
const TAPERED: [(f64, f64); 2] = [(0.012, -0.03), (0.009, 0.03)];

/// **A stepped shaft with a keyway across its step.** The keyway parts the
/// step's ring, and a seam near its side leaves a sliver of the ring between
/// the two, which the inset closes: the sliver is of the seam's making, and
/// the shaft shells. The keyway's side is at 14.5° on the step's outer edge
/// and at 22.9° on the inset one's, 17.1° and 27.8° on its inner.
#[test]
fn a_stepped_shaft_shells_where_the_seam_leaves_a_sliver_of_its_step() {
    let slot = Slot {
        half: Some(0.0025),
        floor: 0.0055,
        ..keyway(0.0)
    };
    for slot in [slot, run_out(slot)] {
        turned_shells(&STEPPED, slot, (13..=29).map(f64::from));
    }
}

/// **A chamfered shaft with a keyway out of its end**, the seam where it
/// leaves a sliver of the chamfer beside the keyway.
#[test]
fn a_chamfered_shaft_shells_where_the_seam_leaves_a_sliver_of_its_chamfer() {
    turned_shells(&CHAMFERED, run_out(keyway(0.0)), (23..=28).map(f64::from));
}

/// **A tapered shaft's seam moves with its cone.** The wall narrows upward,
/// and its faces are on the nappe below the apex, whose offset runs against
/// the cone's own ([`topo::Nappe::Mirror`]).
#[test]
fn a_tapered_shaft_shells_with_its_seam_in_the_keyways_way() {
    if the_taper_is_drawn() {
        turned_shells(&TAPERED, keyway(0.0), [21.0]);
    }
}

/// **A seam that stands on the keyway's side**, from the keyway's own corner.
/// The corner moves with the side, and the seam above it keeps its angle. A
/// keyway of half width 5 mm has its side at 30°, a flat 5 mm from the axis
/// has its edge at 60°, and a keyway of 3 its side at 17.46°.
#[test]
fn a_seam_that_stands_on_the_keyways_side_shells() {
    let wide = Slot {
        half: Some(0.005),
        ..keyway(0.0)
    };
    let flat = Slot {
        half: None,
        floor: 0.005,
        ..keyway(0.0)
    };
    let own = 0.3_f64.asin().to_degrees();
    for (slot, seam) in [
        (wide, 30.0),
        (run_out(wide), 30.0),
        (flat, 60.0),
        (keyway(0.0), own),
    ] {
        shells_at(&[slot], [seam]);
    }
}

/// What the shell of `made` refuses at a face.
fn refused(
    label: &str,
    made: Result<AtRestBody<f64>, topo::BooleanError>,
) -> ReplaceFaceError<f64> {
    let body = made.unwrap_or_else(|e| panic!("{label}: it builds, got {e:?}"));
    let shelled = topo::shell(&body, WALL, Tol::witness(), geom_core::WorkAllowance::ONE);
    match shelled.map(|_| ()) {
        Err(ShellError::Face { error, .. }) => *error,
        got => panic!("{label}: a face of it refuses, got {got:?}"),
    }
}

/// **A seam that lands on the moved keyway's side refuses in words of its
/// own**, by which turning the shaft helps: `9·sin β = 4`.
#[test]
fn a_seam_that_lands_on_the_moved_keyways_side_refuses_as_a_touch() {
    let shaft = Shaft {
        arcs: 2,
        seam: (4.0_f64 / 9.0).asin().to_degrees(),
        slots: &[keyway(0.0)],
    };
    let got = refused("a touch", shaft.inset(0.0, Tol::witness()));
    let touches = matches!(
        got,
        ReplaceFaceError::CutNotLaid {
            why: CutTrouble::Touches,
            ..
        }
    );
    assert!(touches, "{got:?}");
}

/// **A cone's seam that crosses the keyway's side is not laid again**: it
/// leaves the side's hyperbola in two arcs that do not join
/// (`work/shell/a-cones-seam-that-crosses-a-flats-edge-leaves-a-hyperbola-in-two-that-does-not-join.md`).
/// A taper's refusal says so. A chamfer that the keyway parts has no seam left,
/// and its two arcs from where one was, which the refusal says meet. Built,
/// each shells to its drawing's volume.
#[test]
fn a_cones_seam_that_crosses_the_keyways_side_refuses() {
    let out = run_out(keyway(0.0));
    for (profile, slot, at, says_the_arcs) in [
        (&TAPERED[..], keyway(0.0), 16..=17, true),
        (&TAPERED[..], out, 16..=19, true),
        (&TAPERED[..], run_in(keyway(0.0)), 15..=17, true),
        (&CHAMFERED[..], out, 18..=21, false),
    ] {
        if profile == TAPERED && !the_taper_is_drawn() {
            continue;
        }
        for seam in at.map(f64::from) {
            let slots = &[slot];
            let shaft = Turned {
                profile,
                seam,
                slots,
            };
            let label = format!("{shaft:?}");
            let got = refused(&label, shaft.inset(0.0, Tol::witness()));
            let as_said = match got {
                ReplaceFaceError::CutNotLaid { why, .. } => {
                    says_the_arcs && why == CutTrouble::ArcsUnjoined
                }
                ReplaceFaceError::MovedEdgesMeet { .. } => !says_the_arcs,
                _ => false,
            };
            assert!(as_said, "{label}: {got:?}");
        }
    }
}

/// **A seam that would cut a corner of the moved wall off as a face of its own
/// is not laid**: a taper with its keyway out of the wide end
/// (`work/shell/a-wall-face-that-an-inset-uses-up-beside-a-cut-refuses.md`).
/// The door returns what the move first refused on, two edges that meet.
/// Built, each shells to its drawing's volume.
#[test]
fn a_seam_that_cuts_a_corner_off_a_tapered_wall_refuses() {
    if !the_taper_is_drawn() {
        return;
    }
    for seam in (22..=26).map(f64::from) {
        let slots = &[run_in(keyway(0.0))];
        let shaft = Turned {
            profile: &TAPERED,
            seam,
            slots,
        };
        let label = format!("{shaft:?}");
        let got = refused(&label, shaft.inset(0.0, Tol::witness()));
        let meet = matches!(got, ReplaceFaceError::MovedEdgesMeet { .. });
        assert!(meet, "{label}: {got:?}");
    }
}

/// **A chamfer that the wall uses up is named, wherever the seam is.** A wall
/// of 1 mm takes 0.83 mm off a chamfer's width: all of one of 0.3 mm, and not
/// of one of 0.8, where a seam at 19° leaves a sliver of the chamfer beside the
/// keyway. That refuses in the same words, which offer a turn too, and turned
/// it shells.
#[test]
fn a_chamfer_that_the_wall_uses_up_is_named() {
    let chamfered = |by: f64| {
        [
            (0.01 - by, -0.03),
            (0.01, by - 0.03),
            (0.01, 0.03 - by),
            (0.01 - by, 0.03),
        ]
    };
    let says = |by: f64, seam: f64| {
        let shaft = Turned {
            profile: &chamfered(by),
            seam,
            slots: &[run_out(keyway(0.0))],
        };
        let label = format!("{shaft:?}");
        let body = shaft.inset(0.0, Tol::witness()).unwrap();
        let got = topo::shell(&body, WALL, Tol::witness(), geom_core::WorkAllowance::ONE);
        let got = got.map(|_| ()).expect_err(&label);
        let said = got.to_string();
        println!("USED {by} {seam} {said} ## {got:?}");
        let ShellError::Face { error, .. } = got else {
            panic!("{label}: {said}")
        };
        let ReplaceFaceError::MovedCornersPass {
            cause: topo::PassCause::UsedUp(gone),
            ..
        } = *error
        else {
            panic!("{label}: {said}")
        };
        assert_eq!(gone.kind, geom::SurfaceKind::Cone, "{label}");
        assert_eq!(gone.at_a_seam, said.contains("turn that wall"), "{said}");
        gone.at_a_seam
    };
    for seam in [10.0, 19.0, 21.0, 25.0, 40.0, 90.0] {
        says(0.0003, seam);
    }
    assert!(says(0.0008, 19.0), "a turn helps");
    turned_shells(&chamfered(0.0008), run_out(keyway(0.0)), [25.0]);
}

/// Whether the taper less its keyway is drawn at the run's ε. At a coarse one
/// the cut cannot tell how its hyperbola bends where the keyway's side meets
/// it, and refuses.
fn the_taper_is_drawn() -> bool {
    let shaft = Turned {
        profile: &TAPERED,
        seam: 21.0,
        slots: &[keyway(0.0)],
    };
    let tol = Tol::witness();
    let Err(refused) = shaft.inset(0.0, tol) else {
        return true;
    };
    let said = format!("{refused:?}");
    assert!(
        said.contains("PierceCurvature") && tol.eps() > 1e-7,
        "{said}"
    );
    test_utils::vacuity::stood_down("a tapered keyed shaft", "its keyway's cut at a coarse ε");
    false
}

/// **A shell that takes no cut off keeps every cell under its own name**: the
/// seam where the keyway cuts it on both walls, and where it does on neither.
#[test]
fn a_shaft_whose_seam_stays_keeps_its_cells() {
    for seam in [12.0, 90.0] {
        let shelled = shaft_shells(&Shaft {
            arcs: 2,
            seam,
            slots: &[keyway(0.0)],
        });
        for (is, all) in own(&shelled) {
            assert_eq!(is, all, "{seam}°");
        }
    }
}

#[test]
fn explore_chamfers() {
    for by in [0.0003_f64, 0.0008] {
        for (what, slots) in [("keyed", vec![run_out(keyway(0.0))]), ("bare", vec![])] {
            for seam in 0..46 {
                if seam > 30 && seam % 5 != 0 {
                    continue;
                }
                let shaft = Turned {
                    profile: &[
                        (0.01 - by, -0.03),
                        (0.01, by - 0.03),
                        (0.01, 0.03 - by),
                        (0.01 - by, 0.03),
                    ],
                    seam: f64::from(seam),
                    slots: &slots,
                };
                let Ok(body) = shaft.inset(0.0, Tol::witness()) else {
                    println!("CH {by} {what} {seam} unbuilt");
                    continue;
                };
                let got = topo::shell(&body, WALL, Tol::witness(), geom_core::WorkAllowance::ONE);
                let got = got.map_or_else(|e| format!("{e:?}"), |_| "shells".to_owned());
                println!("CH {by} {what} {seam} {got:.260}");
            }
        }
    }
}
