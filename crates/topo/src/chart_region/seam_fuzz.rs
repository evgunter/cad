//! **A pair drawn across a seam is read on its copies, and answers
//! right.** Random pairs of rectangles of one wall's chart, on a cylinder,
//! a cone, a cone to its apex, a sphere zone, a ball to its poles, a torus,
//! and spline nets closed one way and both ways, each rectangle drawn on a
//! branch of its own, read by
//! [`overlap_of_uv`] at `f64` and at [`Interval`], in both orders, at ε
//! default, 1e-6 and 1e-12.
//!
//! Every corner is on a grid of a 64th of each channel, so which pairs
//! share an area is counted in whole cells, a period apart in a channel
//! that closes being one place: a pair shares an area where both channels
//! overlap by a cell or more. An area answered for a pair that shares none,
//! or `Empty` for one that shares one, is wrong; a refusal never is.
//!
//! The log counts, per wall, the pairs that share an area, those drawn
//! across a seam (that no one period-wide window holds as drawn), how many
//! of those answer, how many reading the pair as drawn would have called
//! right ([`as_drawn`]), and how many of those answer here.

test_utils::gated_to![
    "crates/topo/src/chart_region.rs",
    "crates/geom-core/src/period.rs",
];

use super::inf_arms::{closed_both_ways, closed_net, cone, sphere, torus};
use super::tests::{rect, uv};
use super::{
    ChartOverlap, ChartRegionError, FaceUv, ScaledFace, certified_arms, overlap_of_uv, pair_window,
    seam_gate, shared_area,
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
        // Any first cell, any width short of the period, and a branch of
        // its own.
        Channel::Closed(_) => {
            let width = pick(1, CELLS - 4);
            (pick(0, CELLS - 1) + CELLS * pick(-1, 2), width)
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

fn coordinate(channel: Channel, cell: i64) -> f64 {
    #[expect(clippy::cast_precision_loss, reason = "a cell count of a few hundred")]
    let cell = cell as f64;
    match channel {
        Channel::Closed(period) => cell * period / CELLS as f64,
        Channel::Open(lo, hi) => lo + cell * (hi - lo) / CELLS as f64,
    }
}

fn face_at<T: Decide>(channels: [Channel; 2], cells: [Cells; 2]) -> FaceUv<T> {
    let ends = |c: usize| {
        let (first, width) = cells[c];
        (
            coordinate(channels[c], first),
            coordinate(channels[c], first + width),
        )
    };
    let ((u0, u1), (v0, v1)) = (ends(0), ends(1));
    let drawn = uv(rect(u0, v0, u1, v1), vec![]);
    let f = |p: &Point2<f64>| Point2::new(T::from_f64(p.x), T::from_f64(p.y));
    FaceUv {
        outer: drawn.outer.iter().map(f).collect(),
        first_row: drawn.first_row,
        rings: vec![],
        sense: drawn.sense,
    }
}

/// **The pair read where it is drawn**, its seam not asked: what the
/// region door answered for a pair that fits one window, and the reading
/// a pair across a seam would have had.
// bounds: chart-region — M9-2 PR-1, carries the bound to the chart-region overlap predicate
fn as_drawn<T: Decide + Bounds>(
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
    /// Across a seam, as drawn: an area where one is shared, none where
    /// none is, and none where one is.
    drawn: [usize; 3],
    /// Of the first two, those read on the copies with the same answer.
    kept: [usize; 2],
    refused: BTreeMap<String, usize>,
    /// Refusals of pairs that share a cell, or stand a cell apart, drawn
    /// across a seam and not.
    refused_clear: [usize; 2],
}

/// One pair at one scalar and band, in both orders: the wrong answers, with
/// what each was.
// bounds: chart-region — M9-2 PR-1, carries the bound to the chart-region overlap predicate
fn read_pair<T: Decide + Bounds>(
    surface: &Surface<T>,
    (a, b): (&FaceUv<T>, &FaceUv<T>),
    (shares, clear): (bool, bool),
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
        let across = seam_gate(surface, x, y, band).is_ok_and(|(_, copies)| copies != [[0, 0]]);
        if let Err(why) = &read {
            let name = format!("{why:?}");
            let kind = name.split([' ', '(', '{']).next().unwrap_or_default();
            *tally.refused.entry(kind.to_owned()).or_default() += 1;
            tally.refused_clear[usize::from(!across)] += usize::from(clear);
        }
        if across {
            tally.across += 1;
            tally.across_sharing += usize::from(shares);
            tally.across_answered += usize::from(read.is_ok());
            let slot = match (as_drawn(surface, x, y, band), shares) {
                (Ok(ChartOverlap::PositiveArea), true) => Some(0),
                (Ok(ChartOverlap::Empty), false) => Some(1),
                (Ok(ChartOverlap::Empty), true) => Some(2),
                _ => None,
            };
            if let Some(slot) = slot {
                tally.drawn[slot] += 1;
                if slot < 2 {
                    tally.kept[slot] += usize::from(read.is_ok());
                }
            }
        }
        let wrong_answer = match read {
            Ok(ChartOverlap::PositiveArea) => !shares,
            Ok(ChartOverlap::Empty) => shares,
            Err(_) => false,
        };
        if wrong_answer {
            wrong.push(format!("{read:?} where shares = {shares}"));
        }
    }
    wrong
}

/// Red where a pair on the wall `name` answers wrong at either scalar, at
/// any ε: an area where the two share none, or none where they share one.
fn answers_right_on_its_copies(name: &str) {
    let mut r = fuzz::start(&format!("chart_region::seam_copies::{name}"));
    let tol = Tol::witness();
    let bands = [tol.eps(), 1e-6, 1e-12].map(|eps| Band::linear_at(tol, eps).unwrap());
    let (surface, channels) = wall(name);
    let enclosed: Surface<Interval> = surface.fixture_at(geom_core::lift::Embed);
    let mut wrong = vec![];
    let mut tally = Tally::default();
    for _ in 0..fuzz::scaled(4) {
        let a = channels.map(|c| draw(&mut r, c));
        let b = channels.map(|c| draw(&mut r, c));
        let shares = (0..2).all(|c| shared_cells(channels[c], a[c], b[c]) > 0);
        let apart = (0..2).any(|c| gap_cells(channels[c], a[c], b[c]) > 0);
        let truth = (shares, shares || apart);
        let (fa, fb) = (face_at::<f64>(channels, a), face_at::<f64>(channels, b));
        let (ia, ib) = (
            face_at::<Interval>(channels, a),
            face_at::<Interval>(channels, b),
        );
        for band in bands {
            let pair = format!("{name}, A {a:?}, B {b:?}, ε {}", band.zero());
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
         as drawn, {} areas and {} apart right ({:?} of them answered here), {} apart wrong; \
         refused {:?}, of them sharing a cell or a cell apart {:?} (across a seam, not)",
        tally.readings,
        tally.sharing,
        tally.across,
        tally.across_sharing,
        tally.across_answered,
        tally.drawn[0],
        tally.drawn[1],
        tally.kept,
        tally.drawn[2],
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
