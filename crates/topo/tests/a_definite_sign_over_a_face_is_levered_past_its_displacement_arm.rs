//! **A face within the band of another over the whole of it is one with it,
//! and a definite sign over a face is not levered past its displacement
//! arm** (`work/lever/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`).
//!
//! A tilt levered at a far distance from a point, as the split's whole-face
//! mint levers it at the face's reach from a vertex, says less than it seems
//! to. For a turn about an axis through that point the
//! face is displaced by the tilt times its distance from the AXIS, which
//! on a face long along the axis is far less. The far distance bounds the
//! displacement from above, so a Zero levered at it is sound; it does not
//! bound it from below, so the definite sign levered at it is not.
//!
//! On a strip 100 along its hinge and 1 deep the boolean's door reads the two
//! faces over themselves, and gives the pose's answer. The split answers the strip
//! before it reads the tilt, since the strip is nowhere past its plane; its
//! mint's rows are in `splitting/parallel_face_rows.rs`.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol, Vec3};
use topo::boolean::{PairVerdict, carrier_pair_decided};
use topo::splitting::{SplitError, SplitPart, SplitReduceError, SplitResult, split};
use topo::test_support::{face_facing, finished, mapped_cube, prism, split_plane, volume_at};
use topo::{AtRestBody, BooleanResult};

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
) -> Result<SplitResult<f64>, SplitError> {
    let plane = split_plane(
        Point3::new(len / 2.0, BEND, 1.0),
        Vec3::new(0.0, -theta, 1.0).normalize(),
        tol,
    );
    split(slab, &plane, tol)
}

/// **The split.** The strip's top lies within `k·ε` of the hinged plane
/// at every point, so it is whole below, level or turned either way.
///
/// The slab 2 along its side and 100 deep is below the plane too where the
/// plane rises off it. Turned the other way its top stands `50ε` past the
/// plane at its far end, and the split refuses on consecutive On sectors:
/// rule (a) reads the face oblique while every bound of its corner reads On
/// (`work/splitdoor/a-face-hinged-on-the-plane-along-a-side-refuses-on-consecutive-on-sectors.md`).
#[test]
fn a_strip_within_the_band_of_the_plane_over_its_whole_top_is_whole() {
    let tol = Tol::witness();
    let eps = Band::linear(tol).expect("the witness band").zero();
    let whole_below = |what: &str, got: &Result<_, SplitError>| {
        let whole = matches!(
            got,
            Ok(SplitResult {
                above: SplitPart::Empty,
                below: SplitPart::Body(_),
                ..
            })
        );
        assert!(whole, "{what}: whole below: {got:?}");
    };
    let strip = slab(100.0, 1.0, tol);
    for k in [0.0, 0.05, -0.05, 0.5, -0.5] {
        let got = hinged_split(&strip, 100.0, k * eps, tol);
        whole_below(&format!("strip 100 × 1, {k}·ε per unit"), &got);
    }
    let deep = slab(2.0, 100.0, tol);
    for k in [0.0, 0.5] {
        let got = hinged_split(&deep, 2.0, k * eps, tol);
        whole_below(&format!("slab 2 × 100, {k}·ε per unit"), &got);
    }
    let got = hinged_split(&deep, 2.0, -0.5 * eps, tol);
    let refused = matches!(
        got,
        Err(SplitError::Reduce(
            SplitReduceError::ConsecutiveOnSectors { .. }
        ))
    );
    assert!(refused, "slab 2 × 100, past the plane: {got:?}");
}

/// **The boolean.** A tool 80 × 0.6 rests on the strip's top, its bottom
/// turned `k·ε` per unit about the strip's side, so the two faces stand
/// within `0.5ε` of each other over both: one carrier, opposed, and the ops
/// build as they do level. Red where the door levers the tilt over a ball of
/// both faces (`25ε`).
#[test]
fn a_tool_within_the_band_of_a_strip_over_both_faces_is_one_carrier_with_it() {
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
        assert!(
            matches!(&door, Ok(Ok(PairVerdict::One(verdict))) if !verdict.aligned()),
            "{k}·ε per unit, one carrier, opposed: {door:?}"
        );
        for (op, out, volume, faces) in [
            ("strip ∪ tool", topo::union(&strip, &tool, tol), 147.5, 12),
            ("tool ∪ strip", topo::union(&tool, &strip, tol), 147.5, 12),
            ("strip ∖ tool", topo::subtract(&strip, &tool, tol), 99.5, 7),
            ("tool ∖ strip", topo::subtract(&tool, &strip, tol), 48.0, 6),
        ] {
            let Ok(BooleanResult::Body(out)) = out else {
                panic!("{k}·ε per unit, {op}: builds: {out:?}");
            };
            assert_eq!(out.body.faces().count(), faces, "{k}·ε per unit, {op}");
            // The tilt adds up to 48 × 0.5ε over the tool's foot.
            let got = volume_at(op, &out.body, tol, 1e-6).volume;
            assert!(
                (got - volume).abs() < 100.0 * band.zero() + 1e-9,
                "{k}·ε per unit, {op}: {got} for {volume}"
            );
        }
        for (op, out) in [
            ("strip ∩ tool", topo::intersect(&strip, &tool, tol)),
            ("tool ∩ strip", topo::intersect(&tool, &strip, tol)),
        ] {
            assert!(
                matches!(out, Ok(BooleanResult::Empty)),
                "{k}·ε per unit, {op}: empty: {out:?}"
            );
        }
    }
}
