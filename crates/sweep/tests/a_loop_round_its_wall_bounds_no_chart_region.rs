//! **Two faces whose shared area the chart cannot read refuse, and are
//! never read apart.** A rod's wall with no seam has two loops, each
//! running round the axis, so neither closes in the unrolled chart. Where
//! its rims are stepped (a corner cut from each end), the chart points of
//! one loop, joined end to start, make a polygon of no region that still
//! has an area. A block with a matching hollow pressed on the wall shares
//! an area with it, and the door refuses the pair by the loop.
//!
//! A wall with a seam has loops that close, drawn on a branch of the
//! chart each. Two of them more than a period apart are compared where
//! they are drawn, so the door refuses that pair by the branch, in either
//! channel of a torus.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Band, Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{brick, finished, revolved_about_y};
use topo::construction::{Construct, Rechart, Redescription};
use topo::test_support::{seamless_cone_band_on, seamless_drum};
use topo::validate::CensusUnsupportedCause;
use topo::{
    AtRestBody, Body, BooleanResult, Built, CarrierPremise, Cell, ChartOverlap, ChartRegionError,
    Cited, Cites, Contact, ContactRecords, FaceKey, ValidationError, chart_region_overlap,
    glued_pair_overlap, subtract,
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
        .map(|wall| glued_pair_overlap(rod, wall, pad, hollow, CarrierPremise::Decided, band))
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

/// A ring about `y` (radii 2 and 0.5), its tube in two walls that meet at
/// the angle `split` of the tube and opposite it, in turns.
fn ring(split: f64) -> AtRestBody<f64> {
    // period: fixture — a test oracle or fixture compiled for test support
    let tau = core::f64::consts::TAU;
    let verts = [split, split + 0.5].map(|turns| {
        let (sin, cos) = (tau * turns).sin_cos();
        // The bulge of a half circle.
        (Point2::new(2.0 + 0.5 * cos, 0.5 * sin), 1.0)
    });
    let ring = revolved_about_y(verts.to_vec(), Revolution::Full, tol());
    finished("a ring", ring, tol())
}

/// **A true record of two walls of a ring in its own cavity is not called
/// stale.** The ring fills the cavity a block has for it, every wall of
/// both on one surface record, so the chart region alone reads the pair.
/// The tube's walls are split a quarter turn apart, so the two walls
/// recorded share half of each. One is drawn from the seam and the other
/// across it, more than a period of the tube's angle between them.
///
/// Red if the seam gate does not ask the tube's angle: the pair reads
/// `Empty`, and the finish refuses the record as a contact that is not
/// there.
#[test]
fn a_true_record_of_a_ring_in_its_cavity_is_unread_and_not_stale() {
    let plug = ring(0.0);
    let cavity = less(&block((-6.0, 6.0), (-4.0, 4.0), (-6.0, 6.0)), &ring(0.25));
    let mut both: Body<f64> = (*plug).clone();
    topo::graft_disjoint(&mut both, &cavity).unwrap();
    let on = walls(&both);
    let key = both.get_face(on[0]).unwrap().surface;
    let charts: Vec<_> = on[1..]
        .iter()
        .map(|&f| Rechart::shared(key, f, both.get_face(f).unwrap().sense))
        .collect();
    let specs = Redescription::keeping_curves(both.carried_redescriptions(&charts).unwrap());
    both.set_face_surfaces_describing(charts, &specs, tol())
        .unwrap();
    topo::mint_pcurves(&mut both, tol()).unwrap();

    let band = Band::linear(tol()).unwrap();
    let (mine, theirs) = on.split_at(2);
    let mut unread = 0;
    // Every wall of the plug shares half a wall with each of the cavity's.
    for (&a, &b) in mine.iter().flat_map(|a| theirs.iter().map(move |b| (a, b))) {
        let read = chart_region_overlap(&both, a, &both, b, band);
        assert_ne!(read, Ok(ChartOverlap::Empty), "{a:?} {b:?}");
        if read != Err(ChartRegionError::SeamBranch) {
            continue;
        }
        unread += 1;
        let contact = Contact::new(&both, Cell::Face(a), Cell::Face(b)).unwrap();
        let record = ContactRecords::from_iter(vec![Cited::new(contact, Cites::decided(0))]);
        let findings = topo::finish(Built::of(both.clone()).recording(record), tol()).unwrap_err();
        assert!(
            findings.iter().any(|finding| matches!(
                finding,
                ValidationError::CensusUnsupported {
                    cause: CensusUnsupportedCause::ChartRegion(ChartRegionError::SeamBranch),
                    ..
                }
            )) && !findings
                .iter()
                .any(|finding| matches!(finding, ValidationError::StaleContactDeclaration { .. })),
            "{findings:?}"
        );
    }
    assert!(unread > 0, "no pair of this pose is drawn over a period");
}
