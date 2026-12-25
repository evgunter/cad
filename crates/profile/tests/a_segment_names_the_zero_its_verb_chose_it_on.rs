//! **A segment names the Zero its verb chose it on.** A fillet whose
//! offset carriers are tangent, one that springs off its leg's end, and a
//! tangent arc whose target is on the departure ray, sharp or rounded, are
//! each a segment
//! the general construction does not write, taken because a margin read
//! Zero, and nothing in the loop states that margin. So the segment's
//! numbers carry it (`geom_core::sym::resting`), and a proof that reads
//! them answers for it (`docs/DESIGN.md` `[coincidence.structural]`).
//!
//! Each row draws one loop twice: with the number that puts it there a
//! variable, where a segment rests on something open, and written, where
//! none does. Red where the verb drops the Zero.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::result_large_err
)]

use crate::common::tol;
use geom_core::sym::deferred::{rests_or_why, with_deferred_session};
use geom_core::sym::resting::Rests;
use geom_core::{ParamSymbol, Point2, Real, Sym, SymBudget, SymRetry, SymRules};
use profile::{ArcSweep, Center, ClosedLoop, ConstructedSegment, End, Open, PathError, Start};

type S = Sym<f64>;

fn lit(x: f64) -> S {
    S::from_f64(x)
}

fn pt(x: S, y: S) -> Point2<S> {
    Point2::new(x, y)
}

/// The segments of the loop `drawn` closes at an offset of zero that rest
/// on something open, the offset a variable or written.
fn open_segments(
    drawn: impl Fn(S) -> Result<ClosedLoop<S>, PathError<S>>,
    variable: bool,
) -> usize {
    let budget = SymBudget {
        max_terms: 512,
        max_degree: 128,
    };
    with_deferred_session(budget, SymRules::shipped(), SymRetry::none(), || {
        let off = if variable {
            S::param(ParamSymbol::new(test_utils::symbol_id("off")), 0.0)
        } else {
            lit(0.0)
        };
        let loop_ = drawn(off).unwrap().loop_;
        let open = |s: &ConstructedSegment<S>| {
            let rests = match s {
                ConstructedSegment::Line { stride } => Rests::of_all(&stride.director()),
                ConstructedSegment::Arc { arc, .. } => Rests::of_all(arc),
                ConstructedSegment::Ellipse { ellipse } => Rests::of_all(ellipse),
            };
            rests_or_why(rests).is_err()
        };
        loop_.segments().iter().filter(|s| open(s)).count()
    })
    .0
}

fn rests_on_its_offset(drawn: impl Fn(S) -> Result<ClosedLoop<S>, PathError<S>>, segments: usize) {
    let open = [true, false].map(|v| open_segments(&drawn, v));
    assert_eq!(open, [segments, 0]);
}

/// Up the line `x = ½ + off` into the unit circle travelled clockwise,
/// rounded by a quarter: the fillet's centre is on the offset line and
/// circle only where the two touch. The circle's own arc leaves the
/// fillet's end, so it rests on that too.
#[test]
fn a_fillet_on_touching_offsets_rests_on_the_touch() {
    rests_on_its_offset(
        |off| {
            Open.at(pt(lit(0.5) + off, lit(-0.5)))
                .toward(lit(0.0), lit(1.0), tol())?
                .fillet_arc(
                    lit(0.25),
                    Center {
                        c: pt(lit(0.0), lit(0.0)),
                        winding: ArcSweep::Cw,
                        p: pt(lit(0.0), lit(-1.0)),
                    },
                    tol(),
                )?
                .line_to(Start, tol())
        },
        2,
    );
}

/// The same corner rounded by an eighth, the line drawn to the point the
/// fillet leaves it at: the fillet springs off the line's end, and is
/// tangent to the circle there only where that end is that point.
#[test]
fn a_fillet_that_springs_off_its_legs_end_rests_on_the_fit() {
    rests_on_its_offset(
        |off| {
            Open.at(pt(lit(0.5), lit(-0.5)))
                .toward(lit(0.0), lit(1.0), tol())?
                .line(lit(0.5) + lit(0.375).sqrt() + off, tol())?
                .tangent()
                .fillet_arc(
                    lit(0.125),
                    Center {
                        c: pt(lit(0.0), lit(0.0)),
                        winding: ArcSweep::Cw,
                        p: pt(lit(0.0), lit(-1.0)),
                    },
                    tol(),
                )?
                .line_to(Start, tol())
        },
        2,
    );
}

/// A tangent arc to a target on its departure ray is the straight
/// segment only while the target is on it.
#[test]
fn a_tangent_arc_drawn_as_a_line_rests_on_its_target_being_ahead() {
    rests_on_its_offset(
        |off| {
            Open.at(pt(lit(0.0), lit(0.0)))
                .toward(lit(1.0), lit(0.0), tol())?
                .arc_to(
                    End {
                        p: pt(lit(1.0), off),
                    },
                    tol(),
                )?
                .line_to(pt(lit(1.0), lit(1.0)), tol())?
                .line_to(Start, tol())
        },
        1,
    );
}

/// The same arc rounded: its side is the departure ray, and the fillet's
/// arc is tangent to that ray, only while the target is on it.
#[test]
fn a_fused_tangent_arc_drawn_as_a_line_rests_on_its_target_being_ahead() {
    rests_on_its_offset(
        |off| {
            Open.at(pt(lit(0.0), lit(0.0)))
                .toward(lit(1.0), lit(0.0), tol())?
                .arc_fillet(
                    End {
                        p: pt(lit(1.0), off),
                    },
                    lit(0.25),
                    tol(),
                )?
                .toward(lit(0.0), lit(1.0), tol())?
                .to(pt(lit(2.0), lit(1.0)), tol())?
                .line_to(Start, tol())
        },
        2,
    );
}
