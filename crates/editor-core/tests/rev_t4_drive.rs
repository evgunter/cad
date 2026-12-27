//! Review probe, PR 11866: ellipse holes level with a wall.
//!
//! **A sketch is read over a box as its members are, wherever its walls
//! draw level**: which reading settles a pair of segments turns there with
//! nothing meeting, and the record holds the pair's answer alone
//! (`profile::Gate::SegmentsMeet`). Each sketch is driven over `s = 0 ± half`,
//! which moves the coordinates written with a `true`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::Distribution;
use editor_core::test_support::{len, scl};
fn step(doc: ProfileDoc, edit: DocEdit<ProfileProgram>) -> (ProfileDoc, Option<editor_core::RecipeNodeId>) {
    let applied = doc.apply(&edit, Tol::witness()).unwrap();
    (applied.doc, applied.record.minted)
}
fn insert(doc: ProfileDoc, node: editor_core::AuthoredNode) -> (ProfileDoc, editor_core::RecipeNodeId) {
    let (doc, id) = step(doc, DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() });
    (doc, id.unwrap())
}
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
use editor_core::{
    CancelToken, Dimension, DocEdit, EvalOptions, Formula, FreeVar, LoopEntry, LoopProgram, Node,
    ProfileDoc, ProfileProgram, UnitSym, VarName,
};
use geom_core::Tol;

/// A coordinate: a base, and whether `s` is added to it.
type C = (f64, bool);

fn at((base, moves): C) -> Formula {
    let s = Formula::named(VarName::from_static("s"), Dimension::Length);
    if moves {
        Formula::add(len(base), s).unwrap()
    } else {
        len(base)
    }
}

fn walls<const N: usize>(corners: [(C, C); N]) -> LoopProgram<Formula> {
    LoopProgram::polygon_expr(corners.map(|(x, y)| [at(x), at(y)]))
}

const fn k(x: f64) -> C {
    (x, false)
}

const fn s(x: f64) -> C {
    (x, true)
}

/// The document of one sketch, `s` at `value`.
fn sketch(
    loops: &[LoopEntry<Formula>],
    value: f64,
    half: f64,
) -> (ProfileDoc, editor_core::RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("a-sketch-whose-walls-draw-level", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("s"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(Distribution::Uniform { lo: -half, hi: half }),
            }),
        },
    );
    insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: loops.to_vec(),
            ids: Vec::new(),
            on: None,
        }),
    )
}

fn driven(loops: &[LoopEntry<Formula>], half: f64) -> ParamBoxVerdict {
    let (doc, _) = sketch(loops, 0.0, half);
    drive(
        &doc,
        &analyzed_box(&doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves: 1,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the nominal builds")
}

/// Whether the member at `value` builds at `f64`.
fn builds(loops: &[LoopEntry<Formula>], value: f64) -> bool {
    let (doc, id) = sketch(loops, value, 1.0);
    editor_core::test_support::evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
    .node_error(id)
    .is_none()
}

/// The outline with a notch at its upper right, its shelf at `y = 2` and
/// its wall at `x = 4`.
#[allow(dead_code)]
fn notched() -> LoopProgram<Formula> {
    walls([
        (k(0.0), k(0.0)),
        (k(5.0), k(0.0)),
        (k(5.0), k(2.0)),
        (k(4.0), k(2.0)),
        (k(4.0), k(3.0)),
        (k(0.0), k(3.0)),
    ])
}


/// A plate, a half ellipse let into its bottom edge (2 m across, 0.8 m high about
/// (3, 0)), and a slant at its right down to a corner over the ellipse's flank. The
/// corner stands `gap` over the ellipse's top at the nominal, and moves with `s`.
/// The two are never within 0.3 m of each other.
fn bridge(gap: f64) -> LoopEntry<Formula> {
    use editor_core::{ProgramStep as P, ProgramTarget as T};
    let to = |x: C, y: C| P::LineTo(T::Point([at(x), at(y)]));
    let shelf = s(0.8 + gap);
    LoopProgram::Chain(vec![
        P::Start([len(0.0), len(0.0)]),
        to(k(2.0), k(0.0)),
        P::EllipseTo {
            c: [len(3.0), len(0.0)],
            along: [scl(0.0), scl(1.0)],
            factor: scl(0.8),
            winding: geom_core::ArcSweep::Cw,
            target: T::Point([len(4.0), len(0.0)]),
        },
        to(k(6.0), k(0.0)),
        to(k(6.0), k(2.0)),
        to(k(3.9), shelf),
        to(k(3.9), k(3.0)),
        to(k(0.0), k(3.0)),
        P::LineTo(T::Start),
    ])
    .into()
}

#[test]
fn rev_an_ellipse_arc_whose_box_draws_level_with_a_wall() {
    let eps = Tol::witness().eps();
    let one = |k: &str| std::env::var(k).ok().and_then(|x| x.parse::<f64>().ok());
    for half in [one("REV_HALF").unwrap_or(1e-3)] {
        for frac in [one("REV_FRAC").unwrap_or(2.0)] {
            let gap = frac * half;
            let loops = vec![bridge(gap)];
            let v = driven(&loops, half);
            let r = v.receipt();
            println!(
                "half {half:e} gap {gap:e}: certified {} refused {} splits {} members build {:?}",
                r.certified, r.refused, r.splits,
                [-half, -gap, 0.0, half].map(|x| builds(&loops, x.clamp(-half, half)))
            );
            for l in v.refused().iter().take(1) {
                println!("   {}", format!("{l:?}").chars().take(1500).collect::<String>());
            }
        }
    }
}

/// Two members at `f64`, the corner over and under the level of the ellipse's top.
#[test]
fn rev_two_members_whose_records_part() {
    use editor_core::resolve::compare_at;
    let loops = vec![bridge(0.0)];
    let run = |value: f64| {
        let (doc, id) = sketch(&loops, value, 1.0);
        let ev = editor_core::test_support::evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
        (ev, id)
    };
    let ((a, id), (b, _)) = (run(1e-3), run(-1e-3));
    println!("MEMBERS {:?} {:?}: {:?}", a.node_error(id).is_none(), b.node_error(id).is_none(), compare_at(&a, &b, id));
}
