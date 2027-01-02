//! **A box on a placement's slide places only where its shortest member
//! does** (the geom-core README, "Levers and extents"): the least turn's
//! pole is levered over the copy's slide, so a member slid little is
//! opposed where one slid far is clear. Red where the box reads the pole at
//! its longest arm alone.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::drive::SymbolicDials;
use editor_core::test_support::{ang, evaluate};
use editor_core::{
    BodyRead, CancelToken, CapEnd, Coord, Dimension, DocEdit, EvalOptions, Formula, FreeVar, Node,
    Operand, Placed, ProfileDoc, RecipeNodeId, TargetAxis, UnitSym, VarDecl, VarName,
};
use geom_core::{Interval, Sym, Tol};

use crate::fixture::{fname, in_world_by, insert, len, prism, rest, space, step, turned_to};

/// The cube's side, which every length here is a multiple of: 0.1 mm at the
/// default ε. It scales with ε, so that a tilt's levered chord stands where
/// it stood in the band at every ε. An arm of one length for every ε would
/// be past what the turn's conditioning admits at the least one, and the
/// turn would refuse for its lever, however far from the pole.
fn side() -> f64 {
    1e5 * Tol::witness().eps()
}

/// A plate of 2 × 1 × 0.2 [`side`]s standing in the world turned about `x`
/// to `tilt` short of upside down, and a cube hung by its top from the
/// plate's bottom, slid along `x` by the variable `slide` (metres): the
/// document and the cube's placement.
fn hung(tilt: f64, slide: f64) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("pole-at-the-shortest-arm", Tol::witness());
    let rectangle = |x: f64, y: f64| vec![(0.0, 0.0), (x, 0.0), (x, y), (0.0, y)];
    let (doc, slab) = prism(doc, rectangle(2.0 * side(), side()), 0.2 * side());
    let turn = ang(core::f64::consts::PI - tilt);
    let (doc, plate) = in_world_by(doc, slab, turned_to([0.0; 3], &[(TargetAxis::X, turn)]));
    let (doc, cube) = prism(doc, rectangle(side(), side()), side());
    let name = || VarName::from_static("slide");
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name(),
            def: VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: slide,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: None,
            }),
        },
    );
    let cap = |at: RecipeNodeId, prism, end| {
        Operand::select(
            Operand::Node(at),
            vec![fname(
                prism,
                editor_core::test_support::cap_role(&doc, prism, end, geom_core::Tol::witness()),
            )],
        )
    };
    let placed = Placed {
        mates: vec![rest(
            cap(cube, cube, CapEnd::End),
            cap(plate, slab, CapEnd::Start),
        )],
        values: vec![
            (
                Coord::slide(TargetAxis::X),
                Formula::named(name(), Dimension::Length),
            ),
            (Coord::slide(TargetAxis::Y), len(0.0)),
            (Coord::SPIN, Formula::zero(Dimension::Angle)),
        ],
    };
    let target = space(&doc, plate);
    let node = Node::place(
        BodyRead::plain(Operand::Node(cube)),
        Operand::Var(target),
        placed.bundle(),
    );
    insert(doc, node)
}

/// Whether the cube slid by `at` sides places at `f64`, or refuses the pole.
fn places(tilt: f64, at: f64) -> bool {
    let (doc, cube) = hung(tilt, at * side());
    let ev = crate::fixture::run(&doc, &EvalOptions::default());
    if ev.usable(cube).is_ok() {
        return true;
    }
    let refused = format!("{:?}", ev.node_error(cube).expect("a refusal").kind);
    assert!(refused.contains("Backwards"), "slid {at}: {refused}");
    false
}

/// Whether the cube places over the box `[lo, hi]` on its slide, in sides.
/// Where it does not, it is the pole that is open, and a smaller box may
/// decide it.
fn places_over(tilt: f64, (lo, hi): (f64, f64)) -> bool {
    let (lo, hi) = (lo * side(), hi * side());
    let (doc, cube) = hung(tilt, f64::midpoint(lo, hi));
    let slide = doc.var_named("slide").expect("the slide's variable");
    let half = (hi - lo) / 2.0;
    let axis = BoxAxis::Varying {
        lo: -half,
        hi: half,
    };
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::from_axes(BTreeMap::from([(
            slide, axis,
        )])))),
        ..EvalOptions::default()
    };
    let dials = SymbolicDials::default();
    let ((boxed, outside), _) =
        geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
            geom_core::k_stats::detached(|| {
                evaluate::<Sym<Interval>>(&doc, None, &CancelToken::new(), &opts, Tol::witness())
            })
        });
    geom_core::k_stats::splice(outside);
    if boxed.usable(cube).is_ok() {
        return true;
    }
    let error = boxed.node_error(cube).expect("a refusal");
    let refused = format!("{:?}", error.kind);
    assert!(refused.contains("Backwards"), "{lo}..{hi}: {refused}");
    let open = &error.escalations;
    assert!(
        !open.is_empty() && open.iter().all(|e| !e.source.terminal_sliver),
        "{lo}..{hi}: open, and not finally: {open:?}"
    );
    false
}

/// **A box places only where each of its members does, and every box whose
/// shortest member places still places.**
#[test]
fn a_box_on_a_slide_places_only_where_its_shortest_member_does() {
    for tilt in [3e-5, 2.2e-5] {
        assert!(!places(tilt, 0.0) && !places(tilt, 0.1));
        assert!(places(tilt, 50.0) && places(tilt, 100.0));
        assert!(!places_over(tilt, (0.0, 100.0)), "tilt {tilt}");
        assert!(places_over(tilt, (50.0, 100.0)), "tilt {tilt}");
    }
    // Far enough from the pole for every member.
    assert!(places(5e-5, 0.0) && places_over(5e-5, (0.0, 100.0)));
}
