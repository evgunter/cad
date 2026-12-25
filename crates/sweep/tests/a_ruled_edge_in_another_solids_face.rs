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

use geom_core::{Band, CertifiedBounds, Decide, Interval, Point2, Point3, Tol, Vec3};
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

/// The wall's radius square to the seam, at the seam's middle.
fn across([lo, hi]: Wall) -> f64 {
    0.5 * (lo + hi) * (1.0 + (lo - hi).powi(2)).sqrt()
}

/// The turn that sinks the rod `depth` below the block's top.
fn sinks(wall: Wall, depth: f64) -> f64 {
    2.0 * (0.5 * depth / across(wall)).sqrt().asin()
}

/// Turns of the block that sink the rod in it by more than the band, over
/// the whole range of them: from four of the band's escalations deep, by
/// factors of ten, to the rod half sunk; twelve even steps to the whole rod
/// under the top; and the whole rod but for a turn that falls by factors of
/// ten to less than any band, and to nothing.
fn sunk(wall: Wall) -> Vec<f64> {
    let least = sinks(wall, 4.0 * Band::linear(tol()).unwrap().escalate());
    let rising = (0..)
        .map(|k| least * 10f64.powi(k))
        .take_while(|turn| *turn < PI / 2.0);
    let even = (1..=12).map(|k| PI * f64::from(k) / 12.0);
    let falling = (1..=13).map(|k| PI - 10f64.powi(-k));
    rising.chain(even).chain(falling).collect()
}

fn a_sunk_rod_overlaps_whatever_its_turn<T>()
where
    T: Decide + CertifiedPolicy + CertifiedBounds,
{
    for (what, wall) in WALLS {
        let rod = rod::<T>(wall);
        for run in RUNS {
            for turn in sunk(wall) {
                let at = format!("{what}, over {run:?}, turned {turn}");
                let aligned = found(&block(wall, 0.0, turn, 1.0, run), &rod);
                assert!(seam_in_top(&aligned), "{at}: the seam lies in the top");
                assert!(seam_crosses(&aligned), "{at}: {aligned:?}");
            }
        }
    }
}

/// **A rod sunk in a block by more than the band, its seam in the block's
/// top, is read at the seam to overlap it**, whatever the turn between the
/// wall and the top. Red if the ruled wall is not read, if a crossing needs
/// the wall's tangent to agree with its point, if it is read at one reach
/// alone, or if the seam's unread ends in the top hide it.
#[test]
fn a_sunk_rod_overlaps_its_block_whatever_its_turn_about_its_seam() {
    a_sunk_rod_overlaps_whatever_its_turn::<f64>();
}

#[test]
fn a_sunk_rod_overlaps_its_block_whatever_its_turn_about_its_seam_on_interval() {
    a_sunk_rod_overlaps_whatever_its_turn::<Interval>();
}

/// **Where its seam stands makes no odds to a sunk rod**: it overlaps the
/// block with the seam in the top, where the seam's touch says so, and with
/// the seam a radian round from it, where another reading does. The rod's
/// axis is half a radius over the top, in it, and half a radius under it,
/// and then the whole rod is under it, its wall tangent to it.
#[test]
fn a_sunk_rod_overlaps_its_block_with_its_seam_in_the_top_or_off_it() {
    fn at<T: Decide + CertifiedPolicy + CertifiedBounds>() {
        for (what, wall) in WALLS {
            let rod = rod::<T>(wall);
            for run in RUNS {
                for turn in [PI / 3.0, PI / 2.0, 2.0 * PI / 3.0, PI] {
                    for (seam, in_top) in [(0.0, true), (1.0, false)] {
                        let found = found(&block(wall, seam, turn, 1.0, run), &rod);
                        let at = format!("{what}, over {run:?}, turned {turn}, seam at {seam}");
                        assert_eq!(seam_in_top(&found), in_top, "{at}");
                        assert!(overlap(&found), "{at}: {found:?}");
                    }
                }
            }
        }
    }
    at::<f64>();
    at::<Interval>();
}

/// **A rod that dips by less than the band decides no overlap**: by a tenth
/// of the band's zero. Red if a dip in the band is read as a crossing.
#[test]
fn a_rod_that_dips_within_the_band_is_read_to_overlap_nothing() {
    fn at<T: Decide + CertifiedPolicy + CertifiedBounds>() {
        for (what, wall) in WALLS {
            let turn = sinks(wall, 0.1 * Band::linear(tol()).unwrap().zero());
            for run in RUNS {
                let found = found(&block(wall, 0.0, turn, 1.0, run), &rod::<T>(wall));
                assert!(!overlap(&found), "{what}, over {run:?}: {found:?}");
            }
        }
    }
    at::<f64>();
    at::<Interval>();
}

/// The seam's touches with the top among `found`, as contacts to record.
fn touches(found: &[ValidationError]) -> Vec<(Cell, Cell)> {
    found
        .iter()
        .filter_map(|e| match e {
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
        })
        .collect()
}

/// **A wall that comes back through the top is no rest.** Over a slab
/// `0.06` wide a solid's wall of radius `0.2` rises from the middle of the
/// top at `0.05` and is back through it `0.02` out, a third of the way to
/// where its material ends, so it is in the slab by the slab's side. The
/// body with the touch recorded is refused, and the touch is among what the
/// census could not decide. Red if a rest is taken from the chord read as
/// far out as a crossing is, whose point is still over the top there.
#[test]
fn a_wall_that_comes_back_within_the_top_is_no_rest() {
    fn at<T: Decide + CertifiedPolicy + CertifiedBounds>() {
        let (rho, rise, turn) = (0.2, 0.05, 1.0f64);
        let chord = 2.0 * rho * (0.5 * turn).sin();
        let (sin, cos) = (rise - 0.5 * turn).sin_cos();
        let end = (chord * cos, chord * sin);
        let solid = |section: &[(f64, f64, f64)], from: f64, height: f64| {
            let c = T::from_f64;
            let plane = sketch_from_axes(
                Point3::new(c(0.0), c(0.0), c(from)),
                Vec3::new(c(1.0), c(0.0), c(0.0)),
                Vec3::new(c(0.0), c(1.0), c(0.0)),
                tol(),
            );
            let section = section
                .iter()
                .map(|&(x, y, bulge)| (Point2::new(c(x), c(y)), c(bulge)))
                .collect();
            prism_on(plane, section, c(height), tol())
        };
        let over = [
            (0.0, 0.0, -(0.25 * turn).tan()),
            (end.0, end.1, 0.0),
            (end.0, 0.5, 0.0),
            (0.0, 0.5, 0.0),
        ];
        let slab = [
            (-0.03, 0.0, 0.0),
            (-0.03, -0.5, 0.0),
            (0.03, -0.5, 0.0),
            (0.03, 0.0, 0.0),
        ];
        let (slab, over) = (solid(&slab, 0.25, 0.5), solid(&over, 0.0, 1.0));
        let found = found(&slab, &over);
        assert!(seam_in_top(&found), "{found:?}");
        let mut body = slab;
        topo::graft_disjoint(&mut body, &over).unwrap();
        let records = topo::test_support::records(&body, touches(&found));
        let gated = topo::finish(Built::of(body).recording(records), tol());
        println!("FOUND {found:#?}\nGATED {:#?}", gated.as_ref().err());
        assert!(gated.is_err());
    }
    at::<f64>();
    at::<Interval>();
}

/// **A rod at rest on a block along its seam is read to overlap it nowhere,
/// and is finished with that touch recorded.** With no record the pair stays
/// undecided, by its other touches. The gate reads the sides of the records
/// that it is given, so it shows the seam's rest, and not that nothing else
/// overlaps. Red if the seam refuses or crosses.
#[test]
fn a_rod_resting_along_its_seam_reads_a_rest() {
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
                let mut body = block;
                topo::graft_disjoint(&mut body, &rod).unwrap();
                let records = topo::test_support::records(&body, touches(&found));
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
            assert!(overlap(&under), "{what} under a post: {under:?}");
        }
    }
    at::<f64>();
    at::<Interval>();
}
