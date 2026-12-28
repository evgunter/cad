//! **Two faces whose shared area the chart cannot read refuse, and are
//! never read apart.** A rod's wall with no seam has two loops, each
//! running round the axis, so neither closes in the unrolled chart. Where
//! its rims are stepped (a corner cut from each end), the chart points of
//! one loop, joined end to start, make a polygon of no region that still
//! has an area. A block with a matching hollow pressed on the wall shares
//! an area with it, and the door refuses the pair by the loop.
//!
//! A wall with a seam has loops that close, drawn on a branch of the
//! chart each. Two of them drawn across a seam, in either channel of a
//! torus, are read on the copies of the one a whole period over from where
//! it is drawn, and answer. Two walls each a whole period round a channel,
//! a ring's tube and the wall of its groove, are read as bands round it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Arc2, Band, Point2, Point3, RigidMotion, Tol, Vec2, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::test_support::{brick, finished};
use sweep::{Revolution, RevolveAxis};
use topo::test_support::{seamless_cone_band_on, seamless_drum};
use topo::validate::CensusUnsupportedCause;
use topo::{
    AtRestBody, Body, BooleanResult, Built, CarrierPremise, Cell, ChartOverlap, ChartRegionError,
    Cited, Cites, Contact, ContactRecords, FaceKey, ValidationError, glued_pair_overlap, subtract,
};

use crate::common::cavity::rod;

type Span = (f64, f64);

fn tol() -> Tol {
    Tol::witness()
}

fn block(x: Span, y: Span, z: Span) -> AtRestBody<f64> {
    finished("a block", brick::<f64>(x, y, z, tol()), tol())
}

fn less(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    match subtract(a, b, tol()) {
        Ok(BooleanResult::Body(cut)) => cut.body,
        other => panic!("the cut leaves a body: {other:?}"),
    }
}

/// `rod` (height 1, radius at most 2) with the corner over the quadrant `x < 0`,
/// `y > 0` cut from its top 0.3, and that quadrant or, where `apart`, the
/// one of `x > 0`, `y > 0` from its bottom 0.3.
fn stepped(rod: &AtRestBody<f64>, apart: bool) -> AtRestBody<f64> {
    let (left, right) = ((-4.0, 0.0), (0.0, 4.0));
    let low = if apart { right } else { left };
    let topped = less(rod, &block(left, (0.0, 4.0), (0.7, 3.0)));
    less(&topped, &block(low, (0.0, 4.0), (-3.0, 0.3)))
}

fn drum() -> AtRestBody<f64> {
    finished("a drum", seamless_drum::<f64>(1.0, 1.0, tol()), tol())
}

/// A frustum of radius 1 at its foot and 2 at its top, its wall with no
/// seam.
fn frustum() -> AtRestBody<f64> {
    let (mut band, _) = seamless_cone_band_on((-1.0, 1.0), 0.0, 1.0, tol());
    topo::mint_pcurves(&mut band, tol()).unwrap();
    finished("a frustum", band, tol())
}

/// The block against the drum's wall about `−y`, over
/// `z ∈ [0.45, 0.55]`, clear of every cut corner.
fn pad() -> AtRestBody<f64> {
    less(&block((-0.2, 0.2), (-3.0, -0.5), (0.45, 0.55)), &drum())
}

/// The block against the frustum's wall over the quadrant `x > 0`,
/// `y < 0`, in the same slab: its sides run through the axis, so they cut
/// the cone in rulings.
fn cone_pad() -> AtRestBody<f64> {
    less(&block((0.0, 4.0), (-4.0, 0.0), (0.45, 0.55)), &frustum())
}

fn walls(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(face, _)| face)
        .filter(|&face| !matches!(body.face_surface(face), Ok(Surface::Plane { .. })))
        .collect()
}

/// The wall of `pad` against each wall of `rod`.
fn overlaps(
    rod: &AtRestBody<f64>,
    pad: &AtRestBody<f64>,
) -> Vec<Result<ChartOverlap, ChartRegionError>> {
    let band = Band::linear(tol()).unwrap();
    let [hollow] = walls(pad)[..] else {
        panic!("the pad has one hollow");
    };
    walls(rod)
        .into_iter()
        .map(|wall| {
            glued_pair_overlap(
                rod,
                wall,
                pad,
                hollow,
                CarrierPremise::Decided(topo::Facing::Opposite),
                band,
            )
        })
        .collect()
}

/// Red if a loop that winds is read as the polygon of its chart points:
/// both stepped pairs then read `Empty`, the wall apart from a pad that
/// lies on it.
#[test]
fn a_pair_on_a_stepped_wall_with_no_seam_refuses_by_its_loop() {
    // The control: the same rod with its wall in two seamed halves shares
    // an area with the pad, so the contact is there.
    let halves = finished("a rod", rod(Point2::new(0.0, 0.0), 1.0, 0.0, 1.0), tol());
    for apart in [false, true] {
        let read = overlaps(&stepped(&halves, apart), &pad());
        assert!(
            read.contains(&Ok(ChartOverlap::PositiveArea)),
            "two halves, steps apart {apart}: {read:?}"
        );
        refuses_by_its_loop(&stepped(&drum(), apart), &pad());
    }
}

fn refuses_by_its_loop(rod: &AtRestBody<f64>, pad: &AtRestBody<f64>) {
    let read = overlaps(rod, pad);
    assert!(
        matches!(read[..], [Err(ChartRegionError::LoopWinds { .. })]),
        "{read:?}"
    );
}

/// Red if the loop's winding is asked on a cylinder alone.
#[test]
fn a_pair_on_a_stepped_cone_with_no_seam_refuses_by_its_loop() {
    for apart in [false, true] {
        refuses_by_its_loop(&stepped(&frustum(), apart), &cone_pad());
    }
}

/// Red if the winding is asked only of a loop whose polygon has an area:
/// a level rim's has none, and the face is then called a sliver.
#[test]
fn a_pair_on_a_wall_with_level_rims_refuses_by_its_loop() {
    refuses_by_its_loop(&drum(), &pad());
    refuses_by_its_loop(&frustum(), &cone_pad());
}

/// Red if the finish calls a record of that contact stale, which says the
/// two faces do not touch.
#[test]
fn a_true_record_on_that_wall_is_unread_and_not_stale() {
    let mut both: Body<f64> = (*stepped(&drum(), false)).clone();
    topo::graft_disjoint(&mut both, &pad()).unwrap();
    let [wall, hollow] = walls(&both)[..] else {
        panic!("the rod's wall and the pad's hollow");
    };
    let contact = Contact::new(&both, Cell::Face(wall), Cell::Face(hollow)).unwrap();
    let record = ContactRecords::from_iter(vec![Cited::new(contact, Cites::decided(0))]);
    let findings = topo::finish(Built::of(both).recording(record), tol()).unwrap_err();
    assert!(
        matches!(
            findings[..],
            [ValidationError::CensusUnsupported {
                cause: CensusUnsupportedCause::ChartRegion(ChartRegionError::LoopWinds { .. }),
                ..
            }]
        ),
        "{findings:?}"
    );
}

/// A donut about `z` (radii 2 and 0.5), its tube one face: a full circle
/// revolved. Its tube's seam is at the angle `tube` round the tube, from
/// the outside of the ring, and its seam about the axis at the angle
/// `turn` from `+x`: the solid is one, wherever they are.
fn donut_at(turn: f64, tube: f64) -> AtRestBody<f64> {
    use core::f64::consts::{FRAC_PI_2, TAU};
    let centre = Point2::new(2.0, 0.0);
    let circle = RawLoop::new([(
        centre + Vec2::new(tube.cos(), tube.sin()) * 0.5,
        Segment::Arc(Arc2 {
            centre,
            radius: 0.5,
            sweep: TAU,
        }),
    )]);
    let section = Profile::new(SketchPlane::xy(), vec![circle])
        .validate(tol())
        .unwrap();
    let about_y = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let ring = sweep::revolve(&section, about_y, Revolution::Full, tol()).unwrap();
    let up =
        RigidMotion::rotation_about_normalized_axis(Point3::origin(), Vec3::unit_x(), FRAC_PI_2)
            .unwrap();
    let round = RigidMotion::rotation_about_normalized_axis(Point3::origin(), Vec3::unit_z(), turn)
        .unwrap();
    let upright = topo::transform_rigid(&ring.body, &up).unwrap();
    finished(
        "a donut",
        topo::transform_rigid(&upright, &round).unwrap(),
        tol(),
    )
}

/// The donut with a notch cut from its top over `x < 0`, `y > 0`.
fn notched(donut: &AtRestBody<f64>) -> AtRestBody<f64> {
    less(donut, &block((-4.0, 0.0), (0.0, 4.0), (0.4, 2.0)))
}

/// The wall of `a` against the wall of `b` that it faces, each its only
/// one.
fn facing(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Result<ChartOverlap, ChartRegionError> {
    let [(of_a, wall_a), (of_b, wall_b)] = [a, b].map(|of| (of, walls(of)[0]));
    glued_pair_overlap(
        of_a,
        wall_a,
        of_b,
        wall_b,
        CarrierPremise::Decided(topo::Facing::Opposite),
        Band::linear(tol()).unwrap(),
    )
}

/// **A true record of a pad on a donut is read and kept.** The donut has a
/// notch cut from its top, and the pad, a block less the donut, stands on
/// its top over the quadrant beside it. The two are drawn more than a
/// period apart round the tube, and share an area on the copy a period
/// over.
///
/// Red if the seam gate does not ask that channel: the pair reads `Empty`,
/// and the finish refuses the record as a contact that is not there. Red
/// too if the pair is refused for its seam, which leaves the record unread.
#[test]
fn a_true_record_of_a_pad_on_a_notched_donut_is_read_and_kept() {
    let whole = donut_at(0.0, 0.0);
    let notched = notched(&whole);
    let pad = less(&block((-4.0, 0.0), (-4.0, 0.0), (0.3, 0.8)), &whole);
    assert_eq!(facing(&notched, &pad), Ok(ChartOverlap::PositiveArea));
    let mut both: Body<f64> = (*notched).clone();
    topo::graft_disjoint(&mut both, &pad).unwrap();
    let [tube, hollow] = walls(&both)[..] else {
        panic!("the donut's tube and the pad's hollow");
    };
    let contact = Contact::new(&both, Cell::Face(tube), Cell::Face(hollow)).unwrap();
    let record = ContactRecords::from_iter(vec![Cited::new(contact, Cites::decided(0))]);
    let finished = topo::finish(Built::of(both).recording(record), tol());
    assert!(finished.is_ok(), "{:?}", finished.err());
}

/// A wedge over the azimuths `from` to `from + π/2` about `z`, over `z`:
/// the quadrant `x > 0`, `y > 0` turned. Its sides are planes through the
/// axis, which cut a donut about `z` in circles of its tube.
fn wedge(from: f64, z: Span) -> AtRestBody<f64> {
    let quadrant = brick::<f64>((0.0, 4.0), (0.0, 4.0), z, tol());
    let turn = RigidMotion::rotation_about_normalized_axis(Point3::origin(), Vec3::unit_z(), from)
        .unwrap();
    finished(
        "a wedge",
        topo::transform_rigid(&quadrant, &turn).unwrap(),
        tol(),
    )
}

/// The donut with its top cut away over `x < 0`, the azimuths `π/2` to
/// `3π/2`, above `z = 0.4`.
fn cut_over_half(donut: &AtRestBody<f64>) -> AtRestBody<f64> {
    less(donut, &block((-4.0, 0.0), (-4.0, 4.0), (0.4, 2.0)))
}

/// The pads on [`cut_over_half`]'s donut, each a wedge less the donut,
/// with whether its hollow shares an area with the cut tube: over the
/// whole tube, apart from the cut; astride the cut's side; and inside the
/// cut, clear of its floor and of its sides. No two boundaries share a
/// run, so each pair has an answer to give.
fn pads() -> [(&'static str, f64, Span, bool); 3] {
    use core::f64::consts::FRAC_PI_4;
    [
        ("on the tube", -FRAC_PI_4, (0.3, 0.8), true),
        ("astride the cut's side", FRAC_PI_4, (0.3, 0.8), true),
        ("in the cut", 3.0 * FRAC_PI_4, (0.42, 0.8), false),
    ]
}

/// The seams of a donut at `n` angles about its axis, each with `n` round
/// its tube, none of them on a side of a cut or a pad.
fn seams(n: u32) -> impl Iterator<Item = (f64, f64)> {
    use core::f64::consts::TAU;
    let angles = move || (0..n).map(move |i| f64::from(i) * TAU / f64::from(n) + 0.1);
    angles().flat_map(move |turn| angles().map(move |tube| (turn, tube)))
}

/// What a pair's reading says against what the pair is: right, wrong, or
/// a refusal, which is never wrong.
#[derive(Default)]
struct Tally {
    answered: usize,
    wrong: Vec<String>,
    refused: std::collections::BTreeMap<String, usize>,
}

impl Tally {
    /// `read` of a pair of the kind `kind`, posed as `pose`.
    fn read(
        &mut self,
        read: Result<ChartOverlap, ChartRegionError>,
        shares: bool,
        (kind, pose): (&str, &str),
    ) {
        let right = match read {
            Ok(ChartOverlap::PositiveArea) => shares,
            Ok(ChartOverlap::Empty) => !shares,
            Err(ref why) => {
                let said = format!("{why:?}");
                let why = said.split([' ', '(', '{']).next().unwrap_or_default();
                *self.refused.entry(format!("{kind}: {why}")).or_default() += 1;
                return;
            }
        };
        self.answered += 1;
        if !right {
            self.wrong
                .push(format!("{kind}, {pose}: {read:?}, where shares = {shares}"));
        }
    }
}

/// **A pad on a donut cut over half its top answers right, wherever its
/// seams are.** One pose: the tube's seam beneath each pad, and the seam
/// about the axis through the pad on the tube. Red where a copy that
/// shares an area is not read, or where one is read that is no copy.
#[test]
fn a_pad_on_a_donut_cut_over_half_its_top_answers_right() {
    use core::f64::consts::FRAC_PI_2;
    let whole = donut_at(0.0, FRAC_PI_2);
    let cut = cut_over_half(&whole);
    for (name, from, z, shares) in pads() {
        let want = if shares {
            ChartOverlap::PositiveArea
        } else {
            ChartOverlap::Empty
        };
        assert_eq!(
            facing(&cut, &less(&wedge(from, z), &whole)),
            Ok(want),
            "{name}"
        );
    }
}

/// **Every pose of a pad on a cut donut answers right.** The donut's two
/// seams turned to twelve angles each, against each pad of [`pads`]: 432
/// poses, each pair's answer known by construction. Red where any answers
/// wrong, or fewer than 270 answer: the 162 that refuse are the poses where
/// neither seam meets the cut, `work/charttail/a-face-with-a-hole-is-read-by-the-holes-area-alone-and-refuses-a-pad-in-or-beside-it.md`.
#[test]
fn every_pose_of_a_pad_on_a_cut_donut_answers_right() {
    let mut tally = Tally::default();
    for (turn, tube) in seams(12) {
        let whole = donut_at(turn, tube);
        let cut = cut_over_half(&whole);
        for (name, from, z, shares) in pads() {
            let read = facing(&cut, &less(&wedge(from, z), &whole));
            tally.read(read, shares, (name, &format!("turn {turn}, tube {tube}")));
        }
    }
    println!(
        "answered {} of 432; refused {:?}",
        tally.answered, tally.refused
    );
    assert!(tally.wrong.is_empty(), "{:#?}", tally.wrong);
    assert!(
        tally.answered >= 270,
        "answered {} of 432; refused {:?}",
        tally.answered,
        tally.refused
    );
}

/// **A pad whose side lies on a donut's seam about its axis shares an area
/// with the tube.** The donut's seams are at their default angles, and the
/// pad is the quadrant from the seam, less the donut, on the tube's top: the
/// pad's hollow has a side on the seam, where the tube, one face a whole
/// period round, has no boundary. The tube is read as the slab it is
/// against the hollow. Red where the hollow's side is read against the
/// tube's seam sides, as a touch.
#[test]
fn a_quadrant_pad_from_a_donuts_seam_shares_an_area_with_its_tube() {
    let whole = donut_at(0.0, 0.0);
    let pad = less(&wedge(0.0, (0.3, 0.8)), &whole);
    assert_eq!(facing(&whole, &pad), Ok(ChartOverlap::PositiveArea));
}

/// **Every pose of a quadrant pad from a donut's seam answers right.** The
/// seam about the axis turned to twelve angles, the tube's to three, and
/// against each the quadrants from that seam and to it: 72 pairs, each
/// sharing an area, and each answering so. Red where any pair refuses or
/// answers `Empty`.
#[test]
fn every_pose_of_a_quadrant_pad_from_a_donuts_seam_answers_right() {
    use core::f64::consts::{FRAC_PI_2, PI, TAU};
    let mut tally = Tally::default();
    for i in 0..12 {
        let turn = f64::from(i) * TAU / 12.0;
        for tube in [0.0, FRAC_PI_2, PI] {
            let whole = donut_at(turn, tube);
            for from in [turn, turn - FRAC_PI_2] {
                let pad = less(&wedge(from, (0.3, 0.8)), &whole);
                let pose = format!("turn {turn}, tube {tube}, from {from}");
                tally.read(facing(&whole, &pad), true, ("a quadrant pad", &pose));
            }
        }
    }
    println!(
        "pairs answered {} of 72; refused {:?}",
        tally.answered, tally.refused
    );
    assert!(tally.wrong.is_empty(), "{:#?}", tally.wrong);
    assert_eq!(
        tally.answered, 72,
        "pairs answered {}; refused {:?}",
        tally.answered, tally.refused
    );
}

/// A groove for [`donut_at`]'s donut: a block below `z = top`, less the
/// donut, its walls on the donut's own surface.
fn groove(donut: &AtRestBody<f64>, top: f64) -> AtRestBody<f64> {
    less(&block((-3.0, 3.0), (-3.0, 3.0), (-1.0, top)), donut)
}

/// The donut's tube against each wall of its groove, each pair sharing an
/// area.
fn in_its_groove(
    donut: &AtRestBody<f64>,
    groove: &AtRestBody<f64>,
) -> Vec<Result<ChartOverlap, ChartRegionError>> {
    let [tube] = walls(donut)[..] else {
        panic!("the donut's tube is one face");
    };
    walls(groove)
        .into_iter()
        .map(|wall| {
            glued_pair_overlap(
                donut,
                tube,
                groove,
                wall,
                CarrierPremise::Decided(topo::Facing::Opposite),
                Band::linear(tol()).unwrap(),
            )
        })
        .collect()
}

/// **A ring at rest in its groove shares an area with it.** The tube is
/// drawn as one period of each channel, from its seams, and the groove's
/// wall as one period round the axis, on the same seam about it: the two
/// share their sides on that seam in the chart, and are read as bands round
/// the axis, which overlap round the tube. Red where the seam gate refuses
/// the pair, or the shared seam sides are read as a touch.
#[test]
fn a_ring_in_its_groove_shares_an_area_with_it() {
    let donut = donut_at(1.0, 2.0);
    let read = in_its_groove(&donut, &groove(&donut, 0.2));
    assert_eq!(read, [Ok(ChartOverlap::PositiveArea)]);
}

/// **Every pose of a ring in its groove answers right.** The ring's two
/// seams turned to twelve angles each, in grooves of three depths: 432
/// poses, each pair sharing an area, and each answering so. Red where any
/// pair answers `Empty`, or refuses.
#[test]
fn every_pose_of_a_ring_in_its_groove_answers_right() {
    let mut tally = Tally::default();
    for (turn, tube) in seams(12) {
        let donut = donut_at(turn, tube);
        for top in [-0.2, 0.0, 0.2] {
            let read = in_its_groove(&donut, &groove(&donut, top));
            assert_eq!(read.len(), 1, "a groove has one wall");
            for r in read {
                tally.read(
                    r,
                    true,
                    (
                        "a groove's wall",
                        &format!("turn {turn}, tube {tube}, top {top}"),
                    ),
                );
            }
        }
    }
    println!(
        "pairs answered {} of 432; refused {:?}",
        tally.answered, tally.refused
    );
    assert!(tally.wrong.is_empty(), "{:#?}", tally.wrong);
    assert_eq!(
        tally.answered, 432,
        "pairs answered {}; refused {:?}",
        tally.answered, tally.refused
    );
}
