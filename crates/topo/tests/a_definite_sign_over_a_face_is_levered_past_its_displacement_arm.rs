//! **A face within the band of a plane over the whole of it is refused,
//! because a definite sign over a face is levered past its displacement
//! arm** (`work/oneround/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`).
//!
//! Both whole-face mints lever a tilt at a far distance from a point: the
//! split's at the face's reach from a vertex, the boolean's over a ball
//! enclosing both faces. For a turn about an axis through that point the
//! face is displaced by the tilt times its distance from the AXIS, which
//! on a face long along the axis is far less. The far distance bounds the
//! displacement from above, so a Zero levered at it is sound; it does not
//! bound it from below, so the definite sign levered at it is not.
//!
//! These rows pin what the doors return today on a strip 100 along its
//! hinge and 1 deep, so the repair turns them red and flips them: every
//! pose here has an answer the door does not give.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol, Vec3};
use topo::boolean::{PairVerdict, carrier_pair_decided};
use topo::splitting::{SplitError, SplitPart, SplitReduceError, split};
use topo::test_support::{face_facing, finished, mapped_cube, prism, split_plane};
use topo::{AtRestBody, BooleanDecision, BooleanError, Coincide, DeclarationRead};

/// How far the slab's side is bent in at its middle vertex. The same
/// bent slab stands in three files, each a row on a different door:
/// `splitting/parallel_face_rows.rs` (the split's mint),
/// `tests/a_face_a_hundred_deep_is_not_one_carrier_with_a_plane_its_corner_reads_flat.rs`
/// (the face-pair door) and this one (the split through its door).
const BEND: f64 = 0.01;

/// A slab whose top (`z = 1`) is `len` along a side bent in by [`BEND`]
/// at its middle vertex, and `deep` deep.
fn slab(len: f64, deep: f64, tol: Tol) -> AtRestBody<f64> {
    let profile = [
        (0.0, 0.0),
        (len / 2.0, BEND),
        (len, 0.0),
        (len, deep),
        (0.0, deep),
    ];
    finished("the slab", prism::<f64>(&profile, 1.0, tol).body, tol)
}

/// The split of `slab` by the plane hinged on its side through the middle
/// vertex, turned `theta` per unit of depth.
fn hinged_split(
    slab: &AtRestBody<f64>,
    len: f64,
    theta: f64,
    tol: Tol,
) -> Result<topo::splitting::SplitResult<f64>, SplitError> {
    let plane = split_plane(
        Point3::new(len / 2.0, BEND, 1.0),
        Vec3::new(0.0, -theta, 1.0).normalize(),
        tol,
    );
    split(slab, &plane, tol)
}

/// **The split.** The strip's top lies within `k·ε` of the hinged plane
/// at every point. Level, the body is whole below. Turned `0.05ε` per
/// unit it refuses as a sliver, the tilt read in the band at the face's
/// reach (`0.05ε × 100`), with no point of the face `0.05ε` off the
/// plane. Turned `0.5ε` per unit it refuses on consecutive On sectors:
/// rule (a) reads the face oblique (`0.5ε × 50` and more) while every
/// bound of its corner reads On.
///
/// The slab 2 along its side and 100 deep refuses the same way at
/// `0.5ε` per unit. There the face does stand `50ε` off the plane, and
/// the body is whole below the plane, touching it along the side: the
/// split has that answer at tilt 0 and refuses it here
/// (`work/splitdoor/a-face-hinged-on-the-plane-along-a-side-refuses-on-consecutive-on-sectors.md`).
#[test]
fn a_strip_within_the_band_of_the_plane_over_its_whole_top_refuses_the_split() {
    let tol = Tol::witness();
    let eps = Band::linear(tol).expect("the witness band").zero();
    for (name, len, deep) in [("strip 100 × 1", 100.0, 1.0), ("slab 2 × 100", 2.0, 100.0)] {
        let body = slab(len, deep, tol);
        let level = hinged_split(&body, len, 0.0, tol);
        assert!(
            matches!(
                &level,
                Ok(r) if matches!((&r.above, &r.below), (SplitPart::Empty, SplitPart::Body(_)))
            ),
            "{name}, level: whole below: {level:?}"
        );
        for k in [0.5, -0.5] {
            let got = hinged_split(&body, len, k * eps, tol);
            assert!(
                matches!(
                    got,
                    Err(SplitError::Reduce(
                        SplitReduceError::ConsecutiveOnSectors { .. }
                    ))
                ),
                "{name}, {k}·ε per unit: {got:?}"
            );
        }
    }
    let strip = slab(100.0, 1.0, tol);
    for k in [0.05, -0.05] {
        let got = hinged_split(&strip, 100.0, k * eps, tol);
        assert!(
            matches!(
                got,
                Err(SplitError::Reduce(SplitReduceError::SliverSector { .. }))
            ),
            "the strip, {k}·ε per unit, every point within {}·ε of the plane: {got:?}",
            k.abs()
        );
    }
}

/// **The boolean.** A tool 80 × 0.6 rests on the strip's top, its bottom
/// turned `k·ε` per unit about the strip's side, so the two faces stand
/// within `0.5ε` of each other over both. Level, the face-pair door reads
/// one carrier, opposed, and the ops answer. Turned `0.5ε` per unit the
/// door reads the pair APART, the tilt levered over the ball of both
/// faces (`25ε`), and every op refuses at the corner.
#[test]
fn a_tool_within_the_band_of_a_strip_over_both_faces_reads_apart_at_the_door() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let strip = slab(100.0, 1.0, tol);
    for k in [0.0, 0.5, -0.5] {
        let theta = k * band.zero();
        let corner = Point3::new(10.0, 0.2, 1.0 + theta * (0.2 - BEND));
        let tool = mapped_cube(
            move |u, v, w| {
                corner
                    + Vec3::new(80.0, 0.0, 0.0) * u
                    + Vec3::new(0.0, 0.6, theta * 0.6) * v
                    + Vec3::new(0.0, 0.0, 1.0) * w
            },
            tol,
        );
        let tool = finished("the tool", tool, tol);
        let door = carrier_pair_decided(
            &strip,
            face_facing(&strip, 1.0),
            &tool,
            face_facing(&tool, -1.0),
            band,
        );
        let ops = [
            ("strip ∪ tool", topo::union(&strip, &tool, tol)),
            ("tool ∪ strip", topo::union(&tool, &strip, tol)),
            ("strip ∖ tool", topo::subtract(&strip, &tool, tol)),
        ];
        if k == 0.0 {
            assert!(
                matches!(door, Ok(Ok(PairVerdict::One { verdict, .. })) if !verdict.aligned()),
                "level: one carrier, opposed: {door:?}"
            );
            for (op, out) in ops {
                assert!(out.is_ok(), "level, {op}: answers: {:?}", out.err());
            }
            continue;
        }
        assert!(
            matches!(door, Ok(Ok(PairVerdict::Apart(_)))),
            "{k}·ε per unit, within 0.5ε over both faces: the door reads apart: {door:?}"
        );
        for (op, out) in ops {
            assert!(
                matches!(
                    &out,
                    Err(BooleanError::Escalated {
                        decision: BooleanDecision::Coincidence(
                            Coincide::CornerBound,
                            DeclarationRead::Moot
                        ),
                        ..
                    })
                ),
                "{k}·ε per unit, {op}: refuses at the corner: {:?}",
                out.err()
            );
        }
    }
}
