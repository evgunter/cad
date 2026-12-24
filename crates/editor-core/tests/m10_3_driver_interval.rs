//! **The E6 subdivision driver** — the leaf protocol, the receipt, the
//! accounting, and the fixtures the unit exists to answer.
//!
//! Everything here goes through the public doors a consumer has:
//! `analyzed_box` for the box, `drive` for the verdict, the verdict's
//! own accessors for the answer. Nothing reaches past them.
//!
//! # The widths were in ε, and the symbolic tier moved them
//!
//! Until ERROR-DESIGN E12 every box below was sized as a multiple of the
//! run's ε, and that was the M10-3 unit's headline finding. The reason:
//! the certification predicates the kernel runs on a replayed body are
//! *identities* — an edge's endpoint lies ON its carrier, a side plane is
//! cosurface with its neighbour — whose margin is exactly zero in real
//! arithmetic and whose INTERVAL enclosure is `[0, c·w]` for a box of
//! width `w`, because the two sides of the identity share the parameter
//! and interval arithmetic cannot see that they cancel. A leaf became
//! fully definite only once its own width was a fraction of ε, so a
//! MACROSCOPIC tolerance box — a ±0.05 band on a 1.0 nominal, `10^8 ε`
//! wide — needed about 30 bisections against a shipped per-axis depth
//! budget of 24, and came back as priced `Budget` mass.
//!
//! **The symbolic identity tier discharges those identities as
//! identities** (`geom_core::sym`): a margin whose expression is
//! identically zero in the document's parameters decides `Zero` before
//! any enclosure is consulted, at any width. So the widening they caused
//! is gone, the two rows that pinned it are re-cut the other way round
//! (`a_macroscopic_box_certifies_at_the_shipped_depth_budget` and
//! `the_certification_width_is_no_longer_bounded_by_epsilon`), and what
//! bounds a box now is real geometry — a flip, a genuine sliver — rather
//! than an enclosure that could not see through an identity.
//!
//! **The ε-scaled boxes below are kept where they are still the
//! subject.** A terminal sliver is a statement about the band and has
//! no other scale to be stated at; the slab at `20ε ± 40ε` straddles
//! that band. The planted flip is a profile vertex passing through
//! collinear ([`notch`]), at the scale of the part. Only the rows whose
//! subject WAS the widening moved.
//!
//! `the_pair_with_its_rules_off_decides_every_decision_numerically`
//! keeps the old answer visible: the macroscopic slab at the pair at a
//! zero budget comes back exactly as this unit pinned it.
//!
//! The `[0, c·w]` widening class is issue #1191's, observed on a
//! different family of predicates; that issue is the class's home and
//! this file consumes it. The by-shape sweep for its siblings, its
//! commands and its blind spots are in M10-3's PR and re-run in M10-7's,
//! where the 57 names it published are classified.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use std::collections::BTreeMap;
use std::sync::Arc;

use editor_core::UnitSym;
use editor_core::VarId;
use editor_core::analysis::{
    AnalysisPolicy, AnalyzedBox, BoxAxis, ParamBox, analyzed_box, var_env_over,
};
use editor_core::drive::{
    BudgetKind, DEFAULT_MAX_DEPTH, Deciding, DriveConfig, DriveRefusal, FlipEvidence, ReasonClass,
    RefusalReason, SymbolicDials, Turn, VerdictVector, drive,
};
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, Dimension, Distribution, DocEdit, EvalOptions, Evaluation, Formula, FreeVar,
    LoopProgram, Node, NodeErrorKind, ProfileDoc, ProfileProgram, VarName, expr::ParamValue,
    resolve::RunStatus,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Sym, Tol};

use fixture::{Recorder, len};

fn eps() -> f64 {
    Tol::witness().eps()
}

fn name(n: &'static str) -> VarName {
    VarName::from_static(n)
}

pub(crate) fn param(n: &'static str) -> Formula {
    Formula::named(name(n), Dimension::Length)
}

pub(crate) fn uniform(w: f64) -> Distribution {
    Distribution::Uniform { lo: -w, hi: w }
}

fn config(max_leaves: usize) -> DriveConfig {
    DriveConfig {
        max_leaves,
        ..DriveConfig::default()
    }
}

pub(crate) fn unit_square() -> LoopProgram<Formula> {
    LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])
        .expect("finite square corners")
}

/// **The slab**: a square extruded by a depth that is a document
/// parameter. A depth is signed, so over a box that straddles zero the
/// extrude builds on both sides and refuses definitely only in its
/// coincidence zone.
pub(crate) fn slab(nominal: f64, half: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: name("depth"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: nominal,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(uniform(half)),
        }),
    });
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![unit_square()],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: p.into(),
        distance: param("depth"),
    });
    r.doc
}

/// **The planted-flip fixture**: a unit square whose bottom side has a
/// vertex at its midpoint, the vertex's height a document parameter,
/// extruded, over a box that straddles ZERO.
///
/// The flip is real and it is not a degeneracy of the analysis: below
/// zero the vertex is a convex point and above it a notch, so
/// `profile::Gate::PathJunctionTurn` and the walls' cosurface tests decide the
/// opposite sign and the body is a perfectly good solid built on a
/// different branch. That is exactly the no-flips v1 case — definite,
/// on a different verdict vector, refused as mass rather than
/// analyzed.
/// **Crate-visible since M10-6** (R2's MINOR-14): the accounting
/// golden in `m10_6_ci_rows_interval` is ABOUT this fixture's drive,
/// and it carried a re-derived copy that could silently stop being the
/// same document. One home, so the golden cannot golden something
/// else.
pub(crate) fn notch(nominal: f64, half: f64) -> ProfileDoc {
    notch_with(nominal, uniform(half), param("height"))
}

/// [`notch`] with the parameter's distribution and the vertex's
/// height expression given.
pub(crate) fn notch_with(nominal: f64, dist: Distribution, height: Formula) -> ProfileDoc {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: name("height"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: nominal,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(dist),
        }),
    });
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::polygon_expr([
            [len(0.0), len(0.0)],
            [len(0.5), height],
            [len(1.0), len(0.0)],
            [len(1.0), len(1.0)],
            [len(0.0), len(1.0)],
        ])],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: p.into(),
        distance: len(1.0),
    });
    r.doc
}

/// **The two-parameter fixture**: M10-P's own parametric shape — a
/// plate with a hole whose RADIUS is a document parameter, extruded by
/// a distance that is a SECOND document parameter.
///
/// Both kinds of parameter slot are live at once: the radius feeds
/// profile geometry, reachable only through the lift's guided second
/// pass, and the depth feeds a magnitude slot. Before this unit the
/// first of those reached the interval lane as a constant.
fn two_param_plate(radius: Distribution, depth: Distribution) -> ProfileDoc {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: name("hole_r"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.25,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(radius),
        }),
    });
    r.push(DocEdit::DeclareVar {
        name: name("depth"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.5,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(depth),
        }),
    });
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)])
                .expect("finite plate corners"),
            LoopProgram::Circle {
                centre: [len(1.0), len(1.0)],
                radius: param("hole_r"),
            },
        ],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: p.into(),
        distance: param("depth"),
    });
    r.doc
}

/// **The terminal-sliver fixture**: a block placed by an `Axis` mate
/// onto the line where two planes meet — its top cap's plane, and that
/// plane spun about the cap's front edge by an ANGLE that is a document
/// parameter — so the line's direction, `n × spun(n)`, has the length
/// `|sin(angle)|`.
///
/// The direction's norm is a margin like any other. At the nominal (`20ε`)
/// it is definitely positive, so the witness builds; a leaf whose whole
/// enclosure lands strictly inside `(ε, Kε)` is deciding a quantity
/// that IS in the band, and no amount of narrowing moves it out. That
/// is PR-7's genuine semantic sliver, and the ratified answer is to
/// refuse it rather than refine it.
/// Crate-visible for the same reason [`slab`] is.
pub(crate) fn sliver_axis() -> ProfileDoc {
    use editor_core::Operand;
    use editor_core::pose::{PoseDef, RoleRead};
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: name("axis"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Angle,
            value: 20.0 * eps(),
            display_unit: UnitSym::canonical_for(Dimension::Angle),
            distribution: Some(uniform(15.0 * eps())),
        }),
    });
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![unit_square()],
        ids: Vec::new(),
        on: None,
    }));
    let block = r.insert(Node::Extrude {
        profile: p.into(),
        distance: len(1.0),
    });
    let top = fixture::plane_on(&r.doc, block, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let edge = fixture::axis_on(&r.doc, block, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let spun = RoleRead::plain(Operand::Pose(Box::new(PoseDef::Spin {
        pose: top.clone(),
        about: edge.clone(),
        by: Formula::named(name("axis"), Dimension::Angle),
    })));
    let meet = Operand::Pose(Box::new(PoseDef::Meet { a: top, b: spun }));
    let target = fixture::space(&r.doc, block);
    let placed = editor_core::Placed::of(
        &r.doc,
        vec![fixture::same(edge.read.clone(), meet)],
        Vec::new(),
    );
    r.insert(Node::place(
        editor_core::BodyRead::plain(Operand::Node(block)),
        Operand::Var(target),
        placed.bundle(),
    ));
    r.doc
}

// ---------------------------------------------------------------- door

/// The interval parameter door: a widened axis reaches the lane as a
/// NON-DEGENERATE interval, and a fixed one reaches it as the nominal
/// exactly.
///
/// This is the fact M10-P's seam was blocked on ("nothing reaches
/// `evaluate::<Interval>` with a non-degenerate parameter today"), so
/// it is pinned directly rather than inferred from a driver result.
#[test]
fn the_parameter_door_widens_exactly_the_declared_axes() {
    let doc = two_param_plate(uniform(0.01), uniform(0.0));
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let box_ = ParamBox::of(&analyzed);
    // A span of width binds at the pair inside a symbolic session, and
    // is read there: a value read after its session ends is read as
    // plain `Interval`
    // (`work/readreach/a-sym-value-bound-in-a-session-is-read-after-it-as-plain-interval.md`).
    let (radius, depth) = fixture::in_session(|| {
        let env =
            var_env_over::<Sym<Interval>, _>(&doc, &box_).expect("the box binds at Sym<Interval>");
        let value = |name: &str| match env.bindings[&doc.var_named(name).expect("declared")] {
            ParamValue::Continuous { value, .. } => value.value(),
            ParamValue::Count(_) => panic!("{name} is continuous"),
        };
        (value("hole_r"), value("depth"))
    });
    // The nominal is added in the scalar's own arithmetic, so the
    // enclosure rounds OUTWARD: it contains the true span and is at
    // most an ulp wider on each side, never narrower.
    assert!(radius.lo() <= 0.24 && 0.26 <= radius.hi());
    assert!(radius.hi() - radius.lo() <= 0.02 + 1e-12);
    // A zero-width uniform is a FIXED axis and reaches the lane as the
    // nominal, not as a hair-wide interval.
    assert_eq!((depth.lo(), depth.hi()), (0.5, 0.5));
}

/// **A point scalar cannot carry a widened axis** — `f64`, and
/// `Interval`, which over a span of width would be an enclosure with no
/// expression (ERROR-DESIGN E1, E12) — and says so on every node,
/// naming the scalar and the parameter, rather than quietly answering
/// the nominal build's question. Red while `Interval`'s axis door
/// admitted a span of width.
#[test]
fn a_widened_box_at_a_point_scalar_refuses_naming_the_scalar() {
    fn refused<T: editor_core::OwnRecord + editor_core::analysis::AxisScalar>(
        doc: &ProfileDoc,
        box_: &Arc<ParamBox>,
        scalar: &str,
    ) {
        let Err(err) = var_env_over::<T, _>(doc, box_) else {
            panic!("{scalar}: the box binds");
        };
        let editor_core::analysis::ParamBoxError::AxisUnbound {
            scalar: named,
            why: editor_core::analysis::SpanRefusal::Unrepresentable,
            ..
        } = &err
        else {
            panic!("{scalar}: refused as {err:?}");
        };
        assert_eq!(named, scalar, "the finding names the scalar");
        let said = err.to_string();
        assert!(
            said.contains(&format!("the scalar {scalar} cannot represent")),
            "{scalar}: {said}"
        );
        let opts = EvalOptions {
            param_box: Some(Arc::clone(box_)),
            ..EvalOptions::default()
        };
        let ev = evaluate::<T>(doc, None, &CancelToken::new(), &opts, Tol::witness());
        assert!(!ev.order.is_empty());
        for id in &ev.order {
            assert!(
                matches!(
                    crate::fixture::own_failure(&ev, *id),
                    Some(e) if matches!(e.kind, NodeErrorKind::ParamBox { .. })
                ),
                "{scalar}: node {} did not refuse the box",
                id.0
            );
        }
    }
    let doc = two_param_plate(uniform(0.01), uniform(0.01));
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let box_ = Arc::new(ParamBox::of(&analyzed));
    refused::<f64>(&doc, &box_, "f64");
    refused::<Interval>(&doc, &box_, "Interval");
}

/// **`Interval` at a point builds**: one real at a point is a role the
/// scalar keeps (DESIGN `[scalars]`), so a box whose every axis has no
/// width binds there and the document evaluates.
#[test]
fn a_box_of_no_width_builds_at_interval() {
    let doc = two_param_plate(uniform(0.01), uniform(0.01));
    let mut axes = BTreeMap::new();
    for name in ["hole_r", "depth"] {
        axes.insert(
            doc.var_named(name).expect("declared"),
            BoxAxis::Varying {
                lo: 0.005,
                hi: 0.005,
            },
        );
    }
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::from_axes(axes))),
        ..EvalOptions::default()
    };
    let ev = evaluate::<Interval>(&doc, None, &CancelToken::new(), &opts, Tol::witness());
    assert!(!ev.order.is_empty());
    for id in &ev.order {
        assert!(
            ev.usable(*id).is_ok(),
            "node {} builds at a point: {:?}",
            id.0,
            ev.stand(*id)
        );
    }
}

/// **The pair over a point scalar refuses a named span of width, naming
/// itself**: `Sym<f64>`'s named door builds its value half at `f64`,
/// which has no value for a span of width, so the environment refuses
/// `AxisUnbound` (`Unrepresentable`) naming `Sym<f64>`; a span of no width binds.
/// Red where `Sym<T>`'s named door binds a width `T` has no value for.
#[test]
fn the_pair_over_a_point_scalar_refuses_a_named_span_of_width_naming_itself() {
    let var = editor_core::VarId::new(0, 7);
    assert_eq!(
        <Sym<f64> as editor_core::analysis::AxisScalar>::axis_of(var, -1.0, 1.0).err(),
        Some(editor_core::analysis::SpanRefusal::Unrepresentable)
    );
    assert!(<Sym<f64> as editor_core::analysis::AxisScalar>::axis_of(var, 1.5, 1.5).is_ok());
    let doc = slab(1.0, 0.05);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let Err(editor_core::analysis::ParamBoxError::AxisUnbound {
        scalar,
        why: editor_core::analysis::SpanRefusal::Unrepresentable,
        ..
    }) = var_env_over::<Sym<f64>, _>(&doc, &ParamBox::of(&analyzed))
    else {
        panic!("Sym<f64> binds a span of width");
    };
    assert_eq!(scalar, "Sym<f64>");
}

/// **The pair's named door binds a span of width only inside a
/// symbolic session** (`AxisScalar::axis_of` at `Sym<Interval>`): with
/// none installed it refuses `NeedsSession`, since nothing would read
/// the expression and the run would decide as plain `Interval` over the
/// box (ERROR-DESIGN E1); inside one it binds the parameter symbol; a
/// span of no width binds with or without one. Red if the refusal goes.
#[test]
fn the_pairs_named_door_binds_a_span_of_width_only_in_a_session() {
    use editor_core::analysis::AxisScalar;
    use editor_core::analysis::SpanRefusal;
    let var = VarId::new(0, 7);
    assert_eq!(
        <Sym<Interval> as AxisScalar>::axis_of(var, -1.0, 1.0).err(),
        Some(SpanRefusal::NeedsSession)
    );
    assert!(<Sym<Interval> as AxisScalar>::axis_of(var, 1.5, 1.5).is_ok());
    let inside = fixture::in_session(|| {
        <Sym<Interval> as AxisScalar>::axis_of(var, -1.0, 1.0)
            .map(|v| (v.value().lo(), v.value().hi()))
    });
    assert_eq!(inside, Ok((-1.0, 1.0)));
}

/// **The pair's scoped named door binds a span of width only inside a
/// symbolic session** (`AxisScalar::axis_of_in`, the door a part's
/// variables bind through beside its host's): as
/// [`the_pairs_named_door_binds_a_span_of_width_only_in_a_session`].
/// Red if the refusal goes.
#[test]
fn the_pairs_scoped_named_door_binds_a_span_of_width_only_in_a_session() {
    use editor_core::analysis::AxisScalar;
    use editor_core::analysis::SpanRefusal;
    let var = VarId::new(0, 7);
    assert_eq!(
        <Sym<Interval> as AxisScalar>::axis_of_in(11, var, -1.0, 1.0).err(),
        Some(SpanRefusal::NeedsSession)
    );
    assert!(<Sym<Interval> as AxisScalar>::axis_of_in(11, var, 1.5, 1.5).is_ok());
    let inside = fixture::in_session(|| {
        <Sym<Interval> as AxisScalar>::axis_of_in(11, var, -1.0, 1.0)
            .map(|v| (v.value().lo(), v.value().hi()))
    });
    assert_eq!(inside, Ok((-1.0, 1.0)));
}

/// **A box of width at the pair with no session refuses on every node,
/// naming the scalar and the parameter**: the evaluation's environment
/// (`var_env_over`) answers `AxisUnbound` (`NeedsSession`), whose sentence carries
/// its recourse, rather than an evaluation that reads no expression.
/// Red if the refusal goes.
#[test]
fn a_box_of_width_at_the_pair_with_no_session_refuses_on_every_node() {
    let doc = two_param_plate(uniform(0.01), uniform(0.01));
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::of(&analyzed))),
        ..EvalOptions::default()
    };
    let ev: Evaluation<Sym<Interval>> =
        evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
    assert!(!ev.order.is_empty());
    for id in &ev.order {
        let Some(e) = crate::fixture::own_failure(&ev, *id) else {
            panic!("node {} built with no session", id.0);
        };
        let NodeErrorKind::ParamBox {
            source:
                editor_core::analysis::ParamBoxError::AxisUnbound {
                    scalar,
                    why: editor_core::analysis::SpanRefusal::NeedsSession,
                    ..
                },
        } = &e.kind
        else {
            panic!("node {}: not the session refusal: {:?}", id.0, e.kind);
        };
        assert_eq!(scalar, "Sym<Interval>");
        let said = e.kind.to_string();
        assert!(said.contains("Recourse"), "{said}");
    }
    let built = fixture::in_session(|| {
        let ev: Evaluation<Sym<Interval>> =
            evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
        ev.order.iter().all(|id| ev.node_error(*id).is_none())
    });
    assert!(built, "the same box builds inside a session");
}

/// The split rule as shipped: the axis of greatest RELATIVE width, ties
/// to the lowest axis index, bisected at the midpoint.
#[test]
fn the_split_rule_is_relative_width_with_a_lowest_index_tie() {
    let mut axes = BTreeMap::new();
    // Both axes span the same numbers in the root. In the sub-box `b`
    // has been narrowed, so `a` is the relatively wider one — and it is
    // ALSO the numerically wider one there, which is the case a
    // relative rule and an absolute rule agree on. The row below is the
    // one that separates them.
    axes.insert(VarId::new(0, 1), BoxAxis::Varying { lo: -1.0, hi: 1.0 });
    axes.insert(VarId::new(0, 2), BoxAxis::Varying { lo: -1.0, hi: 1.0 });
    let root = ParamBox::from_axes(axes.clone());
    axes.insert(VarId::new(0, 2), BoxAxis::Varying { lo: 0.0, hi: 0.1 });
    assert_eq!(
        ParamBox::from_axes(axes).split_axis(&root, |_| true),
        Some(VarId::new(0, 1))
    );

    // Relative vs absolute, separated: `wide`'s root axis is a hundred
    // times `narrow`'s, and the sub-box has already been bisected on
    // `wide` seven times. `wide` is still numerically wider; `narrow`
    // is relatively wider, and relative is what the rule reads.
    let mut root2 = BTreeMap::new();
    root2.insert(
        VarId::new(0, 3),
        BoxAxis::Varying {
            lo: -0.01,
            hi: 0.01,
        },
    );
    root2.insert(VarId::new(0, 4), BoxAxis::Varying { lo: -1.0, hi: 1.0 });
    let root2b = ParamBox::from_axes(root2.clone());
    root2.insert(
        VarId::new(0, 4),
        BoxAxis::Varying {
            lo: 0.0,
            hi: 2.0 / 128.0,
        },
    );
    assert_eq!(
        ParamBox::from_axes(root2).split_axis(&root2b, |_| true),
        Some(VarId::new(0, 3))
    );

    // The tie — both axes at full relative width — goes to the lowest
    // axis index, which is id order.
    assert_eq!(root.split_axis(&root, |_| true), Some(VarId::new(0, 1)));
    let (lo, hi) = root.split(VarId::new(0, 1)).expect("a splits");
    assert_eq!(lo.get(VarId::new(0, 1)).unwrap().span(), (-1.0, 0.0));
    assert_eq!(hi.get(VarId::new(0, 1)).unwrap().span(), (0.0, 1.0));
    // The other axis is untouched: one axis per bisection.
    assert_eq!(lo.get(VarId::new(0, 2)).unwrap().span(), (-1.0, 1.0));
}

// -------------------------------------------------------------- e2e

/// **The certification width, measured rather than asserted** — and
/// since E12 the measurement is of a box that is not a fraction of ε at
/// all.
///
/// The row finds the largest box that certifies WHOLE (one leaf, no
/// bisection) by bisecting a bracket, rather than hard-coding a
/// constant. Before the symbolic tier the answer was `ε/16` on this
/// fixture — a leaf went definite only once its own width was a
/// fraction of the coincidence threshold, because the certification
/// predicates are checked identities whose interval enclosure widens
/// with the box. The tier discharges those identities as identities, so
/// the widening they caused is gone and the bracket has to be searched
/// upward instead of downward.
///
/// **What bounds it now, MEASURED: the slab's walls close to the flip.**
/// The slab's extrusion distance is `1.0 ± half`, so at `half = 1.0` the
/// far side of the box extrudes the other way, a genuine topology flip.
/// Below it the slab's caps are its sketch frame carried by the depth,
/// and its walls' normals the frame turning its segments' directions, so
/// nothing the door stores widens with the box. The extrude's finish
/// then reads each wall's mean width, `2A/P = d/(1 + d)`
/// (`topo::LoopWindingRead::RingRun`, check 6), whose enclosure takes the area at
/// the depth's low end and the perimeter at its high end: it is past the
/// band from a low end of `(1 + d_hi)·10ε`, `30ε` here. That is looser
/// than the geometry, whose own margin and the depth's sliver band both
/// clear at `10ε`
/// (`work/boxfinish/a-loops-mean-width-over-a-box-reads-its-area-low-and-its-perimeter-high.md`).
/// Between the two one leaf is left undecided on the winding alone and
/// bisection certifies the whole box; inside the depth's sliver band a
/// one-leaf replay refuses at the extrude, and with bisection everything
/// but the sliver's leaf certifies. Two mechanisms once ended the
/// one-leaf regime well short of it — a wall's line carrier with no
/// certified enclosure over the box (0.094756 at every ε row), and before
/// that `geom_brep::WedgeRead::Wedge` and a side wall's Newell normal whose enclosure
/// reached zero — and both were the stored data's width, not the
/// geometry's.
#[test]
fn the_certification_width_is_no_longer_bounded_by_epsilon() {
    let e = eps();
    let certifies_whole = |half: f64| {
        let doc = slab(1.0, half);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let v = drive(
            &doc,
            &analyzed,
            &config(64),
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .unwrap();
        v.receipt().splits == 0 && v.receipt().certified == 1
    };
    // A bracket, then bisect it: `lo` certifies whole, `hi` does not.
    let (mut lo, mut hi) = (e, 1.0);
    assert!(certifies_whole(lo), "the bracket's floor must certify");
    assert!(
        !certifies_whole(hi),
        "a box reaching a zero extrusion distance must not certify whole"
    );
    for _ in 0..52 {
        let mid = 0.5 * (lo + hi);
        if certifies_whole(mid) {
            lo = mid
        } else {
            hi = mid
        }
    }
    // (1) THE NUMBER, two-sided: the depth's low end at the ceiling is
    // `(1 + d_hi)·10ε`, where the walls' mean width leaves the band. A
    // move either way is the mechanism moving.
    let low = 1.0 - lo;
    let clears = (1.0 + (1.0 + lo)) * 10.0 * e;
    assert!(
        (low / clears - 1.0).abs() <= 1e-4,
        "the whole-certifying half-width settled at {lo} (bracket {lo}..{hi}): the depth's low \
         end is {low:e}, {} of the {clears:e} the walls' mean width clears the band at. Short of \
         it, something the door stores widens with the box again; past it, the winding or the \
         band moved. Either way the account above needs re-reading, not a band",
        low / clears
    );

    // (2) IT IS NOT A FRACTION OF ε, which is the claim the row's name
    // makes. Before the tier this same search settled at ε/8.
    assert!(
        lo / e > 1.0e4,
        "the ceiling is {} ε — that is the pre-tier regime",
        lo / e
    );

    // (3) WHAT ENDS THE ONE-LEAF REGIME IS NAMED: just past the ceiling a
    // one-leaf replay builds every node and leaves the four walls'
    // windings undecided, nothing else, and one bisection away the box
    // certifies whole.
    let past = slab(1.0, hi);
    let why = one_leafs_undecided(&past, &analyzed_box(&past, &AnalysisPolicy::default()));
    assert_eq!(
        why,
        vec![topo::LoopWindingRead::RingRun.erased().to_string(); 4],
        "just past the ceiling a ONE-LEAF replay is undecided on the four walls' windings alone; \
         a different predicate means the mechanism that sets the ceiling moved"
    );
    let driven = |doc: &editor_core::ProfileDoc| {
        drive(
            doc,
            &analyzed_box(doc, &AnalysisPolicy::default()),
            &config(64),
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .unwrap()
    };
    let v = driven(&past);
    assert!(
        v.receipt().splits > 0 && v.refused().is_empty(),
        "past the ceiling the drive certifies the whole box after bisection: {:?} refused={:?}",
        v.receipt(),
        v.refused().iter().map(|l| &l.reason).collect::<Vec<_>>()
    );

    // (4) INSIDE THE DEPTH'S SLIVER BAND the flip's own margin ends it: a
    // one-leaf replay refuses at the extrude, whether the extrusion leaves
    // the sketch plane being undecided, and with bisection the one leaf
    // the drive cannot certify is the one touching the sliver, refused at
    // the depth budget.
    let sliver = slab(1.0, 1.0 - 5.0 * e);
    let why = one_leafs_undecided(&sliver, &analyzed_box(&sliver, &AnalysisPolicy::default()));
    assert!(
        why.len() == 1
            && why[0].contains("whether the extrusion leaves the sketch plane is undecided"),
        "with the depth's low end in the band a ONE-LEAF replay must refuse on the depth's \
         sliver alone: {why:?}"
    );
    let v = driven(&sliver);
    assert!(
        v.receipt().certified > 0
            && v.receipt().splits > 0
            && v.refused().len() == 1
            && v.refused().iter().all(|l| matches!(
                l.reason,
                RefusalReason::Budget {
                    kind: BudgetKind::Depth { .. },
                    ..
                }
            )),
        "the drive certifies after bisection and refuses only the sliver's leaf, at the depth \
         budget: {:?} refused={:?}",
        v.receipt(),
        v.refused().iter().map(|l| &l.reason).collect::<Vec<_>>()
    );

    // (5) AND THE MECHANISMS THAT ONCE ENDED IT ARE GONE: at half 0.5,
    // where a side wall's Newell normal reached zero, a one-leaf replay
    // fails nowhere.
    let half = slab(1.0, 0.5);
    let why = one_leafs_undecided(&half, &analyzed_box(&half, &AnalysisPolicy::default()));
    assert!(
        why.is_empty(),
        "at half = 0.5 a ONE-LEAF replay certifies whole: {why:?}"
    );
}

/// Every node failure, and every predicate a built node left undecided,
/// of a `Sym<Interval>` evaluation over `analyzed`'s
/// WHOLE box in ONE leaf, as text — the public evaluation door, used to
/// NAME the predicate that stops a box certifying whole.
///
/// The driver's own leaf reason says `Budget` or nothing at all: it
/// reports what the SUBDIVISION did, and a box that certifies after one
/// split leaves no trace of what the unsplit box could not decide. This
/// reads the unsplit evaluation directly, which is the question the
/// ceiling is about.
fn one_leafs_undecided(doc: &editor_core::ProfileDoc, analyzed: &AnalyzedBox) -> Vec<String> {
    let opts = EvalOptions {
        param_box: Some(std::sync::Arc::new(ParamBox::of(analyzed))),
        ..EvalOptions::default()
    };
    let dials = SymbolicDials::default();
    let budget = geom_core::SymBudget {
        max_terms: dials.max_terms,
        max_degree: dials.max_degree,
    };
    let (out, _) = geom_core::sym::with_session(budget, || {
        let ev: Evaluation<geom_core::Sym<geom_core::Interval>> =
            evaluate(doc, None, &CancelToken::new(), &opts, Tol::witness());
        ev.order
            .iter()
            .flat_map(|&id| match crate::fixture::own_failure(&ev, id) {
                Some(e) => vec![format!("node {} — {} — {:?}", id.0, e.kind, e.kind)],
                None => ev.stand(id).map_or_else(
                    |_| Vec::new(),
                    |built| {
                        built
                            .escalations()
                            .iter()
                            .map(|e| e.predicate().to_string())
                            .collect()
                    },
                ),
            })
            .collect::<Vec<_>>()
    });
    out
}

/// **The macroscopic box certifies** — the row that was the limit, cut
/// the other way round.
///
/// A ±0.05 band on a 1.0 nominal is `10^8 ε` wide and is what a real
/// tolerance study asks for. Before E12 the whole of it came back as
/// priced `Budget` mass: reaching a certifying leaf meant bisecting
/// down to `ε/16`, about 30 halvings against a shipped
/// [`DEFAULT_MAX_DEPTH`] of 24, so the answer was inevitable and the
/// MVP's own sentence — "2.1% of the tolerance mass has no valid build"
/// — was not sayable about any macroscopic box.
///
/// It certifies now, in ONE leaf, at the shipped depth budget, because
/// the identities the enclosure could not see through are discharged
/// symbolically. The row is a regression pin in both directions: it
/// fails if the tier stops discharging them, and it fails if a
/// refusal ever comes back `Budget` at the depth floor, which is the
/// shape that says the driver ran out of refinement rather than found
/// something.
#[test]
fn a_macroscopic_box_certifies_at_the_shipped_depth_budget() {
    let doc = slab(1.0, 0.05);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let shipped_depth = DriveConfig::default().max_depth;
    let v = drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_depth: shipped_depth,
            max_leaves: 32,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    assert_eq!(shipped_depth, DEFAULT_MAX_DEPTH);
    assert!(v.receipt().holds());
    assert_eq!(
        v.receipt().certified,
        1,
        "the whole macroscopic box certifies in one leaf: {:?}",
        v.receipt()
    );
    assert!(
        v.refused().is_empty(),
        "nothing is refused: {:?}",
        v.refused().iter().map(|l| &l.reason).collect::<Vec<_>>()
    );
    // Priced, not silent: the certificate covers the whole box.
    let certified = v.accounting().certified.clone().unwrap();
    assert!(
        (certified - 1.0).abs() <= 1e-9,
        "certified mass {certified}"
    );
    assert!((v.accounting().total().unwrap() - 1.0).abs() <= 1e-9);
    // And the E12 receipt says HOW it certified: identities decided
    // symbolically, everything else numerically.
    let d = v.decisions();
    assert!(
        d.symbolic > 0 && d.numeric > 0,
        "both tiers are live on this drive: {d:?}"
    );
}

/// **The pair at a zero budget decides every decision numerically**
/// ([`SymbolicDials::rules_off`](editor_core::drive::SymbolicDials::rules_off)),
/// on the M10-3 pins' documents: no decision on any drive, leaf or
/// receipt is the expression's.
///
/// Over a box of width this row is what holds the zero budget to the
/// numeric channel: red where the pair reads an expression at a zero
/// budget (measured with that mutant, 2026-12-13: the macroscopic
/// slab's `symbolic` count goes to 440). That the numeric channel
/// decides what plain `Interval` decides is held at a point by
/// `a_zero_budget_is_the_rules_off_baseline::the_pairs_numeric_channel_decides_at_a_point_what_plain_interval_decides`;
/// over a span of width it stands as PR 8496's measurement
/// (`analysis/boxfinish/plain-box-differential/`), since no run
/// independent of the pair binds one.
///
/// **The macroscopic slab's half is the pin**: there the zero budget
/// comes back as this unit pinned it before E12 — nothing certified,
/// every refusal `Budget`, the whole mass priced. Red with the dials'
/// budget at the shipped one (an identity discharges).
#[test]
fn the_pair_with_its_rules_off_decides_every_decision_numerically() {
    let eps = eps();
    for (label, doc, leaves) in [
        ("macroscopic slab", slab(1.0, 0.05), 32),
        ("narrow slab", slab(1.0, eps / 16.0), 32),
        ("planted flip", notch(-0.25, 0.3), 32),
        (
            "two-parameter plate",
            two_param_plate(uniform(0.16), uniform(0.16)),
            16,
        ),
    ] {
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let v = drive(
            &doc,
            &analyzed,
            &DriveConfig {
                max_leaves: leaves,
                symbolic: editor_core::drive::SymbolicDials::rules_off(),
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .unwrap_or_else(|e| panic!("{label}: the drive runs: {e:?}"));
        assert!(v.receipt().holds(), "{label}: {:?}", v.receipt());
        let d = v.decisions();
        assert_eq!(
            d.symbolic, 0,
            "{label}: no decision is the expression's: {d:?}"
        );
        assert!(d.numeric > 0, "{label}: the drive decided something: {d:?}");
        for leaf in v.certified() {
            assert_eq!(
                leaf.decisions.symbolic, 0,
                "{label}: a certified leaf's receipt"
            );
        }
        for leaf in v.refused() {
            assert_eq!(
                leaf.decisions.symbolic, 0,
                "{label}: a refused leaf's receipt"
            );
        }
        if label == "macroscopic slab" {
            assert!(v.certified().is_empty(), "{label}: certifies nothing");
            assert!(
                v.refused()
                    .iter()
                    .all(|l| matches!(l.reason, RefusalReason::Budget { .. })),
                "{label}: every refusal is the budget's"
            );
            let budget = v.accounting().refused[&ReasonClass::Budget]
                .clone()
                .unwrap();
            assert!(
                (budget - 1.0).abs() <= 1e-9,
                "{label}: budget mass {budget}"
            );
        }
    }
}

/// **The curved bracket certifies at the pair, and at a zero budget
/// certifies nothing** — the bracket line of the cost table in
/// `drive.rs` (`SymbolicDials`'s docs), held as a row: R1's filleted
/// bracket at 0.5 mm, 32 leaves, at the shipped dials and at
/// [`SymbolicDials::rules_off`](editor_core::drive::SymbolicDials::rules_off).
/// The table's times are not held; what it says each run buys is.
/// Red if the tier stops certifying a leaf of the curved bracket, or if
/// a decision at a zero budget is answered by an expression: no leaf
/// certifies there, and the drive's `symbolic` count is zero.
#[test]
fn the_curved_bracket_certifies_at_the_pair_and_nothing_at_a_zero_budget() {
    let tol = Tol::witness();
    let (bracket, _, _) = crate::m10_7_r1_probes_interval::bracket_pub(0.5e-3, false, tol);
    let analyzed = analyzed_box(&bracket, &AnalysisPolicy::default());
    let at = |dials: SymbolicDials| {
        drive(
            &bracket,
            &analyzed,
            &DriveConfig {
                max_leaves: 32,
                symbolic: dials,
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            tol,
        )
        .expect("the bracket drives")
    };
    let shipped = at(SymbolicDials::default());
    assert!(
        shipped.receipt().certified > 0,
        "the shipped dials certify: {:?}",
        shipped.receipt()
    );
    let off = at(SymbolicDials::rules_off());
    assert_eq!(
        off.receipt().certified,
        0,
        "a zero budget certifies nothing: {:?}",
        off.receipt()
    );
    assert_eq!(
        off.decisions().symbolic,
        0,
        "no decision at a zero budget is the expression's: {:?}",
        off.decisions()
    );
}

/// **Evidence: the two-parameter fixture's whole-certifying half-width
/// at this ε**, bisected the way the slab's row does — the number the
/// two bisection rows below are scaled against.
#[test]
#[ignore = "evidence-only: prints the two-parameter fixture's whole-certifying bracket"]
fn evidence_two_param_plate_whole_certifying_half_width() {
    let certifies_whole = |half: f64| {
        let doc = two_param_plate(uniform(half), uniform(half));
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let v = drive(
            &doc,
            &analyzed,
            &config(64),
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .unwrap();
        v.receipt().splits == 0 && v.receipt().certified == 1
    };
    let (mut lo, mut hi) = (eps() / 4.0, 0.25);
    println!(
        "two_param_plate eps={:e}: lo {lo:e} certifies_whole={} hi {hi:e} certifies_whole={}",
        eps(),
        certifies_whole(lo),
        certifies_whole(hi)
    );
    for _ in 0..20 {
        let mid = 0.5 * (lo + hi);
        if certifies_whole(mid) {
            lo = mid
        } else {
            hi = mid
        }
    }
    println!(
        "two_param_plate eps={:e}: whole-certifying bracket [{lo:e}, {hi:e}]",
        eps()
    );
}

/// **The worked example's driver half**, on the two-parameter document:
/// a real study certifies whole, the receipt identity holds, and the
/// accounting sums to 1.
///
/// At ±0.16 on both parameters — nearly two thirds of the radius. The
/// hole never meets the plate's sides over that box and nothing in it
/// turns, so its one leaf certifies: the fixture's whole-certifying
/// half-width is about 0.244 (`evidence_two_param_plate_whole_certifying_half_width`;
/// 0.148 while check 7 read a box scalar's volume off a face-by-face
/// re-derivation, 0.0596 while the extrude fitted its planes to the
/// corners, and 0.022 before the circle stored its authored carrier).
#[test]
fn the_two_parameter_drive_certifies_the_plate_whole_and_accounts_for_all_of_it() {
    let doc = two_param_plate(uniform(0.16), uniform(0.16));
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let v = drive(
        &doc,
        &analyzed,
        &config(16),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the nominal builds");

    assert!(v.receipt().holds(), "receipt: {:?}", v.receipt());
    assert!(
        v.receipt().splits == 0 && v.certified().len() == 1,
        "nothing in the box turns, so it certifies whole: {:?}",
        v.receipt()
    );
    // Every certified leaf carries the witness's own vector key — that
    // equality IS the certificate — and its per-node results.
    for leaf in v.certified() {
        assert_eq!(leaf.verdict_vector_key, v.witness_vector().key());
        assert!(!leaf.results.node_keys.is_empty());
    }
    let total = v.accounting().total().expect("no band in this fixture");
    assert!(
        (total - 1.0).abs() <= 1e-9,
        "accounting sums to {total}, not 1"
    );
    // The tail of a bounded distribution is exactly zero — reported,
    // not omitted.
    assert_eq!(v.accounting().unanalyzed, Ok(0.0));
}

/// The verdict is a function of its inputs: two drives of the SAME
/// document agree bit for bit, and the parallel schedule agrees with
/// the sequential one (D9 idiom 1).
#[test]
fn the_verdict_is_bit_identical_across_repeats_and_schedules() {
    let doc = slab(20.0 * eps(), 40.0 * eps());
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let seq = drive(
        &doc,
        &analyzed,
        &config(256),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    let again = drive(
        &doc,
        &analyzed,
        &config(256),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    let par = drive(
        &doc,
        &analyzed,
        &DriveConfig {
            parallel: true,
            ..config(256)
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    // Not a vacuous comparison: hundreds of splits and a full frontier
    // of leaves, compared row for row. It is hardly a drive with
    // certified leaves: at 256 leaves the band and the coincidence zone
    // keep nearly every box indeterminate past the frontier bound. What
    // this row pins is that the same subdivision comes out identical
    // twice and under both schedules, and refusals are rows like any
    // other.
    assert!(seq.receipt().splits > 8, "{:?}", seq.receipt());
    assert!(
        seq.receipt().certified + seq.receipt().refused > 8,
        "{:?}",
        seq.receipt()
    );
    assert_eq!(seq.serialize(), again.serialize());
    assert_eq!(seq.serialize(), par.serialize());
    assert_eq!(seq.content_key(), par.content_key());
}

/// Read-only (E8): driving does not change the document, and the same
/// document value drives twice identically. The API cannot express a
/// write — `drive` takes `&Doc` — so what is left to check is that the
/// value it was handed is untouched.
#[test]
fn driving_writes_nothing() {
    let doc = slab(20.0 * eps(), 40.0 * eps());
    let before = doc.clone();
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let _ = drive(
        &doc,
        &analyzed,
        &config(64),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    assert!(doc.bit_eq(&before));
}

// ------------------------------------------------------- planted flip

/// **The planted flip.** A box straddling a real branch change
/// certifies on the witness side and refuses `FlipCrossing` on the far
/// side, with the flipped predicates NAMED from the vector diff.
#[test]
fn a_planted_flip_refuses_flip_crossing_and_names_what_flipped() {
    let doc = notch(-0.25, 0.3);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let v = drive(
        &doc,
        &analyzed,
        &config(4096),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the nominal builds");
    assert!(v.receipt().holds());
    assert!(!v.certified().is_empty(), "the witness side must certify");

    let flips: Vec<&FlipEvidence> = v
        .refused()
        .iter()
        .filter_map(|l| match &l.reason {
            RefusalReason::FlipCrossing { flipped } => Some(&**flipped),
            _ => None,
        })
        .collect();
    assert!(
        !flips.is_empty(),
        "a box across the branch change must refuse FlipCrossing; classes were {:?}",
        v.refused()
            .iter()
            .map(|l| l.reason.class())
            .collect::<Vec<_>>()
    );
    // NAMED, not merely counted — and named by `resolve::vdiff`, the
    // engine this tree declares built once, whose `VerdictFlip` carries
    // the predicate and both net signs. This is the consumer sentence
    // the unit exists to produce.
    let named: Vec<_> = flips
        .iter()
        .flat_map(|e| e.turns())
        .filter_map(|t| match t {
            Turn::Verdict { flip, .. } => Some((flip.predicate, flip.from, flip.to)),
            Turn::Pair { .. } | Turn::Structure(_) => None,
        })
        .collect();
    assert!(
        named
            .iter()
            .any(|(p, w, l)| *p == profile::Gate::PathJunctionTurn.erased()
                && *w == geom_core::Sign::Positive
                && *l == geom_core::Sign::Negative),
        "the flip was not named: {named:?}"
    );
    // And it is priced: the far side is refused MASS, not a silence.
    let mass = v.accounting().refused[&ReasonClass::FlipCrossing]
        .clone()
        .unwrap();
    assert!(mass > 0.0, "flip mass priced at {mass}");
}

/// **The riser**: a quadrilateral whose side `(1, 0) → (1, height)` is
/// a hop along `y`, its height a document parameter over a box that
/// straddles zero. The hop's `x` is zero as an expression, so the
/// profile's direction mint stores the axis `(0, ±1)` and signs it by
/// one reading of `height`; below zero the side points down and the
/// corner at `(1, 0)` turns the other way, a different, perfectly good
/// outline. No two sides are parallel, so no pair's gap reading bounds
/// the leaves
/// (`work/cpair/a-line-pairs-gap-reading-is-a-range-boundary-where-no-contact-changes.md`).
fn riser(nominal: f64, half: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: name("height"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: nominal,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(uniform(half)),
        }),
    });
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::polygon_expr([
            [len(0.0), len(0.0)],
            [len(1.0), len(0.0)],
            [len(1.0), param("height")],
            [len(-1.0), len(2.0)],
        ])],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: p.into(),
        distance: len(1.0),
    });
    r.doc
}

/// **An axis whose sign is undecided reaches the driver as a cue to
/// bisect.** Over the whole box of [`riser`] the side's direction is
/// along `y` and which way is undecided, so the mint's one sign reading
/// escalates and the `line_to` verb refuses with it. The reading is
/// taken outside the verdict log (the `f64` witness stores the quotient
/// and never takes it), so the leaf's profile node fails with an EMPTY
/// escalation log, in an eager and in a deferring session alike, and
/// what speaks to the driver is the node's error: a lane replay that
/// refused on no recorded decision, which the driver cannot prove
/// definite and so bisects.
///
/// What the drive then says, as it stands: the leaves where `height`
/// is definitely positive certify down toward zero; a leaf wholly below
/// zero, out of the band, decides the profile's junction turn the
/// other way and fails on it, so it is a flip naming that decision at
/// the profile; and a leaf that reaches zero, or the band about it, is
/// refused for the leaf BUDGET, spent bisecting toward zero
/// (`work/boxfinish/a-hop-whose-axis-changes-sign-inside-the-box-gets-no-flip-verdict.md`).
/// The flips this fixture carries above `height = 0.5` are another
/// reading's, a pair gap.
///
/// A mint that fell back to the quotient where its sign escalates is
/// red on the first half (the node fails on a logged
/// `profile::Gate::PathJunctionTurn` instead); a driver that took the unlogged
/// refusal for a definite one certifies nothing.
#[test]
fn an_undecided_axis_sign_reaches_the_driver_as_a_cue_to_bisect() {
    let doc = riser(0.25, 0.3);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let opts = EvalOptions {
        param_box: Some(std::sync::Arc::new(ParamBox::of(&analyzed))),
        ..EvalOptions::default()
    };
    let dials = SymbolicDials::default();
    let budget = geom_core::SymBudget {
        max_terms: dials.max_terms,
        max_degree: dials.max_degree,
    };
    let whole_box = || {
        let ev: Evaluation<geom_core::Sym<geom_core::Interval>> =
            evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
        ev.order
            .iter()
            .filter_map(|id| {
                crate::fixture::own_failure(&ev, *id).map(|e| {
                    (
                        matches!(
                            e.kind,
                            NodeErrorKind::ProfileLaneReplay {
                                structure: None,
                                ..
                            }
                        ),
                        e.escalations.len(),
                        format!("{:?}", e.kind),
                    )
                })
            })
            .collect::<Vec<_>>()
    };
    let eager = geom_core::sym::with_session(budget, whole_box).0;
    let deferring = geom_core::sym::deferred::with_deferred_session(
        budget,
        geom_core::SymRules::shipped(),
        geom_core::SymRetry::none(),
        whole_box,
    )
    .0;
    for (session, failed) in [("eager", &eager), ("deferring", &deferring)] {
        assert!(
            matches!(failed.as_slice(), [(true, 0, _)]),
            "{session}: the profile's lane replay refuses, on no logged escalation: {failed:?}"
        );
    }

    let v = drive(
        &doc,
        &analyzed,
        &config(64),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the nominal builds");
    assert!(v.receipt().holds());
    let height = doc.var_named("height").expect("declared");
    assert!(!v.certified().is_empty(), "the witness side must certify");
    for leaf in v.certified() {
        let (lo, _) = leaf.box_.get(height).expect("the leaf varies it").span();
        assert!(0.25 + lo > 0.0, "a leaf across zero certified: {lo:e}");
    }
    let floor = v
        .certified()
        .iter()
        .map(|l| 0.25 + l.box_.get(height).expect("the leaf varies it").span().0)
        .fold(f64::INFINITY, f64::min);
    let below: Vec<_> = v
        .refused()
        .iter()
        .filter(|l| 0.25 + l.box_.get(height).expect("the leaf varies it").span().1 <= floor)
        .collect();
    assert!(
        below
            .iter()
            .any(|l| 0.25 + l.box_.get(height).expect("the leaf varies it").span().1 < 0.0),
        "some leaf lies wholly below zero"
    );
    let mut flips = 0;
    for leaf in below {
        let (_, hi) = leaf.box_.get(height).expect("the leaf varies it").span();
        let RefusalReason::FlipCrossing { flipped } = &leaf.reason else {
            assert_eq!(
                leaf.reason.class(),
                ReasonClass::Budget,
                "below the certified floor a leaf is a flip or spends the budget: {:?}",
                leaf.reason
            );
            continue;
        };
        assert!(0.25 + hi < 0.0, "a leaf reaching zero is a flip: {hi:e}");
        flips += 1;
        let turns: Vec<_> = flipped
            .turns()
            .map(|t| match t {
                Turn::Verdict { flip, .. } => (flip.predicate, flip.from, flip.to),
                Turn::Pair { .. } | Turn::Structure(_) => panic!("no verdict's turn: {t:?}"),
            })
            .collect();
        assert_eq!(
            turns,
            [(
                profile::Gate::PathJunctionTurn.erased(),
                geom_core::Sign::Positive,
                geom_core::Sign::Negative
            )],
            "below zero the profile turns its junction the other way"
        );
        assert!(
            flipped
                .turns()
                .all(|t| flipped.standings().get(&t.node())
                    == Some(&(RunStatus::Ok, RunStatus::Failed))),
            "and fails on it: {:?}",
            flipped.standings()
        );
    }
    assert!(flips > 0, "a leaf wholly below zero names the turn");
}

/// A box wholly inside the witness chamber certifies whole — the
/// near-flip control for the row above, and the reason the row above is
/// about a flip rather than about a wide box.
#[test]
fn a_box_inside_the_witness_chamber_certifies_whole() {
    let doc = slab(1.0, eps() / 16.0);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let v = drive(
        &doc,
        &analyzed,
        &config(64),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    assert!(v.receipt().holds());
    assert!(
        v.refused().is_empty(),
        "a box well inside one chamber should not refuse: {:?}",
        v.refused().iter().map(|l| &l.reason).collect::<Vec<_>>()
    );
    let certified = v.accounting().certified.clone().unwrap();
    assert!(
        (certified - 1.0).abs() <= 1e-9,
        "certified mass {certified}"
    );
}

/// Certification is EXACT verdict comparison, not a width heuristic.
///
/// The mutation: perturb the witness vector — one sign flipped, or the
/// rows reordered — and the identity a certified leaf is checked
/// against must change. A width-based certifier would not notice
/// either edit.
#[test]
fn certification_reads_the_vector_and_nothing_else() {
    let doc = slab(1.0, eps() / 16.0);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let v = drive(
        &doc,
        &analyzed,
        &config(64),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    let witness = v.witness_vector().clone();
    assert!(
        witness.rows.iter().any(|r| !r.verdicts.is_empty()),
        "the witness build decided something"
    );

    let mut mutated = witness.clone();
    let row = mutated
        .rows
        .iter_mut()
        .find(|r| !r.verdicts.is_empty())
        .unwrap();
    row.verdicts[0].sign = row.verdicts[0].sign.flip();
    assert_ne!(mutated, witness);
    assert_ne!(mutated.key(), witness.key());

    // The key is a function of the WHOLE vector, order included: two
    // builds that made the same decisions in a different order are not
    // the same build.
    let mut reordered = witness.clone();
    reordered.rows.reverse();
    assert_ne!(reordered.key(), witness.key());

    // And the CERTIFIER's use of it, not merely the key's sensitivity:
    // every certified leaf carries the witness's key, and the mutated
    // vector's key is one no certified leaf carries — so a drive whose
    // witness had made that one different decision could not have
    // certified these leaves.
    for leaf in v.certified() {
        assert_eq!(leaf.verdict_vector_key, witness.key());
        assert_ne!(leaf.verdict_vector_key, mutated.key());
    }
    // The strict comparison is what gates, and it is strictly stronger
    // than the comparison that NAMES flips: a reordering that
    // turns no sign moves this key.
    assert_eq!(v.witness_vector().key(), witness.key());
}

// ------------------------------------------------------------ slivers

/// **Terminal slivers refuse, and are never refined** (the ratified
/// PR-7 semantics): a leaf whose deciding enclosure sits wholly inside
/// `(ε, Kε)` is refused naming the predicate, and the driver does not
/// spend a single further bisection on it.
#[test]
fn a_terminal_sliver_refuses_naming_its_predicate_and_is_not_refined() {
    let doc = sliver_axis();
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let v = drive(
        &doc,
        &analyzed,
        &config(4096),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the nominal builds");
    assert!(v.receipt().holds());
    let slivers: Vec<_> = v
        .refused()
        .iter()
        .filter_map(|l| match &l.reason {
            RefusalReason::SliverTerminal { predicate } => Some(*predicate),
            _ => None,
        })
        .collect();
    assert_eq!(
        slivers.first(),
        Some(&topo::PoseQueryRead::UnitNorm.erased()),
        "classes were {:?}",
        v.refused()
            .iter()
            .map(|l| l.reason.class())
            .collect::<Vec<_>>()
    );
    // Never refined: the sliver band is a sixth of this box, and a
    // driver that kept bisecting it would need thousands of leaves to
    // reach the depth budget. A few dozen is the signature of stopping.
    assert!(
        v.receipt().certified + v.receipt().refused < 128,
        "the sliver region was refined rather than refused: {:?}",
        v.receipt()
    );
    let mass = v.accounting().refused[&ReasonClass::SliverTerminal]
        .clone()
        .unwrap();
    assert!(mass > 0.0, "sliver mass priced at {mass}");
}

/// **A sliver that reaches the driver inside the op's own error is
/// still a sliver.** The planted-flip box `20ε ± 40ε` covers the
/// ambiguity band on both sides of zero — `(ε, Kε)` and `(−Kε, −ε)` —
/// and a leaf whose depth enclosure sits wholly inside either is
/// deciding `sweep::ExtrusionRead::NormalComponent` on a quantity that IS in the
/// band, so no refinement moves it out. That escalation does not
/// surface as `NodeErrorKind::Escalated`: the extrude op wraps it in
/// its own `ExtrudeError` first. The driver reads the node's
/// ESCALATION LOG — the funnel's own record of the indeterminate
/// outcome — rather than the error enum, so the leaf is priced
/// `SliverTerminal`, naming the predicate, and never refined to the
/// depth floor as `Budget` mass.
///
/// The band's share of the box is the pin: `2 · (K − 1)ε / 80ε` with
/// `K = 10` is 22.5%, and the sliver mass has to be that, up to the
/// leaves straddling the band's four edges. What the depth budget may
/// still price `Budget` here is where the extrude refuses DEFINITELY —
/// the coincidence zone `(−ε, ε)`, `DegenerateExtrusion`, 2.5% of the
/// box — which this driver refines to the floor. A definitely negative
/// depth builds the pocket's tool. The zone is a different class from
/// this row's and is bounded here, not claimed.
#[test]
fn a_sliver_wrapped_in_the_ops_own_error_is_priced_sliver_terminal_not_budget() {
    let doc = slab(20.0 * eps(), 40.0 * eps());
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let v = drive(
        &doc,
        &analyzed,
        &config(4096),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the nominal builds");
    assert!(v.receipt().holds());
    let classes: Vec<_> = v.refused().iter().map(|l| l.reason.class()).collect();
    let slivers: Vec<geom_core::Predicate> = v
        .refused()
        .iter()
        .filter_map(|l| match &l.reason {
            RefusalReason::SliverTerminal { predicate } => Some(*predicate),
            _ => None,
        })
        .collect();
    assert!(
        slivers
            .iter()
            .all(|p| *p == sweep::ExtrusionRead::NormalComponent.erased()),
        "every sliver here is the extrude's normal component: {slivers:?}"
    );
    let sliver_mass = v
        .accounting()
        .refused
        .get(&ReasonClass::SliverTerminal)
        .cloned()
        .map_or(0.0, |m| m.unwrap());
    let budget_mass = v
        .accounting()
        .refused
        .get(&ReasonClass::Budget)
        .cloned()
        .map_or(0.0, |m| m.unwrap());
    let k = Tol::witness().k();
    let band_share = 2.0 * (k - 1.0) * eps() / (80.0 * eps());
    assert!(
        (sliver_mass - band_share).abs() < 1e-3,
        "the band's share of the box is sliver mass: sliver {sliver_mass}, budget \
         {budget_mass}, band share {band_share}; classes {classes:?}"
    );
    let refusing_share = 2.0 * eps() / (80.0 * eps());
    assert!(
        budget_mass <= refusing_share + 1e-3,
        "only the coincidence zone, where the depth definitely refuses, and the band's edge \
         leaves may reach the depth floor: budget mass {budget_mass}, refusing share \
         {refusing_share}"
    );
}

// ------------------------------------------------------------ budgets

/// Budgets refuse typed and PRICED, and the receipt still holds: a
/// drive that runs out of leaves refuses the frontier it did not
/// examine rather than keeping a partial answer.
#[test]
fn an_exhausted_leaf_budget_refuses_typed_and_priced() {
    let doc = slab(20.0 * eps(), 40.0 * eps());
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let v = drive(
        &doc,
        &analyzed,
        &config(4),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    assert!(v.receipt().holds(), "receipt: {:?}", v.receipt());
    assert!(
        v.refused().iter().any(|l| matches!(
            l.reason,
            RefusalReason::Budget {
                kind: BudgetKind::Leaves { .. },
                ..
            }
        )),
        "the tiny budget should have fired"
    );
    let priced = v.accounting().refused[&ReasonClass::Budget]
        .clone()
        .unwrap();
    assert!(priced > 0.0, "budget mass priced at {priced}");
    let total = v.accounting().total().unwrap();
    assert!((total - 1.0).abs() <= 1e-9, "accounting sums to {total}");
}

/// A depth budget of zero cannot split at all, so the whole box lands
/// in ONE leaf — typed, never a silent certification, and naming the
/// node it stopped on: the extrude, the first node that reads the depth.
///
/// Mutant: a depth refusal that keeps only its bound names no node.
#[test]
fn an_exhausted_depth_budget_refuses_the_whole_box() {
    let doc = slab(20.0 * eps(), 40.0 * eps());
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let v = drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_depth: 0,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    assert!(v.receipt().holds());
    assert_eq!(v.receipt().splits, 0);
    assert_eq!(v.receipt().certified + v.receipt().refused, 1);
    let extrudes: Vec<_> = doc
        .free_reads()
        .into_iter()
        .filter(|(node, reads)| {
            !reads.is_empty() && matches!(doc.node(*node), Some(Node::Extrude { .. }))
        })
        .map(|(node, _)| node)
        .collect();
    assert_eq!(extrudes.len(), 1, "premise: one extrude reads the depth");
    match v.refused().first().map(|l| &l.reason) {
        Some(RefusalReason::Budget {
            kind: BudgetKind::Depth { max_depth: 0 },
            stopped_on: Some(Deciding { node, .. }),
        }) => assert_eq!(*node, extrudes[0], "the refusal names the extrude"),
        other => panic!("expected a depth refusal naming its node: {other:?}"),
    }
    // WHAT THE DEPTH BUDGET IS PER: the CHOSEN axis. A box whose split
    // axis has spent its budget refuses even if another varying axis
    // still has budget left — the driver does not fall through to a
    // second-choice axis. Benign under the relative-width rule, which
    // picks the widest axis relative to the root and therefore spends
    // the axes evenly: an axis reaches the bound only once every axis
    // is within one bisection of it. Stated because it is a real
    // difference from "the box refuses when every axis is exhausted",
    // and because falling through would make the split rule
    // non-deterministic in the budget's shadow.
}

/// **A split the leaf budget refuses names the node it stopped on, with
/// what the node was unsettled on, and the goldening form spells both**
/// (a reviewer's row). The slab of the depth row above at a leaf budget
/// of one: the root is replayed, its extrude comes back undecided, and
/// the two halves do not fit. At a depth budget of zero the same leaf
/// stops on the same node for the other bound.
///
/// Red when the split-admission refusal carries no node (only a box the
/// budget refused before replaying it has none); when a budget refusal
/// names its node and drops or misstates what it was unsettled on; and
/// when the goldening form of a budget refusal spells only its bound.
#[test]
fn a_budget_refusal_after_a_replay_names_its_node_and_kind_in_the_type_and_the_goldening_form() {
    let doc = slab(20.0 * eps(), 40.0 * eps());
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let extrude = doc
        .free_reads()
        .into_iter()
        .find(|(node, reads)| {
            !reads.is_empty() && matches!(doc.node(*node), Some(Node::Extrude { .. }))
        })
        .map(|(node, _)| node)
        .expect("premise: the extrude reads the depth");
    let stopped = Some(Deciding {
        node: extrude,
        unsettled: editor_core::drive::Unsettled::Undecided,
    });
    for (config, kind, spelled) in [
        (
            DriveConfig {
                max_leaves: 1,
                ..DriveConfig::default()
            },
            BudgetKind::Leaves { max_leaves: 1 },
            "leaves=1",
        ),
        (
            DriveConfig {
                max_depth: 0,
                ..DriveConfig::default()
            },
            BudgetKind::Depth { max_depth: 0 },
            "depth=0",
        ),
    ] {
        let v = drive(
            &doc,
            &analyzed,
            &config,
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .unwrap();
        let [leaf] = v.refused() else {
            panic!(
                "{spelled}: premise: the root is the one leaf: {:?}",
                v.receipt()
            );
        };
        assert!(
            leaf.decisions.decisions() > 0,
            "{spelled}: premise: the leaf was replayed"
        );
        assert_eq!(
            leaf.reason,
            RefusalReason::Budget {
                kind,
                stopped_on: stopped.clone(),
            },
            "{spelled}: the refusal names the extrude, undecided"
        );
        let line = format!("budget {spelled} {} undecided", extrude.full());
        assert!(
            v.serialize().contains(&line),
            "{spelled}: the goldening form names the node and its kind:\n{}",
            v.serialize()
        );
    }
}

// ------------------------------------------------------- band pricing

/// **Certification is measure-free; pricing is not.** With a `Band`
/// parameter varying, leaves certify and refuse exactly as they would
/// otherwise, and the ACCOUNTING columns refuse typed, naming the band.
///
/// At ±0.245, just past the fixture's whole-certifying half-width
/// (about 0.244, the rows above): a leaf that covers a band's WHOLE
/// support prices as 1 by
/// the band's own rule (`box_mass`), so the refusal this row is about
/// needs a leaf that covers part of it, i.e. a drive that split.
#[test]
fn a_band_parameter_certifies_normally_and_prices_nothing() {
    let w = 0.245;
    let banded = two_param_plate(Distribution::Band { lo: -w, hi: w }, uniform(w));
    let priced = two_param_plate(uniform(w), uniform(w));
    let analyzed = analyzed_box(&banded, &AnalysisPolicy::default());
    let v = drive(
        &banded,
        &analyzed,
        &config(16),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the nominal builds");
    assert!(v.receipt().holds());
    assert!(
        !v.certified().is_empty(),
        "a band must not stop certification: {:?}",
        v.receipt()
    );
    // Certification is UNCHANGED by the band: the same document with a
    // uniform in place of the band produces the same leaf structure.
    let u = drive(
        &priced,
        &analyzed_box(&priced, &AnalysisPolicy::default()),
        &config(16),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    assert_eq!(v.receipt(), u.receipt());
    assert_eq!(v.witness_vector().key(), u.witness_vector().key());

    // The pricing, and only the pricing, refuses — naming the band.
    assert_eq!(
        v.accounting()
            .certified
            .clone()
            .expect_err("a band prices nothing"),
        editor_core::MeasureUnavailable::BandHasNoMeasure {
            param: banded.spoken_var(banded.var_named("hole_r").expect("declared"))
        }
    );
    assert!(v.accounting().total().is_err());
    assert!(u.accounting().total().is_ok());
    // The tail column is still answerable: a band's support is bounded,
    // and zero-outside is the one answer every measure on it agrees on.
    assert_eq!(v.accounting().unanalyzed, Ok(0.0));
}

// ------------------------------------------------------- containment

/// **Chamber containment** (E2's amendment) is a free predicate on the
/// leaf set, and it says what it says: it does NOT fire while a leaf
/// touching the analyzed box's boundary certifies, and it agrees with
/// its own definition re-derived from the shipped leaves.
#[test]
fn containment_does_not_fire_while_a_boundary_leaf_certifies() {
    let doc = slab(20.0 * eps(), 40.0 * eps());
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let v = drive(
        &doc,
        &analyzed,
        &config(4096),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    let root = v.root();
    assert!(
        v.certified()
            .iter()
            .any(|l| l.box_.touches_boundary_of(root)),
        "this box's witness side reaches its own boundary"
    );
    assert!(!v.accounting().containment);

    // Re-derived from the shipped leaves rather than trusted: every
    // boundary leaf is FlipCrossing-refused, and at least one leaf
    // touches the boundary.
    let boundary_certified = v
        .certified()
        .iter()
        .any(|l| l.box_.touches_boundary_of(root));
    let mut saw = false;
    let mut all_flips = true;
    for leaf in v.refused() {
        if leaf.box_.touches_boundary_of(root) {
            saw = true;
            all_flips &= matches!(leaf.reason, RefusalReason::FlipCrossing { .. });
        }
    }
    assert_eq!(
        v.accounting().containment,
        !boundary_certified && saw && all_flips
    );
}

// ------------------------------------------------------- preconditions

/// A document with no varying axis has no box to subdivide, and the
/// driver says so rather than returning a one-leaf verdict that looks
/// like an analysis.
#[test]
fn a_document_with_nothing_varying_refuses_up_front() {
    let doc = slab(1.0, 0.0);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    assert_eq!(
        drive(
            &doc,
            &analyzed,
            &DriveConfig::default(),
            &editor_core::Stop::default(),
            Tol::witness()
        ),
        Err(DriveRefusal::NothingVaries)
    );
}

/// A witness that does not build has no branch for leaves to be
/// certified against, and the driver refuses BEFORE subdividing —
/// which is also what keeps `Infeasible` unreachable rather than
/// becoming the drawer this case falls into.
#[test]
fn a_witness_that_does_not_build_refuses_up_front() {
    // A nominal extrusion depth INSIDE the ambiguity band: the f64
    // build itself cannot classify it.
    let doc = crate::fixture::label_every_node(slab(5.0 * eps(), eps()), "slab");
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let err = drive(
        &doc,
        &analyzed,
        &DriveConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect_err("a sliver-thin nominal does not build");
    let DriveRefusal::WitnessDoesNotBuild { node, cause } = &err else {
        panic!("expected WitnessDoesNotBuild, got {err:?}");
    };
    assert_eq!(
        *node,
        doc.spoken(node.id()),
        "spoken from the driven document"
    );
    assert!(
        editor_core::test_support::node_text(node).contains("\"slab\""),
        "{node}",
        node = editor_core::test_support::node_text(node)
    );
    assert!(
        err.to_string().starts_with(&format!(
            "the witness build refuses at {node}: {cause} — ",
            node = editor_core::test_support::node_text(node)
        )),
        "{err}"
    );
}

// ------------------------------------------------------------ the fence

/// **The box seam is inert when unused.** An evaluation with no box and
/// one with a fully FIXED box make the same decisions, so the door this
/// unit opened added none.
#[test]
fn an_unused_box_seam_changes_no_decision() {
    let doc = slab(1.0, 0.0);
    let opts = EvalOptions::default();
    let plain = evaluate::<f64>(&doc, None, &CancelToken::new(), &opts, Tol::witness());
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let boxed = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions {
            param_box: Some(Arc::new(ParamBox::of(&analyzed))),
            ..opts
        },
        Tol::witness(),
    );
    assert_eq!(VerdictVector::of(&plain), VerdictVector::of(&boxed));
    assert!(
        VerdictVector::of(&plain)
            .rows
            .iter()
            .any(|r| !r.verdicts.is_empty()),
        "the comparison must have decisions in it to compare"
    );
}

// ---------------------------------------------------------------------
// R1 review probe (CERT-4): what the driver's widening is actually made
// of. A period-fold widening is CONSTANT (~a period) whatever the box;
// a dependency-problem widening SCALES with the box. This row drives the
// certification predicate across decades of half-width and reports
// which shape the measurement has.
// ---------------------------------------------------------------------
#[test]
fn cert4r1_the_driver_widening_scales_with_the_box_not_with_a_period() {
    let e = eps();
    let mut certified_any = false;
    let mut refused_any = false;
    for k in [1.0f64, 1e-1, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6] {
        let half = e * k;
        let doc = slab(1.0, half);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let v = drive(
            &doc,
            &analyzed,
            &config(64),
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .unwrap();
        let r = v.receipt();
        println!(
            "cert4r1 half={half:e} (eps*{k:e}): splits {} certified {} refused {}",
            r.splits,
            r.certified,
            v.refused().len()
        );
        if r.certified > 0 {
            certified_any = true;
        } else {
            refused_any = true;
        }
    }
    // The discriminator: a floor-straddle widening would be period-wide
    // at EVERY half-width and would never certify. It certifies once the
    // box is small enough, so the widening is a function of the box.
    let _ = refused_any;
    // Measured: every half-width at or below eps certifies (whole, with
    // no splits, below eps/10), while the macroscopic box of the pin row
    // above (half = 0.05, ~5e7 eps) certifies nothing. The widening is a
    // function of the box, which is what a dependency problem looks like
    // and is not what a floor straddle looks like — a period-wide
    // enclosure would refuse at every half-width here.
    assert!(
        certified_any,
        "nothing certified at any half-width — the widening is box-independent, \
         which would be the period-fold shape the PR says it is not"
    );
}
