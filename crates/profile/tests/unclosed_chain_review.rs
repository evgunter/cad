//! **An outline grown one step at a time, against the outline finished**:
//! random chains over the lattice's verbs, each prefix's drawing
//! ([`profile::path::prefix::drawable_prefix`]) held to the finished
//! loop's own record.
#![allow(clippy::expect_used, clippy::panic, clippy::print_stderr)]

use geom_core::{Arc2, ArcSweep, Point2, Tol};
use profile::path::prefix::{Curved, Prefix, drawable_prefix};
use profile::path::program::{replay_open_recording, replay_recording};
use profile::structure::{Piece, PieceRole};
use profile::{
    ArcData, ArcSide, DirectedTarget, Direction, ReplayErrorKind, Step, Target, TipState,
};

/// How many seeds each random row walks.
const SEEDS: u64 = 400;

/// A small deterministic generator, so a failure names its seed.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    #[allow(clippy::cast_precision_loss)]
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    /// Half the time on a coarse grid, so exact fits turn up.
    #[allow(clippy::cast_precision_loss)]
    fn coord(&mut self) -> f64 {
        if self.below(2) == 0 {
            self.below(13) as f64 - 6.0
        } else {
            self.range(-6.0, 6.0)
        }
    }
    fn point(&mut self) -> Point2<f64> {
        Point2::new(self.coord(), self.coord())
    }
    fn radius(&mut self) -> f64 {
        [0.1, 0.25, 0.5, 1.0, 2.0][self.below(5)]
    }
    fn side(&mut self) -> ArcSide {
        if self.below(2) == 0 {
            ArcSide::Left
        } else {
            ArcSide::Right
        }
    }
    fn winding(&mut self) -> ArcSweep {
        if self.below(2) == 0 {
            ArcSweep::Ccw
        } else {
            ArcSweep::Cw
        }
    }
    #[allow(clippy::cast_precision_loss)]
    fn heading(&mut self) -> Step<f64> {
        match self.below(3) {
            0 => Step::Angle(self.below(8) as f64 * core::f64::consts::FRAC_PI_4),
            1 => Step::Angle(self.range(-3.1, 3.1)),
            _ => Step::Toward {
                dx: self.below(5) as f64 - 2.0,
                dy: self.below(5) as f64 - 2.0,
            },
        }
    }
    fn target(&mut self) -> Target<f64> {
        match self.below(6) {
            0 => Target::Start,
            _ => Target::Point(self.point()),
        }
    }
    fn directed(&mut self) -> DirectedTarget<f64> {
        let dir = match self.heading() {
            Step::Toward { dx, dy } => Direction::Toward { dx, dy },
            Step::Angle(theta) => Direction::Angle(theta),
            other => unreachable!("a heading: {other:?}"),
        };
        match self.target() {
            Target::Point(p) => DirectedTarget::Point { p, dir },
            Target::Start => DirectedTarget::Start { dir },
            Target::StartArriving => DirectedTarget::StartArriving,
        }
    }
    /// An arc through `target`, centred on a grid where one is asked.
    fn arc(&mut self, target: Target<f64>, start: Point2<f64>) -> ArcData<f64> {
        match self.below(3) {
            0 => ArcData::Bulge {
                target,
                b: self.range(-0.9, 0.9),
            },
            1 => ArcData::Via {
                q: self.point(),
                target,
            },
            _ => {
                let c = match target {
                    // Equidistant from the tip and its mirror.
                    Target::Point(p) => Point2::new((start.x + p.x) / 2.0, (start.y + p.y) / 2.0),
                    _ => self.point(),
                };
                ArcData::Center {
                    c,
                    winding: self.winding(),
                    target,
                }
            }
        }
    }
    fn free_arc(&mut self) -> ArcData<f64> {
        let (r, side) = (self.range(0.5, 4.0), self.side());
        if self.below(2) == 0 {
            ArcData::Sweep {
                r,
                side,
                angle: self.range(0.2, 2.5),
            }
        } else {
            ArcData::ArcLen {
                r,
                side,
                len: self.range(0.2, 4.0),
            }
        }
    }
    fn arrival(&mut self) -> ArcData<f64> {
        match self.below(3) {
            0 => ArcData::Radius {
                r: self.range(1.0, 5.0),
                side: self.side(),
            },
            1 => ArcData::Via {
                q: self.point(),
                target: self.target(),
            },
            _ => ArcData::Center {
                c: self.point(),
                winding: self.winding(),
                target: self.target(),
            },
        }
    }
    fn step(&mut self, state: TipState, tip: Point2<f64>) -> Step<f64> {
        let radius = self.radius();
        match state {
            TipState::Entry => match self.below(4) {
                0 => {
                    let c = self.point();
                    let p = Point2::new(c.x + 2.0, c.y);
                    Step::ArcFillet {
                        spec: ArcData::Center {
                            c,
                            winding: self.winding(),
                            target: Target::Point(p),
                        },
                        radius,
                    }
                }
                _ => Step::Start(self.point()),
            },
            TipState::Open => match self.below(5) {
                0 => Step::CloseTo,
                1 | 2 => self.heading(),
                _ => Step::At(self.point()),
            },
            TipState::Angle => {
                if self.below(3) == 0 {
                    Step::FarEndTo(self.point())
                } else {
                    Step::At(self.point())
                }
            }
            TipState::RadiusArrival => {
                if self.below(2) == 0 {
                    self.heading()
                } else {
                    Step::At(self.point())
                }
            }
            TipState::RadiusArrivalDir => Step::At(self.point()),
            TipState::RadiusArrivalAt | TipState::ViaArrival | TipState::ViaArrivalStart => {
                self.heading()
            }
            TipState::PlainPoint => match self.below(6) {
                0 | 1 => Step::LineTo(self.target()),
                2 => {
                    let t = self.target();
                    Step::ArcTo(self.arc(t, tip))
                }
                3 => {
                    let t = Target::Point(self.point());
                    Step::ArcFillet {
                        spec: self.arc(t, tip),
                        radius,
                    }
                }
                _ => self.heading(),
            },
            TipState::DirectedPlain | TipState::DirectedIncoming => match self.below(9) {
                0 => Step::Line(self.range(0.3, 5.0)),
                1 => Step::ArcTo(self.free_arc()),
                2 => Step::ArcFillet {
                    spec: self.free_arc(),
                    radius,
                },
                3 => Step::ArcFilletArc {
                    spec: self.free_arc(),
                    radius,
                    spec2: self.arrival(),
                },
                4 => Step::FilletArc {
                    radius,
                    spec: self.arrival(),
                },
                5 => Step::ArcTo(ArcData::End {
                    target: self.target(),
                }),
                6 => Step::ArcOnto(self.directed()),
                _ => Step::Fillet { radius },
            },
            TipState::DirectedPoint => match self.below(12) {
                0 | 1 => Step::LineTo(self.target()),
                2 => {
                    let t = self.target();
                    Step::ArcTo(self.arc(t, tip))
                }
                3 => {
                    let t = Target::Point(self.point());
                    Step::ArcFillet {
                        spec: self.arc(t, tip),
                        radius,
                    }
                }
                4..=7 => Step::Tangent,
                8 => Step::Cusp,
                9 => Step::ArcOnto(self.directed()),
                _ => self.heading(),
            },
            TipState::Closed => panic!("closed"),
        }
    }
}

fn state_of(steps: &[Step<f64>]) -> Option<TipState> {
    match replay_recording(steps, Tol::witness()) {
        Ok(_) => Some(TipState::Closed),
        Err(e) => match e.kind {
            ReplayErrorKind::Transition { state, verb: None } => Some(state),
            _ => None,
        },
    }
}

/// A finished outline whose every prefix replays as far as it goes.
fn outline(seed: u64) -> Option<Vec<Step<f64>>> {
    let mut rng = Rng(seed);
    let mut steps: Vec<Step<f64>> = Vec::new();
    let mut state = TipState::Entry;
    for _ in 0..400 {
        let tip = drawn(&steps)
            .and_then(|p| p.drawn.vertices().last().copied())
            .unwrap_or(Point2::new(0.0, 0.0));
        let step = rng.step(state, tip);
        steps.push(step);
        match state_of(&steps) {
            Some(TipState::Closed) => return Some(steps),
            Some(next) => state = next,
            None => {
                steps.pop();
            }
        }
        if steps.len() > 24 {
            return None;
        }
    }
    None
}

/// What stops `steps` drawing whole, in words.
fn stopped(steps: &[Step<f64>]) -> Option<String> {
    let stopped = drawable_prefix(steps, steps.len(), Tol::witness()).stopped;
    stopped.map(|refused| refused.to_string())
}

fn drawn(steps: &[Step<f64>]) -> Option<Prefix> {
    drawable_prefix(steps, steps.len(), Tol::witness()).prefix
}

/// One drawn leg: its piece, its two ends and its carrier.
struct Leg {
    piece: Piece,
    from: Point2<f64>,
    to: Point2<f64>,
    arc: Option<Arc2<f64>>,
}

fn legs(p: &Prefix) -> Vec<Leg> {
    let (vertices, arcs) = (p.drawn.vertices(), p.drawn.arcs());
    let n = if p.drawn.closes() {
        vertices.len()
    } else {
        vertices.len() - 1
    };
    assert_eq!(p.structure.pieces.len(), n, "a piece per leg drawn");
    (0..n)
        .map(|k| Leg {
            piece: p.structure.pieces[k],
            from: vertices[k],
            to: vertices[(k + 1) % vertices.len()],
            arc: arcs[k].map(|curve| match curve {
                Curved::Arc(arc) => arc,
                Curved::Ellipse(e) => panic!("no chain here draws an ellipse arc: {e:?}"),
            }),
        })
        .collect()
}

fn near(a: Point2<f64>, b: Point2<f64>) -> bool {
    (a.x - b.x).hypot(a.y - b.y) < 1e-9
}

/// How `now` differs from what `was` drew, where it is not the last
/// side's far end or a seam's trim of the first side.
fn jumps(was: &[Leg], now: &[Leg], retrims_first: bool) -> Vec<String> {
    let mut out = Vec::new();
    if now.len() < was.len() {
        out.push(format!(
            "DISAPPEARED: {} legs, then {}",
            was.len(),
            now.len()
        ));
    }
    for (k, (a, b)) in was.iter().zip(now).enumerate() {
        let last = k + 1 == was.len();
        let first = k == 0 && retrims_first;
        if !first && !near(a.from, b.from) {
            out.push(format!("leg {k} START {:?} -> {:?}", a.from, b.from));
        }
        if !last && !near(a.to, b.to) {
            out.push(format!("leg {k} END {:?} -> {:?}", a.to, b.to));
        }
        if !last && a.piece != b.piece {
            out.push(format!("leg {k} OWNER {:?} -> {:?}", a.piece, b.piece));
        }
        match (a.arc, b.arc) {
            (None, None) => {
                let (d, e) = (a.to - a.from, b.to - b.from);
                let sine = (d.x * e.y - d.y * e.x) / (d.x.hypot(d.y) * e.x.hypot(e.y));
                if sine.abs() > 1e-6 || d.x * e.x + d.y * e.y < 0.0 {
                    out.push(format!("leg {k} TURNS"));
                }
            }
            (Some(a), Some(b))
                if near(a.centre, b.centre)
                    && (a.radius - b.radius).abs() < 1e-9
                    && a.sweep.signum() == b.sweep.signum() => {}
            _ => out.push(format!("leg {k} CARRIER {:?} -> {:?}", a.arc, b.arc)),
        }
    }
    out
}

#[test]
fn review_growing_an_outline_never_jumps() {
    let (mut outlines, mut prefixes, mut filleted) = (0, 0, 0);
    let mut verbs = std::collections::BTreeMap::<String, usize>::new();
    let mut unbitten = 0;
    let mut bad = std::collections::BTreeMap::<String, (usize, String)>::new();
    let mut note = |key: String, what: String| {
        let entry = bad.entry(key).or_insert((0, what));
        entry.0 += 1;
    };
    for seed in 0..SEEDS {
        let Some(steps) = outline(seed) else { continue };
        outlines += 1;
        let whole = drawn(&steps).expect("it closes");
        let finished = legs(&whole);
        for step in &steps {
            *verbs.entry(format!("{:?}", step.verb())).or_default() += 1;
        }
        filleted += usize::from(finished.iter().any(|l| l.piece.role == PieceRole::Arc));
        let mut before: Vec<Leg> = Vec::new();
        for end in 1..=steps.len() {
            prefixes += 1;
            let prefix = &steps[..end];
            let now = drawn(prefix);
            let state = state_of(prefix).expect("it replays");
            let complete = matches!(state, TipState::DirectedPoint | TipState::Closed)
                || (state == TipState::DirectedPlain && !before.is_empty());
            if complete && now.as_ref().is_none_or(|p| p.steps != end) {
                let why = replay_open_recording(prefix, Tol::witness())
                    .err()
                    .map(|e| e.to_string());
                note(
                    format!("NOT DRAWN WHOLE at {state:?}"),
                    format!("{seed}: {prefix:?}\n   {why:?}"),
                );
            }
            // Nothing is said to stop an outline that goes on to close.
            if let Some(why) = stopped(prefix) {
                note(
                    format!("SAID TO STOP at {state:?}"),
                    format!("{seed}: {prefix:?}\n   {why}"),
                );
            }
            let now = now.as_ref().map(legs).unwrap_or_default();
            let last = end == steps.len();
            for j in jumps(&before, &now, last) {
                let key: String = j
                    .split(' ')
                    .filter(|w| w.chars().all(char::is_uppercase) || w.ends_with(':'))
                    .collect();
                note(
                    format!(
                        "step-to-step {key} last={last} by {:?}",
                        steps[end - 1].verb()
                    ),
                    format!("{seed}: {j} after step {} of {steps:?}", end - 1),
                );
            }
            // Every fillet drawn is the finished one, to the bit.
            for (a, b) in now.iter().zip(&finished) {
                if a.piece.role == PieceRole::Arc
                    && a.piece == b.piece
                    && format!("{:?}{:?}{:?}", a.from, a.to, a.arc)
                        != format!("{:?}{:?}{:?}", b.from, b.to, b.arc)
                {
                    unbitten += 1;
                    note(
                        "a fillet not to the bit".into(),
                        format!("{seed}: {:?} {:?} of {steps:?}", a.arc, b.arc),
                    );
                }
            }
            for j in jumps(&now, &finished, true) {
                let key: String = j
                    .split(' ')
                    .filter(|w| w.chars().all(char::is_uppercase) || w.ends_with(':'))
                    .collect();
                note(
                    format!("against finished {key} at {state:?}"),
                    format!("{seed}: {j} after step {} of {steps:?}", end - 1),
                );
            }
            before = now;
        }
    }
    eprintln!("{outlines} outlines, {filleted} with a fillet, {prefixes} prefixes");
    eprintln!("{verbs:?} {unbitten}");
    for (key, (count, first)) in &bad {
        eprintln!("== {count} x {key}\n   {first}");
    }
    assert!(
        outlines > 60 && filleted > 40,
        "the generator reaches outlines"
    );
    assert!(bad.is_empty(), "{} kinds of jump", bad.len());
}

/// **Where a chain that has not refused draws less than it has written**:
/// every random walk, finished or not. Each such prefix is one whose own
/// check refuses it as a path, and that refusal is what is said to stop
/// it.
#[test]
fn review_what_a_live_chain_does_not_draw() {
    let mut short = std::collections::BTreeMap::<String, (usize, String)>::new();
    for seed in 0..SEEDS {
        let mut rng = Rng(seed ^ 0xabcd_ef01);
        let mut steps: Vec<Step<f64>> = Vec::new();
        let mut state = TipState::Entry;
        for _ in 0..60 {
            let tip = drawn(&steps)
                .and_then(|p| p.drawn.vertices().last().copied())
                .unwrap_or(Point2::new(0.0, 0.0));
            steps.push(rng.step(state, tip));
            match state_of(&steps) {
                Some(TipState::Closed) | None => {
                    steps.pop();
                    continue;
                }
                Some(next) => state = next,
            }
            if state == TipState::DirectedPoint
                && let Err(e) = replay_open_recording(&steps, Tol::witness())
            {
                let said = e.to_string();
                assert!(stopped(&steps).is_some(), "{seed}: {steps:?}: {said}");
                let key: String = said
                    .chars()
                    .filter(|c| !c.is_ascii_digit())
                    .take(70)
                    .collect();
                let drew = drawn(&steps).map_or(0, |p| p.steps);
                let entry = short
                    .entry(key)
                    .or_insert((0, format!("{seed}: draws {drew} of {steps:?}\n   {said}")));
                entry.0 += 1;
            }
        }
    }
    assert!(!short.is_empty(), "the walks reach a chain that is stopped");
    for (key, (count, first)) in &short {
        eprintln!("== {count} x {key}\n   {first}");
    }
}

/// Why `steps` stop being drawn: the kind, the step, and the words.
fn why(steps: &[Step<f64>]) -> Option<(profile::PathErrorKind, usize, String)> {
    let refused = drawable_prefix(steps, steps.len(), Tol::witness()).stopped?;
    let words = refused.to_string();
    match &refused.kind {
        ReplayErrorKind::Path(source) => Some((source.kind(), refused.raised_at(), words)),
        ReplayErrorKind::Transition { .. } => panic!("{words}"),
    }
}

/// Whether `steps` replay whole, as a loop or as a path.
fn whole(steps: &[Step<f64>]) -> bool {
    replay_recording(steps, Tol::witness()).is_ok()
        || replay_open_recording(steps, Tol::witness()).is_ok()
}

/// A short continuation of `steps` that replays whole, where a random
/// search finds one.
fn finishes(
    steps: &[Step<f64>],
    state: TipState,
    rng: &mut Rng,
    tries: usize,
) -> Option<Vec<Step<f64>>> {
    let tip = Point2::new(0.0, 0.0);
    for _ in 0..tries {
        let (mut on, mut state) = (steps.to_vec(), state);
        for _ in 0..12 {
            if on.len() > steps.len() + 5 {
                break;
            }
            on.push(rng.step(state, tip));
            match state_of(&on) {
                Some(TipState::Closed) => return Some(on),
                Some(next) => state = next,
                None => {
                    on.pop();
                    continue;
                }
            }
            if whole(&on) {
                return Some(on);
            }
        }
    }
    None
}

/// **What is said to stop a chain is true of it, and stays**: over random
/// walks, once a reason is given no later step makes the chain replay
/// whole, neither the walk's own nor one of a random search for one, and
/// neither the reason nor its step changes while steps are written past it.
///
/// Red if the respelling of a side as ended at its anchor refuses what
/// the written steps do not.
#[test]
fn review_a_reason_to_stop_is_true_and_stays() {
    let (mut stops, mut at_an_anchor) = (0, 0);
    for seed in 0..2 * SEEDS {
        let mut rng = Rng(seed ^ 0x5151_7777);
        let mut steps: Vec<Step<f64>> = Vec::new();
        let mut state = TipState::Entry;
        let mut was = None;
        for _ in 0..30 {
            if steps.len() > 14 {
                break;
            }
            let tip = drawn(&steps)
                .and_then(|p| p.drawn.vertices().last().copied())
                .unwrap_or(Point2::new(0.0, 0.0));
            steps.push(rng.step(state, tip));
            match state_of(&steps) {
                Some(TipState::Closed) => {
                    assert!(was.is_none(), "{seed}: {steps:?} closes past {was:?}");
                    break;
                }
                Some(next) => state = next,
                None => {
                    steps.pop();
                    continue;
                }
            }
            let now = why(&steps);
            if was.is_some() {
                assert_eq!(now, was, "{seed}: {steps:?}");
            }
            if let Some(said) = &now {
                stops += 1;
                at_an_anchor += usize::from(matches!(
                    state,
                    TipState::DirectedPlain | TipState::DirectedIncoming
                ));
                let found = finishes(&steps, state, &mut rng, 20);
                assert!(found.is_none(), "{seed}: {said:?}, and yet {found:?}");
            }
            was = now;
        }
    }
    assert!(stops > 60 && at_an_anchor > 5, "{stops} {at_an_anchor}");
}

/// **A side anchored anywhere past its fillet is not refused for where
/// its anchor is**, the fillet's own end and a hair past it included:
/// where the written steps are taken, nothing is said to stop them.
#[test]
fn review_an_anchor_at_its_fillets_end_stops_nothing() {
    use core::f64::consts::FRAC_PI_2;
    let start = |x, y| Step::Start(Point2::new(x, y));
    let at = |x, y| Step::At(Point2::new(x, y));
    let mut taken = 0;
    for past in [
        -0.5, -1e-7, -1e-10, 0.0, 1e-13, 1e-10, 3e-9, 1e-7, 1e-4, 2.0,
    ] {
        for heading_first in [false, true] {
            let mut steps = vec![
                start(0.0, 0.0),
                Step::Angle(0.0),
                Step::Fillet { radius: 1.0 },
                at(4.0, 1.0 + past),
                Step::Angle(FRAC_PI_2),
            ];
            if heading_first {
                steps.swap(3, 4);
            }
            if state_of(&steps).is_some() {
                taken += 1;
                assert_eq!(why(&steps), None, "{past:e}");
            }
        }
    }
    assert!(taken >= 12, "{taken}");
}
