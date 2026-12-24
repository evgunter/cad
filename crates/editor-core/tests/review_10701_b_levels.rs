//! **Review of PR 10701 (B), a follow-up: is a census's first asker less
//! fixed on this schedule than on levels?** A printing row that builds
//! on main and on the PR's head alike. Two documents, each an assembly
//! read by two cuts: in one the cuts are level-mates, and in the other
//! the second cut's tool is two booleans deep, so that on levels the
//! first cut's level is done before the second's begins.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::block;
use crate::fixture::{self, on_pool};
use editor_core::resolve::{VerdictVector, compare_at, diff_summaries, verdict_summary};
use editor_core::{Bodies, CancelToken, EvalOptions, Node, ProfileDoc, RecipeNodeId};
use geom_core::Tol;

fn readers(staggered: bool, late: bool) -> (ProfileDoc, [RecipeNodeId; 2]) {
    let doc = ProfileDoc::empty_derived("review-10701-b-levels", Tol::witness());
    let (doc, base) = block(doc, (0.0, 4.0), (0.0, 4.0), 1.0);
    let (doc, base) = fixture::insert(doc, fixture::stood(base));
    let (doc, post) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (mut doc, post) = fixture::slid(doc, base, post, [1.0, 1.0, 1.0]);
    // One slow member, one level deep: the base with twelve holes.
    let mut member = base;
    if late {
        let mut holes = Vec::new();
        for k in 0..12 {
            let (d, hole) = block(doc, (0.0, 0.1), (0.0, 0.1), 3.0);
            let (d, hole) = fixture::slid(d, base, hole, [0.2 + 0.3 * f64::from(k), 2.5, -1.0]);
            holes.push(hole.into());
            doc = d;
        }
        let (d, holed) = fixture::insert(
            doc,
            Node::Subtract {
                from: base.into(),
                tool: Bodies::spelled(holes),
            },
        );
        (doc, member) = (d, holed);
    }
    let (doc, both) = fixture::insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![member.into(), post.into()]),
        },
    );
    let (doc, tool) = block(doc, (0.0, 0.5), (0.0, 0.5), 3.0);
    let (doc, first_tool) = fixture::slid(doc, base, tool, [3.0, 3.0, -1.0]);
    let (doc, tool) = block(doc, (0.0, 0.5), (0.0, 0.5), 3.0);
    let (mut doc, mut second_tool) = fixture::slid(doc, base, tool, [3.0, 0.25, -1.0]);
    if staggered {
        for k in 0..3 {
            let (d, nick) = block(doc, (0.0, 0.1), (0.0, 0.1), 0.5);
            let (d, nick) = fixture::slid(d, base, nick, [3.0, 0.25, 1.2 + 0.3 * f64::from(k)]);
            let (d, cut) = fixture::insert(
                d,
                Node::Subtract {
                    from: second_tool.into(),
                    tool: nick.into(),
                },
            );
            (doc, second_tool) = (d, cut);
        }
    }
    let cut = |tool: RecipeNodeId| Node::Subtract {
        from: both.into(),
        tool: tool.into(),
    };
    let (doc, first) = fixture::insert(doc, cut(first_tool));
    let (doc, second) = fixture::insert(doc, cut(second_tool));
    (doc, [first, second])
}

#[test]
#[ignore = "prints what each schedule does, for a reader"]
fn review_10701_b_levels_who_asks_a_census_first() {
    for (staggered, late) in [(false, false), (true, false), (true, true)] {
        let (doc, cuts) = readers(staggered, late);
        let run = |opts: &EvalOptions| {
            editor_core::evaluate(&doc, None, &CancelToken::new(), opts, Tol::witness())
                .ok()
                .expect("the document builds")
        };
        let serial = run(&EvalOptions::default());
        let log = |ev: &editor_core::Evaluation<f64>, id| ev.stand(id).unwrap().verdicts().len();
        println!(
            "== staggered {staggered}, late {late}: serial logs {:?}",
            cuts.map(|id| log(&serial, id))
        );
        let parallel = EvalOptions {
            parallel: true,
            ..EvalOptions::default()
        };
        for pool in [2, 4] {
            let mut seen = std::collections::BTreeMap::new();
            let mut said = None;
            for _ in 0..20 {
                let ran = on_pool(pool, || run(&parallel));
                let logs = cuts.map(|id| log(&ran, id));
                *seen.entry(logs).or_insert(0) += 1;
                if VerdictVector::of(&ran) != VerdictVector::of(&serial) && said.is_none() {
                    said = Some(format!(
                        "summaries differ at {} nodes; first cut {:?}; second cut {:?}",
                        diff_summaries(&verdict_summary(&serial), &verdict_summary(&ran))
                            .nodes
                            .len(),
                        compare_at(&serial, &ran, cuts[0]).records,
                        compare_at(&serial, &ran, cuts[1]).records,
                    ));
                }
            }
            println!("  pool {pool}: logs over 20 runs {seen:?}");
            if let Some(said) = said {
                println!("    against the serial run: {said}");
            }
        }
    }
}
