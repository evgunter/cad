//! **A keyed, flatted or splined shaft shells wherever its seam is.** The
//! inset wall is smaller and the keyway in it wider, so its side stands at a
//! greater angle there: a seam between the two angles is clear of the keyway
//! on the shaft and in the middle of it on the inset wall.
//!
//! Each shell is held to the drawing's volume, in which no seam is, and each
//! cell of its cavity to the one it is said to be.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use sweep::test_support::keyed_shaft::{OUT, Shaft, Slot, keyway};
use topo::Shelled;

use crate::shell_pipe_tee::shells_as_said;

const WALL: f64 = 0.001;

/// `shaft` shelled by [`WALL`], closed.
fn shaft_shells(shaft: &Shaft) -> Shelled<f64> {
    let (label, tol) = (format!("{shaft:?}"), Tol::witness());
    let body = shaft
        .inset(0.0, tol)
        .unwrap_or_else(|e| panic!("{label}: it builds, got {e:?}"));
    let want = shaft.volume(0.0) - shaft.volume(WALL);
    let rel = 1e-9 + 6e-3 * tol.eps() / want;
    shells_as_said(&label, &body, (WALL, 5.0), &[], (want, rel))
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

/// **A keyed shaft shells with its seam anywhere round it.** The two seams
/// are half a turn apart, so half a turn has every pose.
#[test]
fn a_keyed_shaft_shells_at_every_seam() {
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

/// **A flat along the whole shaft.** Its edge on the wall is 45.6° from its
/// middle, and 48.2° on the inset wall.
#[test]
fn a_shaft_with_a_flat_shells() {
    let flat = Slot {
        half: None,
        floor: 0.007,
        turn: 0.0,
        span: (-OUT, OUT),
    };
    shells_at(&[flat], [0.0, 30.0, 47.0, -47.0, 60.0, 90.0]);
}

/// **A shaft of six splines**, a slot between each two of them. A slot's side
/// is 5.7° from its middle on the shaft and 12.8° on the inset wall. The seams
/// stand in one slot's way each, and with three arcs six cuts do.
#[test]
fn a_splined_shaft_shells() {
    let slots: Vec<Slot> = (0..6)
        .map(|k| Slot {
            half: Some(0.001),
            floor: 0.008,
            turn: 60.0 * f64::from(k),
            span: (-OUT, OUT),
        })
        .collect();
    for (arcs, seam) in [(2, 3.0), (2, 9.0), (2, 30.0), (3, 9.0), (4, 9.0)] {
        shaft_shells(&Shaft {
            arcs,
            seam,
            slots: &slots,
        });
    }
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
