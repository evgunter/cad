//! **A pair drawn across a seam is read on its copies, and answers
//! right.** Random pairs of rectangles of one wall's chart, on a cylinder,
//! a cone, a cone to its apex, a sphere zone, a ball to its poles, a torus,
//! and spline nets closed one way and both ways, each rectangle drawn on a
//! branch of its own, read by
//! [`overlap_of_uv`] at `f64` and at [`Interval`], in both orders, at ε
//! default, 1e-6 and 1e-12.
//!
//! Every corner is on a grid of a 64th of each channel, or a hair off it,
//! so which pairs share an area is counted in whole cells, a period apart
//! in a channel that closes being one place: a pair shares an area where
//! both channels overlap by a cell or more, and is apart where one channel
//! has a cell or more between them. The rest touch, or overlap or stand
//! apart by hairs. A hair is under a third of ε at the chart's greatest arm,
//! so the two together are under ε, and a pair that touches by them is read
//! as one that touches exactly. A rectangle is any width up to the period.
//! One in five is the whole wall, half of those drawn from a whole period,
//! so that two walls share their sides along the channel; and one in five
//! is narrower and drawn from a whole period or to one, so that its side
//! lies on such a wall's seam.
//!
//! An area answered for a pair that shares none, or `Empty` for one that is
//! not apart, is wrong; a refusal never is. Of the pairs drawn across a seam
//! (that no one period-wide window holds as drawn), every one that reading
//! the pair as drawn ([`as_drawn`]) answers right, an area or apart, answers
//! here too.

test_utils::gated_to![
    "crates/topo/src/chart_region.rs",
    "crates/geom-core/src/period.rs",
];

use super::inf_arms::{closed_both_ways, closed_net, cone, sphere, torus};
use super::tests::{rect, uv};
use super::{
    ChartOverlap, ChartRegionError, FaceUv, ScaledFace, certified_arms, overlap_of_uv, pair_window,
    seam_gate, shared_area, window_of,
};
use crate::body::Body;
use crate::entity::FaceKey;
use geom::Surface;
use geom_core::{Band, Bounds, Decide, Interval, Point2, Point3, Tol, Vec3};
use std::collections::BTreeMap;
use test_utils::fuzz::{self, Rng};

/// Cells per channel.
const CELLS: i64 = 64;

/// One channel of a wall's chart: closed with its period, or open over
/// a domain.
#[derive(Clone, Copy)]
enum Channel {
    Closed(f64),
    Open(f64, f64),
}

/// A rectangle's cells in one channel: its first and its width, the
/// first counted from the domain's start, or from zero on the branch
/// drawn.
type Cells = (i64, i64);

/// Which way each end of a rectangle's span in one channel is moved off
/// the grid by a hair: back, not, or on.
type Hairs = (i8, i8);

fn wall(name: &str) -> (Surface<f64>, [Channel; 2]) {
    let tau = core::f64::consts::TAU;
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    match name {
        "cylinder" => (
            Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(2.0, Tol::witness()),
            },
            [Channel::Closed(tau), Channel::Open(0.0, 4.0)],
        ),
        "cone" => (cone(0.5), [Channel::Closed(tau), Channel::Open(0.5, 3.5)]),
        "sphere zone" => (
            sphere(2.0),
            [Channel::Closed(tau), Channel::Open(-1.2, 1.2)],
        ),
        "ball" => {
            let pole = core::f64::consts::FRAC_PI_2;
            (
                sphere(2.0),
                [Channel::Closed(tau), Channel::Open(-pole, pole)],
            )
        }
        "cone to its apex" => (cone(0.5), [Channel::Closed(tau), Channel::Open(0.0, 3.0)]),
        "torus" => (
            torus(3.0, 1.0),
            [Channel::Closed(tau), Channel::Closed(tau)],
        ),
        "net closed in u" => (
            closed_net(true),
            [Channel::Closed(1.0), Channel::Open(0.0, 1.0)],
        ),
        "net closed both ways" => (
            closed_both_ways(),
            [Channel::Closed(1.0), Channel::Closed(1.0)],
        ),
        _ => panic!("no wall {name}"),
    }
}

fn draw(r: &mut Rng, channel: Channel) -> Cells {
    let mut pick = |lo: i64, hi: i64| {
        let span = u64::try_from(hi - lo + 1).unwrap();
        lo + i64::try_from(r.next_u64() % span).unwrap()
    };
    match channel {
        // A whole wall one time in five, its seam on a whole period one
        // wall in two, where two walls share their sides along the
        // channel; one time in five narrower, from a whole period or to
        // one, where its side lies on such a wall's seam. Otherwise any
        // first cell and any width up to the period. Each on a branch of
        // its own.
        Channel::Closed(_) => {
            let branch = CELLS * pick(-1, 2);
            match pick(0, 9) {
                0 => (branch, CELLS),
                1 => (pick(0, CELLS - 1) + branch, CELLS),
                2 => (branch, pick(1, CELLS - 1)),
                3 => {
                    let width = pick(1, CELLS - 1);
                    (branch + CELLS - width, width)
                }
                _ => (pick(0, CELLS - 1) + branch, pick(1, CELLS)),
            }
        }
        Channel::Open(..) => {
            let first = pick(0, CELLS - 2);
            (first, pick(1, CELLS - first))
        }
    }
}

/// The cells two rectangles' spans share in one channel, a period apart
/// being one place where the channel closes.
fn shared_cells(channel: Channel, (a, wa): Cells, (b, wb): Cells) -> i64 {
    let along = |shift: i64| (a + wa).min(b + wb + shift) - a.max(b + shift);
    match channel {
        Channel::Closed(_) => (-4..=4).map(|k| along(k * CELLS).max(0)).sum(),
        Channel::Open(..) => along(0).max(0),
    }
}

/// The cells between two rectangles' spans in one channel, zero where they
/// meet, the nearest copy taken where the channel closes.
fn gap_cells(channel: Channel, (a, wa): Cells, (b, wb): Cells) -> i64 {
    let gap = |shift: i64| (b + shift - (a + wa)).max(a - (b + wb + shift)).max(0);
    match channel {
        Channel::Closed(_) => (-4..=4).map(|k| gap(k * CELLS)).min().unwrap_or(0),
        Channel::Open(..) => gap(0),
    }
}

fn hairs(r: &mut Rng) -> Hairs {
    let mut way = || match r.below(4) {
        0 => -1,
        1 => 1,
        _ => 0,
    };
    (way(), way())
}

fn coordinate(channel: Channel, cell: i64) -> f64 {
    #[expect(clippy::cast_precision_loss, reason = "a cell count of a few hundred")]
    let cell = cell as f64;
    match channel {
        Channel::Closed(period) => cell * period / CELLS as f64,
        Channel::Open(lo, hi) => lo + cell * (hi - lo) / CELLS as f64,
    }
}

/// The rectangle on `cells`, each end moved by its hair, a `hair` long in
/// each channel's chart units. An end on an open channel's domain end stays
/// there.
fn face_at<T: Decide>(
    channels: [Channel; 2],
    cells: [Cells; 2],
    hairs: [Hairs; 2],
    hair: [f64; 2],
) -> FaceUv<T> {
    let ends = |c: usize| {
        let (first, width) = cells[c];
        let at = |cell: i64, way: i8| {
            let edge = match channels[c] {
                Channel::Closed(_) => false,
                Channel::Open(..) => cell == 0 || cell == CELLS,
            };
            let off = if edge { 0.0 } else { f64::from(way) * hair[c] };
            coordinate(channels[c], cell) + off
        };
        (at(first, hairs[c].0), at(first + width, hairs[c].1))
    };
    let ((u0, u1), (v0, v1)) = (ends(0), ends(1));
    let drawn = uv(rect(u0, v0, u1, v1), vec![]);
    let f = |p: &Point2<f64>| Point2::new(T::from_f64(p.x), T::from_f64(p.y));
    FaceUv {
        outer: geom_brep::outline::Outline::straight(drawn.outer.corners().iter().map(f).collect()),
        first_row: drawn.first_row,
        rings: vec![],
        sense: drawn.sense,
    }
}

/// **The pair read where it is drawn**, its seam not asked: what the
/// region door answered for a pair that fits one window, and the reading
/// a pair across a seam would have had.
// bounds: chart-region — M9-2 PR-1, carries the bound to the chart-region overlap predicate
fn as_drawn<T: geom_brep::ScalarLanes + Bounds>(
    surface: &Surface<T>,
    a: &FaceUv<T>,
    b: &FaceUv<T>,
    band: Band,
) -> Result<ChartOverlap, ChartRegionError> {
    let window = pair_window(a, b).unwrap();
    let arms = certified_arms(surface, window.v_min, window.v_max, band)?;
    let (sides, _) = seam_gate(surface, a, b, band)?;
    let a = ScaledFace::build(FaceKey::default(), a, arms, sides, band)?;
    let b = ScaledFace::build(FaceKey::default(), b, arms, sides, band)?;
    shared_area(&a, &b, false, None, band)
}

#[derive(Default)]
struct Tally {
    readings: usize,
    sharing: usize,
    across: usize,
    across_sharing: usize,
    across_answered: usize,
    /// Readings of two whole walls of one channel that closes, and of them
    /// those answered.
    walls: [usize; 2],
    /// Readings of a whole wall drawn from a whole period against a
    /// narrower face with a side on that seam, and of them those answered.
    on_a_seam: [usize; 2],
    /// Across a seam, as drawn: an area where one is shared, and none where
    /// the two are apart.
    drawn: [usize; 2],
    /// Of the first two, those read on the copies with the same answer.
    kept: [usize; 2],
    refused: BTreeMap<String, usize>,
    /// Refusals of pairs that share a cell, or stand a cell apart, drawn
    /// across a seam and not.
    refused_clear: [usize; 2],
}

/// One pair at one scalar and band, in both orders: the wrong answers, with
/// what each was, and the readings across a seam that as drawn answer right
/// and here do not.
// bounds: chart-region — M9-2 PR-1, carries the bound to the chart-region overlap predicate
fn read_pair<T: geom_brep::ScalarLanes + Bounds>(
    surface: &Surface<T>,
    (a, b): (&FaceUv<T>, &FaceUv<T>),
    (shares, apart, across, walls, on_a_seam): (bool, bool, bool, bool, bool),
    band: Band,
    tally: &mut Tally,
) -> Vec<String> {
    let (body_a, body_b) = (Body::<T>::new(), Body::<T>::new());
    let mut wrong = vec![];
    for (x, y) in [(a, b), (b, a)] {
        let key = FaceKey::default();
        let read = overlap_of_uv(&body_a, key, &body_b, key, surface, x, y, None, band);
        tally.readings += 1;
        tally.sharing += usize::from(shares);
        if walls {
            tally.walls[0] += 1;
            tally.walls[1] += usize::from(read.is_ok());
        }
        if on_a_seam {
            tally.on_a_seam[0] += 1;
            tally.on_a_seam[1] += usize::from(read.is_ok());
        }
        if let Err(why) = &read {
            let name = format!("{why:?}");
            let kind = name.split([' ', '(', '{']).next().unwrap_or_default();
            *tally.refused.entry(kind.to_owned()).or_default() += 1;
            tally.refused_clear[usize::from(!across)] += usize::from(shares || apart);
        }
        if across {
            tally.across += 1;
            tally.across_sharing += usize::from(shares);
            tally.across_answered += usize::from(read.is_ok());
            let slot = match as_drawn(surface, x, y, band) {
                Ok(ChartOverlap::PositiveArea) if shares => Some(0),
                Ok(ChartOverlap::Empty) if apart => Some(1),
                _ => None,
            };
            if let Some(slot) = slot {
                tally.drawn[slot] += 1;
                tally.kept[slot] += usize::from(read.is_ok());
                if read.is_err() {
                    wrong.push(format!("{read:?}, where as drawn it answers right"));
                }
            }
        }
        let wrong_answer = match read {
            Ok(ChartOverlap::PositiveArea) => !shares,
            Ok(ChartOverlap::Empty) => !apart,
            Err(_) => false,
        };
        if wrong_answer {
            wrong.push(format!("{read:?} where shares = {shares}, apart = {apart}"));
        }
    }
    wrong
}

/// The greatest arm in each channel over every branch drawn.
fn greatest_arms(surface: &Surface<f64>, channels: [Channel; 2]) -> [f64; 2] {
    let reach = |c: usize, cell: i64| match channels[c] {
        Channel::Closed(_) => coordinate(channels[c], cell),
        Channel::Open(..) => coordinate(channels[c], cell.clamp(0, CELLS)),
    };
    let corners = [
        Point2::new(reach(0, -CELLS), reach(1, -CELLS)),
        Point2::new(reach(0, 4 * CELLS), reach(1, 4 * CELLS)),
    ];
    let (arm_u, arm_v) = geom_brep::chart_sup_arms_at(surface, &window_of(corners.iter()).unwrap());
    [arm_u.get(), arm_v.get()]
}

/// Red where a pair on the wall `name` answers wrong at either scalar, at
/// any ε: an area where the two share none, or none where they touch or
/// share one; or where a pair across a seam that as drawn answers right
/// does not answer.
fn answers_right_on_its_copies(name: &str) {
    let mut r = fuzz::start(&format!("chart_region::seam_copies::{name}"));
    let tol = Tol::witness();
    let bands = [tol.eps(), 1e-6, 1e-12].map(|eps| Band::linear_at(tol, eps).unwrap());
    let (surface, channels) = wall(name);
    let enclosed: Surface<Interval> = surface.fixture_at(geom_core::lift::Embed);
    let arms = greatest_arms(&surface, channels);
    let mut wrong = vec![];
    let mut tally = Tally::default();
    for _ in 0..fuzz::scaled(4) {
        let a = channels.map(|c| draw(&mut r, c));
        let b = channels.map(|c| draw(&mut r, c));
        let (hairs_a, hairs_b) = ([0; 2].map(|_| hairs(&mut r)), [0; 2].map(|_| hairs(&mut r)));
        let shares = (0..2).all(|c| shared_cells(channels[c], a[c], b[c]) > 0);
        let apart = (0..2).any(|c| gap_cells(channels[c], a[c], b[c]) > 0);
        let across = (0..2).any(|c| {
            let ((a, wa), (b, wb)) = (a[c], b[c]);
            matches!(channels[c], Channel::Closed(_)) && (a + wa).max(b + wb) - a.min(b) > CELLS
        });
        let walls = (0..2).any(|c| {
            matches!(channels[c], Channel::Closed(_)) && a[c].1 == CELLS && b[c].1 == CELLS
        });
        // A wall from a whole period, and a narrower face with a side there.
        let seamed = |(w, ww): Cells, (f, wf): Cells| {
            ww == CELLS && w % CELLS == 0 && wf < CELLS && (f % CELLS == 0 || (f + wf) % CELLS == 0)
        };
        let on_a_seam = (0..2).any(|c| {
            matches!(channels[c], Channel::Closed(_)) && (seamed(a[c], b[c]) || seamed(b[c], a[c]))
        });
        let truth = (shares, apart, across, walls, on_a_seam);
        for band in bands {
            let hair = arms.map(|arm| band.zero() / 3.5 / arm);
            let (fa, fb) = (
                face_at::<f64>(channels, a, hairs_a, hair),
                face_at::<f64>(channels, b, hairs_b, hair),
            );
            let (ia, ib) = (
                face_at::<Interval>(channels, a, hairs_a, hair),
                face_at::<Interval>(channels, b, hairs_b, hair),
            );
            let pair = format!(
                "{name}, A {a:?} {hairs_a:?}, B {b:?} {hairs_b:?}, ε {}",
                band.zero()
            );
            for said in read_pair(&surface, (&fa, &fb), truth, band, &mut tally) {
                wrong.push(format!("{pair}, f64: {said}"));
            }
            for said in read_pair(&enclosed, (&ia, &ib), truth, band, &mut tally) {
                wrong.push(format!("{pair}, Interval: {said}"));
            }
        }
    }
    println!(
        "{name}: {} readings, {} sharing; {} across a seam, {} of them sharing, {} answered; \
         as drawn, {} areas and {} apart right ({:?} of them answered here); \
         two whole walls {}, {} answered; a wall and a face on its seam {}, {} answered; \
         refused {:?}, of them sharing a cell or a cell apart {:?} (across a seam, not)",
        tally.readings,
        tally.sharing,
        tally.across,
        tally.across_sharing,
        tally.across_answered,
        tally.drawn[0],
        tally.drawn[1],
        tally.kept,
        tally.walls[0],
        tally.walls[1],
        tally.on_a_seam[0],
        tally.on_a_seam[1],
        tally.refused,
        tally.refused_clear,
    );
    assert!(wrong.is_empty(), "{} — {wrong:#?}", fuzz::replay());
}

#[test]
fn on_a_cylinder() {
    answers_right_on_its_copies("cylinder");
}

#[test]
fn on_a_cone() {
    answers_right_on_its_copies("cone");
}

#[test]
fn on_a_sphere_zone() {
    answers_right_on_its_copies("sphere zone");
}

#[test]
fn on_a_ball() {
    answers_right_on_its_copies("ball");
}

#[test]
fn on_a_cone_to_its_apex() {
    answers_right_on_its_copies("cone to its apex");
}

#[test]
fn on_a_torus() {
    answers_right_on_its_copies("torus");
}

#[test]
fn on_a_net_closed_in_u() {
    answers_right_on_its_copies("net closed in u");
}

#[test]
fn on_a_net_closed_both_ways() {
    answers_right_on_its_copies("net closed both ways");
}

/// **A pair this fuzzer found where the wall's slab refuses and the pair as
/// drawn answers**, written down: on the net closed in `u`, at an enclosure
/// and ε 1e-12, a face across the seam against a whole wall a hair over a
/// period, the two sharing an area. Read against the wall's slab, drawn
/// longer, the walk escalates `ChartRegionRead::Parallel` in one order;
/// read as drawn the pair shares an area ([`super::slab_or_drawn`]), and so
/// answers in both orders. Red where only the slab's reading is taken.
/// Found at `CAD_FUZZ_SEED=0x93836e512625291a CAD_FUZZ_EFFORT=200`.
#[test]
fn a_pair_whose_slab_escalates_on_a_net_is_read_as_drawn() {
    let (surface, channels) = wall("net closed in u");
    let enclosed: Surface<Interval> = surface.fixture_at(geom_core::lift::Embed);
    let band = Band::linear_at(Tol::witness(), 1e-12).unwrap();
    let hair = greatest_arms(&surface, channels).map(|arm| band.zero() / 3.5 / arm);
    let a = face_at::<Interval>(channels, [(33, 43), (47, 6)], [(-1, 0), (-1, 0)], hair);
    let b = face_at::<Interval>(channels, [(0, 64), (49, 11)], [(0, 1), (-1, 0)], hair);
    let (body_a, body_b) = (Body::<Interval>::new(), Body::<Interval>::new());
    let key = FaceKey::default();
    for (order, (x, y)) in [("A, B", (&a, &b)), ("B, A", (&b, &a))] {
        assert_eq!(
            overlap_of_uv(&body_a, key, &body_b, key, &enclosed, x, y, None, band),
            Ok(ChartOverlap::PositiveArea),
            "{order}"
        );
    }
}
