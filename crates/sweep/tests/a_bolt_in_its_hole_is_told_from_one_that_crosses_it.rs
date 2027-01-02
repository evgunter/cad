//! **A bolt in its tapped hole is told from a bolt that crosses it**
//! (`topo`'s census of two parts placed together): one that clears its hole
//! has no finding, one that rests in it is told to rest, and one that crosses
//! it is told to. The walls' own reading is `topo`'s rows' (`screw_faces`);
//! here are whole bodies, with the ends that a cut leaves.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom_core::RigidMotion;
use sweep::{ScrewExtent, ScrewSection, screw_sweep};
use topo::{AtRestBody, GlueClass};
use topo::{CensusContact, ValidationError};

use super::screw_walls_cut_square::{Pose, made};
use super::sections_swept_along_a_screw::{DEPTH, P, R, axis, outline, tol};

/// How much farther from the axis the hole's thread is drawn.
const FIT: f64 = 0.1e-3;

/// How far the hole's flanks stand from the bolt's along the axis.
fn slack() -> f64 {
    FIT / 3.0_f64.sqrt()
}

/// A thread drawn `fit` farther from its axis than an M6 x 1 bolt's.
fn thread(pose: &Pose, hand: f64, fit: f64, (from, to): (f64, f64)) -> AtRestBody<f64> {
    let at = |r: f64, h: f64| (r + fit, h * P);
    let drawn = outline(&[
        at(R, 0.0),
        at(R, 0.125),
        at(R - DEPTH, 0.4375),
        at(R - DEPTH, 0.6875),
        at(R, 1.0),
    ]);
    let section = ScrewSection::Around {
        outline: &drawn,
        plane: pose.along(from),
        axis: axis(0.0),
    };
    let turns = ScrewExtent::Turns((to - from) / P);
    screw_sweep(section, hand * P, turns, tol()).unwrap().body
}

/// A plate 1.2 mm thick, tapped through with a thread a whole number of climbs
/// along from the bolt's.
fn nut(pose: &Pose, hand: f64) -> AtRestBody<f64> {
    let tap = thread(pose, hand, FIT, (0.0, 4.0 * P));
    made("the nut", || {
        topo::subtract(&pose.plate((1.1 * P, 2.3 * P)), &tap, tol())
    })
    .body
}

/// What the census finds between the two, the second moved.
fn found(a: &AtRestBody<f64>, b: &AtRestBody<f64>, by: RigidMotion<f64>) -> Vec<ValidationError> {
    let mut all = topo::Assembled::<f64>::new();
    all.graft_finished(a, None, tol()).unwrap();
    all.graft_finished(b, Some(by), tol()).unwrap();
    topo::finish_assembled(all, tol())
        .unwrap_or_else(|e| panic!("{:?}", e.as_slice()))
        .findings
}

/// Turned by `turn` about the pose's axis, and moved by `along` it and `aside`.
fn moved(pose: &Pose, turn: f64, along: f64, aside: f64) -> RigidMotion<f64> {
    let (s, c) = turn.sin_cos();
    let to = pose.frame_at(c, s);
    let from = pose.frame_at(1.0, 0.0);
    let spun = to.compose(from.inverse().unwrap()).unwrap();
    spun.translated(pose.w * along + pose.u * aside).unwrap()
}

impl Pose {
    fn frame_at(&self, c: f64, s: f64) -> RigidMotion<f64> {
        RigidMotion::squared(self.o, self.w, self.u * c + self.v * s)
    }
}

fn rests(found: &[ValidationError]) -> usize {
    let rest = |e: &&ValidationError| {
        matches!(e, ValidationError::UnrecordedContact {
            contact: CensusContact::ConformalPatch { finding }, ..
        } if finding.pair.class == GlueClass::Rest)
    };
    found.iter().filter(rest).count()
}

fn crosses(found: &[ValidationError]) -> bool {
    (found.iter()).any(|e| matches!(e, ValidationError::InstanceInterference { .. }))
}

/// **A bolt that clears its hole has no finding**, through the hole or ending
/// inside it, turned or moved within its slack, either hand, on any axis. Red
/// where a face square to the axis is not read beside a thread's wall.
#[test]
fn a_bolt_that_clears_its_hole_has_no_finding() {
    for (pose, hand) in [
        (Pose::upright(), 1.0),
        (Pose::upright(), -1.0),
        (Pose::leaning(), 1.0),
    ] {
        let nut = nut(&pose, hand);
        for ends in [(0.0, 4.0 * P), (0.0, 1.7 * P)] {
            let bolt = thread(&pose, hand, 0.0, ends);
            for (turn, share) in [(0.0, 0.0), (0.0, 0.9), (0.0, -0.9), (2.0, 0.0), (-4.0, 0.5)] {
                let along = hand * P * turn / TAU + share * slack();
                let all = found(&nut, &bolt, moved(&pose, turn, along, 0.0));
                assert!(
                    all.is_empty(),
                    "{hand}, {ends:?}, {turn}, {share}: {all:#?}"
                );
            }
            // To one side by less than the flanks' gap, half the fit.
            let all = found(&nut, &bolt, moved(&pose, 0.0, 0.0, 0.4 * FIT));
            assert!(all.is_empty(), "{hand}, {ends:?}, aside: {all:#?}");
        }
    }
}

/// **A bolt whose flanks rest on the hole's is told to rest there**, once, and
/// not that it crosses; and every pair of faces that comes together only at an
/// edge of those two is left to that finding. Red where the rest is not read, or
/// the faces beside it are not left to it.
#[test]
fn a_bolt_that_rests_in_its_hole_is_told_to() {
    let pose = Pose::upright();
    let (nut, bolt) = (nut(&pose, 1.0), thread(&pose, 1.0, 0.0, (0.0, 4.0 * P)));
    for turn in [0.0, 2.0] {
        for way in [1.0, -1.0] {
            let along = P * turn / TAU + way * slack();
            let all = found(&nut, &bolt, moved(&pose, turn, along, 0.0));
            assert_eq!(rests(&all), 1, "{turn}, {way}: {all:#?}");
            assert!(!crosses(&all), "{turn}, {way}: {all:#?}");
            let undecided = all.iter().filter(|e| {
                matches!(
                    e,
                    ValidationError::CensusUndecidable {
                        a: topo::EntityId::Face(_),
                        ..
                    }
                )
            });
            assert_eq!(undecided.count(), 0, "{turn}, {way}: {all:#?}");
        }
    }
}

/// **A bolt that crosses its hole is told to, and never to clear it or to
/// rest**: moved past its slack, or aside past the gap; in a plate that is not
/// tapped; and in a bore that the crest reaches past. Red where the slack that a
/// turn or an offset takes is not charged, or where a wall whose point stands
/// over the plate is taken to stand clear of it.
#[test]
fn a_bolt_that_crosses_its_hole_is_told_to() {
    let pose = Pose::upright();
    let (nut, bolt) = (nut(&pose, 1.0), thread(&pose, 1.0, 0.0, (0.0, 4.0 * P)));
    for (turn, along, aside) in [
        (0.0, 1.5, 0.0),
        (0.0, -1.5, 0.0),
        (0.4, 0.0, 0.0),
        (0.0, 0.0, 1.5),
    ] {
        let all = found(
            &nut,
            &bolt,
            moved(&pose, turn, along * slack(), aside * FIT),
        );
        assert!(!all.is_empty(), "{turn}, {along}, {aside}");
        assert_eq!(rests(&all), 0, "{turn}, {along}, {aside}: {all:#?}");
    }
    let plate = pose.plate((1.1 * P, 2.3 * P));
    let bored = made("the bored plate", || {
        topo::subtract(&plate, &pose.bar(R - 0.5 * DEPTH, (0.0, 4.0 * P)), tol())
    });
    for (what, other) in [("solid", &plate), ("bored", &bored.body)] {
        let all = found(other, &bolt, moved(&pose, 0.0, 0.0, 0.0));
        assert!(!all.is_empty(), "{what}");
    }
}

/// **A flank that rests and runs on into the other part is not told to rest
/// alone**: a bolt whose crest reaches past the hole's root, its flank in line
/// with the hole's, goes through the plate's ends beside the rim it rests on.
/// Red where an end face is left to the rest by the free end of the flank alone.
#[test]
fn a_flank_that_runs_on_into_the_plate_is_not_left_to_its_rest() {
    let pose = Pose::upright();
    let on = 0.05e-3;
    let rise = on * 0.3125 * P / DEPTH;
    let drawn = outline(&[
        (R + FIT + on, 0.0),
        (R + FIT + on, 0.125 * P - rise),
        (R + FIT - DEPTH - on, 0.4375 * P + rise),
        (R + FIT - DEPTH - on, 0.6875 * P),
        (R + FIT + on, P),
    ]);
    let section = ScrewSection::Around {
        outline: &drawn,
        plane: pose.along(0.0),
        axis: axis(0.0),
    };
    let bolt = screw_sweep(section, P, ScrewExtent::Turns(4.0), tol())
        .unwrap()
        .body;
    let all = found(&nut(&pose, 1.0), &bolt, moved(&pose, 0.0, 0.0, 0.0));
    assert_eq!(rests(&all), 1, "{all:#?}");
    let ends = all.iter().filter(|e| match e {
        ValidationError::CensusUndecidable {
            a: topo::EntityId::Face(a),
            b: topo::EntityId::Face(b),
            ..
        } => a != b,
        _ => false,
    });
    // The crest's wall and the other flank cross the hole's root; each of the
    // plate's ends is crossed by the crest and by both flanks.
    assert!(ends.count() >= 8, "{all:#?}");
}
