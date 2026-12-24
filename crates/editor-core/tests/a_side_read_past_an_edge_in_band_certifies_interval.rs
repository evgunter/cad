//! **A side read whose ray passes an edge within the band certifies**
//! (DESIGN `[verdicts]`, ERROR-DESIGN E6): a ray within the band of an
//! edge meets it, so where the edge lies within K·ε of the ray at every
//! member the reading is decided at every member, wherever in the band
//! it lies. Only a box whose members pass on both sides of K·ε is
//! undecided.
//!
//! **The body.** A prism 20 tall over a pentagon, cut off below by a
//! subtract, so the subtract's own checks read its side at infinity by a
//! ray aimed at the top face. That ray leaves the prism beside the
//! upright edge over the pentagon's corner `V`, and [`corner`] puts `V`
//! a stated distance off the ray. The aim is a function of the top
//! face's first edge `x = 0` alone (its nearest edge there is `y = 2`),
//! so moving `V` moves the edge and not the ray.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{desc, insert, len, slid, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, RefusalReason, certifying_vector, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileDoc,
    ProfileProgram, UnitSym, VarName,
};
use geom_core::Tol;

/// `(sin, cos)` of the turn an aimed ray's tangent makes, by the aim's
/// rule (`topo`'s `AIM_TURN`): over the top face the ray runs along
/// `(cos, −sin)` in the plane.
const TURN: (f64, f64) = (0.675_490_294_261_523_8, 0.737_368_878_078_319_7);

/// `V`, a distance `off` to the left of the ray's line in the plane.
fn corner(off: f64) -> [f64; 2] {
    let (sin, cos) = TURN;
    // The aim: the golden section of the edge from (0, 2) to (0, 0),
    // stepped in by half its distance from `y = 2`.
    let golden = 1.0 - geom_core::GOLDEN_SECTION;
    let (x, y) = (golden, 2.0 - 2.0 * golden);
    let along = 1.978;
    [x + along * cos + off * sin, y - along * sin + off * cos]
}

/// What the document's toleranced variables stand at, and how far each
/// spreads: `at.0` the height the tool cuts to and `at.1` how much
/// farther than `off` the corner `V` lies from the ray, in metres.
#[derive(Clone, Copy)]
struct Spread {
    at: (f64, f64),
    half: (f64, f64),
}

/// The cut prism whose upright edge at `V` lies `off` from the ray.
fn cut_prism(off: f64, spread: Spread) -> ProfileDoc {
    let mut doc = ProfileDoc::empty_derived("a-ray-past-an-edge", Tol::witness());
    let ((reach, shift), (reaches, shifts)) = (spread.at, spread.half);
    for (name, value, half) in [("reach", reach, reaches), ("shift", shift, shifts)] {
        (doc, _) = step(
            doc,
            DocEdit::DeclareVar {
                name: VarName::from_static(name),
                def: editor_core::VarDecl::Free(FreeVar::Continuous {
                    dim: Dimension::Length,
                    value,
                    display_unit: UnitSym::canonical_for(Dimension::Length),
                    distribution: (half > 0.0).then(|| uniform(half)),
                }),
            },
        );
    }
    let read = |name| Formula::named(VarName::from_static(name), Dimension::Length);
    let v = corner(off);
    let (sin, cos) = TURN;
    let moved = |c: f64, by: f64| {
        Formula::add(
            len(c),
            Formula::mul(Formula::scalar(by).unwrap(), read("shift")).unwrap(),
        )
        .unwrap()
    };
    let (doc, p) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon_expr([
                [len(0.0), len(0.0)],
                [moved(v[0], sin), moved(v[1], cos)],
                [len(4.0), len(1.0)],
                [len(4.0), len(2.0)],
                [len(0.0), len(2.0)],
            ])],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, stock) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(20.0),
        },
    );
    let (doc, q) = insert(
        doc,
        Node::Profile(desc(vec![vec![
            (-5.0, -5.0),
            (9.0, -5.0),
            (9.0, 7.0),
            (-5.0, 7.0),
        ]])),
    );
    let (doc, tool) = insert(
        doc,
        Node::Extrude {
            profile: q.into(),
            distance: read("reach"),
        },
    );
    let (doc, placed) = slid(doc, stock, tool, [0.0, 0.0, -1.0]);
    let (doc, _) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(stock)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(placed))]),
        },
    );
    doc
}

/// [`cut_prism`] driven over its box.
fn driven(off: f64, half: (f64, f64)) -> ParamBoxVerdict {
    let doc = cut_prism(
        off,
        Spread {
            at: (3.0, 0.0),
            half,
        },
    );
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_leaves: 32,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("{off:e} off, ±{half:?}: the nominal builds: {e:?}"))
}

/// The one toleranced variable's offset over a leaf's box.
fn span(b: &editor_core::analysis::ParamBox) -> (f64, f64) {
    b.varying()
        .map(|(_, lo, hi)| (lo, hi))
        .next()
        .expect("one varying parameter")
}

fn refusals(v: &ParamBoxVerdict) -> Vec<((f64, f64), &RefusalReason)> {
    v.refused()
        .iter()
        .map(|l| (span(&l.box_), &l.reason))
        .collect()
}

/// Every certified leaf's members, its ends included, build the
/// witness's decisions; `at` is the member at an offset.
fn members_agree(v: &ParamBoxVerdict, at: impl Fn(f64) -> ProfileDoc) {
    for leaf in v.certified() {
        let (lo, hi) = span(&leaf.box_);
        for f in [0.0, 1.0, 0.5, 0.123, 0.61] {
            let offset = lo + f * (hi - lo);
            let member = at(offset);
            assert_eq!(
                certifying_vector(&member, &crate::blocks::run(&member))
                    .expect("the evaluation is of the document")
                    .key(),
                v.witness_vector().key(),
                "the member at {offset:e} of the certified leaf [{lo:e}, {hi:e}]"
            );
        }
    }
}

/// **The edge stands anywhere in the band of the ray, the box over
/// another length**: the cut certifies in one leaf with the edge on the
/// ray, inside the sliver band on either side of the ray, and clear of
/// it. Red where the gap is asked for its sign: the middle two are
/// refused `SliverTerminal`, naming `SideAtInfinityRead::Edge`.
#[test]
fn a_cut_whose_side_is_read_past_an_edge_in_band_certifies_whole() {
    let eps = Tol::witness().eps();
    for k in [0.5, 5.0, -5.0, 20.0] {
        let v = driven(k * eps, (0.5, 0.0));
        assert_eq!(
            (v.certified().len(), refusals(&v)),
            (1, Vec::new()),
            "the edge {k} ε off the ray"
        );
        members_agree(&v, |by| {
            cut_prism(
                k * eps,
                Spread {
                    at: (3.0 + by, 0.0),
                    half: (0.0, 0.0),
                },
            )
        });
    }
}

/// **The box moves the edge itself.** From 0.5 ε to 9 ε off the ray
/// every member meets the edge, and the box certifies in one leaf though
/// it reaches across ε, where the gap's sign is undecided. From 6 ε to
/// 14 ε its members lie on both sides of K·ε: the leaves clear of that
/// certify, and those left refused close on it from both sides. The
/// second drive is what shows that the first one's ray reads the edge.
#[test]
fn only_a_box_across_the_bands_edge_is_undecided() {
    let eps = Tol::witness().eps();
    let member = |k: f64| {
        move |by| {
            cut_prism(
                k * eps,
                Spread {
                    at: (3.0, by),
                    half: (0.0, 0.0),
                },
            )
        }
    };
    let inside = driven(4.75 * eps, (0.0, 4.25 * eps));
    assert_eq!(
        (inside.certified().len(), refusals(&inside)),
        (1, Vec::new()),
        "0.5 ε to 9 ε"
    );
    members_agree(&inside, member(4.75));

    let across = driven(10.0 * eps, (0.0, 4.0 * eps));
    let refused = refusals(&across);
    assert!(
        !refused.is_empty()
            && refused
                .iter()
                .all(|((lo, hi), _)| lo.abs() < eps && hi.abs() < eps),
        "6 ε to 14 ε: refused about K·ε alone: {refused:?}"
    );
    let certified: Vec<_> = across.certified().iter().map(|l| span(&l.box_)).collect();
    assert!(
        certified.iter().any(|c| c.1 < 0.0) && certified.iter().any(|c| c.0 > 0.0),
        "6 ε to 14 ε: certified on both sides of K·ε: {certified:?}"
    );
    members_agree(&across, member(10.0));
}
