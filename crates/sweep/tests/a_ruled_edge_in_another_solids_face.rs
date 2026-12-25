//! **A line edge on a cylinder's or cone's ruling, lying in a planar face
//! of another solid, reads which side its material is on**
//! (`crates/topo/README.md`, C2; `crates/topo/src/link/README.md`, the
//! chord reading). A rod revolved a full turn has one such edge, its seam,
//! and where a chart is cut says nothing of whether two solids overlap: a
//! rod sunk in a block does wherever the seam stands, one that rests on it
//! does not, and nor does a post that a bore's crown clears within the
//! band.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Band, CertifiedBounds, Decide, Interval, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{corners, prism_on, revolved_about_y_at, sketch_from_axes};
use topo::{AtRestPolicy, Body, Built, Cell, CensusContact, CertifiedPolicy, ContactRecords};
use topo::{ValidationError, validate_pseudomanifold};

fn tol() -> Tol {
    Tol::witness()
}

/// A wall about `y`: its radius at `y = 0` and at `y = 1`.
type Wall = [f64; 2];

const WALLS: [(&str, Wall); 2] = [("a cylinder", [0.2, 0.2]), ("a cone", [0.3, 0.15])];

/// The rod within `wall`, its seam at azimuth 0.
fn rod<T: Decide + AtRestPolicy>([lo, hi]: Wall) -> Body<T> {
    let section = [(0.0, 0.0), (lo, 0.0), (hi, 1.0), (0.0, 1.0)];
    revolved_about_y_at(corners(&section), Revolution::Full, tol())
}

/// The sleeve half a metre thick whose bore is `wall`, its seam at
/// azimuth 0.
fn sleeve<T: Decide + AtRestPolicy>([lo, hi]: Wall) -> Body<T> {
    let section = [
        (lo, 0.0),
        (1.5 * lo.max(hi), 0.0),
        (1.5 * lo.max(hi), 1.0),
        (hi, 1.0),
    ];
    revolved_about_y_at(corners(&section), Revolution::Full, tol())
}

/// A block whose top holds `wall`'s ruling at azimuth `at`, `half` wide to
/// each side of it, over the part `run` of the ruling (the wall's own is 0
/// to 1). The block stands outside the wall's circle where `turn` is 0,
/// its top tangent to the wall, and is turned by `turn` about the ruling.
fn block<T: Decide + AtRestPolicy>(
    [lo, hi]: Wall,
    at: f64,
    turn: f64,
    half: f64,
    run: [f64; 2],
) -> Body<T> {
    let (sin, cos) = at.sin_cos();
    let radial = Vec3::new(cos, 0.0, -sin);
    let round = Vec3::new(-sin, 0.0, -cos);
    let [a, b] =
        run.map(|t| Point3::origin() + radial * (lo + (hi - lo) * t) + Vec3::new(0.0, t, 0.0));
    let along = (b - a).normalize();
    let out = (radial - along * along.dot(radial)).normalize();
    let up = round * turn.sin() - out * turn.cos();
    let c = T::from_f64;
    let lift = |v: Vec3<f64>| Vec3::new(c(v.x), c(v.y), c(v.z));
    let plane = sketch_from_axes(
        Point3::new(c(a.x), c(a.y), c(a.z)),
        lift(up.cross(along)),
        lift(up),
        tol(),
    );
    let section = [(-half, -0.5), (half, -0.5), (half, 0.0), (-half, 0.0)];
    prism_on(plane, corners(&section), c((b - a).norm()), tol())
}

/// What the census finds of the two, with no record of any touch.
fn found<T: Decide + CertifiedPolicy + CertifiedBounds>(
    block: &Body<T>,
    part: &Body<T>,
) -> Vec<ValidationError> {
    let mut body = block.clone();
    topo::graft_disjoint(&mut body, part).unwrap();
    validate_pseudomanifold(&body, &ContactRecords::default(), tol())
        .err()
        .unwrap_or_default()
}

/// Whether the census found the part's seam in the block's top.
fn seam_in_top(found: &[ValidationError]) -> bool {
    found.iter().any(|e| {
        matches!(
            e,
            ValidationError::UnrecordedContact {
                contact: CensusContact::EdgeFaceOverlap { .. },
                ..
            }
        )
    })
}

/// Whether the seam's touch with the top was read as an overlap.
fn seam_crosses(found: &[ValidationError]) -> bool {
    found.iter().any(|e| {
        matches!(
            e,
            ValidationError::TouchInterference {
                a: Cell::Edge(_),
                b: Cell::Face(_),
                ..
            } | ValidationError::TouchInterference {
                a: Cell::Face(_),
                b: Cell::Edge(_),
                ..
            }
        )
    })
}

/// Whether the census refused the two solids as undecided.
fn undecided(found: &[ValidationError]) -> bool {
    found.iter().any(|e| {
        matches!(
            e,
            ValidationError::CensusUndecidable {
                a: topo::EntityId::Solid(_),
                b: topo::EntityId::Solid(_),
                ..
            }
        )
    })
}

/// Whether the census decided that the two overlap, by any reading.
fn overlap(found: &[ValidationError]) -> bool {
    seam_crosses(found)
        || found.iter().any(|e| {
            matches!(
                e,
                ValidationError::InstanceInterference { .. }
                    | ValidationError::UnrecordedContact {
                        contact: CensusContact::EdgeFacePierce { .. },
                        ..
                    }
            )
        })
}

/// A block the rod is shorter than: the seam's ends stand in its top.
const PAST_THE_ROD: [f64; 2] = [-0.5, 1.5];
/// A block the rod is longer than: the seam runs out over its top's sides.
const WITHIN_THE_ROD: [f64; 2] = [0.25, 0.75];
const RUNS: [[f64; 2]; 2] = [PAST_THE_ROD, WITHIN_THE_ROD];

/// The angles from the wall's tangent to the block's top at which the rod
/// is sunk: its axis half a radius over the top, in it, half a radius
/// under it, and the whole rod under it, its wall tangent to the top.
const SUNK: [f64; 4] = [PI / 3.0, PI / 2.0, 2.0 * PI / 3.0, PI];

fn a_sunk_rod_overlaps_wherever_its_seam_stands<T>()
where
    T: Decide + CertifiedPolicy + CertifiedBounds,
{
    for (what, wall) in WALLS {
        let rod = rod::<T>(wall);
        for run in RUNS {
            for turn in SUNK {
                let at = format!("{what}, over {run:?}, turned {turn}");
                let aligned = found(&block(wall, 0.0, turn, 1.0, run), &rod);
                assert!(seam_in_top(&aligned), "{at}: the seam lies in the top");
                if run == WITHIN_THE_ROD {
                    assert!(seam_crosses(&aligned), "{at}, aligned: {aligned:?}");
                } else {
                    assert!(!overlap(&aligned), "{at}, aligned: {aligned:?}");
                    assert!(undecided(&aligned), "{at}, aligned: {aligned:?}");
                }
                let turned = found(&block(wall, 1.0, turn, 1.0, run), &rod);
                assert!(!seam_in_top(&turned), "{at}: the seam is off the top");
                assert!(overlap(&turned), "{at}, off the seam: {turned:?}");
            }
        }
    }
}

/// **A rod sunk in a block overlaps it wherever its seam stands**: in the
/// block's top the seam's own touch decides it, and elsewhere another
/// reading does. Red if the ruled wall is not read.
///
/// *Not yet* where the seam ends inside the top: an end's touch, which
/// nothing reads, ends the pair's reading ahead of the seam's, and the pair
/// is refused undecided
/// (`work/censusread/an-unread-seam-end-hides-the-overlap-its-seam-decides.md`).
#[test]
fn a_sunk_rod_overlaps_its_block_wherever_its_seam_stands() {
    a_sunk_rod_overlaps_wherever_its_seam_stands::<f64>();
}

#[test]
fn a_sunk_rod_overlaps_its_block_wherever_its_seam_stands_on_interval() {
    a_sunk_rod_overlaps_wherever_its_seam_stands::<Interval>();
}

/// **A rod barely sunk, its seam in the top, overlaps.** On one side of
/// the seam the wall dips into the block and is back out of it before the
/// chord's point, or rises out and is back in. The dip is a thousand of
/// the band's escalation deep, and then a tenth of the band's zero, which
/// decides nothing. Red if the wall is read at its own lever alone.
#[test]
fn a_barely_sunk_rod_overlaps_its_block() {
    fn at<T: Decide + CertifiedPolicy + CertifiedBounds>() {
        let band = Band::linear(tol()).unwrap();
        for (what, wall) in WALLS {
            let rod = rod::<T>(wall);
            // `ρ(1 − cos θ)` deep, `ρ` the wall's radius square to the
            // seam at its middle.
            let slant = (1.0 + (wall[0] - wall[1]).powi(2)).sqrt();
            let rho = 0.5 * (wall[0] + wall[1]) * slant;
            let turned = |depth: f64| (2.0 * depth / rho).sqrt();
            let deep = 1e3 * band.escalate();
            for turn in [turned(deep), PI - turned(deep)] {
                let found = found(&block(wall, 0.0, turn, 1.0, WITHIN_THE_ROD), &rod);
                assert!(seam_crosses(&found), "{what}, turned {turn}: {found:?}");
            }
            let turn = turned(0.1 * band.zero());
            let found = found(&block(wall, 0.0, turn, 1.0, WITHIN_THE_ROD), &rod);
            assert!(!overlap(&found), "{what}, turned {turn}: {found:?}");
        }
    }
    at::<f64>();
    at::<Interval>();
}

/// **A rod at rest on a block along its seam overlaps nothing, and the
/// seam reads a rest**: with no record the pair stays undecided, by its
/// other touches, and with the seam's own records the gate, which reads the
/// same sides, finishes the body. Red if the seam refuses or crosses.
#[test]
fn a_rod_resting_along_its_seam_overlaps_nothing() {
    fn at<T: Decide + CertifiedPolicy + CertifiedBounds>() {
        for (what, wall) in WALLS {
            let rod = rod::<T>(wall);
            for run in RUNS {
                let block = block(wall, 0.0, 0.0, 1.0, run);
                let found = found(&block, &rod);
                assert!(seam_in_top(&found), "{what}, over {run:?}: the seam");
                assert!(!overlap(&found), "{what}, over {run:?}: {found:?}");
                if run != PAST_THE_ROD {
                    continue;
                }
                let touches = found.iter().filter_map(|e| match e {
                    ValidationError::UnrecordedContact { contact, .. } => match *contact {
                        CensusContact::EdgeFaceOverlap { edge, face } => {
                            Some((Cell::Edge(edge), Cell::Face(face)))
                        }
                        CensusContact::VertexOnFace { vertex, face } => {
                            Some((Cell::Vertex(vertex), Cell::Face(face)))
                        }
                        _ => None,
                    },
                    _ => None,
                });
                let mut body = block;
                topo::graft_disjoint(&mut body, &rod).unwrap();
                let records = topo::test_support::records(&body, touches);
                let gated = topo::finish(Built::of(body).recording(records), tol());
                assert!(gated.is_ok(), "{what}: {:?}", gated.err());
            }
        }
    }
    at::<f64>();
    at::<Interval>();
}

/// **A post under a bore's crown is held to what its own top covers.** Its
/// top holds the bore's seam, the wall tangent to it, so the post's sides
/// stand in the wall by `r²/2ρ`, `r` half its width. A tenth of the band's
/// zero is no overlap, though the bore's wall at its own lever is far
/// behind the top's plane; a thousand of the escalation is one. So is a rod
/// *under* a top as wide as that one, inside the post at its seam. Red if a
/// crossing is read past the end of the post's top.
#[test]
fn a_narrow_post_is_read_over_its_own_top() {
    fn at<T: Decide + CertifiedPolicy + CertifiedBounds>() {
        let band = Band::linear(tol()).unwrap();
        let half = |rho: f64, dip: f64| (2.0 * rho * dip).sqrt();
        let (narrow, wide) = (0.1 * band.zero(), 1e3 * band.escalate());
        for (what, wall) in [("a cylinder", [1.0, 1.0]), ("a cone", [1.0, 0.9])] {
            let sleeve = sleeve::<T>(wall);
            let post = |dip| block(wall, 0.0, PI, half(1.0, dip), WITHIN_THE_ROD);
            let clear = found(&post(narrow), &sleeve);
            assert!(seam_in_top(&clear), "{what}: the seam lies in the top");
            assert!(!overlap(&clear), "{what}, in the band: {clear:?}");
            let sunk = found(&post(wide), &sleeve);
            assert!(overlap(&sunk), "{what}, past it: {sunk:?}");
        }
        for (what, wall) in WALLS {
            let post = block(wall, 0.0, PI, half(wall[0], wide), WITHIN_THE_ROD);
            let under = found(&post, &rod::<T>(wall));
            assert!(seam_crosses(&under), "{what} under a post: {under:?}");
        }
    }
    at::<f64>();
    at::<Interval>();
}
