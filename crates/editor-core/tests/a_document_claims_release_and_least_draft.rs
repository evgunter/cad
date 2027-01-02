//! **A document claims that a body releases, and that faces have a least
//! draft** (DRAFT-DESIGN DR6, DESIGN `[assertions]`).
//!
//! What the claims answer here is by hand: a block pulled along its height
//! releases, a notch across the pull holds it fast by its own width, and a
//! wall drafted by `α` leans by `α`. The kernel's own suites hold what its
//! doors decide. These hold that a document asks them the right question,
//! asks it again when the document changes, and tells an answer that is no
//! pass as none.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::eval;
use crate::fixture::{self, ang, fname, len};
use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::mould::{ClaimedFace, DraftVerdict, LeastDraftRefusal, ReleaseVerdict};
use editor_core::pose::{PoseRole, RoleRead};
use editor_core::{
    AssertionVerdict, BodyRead, BoundShape, BoundShapeFault, CapEnd, Dimension, DocEdit, EditError,
    EvalOptions, Evaluation, Formula, FreeVar, Node, NodeErrorKind, Operand, OperandSlot,
    ProfileDoc, RecipeNodeId, RoleSeg, SiteName, SlotId, StableName, ValuePayload, VarDecl,
    VarName, apply, load, save,
};
use geom_core::Tol;

const DEG: f64 = core::f64::consts::PI / 180.0;

fn rect(x: (f64, f64), y: (f64, f64)) -> Vec<(f64, f64)> {
    vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

fn slab(doc: ProfileDoc, outline: Vec<(f64, f64)>, h: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = fixture::insert(doc, Node::Profile(fixture::desc(vec![outline])));
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(h),
            slide: editor_core::straight(),
        },
    )
}

/// `[0,4] × [0,3] × [0,2]`.
fn block() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("claimed_block", Tol::witness());
    slab(doc, rect((0.0, 4.0), (0.0, 3.0)), 2.0)
}

/// The role of the top of the sweep `of`.
fn end_cap(doc: &ProfileDoc, of: RecipeNodeId) -> RoleSeg {
    editor_core::test_support::cap_role(doc, of, CapEnd::End, Tol::witness())
}

fn sides(doc: &ProfileDoc, block: RecipeNodeId) -> Vec<StableName> {
    (0..4)
        .map(|i| fname(block, fixture::wall(doc, block, i)))
        .collect()
}

/// The block with a notch in its side `x = 0`: a `V` with its mouth over `y`
/// in `1..2` and its fold a unit in, at `(1, 1.5)`. At `x` the notch is
/// `1 - x` across.
fn notched() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("claimed_notch", Tol::witness());
    let mut outline = rect((0.0, 4.0), (0.0, 3.0));
    outline.extend([(0.0, 2.0), (1.0, 1.5), (0.0, 1.0)]);
    slab(doc, outline, 2.0)
}

/// The direction `along`, read off `body`'s own faces.
fn pull(doc: &ProfileDoc, body: RecipeNodeId, along: [f64; 3]) -> RoleRead<Operand> {
    let plane = fixture::plane_on(doc, Operand::output(body, 0), [0.0; 3], along);
    RoleRead::through(plane.read, PoseRole::Normal)
}

const UP: [f64; 3] = [0.0, 0.0, 1.0];
/// Across the arms of [`notched`].
const ACROSS: [f64; 3] = [0.0, 1.0, 0.0];

/// `block`'s four walls drafted by `angle` from its base.
fn drafted(doc: ProfileDoc, block: RecipeNodeId, angle: Formula) -> (ProfileDoc, RecipeNodeId) {
    let base = fixture::plane_on(&doc, Operand::output(block, 0), [0.0; 3], UP);
    let node = Node::draft(
        Operand::output(block, 0),
        sides(&doc, block),
        base,
        pull(&doc, block, UP),
        angle,
    );
    fixture::insert(doc, node)
}

/// A least draft of `faces` of `body` up its z.
fn claims_draft(
    doc: ProfileDoc,
    body: RecipeNodeId,
    faces: Option<Vec<StableName>>,
    angle: Formula,
) -> (ProfileDoc, RecipeNodeId) {
    let along = pull(&doc, body, UP);
    let node = Node::least_draft(Operand::output(body, 0), faces, along, angle);
    fixture::insert(doc, node)
}

fn claims_release(
    doc: ProfileDoc,
    body: RecipeNodeId,
    along: [f64; 3],
) -> (ProfileDoc, RecipeNodeId) {
    let along = pull(&doc, body, along);
    fixture::insert(doc, Node::releases(Operand::output(body, 0), along))
}

fn said(ev: &Evaluation<f64>, claim: RecipeNodeId) -> &AssertionVerdict<f64> {
    match ev.value(claim).map(|v| &v.payload) {
        Some(ValuePayload::Assertion(verdict)) => verdict,
        other => panic!("a verdict, got {other:?}: {:?}", ev.node_error(claim)),
    }
}

fn release(doc: &ProfileDoc, claim: RecipeNodeId) -> ReleaseVerdict {
    match said(&eval::<f64>(doc), claim) {
        AssertionVerdict::Releases(verdict) => (**verdict).clone(),
        other => panic!("a release's verdict, got {other:?}"),
    }
}

fn least(doc: &ProfileDoc, claim: RecipeNodeId) -> DraftVerdict {
    match said(&eval::<f64>(doc), claim) {
        AssertionVerdict::LeastDraft(verdict) => (**verdict).clone(),
        other => panic!("a least draft's verdict, got {other:?}"),
    }
}

fn refused(doc: &ProfileDoc, node: RecipeNodeId) -> NodeErrorKind {
    let ev = eval::<f64>(doc);
    match fixture::own_failure(&ev, node) {
        Some(e) => e.kind.clone(),
        None => panic!("a refusal, got {:?}", ev.stand(node)),
    }
}

fn name(face: &ClaimedFace) -> &StableName {
    match &face.cited {
        SiteName::Named(name) => name,
        other => panic!("a face of the part is named, got {other:?}"),
    }
}

fn set(doc: &ProfileDoc, node: RecipeNodeId, slot: SlotId, value: Operand) -> ProfileDoc {
    let edit = DocEdit::SetParam {
        node,
        slot,
        value: value.into(),
        fresh: Vec::new(),
    };
    apply(doc, &edit, Tol::witness()).expect("the edit").doc
}

fn set_angle(doc: &ProfileDoc, claim: RecipeNodeId, angle: f64) -> ProfileDoc {
    let edit = DocEdit::SetParam {
        node: claim,
        slot: SlotId::LeastDraft,
        value: ang(angle).into(),
        fresh: Vec::new(),
    };
    apply(doc, &edit, Tol::witness()).expect("the angle").doc
}

fn near(got: f64, want: f64) {
    assert!((got - want).abs() < 1e-6, "{got}, and by hand {want}");
}

// ---- What they answer. ----

/// **A notch across the pull holds a part fast**, told by a line between its
/// two sides, as long as the notch is wide there. Along the notch the part
/// releases, as a plain block does.
#[test]
fn a_notch_across_the_pull_holds_a_block_fast() {
    let (doc, block) = block();
    let (doc, claim) = claims_release(doc, block, UP);
    assert_eq!(release(&doc, claim), ReleaseVerdict::Releases);

    let (doc, part) = notched();
    let (doc, held) = claims_release(doc, part, ACROSS);
    let (doc, free) = claims_release(doc, part, UP);
    let verdict = release(&doc, held);
    assert_eq!(verdict.holds(), Some(false));
    let ReleaseVerdict::Undercut(line) = verdict else {
        panic!("an undercut")
    };
    near(line.gap, 1.0 - line.from[0]);
    near((line.to[1] - line.from[1]).abs(), line.gap);
    near((line.to[1] + line.from[1]) / 2.0, 1.5);
    near(line.to[0], line.from[0]);
    near(line.to[2], line.from[2]);
    assert!(0.0 < line.reach && line.reach <= 1.0, "{}", line.reach);
    // The two sides of the notch, one each.
    let side = |i| fname(part, fixture::wall(&doc, part, i));
    let told = [name(&line.leaves), name(&line.enters)];
    for want in [side(4), side(5)] {
        assert!(told.contains(&&want), "{told:?} tells {want:?}");
    }
    assert_eq!(release(&doc, free), ReleaseVerdict::Releases);
}

/// A wall drafted by 2° leans by 2°: a claim of 2° holds, and one of 3° is
/// short at a point of a wall, by the wall's slant times `sin 1° / cos 3°`.
/// The caps are square to the pull, so the whole body holds as its walls do.
#[test]
fn a_drafted_wall_has_its_draft_and_no_more() {
    let (doc, block) = block();
    let (doc, part) = drafted(doc, block, ang(2.0 * DEG));
    let walls = sides(&doc, block);
    for faces in [Some(walls.clone()), None] {
        let (doc, claim) = claims_draft(doc.clone(), part, faces, ang(2.0 * DEG));
        assert_eq!(least(&doc, claim), DraftVerdict::Drafted);
        let doc = set_angle(&doc, claim, 3.0 * DEG);
        let verdict = least(&doc, claim);
        assert_eq!(
            (verdict.holds(), verdict.label()),
            (Some(false), "Violated")
        );
        let DraftVerdict::Short(short) = verdict else {
            panic!("a short face")
        };
        assert!(walls.contains(name(&short.face)));
        near(short.lean, 2.0 * DEG);
        let behind = 2.0 / (2.0 * DEG).cos() * DEG.sin() / (3.0 * DEG).cos();
        assert!(short.behind.below <= behind + 1e-6 && behind <= short.behind.above + 1e-6);
        assert!(short.behind.below > 0.5 * behind);
        near(short.tall.above, 2.0);
        assert!((0.0..=2.0).contains(&short.at[2]), "{:?}", short.at);
    }
}

/// **One variable is the draft and the claim of it**: moving it moves both,
/// and the claim goes on holding.
#[test]
fn one_variable_drafts_the_walls_and_claims_their_draft() {
    let (doc, block) = block();
    let taper = VarName::from_static("taper");
    let declare = DocEdit::DeclareVar {
        name: taper.clone(),
        def: VarDecl::Free(FreeVar::continuous(Dimension::Angle, 2.0 * DEG)),
    };
    let doc = apply(&doc, &declare, Tol::witness()).expect("declared").doc;
    let read = || Formula::named(taper.clone(), Dimension::Angle);
    let (doc, part) = drafted(doc, block, read());
    let (doc, claim) = claims_draft(doc, part, None, read());
    for angle in [2.0, 7.0, 0.5] {
        let var = doc.var_named(taper.as_str()).expect("the variable");
        let edit = DocEdit::SetVarValue {
            var: var.into(),
            value: editor_core::FreeValue::Continuous(angle * DEG),
        };
        let doc = apply(&doc, &edit, Tol::witness()).expect("moved").doc;
        assert_eq!(least(&doc, claim), DraftVerdict::Drafted, "{angle}");
    }
}

/// **A verdict stands where the part does**: of a copy moved and turned, the
/// line's points are the copy's, and its pull is read off the copy.
#[test]
fn a_copys_undercut_stands_where_the_copy_does() {
    let (doc, part) = notched();
    let (doc, copy) = fixture::insert(doc, fixture::stood(Operand::output(part, 0)));
    // `y` of the part runs along `z` of its space, and its `z` along `−y`.
    let at = editor_core::test_support::pose(
        [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
        [70.0, -20.0, 50.0],
    );
    let doc = fixture::pin(doc, copy, &at, &EvalOptions::default());
    let source = {
        let (doc, claim) = claims_release(doc.clone(), part, ACROSS);
        release(&doc, claim)
    };
    let along = pull(&doc, copy, ACROSS);
    let (doc, claim) = fixture::insert(doc, Node::releases(Operand::output(copy, 0), along));
    let (ReleaseVerdict::Undercut(own), ReleaseVerdict::Undercut(moved)) =
        (source, release(&doc, claim))
    else {
        panic!("both are held fast")
    };
    near(moved.gap, own.gap);
    let carried = |p: [f64; 3]| [70.0 + p[0], -20.0 - p[2], 50.0 + p[1]];
    let mut want = [carried(own.from), carried(own.to)];
    let mut got = [moved.from, moved.to];
    for ends in [&mut want, &mut got] {
        ends.sort_by(|a, b| a[2].total_cmp(&b[2]));
    }
    for (got, want) in got.into_iter().zip(want) {
        for (got, want) in got.into_iter().zip(want) {
            near(got, want);
        }
    }
}

/// **A claim of one member of a family is of that member.**
#[test]
fn a_member_is_claimed_as_itself() {
    let doc = ProfileDoc::empty_derived("claimed_members", Tol::witness());
    let (doc, k) = fixture::index(doc, "k", 2);
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(fixture::desc(vec![rect((0.0, 4.0), (0.0, 3.0))])),
    );
    let taller = Formula::mul(fixture::scalar_of(k), len(1.0)).expect("a length");
    let (doc, family) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: Formula::add(len(2.0), taller).expect("a length"),
            slide: editor_core::straight(),
        },
    );
    let doc = fixture::yielded(doc, family);
    for (i, tall) in [(0, 2.0), (1, 3.0)] {
        let read = BodyRead::member(family, &[i]);
        let cap = fname(family, end_cap(&doc, family));
        let level = fixture::plane(Operand::select(read.clone(), vec![cap]));
        let along = RoleRead::through(level, PoseRole::Normal);
        let wall = sides(&doc, family)[1].clone();
        for faces in [Some(vec![wall]), None] {
            let node = Node::least_draft(read.clone(), faces, along.clone(), ang(DEG));
            let (doc, claim) = fixture::insert(doc.clone(), node);
            let DraftVerdict::Short(short) = least(&doc, claim) else {
                panic!("an upright wall has no draft")
            };
            near(short.tall.above, tall);
        }
        let (doc, claim) = fixture::insert(doc.clone(), Node::releases(read, along));
        assert_eq!(release(&doc, claim), ReleaseVerdict::Releases);
    }
}

// ---- What is no pass. ----

/// **A claim that asks nothing fails its node**: of no face, at an angle no
/// face can be asked, of a body that is gone, and of a face that is.
#[test]
fn a_claim_that_asks_nothing_is_no_verdict() {
    let (doc, block) = block();
    // Of no faces: no document holds the claim.
    let of_none = |refusal: EditError| {
        matches!(
            refusal,
            EditError::SelectionShape {
                fault: editor_core::SelectionFault::Count { count: 0, .. },
                ..
            }
        )
    };
    let nothing = || Operand::select(Operand::output(block, 0), Vec::new());
    let node = Node::least_draft(
        Operand::output(block, 0),
        Some(Vec::new()),
        pull(&doc, block, UP),
        ang(DEG),
    );
    let insert = DocEdit::InsertNode {
        node: Box::new(node),
        fresh: Vec::new(),
    };
    let refusal = doc.apply(&insert, Tol::witness());
    assert!(of_none(refusal.expect_err("a claim of nothing")));
    for angle in [-1.0, 90.0, 120.0] {
        let (doc, claim) = claims_draft(doc.clone(), block, None, ang(angle * DEG));
        let NodeErrorKind::LeastDraft { error } = refused(&doc, claim) else {
            panic!("{angle}: the claim's own refusal")
        };
        assert!(matches!(*error, LeastDraftRefusal::Angle(_)), "{angle}");
    }
    // An edit that empties the selection is the same.
    let (held, claim) = claims_draft(doc.clone(), block, Some(sides(&doc, block)), ang(0.0));
    assert_eq!(least(&held, claim), DraftVerdict::Drafted);
    let emptied = DocEdit::SetParam {
        node: claim,
        slot: SlotId::Operand(OperandSlot::Leaning),
        value: nothing().into(),
        fresh: Vec::new(),
    };
    let refusal = held.apply(&emptied, Tol::witness());
    assert!(of_none(refusal.expect_err("an emptied claim")));
    // A face the body no longer has.
    let cap = fname(block, end_cap(&doc, block));
    let stale = StableName {
        path: vec![end_cap(&doc, block), end_cap(&doc, block)],
        ..cap
    };
    let (gone, claim) = claims_draft(doc.clone(), block, Some(vec![stale]), ang(DEG));
    let kind = refused(&gone, claim);
    assert!(
        matches!(kind, NodeErrorKind::SelectResolve { .. }),
        "{kind:?}"
    );
    // No body at all.
    let read = || Operand::output(block, 0);
    let (doc, empty) = fixture::insert(
        doc,
        Node::Subtract {
            from: read().into(),
            tool: read().into(),
        },
    );
    let along = pull(&doc, block, UP);
    let (doc, a) = fixture::insert(
        doc,
        Node::releases(Operand::output(empty, 0), along.clone()),
    );
    let (doc, b) = fixture::insert(
        doc,
        Node::least_draft(Operand::output(empty, 0), None, along, ang(DEG)),
    );
    for claim in [a, b] {
        let kind = refused(&doc, claim);
        assert!(
            matches!(kind, NodeErrorKind::EmptyOperand { .. }),
            "{kind:?}"
        );
    }
}

/// **What was not decided is no pass, to any reader**: a wall short by an
/// amount inside the band says neither, in the verdict and in a Monte-Carlo
/// count of it.
#[test]
fn a_draft_inside_the_band_is_not_decided() {
    use editor_core::mc::{McConfig, monte_carlo};
    let (doc, block) = block();
    let tol = Tol::witness();
    let short = tol.get().eps * tol.get().k.sqrt();
    let (doc, claim) = claims_draft(doc, block, None, ang(short / 2.0));
    let verdict = least(&doc, claim);
    assert_eq!((verdict.holds(), verdict.label()), (None, "NotDecided"));
    let whole = AssertionVerdict::<f64>::LeastDraft(Box::new(verdict.clone()));
    assert_eq!((whole.holds(), whole.label()), (None, "NotDecided"));
    let DraftVerdict::NotDecided { face, .. } = &verdict else {
        panic!("not decided")
    };
    assert!(sides(&doc, block).contains(name(face)));

    let over = analyzed_box(&doc, &AnalysisPolicy::default());
    let config = McConfig {
        samples: 3,
        ..McConfig::default()
    };
    let report =
        monte_carlo(&doc, &over, &config, &editor_core::Stop::default(), tol).expect("the run");
    let row = &report.assertions[0];
    assert_eq!((row.node, row.holds, row.violated), (claim, 0, 0));
    assert_eq!(row.unevaluated, 3);
    assert_eq!(row.violation_fraction(), None);
}

/// **A release that is not decided is no pass**: a loft whose sides twist
/// has faces that lean by nothing the kernel reads. Its verdict names one,
/// and says why each way.
#[test]
fn a_release_that_is_not_decided_is_no_pass() {
    let doc = ProfileDoc::empty_derived("claimed_twist", Tol::witness());
    let square = rect((0.0, 1.0), (0.0, 1.0));
    let turned = vec![(0.5, -0.2), (1.2, 0.5), (0.5, 1.2), (-0.2, 0.5)];
    let (doc, first) = fixture::insert(doc, Node::Profile(fixture::desc(vec![square])));
    let (doc, second) = fixture::insert(doc, Node::Profile(fixture::desc(vec![turned])));
    let (doc, loft) = fixture::insert(
        doc,
        Node::Loft {
            first: first.into(),
            then: vec![editor_core::LoftSection {
                id: None,
                profile: second.into(),
                station: vec![editor_core::StationMove::Slide {
                    along: editor_core::Axis3::Z,
                    by: len(1.0),
                }],
            }],
            matching: editor_core::LoftMatch::InOrder,
            v_degree: Formula::count(1),
            first_id: None,
        },
    );
    let (doc, claim) = claims_release(doc, loft, UP);
    let verdict = release(&doc, claim);
    assert_eq!((verdict.holds(), verdict.label()), (None, "NotDecided"));
    let ReleaseVerdict::NotDecided { against, with } = &verdict else {
        panic!("not decided, got {verdict:?}")
    };
    let said = editor_core::spoken::spoken_by(&verdict, &doc).to_string();
    for why in [against, with] {
        // The reason is about two faces or one, and each is named.
        let about = match &why.why {
            topo::Unproven::Several { faces } => faces.to_vec(),
            topo::Unproven::Unread { face, .. }
            | topo::Unproven::Unsettled { face }
            | topo::Unproven::NotConvex { face }
            | topo::Unproven::Uncounted { face } => vec![*face],
            topo::Unproven::Together => Vec::new(),
        };
        let named: Vec<_> = why.faces.iter().map(|face| face.key).collect();
        assert_eq!(named, about);
        let face = editor_core::spoken::spoken_by(&why.faces[0], &doc).to_string();
        assert!(said.contains(&face), "{said} names {face}");
    }
}

/// **A scalar that cannot certify answers no release**: the claim is not
/// decided there, and says which scalar it was read at. The block releases
/// at `f64`.
#[test]
fn a_release_read_at_a_dual_is_not_decided() {
    let (doc, block) = block();
    let (doc, claim) = claims_release(doc, block, UP);
    assert_eq!(release(&doc, claim), ReleaseVerdict::Releases);
    let ev = eval::<geom_core::Dual64>(&doc);
    let Some(ValuePayload::Assertion(verdict)) = ev.value(claim).map(|v| &v.payload) else {
        panic!("a verdict, got {:?}", ev.node_error(claim))
    };
    assert_eq!((verdict.holds(), verdict.label()), (None, "NotDecided"));
    let AssertionVerdict::Releases(verdict) = verdict else {
        panic!("a release's verdict, got {verdict:?}")
    };
    assert_eq!(
        **verdict,
        ReleaseVerdict::NeedsCertifyingLane { scalar: "dual" }
    );
}

/// A sample's verdict that is decided is counted as what it is.
#[test]
fn a_decided_claim_is_counted_as_it_was_decided() {
    use editor_core::mc::{McConfig, monte_carlo};
    let (doc, block) = block();
    let (doc, a) = claims_release(doc, block, UP);
    let (doc, b) = claims_draft(doc, block, None, ang(DEG));
    let over = analyzed_box(&doc, &AnalysisPolicy::default());
    let config = McConfig {
        samples: 2,
        ..McConfig::default()
    };
    let report = monte_carlo(
        &doc,
        &over,
        &config,
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the run");
    let rows: Vec<_> = report
        .assertions
        .iter()
        .map(|r| (r.node, r.holds, r.violated, r.unevaluated))
        .collect();
    assert_eq!(rows, [(a, 2, 0, 0), (b, 0, 2, 0)]);
}

// ---- When they are asked again. ----

/// **Every edit that changes the question is asked again over a prior run**,
/// and an edit that does not is served: the angle, the pull, the faces, and
/// the whole body against a selection of all of it.
#[test]
fn an_edit_of_a_claim_is_asked_again() {
    let (doc, block) = block();
    let walls = sides(&doc, block);
    let cap = fname(block, end_cap(&doc, block));
    let (doc, claim) = claims_draft(doc, block, Some(vec![cap.clone()]), ang(DEG));
    let before = eval::<f64>(&doc);
    assert_eq!(said(&before, claim).holds(), Some(true));
    let faces = |names| {
        set(
            &doc,
            claim,
            SlotId::Operand(OperandSlot::Leaning),
            Operand::select(Operand::output(block, 0), names),
        )
    };
    // Along the block's first edge, which runs in `x`.
    let edge = |doc: &ProfileDoc, body, n| fixture::prism_edges(doc, body, n)[0].clone();
    let sideways = |doc: &ProfileDoc, body, n| {
        let of = Operand::select(Operand::output(body, 0), vec![edge(doc, body, n)]);
        Operand::Pose(Box::new(editor_core::pose::PoseDef::Axis { of }))
    };
    let turned = set(
        &doc,
        claim,
        SlotId::Operand(OperandSlot::Pull),
        sideways(&doc, block, 4),
    );
    let whole = set(
        &doc,
        claim,
        SlotId::Operand(OperandSlot::Leaning),
        Operand::output(block, 0),
    );
    let key = |ev: &Evaluation<f64>| ev.value(claim).expect("a value").content_key;
    for (what, edited, holds) in [
        ("the angle", set_angle(&doc, claim, 2.0 * DEG), true),
        ("the pull", turned, false),
        ("the faces", faces(vec![walls[0].clone()]), false),
        ("the whole body", whole, false),
    ] {
        let after = fixture::run_with_prior(&edited, &before);
        assert_ne!(key(&before), key(&after), "{what}");
        assert_eq!(said(&after, claim).holds(), Some(holds), "{what}");
    }

    // Across the arms it is held fast, and along them it is let go.
    let (doc, part) = notched();
    let (doc, claim) = claims_release(doc, part, ACROSS);
    let before = eval::<f64>(&doc);
    assert_eq!(said(&before, claim).holds(), Some(false));
    let turned = set(
        &doc,
        claim,
        SlotId::Operand(OperandSlot::Pull),
        sideways(&doc, part, 7),
    );
    let after = fixture::run_with_prior(&turned, &before);
    assert_eq!(said(&after, claim).holds(), Some(true));
}

/// **Over a box of its parameters a claim answers for all of it**: a block
/// of any height in the box releases, and its walls have no draft.
#[test]
fn a_claim_over_a_box_answers_for_the_box() {
    let (doc, block) = block();
    let (doc, a) = claims_release(doc, block, UP);
    let (doc, b) = claims_draft(doc, block, None, ang(DEG));
    let over = analyzed_box(&doc, &AnalysisPolicy::default());
    for (claim, holds) in [(a, true), (b, false)] {
        let said = editor_core::drive::assertion_at(
            &doc,
            claim,
            &ParamBox::of(&over),
            editor_core::drive::SymbolicDials::default(),
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .expect("the replay is not stopped")
        .expect("a verdict");
        assert_eq!(said.holds(), Some(holds), "{said:?}");
    }
}

// ---- How they are held. ----

/// A document saves and loads both claims as they were written, and a mix of
/// two claims' fields does not load.
#[test]
fn both_claims_save_and_load() {
    let (doc, block) = block();
    let (doc, _) = claims_release(doc, block, UP);
    let (doc, _) = claims_draft(doc.clone(), block, Some(sides(&doc, block)), ang(DEG));
    let (doc, _) = claims_draft(doc, block, None, ang(DEG));
    let text = save(&doc, Tol::witness()).expect("it saves");
    let back = load(&text, Tol::witness()).expect("it loads");
    assert_eq!(back, doc);
    let mixed = text.replacen("\"body\"", "\"faces\"", 1);
    assert_ne!(mixed, text);
    assert!(load(&mixed, Tol::witness()).is_err());
}

/// Neither claim has a choice of bound, so the bound shape's door refuses
/// both.
#[test]
fn neither_claim_has_a_bound_to_reshape() {
    let (doc, block) = block();
    let (doc, a) = claims_release(doc, block, UP);
    let (doc, b) = claims_draft(doc, block, None, ang(DEG));
    for node in [a, b] {
        for shape in [BoundShape::AtLeast, BoundShape::Within] {
            let refused = apply(
                &doc,
                &DocEdit::SetBoundShape { node, shape },
                Tol::witness(),
            );
            assert!(matches!(
                refused,
                Err(EditError::BoundShape {
                    fault: BoundShapeFault::OneShape,
                    ..
                })
            ));
        }
    }
}

/// Each seat admits what the claim can be of, and a verdict is said with its
/// faces' names.
#[test]
fn a_verdict_is_said_with_the_faces_it_is_about() {
    let (doc, part) = notched();
    let (doc, held) = claims_release(doc, part, ACROSS);
    let (doc, short) = claims_draft(doc, part, None, ang(DEG));
    let release = release(&doc, held);
    let ReleaseVerdict::Undercut(line) = &release else {
        panic!("held fast")
    };
    let said = editor_core::spoken::spoken_by(&release, &doc).to_string();
    for face in [&line.leaves, &line.enters] {
        let face = editor_core::spoken::spoken_by(face, &doc).to_string();
        assert!(said.contains(&face), "{said} names {face}");
    }
    let least = least(&doc, short);
    let DraftVerdict::Short(short) = &least else {
        panic!("short")
    };
    let said = editor_core::spoken::spoken_by(&least, &doc).to_string();
    let face = editor_core::spoken::spoken_by(&short.face, &doc).to_string();
    assert!(said.contains(&face), "{said} names {face}");
}

/// The role `claim` reads its pull through.
fn pull_role(doc: &ProfileDoc, claim: RecipeNodeId) -> Option<PoseRole> {
    match doc.node(claim) {
        Some(Node::Assertion(
            editor_core::Claim::Releases { pull, .. } | editor_core::Claim::LeastDraft { pull, .. },
        )) => pull.role,
        other => panic!("a claim about a mould, got {other:?}"),
    }
}

/// **A claim's pull is rewritten whole, its role with it**: written along
/// another plane's normal, or the other way along it, each claim answers as one
/// written so from the start, and a plane with no role is refused rather than
/// read through the role that was there.
#[test]
fn a_pull_is_rewritten_whole_with_its_role() {
    let (doc, part) = notched();
    let (doc, free) = claims_release(doc, part, UP);
    let (doc, upright) = claims_draft(doc, part, None, ang(DEG));
    assert_eq!(release(&doc, free), ReleaseVerdict::Releases);
    let write = |claim, value| DocEdit::SetParam {
        node: claim,
        slot: SlotId::Operand(OperandSlot::Pull),
        value,
        fresh: Vec::new(),
    };
    let across = pull(&doc, part, ACROSS);
    let back = RoleRead::plain(Operand::Pose(Box::new(editor_core::pose::PoseDef::Flip {
        pose: across.clone(),
    })));
    let body = || Operand::output(part, 0);
    for read in [across.clone(), back] {
        for claim in [free, upright] {
            let edit = write(claim, read.clone().into());
            let moved = apply(&doc, &edit, Tol::witness()).expect("the edit").doc;
            assert_eq!(pull_role(&moved, claim), read.role);
            let node = match claim == free {
                true => Node::releases(body(), read.clone()),
                false => Node::least_draft(body(), None, read.clone(), ang(DEG)),
            };
            let (written, same) = fixture::insert(doc.clone(), node);
            let (moved_ev, written_ev) = (eval::<f64>(&moved), eval::<f64>(&written));
            assert_eq!(said(&moved_ev, claim), said(&written_ev, same));
            if claim == free {
                assert_ne!(release(&moved, claim), ReleaseVerdict::Releases);
            }
        }
    }
    for claim in [free, upright] {
        let plain = write(claim, across.read.clone().into());
        assert!(matches!(
            apply(&doc, &plain, Tol::witness()),
            Err(EditError::SlotVarKind {
                slot: SlotId::Operand(OperandSlot::Pull),
                ..
            })
        ));
    }
}

/// **A pull read off a body that is deleted goes on, role and all**, to the
/// body that one continues: a drafted block's claims, with the draft
/// deleted, are of the block along the same axis, where its walls are
/// upright again.
#[test]
fn a_pull_goes_on_when_the_draft_it_is_read_off_is_deleted() {
    let (doc, source) = block();
    let (doc, part) = drafted(doc, source, ang(2.0 * DEG));
    let (doc, free) = claims_release(doc, part, UP);
    let walls = sides(&doc, source);
    let (doc, asked) = claims_draft(doc, part, Some(walls), ang(DEG));
    assert_eq!(release(&doc, free), ReleaseVerdict::Releases);
    assert_eq!(least(&doc, asked), DraftVerdict::Drafted);

    let splice = editor_core::continuation::splice(&doc, part)
        .expect("the delete splices")
        .expect("the draft is live");
    let mut run = editor_core::Recording::start(&doc, Tol::witness());
    splice.apply(&mut run).expect("the splice applies");
    let doc = run.finish().expect("the action finishes").doc;
    for claim in [free, asked] {
        assert_eq!(pull_role(&doc, claim), Some(PoseRole::Normal));
    }
    assert_eq!(release(&doc, free), ReleaseVerdict::Releases);
    let DraftVerdict::Short(short) = least(&doc, asked) else {
        panic!("an upright wall has no draft")
    };
    near(short.lean, 0.0);
}

/// **An undercut's ends are on the faces they are told with**, in the pull's
/// direction: across the notch the line leaves by the side nearer `y = 1`,
/// which rises to the fold, and enters by the one that falls from it.
#[test]
fn an_undercut_leaves_by_the_face_it_starts_on() {
    let (doc, part) = notched();
    let (doc, stuck) = claims_release(doc, part, ACROSS);
    let ReleaseVerdict::Undercut(line) = release(&doc, stuck) else {
        panic!("the notch holds it fast")
    };
    let wall = |i| fname(part, fixture::wall(&doc, part, i));
    // The outline's sixth side is from the fold to `(0, 1)`, its fifth from
    // `(0, 2)` to the fold.
    for (face, [x, y, _], side, on) in [
        (&line.leaves, line.from, 5, 1.0),
        (&line.enters, line.to, 4, 2.0),
    ] {
        assert_eq!(name(face), &wall(side));
        near(y, on + (1.5 - on) * x);
    }
    near(line.to[1] - line.from[1], line.gap);
}

/// **A pull is read in the body's own frame**: a copy turned so that the
/// notch's arms lie apart along `z`, pulled along another body's faces, is
/// held fast along `z` and along no other axis.
#[test]
fn a_turned_copy_is_pulled_along_another_bodys_face() {
    let (doc, part) = notched();
    let (doc, block) = slab(doc, rect((0.0, 4.0), (0.0, 3.0)), 2.0);
    let (doc, copy) = fixture::insert(doc, fixture::stood(Operand::output(part, 0)));
    let (doc, other) = fixture::insert(doc, fixture::stood(Operand::output(block, 0)));
    let stand = |doc, of, turn, at| {
        let pose = editor_core::test_support::pose(turn, at);
        fixture::pin(doc, of, &pose, &EvalOptions::default())
    };
    // The part's `y` along `z`, and its `z` against `y`.
    let turned = [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]];
    let square = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let doc = stand(doc, copy, turned, [70.0, -20.0, 50.0]);
    let doc = stand(doc, other, square, [90.0, 0.0, 0.0]);
    for (along, releases) in [(UP, false), (ACROSS, true), ([1.0, 0.0, 0.0], true)] {
        let pull = pull(&doc, other, along);
        let claim = Node::releases(Operand::output(copy, 0), pull);
        let (doc, claim) = fixture::insert(doc.clone(), claim);
        assert_eq!(release(&doc, claim).holds(), Some(releases), "{along:?}");
    }
}
