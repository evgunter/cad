//! **What a refused blend offers is what works** (GUI-DESIGN G6): each
//! remedy that a clearance refusal names is followed here, through the
//! document. The split is named only where the door built it, a size is
//! one that builds, and where no smaller size does, the refusal says so
//! and names what helps.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::{
    AuthoredNode, CancelToken, DocEdit, DocumentId, EvalOptions, Evaluation, Failure, FailureLever,
    Formula, LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, Speaker, StableName,
    apply, evaluate,
};
use geom_core::{Notation, Tell, Tol};

const SPLIT: &str = "split the request into blends made one after another";

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

fn mint(doc: &ProfileDoc, node: AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let applied = apply(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("edit refused: {e}"));
    let id = applied.record.minted.expect("an insert mints an id");
    (applied.doc, id)
}

fn mm(x: f64) -> Formula {
    Formula::length_in(x, quantity::MM).unwrap()
}

/// `loops` extruded `height` mm: the document, the extrusion and its
/// edges.
fn solid(
    tag: &str,
    loops: Vec<LoopProgram<Formula>>,
    height: f64,
) -> (ProfileDoc, RecipeNodeId, Vec<StableName>) {
    let (doc, profile) = mint(
        &ProfileDoc::empty(DocumentId::derive(tag), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, extrude) = mint(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: mm(height),
        },
    );
    let edges = editor_core::all_edges(&eval(&doc), extrude);
    (doc, extrude, edges)
}

fn rect(w: f64, h: f64) -> LoopProgram<Formula> {
    LoopProgram::Rectangle {
        centre: [mm(w / 2.0), mm(h / 2.0)],
        width: mm(w),
        height: mm(h),
    }
}

fn circle(x: f64, y: f64, r: f64) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: [mm(x), mm(y)],
        radius: mm(r),
    }
}

/// A refusal as a person reads it.
struct Said {
    headline: String,
    account: String,
    /// The words of its levers that are said, in order.
    words: Vec<&'static str>,
    /// Which lever the size is, and the size that builds, in mm.
    size: Option<(usize, Option<f64>)>,
}

fn said(failure: &Failure) -> Said {
    let n = failure.notation(Notation::DEFAULT);
    let size = failure.levers.iter().enumerate().find_map(|(at, l)| {
        let FailureLever::Slot { builds, .. } = l else {
            return None;
        };
        let mm = builds.as_ref().map(|told| {
            let told = told.told_in(n).to_string();
            told.trim_end_matches(" mm")
                .parse()
                .unwrap_or_else(|_| panic!("the size reads in mm: {told}"))
        });
        Some((at, mm))
    });
    Said {
        headline: failure.headline(n).to_string(),
        account: failure
            .account(n)
            .expect("the clearance decision writes its account")
            .to_string(),
        words: failure
            .levers
            .iter()
            .filter_map(|l| match l {
                FailureLever::Words(words) => Some(*words),
                _ => None,
            })
            .collect(),
        size,
    }
}

/// The blend of `size` mm over `edges` of `on`: the document and the
/// blend, and what its failure says where it failed.
fn blend(
    (doc, on): (&ProfileDoc, RecipeNodeId),
    edges: &[StableName],
    size: f64,
    chamfer: bool,
) -> (ProfileDoc, RecipeNodeId, Option<Said>) {
    let node = if chamfer {
        Node::chamfer(on, mm(size), edges.to_vec())
    } else {
        Node::fillet(on, mm(size), edges.to_vec())
    };
    let (doc, node) = mint(&doc.clone(), node);
    let ev = eval(&doc);
    let said =
        crate::fixture::own_failure(&ev, node).map(|e| said(&e.failure(&doc, Speaker::of(&doc))));
    assert!(
        said.is_some() || ev.usable(node).is_ok(),
        "neither built nor failed"
    );
    (doc, node, said)
}

/// **Two bands that no order fits in one face are told a size, and not
/// to be made one after another**: every pair of an 80 × 50 × 6 mm
/// plate's vertical edges that share a wall, at sizes that together
/// pass it. The size stated builds as typed, and following the split,
/// which no longer is offered, is refused at the second blend.
#[test]
fn two_bands_too_big_for_a_face_are_told_the_size_that_builds() {
    let (doc, plate, edges) = solid("remedy-two", vec![rect(80.0, 50.0)], 6.0);
    let vertical: Vec<_> = edges
        .into_iter()
        .filter(|name| format!("{name:?}").contains("LateralEdge"))
        .collect();
    assert_eq!(vertical.len(), 4, "the premise: four vertical edges");
    let (mut short, mut long) = (0, 0);
    for i in 0..4 {
        for j in (i + 1)..4 {
            for chamfer in [false, true] {
                let pair = [vertical[i].clone(), vertical[j].clone()];
                let (_, _, Some(said)) = blend((&doc, plate), &pair, 40.0, chamfer) else {
                    // The two across a diagonal share no wall.
                    continue;
                };
                let (room, builds) = if said.headline.contains("the 50 mm between") {
                    short += 1;
                    ("50 mm", 24.9)
                } else {
                    long += 1;
                    ("80 mm", 39.9)
                };
                assert_eq!(
                    said.headline,
                    format!(
                        "the two blends' setbacks, 80 mm together, do not fit in the {room} \
                         between this face's edges"
                    ),
                    "chamfer={chamfer}"
                );
                assert_eq!(
                    said.size,
                    Some((0, Some(builds))),
                    "chamfer={chamfer} {room}: the size comes first, with the size that builds"
                );
                assert!(
                    !said.words.contains(&SPLIT),
                    "chamfer={chamfer} {room}: the split is offered: {:?}",
                    said.words
                );
                assert!(
                    blend((&doc, plate), &pair, builds, chamfer).2.is_none(),
                    "chamfer={chamfer}: the stated {builds} mm builds"
                );
                let (one, first, refused) = blend((&doc, plate), &pair[..1], 40.0, chamfer);
                assert!(refused.is_none(), "the premise: the first alone builds");
                assert!(
                    blend((&one, first), &pair[1..], 40.0, chamfer).2.is_some(),
                    "chamfer={chamfer} {room}: the second builds on the first, so the split \
                     is a remedy the refusal should have named"
                );
            }
        }
    }
    assert_eq!((short, long), (4, 4), "each wall's pair, both verbs");
}

/// **A hole's rim, whose setback is no plane–plane link's, states a size
/// too**: the 80 × 50 × 6 mm plate with a 10 mm hole, its whole top rim
/// blended at 22 mm.
#[test]
fn a_whole_rim_too_big_for_its_face_states_a_size_that_builds() {
    let (doc, plate, edges) = solid(
        "remedy-rim",
        vec![rect(80.0, 50.0), circle(40.0, 25.0, 5.0)],
        6.0,
    );
    let mut rims = 0;
    for i in 0..edges.len() {
        for j in (i + 1)..edges.len() {
            let pair = [edges[i].clone(), edges[j].clone()];
            // The two arcs of one rim, and no other pair, blend at 1 mm
            // where neither does alone.
            let alone = |e: &StableName| {
                blend((&doc, plate), std::slice::from_ref(e), 1.0, false)
                    .2
                    .is_none()
            };
            if pair.iter().any(alone) || blend((&doc, plate), &pair, 1.0, false).2.is_some() {
                continue;
            }
            rims += 1;
            for chamfer in [false, true] {
                let said = blend((&doc, plate), &pair, 22.0, chamfer)
                    .2
                    .expect("the premise: 22 mm does not fit");
                assert_eq!(said.size, Some((0, Some(5.99))), "chamfer={chamfer}");
                assert!(
                    blend((&doc, plate), &pair, 5.99, chamfer).2.is_none(),
                    "chamfer={chamfer}: the size stated builds"
                );
            }
        }
    }
    assert_eq!(rims, 2, "the premise: the hole's top and bottom rims");
}

/// **A blend that no size makes says so, and says what helps**: one of a
/// hole rim's two arcs, too big for the face. A smaller size is refused
/// too, where the band would stop at the seam, so the refusal leads with
/// the whole rim, and the size it leaves states no number.
#[test]
fn half_a_rim_is_told_that_no_smaller_size_builds_and_to_take_the_whole() {
    let (doc, plate, edges) = solid(
        "remedy-half-rim",
        vec![rect(80.0, 50.0), circle(40.0, 25.0, 5.0)],
        100.0,
    );
    let mut halves = 0;
    for edge in &edges {
        for chamfer in [false, true] {
            let at = |size| blend((&doc, plate), std::slice::from_ref(edge), size, chamfer).2;
            let Some(said) = at(28.0).filter(|s| s.headline.contains("the 28 mm setback")) else {
                continue;
            };
            halves += 1;
            assert_eq!(
                said.headline,
                "the 28 mm setback does not fit in the 20 mm between this face's edges; no \
                 smaller size tried, down to 1.99 mm, builds either",
                "chamfer={chamfer}"
            );
            assert_eq!(
                said.words,
                ["pick every edge of this rim, so that the blend goes all the way round it"],
                "chamfer={chamfer}"
            );
            assert_eq!(said.size, Some((1, None)), "chamfer={chamfer}");
            assert!(
                said.account.contains("; at 1.99 mm, "),
                "chamfer={chamfer}: the account says what refuses there: {}",
                said.account
            );
            assert!(at(1.99).is_some(), "chamfer={chamfer}: 1.99 mm is refused");
        }
    }
    assert_eq!(halves, 8, "the hole's four arcs, both verbs");
}

/// **A chamfer past a boss's axis states a size that builds**: its
/// refusal measures no setback against a room, and the door still
/// searches.
#[test]
fn a_chamfer_wider_than_a_boss_states_a_size_that_builds() {
    let (doc, boss, edges) = solid("remedy-boss", vec![circle(0.0, 0.0, 10.0)], 20.0);
    let mut stated = 0;
    for i in 0..edges.len() {
        for j in (i + 1)..edges.len() {
            let pair = [edges[i].clone(), edges[j].clone()];
            if blend((&doc, boss), &pair, 1.0, true).2.is_some() {
                continue;
            }
            let Some(said) = blend((&doc, boss), &pair, 12.0, true).2 else {
                continue;
            };
            assert_eq!(
                said.headline,
                "the material the blend removes reaches a boundary of this face"
            );
            let Some((0, Some(size))) = said.size else {
                panic!("a size that builds leads: {:?}", said.size);
            };
            assert!((9.0..10.0).contains(&size), "under the radius: {size}");
            assert!(
                blend((&doc, boss), &pair, size, true).2.is_none(),
                "the stated {size} mm builds"
            );
            stated += 1;
        }
    }
    assert!(stated > 0, "the premise: a rim of the boss refuses 12 mm");
}
