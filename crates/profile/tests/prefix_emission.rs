//! **What a prefix has emitted** ([`profile::path::program::prefix_emission`]): per
//! piece, where it starts, its arc's centre and its straight's ray, the
//! record a read of an earlier piece resolves from (PATHS-DESIGN §1b).
//!
//! The pin it carries: no later step moves an emitted piece's start,
//! but for the one move the seam fillet's close makes, its retrim of
//! the first piece (the 2026-11-02 residue's Q3).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{coverage_corpus, tol};
use geom_core::test_support::RawEnds as _;
use geom_core::{Bounds, Interval, Point2, Tol, Vec2};
use profile::path::program::{
    Emission, PieceCarrier, PieceEmission, PrefixEmission, prefix_emission,
};
use profile::{
    ArcSide, ClosedLoop, Piece, PieceRole, ReplayStructure, Start, Step, Sweep, Target, Verb, start,
};

/// The emission at `T` of every prefix of `program`, the empty one
/// included, guided by `structure` where one is given.
fn prefixes<T: profile::ArcCarrierScalar>(
    program: &[Step<f64>],
    structure: Option<&ReplayStructure>,
) -> Vec<PrefixEmission<T>> {
    let lifted: Vec<Step<T>> = program.iter().map(|s| s.fixture_at(T::from_f64)).collect();
    (0..=lifted.len())
        .map(|k| {
            prefix_emission(&lifted[..k], structure, tol())
                .unwrap_or_else(|e| panic!("the prefix of {k} steps replays: {e}"))
        })
        .collect()
}

/// A scalar's bits: both ends of its enclosure, which for `f64` are the
/// value twice.
fn bits<T: Bounds + Copy>(x: T) -> [u64; 2] {
    [x.lo().to_bits(), x.hi().to_bits()]
}

fn point_bits<T: Bounds + Copy>(p: Point2<T>) -> [[u64; 2]; 2] {
    [bits(p.x), bits(p.y)]
}

/// A carrier's bits, its kind first.
fn carrier_bits<T: Bounds + Copy + geom_core::Real>(c: PieceCarrier<T>) -> (u8, [[u64; 2]; 2]) {
    match c {
        PieceCarrier::Straight { ray } => (0, [bits(ray.get().x), bits(ray.get().y)]),
        PieceCarrier::Arc { centre } => (1, point_bits(centre)),
        PieceCarrier::Ellipse { centre } => (2, point_bits(centre)),
    }
}

/// Which retrim a seam fillet's close does to the first piece
/// (`Core::retrim_first`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Arm {
    /// A line incoming (`fillet(r)`): the start moves along the first
    /// side's director, and its stride keeps that director.
    Along,
    /// An arc incoming (`arc_fillet`): the start is the tangency's
    /// projection off the fillet's centre, and the first side takes its
    /// stride again from its chord, so its ray may turn too.
    Chord,
}

/// The arm of the seam close at step `close`, read off the fillet verb
/// it closes.
fn retrim_arm(program: &[Step<f64>], close: usize) -> Arm {
    let opener = program[..close].iter().rev().find_map(|s| match s.verb() {
        v @ (Verb::Fillet | Verb::ArcFillet | Verb::FilletArc | Verb::ArcFilletArc) => Some(v),
        _ => None,
    });
    match opener {
        Some(Verb::Fillet) => Arm::Along,
        Some(Verb::ArcFillet) => Arm::Chord,
        other => panic!(
            "the seam close at step {close} closes a fillet the pin has no arm for: {other:?}"
        ),
    }
}

/// How far the retrimmed start may stand off the first side's old line,
/// and how far the chord arm may turn its ray (the cross product of the
/// old and new unit rays): rounding in the fillet's construction, far
/// below any length the kernel resolves.
const RETRIM_SLACK: f64 = 1e-12;

/// The magnitude an enclosure bounds: the larger of its ends'.
fn mag<T: Bounds + Copy>(x: T) -> f64 {
    x.lo().abs().max(x.hi().abs())
}

fn cross<T: geom_core::Real + Bounds + Copy>(a: Vec2<T>, b: Vec2<T>) -> f64 {
    mag(a.x * b.y - a.y * b.x)
}

/// What the pin found over one lane's prefixes of one program: how many
/// emitted pieces it held against a longer prefix, and the seam
/// retrims it met on each arm.
#[derive(Default)]
struct Held {
    pieces: usize,
    along: usize,
    chord: usize,
}

impl Held {
    fn add(&mut self, other: &Held) {
        self.pieces += other.pieces;
        self.along += other.along;
        self.chord += other.chord;
    }
}

/// **No later step moves an emitted piece's start**, over `program`'s
/// prefixes at one lane: each piece a prefix emitted is emitted by
/// every longer prefix, in the same place in the emission order, from
/// the same start, on the same carrier, to the bit. The one exception
/// is the seam fillet's close (`to(Start)`), which retrims the first
/// piece, a straight: its start moves along its line to within
/// [`RETRIM_SLACK`], and its ray stays to the bit on the
/// [`Arm::Along`] arm and turns by at most [`RETRIM_SLACK`] on the
/// [`Arm::Chord`] arm.
fn pin<T: profile::ArcCarrierScalar + Bounds>(
    what: &str,
    program: &[Step<f64>],
    lane: &[PrefixEmission<T>],
) -> Held {
    let mut held = Held::default();
    for (k, pair) in lane.windows(2).enumerate() {
        let [before, after] = pair else {
            unreachable!("windows of two")
        };
        let step = k; // the step `after` adds
        let closes_at_seam = program[step].verb() == Verb::CloseTo;
        assert!(
            after.pieces().len() >= before.pieces().len(),
            "{what} step {step}: a later prefix emits fewer pieces"
        );
        for (at, (piece, was)) in before.pieces().iter().enumerate() {
            let (named, now) = after.pieces()[at];
            assert_eq!(
                named, *piece,
                "{what} step {step}: emission {at} names another piece"
            );
            assert!(
                matches!(after.of(*piece), Emission::Emitted(_)),
                "{what} step {step}: {piece} is no longer emitted"
            );
            held.pieces += 1;
            if closes_at_seam && at == 0 {
                let arm = retrim_arm(program, step);
                let PieceCarrier::Straight { ray: old } = was.carrier else {
                    panic!("{what}: the seam fillet retrims a straight first side")
                };
                let PieceCarrier::Straight { ray: new } = now.carrier else {
                    panic!("{what}: the retrimmed first side stays straight")
                };
                let off = cross(old.get(), now.start - was.start);
                assert!(
                    off <= RETRIM_SLACK,
                    "{what} ({arm:?}): the retrim moves the first piece's start off its old line by {off:e}"
                );
                match arm {
                    Arm::Along => {
                        held.along += 1;
                        assert_eq!(
                            carrier_bits(now.carrier),
                            carrier_bits(was.carrier),
                            "{what}: the retrim along the first side's director keeps its ray"
                        );
                    }
                    Arm::Chord => {
                        held.chord += 1;
                        let tilt = cross(old.get(), new.get());
                        assert!(
                            tilt <= RETRIM_SLACK,
                            "{what}: the chord retrim turns the first piece's ray by {tilt:e}"
                        );
                    }
                }
                continue;
            }
            assert_eq!(
                point_bits(now.start),
                point_bits(was.start),
                "{what} step {step}: {piece}'s start moved"
            );
            assert_eq!(
                carrier_bits(now.carrier),
                carrier_bits(was.carrier),
                "{what} step {step}: {piece}'s carrier moved"
            );
        }
    }
    held
}

/// `at(0,0).angle(0).line(3).angle(2).arc_fillet(Sweep { r: 3.5, Left,
/// 1.9 }, 0.3).to(Start)`: a seam fillet on an arc incoming, the
/// [`Arm::Chord`] retrim, which the coverage corpus does not reach.
fn arc_incoming_seam() -> ClosedLoop<f64> {
    let w = Tol::witness();
    start(Point2::new(0.0, 0.0))
        .angle(0.0, w)
        .unwrap()
        .line(3.0, w)
        .unwrap()
        .angle(2.0, w)
        .unwrap()
        .arc_fillet(
            Sweep {
                r: 3.5,
                side: ArcSide::Left,
                angle: 1.9,
            },
            0.3,
            w,
        )
        .unwrap()
        .to(Start, w)
        .unwrap()
}

/// Whether the enclosure `enc` holds `exact`, coordinate by coordinate.
fn encloses(enc: [Interval; 2], exact: [f64; 2]) -> bool {
    enc.iter()
        .zip(exact)
        .all(|(e, x)| e.lo() <= x && x <= e.hi())
}

/// **The coverage corpus and [`arc_incoming_seam`], every prefix, at
/// `f64` and at `Interval` guided by the `f64` record.** Keyed on
/// [`Verb::ALL`]: the corpus replays every verb the table declares, so
/// every verb's emission is held to the pin; and both retrim arms are
/// reached at both lanes.
#[test]
fn no_later_step_moves_an_emitted_pieces_start() {
    let corpus = coverage_corpus();
    let missing: Vec<Verb> = Verb::ALL
        .iter()
        .copied()
        .filter(|v| {
            !corpus
                .iter()
                .any(|c| c.program.iter().any(|s| s.verb() == *v))
        })
        .collect();
    assert!(
        missing.is_empty(),
        "the corpus replays no step of {missing:?}, so the pin says nothing of them"
    );
    let rows: Vec<ClosedLoop<f64>> = corpus.into_iter().chain([arc_incoming_seam()]).collect();
    let (mut f64_held, mut interval_held) = (Held::default(), Held::default());
    let mut entries = 0;
    for (i, closed) in rows.iter().enumerate() {
        let program = &closed.program;
        let plain = prefixes::<f64>(program, None);
        let whole = plain.last().expect("the whole program is a prefix");
        assert_eq!(
            whole
                .pieces()
                .iter()
                .filter(|(p, _)| closed.structure.pieces.contains(p))
                .count(),
            closed.structure.pieces.len(),
            "row {i}: the whole program emits every piece its loop draws"
        );
        // The entry is the bound `at`: the first piece starts where the
        // entry binds the loop's start, until a seam fillet retrims it.
        for (k, prefix) in plain.iter().enumerate() {
            let (Some((first, emission)), Some(entry)) = (
                prefix.pieces().first(),
                profile::path::prefix::loop_start(&program[..k]),
            ) else {
                continue;
            };
            if program[..k].iter().any(|s| s.verb() == Verb::CloseTo) {
                continue;
            }
            entries += 1;
            assert_eq!(
                point_bits(emission.start),
                point_bits(entry),
                "row {i} prefix {k}: {first} starts off the entry's bound point"
            );
        }
        f64_held.add(&pin(&format!("row {i} at f64"), program, &plain));
        let guided = prefixes::<Interval>(program, Some(&closed.structure));
        interval_held.add(&pin(&format!("row {i} at interval"), program, &guided));
        // The interval lane encloses the f64 lane's report: each start
        // and each carrier.
        for (k, (a, b)) in plain.iter().zip(&guided).enumerate() {
            assert_eq!(
                a.pieces().iter().map(|(p, _)| *p).collect::<Vec<_>>(),
                b.pieces().iter().map(|(p, _)| *p).collect::<Vec<_>>(),
                "row {i} prefix {k}: the lanes emit the same pieces"
            );
            for ((piece, x), (_, y)) in a.pieces().iter().zip(b.pieces()) {
                assert!(
                    encloses([y.start.x, y.start.y], [x.start.x, x.start.y]),
                    "row {i} prefix {k}: {piece}'s start {:?} excludes {:?}",
                    y.start,
                    x.start
                );
                let (exact, enc) = match (x.carrier, y.carrier) {
                    (PieceCarrier::Arc { centre: c }, PieceCarrier::Arc { centre: e }) => {
                        ([c.x, c.y], [e.x, e.y])
                    }
                    (PieceCarrier::Ellipse { centre: c }, PieceCarrier::Ellipse { centre: e }) => {
                        ([c.x, c.y], [e.x, e.y])
                    }
                    (PieceCarrier::Straight { ray: r }, PieceCarrier::Straight { ray: e }) => {
                        let (r, e) = (r.get(), e.get());
                        ([r.x, r.y], [e.x, e.y])
                    }
                    (c, e) => {
                        panic!("row {i} prefix {k}: {piece} is {c:?} at f64, {e:?} at interval")
                    }
                };
                assert!(
                    encloses(enc, exact),
                    "row {i} prefix {k}: {piece}'s carrier {enc:?} excludes {exact:?}"
                );
            }
        }
    }
    assert!(
        entries > 50,
        "only {entries} prefixes held their first piece to the entry"
    );
    for (lane, held) in [("f64", f64_held), ("interval", interval_held)] {
        assert!(
            held.pieces > 100,
            "{lane}: the pin held only {} emitted pieces against a longer prefix",
            held.pieces
        );
        assert!(
            held.along > 0 && held.chord > 0,
            "{lane}: the rows reach the along retrim {} times and the chord retrim {} times, \
             so an arm of the exception is untested",
            held.along,
            held.chord
        );
    }
}

/// `line(2).tangent().fillet(0.5).toward(0, 1).to(…)`: the fillet rounds the
/// corner at (2, 0), its arc about (2, 0.5) from (2, 0) to (2.5, 0.5).
fn rounded(far_end: Point2<f64>) -> Vec<Step<f64>> {
    vec![
        Step::Start(Point2::new(0.0, 0.0)),
        Step::Angle(0.0),
        Step::Line(2.0),
        Step::Tangent,
        Step::Fillet { radius: 0.5 },
        Step::Toward { dx: 0.0, dy: 1.0 },
        Step::FarEndTo(far_end),
        Step::LineTo(Target::Point(Point2::new(0.0, 2.0))),
        Step::LineTo(Target::Start),
    ]
}

fn emitted(prefix: &PrefixEmission<f64>, step: usize, role: PieceRole) -> PieceEmission<f64> {
    match prefix.of(Piece { step, role }) {
        Emission::Emitted(e) => e,
        Emission::NotYetEmitted => panic!("step {step}'s {role} is emitted"),
    }
}

fn straight(e: PieceEmission<f64>) -> (f64, f64, f64, f64) {
    match e.carrier {
        PieceCarrier::Straight { ray } => (e.start.x, e.start.y, ray.get().x, ray.get().y),
        PieceCarrier::Arc { .. } | PieceCarrier::Ellipse { .. } => {
            panic!("a straight piece, got {e:?}")
        }
    }
}

fn arc(e: PieceEmission<f64>) -> (f64, f64, f64, f64) {
    match e.carrier {
        PieceCarrier::Arc { centre } => (e.start.x, e.start.y, centre.x, centre.y),
        PieceCarrier::Straight { .. } | PieceCarrier::Ellipse { .. } => {
            panic!("an arc piece, got {e:?}")
        }
    }
}

/// **A fillet's pieces are not yet emitted until its arrival is
/// bound**, and neither is a piece of a step past the prefix; once the
/// far end binds it, the run in, the arc and the far end's leg are
/// emitted where they start, the arc with its centre and each straight
/// with its ray.
#[test]
fn a_fillets_pieces_are_emitted_where_its_arrival_is_bound() {
    let program = rounded(Point2::new(2.5, 2.0));
    let at_fillet = prefix_emission(&program[..5], None, tol()).expect("replays");
    assert_eq!(
        straight(emitted(&at_fillet, 2, PieceRole::Leg)),
        (0.0, 0.0, 1.0, 0.0),
        "the leg before the fillet"
    );
    for piece in [
        Piece {
            step: 4,
            role: PieceRole::RunIn,
        },
        Piece {
            step: 4,
            role: PieceRole::Arc,
        },
        Piece {
            step: 6,
            role: PieceRole::Leg,
        },
    ] {
        assert!(
            matches!(at_fillet.of(piece), Emission::NotYetEmitted),
            "{piece} before its arrival is bound"
        );
    }
    let at_far_end = prefix_emission(&program[..7], None, tol()).expect("replays");
    assert_eq!(
        arc(emitted(&at_far_end, 4, PieceRole::Arc)),
        (2.0, 0.0, 2.0, 0.5),
        "the fillet arc springs off the leg's end, about its centre"
    );
    assert_eq!(
        straight(emitted(&at_far_end, 6, PieceRole::Leg)),
        (2.5, 0.5, 0.0, 1.0),
        "the far end's leg leaves the arc's end along the arrival"
    );
}

/// **A piece its fit leaves undrawn is reported from its
/// construction** (§1b, "constructed"): the run in a `Zero` fit leaves
/// starts where the arc springs, along the incoming ray, and the far
/// end's leg an exact fit leaves starts at the arc's end, along the
/// arrival — though neither is a segment of the loop.
#[test]
fn a_piece_its_fit_leaves_undrawn_is_reported_from_its_construction() {
    let run_in_zero = rounded(Point2::new(2.5, 2.0));
    let whole = prefix_emission(&run_in_zero, None, tol()).expect("replays");
    let (_, structure) = profile::replay_recording(&run_in_zero, tol()).expect("closes");
    let run_in = Piece {
        step: 4,
        role: PieceRole::RunIn,
    };
    assert!(
        !structure.pieces.contains(&run_in),
        "the run in is no segment"
    );
    assert_eq!(
        straight(emitted(&whole, 4, PieceRole::RunIn)),
        (2.0, 0.0, 1.0, 0.0),
        "the undrawn run in"
    );

    let leg_zero = rounded(Point2::new(2.5, 0.5));
    let whole = prefix_emission(&leg_zero, None, tol()).expect("replays");
    let (_, structure) = profile::replay_recording(&leg_zero, tol()).expect("closes");
    let leg = Piece {
        step: 6,
        role: PieceRole::Leg,
    };
    assert!(
        !structure.pieces.contains(&leg),
        "the far end's leg is no segment"
    );
    assert_eq!(
        straight(emitted(&whole, 6, PieceRole::Leg)),
        (2.5, 0.5, 0.0, 1.0),
        "the undrawn far-end leg"
    );
}

/// **A complete-loop form emits every piece it names in its one
/// step**: a circle's two semicircles, from its ±x points, about its
/// centre.
#[test]
fn a_circle_emits_its_pieces_at_its_step() {
    let circle = [Step::Circle {
        centre: Point2::new(1.0, 2.0),
        radius: 3.0,
    }];
    let whole = prefix_emission(&circle, None, tol()).expect("replays");
    assert_eq!(whole.pieces().len(), 2, "two semicircles");
    let starts: Vec<(f64, f64, f64, f64)> = (0..2)
        .map(|k| arc(emitted(&whole, 0, PieceRole::Piece(k))))
        .collect();
    assert!(
        starts.contains(&(4.0, 2.0, 1.0, 2.0)) && starts.contains(&(-2.0, 2.0, 1.0, 2.0)),
        "the semicircles start at the circle's ±x points: {starts:?}"
    );
    assert!(
        prefix_emission::<f64>(&[], None, tol())
            .expect("the empty prefix replays")
            .pieces()
            .is_empty(),
        "the empty prefix emits nothing"
    );
}
