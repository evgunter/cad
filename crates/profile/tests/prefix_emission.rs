//! **What a prefix has emitted** ([`profile::prefix_emission`]): per
//! piece, where it starts, its arc's centre and its straight's ray, the
//! record a read of an earlier piece resolves from (PATHS-DESIGN §1b).
//!
//! The pin it carries: no later step moves an emitted piece's start,
//! but for the one move the seam fillet's close makes, its retrim of
//! the first piece's start (the 2026-11-02 residue's Q3).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{coverage_corpus, tol};
use geom_core::{Bounds, Interval, Point2};
use profile::{
    Emission, Piece, PieceCarrier, PieceEmission, PieceRole, PrefixEmission, ReplayStructure, Step,
    Target, Verb, prefix_emission,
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
fn carrier_bits<T: Bounds + Copy + geom_core::Real>(c: PieceCarrier<T>) -> (bool, [[u64; 2]; 2]) {
    match c {
        PieceCarrier::Straight { ray } => (false, [bits(ray.get().x), bits(ray.get().y)]),
        PieceCarrier::Arc { centre } => (true, point_bits(centre)),
    }
}

/// What the pin found over one lane's prefixes of one program: how many
/// emitted pieces it held against a longer prefix, and the seam
/// retrims it met.
#[derive(Default)]
struct Held {
    pieces: usize,
    retrims: usize,
}

/// **No later step moves an emitted piece's start**, over `program`'s
/// prefixes at one lane: each piece a prefix emitted is emitted by
/// every longer prefix, in the same place in the emission order, from
/// the same start, on the same carrier, to the bit. The one exception
/// is the seam fillet's close (`to(Start)`), which retrims the first
/// piece's start: there the first piece is a straight, and its start
/// moves along its own line.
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
                held.retrims += 1;
                let PieceCarrier::Straight { ray } = was.carrier else {
                    panic!("{what}: the seam fillet retrims a straight first side")
                };
                let PieceCarrier::Straight { .. } = now.carrier else {
                    panic!("{what}: the retrimmed first side stays straight")
                };
                let moved = now.start - was.start;
                let (r, m) = (ray.get(), moved);
                let off = (r.x * m.y - r.y * m.x).hi().abs();
                assert!(
                    off <= 1e-9,
                    "{what}: the retrim moves the first piece's start off its own line by {off:e}"
                );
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

/// **The corpus, every prefix, at `f64` and at `Interval` guided by the
/// `f64` record.** Keyed on [`Verb::ALL`]: the corpus replays every verb
/// the table declares, so every verb's emission is held to the pin.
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
    let (mut f64_held, mut interval_held) = (Held::default(), Held::default());
    let mut entries = 0;
    for (i, closed) in corpus.iter().enumerate() {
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
        let held = pin(&format!("row {i} at f64"), program, &plain);
        f64_held.pieces += held.pieces;
        f64_held.retrims += held.retrims;
        let guided = prefixes::<Interval>(program, Some(&closed.structure));
        let held = pin(&format!("row {i} at interval"), program, &guided);
        interval_held.pieces += held.pieces;
        interval_held.retrims += held.retrims;
        // The interval lane encloses the f64 lane's report.
        for (k, (a, b)) in plain.iter().zip(&guided).enumerate() {
            assert_eq!(
                a.pieces().iter().map(|(p, _)| *p).collect::<Vec<_>>(),
                b.pieces().iter().map(|(p, _)| *p).collect::<Vec<_>>(),
                "row {i} prefix {k}: the lanes emit the same pieces"
            );
            for ((piece, x), (_, y)) in a.pieces().iter().zip(b.pieces()) {
                for (what, exact, enc) in [
                    ("start x", x.start.x, y.start.x),
                    ("start y", x.start.y, y.start.y),
                ] {
                    assert!(
                        enc.lo() <= exact && exact <= enc.hi(),
                        "row {i} prefix {k}: {piece}'s {what} [{}, {}] excludes {exact}",
                        enc.lo(),
                        enc.hi()
                    );
                }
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
            held.retrims > 0,
            "{lane}: no corpus row closes at a seam fillet, so the retrim exception is untested"
        );
    }
}

/// `line(2).fillet(0.5).toward(0, 1).to(…)`: the fillet rounds the
/// corner at (2, 0), its arc about (2, 0.5) from (2, 0) to (2.5, 0.5).
fn rounded(far_end: Point2<f64>) -> Vec<Step<f64>> {
    vec![
        Step::At(Point2::new(0.0, 0.0)),
        Step::Angle(0.0),
        Step::Line(2.0),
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
        PieceCarrier::Arc { .. } => panic!("a straight piece, got {e:?}"),
    }
}

fn arc(e: PieceEmission<f64>) -> (f64, f64, f64, f64) {
    match e.carrier {
        PieceCarrier::Arc { centre } => (e.start.x, e.start.y, centre.x, centre.y),
        PieceCarrier::Straight { .. } => panic!("an arc piece, got {e:?}"),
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
    let at_fillet = prefix_emission(&program[..4], None, tol()).expect("replays");
    assert_eq!(
        straight(emitted(&at_fillet, 2, PieceRole::Leg)),
        (0.0, 0.0, 1.0, 0.0),
        "the leg before the fillet"
    );
    for piece in [
        Piece {
            step: 3,
            role: PieceRole::RunIn,
        },
        Piece {
            step: 3,
            role: PieceRole::Arc,
        },
        Piece {
            step: 5,
            role: PieceRole::Leg,
        },
    ] {
        assert!(
            matches!(at_fillet.of(piece), Emission::NotYetEmitted),
            "{piece} before its arrival is bound"
        );
    }
    let at_far_end = prefix_emission(&program[..6], None, tol()).expect("replays");
    assert_eq!(
        arc(emitted(&at_far_end, 3, PieceRole::Arc)),
        (2.0, 0.0, 2.0, 0.5),
        "the fillet arc springs off the leg's end, about its centre"
    );
    assert_eq!(
        straight(emitted(&at_far_end, 5, PieceRole::Leg)),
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
        step: 3,
        role: PieceRole::RunIn,
    };
    assert!(
        !structure.pieces.contains(&run_in),
        "the run in is no segment"
    );
    assert_eq!(
        straight(emitted(&whole, 3, PieceRole::RunIn)),
        (2.0, 0.0, 1.0, 0.0),
        "the undrawn run in"
    );

    let leg_zero = rounded(Point2::new(2.5, 0.5));
    let whole = prefix_emission(&leg_zero, None, tol()).expect("replays");
    let (_, structure) = profile::replay_recording(&leg_zero, tol()).expect("closes");
    let leg = Piece {
        step: 5,
        role: PieceRole::Leg,
    };
    assert!(
        !structure.pieces.contains(&leg),
        "the far end's leg is no segment"
    );
    assert_eq!(
        straight(emitted(&whole, 5, PieceRole::Leg)),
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
