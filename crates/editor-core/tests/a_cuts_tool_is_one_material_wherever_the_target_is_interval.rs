//! **Whether two solids of a cut's tool are one material is a fact of the
//! tool**, and not of where the target stands (`topo`'s
//! `boolean::nary::tool_parts`): the cut's cells are named alike with the
//! target's box short of where the two overlap and past it, and a box over
//! which it passes there has one record with each of its members.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::fixture::digest::{IdFree, name_shapes};
use crate::fixture::{Recorder, len};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, BoxAxis, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, SymbolicDials, drive};
use editor_core::{
    Bodies, BodyRead, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar,
    LoopProgram, Node, ProfileProgram, RecipeNodeId, UnitSym, VarDecl, VarName, evaluate,
};
use geom_core::k_stats::{CandidateRead, Role, Verdict};
use geom_core::{Interval, Predicate, RigidMotion, Sign, Sym, Tol, Vec3};

/// A prism along z: its corners and its ends.
#[derive(Clone)]
struct Prism {
    corners: Vec<(f64, f64)>,
    z: (f64, f64),
}

fn prism(corners: &[(f64, f64)], z: (f64, f64)) -> Prism {
    let corners = corners.to_vec();
    Prism { corners, z }
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Prism {
    prism(&[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)], z)
}

/// A bar whose far end each of [`across`]'s prisms crosses.
fn bar() -> Prism {
    block((0.0, 3.0), (0.0, 1.0), (0.0, 1.0))
}

/// Prisms whose boxes begin at `x = 2`, and whose material begins past 2.4
/// where `y ≤ 0.5`: a target that ends at `x = 2` or a little past it is clear of
/// each, and its box meets theirs or not. By which of the bar's sides they are
/// flush with.
fn across() -> [(&'static str, Prism); 4] {
    let low = [(2.0, 3.0), (2.6, 0.0), (4.0, 0.0), (4.0, 3.0)];
    let clear = [(2.0, 3.0), (2.5, 0.25), (4.0, 0.25), (4.0, 3.0)];
    [
        ("none", prism(&clear, (0.25, 0.75))),
        ("the top", prism(&clear, (0.25, 1.0))),
        ("the top and a side", prism(&low, (0.25, 1.0))),
        ("the top, the bottom and a side", prism(&low, (0.0, 1.0))),
    ]
}

/// A block cut by `tool`'s solids assembled, whichever of the two `moves` slid
/// along x by the variable `s`, which is `at` and uniform within `half` of it.
/// The cut's node beside it.
fn cut(
    target: &Prism,
    tool: &[Prism],
    (moves_target, moves_tool): (bool, bool),
    (at, half): (f64, f64),
) -> (Recorder, RecipeNodeId) {
    let mut r = Recorder::new();
    let name = VarName::from_static("s");
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: at,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(uniform(half)),
        }),
    });
    let extruded = |r: &mut Recorder, of: &Prism, moves: bool| {
        let corner = |&(x, y): &(f64, f64)| {
            let slid = Formula::named(name.clone(), Dimension::Length);
            let x = if moves {
                Formula::add(len(x), slid).unwrap()
            } else {
                len(x)
            };
            [x, len(y)]
        };
        let corners: Vec<_> = of.corners.iter().map(corner).collect();
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon_expr(corners).into()],
            ids: Vec::new(),
            on: None,
        }));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(of.z.1 - of.z.0),
            slide: editor_core::straight(),
        })
    };
    let from = extruded(&mut r, target, moves_target);
    let mut members = Vec::new();
    for solid in tool {
        let made = extruded(&mut r, solid, moves_tool);
        let up = Vec3::new(0.0, 0.0, solid.z.0 - target.z.0);
        members.push(
            r.against(from, made, &RigidMotion::translation(up).unwrap())
                .into(),
        );
    }
    let members = Bodies::spelled(members);
    let assembled = r.insert(Node::Assemble { members });
    let cut = r.insert(Node::Subtract {
        from: BodyRead::plain(from),
        tool: Bodies::spelled(vec![assembled.into()]),
    });
    (r, cut)
}

/// The names that the cut publishes, in the order it publishes them.
fn names((r, cut): &(Recorder, RecipeNodeId)) -> Vec<String> {
    let cancel = CancelToken::new();
    let ev: Evaluation<f64> = evaluate(
        &r.doc,
        None,
        &cancel,
        &EvalOptions::default(),
        Tol::witness(),
    )
    .unwrap();
    let names = name_shapes(&ev, &IdFree::of(&ev), *cut);
    assert!(!names.is_empty(), "the cut builds and is named");
    names
}

/// Red where the two are joined only where the target's box meets them, but for
/// the first, which no side of the bar is flush with.
#[test]
fn a_cut_is_named_alike_however_near_its_tools_overlap_the_target_ends() {
    let target = block((-1.0, 2.0), (-0.5, 0.5), (-0.5, 1.5));
    for (flush, crossing) in across() {
        for tool in [[bar(), crossing.clone()], [crossing, bar()]] {
            let at = |s: f64| names(&cut(&target, &tool, (true, false), (s, 1e-6)));
            let far = at(-0.5);
            for s in [-1e-3, 1e-3, 0.25] {
                assert!(
                    at(s) == far,
                    "flush with {flush}, the target ends {s:e} past the box"
                );
            }
        }
    }
}

/// What a node leaves of a run: its verdicts, and the candidates it names.
type Record = (Vec<(Predicate, Sign, Role)>, Vec<(CandidateRead, [u32; 2])>);

/// What every node of `r`'s document records over `s` in `[lo, hi]`, and how many
/// questions it leaves open.
fn recorded(r: &Recorder, lo: f64, hi: f64) -> (Vec<Record>, usize) {
    let var = r.doc.var_named("s").expect("declared");
    let axes = std::collections::BTreeMap::from([(var, BoxAxis::Varying { lo, hi })]);
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::from_axes(axes))),
        ..EvalOptions::default()
    };
    let dials = SymbolicDials::default();
    let read = || {
        let cancel = CancelToken::new();
        let ev: Evaluation<Sym<Interval>> =
            evaluate(&r.doc, None, &cancel, &opts, Tol::witness()).expect("evaluates");
        let mut open = 0;
        let nodes = r.doc.ids().into_iter().map(|id| {
            let stand = ev.stand(id).expect("every node stands");
            open += stand.escalations().len();
            let of = |v: &Verdict| (v.predicate, v.sign, v.role);
            let named = stand.marks().iter().filter_map(|m| m.candidate());
            (stand.verdicts().iter().map(of).collect(), named.collect())
        });
        (nodes.collect(), open)
    };
    geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, read).0
}

/// `target` less `tool` certifies in one leaf over `s = 0 ± half`, whose record is
/// each member's.
#[track_caller]
fn certifies_as_its_members(target: &Prism, tool: &[Prism], moves: (bool, bool), half: f64) {
    let (r, _) = cut(target, tool, moves, (0.0, half));
    let config = DriveConfig {
        max_leaves: 1,
        ..DriveConfig::default()
    };
    let verdict = drive(
        &r.doc,
        &analyzed_box(&r.doc, &AnalysisPolicy::default()),
        &config,
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs");
    let refused: Vec<_> = verdict.refused().iter().map(|l| &l.reason).collect();
    assert_eq!(verdict.certified().len(), 1, "±{half:e}: {refused:?}");
    let (whole, open) = recorded(&r, -half, half);
    assert_eq!(open, 0, "±{half:e}");
    for s in [-half, 0.0, 0.4 * half, half] {
        assert!(recorded(&r, s, s).0 == whole, "{s:e} in ±{half:e}");
    }
}

/// **A box over which the target's box passes the overlap stands for each of its
/// members**, though no decision of the cut turns there. Red where the tool's two
/// are joined only where the target's box meets them: the box certifies, and its
/// members short of there leave another record and other names.
#[test]
fn a_box_over_which_the_target_nears_the_overlap_has_its_members_record() {
    let target = block((-1.0, 2.0 + 1e-4), (-0.5, 0.5), (-0.5, 1.5));
    let [_, _, (_, flush), _] = across();
    certifies_as_its_members(&target, &[bar(), flush], (true, false), 1e-3);
}

/// Two wedges that touch along a line at `x = 2`, and a target that begins a gap
/// past it, all moving as one. Red where the box alone reads how the two stand and
/// leaves what it decides.
#[test]
fn a_tool_that_touches_itself_short_of_the_target_certifies_whole() {
    let wedges = [
        prism(&[(1.25, 1.0), (1.5, 0.5), (2.0, 1.0)], (1.0, 2.0)),
        prism(&[(1.25, 1.2), (2.0, 1.0), (1.5, 1.5)], (1.0, 2.0)),
    ];
    let target = block((2.0 + 1e-4, 5.0), (-0.5, 2.0), (0.0, 6.0));
    certifies_as_its_members(&target, &wedges, (true, true), 1e-3);
}

/// A third bar beyond the first, a gap from it, both crossed by the prism between
/// them, which joins the three. Red where the union of the outer two leaves what it
/// decides, since over the box their boxes meet and at each member they do not,
/// and where it takes with it what the finish of a solid that it asked first for
/// decided.
#[test]
fn two_of_a_joined_tools_solids_that_stand_apart_leave_nothing() {
    // An ell round the tool, so that its box holds the three and its material
    // meets the first alone.
    let ell = prism(
        &[
            (-1.0, -0.5),
            (1.5, -0.5),
            (1.5, 5.0),
            (6.0, 5.0),
            (6.0, 6.0),
            (-1.0, 6.0),
        ],
        (-0.5, 1.5),
    );
    let between = block((2.0, 4.0), (0.25, 0.75), (0.25, 0.75));
    let beyond = block((3.0 + 1e-4, 5.0), (0.0, 1.0), (0.0, 1.0));
    certifies_as_its_members(&ell, &[bar(), between, beyond], (true, true), 1e-3);
}
