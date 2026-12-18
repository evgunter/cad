//! **What `crosses` clears its in-band note on** ([`super::crosses`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::super::{Cone, Dir, Reading, Sector};
use super::{Notes, crosses};
use geom_core::{Band, Point3, Vec3};

/// **A piece whose two ends both lie in band of a face's plane, over the
/// face, has its in-band note cleared by a point of no standing**: the
/// face is the quarter `x, y > 0` of `z = 0`; the piece runs from
/// `(0.5, 0.5)` to `(0.4, 0.5)`, `1.3e-9` and `1.1e-9` above the plane,
/// both inside the band `(1e-9, 1.5e-9)` and both over the face. The line
/// through the ends meets the plane at `t = 6.5`, `(−0.15, 0.5, 0)`,
/// decidedly outside the quarter, so the note is cleared and the piece is
/// read as missing the face, as `2417cd6b9a` reads it (the point picture
/// is its arithmetic); the direction picture reads it alike through
/// `Picture::meet_to_clear`. Pinned as the base's reading, not as a
/// claim: filed on the unit's track
/// (`a-piece-in-band-at-both-ends-clears-its-note-on-an-extrapolated-point`).
#[test]
fn a_piece_in_band_at_both_ends_clears_its_note_as_the_base_does() {
    let rd = Reading::plain(Band::new(1e-9, 1.5e-9).unwrap());
    let p = Point3::<f64>::origin();
    let n = Vec3::new(0.0, 0.0, 1.0);
    let (a, b) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    let (c0, c1) = (Vec3::new(0.5, 0.5, 1.3e-9), Vec3::new(0.4, 0.5, 1.1e-9));
    let fresh = || Notes {
        in_band: false,
        degenerate: false,
        coincident: false,
    };
    let points: Cone<f64> = Cone::of(
        p,
        vec![Sector {
            outward: n,
            apex: p,
            wedges: vec![(p + a, p + b)],
            closed: false,
        }],
    )
    .unwrap();
    let t = &points.sectors[0];
    assert_eq!(
        (points.side(t, p + c0, rd), points.side(t, p + c1, rd)),
        (None, None),
        "both ends in band of the plane"
    );
    let mut notes = fresh();
    assert!(!crosses(
        &points,
        &[0],
        &[],
        (p + c0, p + c1),
        rd,
        &mut notes
    ));
    assert!(!notes.in_band, "the base's point clears the note");
    let dirs: Cone<f64, Dir<f64>> = Cone::of(
        p,
        vec![Sector {
            outward: n,
            apex: p,
            wedges: vec![(Dir::row(a), Dir::row(b))],
            closed: false,
        }],
    )
    .unwrap();
    let mut notes = fresh();
    assert!(!crosses(
        &dirs,
        &[0],
        &[],
        (Dir::row(c0), Dir::row(c1)),
        rd,
        &mut notes
    ));
    assert!(!notes.in_band, "the direction picture clears it alike");
}
