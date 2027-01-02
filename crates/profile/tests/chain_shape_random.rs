//! **A chain's shape walks what its replay walks, over random chains.**
//! A counterexample search: chains grown one admitted step at a time
//! from the transition table ([`TipState::verbs`], [`arc_specs_at`]),
//! with random values, every target form and every arc form the row
//! takes. At every prefix, [`chain_shape`] and [`replay`] agree:
//!
//! - where the replay refuses a step on the lattice, the shape refuses
//!   it there on the lattice;
//! - where the replay refuses a step for its order (a structural
//!   `PathError` class), the shape refuses it there for the same class;
//! - where the shape refuses a step for its order, the replay refuses
//!   there in the same class, since no value passes it, unless a value
//!   refused an earlier step, or one the step reads refused it first
//!   and a redraw of the chain's values (its forms kept) shows the
//!   order refusal;
//! - where the replay refuses a zero chord at a step, and does at that
//!   step at every redraw, the shape refuses it there for its order: an
//!   arc that closes on its own entry is the one such case, and it
//!   shares its class with a coincidence of two values, so only the
//!   redraw tells them apart;
//! - where the replay leaves the tip at a state, or closes, the shape
//!   lands there too; of a chain's schedule, closed or ended open at a
//!   leg end, the replay leaves undrawn exactly the pieces its fits
//!   leave undrawn, and a fill trails a bound arrival exactly where the
//!   program's binders say ([`filled`]); a retrim the schedule settles
//!   is the replay's closing arc and seam ([`retrims_agree`]); and where
//!   every fillet fits `Positive`, a piece continues the one before it
//!   where the replay constructed their joint onto one carrier
//!   ([`joint_agrees`]);
//! - where the replay files a fillet's refusal against its owner from a
//!   later step, the schedule's window for that step holds the owner
//!   ([`window_holds`]).
//!
//! Whatever becomes of the chain, [`chain_so_far`] walks the same chain as
//! far as it goes ([`so_far_agrees`]).
//!
//! Any other geometry refusal ends the comparison for that chain: it
//! says nothing about the shape past it. The run asserts it compared
//! enough closed chains and order refusals that a generator change
//! cannot leave it vacuous.
#![allow(clippy::panic)]

test_utils::gated_to![
    "crates/profile/src/path.rs",
    "crates/profile/src/path/",
    "crates/profile/src/structure.rs",
    "crates/profile/tests/chain_shape_random.rs",
];

use geom_core::{Point2, Sign, Tol};
use profile::Rounding;
use profile::{
    ArcArrival, ArcData, ArcForm, ArcMode, ArcSide, ArcSweep, CoordinateAxis, DirectedTarget,
    Direction, FilletFrom, FilletTo, FromForm, LineArrival, PathErrorKind, ReplayErrorKind,
    Segment, ShapeFault, ShapeFaultKind, SpecForms, Step, StepForm, Target, TargetKind, TipState,
    ToForm, Verb, arc_specs_at, chain_shape, chain_so_far, path_shape, replay, replay_open,
    replay_open_recording, replay_recording,
};
use test_utils::fuzz::Rng;

/// The `PathError` classes the replay's order refusals raise
/// (`profile::path::order`).
const ORDER: [PathErrorKind; 5] = [
    PathErrorKind::ArcLegOnOpenFillet,
    PathErrorKind::ArcLegOnBoundArrival,
    PathErrorKind::SeamRetrimsArcFirstSide,
    PathErrorKind::CircleSplitCount,
    PathErrorKind::ClosesWithNothingDrawn,
];

/// A point on a coarse grid, so coincidences happen.
fn pt(r: &mut Rng) -> Point2<f64> {
    Point2::new(r.below(11) as f64 - 5.0, r.below(11) as f64 - 5.0)
}
fn tgt(r: &mut Rng, k: TargetKind) -> Target<f64> {
    match k {
        TargetKind::Point => Target::Point(pt(r)),
        TargetKind::Start => Target::Start,
        TargetKind::StartArriving => Target::StartArriving,
    }
}
fn directed(r: &mut Rng, k: TargetKind) -> DirectedTarget<f64> {
    let dir = direction(r);
    match k {
        TargetKind::Point => DirectedTarget::Point { p: pt(r), dir },
        TargetKind::Start => DirectedTarget::Start { dir },
        TargetKind::StartArriving => DirectedTarget::StartArriving,
    }
}
fn spec(r: &mut Rng, mode: ArcMode, k: Option<TargetKind>) -> ArcData<f64> {
    let t = k.map(|k| tgt(r, k)).unwrap_or(Target::Start);
    let side = if r.below(2) == 0 {
        ArcSide::Left
    } else {
        ArcSide::Right
    };
    match mode {
        ArcMode::Radius => ArcData::Radius {
            r: r.range(0.5, 3.0),
            side,
        },
        ArcMode::Bulge => ArcData::Bulge {
            target: t,
            b: r.range(-0.8, 0.8),
        },
        ArcMode::Via => ArcData::Via {
            q: pt(r),
            target: t,
        },
        ArcMode::Center => ArcData::Center {
            c: pt(r),
            winding: either_way(r),
            target: t,
        },
        ArcMode::Sweep => ArcData::Sweep {
            r: r.range(0.5, 3.0),
            side,
            angle: r.range(0.2, 2.5),
        },
        ArcMode::ArcLen => ArcData::ArcLen {
            r: r.range(0.5, 3.0),
            side,
            len: r.range(0.3, 3.0),
        },
        ArcMode::End => ArcData::End { target: t },
    }
}
fn either_way(r: &mut Rng) -> ArcSweep {
    if r.below(2) == 0 {
        ArcSweep::Ccw
    } else {
        ArcSweep::Cw
    }
}

/// An `ellipse` whose semi-axes are apart, either the longer.
fn whole_ellipse_step(r: &mut Rng) -> Step<f64> {
    let (x, y) = [(1.0, 0.0), (0.0, 1.0), (3.0, 4.0)][r.below(3)];
    Step::Ellipse {
        centre: pt(r),
        along: geom_core::Vec2::new(x, y),
        a: r.range(0.5, 2.0),
        b: [0.25, 3.0][r.below(2)],
    }
}

/// An `ellipse_to` of this form, along one of the axes or a 3-4-5
/// direction, with a factor on either side of 1.
fn ellipse_step(r: &mut Rng, winding: ArcSweep, k: TargetKind) -> Step<f64> {
    let (x, y) = [(1.0, 0.0), (0.0, 1.0), (0.6, 0.8)][r.below(3)];
    Step::EllipseTo {
        c: pt(r),
        along: geom_core::Vec2::new(x, y),
        factor: [0.5, 1.6, 2.0][r.below(3)],
        winding,
        target: tgt(r, k),
    }
}

/// A leg to one coordinate of a drawn point.
fn coordinate_step(r: &mut Rng, axis: CoordinateAxis) -> Step<f64> {
    let p = pt(r);
    let at = match axis {
        CoordinateAxis::X => p.x,
        CoordinateAxis::Y => p.y,
    };
    Step::LineToCoordinate { axis, at }
}

fn pick_spec(r: &mut Rng, forms: &SpecForms) -> ArcData<f64> {
    let f = forms.forms();
    let (m, k) = f[r.below(f.len())];
    spec(r, m, k)
}
fn step(r: &mut Rng, verb: Verb, state: TipState) -> Step<f64> {
    let anyk = |r: &mut Rng| TargetKind::ALL[r.below(3)];
    let specs = arc_specs_at(verb, state);
    match verb {
        Verb::Start => Step::Start(pt(r)),
        Verb::At => Step::At(pt(r)),
        Verb::Angle => Step::Angle((r.below(8) as f64) * std::f64::consts::FRAC_PI_4),
        Verb::Toward => Step::Toward {
            dx: r.below(3) as f64 - 1.0,
            dy: r.below(3) as f64 - 1.0 + 0.5,
        },
        Verb::Tangent => Step::Tangent,
        Verb::Cusp => Step::Cusp,
        Verb::Turn => Step::Turn(r.range(-2.0, 2.0)),
        Verb::Line => Step::Line(r.range(0.5, 5.0)),
        Verb::LineTo => {
            let k = anyk(r);
            Step::LineTo(tgt(r, k))
        }
        Verb::LineToCoordinate => {
            let axis = [CoordinateAxis::X, CoordinateAxis::Y][r.below(2)];
            coordinate_step(r, axis)
        }
        Verb::EllipseTo => {
            let (winding, k) = (either_way(r), anyk(r));
            ellipse_step(r, winding, k)
        }
        Verb::ArcOnto => {
            let k = anyk(r);
            Step::ArcOnto(directed(r, k))
        }
        Verb::ArcTo => Step::ArcTo(pick_spec(r, specs[0])),
        Verb::Fillet => Step::Fillet {
            radius: r.range(0.2, 1.5),
        },
        Verb::FilletArc => Step::FilletArc {
            radius: r.range(0.2, 1.5),
            spec: pick_spec(r, specs[0]),
        },
        Verb::ArcFillet => Step::ArcFillet {
            spec: pick_spec(r, specs[0]),
            radius: r.range(0.2, 1.5),
        },
        Verb::ArcFilletArc => Step::ArcFilletArc {
            spec: pick_spec(r, specs[0]),
            radius: r.range(0.2, 1.5),
            spec2: pick_spec(r, specs[1]),
        },
        Verb::FilletOne => {
            let from = match specs[0].admits_mode(ArcMode::Radius) && r.below(2) == 0 {
                true => FilletFrom::Ahead,
                false => FilletFrom::Arc(pick_spec(r, specs[0])),
            };
            let to = [
                ToForm::Along,
                ToForm::EndsAt(anyk(r)),
                ToForm::Center(either_way(r), anyk(r)),
                ToForm::Radius([ArcSide::Left, ArcSide::Right][r.below(2)]),
                ToForm::Via(anyk(r)),
            ][r.below(5)];
            let to = to_of(r, to);
            round_corner(r, from, to)
        }
        Verb::FarEndTo => Step::FarEndTo(pt(r)),
        Verb::CloseTo => Step::CloseTo,
        Verb::Circle => Step::Circle {
            centre: pt(r),
            radius: r.range(0.5, 2.0),
        },
        Verb::CircleSplit => Step::CircleSplit {
            centre: pt(r),
            radius: r.range(0.5, 2.0),
            n: r.below(5),
            phase: 0.0,
        },
        Verb::Ellipse => whole_ellipse_step(r),
        Verb::Rectangle => Step::Rectangle {
            centre: pt(r),
            width: r.range(0.5, 2.0),
            height: r.range(0.5, 2.0),
        },
    }
}

/// An arc spec of form `form`, with fresh values.
fn spec_of(r: &mut Rng, form: ArcForm) -> ArcData<f64> {
    match form {
        ArcForm::Radius(side) => ArcData::Radius {
            r: r.range(0.5, 3.0),
            side,
        },
        ArcForm::Bulge(k) => ArcData::Bulge {
            target: tgt(r, k),
            b: r.range(-0.8, 0.8),
        },
        ArcForm::Via(k) => ArcData::Via {
            q: pt(r),
            target: tgt(r, k),
        },
        ArcForm::Center(winding, k) => ArcData::Center {
            c: pt(r),
            winding,
            target: tgt(r, k),
        },
        ArcForm::Sweep(side) => ArcData::Sweep {
            r: r.range(0.5, 3.0),
            side,
            angle: r.range(0.2, 2.5),
        },
        ArcForm::ArcLen(side) => ArcData::ArcLen {
            r: r.range(0.5, 3.0),
            side,
            len: r.range(0.3, 3.0),
        },
        ArcForm::End(k) => ArcData::End { target: tgt(r, k) },
    }
}

/// A direction, written either way.
fn direction(r: &mut Rng) -> Direction<f64> {
    if r.below(2) == 0 {
        Direction::Angle((r.below(8) as f64) * std::f64::consts::FRAC_PI_4)
    } else {
        Direction::Toward {
            dx: r.below(3) as f64 - 1.0,
            dy: r.below(3) as f64 - 1.0 + 0.5,
        }
    }
}

/// The round corner between two sides, its round fresh.
fn round_corner(r: &mut Rng, from: FilletFrom<f64>, to: FilletTo<f64>) -> Step<f64> {
    let side = [ArcSide::Left, ArcSide::Right][r.below(2)];
    Step::FilletOne(profile::Rounding::between(
        from,
        r.range(0.2, 1.5),
        side,
        to,
    ))
}

/// A `fillet_one`'s arrival of form `form`, with fresh values.
fn to_of(r: &mut Rng, form: ToForm) -> FilletTo<f64> {
    let dir = direction(r);
    match form {
        ToForm::Along => FilletTo::Line(LineArrival::Along { p: pt(r), dir }),
        ToForm::EndsAt(k) => FilletTo::Line(LineArrival::EndsAt(directed(r, k))),
        ToForm::Center(winding, k) => FilletTo::Arc(ArcArrival::Center {
            c: pt(r),
            winding,
            target: tgt(r, k),
        }),
        ToForm::Radius(side) => FilletTo::Arc(ArcArrival::Radius {
            r: r.range(0.5, 3.0),
            side,
            p: pt(r),
            dir,
        }),
        ToForm::Via(k) => FilletTo::Arc(ArcArrival::Via {
            q: pt(r),
            end: directed(r, k),
        }),
    }
}

/// `step` with its values redrawn and its form kept.
fn redrawn(r: &mut Rng, step: &Step<f64>) -> Step<f64> {
    match step.form() {
        StepForm::Start => Step::Start(pt(r)),
        StepForm::At => Step::At(pt(r)),
        StepForm::Angle => Step::Angle((r.below(8) as f64) * std::f64::consts::FRAC_PI_4),
        StepForm::Toward => Step::Toward {
            dx: r.below(3) as f64 - 1.0,
            dy: r.below(3) as f64 - 1.0 + 0.5,
        },
        StepForm::Tangent => Step::Tangent,
        StepForm::Cusp => Step::Cusp,
        StepForm::Turn => Step::Turn(r.range(-2.0, 2.0)),
        StepForm::Line => Step::Line(r.range(0.5, 5.0)),
        StepForm::LineTo(k) => Step::LineTo(tgt(r, k)),
        StepForm::LineToCoordinate(axis) => coordinate_step(r, axis),
        StepForm::ArcTo(a) => Step::ArcTo(spec_of(r, a)),
        StepForm::EllipseTo(winding, k) => ellipse_step(r, winding, k),
        StepForm::ArcOnto(k) => Step::ArcOnto(directed(r, k)),
        StepForm::Fillet => Step::Fillet {
            radius: r.range(0.2, 1.5),
        },
        StepForm::FilletArc(a) => Step::FilletArc {
            radius: r.range(0.2, 1.5),
            spec: spec_of(r, a),
        },
        StepForm::ArcFillet(a) => Step::ArcFillet {
            spec: spec_of(r, a),
            radius: r.range(0.2, 1.5),
        },
        StepForm::ArcFilletArc(a, b) => Step::ArcFilletArc {
            spec: spec_of(r, a),
            radius: r.range(0.2, 1.5),
            spec2: spec_of(r, b),
        },
        StepForm::FilletOne(from, to) => {
            let from = match from {
                FromForm::Ahead => FilletFrom::Ahead,
                FromForm::Arc(a) => FilletFrom::Arc(spec_of(r, a)),
            };
            let to = to_of(r, to);
            round_corner(r, from, to)
        }
        StepForm::FarEndTo => Step::FarEndTo(pt(r)),
        StepForm::CloseTo => Step::CloseTo,
        StepForm::Circle => Step::Circle {
            centre: pt(r),
            radius: r.range(0.5, 2.0),
        },
        StepForm::CircleSplit { n } => Step::CircleSplit {
            centre: pt(r),
            radius: r.range(0.5, 2.0),
            n,
            phase: 0.0,
        },
        StepForm::Ellipse => whole_ellipse_step(r),
        StepForm::Rectangle => Step::Rectangle {
            centre: pt(r),
            width: r.range(0.5, 2.0),
            height: r.range(0.5, 2.0),
        },
        StepForm::Lowered(never) => match never {},
    }
}

/// How a compared chain ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    /// Closed: [`chain_shape`] against [`replay`].
    Loop,
    /// Open at a leg end: [`path_shape`] against `replay_open`.
    Path,
}

/// The replay's refusal of `steps` read as ending at `end`: where it
/// was raised, and what.
fn refusal(steps: &[Step<f64>], end: End) -> Option<(usize, ReplayErrorKind<f64>)> {
    let refused = match end {
        End::Loop => replay(steps, Tol::witness()).err(),
        End::Path => replay_open(steps, Tol::witness()).err(),
    };
    refused.map(|e| (e.raised_at(), e.kind))
}

/// How many redraws of a chain's values a refusal is read at.
const REDRAWS: usize = 8;

/// The replay's refusal of `steps` with their values redrawn and their
/// forms kept, [`REDRAWS`] times.
fn redraws(
    r: &mut Rng,
    steps: &[Step<f64>],
    end: End,
) -> Vec<Option<(usize, profile::PathError<f64>)>> {
    (0..REDRAWS)
        .map(|_| {
            let again: Vec<Step<f64>> = steps.iter().map(|s| redrawn(r, s)).collect();
            match refusal(&again, end) {
                Some((at, ReplayErrorKind::Path(e))) => Some((at, e)),
                Some((_, ReplayErrorKind::Transition { .. })) | None => None,
            }
        })
        .collect()
}

/// A chord that closes on itself: exactly zero, as a coincidence of two
/// grid points or a tip that is the entry makes it.
fn zero_chord(e: &profile::PathError<f64>) -> bool {
    matches!(e, profile::PathError::DegenerateArcChord { chord }
        if crate::common::told(chord) == 0.0)
}

/// What one prefix's comparison reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Compared {
    /// Both drew the chain, and their pieces were compared: the
    /// continuing joints a generic loop held against the replay, by
    /// construction ([`Kind`]), and the pieces a fit left undrawn.
    Drawn([usize; KINDS], usize),
    /// Both refused the step order, at one step in one class.
    Order,
    /// The replay filed a fillet's refusal against its owner from a
    /// later step, inside the window the schedule gives it
    /// ([`window_holds`]).
    Window,
    /// Both refused on the lattice (`true` where the chain merely ended
    /// open, so it may grow).
    Lattice(bool),
    /// The replay refused for a value: nothing compared past it.
    Geometry,
}

/// Whether `piece` of `steps` is a straight segment by construction,
/// at every value: a straight leg, a straight fillet run, a rectangle's
/// side. An arc can be straight at some values (a zero bulge), which is
/// a coincidence, not a construction.
fn straight(steps: &[Step<f64>], piece: profile::Piece) -> bool {
    use profile::PieceRole as R;
    matches!(
        (piece.role, steps[piece.step].form()),
        (
            R::Leg,
            StepForm::Line
                | StepForm::LineTo(_)
                | StepForm::LineToCoordinate(_)
                | StepForm::FarEndTo,
        ) | (
            R::RunIn,
            StepForm::Fillet | StepForm::FilletArc(_) | StepForm::FilletOne(FromForm::Ahead, _),
        ) | (R::RunOut, StepForm::FilletOne(_, ToForm::EndsAt(_)),)
            | (R::Piece(_), StepForm::Rectangle)
    )
}

/// **How a continuing piece was constructed**, which the random run
/// counts so a generator change cannot leave a construction unreached.
#[derive(Clone, Copy, Debug)]
enum Kind {
    /// A `line` after `.tangent()`.
    Line,
    /// A fillet's run in off its leg.
    RunIn,
    /// A `line_to` after `.tangent()`, whose target the generator rarely
    /// puts on the ray.
    LineTo,
    /// A station of a `circle` or a `circle_split`.
    Station,
    /// A loop's first piece, which its close arrives along.
    Seam,
}

const KINDS: usize = 5;

/// The construction of piece `k`, `piece`, which continues the piece
/// before it.
fn kind(steps: &[Step<f64>], piece: profile::Piece, k: usize) -> Kind {
    match (piece.role, &steps[piece.step]) {
        (profile::PieceRole::Piece(_), _) => Kind::Station,
        _ if k == 0 => Kind::Seam,
        (profile::PieceRole::RunIn, _) => Kind::RunIn,
        (_, Step::LineTo(_)) => Kind::LineTo,
        _ => Kind::Line,
    }
}

/// **The verbs that construct a continuation at `state`**, after the
/// step `last`: `.tangent()`, and what follows it. The run picks among
/// them half the time where there are any, and closes a leg end with a
/// `line_to(Start)` a quarter of the time, since a uniform pick of the
/// table's verbs closes a chain with a straight continuation in it a
/// handful of times a run.
fn continuing(state: TipState, last: Option<&Step<f64>>) -> &'static [Verb] {
    match (state, last) {
        (TipState::DirectedPoint, _) => &[Verb::Tangent],
        (TipState::DirectedIncoming, Some(Step::Tangent)) => {
            &[Verb::Line, Verb::Fillet, Verb::FilletArc, Verb::FilletOne]
        }
        _ => &[],
    }
}

/// Whether the replay constructed the joint at the start of segment
/// `k` of `lp` between two arcs on one circle: the same centre and
/// radius to the rounding two constructions of one circle leave.
fn on_one_circle(lp: &profile::ConstructedLoop<f64>, k: usize) -> bool {
    let segs: Vec<_> = lp.segments().iter().map(|s| s.segment()).collect();
    let n = segs.len();
    let constructed = lp.constructed_joints().binary_search(&k).is_ok();
    match (&segs[(k + n - 1) % n], &segs[k]) {
        (Segment::Arc(a), Segment::Arc(b)) => {
            constructed
                && a.centre.distance(b.centre) + (a.radius - b.radius).abs()
                    <= 1e-9 * (1.0 + a.radius)
        }
        _ => false,
    }
}

/// The joint at the start of piece `k` of a generic closed chain, its
/// segment `k` of `lp`, against whether the shape says the piece
/// continues the one before: between two pieces straight by
/// construction, exactly where the replay constructed the joint and
/// they run one way; between two arcs, exactly where it constructed
/// the joint on one circle ([`on_one_circle`]) at every value. A coarse
/// grid also puts two arcs on one circle by value (a `via` point at the
/// first arc's radius from its centre), so a joint the shape calls a
/// corner and the replay put on one circle is a miss only where every
/// redraw of the chain's values that closes it alike keeps it there.
fn joint_agrees(
    r: &mut Rng,
    steps: &[Step<f64>],
    shape: &profile::ChainShape,
    lp: &profile::ConstructedLoop<f64>,
    k: usize,
) -> bool {
    let (v, segs): (_, Vec<_>) = (
        lp.vertices(),
        lp.segments().iter().map(|s| s.segment()).collect(),
    );
    let n = segs.len();
    let p = (k + n - 1) % n;
    let (pieces, continues) = (shape.pieces(), shape.continues()[k]);
    let constructed = lp.constructed_joints().binary_search(&k).is_ok();
    match (&segs[p], &segs[k]) {
        (Segment::Line, Segment::Line)
            if straight(steps, pieces[p]) && straight(steps, pieces[k]) =>
        {
            let (a, b) = (v[k] - v[p], v[(k + 1) % n] - v[k]);
            continues == (constructed && a.x * b.x + a.y * b.y > 0.0)
        }
        (Segment::Arc(_), Segment::Arc(_)) if continues => on_one_circle(lp, k),
        (Segment::Arc(_), Segment::Arc(_)) if on_one_circle(lp, k) => {
            let mut closed = 0;
            for _ in 0..REDRAWS {
                let again: Vec<Step<f64>> = steps.iter().map(|s| redrawn(r, s)).collect();
                let Ok((lp, record)) = replay_recording(&again, Tol::witness()) else {
                    continue;
                };
                if record.pieces != pieces || lp.segments().len() != n {
                    continue;
                }
                if !on_one_circle(&lp, k) {
                    return true;
                }
                closed += 1;
            }
            closed == 0
        }
        _ => !continues,
    }
}

/// Whether `steps[step]` is a binder: a step that fixes a fillet's
/// arrival by binding its anchor or its direction, and draws nothing.
fn binder(steps: &[Step<f64>], step: usize) -> bool {
    matches!(
        steps[step].form(),
        StepForm::At | StepForm::Angle | StepForm::Toward
    )
}

/// **The replay draws the schedule's pieces its fits draw**: of the
/// schedule's pieces, the record leaves out exactly those the fits
/// leave undrawn:
///
/// - a fillet's run in at a `Zero` fit, except where its item trails a
///   bound arrival ([`profile::Scheduled::trails`]) and the fillet
///   before it fits its run out `Positive`: that run trails the
///   anchor, and the run in is drawn to it;
/// - a fused verb's authored arrival arc where the fillet's arc fills
///   the arrival side (its run out fits `Zero`);
/// - a far-end `to`'s leg where the fillet it resolves fits its
///   arrival `Zero`.
///
/// A fillet's decision is the record's in resolution order, which is
/// the order of the schedule's run ins. Each fill's window runs from a
/// step at or before its owner through the step that fills it. A fill
/// trails a bound arrival exactly where the fill before it is another
/// step's fillet arc filled at a binder ([`binder`]; a fused verb's run
/// out is its own arc's side, not a fill after it): read off the program,
/// not the schedule's own `trails`, which it checks.
pub(crate) fn filled(
    steps: &[Step<f64>],
    shape: &profile::ChainShape,
    record: &profile::ReplayStructure,
) -> Result<usize, String> {
    use profile::PieceRole as R;
    for (at, item) in shape.schedule.items() {
        if let profile::Settles::Fill(piece) = item.settles
            && !(item.window.contains(&piece.step) && item.window.last() == Some(&at))
        {
            return Err(format!(
                "the window {:?} of {piece}, filled at step {at}, does not run from its owner \
                 through its filling step",
                item.window
            ));
        }
    }
    let fills: Vec<(usize, profile::Piece, bool)> = shape
        .schedule
        .items()
        .filter_map(|(at, item)| match item.settles {
            profile::Settles::Fill(piece) => Some((at, piece, item.trails)),
            _ => None,
        })
        .collect();
    let mut fillet: Option<usize> = None;
    let (mut next, mut left) = (0, 0);
    for (n, &(at, piece, trails)) in fills.iter().enumerate() {
        if piece.role == R::RunIn {
            fillet = Some(fillet.map_or(0, |f| f + 1));
        }
        let fit = |f: Option<usize>| {
            f.and_then(|f| record.fillets.get(f))
                .map(|d| (d.fit_in, d.fit_out))
        };
        let before = n.checked_sub(1).map(|b| fills[b]);
        let bound = before.is_some_and(|(b_at, b, _)| {
            b.role == R::Arc && binder(steps, b_at) && b.step != piece.step
        });
        if trails != bound {
            return Err(format!(
                "the schedule's {piece}, filled at step {at}, trails a bound arrival: {trails}, \
                 and the program says {bound}: schedule {fills:?}"
            ));
        }
        let undrawn = match piece.role {
            R::RunIn => {
                let prior = fillet.and_then(|f| f.checked_sub(1));
                fit(fillet).is_some_and(|(fit_in, _)| fit_in == Sign::Zero)
                    && !(trails && fit(prior).is_some_and(|(_, out)| out == Sign::Positive))
            }
            R::RunOut => fit(fillet).is_some_and(|(_, out)| out == Sign::Zero),
            R::Leg if matches!(steps[piece.step].form(), StepForm::FarEndTo) => {
                before.is_some_and(|(b_at, b, _)| b.role == R::Arc && b_at == at)
                    && fit(fillet).is_some_and(|(_, out)| out == Sign::Zero)
            }
            _ => false,
        };
        let drawn = record.pieces.get(next) == Some(&piece);
        if drawn == undrawn {
            return Err(format!(
                "the schedule's {piece}, filled at step {at}, is {} the record's segment \
                 {next} ({:?}), and the fits say it is {}: schedule {:?}, record {:?}, \
                 fillets {:?}",
                if drawn { "" } else { "not" },
                record.pieces.get(next),
                if undrawn { "undrawn" } else { "drawn" },
                fills,
                record.pieces,
                record
                    .fillets
                    .iter()
                    .map(|d| (d.fit_in, d.fit_out))
                    .collect::<Vec<_>>()
            ));
        }
        if drawn {
            next += 1;
        } else {
            left += 1;
        }
    }
    Ok(left)
}

/// **A retrim the schedule settles is the replay's**: the close that
/// settles it drew that step's fillet arc as the closing segment and
/// constructed the seam on it. The converse, a retrim with none
/// scheduled, the replay refuses itself.
fn retrims_agree(
    shape: &profile::ChainShape,
    record: &profile::ReplayStructure,
    lp: &profile::ConstructedLoop<f64>,
) -> Result<(), String> {
    for (at, item) in shape.schedule.items() {
        if !matches!(item.settles, profile::Settles::Retrim(_)) {
            continue;
        }
        let closing = shape
            .schedule
            .step(at)
            .iter()
            .rev()
            .find_map(|item| match item.settles {
                profile::Settles::Fill(piece) => Some(piece),
                _ => None,
            });
        let seam = lp.constructed_joints().binary_search(&0).is_ok();
        // Vertex 0 is where the retrim moved it, the fillet arc's end:
        // on the closing arc's circle.
        let retrimmed = match lp.segments().last().map(|s| s.segment()) {
            Some(Segment::Arc(a)) => {
                (lp.vertices()[0].distance(a.centre) - a.radius).abs() <= 1e-9 * (1.0 + a.radius)
            }
            _ => false,
        };
        if !(closing.is_some_and(|arc| arc.role == profile::PieceRole::Arc)
            && record.pieces.last() == closing.as_ref()
            && seam
            && retrimmed)
        {
            return Err(format!(
                "step {at} retrims the first piece, and the replay's closing segment is {:?} \
                 (the step's last fill {closing:?}), its seam constructed {seam}, vertex 0 on \
                 its arc {retrimmed}",
                record.pieces.last()
            ));
        }
    }
    Ok(())
}

/// **A fillet's deferred refusal is filed across its item's window**:
/// where the replay refuses a fillet's resolution against its owner,
/// some item the raising step settles has that owner in its window.
/// `Ok(true)` where it checked one.
fn window_holds(shape: &profile::ChainShape, e: &profile::PathError<f64>) -> Result<bool, String> {
    let profile::PathError::Deferred {
        step,
        raised_at,
        deferral: profile::Deferral::FilletResolution | profile::Deferral::FilletResolvedAtClose,
        ..
    } = e
    else {
        return Ok(false);
    };
    let windows: Vec<&Vec<usize>> = shape
        .schedule
        .step(*raised_at)
        .iter()
        .map(|item| &item.window)
        .collect();
    if windows.iter().any(|w| w.contains(step)) {
        Ok(true)
    } else {
        Err(format!(
            "step {raised_at} refuses step {step}'s fillet, and no item it settles has that \
             step in its window: {windows:?}"
        ))
    }
}

/// **Joint `k` of a generic path against the replay's**, its legs
/// `k - 1` and `k`: the first piece starts at the path's end and
/// continues nothing; between two pieces straight by construction, it
/// continues exactly where the replay constructed the joint tangent and
/// they run one way; elsewhere it
/// continues nothing, since only a loop's close puts two arcs on one
/// circle by construction.
fn path_joint_agrees(
    steps: &[Step<f64>],
    shape: &profile::ChainShape,
    chain: &profile::PlanarChain<f64>,
    k: usize,
) -> bool {
    let (pieces, continues) = (shape.pieces(), shape.continues()[k]);
    let Some(j) = k.checked_sub(1) else {
        return !continues;
    };
    let legs: Vec<profile::Leg<f64>> = chain.legs().collect();
    let joint = chain.joints().nth(j).map(|joint| joint.kind);
    match (&legs[j].segment.segment(), &legs[k].segment.segment()) {
        (Segment::Line, Segment::Line)
            if straight(steps, pieces[j]) && straight(steps, pieces[k]) =>
        {
            let (a, b) = (legs[j].to - legs[j].from, legs[k].to - legs[k].from);
            let tangent = matches!(joint, Some(profile::JointKind::Tangent));
            continues == (tangent && a.x * b.x + a.y * b.y > 0.0)
        }
        _ => !continues,
    }
}

/// One prefix compared: `Err` with what disagreed.
fn compare(r: &mut Rng, steps: &[Step<f64>], end: End) -> Result<Compared, String> {
    let forms: Vec<StepForm> = steps.iter().map(Step::form).collect();
    let (shape, replayed) = match end {
        End::Loop => (
            chain_shape(&forms),
            replay_recording(steps, Tol::witness()).map(|(lp, record)| (Ok(lp), record)),
        ),
        End::Path => (
            path_shape(&forms),
            replay_open_recording(steps, Tol::witness())
                .map(|(chain, record)| (Err(chain), record)),
        ),
    };
    // Each refusal at the step the replay was applying, which is the
    // step the shape walk reached.
    let replayed_at = replayed.as_ref().map_err(|e| (e.raised_at(), &e.kind));
    let say = |what: &str| {
        Err(format!(
            "{what} ({end:?}): {steps:?}\nshape {shape:?}\nreplay {:?}",
            replayed.as_ref().map(|_| ())
        ))
    };
    match (&shape, &replayed_at) {
        (Ok(shape), Ok((drawn, record))) => {
            let generic = record
                .fillets
                .iter()
                .all(|f| f.fit_in == Sign::Positive && f.fit_out == Sign::Positive);
            let left = match filled(steps, shape, record) {
                Ok(left) => left,
                Err(what) => return say(&what),
            };
            if let Ok(lp) = drawn
                && let Err(what) = retrims_agree(shape, record, lp)
            {
                return say(&what);
            }
            let continues = shape.continues();
            let mut disagrees = || {
                (0..continues.len()).find(|&k| match drawn {
                    Ok(lp) => !joint_agrees(r, steps, shape, lp, k),
                    Err(chain) => !path_joint_agrees(steps, shape, chain, k),
                })
            };
            if let Some(k) = generic.then(&mut disagrees).flatten() {
                return say(&format!(
                    "the shape says piece {k} continues the one before it ({}), against the \
                     replay's construction: {continues:?}",
                    continues[k]
                ));
            }
            let mut kinds = [0; KINDS];
            if generic {
                let pieces = shape.pieces();
                for k in (0..continues.len()).filter(|&k| continues[k]) {
                    kinds[kind(steps, pieces[k], k) as usize] += 1;
                }
            }
            Ok(Compared::Drawn(kinds, left))
        }
        (_, Err((_, ReplayErrorKind::Path(e)))) if e.kind() == PathErrorKind::ScheduleDisagrees => {
            say("the replay disagrees with the walk's schedule")
        }
        (_, Err((step, ReplayErrorKind::Transition { state, verb }))) => match shape {
            Err(ShapeFault {
                step: s,
                state: t,
                kind: ShapeFaultKind::Lattice { verb: v },
            }) if s == *step && t == *state && v == *verb => Ok(Compared::Lattice(verb.is_none())),
            _ => say("the replay refuses on the lattice"),
        },
        (_, Err((step, ReplayErrorKind::Path(e)))) if ORDER.contains(&e.kind()) => match shape {
            Err(ShapeFault {
                step: s,
                kind: ShapeFaultKind::Order(f),
                ..
            }) if s == *step && f.kind() == e.kind() => Ok(Compared::Order),
            _ => say("the replay refuses the order"),
        },
        (
            Err(ShapeFault {
                step,
                kind: ShapeFaultKind::Order(f),
                ..
            }),
            _,
        ) => match &replayed_at {
            Err((s, ReplayErrorKind::Path(e))) if s == step && e.kind() == f.kind() => {
                Ok(Compared::Order)
            }
            // A value refused an earlier step: nothing reached this one.
            Err((s, _)) if s < step => Ok(Compared::Geometry),
            // A value the step reads refused it before its order was
            // asked; at some other values the order refusal stands.
            Err((s, ReplayErrorKind::Path(_)))
                if s == step
                    && redraws(r, steps, end)
                        .iter()
                        .flatten()
                        .any(|(s, e)| s == step && e.kind() == f.kind()) =>
            {
                Ok(Compared::Order)
            }
            _ => say("the shape refuses an order the replay does not refuse there in its class"),
        },
        (Ok(_) | Err(ShapeFault { .. }), Err((step, ReplayErrorKind::Path(e))))
            if zero_chord(e)
                && redraws(r, steps, end)
                    .iter()
                    .all(|at| at.as_ref().is_some_and(|(s, e)| s == step && zero_chord(e))) =>
        {
            say("the replay refuses a degenerate chord at every value, and the shape passes it")
        }
        (
            Err(ShapeFault {
                kind: ShapeFaultKind::Lattice { .. },
                ..
            }),
            Ok(_),
        ) => say("the shape refuses a chain that the replay draws"),
        (Ok(shape), Err((_, ReplayErrorKind::Path(e)))) => match window_holds(shape, e) {
            Ok(true) => Ok(Compared::Window),
            Ok(false) => Ok(Compared::Geometry),
            Err(what) => say(&what),
        },
        // A geometry refusal: nothing to compare.
        _ => Ok(Compared::Geometry),
    }
}

/// **The walk of a chain as far as it goes is the whole walk's**: where
/// the chain closes, its shape, and nothing stops it; where it does not,
/// what [`chain_shape`] refuses it with, over the shape of the steps
/// before that one. Every piece that a leg end before the stop has drawn
/// by the replay is in it, since those are the pieces a name is told
/// against.
fn so_far_agrees(steps: &[Step<f64>]) -> Result<(), String> {
    let forms: Vec<StepForm> = steps.iter().map(Step::form).collect();
    let (shape, stopped) = chain_so_far(&forms);
    let whole = match (chain_shape(&forms), stopped) {
        (Ok(whole), None) => whole == shape,
        (Err(fault), Some(stopped)) => {
            fault == stopped && chain_so_far(&forms[..fault.step]).0 == shape
        }
        _ => false,
    };
    if !whole {
        return Err(format!(
            "the walk so far is another walk: {steps:?}\n{shape:?}"
        ));
    }
    let reached = stopped.map_or(steps.len(), |fault| fault.step);
    for end in 1..=reached {
        if let Ok((_, record)) = replay_open_recording(&steps[..end], Tol::witness())
            && let Some(lost) = (record.pieces.iter()).find(|p| !shape.pieces().contains(p))
        {
            return Err(format!(
                "the steps before {end} draw {lost}, which the walk so far does not hold: \
                 {steps:?}\n{shape:?}"
            ));
        }
    }
    Ok(())
}

/// **`spec` leaving along the heading that `steps` bind**, where its mode
/// fixes its own departure: the arc along that heading to a random end, or
/// home, written in that mode. Random data leave along a heading at no
/// value, so the check would refuse every one. `None` for a mode that takes
/// the heading, and where no such arc is drawn.
fn aimed(r: &mut Rng, steps: &[Step<f64>], spec: ArcData<f64>) -> Option<ArcData<f64>> {
    let (ArcData::Bulge { target, .. }
    | ArcData::Via { target, .. }
    | ArcData::Center { target, .. }) = spec
    else {
        return None;
    };
    let along = |to: Point2<f64>| {
        let end = Step::ArcTo(ArcData::End {
            target: Target::Point(to),
        });
        replay_open(&[steps, &[end]].concat(), Tol::witness()).ok()
    };
    let p = pt(r);
    let path = match target {
        Target::Point(_) => along(p)?,
        Target::Start | Target::StartArriving => along(along(p)?.start())?,
    };
    let leg = path.legs().last()?;
    let Segment::Arc(arc) = leg.segment.segment() else {
        return None;
    };
    let target = match target {
        Target::Point(_) => Target::Point(p),
        closing => closing,
    };
    crate::common::self_aiming_arcs(arc.centre, leg.from, arc.sweep, target)
        .into_iter()
        .find(|arc| arc.mode() == spec.mode())
}

/// The next step of a chain grown at `state` after `steps`: a verb
/// the table admits there, steered half the time (at the entry to
/// `start`, which goes on where a whole loop does not, and past it to a
/// continuation, [`continuing`]), and an arc leg toward its heading ([`aimed`]).
fn grown(r: &mut Rng, state: TipState, steps: &[Step<f64>]) -> Step<f64> {
    let verbs: Vec<Verb> = state.verbs().collect();
    let steered = continuing(state, steps.last());
    let next = match r.below(4) {
        0 | 1 if state == TipState::Entry => step(r, Verb::Start, state),
        0 | 1 if !steered.is_empty() => {
            let verb = steered[r.below(steered.len())];
            step(r, verb, state)
        }
        2 if state == TipState::DirectedPoint => Step::LineTo(Target::Start),
        _ => {
            let verb = verbs[r.below(verbs.len())];
            step(r, verb, state)
        }
    };
    match next {
        Step::ArcTo(spec)
            if matches!(state, TipState::DirectedPlain | TipState::DirectedIncoming)
                && r.below(4) > 0 =>
        {
            Step::ArcTo(aimed(r, steps, spec).unwrap_or(spec))
        }
        next => next,
    }
}

/// The state `steps` leave the tip at where the chain may grow: it
/// ends open on the lattice and does not close. `None` where it is done.
fn grows(steps: &[Step<f64>]) -> Option<TipState> {
    let forms: Vec<StepForm> = steps.iter().map(Step::form).collect();
    match (chain_shape(&forms), replay(steps, Tol::witness())) {
        (
            Err(ShapeFault {
                step,
                state,
                kind: ShapeFaultKind::Lattice { verb: None },
            }),
            Err(_),
        ) if step == steps.len() => Some(state),
        _ => None,
    }
}

#[test]
fn a_chains_shape_walks_what_its_replay_walks() {
    let mut r = test_utils::fuzz::start("chain-shape-random");
    walks_alike(&mut r, test_utils::fuzz::scaled(4_000));
}

/// The search of [`a_chains_shape_walks_what_its_replay_walks`] over
/// `chains` chains; how many it compared closed, open, refused for order
/// and refused at a fillet's window.
fn walks_alike(r: &mut Rng, chains: usize) -> [usize; 4] {
    let (mut closed, mut orders, mut open, mut open_orders, mut undrawn) = (0, 0, 0, 0, 0);
    let mut windows = 0;
    let mut continuing_joints = [0; KINDS];
    for _ in 0..chains {
        let mut steps: Vec<Step<f64>> = Vec::new();
        let mut state = TipState::Entry;
        for _ in 0..9 {
            steps.push(grown(r, state, &steps));
            // A step after one that stops the walk changes nothing.
            let mut after = steps.clone();
            after.push(steps[r.below(steps.len())]);
            for steps in [&steps, &after] {
                if let Err(what) = so_far_agrees(steps) {
                    panic!("{what}\n{}", test_utils::fuzz::replay());
                }
            }
            match compare(r, &steps, End::Path) {
                Ok(Compared::Drawn(_, left)) => {
                    open += 1;
                    undrawn += left;
                }
                Ok(Compared::Order) => open_orders += 1,
                Ok(Compared::Window) => windows += 1,
                Ok(Compared::Lattice(_) | Compared::Geometry) => {}
                Err(what) => panic!("{what}\n{}", test_utils::fuzz::replay()),
            }
            match compare(r, &steps, End::Loop) {
                Ok(Compared::Drawn(kinds, left)) => {
                    closed += 1;
                    undrawn += left;
                    for (n, k) in continuing_joints.iter_mut().zip(kinds) {
                        *n += k;
                    }
                }
                Ok(Compared::Order) => orders += 1,
                Ok(Compared::Window) => windows += 1,
                Ok(Compared::Lattice(_) | Compared::Geometry) => {}
                Err(what) => panic!("{what}\n{}", test_utils::fuzz::replay()),
            }
            let Some(next) = grows(&steps) else { break };
            state = next;
        }
    }
    eprintln!(
        "[chain-shape-random] continuing joints held, by construction: {continuing_joints:?}; \
         scheduled pieces a fit left undrawn: {undrawn}; order refusals of a path: {open_orders}"
    );
    [closed, open, orders, windows]
}

/// **A chain is wrong only where nothing written next makes it right**
/// ([`profile::path::prefix::Short`]): of a chain that replays, as a
/// loop or as a path, no prefix is wrong read as the same. Red if a
/// prefix's own end, or the anchor its last side is drawn to, refuses
/// what a later step settles.
#[test]
fn no_prefix_of_a_chain_that_replays_is_wrong() {
    let mut r = test_utils::fuzz::start("chain-prefix-verdict");
    prefixes_stand(&mut r, test_utils::fuzz::scaled(4_000));
}

/// The search of [`no_prefix_of_a_chain_that_replays_is_wrong`] over
/// `chains` chains; how many prefixes it held of loops and of paths.
fn prefixes_stand(r: &mut Rng, chains: usize) -> [usize; 2] {
    use profile::path::prefix::{read_loop, read_path};
    let tol = Tol::witness();
    let mut held = [0, 0];
    for _ in 0..chains {
        let mut steps: Vec<Step<f64>> = Vec::new();
        let mut state = TipState::Entry;
        for _ in 0..9 {
            steps.push(grown(r, state, &steps));
            let short = |end: usize, whole: usize| match whole {
                0 => read_loop(&steps[..end], tol).err(),
                _ => read_path(&steps[..end], tol).err(),
            };
            for (whole, held) in held.iter_mut().enumerate() {
                if short(steps.len(), whole).is_some() {
                    continue;
                }
                *held += steps.len() - 1;
                for end in 1..steps.len() {
                    if let Some(short) = short(end, whole).filter(|short| !short.is_unfinished()) {
                        panic!(
                            "{steps:?} replays, and its first {end} steps are wrong: {}\n{}",
                            short.refused,
                            test_utils::fuzz::replay()
                        );
                    }
                }
            }
            let Some(next) = grows(&steps) else { break };
            state = next;
        }
    }
    held
}

/// **Every construction that continues a carrier, at random values**: a
/// counterexample search over chains built to close with one continuation
/// in them — a box whose bottom side is a leg and a continuation of it
/// (`.tangent()`, then a `line`, a `line_to` or a fillet's run in into the
/// right side), or a circle cut at stations — each joint held against the
/// replay's construction ([`joint_agrees`]). The random chains above reach
/// the straight continuations a few times a run; this reaches each a few
/// hundred times, and asserts it did.
#[test]
fn every_continuing_construction_is_the_replays_at_random_values() {
    let mut r = test_utils::fuzz::start("chain-shape-continuations");
    continuations_agree(&mut r, test_utils::fuzz::scaled(1_000));
}

/// The search of
/// [`every_continuing_construction_is_the_replays_at_random_values`] over
/// `chains` chains; how many joints it held of each construction.
fn continuations_agree(r: &mut Rng, chains: usize) -> [usize; KINDS] {
    let mut held = [0; KINDS];
    for _ in 0..chains {
        let o = Point2::new(r.range(-5.0, 5.0), r.range(-5.0, 5.0));
        let (a, b, h) = (r.range(0.5, 3.0), r.range(0.5, 3.0), r.range(0.5, 3.0));
        let corner = Point2::new(o.x + a + b, o.y);
        let north = Step::Toward { dx: 0.0, dy: 1.0 };
        let mut steps = vec![
            Step::Start(o),
            Step::Toward { dx: 1.0, dy: 0.0 },
            Step::Line(a),
        ];
        // Every construction but the seam, which no box here closes onto.
        match r.below(Kind::Seam as usize) {
            0 => steps.extend([Step::Tangent, Step::Line(b), north, Step::Line(h)]),
            1 => steps.extend([
                Step::Tangent,
                Step::LineTo(Target::Point(corner)),
                north,
                Step::Line(h),
            ]),
            2 => {
                let radius = r.range(0.1, 0.9) * b.min(h);
                steps.extend([
                    Step::Tangent,
                    Step::Fillet { radius },
                    north,
                    Step::At(Point2::new(corner.x, corner.y + radius)),
                    Step::Line(h - radius),
                ]);
            }
            _ => {
                let (centre, radius) = (o, r.range(0.5, 2.0));
                steps = vec![match r.below(2) {
                    0 => Step::Circle { centre, radius },
                    _ => Step::CircleSplit {
                        centre,
                        radius,
                        n: 2 + r.below(5),
                        phase: r.range(-3.0, 3.0),
                    },
                }];
            }
        }
        if steps.len() > 1 {
            steps.extend([
                Step::LineTo(Target::Point(Point2::new(o.x, o.y + h))),
                Step::LineTo(Target::Start),
            ]);
        }
        let forms: Vec<StepForm> = steps.iter().map(Step::form).collect();
        let shape = chain_shape(&forms).unwrap_or_else(|e| {
            panic!(
                "the shape walks {steps:?}: {e:?}\n{}",
                test_utils::fuzz::replay()
            )
        });
        let (lp, record) = replay_recording(&steps, Tol::witness()).unwrap_or_else(|e| {
            panic!(
                "the chain replays {steps:?}: {e:?}\n{}",
                test_utils::fuzz::replay()
            )
        });
        let (pieces, continues) = (shape.pieces(), shape.continues());
        assert_eq!(
            pieces,
            record.pieces,
            "every piece of {steps:?} is drawn\n{}",
            test_utils::fuzz::replay()
        );
        for k in 0..continues.len() {
            assert!(
                joint_agrees(r, &steps, &shape, &lp, k),
                "joint {k} of {steps:?} is the replay's construction: {continues:?}\n{}",
                test_utils::fuzz::replay()
            );
            if continues[k] {
                held[kind(&steps, pieces[k], k) as usize] += 1;
            }
        }
    }
    held
}

/// **Each order refusal, by name**, at the replay and at the shape
/// alike: the step and the class, where a random chain would reach it
/// only by chance. A fused verb's incoming arc from a fillet's open
/// arrival is the replay's own finding of this program (it used to
/// overwrite the open fillet silently); an arc closing on its own entry
/// shares its class with a coincidence of values, so the random rows
/// compare it only through redraws.
#[test]
fn each_order_refusal_refuses_at_the_replay_and_the_shape_alike() {
    let p = Point2::new;
    let east = Step::Toward { dx: 1.0, dy: 0.0 };
    let open_fillet = vec![
        Step::Start(p(0.0, 0.0)),
        east,
        Step::Fillet { radius: 0.5 },
        Step::At(p(4.0, 2.0)),
    ];
    let with = |head: &[Step<f64>], tail: &[Step<f64>]| -> Vec<Step<f64>> {
        head.iter().chain(tail).copied().collect()
    };
    let rows: Vec<(&str, Vec<Step<f64>>, usize, PathErrorKind)> = vec![
        (
            "a fused arc incoming from a fillet's open arrival",
            with(
                &open_fillet,
                &[Step::ArcFillet {
                    spec: ArcData::Via {
                        q: p(5.0, 4.0),
                        target: Target::Point(p(4.0, 6.0)),
                    },
                    radius: 0.5,
                }],
            ),
            4,
            PathErrorKind::ArcLegOnOpenFillet,
        ),
        (
            "an arc leg from a fillet's open arrival",
            with(
                &open_fillet,
                &[Step::ArcTo(ArcData::Via {
                    q: p(5.0, 4.0),
                    target: Target::Point(p(4.0, 6.0)),
                })],
            ),
            4,
            PathErrorKind::ArcLegOnOpenFillet,
        ),
        (
            "arc_onto(StartArriving) from the entry itself",
            vec![
                Step::Start(p(1.0, 2.0)),
                Step::ArcOnto(DirectedTarget::StartArriving),
            ],
            1,
            PathErrorKind::DegenerateArcChord,
        ),
        (
            "arc_onto(Start) from the entry itself",
            vec![
                Step::Start(p(1.0, 2.0)),
                Step::ArcOnto(DirectedTarget::Start {
                    dir: Direction::Toward { dx: 1.0, dy: 0.0 },
                }),
            ],
            1,
            PathErrorKind::DegenerateArcChord,
        ),
        (
            "a bulge arc to the start from the entry itself",
            vec![
                Step::Start(p(1.0, 2.0)),
                Step::ArcTo(ArcData::Bulge {
                    target: Target::Start,
                    b: 0.3,
                }),
            ],
            1,
            PathErrorKind::DegenerateArcChord,
        ),
        (
            "a line to the start from the entry itself",
            vec![Step::Start(p(1.0, 2.0)), Step::LineTo(Target::Start)],
            1,
            PathErrorKind::ClosesWithNothingDrawn,
        ),
        (
            "a line along a heading to the start from the entry itself",
            vec![Step::Start(p(1.0, 2.0)), east, Step::LineTo(Target::Start)],
            2,
            PathErrorKind::ClosesWithNothingDrawn,
        ),
        (
            "a circle split into one arc",
            vec![Step::CircleSplit {
                centre: p(0.0, 0.0),
                radius: 1.0,
                n: 1,
                phase: 0.0,
            }],
            0,
            PathErrorKind::CircleSplitCount,
        ),
    ];
    for (what, steps, at, kind) in rows {
        let forms: Vec<StepForm> = steps.iter().map(Step::form).collect();
        match chain_shape(&forms) {
            Err(ShapeFault {
                step,
                kind: ShapeFaultKind::Order(f),
                ..
            }) => assert_eq!((step, f.kind()), (at, kind), "{what}: the shape"),
            other => panic!("{what}: the shape refuses the order, got {other:?}"),
        }
        match replay(&steps, Tol::witness()).map_err(|e| (e.raised_at(), e.kind)) {
            Err((step, ReplayErrorKind::Path(e))) => {
                assert_eq!((step, e.kind()), (at, kind), "{what}: the replay")
            }
            other => panic!(
                "{what}: the replay refuses the order, got {:?}",
                other.err()
            ),
        }
    }
}

/// **Each joint a chain constructs onto one carrier, by name**: the shape's
/// `continues` on chains that reach each row of it, held against the
/// replay's own construction ([`joint_agrees`]). A straight piece departing
/// along a straight piece's own ray continues it (after `.tangent()`, a
/// line to a length or a point and a fillet's run in off its leg), and so
/// does a straight close declared to arrive tangent, onto a straight first
/// piece; a direction bound by a `turn`, a director or a `line_to`'s target
/// is a corner, as is a line leaving an arc; every station of a circle
/// continues it, as both joints of a lone arc closed by a tangent arc off
/// its own tangent do.
#[test]
fn each_continuation_the_shape_reads_is_the_replays_construction() {
    let p = Point2::new;
    let east = Step::Toward { dx: 1.0, dy: 0.0 };
    let north = Step::Toward { dx: 0.0, dy: 1.0 };
    let close = [
        Step::LineTo(Target::Point(p(0.0, 2.0))),
        Step::LineTo(Target::Start),
    ];
    let side = |middle: &[Step<f64>]| -> Vec<Step<f64>> {
        let mut steps = vec![Step::Start(p(0.0, 0.0)), east, Step::Line(1.0)];
        steps.extend_from_slice(middle);
        steps.extend_from_slice(&[north, Step::Line(2.0)]);
        steps.extend_from_slice(&close);
        steps
    };
    type Row = (&'static str, Vec<Step<f64>>, Vec<bool>);
    let rows: Vec<Row> = vec![
        (
            "a tangent kept",
            side(&[Step::Tangent, Step::Line(1.0)]),
            vec![false, true, false, false, false],
        ),
        (
            "a tangent kept to a point",
            side(&[Step::Tangent, Step::LineTo(Target::Point(p(2.0, 0.0)))]),
            vec![false, true, false, false, false],
        ),
        (
            "a heading written along the side, to a point",
            vec![
                Step::Start(p(0.0, 0.0)),
                east,
                Step::LineTo(Target::Point(p(1.0, 0.0))),
                north,
                Step::LineTo(Target::Point(p(1.0, 2.0))),
                Step::LineTo(Target::Start),
            ],
            vec![false; 3],
        ),
        (
            "a line_to's end continued",
            [
                vec![
                    Step::Start(p(0.0, 0.0)),
                    Step::LineTo(Target::Point(p(1.0, 0.0))),
                    Step::Tangent,
                    Step::Line(1.0),
                    north,
                    Step::Line(2.0),
                ],
                close.to_vec(),
            ]
            .concat(),
            vec![false, true, false, false, false],
        ),
        (
            "a turn",
            side(&[Step::Turn(0.5), Step::Line(1.0)]),
            vec![false; 5],
        ),
        (
            "a fillet's run in off its leg",
            [
                vec![
                    Step::Start(p(0.0, 0.0)),
                    east,
                    Step::Line(1.0),
                    Step::Tangent,
                    Step::Fillet { radius: 0.5 },
                    north,
                    Step::At(p(2.0, 0.5)),
                    Step::Line(1.5),
                ],
                close.to_vec(),
            ]
            .concat(),
            vec![false, true, false, false, false, false],
        ),
        (
            "a fillet opened at the entry",
            [
                vec![
                    Step::Start(p(0.0, 0.0)),
                    east,
                    Step::Fillet { radius: 0.5 },
                    north,
                    Step::FarEndTo(p(2.0, 2.0)),
                ],
                close.to_vec(),
            ]
            .concat(),
            vec![false; 5],
        ),
        (
            "a line off an arc",
            vec![
                Step::Start(p(0.0, 0.0)),
                east,
                Step::ArcTo(ArcData::Sweep {
                    r: 1.0,
                    side: ArcSide::Left,
                    angle: core::f64::consts::FRAC_PI_2,
                }),
                Step::Tangent,
                Step::Line(1.0),
                Step::LineTo(Target::Start),
            ],
            vec![false; 3],
        ),
        (
            "a straight close arriving along a straight first side",
            vec![
                Step::Start(p(0.0, 0.0)),
                east,
                Step::Line(2.0),
                north,
                Step::Line(2.0),
                Step::LineTo(Target::Point(p(-2.0, 0.0))),
                Step::LineTo(Target::StartArriving),
            ],
            vec![true, false, false, false],
        ),
        (
            "a continuation closing along a straight first side",
            vec![
                Step::Start(p(0.0, 0.0)),
                east,
                Step::Line(2.0),
                north,
                Step::Line(2.0),
                Step::LineTo(Target::Point(p(-4.0, 0.0))),
                east,
                Step::Line(2.0),
                Step::Tangent,
                Step::LineTo(Target::StartArriving),
            ],
            vec![true, false, false, false, true],
        ),
        (
            "a straight close arriving along a fillet's straight run in",
            vec![
                Step::Start(p(1.0, -2.0)),
                Step::Toward { dx: 0.0, dy: 0.5 },
                Step::FilletArc {
                    radius: 0.721_729_784_022_532_5,
                    spec: ArcData::Via {
                        q: p(-5.0, 0.0),
                        target: Target::Point(p(1.0, -5.0)),
                    },
                },
                Step::Toward { dx: -1.0, dy: -0.5 },
                Step::LineTo(Target::StartArriving),
            ],
            vec![true, false, false, false],
        ),
        (
            "a split circle",
            vec![Step::CircleSplit {
                centre: p(0.0, 0.0),
                radius: 1.0,
                n: 4,
                phase: 0.0,
            }],
            vec![true; 4],
        ),
        (
            "a circle",
            vec![Step::Circle {
                centre: p(0.0, 0.0),
                radius: 1.0,
            }],
            vec![true; 2],
        ),
        (
            "an arc closed tangent to itself",
            vec![
                Step::Start(p(0.0, 0.0)),
                east,
                Step::ArcTo(ArcData::Sweep {
                    r: 1.0,
                    side: ArcSide::Left,
                    angle: core::f64::consts::FRAC_PI_2,
                }),
                Step::Tangent,
                Step::ArcTo(ArcData::End {
                    target: Target::StartArriving,
                }),
            ],
            vec![true; 2],
        ),
        (
            "an arc closed at corners, back from a bound direction",
            vec![
                Step::Start(p(0.0, 0.0)),
                east,
                Step::ArcTo(ArcData::Sweep {
                    r: 1.0,
                    side: ArcSide::Left,
                    angle: core::f64::consts::FRAC_PI_2,
                }),
                Step::Toward { dx: -1.0, dy: 0.0 },
                Step::ArcTo(ArcData::Bulge {
                    target: Target::Start,
                    b: core::f64::consts::FRAC_PI_8.tan(),
                }),
            ],
            vec![false; 2],
        ),
        (
            "an arc closed tangent to itself by its bulge",
            vec![
                Step::Start(p(0.0, 0.0)),
                east,
                Step::ArcTo(ArcData::Sweep {
                    r: 1.0,
                    side: ArcSide::Left,
                    angle: core::f64::consts::FRAC_PI_2,
                }),
                Step::Tangent,
                Step::ArcTo(ArcData::Bulge {
                    target: Target::StartArriving,
                    b: (3.0 * core::f64::consts::PI / 8.0).tan(),
                }),
            ],
            vec![true; 2],
        ),
        (
            "an arc closed tangent to itself by its through-point",
            vec![
                Step::Start(p(0.0, 0.0)),
                east,
                Step::ArcTo(ArcData::Sweep {
                    r: 1.0,
                    side: ArcSide::Left,
                    angle: core::f64::consts::FRAC_PI_2,
                }),
                Step::Tangent,
                Step::ArcTo(ArcData::Via {
                    q: p(-1.0, 1.0),
                    target: Target::StartArriving,
                }),
            ],
            vec![true; 2],
        ),
        (
            "an arc closed tangent to itself by its centre",
            vec![
                Step::Start(p(0.0, 0.0)),
                east,
                Step::ArcTo(ArcData::Sweep {
                    r: 1.0,
                    side: ArcSide::Left,
                    angle: core::f64::consts::FRAC_PI_2,
                }),
                Step::Tangent,
                Step::ArcTo(ArcData::Center {
                    c: p(0.0, 1.0),
                    winding: ArcSweep::Ccw,
                    target: Target::StartArriving,
                }),
            ],
            vec![true; 2],
        ),
        (
            "an arc closed tangent to itself by its end",
            vec![
                Step::Start(p(0.0, 0.0)),
                east,
                Step::ArcTo(ArcData::Sweep {
                    r: 1.0,
                    side: ArcSide::Left,
                    angle: core::f64::consts::FRAC_PI_2,
                }),
                Step::Tangent,
                Step::ArcTo(ArcData::End {
                    target: Target::StartArriving,
                }),
            ],
            vec![true; 2],
        ),
    ];
    // The redraws a corner the replay put on one circle asks for; no
    // row reaches one, so the seed is never read.
    let mut r = test_utils::fuzz::Rng::from_seed(0);
    for (what, steps, want) in rows {
        let forms: Vec<StepForm> = steps.iter().map(Step::form).collect();
        let shape =
            chain_shape(&forms).unwrap_or_else(|e| panic!("{what}: the shape walks: {e:?}"));
        assert_eq!(shape.continues(), want, "{what}: the shape's continuations");
        let (lp, record) = replay_recording(&steps, Tol::witness())
            .unwrap_or_else(|e| panic!("{what}: the chain replays: {e:?}"));
        assert_eq!(
            shape.pieces(),
            record.pieces,
            "{what}: every piece is drawn"
        );
        for k in 0..want.len() {
            assert!(
                joint_agrees(&mut r, &steps, &shape, &lp, k),
                "{what}: joint {k} is the replay's construction"
            );
        }
    }
}

/// **What a drawn piece lies on**: a straight segment's line, through
/// its ends, an arc's circle, or an ellipse's own.
#[derive(Clone, Copy, Debug)]
enum Carrier {
    Line(Point2<f64>, Point2<f64>),
    Circle(Point2<f64>, f64),
    Ellipse(geom_core::Ellipse2<f64>),
}

impl Carrier {
    fn of(segment: &Segment<f64>, from: Point2<f64>, to: Point2<f64>) -> Self {
        match segment {
            Segment::Line => Self::Line(from, to),
            Segment::Arc(a) => Self::Circle(a.centre, a.radius),
            Segment::Ellipse(e) => Self::Ellipse(*e),
        }
    }

    /// Whether `other` lies on this carrier, to the rounding two
    /// constructions of it leave. A line of no length has no carrier to
    /// hold another against.
    fn holds(self, other: Self) -> bool {
        match (self, other) {
            (Self::Line(p, q), Self::Line(s, t)) => {
                let (dx, dy) = (q.x - p.x, q.y - p.y);
                let len = dx.hypot(dy);
                let off = |u: Point2<f64>| (dx * (u.y - p.y) - dy * (u.x - p.x)).abs() / len;
                let tol = 1e-9 * (1.0 + p.x.abs() + p.y.abs() + len);
                len == 0.0 || (off(s) <= tol && off(t) <= tol)
            }
            (Self::Circle(c, r), Self::Circle(d, q)) => {
                c.distance(d) + (r - q).abs() <= 1e-9 * (1.0 + r)
            }
            (Self::Ellipse(e), Self::Ellipse(f)) => {
                let turn = (e.principal.get() - f.principal.get()).norm();
                let size = (e.semi_u - f.semi_u).abs() + (e.semi_v - f.semi_v).abs();
                e.centre.distance(f.centre) + size + turn * e.semi_max()
                    <= 1e-9 * (1.0 + e.semi_max())
            }
            _ => false,
        }
    }
}

/// The pieces the replay of `steps`, ending at `end`, draws, each with
/// its carrier; `None` where it refuses.
fn carried(steps: &[Step<f64>], end: End) -> Option<Vec<(profile::Piece, Carrier)>> {
    let (pieces, carriers): (Vec<profile::Piece>, Vec<Carrier>) = match end {
        End::Loop => {
            let (lp, record) = replay_recording(steps, Tol::witness()).ok()?;
            let v = lp.vertices();
            let n = v.len();
            let carriers = (lp.segments().iter().enumerate())
                .map(|(k, s)| Carrier::of(&s.segment(), v[k], v[(k + 1) % n]))
                .collect();
            (record.pieces, carriers)
        }
        End::Path => {
            let (chain, record) = replay_open_recording(steps, Tol::witness()).ok()?;
            let carriers = chain
                .legs()
                .map(|l| Carrier::of(&l.segment.segment(), l.from, l.to));
            (record.pieces, carriers.collect())
        }
    };
    assert_eq!(
        pieces.len(),
        carriers.len(),
        "the record of {steps:?} ({end:?}) names one piece per segment"
    );
    Some(pieces.into_iter().zip(carriers).collect())
}

/// **Every step whose verb draws a `Leg` has it** in the schedule, and
/// no other step has one: read off the program's verbs (names README
/// N1, "The role"). The close `.to(Start)` binds the seam fillet's
/// arrival and draws nothing: the side into that fillet is its run in.
/// The count of steps held.
fn legs_named(steps: &[Step<f64>], shape: &profile::ChainShape) -> Result<usize, String> {
    let pieces = shape.pieces();
    for (k, s) in steps.iter().enumerate() {
        let draws = matches!(
            s.form(),
            StepForm::Line
                | StepForm::LineTo(_)
                | StepForm::LineToCoordinate(_)
                | StepForm::ArcTo(_)
                | StepForm::EllipseTo(..)
                | StepForm::ArcOnto(_)
                | StepForm::FarEndTo
        );
        let legs = pieces
            .iter()
            .filter(|p| p.step == k && p.role == profile::PieceRole::Leg)
            .count();
        if legs != usize::from(draws) {
            return Err(format!(
                "step {k} ({s:?}) has {legs} legs in the schedule {pieces:?}, and its verb \
                 draws {}: {steps:?}",
                usize::from(draws)
            ));
        }
    }
    Ok(steps.len())
}

/// **A fillet at a corner renames no other step's piece**: where steps
/// `k - 1` and `k` are `line_to(p)` and `line_to(q)`, the first's leg
/// running from `o`, the chain with them written `angle` (along `o` to
/// `p`), `fillet(r)`, `angle` (along `p` to `q`), `to(q)` rounds the
/// corner at `p`. Wherever the replay draws it, each piece another step
/// owns is a piece the chain drew before, its step moved past the two
/// steps more, on the carrier it lay on before; the fillet's run in
/// lies on the line the first leg did, and the far end's leg on the
/// line the second did. A piece the fillet leaves undrawn says nothing.
/// The count of pieces held.
fn fillet_renames_nothing(
    r: &mut Rng,
    steps: &[Step<f64>],
    end: End,
    before: &[(profile::Piece, Carrier)],
) -> Result<usize, String> {
    use profile::PieceRole as R;
    let leg = |step: usize| {
        before
            .iter()
            .find(|(b, _)| b.step == step && b.role == R::Leg)
            .map(|&(_, c)| c)
    };
    let along = |a: Point2<f64>, b: Point2<f64>| (b.y - a.y).atan2(b.x - a.x);
    let mut held = 0;
    for k in 1..steps.len() {
        let (
            Step::LineTo(Target::Point(p)),
            Step::LineTo(Target::Point(q)),
            Some(into @ Carrier::Line(o, _)),
            Some(out),
        ) = (steps[k - 1], steps[k], leg(k - 1), leg(k))
        else {
            continue;
        };
        if o.equals_exactly(p) || p.equals_exactly(q) {
            continue;
        }
        let mut filleted = steps.to_vec();
        filleted.splice(
            k - 1..=k,
            [
                Step::Angle(along(o, p)),
                Step::Fillet {
                    radius: r.range(0.2, 1.5),
                },
                Step::Angle(along(p, q)),
                Step::FarEndTo(q),
            ],
        );
        let Some(drawn) = carried(&filleted, end) else {
            continue;
        };
        let moved = |b: profile::Piece| profile::Piece {
            step: if b.step > k { b.step + 2 } else { b.step },
            role: b.role,
        };
        for &(piece, on) in &drawn {
            let found = match (piece.step.checked_sub(k - 1), piece.role) {
                (Some(1), R::RunIn) => Some(into),
                (Some(3), R::Leg) => Some(out),
                (Some(0..=3), _) => continue,
                _ => before
                    .iter()
                    .find(|(b, _)| b.step != k - 1 && b.step != k && moved(*b) == piece)
                    .map(|&(_, c)| c),
            };
            match found {
                Some(c) if c.holds(on) => held += 1,
                _ => {
                    return Err(format!(
                        "with the corner at step {k} filleted ({end:?}), {piece} lies on {on:?}, \
                         and before it {found:?}: {filleted:?}"
                    ));
                }
            }
        }
    }
    Ok(held)
}

/// **A piece's name holds still where a fillet rounds a corner**, over
/// random chains: a counterexample search, at every prefix of chains
/// grown as [`a_chains_shape_walks_what_its_replay_walks`] grows them,
/// with a `line_to` two times in three where the table takes one so
/// that corners come often, closed and ended open, of [`legs_named`] and
/// [`fillet_renames_nothing`]. The run asserts it held enough of each
/// that a generator change cannot leave it vacuous.
#[test]
fn a_fillet_at_a_corner_renames_no_other_steps_piece() {
    let mut r = test_utils::fuzz::start("chain-shape-fillet-at-a-corner");
    fillets_rename_nothing(&mut r, test_utils::fuzz::scaled(1_000));
}

/// The search of [`a_fillet_at_a_corner_renames_no_other_steps_piece`]
/// over `chains` chains; how many steps' legs it held, and how many pieces
/// under a filleted corner.
fn fillets_rename_nothing(r: &mut Rng, chains: usize) -> [usize; 2] {
    let (mut legs, mut held) = (0, 0);
    for _ in 0..chains {
        let mut steps: Vec<Step<f64>> = Vec::new();
        let mut state = TipState::Entry;
        for _ in 0..9 {
            let corner = state.verbs().any(|v| v == Verb::LineTo) && r.below(3) < 2;
            steps.push(match corner {
                true if r.below(4) == 0 => Step::LineTo(Target::Start),
                true => Step::LineTo(Target::Point(pt(r))),
                false => grown(r, state, &steps),
            });
            let forms: Vec<StepForm> = steps.iter().map(Step::form).collect();
            for end in [End::Path, End::Loop] {
                let shape = match end {
                    End::Loop => chain_shape(&forms),
                    End::Path => path_shape(&forms),
                };
                let Ok(shape) = shape else { continue };
                let fail = |what: String| panic!("{what}\n{}", test_utils::fuzz::replay());
                legs += legs_named(&steps, &shape).unwrap_or_else(fail);
                if let Some(before) = carried(&steps, end) {
                    held += fillet_renames_nothing(r, &steps, end, &before).unwrap_or_else(fail);
                }
            }
            let Some(next) = grows(&steps) else { break };
            state = next;
        }
    }
    [legs, held]
}

/// **The chains the search found disagreeing, pinned.** A straight
/// close declared to arrive tangent (`Start.arrives_tangent()`) onto a
/// straight first piece continues it, a leg or a fillet's run in; a
/// `line_to` onto the point the tip holds draws no leg, so the replay
/// refuses it as one of no length rather than keep it and read a
/// stand-in ray off it, at a chain's first leg as after another; a
/// bulge arc onto the tip, which the search cannot tell from a corner,
/// is refused for its zero chord alike.
#[test]
fn each_chain_the_search_found_is_compared_alike() {
    let p = Point2::new;
    let on_the_tip = |at: Point2<f64>, rest: &[Step<f64>]| -> Vec<Step<f64>> {
        [
            vec![Step::Start(at), Step::LineTo(Target::Point(at))],
            rest.to_vec(),
        ]
        .concat()
    };
    // Each row: the seed that found it, how the chain ends, the chain,
    // and either which pieces the shape says continue the one before
    // where the replay draws the chain, or the step the replay refuses
    // for a chord of no length and how.
    type Row = (
        &'static str,
        End,
        Vec<Step<f64>>,
        Result<Vec<bool>, (usize, PathErrorKind)>,
    );
    let leg = |at| Err((at, PathErrorKind::NonpositiveLeg));
    let bulge = |b: f64, to: Point2<f64>| {
        Step::ArcTo(ArcData::Bulge {
            target: Target::Point(to),
            b,
        })
    };
    let rows: Vec<Row> = vec![
        (
            "0xcf882d40c459f94b",
            End::Loop,
            vec![
                Step::Start(p(-4.0, -2.0)),
                Step::Toward { dx: -1.0, dy: 0.5 },
                Step::Line(0.873_674_174_975_456_9),
                Step::Angle(core::f64::consts::FRAC_PI_4),
                Step::ArcTo(ArcData::End {
                    target: Target::Point(p(2.0, -5.0)),
                }),
                Step::LineTo(Target::StartArriving),
            ],
            Ok(vec![true, false, false]),
        ),
        (
            "0x7df3af42a0e9010d",
            End::Loop,
            vec![
                Step::Start(p(1.0, -2.0)),
                Step::Toward { dx: 0.0, dy: 0.5 },
                Step::FilletArc {
                    radius: 0.721_729_784_022_532_5,
                    spec: ArcData::Via {
                        q: p(-5.0, 0.0),
                        target: Target::Point(p(1.0, -5.0)),
                    },
                },
                Step::Toward { dx: -1.0, dy: -0.5 },
                Step::LineTo(Target::StartArriving),
            ],
            Ok(vec![true, false, false, false]),
        ),
        (
            "0xee83961c89a3c19d",
            End::Loop,
            on_the_tip(
                p(4.0, 5.0),
                &[
                    Step::Tangent,
                    Step::Line(2.0),
                    Step::LineTo(Target::Point(p(4.0, 7.0))),
                    Step::LineTo(Target::Start),
                ],
            ),
            leg(1),
        ),
        (
            "0x94118b6453c515e5",
            End::Path,
            on_the_tip(p(-4.0, 1.0), &[Step::Tangent, Step::Line(1.99)]),
            leg(1),
        ),
        (
            "0x752091cd9381dd7a",
            End::Path,
            on_the_tip(p(0.0, -1.0), &[Step::Tangent, Step::Line(0.70)]),
            leg(1),
        ),
        (
            "0xabe4cee9020d1dd1",
            End::Path,
            on_the_tip(p(2.0, -5.0), &[Step::Tangent, Step::Line(2.87)]),
            leg(1),
        ),
        (
            "a line_to onto the tip after a leg",
            End::Path,
            vec![
                Step::Start(p(0.0, 0.0)),
                Step::Angle(0.0),
                Step::Line(1.0),
                Step::LineTo(Target::Point(p(1.0, 0.0))),
            ],
            leg(3),
        ),
        (
            "a closing line_to whose chord is exactly zero",
            End::Loop,
            vec![
                Step::Start(p(0.0, 0.0)),
                Step::Angle(0.0),
                Step::Line(2.0),
                Step::LineTo(Target::Point(p(2.0, 2.0))),
                Step::LineTo(Target::Point(p(0.0, 0.0))),
                Step::LineTo(Target::Start),
            ],
            leg(5),
        ),
        (
            "a bulge arc onto the tip as a chain's first leg",
            End::Path,
            vec![
                Step::Start(p(0.0, 0.0)),
                bulge(0.5, p(0.0, 0.0)),
                Step::Tangent,
                Step::Line(1.0),
            ],
            Err((1, PathErrorKind::DegenerateArcChord)),
        ),
        (
            "a bulge of zero onto the tip after a leg",
            End::Path,
            vec![
                Step::Start(p(0.0, 0.0)),
                Step::Angle(0.0),
                Step::Line(1.0),
                bulge(0.0, p(1.0, 0.0)),
            ],
            Err((3, PathErrorKind::DegenerateArcChord)),
        ),
    ];
    // The rng feeds the redraws that ask whether a zero arc chord is
    // refused at every value (the two bulge rows): a row is a fixture,
    // so the seed is fixed, and a redraw lands its arc's ends on one
    // point at most once in 121 draws, so no seed redraws all there.
    let mut r = test_utils::fuzz::Rng::from_seed(0);
    for (what, end, steps, expected) in rows {
        let compared = compare(&mut r, &steps, end);
        match (expected, compared) {
            (Ok(continues), Ok(Compared::Drawn(..))) => {
                let forms: Vec<StepForm> = steps.iter().map(Step::form).collect();
                let shape = chain_shape(&forms).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                assert_eq!(
                    shape.continues(),
                    continues,
                    "{what}: the seam continues the first piece, and no other piece continues"
                );
            }
            (Err((at, kind)), Ok(Compared::Geometry)) => {
                let refused = refusal(&steps, end);
                let named = matches!(
                    &refused,
                    Some((s, ReplayErrorKind::Path(e))) if *s == at && e.kind() == kind
                );
                assert!(
                    named,
                    "{what}: the replay refuses the chord of no length at step {at} as {kind:?}: \
                     {refused:?}"
                );
            }
            (_, compared) => panic!("{what}: the comparison reached {compared:?}"),
        }
    }
}

/// **The searches above reach what they are about.** Each runs over chains
/// drawn at a fixed seed, so the counts are a fixture's at a given ε and
/// each floor stands well under what the seed gives: a generator that
/// stopped reaching one of these leaves a search vacuous, and reds here.
#[test]
fn the_random_chains_reach_what_the_searches_hold() {
    let r = &mut Rng::from_seed(0);
    let chains = 2_000;
    let held = [
        (
            "closed, open, order and window",
            walks_alike(r, chains).to_vec(),
            vec![250, 50, 250, 50],
        ),
        (
            "prefixes of loops and of paths",
            prefixes_stand(r, chains).to_vec(),
            vec![20, 50],
        ),
        (
            "continuing joints by construction",
            // The seam is closed onto by no chain of this search.
            continuations_agree(r, chains)[..Kind::Seam as usize].to_vec(),
            vec![100; Kind::Seam as usize],
        ),
        (
            "legs, and pieces under a filleted corner",
            fillets_rename_nothing(r, chains).to_vec(),
            vec![1_000, 200],
        ),
    ];
    for (what, held, floors) in held {
        eprintln!("[chain-shape-random] {what}: {held:?} over {chains} chains");
        assert!(
            held.iter().zip(&floors).all(|(held, floor)| held >= floor),
            "{what}: {held:?} over {chains} chains, under {floors:?}"
        );
    }
}
