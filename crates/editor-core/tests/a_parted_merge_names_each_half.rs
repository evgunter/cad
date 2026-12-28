//! **Each half of a merged face that is parted is named for the faces it
//! holds.** A bar with a step at height 1 and a groove from below, trimmed
//! by a box to height 1, where the groove's apex is. The trim's face and the
//! step's top merge, and the apex parts the merged face: the half beside
//! the step holds both, and the other half the trim's alone.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{against, axes_at, desc, insert, len, table};
use editor_core::test_support::evaluate;
use editor_core::{
    BooleanValue, CancelToken, EvalOptions, Evaluation, Node, ProfileDoc, RecipeNodeId, StableName,
    ValuePayload, names::EntityKey, names::Entry,
};
use geom_core::Tol;

type Outline = Vec<(f64, f64)>;

fn extrude(doc: ProfileDoc, outline: Outline, by: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(doc, Node::Profile(desc(vec![outline])));
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(by),
            slide: editor_core::straight(),
        },
    )
}

/// The bar over `outline` less the box over `x`, from height 1 up: the run,
/// the bar and the cut.
fn trimmed(outline: Outline, x: (f64, f64)) -> (Evaluation<f64>, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("a_parted_merge", Tol::witness());
    let (doc, bar) = extrude(doc, outline, 2.0);
    let (doc, tool) = extrude(
        doc,
        vec![(x.0, 1.0), (x.1, 1.0), (x.1, 3.0), (x.0, 3.0)],
        4.0,
    );
    let ahead = axes_at([0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let (doc, tool) = against(doc, bar, tool, &ahead);
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: bar.into(),
            tool: tool.into(),
        },
    );
    let run = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    (run, bar, cut)
}

/// Each face of `node` at height 1 that faces up, by the range of x it
/// covers, with its one name.
fn tops(run: &Evaluation<f64>, node: RecipeNodeId) -> Vec<((f64, f64), StableName)> {
    let value = run
        .value(node)
        .unwrap_or_else(|| panic!("the node builds: {:?}", run.stand(node)));
    let body = match &value.payload {
        ValuePayload::Boolean(BooleanValue::Body { body, .. }) => body.body(),
        ValuePayload::Body(body) => body.body(),
        other => panic!("a body, not {other:?}"),
    };
    let mut out = Vec::new();
    for (name, entry) in table(run, node).iter() {
        let Entry::Unique(held) = entry else {
            continue;
        };
        let EntityKey::Face(face) = held.key else {
            continue;
        };
        let points: Vec<_> = body
            .vertex_points()
            .filter(|&(v, _)| body.faces_of_vertex(v).unwrap().contains(&face))
            .map(|(_, p)| p)
            .collect();
        if points.iter().all(|p| (p.y - 1.0).abs() < 1e-9) {
            let ends = points.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| {
                (lo.min(p.x), hi.max(p.x))
            });
            out.push((ends, name.clone()));
        }
    }
    out.sort_by(|a, b| a.0.0.total_cmp(&b.0.0));
    out
}

/// Whether `name` cites `other`.
fn cites(name: &StableName, other: &StableName) -> bool {
    format!("{name:?}").contains(&format!("{other:?}"))
}

/// The step's half cites the step's top and the other half does not, where
/// the box runs past the bar, and where it covers the block alone and stops
/// at the step.
#[test]
fn the_half_away_from_the_step_is_named_for_the_trim_alone() {
    let bar: Outline = vec![
        (0.0, 0.0),
        (1.5, 0.0),
        (2.0, 1.0),
        (2.5, 0.0),
        (5.0, 0.0),
        (5.0, 1.0),
        (4.0, 1.0),
        (4.0, 1.5),
        (0.0, 1.5),
    ];
    for x in [(-1.0, 6.0), (0.0, 4.0)] {
        let (run, part, cut) = trimmed(bar.clone(), x);
        let [(at, step)] = &tops(&run, part)[..] else {
            panic!("the bar has one face at height 1, the step's top");
        };
        assert_eq!(*at, (4.0, 5.0));
        let halves = tops(&run, cut);
        let [(away, plain), (beside, both)] = &halves[..] else {
            panic!("a box over {x:?}: two halves, not {halves:?}");
        };
        assert_eq!((*away, *beside), ((0.0, 2.0), (2.0, 5.0)));
        assert!(
            !cites(plain, step),
            "a box over {x:?}: the half away from the step is named for it: {plain:?}"
        );
        assert!(
            cites(both, step),
            "a box over {x:?}: the half beside the step is not named for it: {both:?}"
        );
        // The other half holds the trim alone, so its name before what tells
        // it from its sibling is the trim's.
        let trim = format!("{:?}", plain.path[0]);
        assert!(
            format!("{both:?}").contains(&trim),
            "a box over {x:?}: the half beside the step is not named for the trim: {both:?}"
        );
    }
}

/// **A half keeps its name however the bar was drawn**: a step on both sides,
/// the profile drawn from each of its corners. Each half cites the step
/// beside it, and not the other.
#[test]
fn each_half_cites_its_own_step_from_every_first_corner() {
    each_half_cites_its_own_step(0..11);
}

/// The same from two corners, whose merges keep one step's key and the
/// other's.
#[test]
fn each_half_cites_its_own_step_whichever_the_merge_kept() {
    each_half_cites_its_own_step([0, 7]);
}

fn each_half_cites_its_own_step(corners: impl IntoIterator<Item = usize>) {
    let bar: Outline = vec![
        (-1.0, 0.0),
        (1.5, 0.0),
        (2.0, 1.0),
        (2.5, 0.0),
        (5.0, 0.0),
        (5.0, 1.0),
        (4.0, 1.0),
        (4.0, 1.5),
        (0.0, 1.5),
        (0.0, 1.0),
        (-1.0, 1.0),
    ];
    for first in corners {
        let mut drawn = bar.clone();
        drawn.rotate_left(first);
        let (run, part, cut) = trimmed(drawn, (-2.0, 6.0));
        let steps = tops(&run, part);
        let halves = tops(&run, cut);
        assert_eq!((steps.len(), halves.len()), (2, 2), "from corner {first}");
        for (i, (over, half)) in halves.iter().enumerate() {
            let cited = [&steps[0].1, &steps[1].1].map(|step| cites(half, step));
            assert_eq!(
                cited,
                [i == 0, i == 1],
                "from corner {first}: the half over {over:?} is {half:?}"
            );
        }
    }
}
