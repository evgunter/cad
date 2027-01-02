//! **What a refused blend offers is what works** (GUI-DESIGN G6): each
//! remedy that a clearance refusal names is followed here, through the
//! document. The split is named only where it was built, a size is
//! one that builds, and where no smaller size does, the refusal says so
//! and names what helps.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::test_support::evaluate;
use editor_core::{
    AuthoredNode, CancelToken, DocEdit, DocumentId, EvalOptions, Evaluation, Failure, FailureLever,
    Formula, LoopEntry, LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, Speaker,
    StableName, apply,
};
use geom_core::{Notation, Tell, Tol};

const SPLIT: &str = sweep::blend::FILLET3_CLEARANCE_SPLIT_RECOURSE;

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
    loops: Vec<LoopEntry<Formula>>,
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
            slide: editor_core::straight(),
        },
    );
    let edges = editor_core::all_edges(&eval(&doc), extrude);
    (doc, extrude, edges)
}

/// The edges of the cap at `end` (`Start` or `End`), in the order the
/// loops were given.
fn cap(edges: &[StableName], end: &str) -> Vec<StableName> {
    let of = format!("RimEdge({end}");
    let on = |name: &&StableName| format!("{name:?}").contains(&of);
    edges.iter().filter(on).cloned().collect()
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
    /// Empty where the decision writes none.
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
            .map_or_else(String::new, |account| account.to_string()),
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
/// to be made one after another**: two vertical edges of an
/// 80 × 50 × 6 mm plate at 40 mm, across its short side and across its
/// long one. The size stated builds as typed, and following the split,
/// which is not offered, is refused at the second blend.
#[test]
fn two_bands_too_big_for_a_face_are_told_the_size_that_builds() {
    let (doc, plate, edges) = solid("remedy-two", vec![rect(80.0, 50.0).into()], 6.0);
    let vertical: Vec<_> = edges
        .into_iter()
        .filter(|name| format!("{name:?}").contains("LateralEdge"))
        .collect();
    assert_eq!(vertical.len(), 4, "the premise: four vertical edges");
    let mut sides = Vec::new();
    for (pair, chamfer) in [(0..2, false), (1..3, true)] {
        let pair = &vertical[pair];
        let said = blend((&doc, plate), pair, 40.0, chamfer)
            .2
            .expect("the premise: 40 mm twice does not fit");
        let side = said.headline.contains("the 50 mm between");
        let (room, builds) = if side { ("50", 24.9) } else { ("80", 39.9) };
        sides.push(room);
        assert_eq!(
            said.headline,
            format!(
                "the two blends' setbacks, 80 mm together, do not fit in the {room} mm \
                 between this face's edges"
            ),
        );
        assert_eq!(
            said.size,
            Some((0, Some(builds))),
            "{room} mm: the size comes first, with the size that builds"
        );
        assert!(
            !said.words.contains(&SPLIT),
            "{room} mm: the split is offered: {:?}",
            said.words
        );
        assert!(
            blend((&doc, plate), pair, builds, chamfer).2.is_none(),
            "{room} mm: the stated {builds} mm builds"
        );
        let (one, first, refused) = blend((&doc, plate), &pair[..1], 40.0, chamfer);
        assert!(refused.is_none(), "the premise: the first alone builds");
        assert!(
            blend((&one, first), &pair[1..], 40.0, chamfer).2.is_some(),
            "{room} mm: the second builds on the first, so the split is a remedy the \
             refusal should have named"
        );
    }
    sides.sort_unstable();
    assert_eq!(sides, ["50", "80"], "one pair across each side");
}

/// **A hole's rim, whose setback is no plane–plane link's, states a size
/// too**: the 80 × 50 × 6 mm plate with a 10 mm hole, its whole top rim
/// blended at 22 mm.
#[test]
fn a_whole_rim_too_big_for_its_face_states_a_size_that_builds() {
    let (doc, plate, edges) = solid(
        "remedy-rim",
        vec![rect(80.0, 50.0).into(), circle(40.0, 25.0, 5.0).into()],
        6.0,
    );
    let top = cap(&edges, "End");
    assert_eq!(top.len(), 6, "the premise: four sides and two arcs");
    for chamfer in [false, true] {
        let at = |size| blend((&doc, plate), &top[4..], size, chamfer).2;
        let said = at(22.0).expect("the premise: 22 mm does not fit");
        assert_eq!(said.size, Some((0, Some(5.99))), "chamfer={chamfer}");
        assert!(at(5.99).is_none(), "chamfer={chamfer}: 5.99 mm builds");
    }
}

/// **A blend that no size makes says so, and says what helps**: one of a
/// hole rim's two arcs, too big for the face. A smaller size is refused
/// too, where the band would stop at the seam, so the refusal leads with
/// the whole rim, which builds at that size, and the size it leaves
/// states no number.
#[test]
fn half_a_rim_is_told_that_no_smaller_size_builds_and_to_take_the_whole() {
    let (doc, plate, edges) = solid(
        "remedy-half-rim",
        vec![rect(80.0, 50.0).into(), circle(40.0, 25.0, 5.0).into()],
        100.0,
    );
    let top = cap(&edges, "End");
    assert_eq!(top.len(), 6, "the premise: four sides and two arcs");
    for chamfer in [false, true] {
        let at = |edges: &[StableName], size| blend((&doc, plate), edges, size, chamfer).2;
        let said = at(&top[4..5], 28.0).expect("the premise: 28 mm does not fit");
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
        assert_eq!(said.size, None, "chamfer={chamfer}: no radius to change");
        assert!(
            said.account.contains("; at 1.99 mm, "),
            "chamfer={chamfer}: the account says what refuses there: {}",
            said.account
        );
        assert!(
            at(&top[4..5], 1.99).is_some(),
            "chamfer={chamfer}: half the rim at 1.99 mm is refused"
        );
        assert!(
            at(&top[4..], 1.99).is_none(),
            "chamfer={chamfer}: the whole rim at 1.99 mm builds"
        );
    }
}

/// **A chamfer past a boss's axis states a size that builds**: its
/// refusal measures no setback against a room, and it is still
/// searched for.
#[test]
fn a_chamfer_wider_than_a_boss_states_a_size_that_builds() {
    let (doc, boss, edges) = solid("remedy-boss", vec![circle(0.0, 0.0, 10.0).into()], 20.0);
    let top = cap(&edges, "End");
    assert_eq!(top.len(), 2, "the premise: a rim of two arcs");
    let at = |size| blend((&doc, boss), &top, size, true).2;
    let said = at(12.0).expect("the premise: 12 mm is past the axis");
    assert_eq!(
        said.headline,
        "the material the blend removes reaches a boundary of this face"
    );
    let Some((0, Some(size))) = said.size else {
        panic!("a size that builds leads: {:?}", said.size);
    };
    assert!((9.0..10.0).contains(&size), "under the radius: {size}");
    assert!(at(size).is_none(), "the stated {size} mm builds");
}

/// **Where no size builds because a band stops at a corner that rounds
/// both ways, the lever is the corner's edges, and no smaller size is
/// offered beside "no smaller size builds"**: an L plate's long bottom
/// edge and the bottom edge that runs into its inner corner, at 14 mm.
/// Followed, the inner corner's other edges picked too build, at a size
/// the two bands' face has room for.
#[test]
fn a_band_that_stops_at_an_inner_corner_is_told_to_take_the_corners_edges() {
    let outline = [
        (0.0, 0.0),
        (0.08, 0.0),
        (0.08, 0.02),
        (0.03, 0.02),
        (0.03, 0.06),
        (0.0, 0.06),
    ];
    let ell = LoopProgram::polygon(outline).expect("finite corners");
    let (doc, ell, edges) = solid("remedy-ell", vec![ell.into()], 40.0);
    let bottom = cap(&edges, "Start");
    assert_eq!(bottom.len(), 6, "the premise: six sides");
    let two = [bottom[0].clone(), bottom[2].clone()];
    let said = blend((&doc, ell), &two, 14.0, false)
        .2
        .expect("the premise: 14 mm twice does not fit in 20 mm");
    assert_eq!(
        said.headline,
        "the two blends' setbacks, 28 mm together, do not fit in the 20 mm between this face's \
         edges; no smaller size tried, down to 0.999 mm, builds either"
    );
    assert_eq!(
        said.words,
        [
            "pick every edge at the corner where the band ends, or, where its edges round both \
             ways, the one that rounds unlike the other two alone"
        ]
    );
    assert_eq!(said.size, None, "no radius to change");
    // The corner's other bottom edge and its upright, picked too. The
    // upright between the third side and the fourth is named by one of
    // them, and the request builds with either's.
    let uprights: Vec<_> = edges
        .iter()
        .filter(|name| format!("{name:?}").contains("LateralEdge"))
        .collect();
    assert_eq!(uprights.len(), 6, "the premise: six uprights");
    for inner in &uprights[2..4] {
        let corner = [
            bottom[0].clone(),
            bottom[2].clone(),
            bottom[3].clone(),
            (*inner).clone(),
        ];
        assert!(
            blend((&doc, ell), &corner, 5.0, false).2.is_none(),
            "the corner's edges picked too build"
        );
    }
}

/// **Nobody is searched for who is not reading**: the 80 × 50 × 6 mm
/// plate's two edges at 40 mm, refused in a run that asks for no remedy
/// and in the runs a door makes for itself (`Stop::options`), states no
/// size and was asked for none.
#[test]
fn a_run_whose_refusals_nobody_reads_searches_for_no_size() {
    let (doc, plate, edges) = solid("remedy-unread", vec![rect(80.0, 50.0).into()], 6.0);
    let vertical: Vec<_> = edges
        .into_iter()
        .filter(|name| format!("{name:?}").contains("LateralEdge"))
        .collect();
    let (doc, node) = mint(&doc, Node::fillet(plate, mm(40.0), vertical[..2].to_vec()));
    let tries = |opts: EvalOptions| {
        let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &opts, Tol::witness());
        let e = crate::fixture::own_failure(&ev, node).expect("40 mm twice does not fit");
        let editor_core::NodeErrorKind::Blend {
            error: sweep::blend::BlendError::FaceClearanceUncertified { fit: Some(fit), .. },
            ..
        } = &e.kind
        else {
            panic!("the premise: a clearance refusal: {:?}", e.kind);
        };
        (fit.tries(), said(&e.failure(&doc, Speaker::of(&doc))).size)
    };
    assert_ne!(tries(EvalOptions::default()).0, 0, "a shown run searches");
    let quiet = EvalOptions {
        remedies: false,
        ..EvalOptions::default()
    };
    let door = editor_core::Stop::default().options(EvalOptions::default());
    for opts in [quiet, door] {
        assert_eq!(tries(opts), (0, Some((0, None))));
    }
}

/// **A cancel ends a refusal's search, and what it left is not kept**:
/// whenever the cancel comes, the run either completed with the size that
/// builds stated, or was canceled and holds nothing at the blend. The cancel
/// is walked over every check of the token the run makes
/// ([`CancelToken::at_check`]), so every moment it can come at is asked.
#[test]
fn a_canceled_search_leaves_no_refusal_without_its_size() {
    let (doc, plate, edges) = solid("remedy-cancel", vec![rect(80.0, 50.0).into()], 6.0);
    let vertical: Vec<_> = edges
        .into_iter()
        .filter(|name| format!("{name:?}").contains("LateralEdge"))
        .collect();
    // Which side the first two edges share is the names' order to say, and
    // the size that builds goes by the side.
    let whole = blend((&doc, plate), &vertical[..2], 40.0, false)
        .2
        .expect("the premise: 40 mm twice does not fit");
    let builds = if whole.headline.contains("the 50 mm between") {
        24.9
    } else {
        39.9
    };
    assert_eq!(whole.size, Some((0, Some(builds))), "{}", whole.headline);
    let (doc, node) = mint(&doc, Node::fillet(plate, mm(40.0), vertical[..2].to_vec()));
    // The cancel walks every check of the token a run makes, by count, not
    // the clock: the moment a reading goes wrong at repeats and is named.
    let mut completed = false;
    for at in 0..100_000 {
        let cancel = CancelToken::at_check(at);
        let ev = editor_core::evaluate::<f64>(
            &doc,
            None,
            &cancel,
            &EvalOptions::default(),
            Tol::witness(),
        );
        let size = |ev: &Evaluation<f64>| {
            crate::fixture::own_failure(ev, node)
                .map(|e| said(&e.failure(&doc, Speaker::of(&doc))).size)
        };
        match ev {
            Ok(ev) => {
                assert_eq!(
                    size(&ev),
                    Some(Some((0, Some(builds)))),
                    "completed, canceled at check {at}"
                );
                // A run whose cancel falls past its last check completes.
                if !cancel.is_canceled() {
                    completed = true;
                    break;
                }
            }
            // A run stopped after the blend settled holds what a whole one
            // does there, and one stopped before it holds nothing.
            Err(run) if run.owed(node).is_none() => assert_eq!(
                size(&run.reads_settled().into_evaluation()),
                Some(Some((0, Some(builds)))),
                "canceled at check {at}, a refusal without its size is kept"
            ),
            Err(_) => {}
        }
    }
    assert!(
        completed,
        "a cancel past the run's last check lets it complete"
    );
}
