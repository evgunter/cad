//! **A clearance refusal says what it found**: the pair it could not
//! decide with the body each face is on, the cause a lower door handed
//! it, and what a scope's name denotes before how many entities answer
//! to it.
//!
//! The rendering rows pin each sentence whole, so a change of words is
//! a change of this file. The door rows drive the selection refusals
//! through `clearance` from documents that reach them.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use std::collections::BTreeMap;

use editor_core::analysis::ParamBox;
use editor_core::clearance::{
    BracketBudget, CellBudget, CellFloor, CertificateArm, ClearanceRefusal, ClearanceVerdict,
    EngineRefusal, FaceScope, MinSeparationRefusal, NearPart, Selection, SelectionRefusal,
    SharedCell, StrangerPart, Which,
};
use editor_core::{
    EntityKind, EvalOptions, Node, ProfileDoc, RecipeNodeId, StableName, names::Entry,
};
use geom_core::{BandError, Tol};
use topo::entity::{EdgeKey, FaceKey, VertexKey};

use fixture::{insert, len};

/// A node whose tag is `3fa9c1d2a0b1`.
fn tagged() -> RecipeNodeId {
    RecipeNodeId::new(0, 0x3fa9_c1d2_a0b1_0042)
}

/// The selection refusal a clearance between `a` and `b` answers.
fn refused_selection(doc: &ProfileDoc, a: &Selection, b: &Selection) -> SelectionRefusal {
    let leaf = ParamBox::from_axes(BTreeMap::new());
    let report = crate::fixture::dials_clearance(
        doc,
        &leaf,
        a,
        b,
        editor_core::clearance::ClearanceBound::at_least(0.1),
        Tol::witness(),
    );
    match report.verdict() {
        ClearanceVerdict::Refused(ClearanceRefusal::Selection(r)) => r.clone(),
        other => panic!("expected a selection refusal, got {other:?}"),
    }
}

/// **Two equal arena keys of two bodies are two subjects.** A `FaceKey`
/// keys one body's arena, so a pair across two bodies — two members
/// of one family, here — routinely carries one key value twice. The
/// engine names each face with its side, in words and in its payload;
/// the document door names each side as the selection's body.
#[test]
fn a_pair_across_bodies_names_each_face_with_its_side() {
    let k = FaceKey::default();
    let poison = EngineRefusal::PoisonEnclosure { a: k, b: k };
    assert_eq!(
        poison.to_string(),
        "the enclosure between face FaceKey(null) of the first side and face FaceKey(null) of \
         the second side did not evaluate, which is geometry, not a budget",
        "the engine's words name each face's side"
    );
    assert_eq!(
        poison.payload(),
        "first=FaceKey(null) second=FaceKey(null)",
        "the goldening form names each face's side"
    );
    assert_eq!(
        MinSeparationRefusal::PoisonEnclosure { a: k, b: k }.to_string(),
        poison.to_string(),
        "the measure door's refusal is the engine's, in the engine's words"
    );
    let uncertified = EngineRefusal::Uncertified {
        a: k,
        b: k,
        shared: SharedCell::Face(k),
        arm: CertificateArm::Monotone,
        spent: None,
    };
    assert_eq!(
        uncertified.to_string(),
        "face FaceKey(null) of the first side and face FaceKey(null) of the second side touch \
         through face FaceKey(null), and the monotone certificate did not discharge them",
        "the injectivity pair names each face's side"
    );
    assert_eq!(
        uncertified.payload(),
        "first=FaceKey(null) second=FaceKey(null) face FaceKey(null) monotone",
        "the injectivity payload names each face's side"
    );
    let at_depth = EngineRefusal::Uncertified {
        a: k,
        b: k,
        shared: SharedCell::Face(k),
        arm: CertificateArm::Monotone,
        spent: Some(40),
    };
    assert_eq!(
        at_depth.to_string(),
        "face FaceKey(null) of the first side and face FaceKey(null) of the second side touch \
         through face FaceKey(null), and the monotone certificate did not discharge them with a \
         cell at 2^-40 of its window's area, the depth budget",
        "a pair the depth budget stopped says so"
    );
    assert_eq!(
        at_depth.payload(),
        "first=FaceKey(null) second=FaceKey(null) face FaceKey(null) monotone \
         max_cell_depth=40"
    );
    let node = tagged();
    let across = ClearanceRefusal::Engine {
        refusal: poison,
        sides: [(node, 0), (node, 1)],
    };
    assert_eq!(
        across.to_string(),
        "the enclosure between face FaceKey(null) of body 0 of node 3fa9c1d2a0b1 and face \
         FaceKey(null) of body 1 of node 3fa9c1d2a0b1 did not evaluate, which is geometry, not \
         a budget",
        "the document door names each side as its selection's body"
    );
}

/// **An unread tangency names its pair, the vertex, and the edge that leaves
/// it along the other face, with the face it bounds**: the engine's words, its payload and
/// its name, and the cavity's sentence for it.
#[test]
fn an_unread_tangency_names_its_vertex_and_edge() {
    let k = FaceKey::default();
    let unread = EngineRefusal::TangencyUnread {
        a: k,
        b: k,
        vertex: VertexKey::default(),
        edge: EdgeKey::default(),
        of: Which::Second,
    };
    assert_eq!(
        unread.to_string(),
        "face FaceKey(null) of the first side and face FaceKey(null) of the second side share \
         VertexKey(null) alone, where edge EdgeKey(null) of face FaceKey(null) leaves along face \
         FaceKey(null), tangent to it inside its corner, and the validity check did not decide \
         which side of that face the edge bends to"
    );
    assert_eq!(
        unread.payload(),
        "first=FaceKey(null) second=FaceKey(null) VertexKey(null) second EdgeKey(null)"
    );
    assert_eq!(unread.name(), "tangency_unread");
    assert_eq!(
        topo::ShellError::<f64>::CavityUncertified { refusal: unread }.to_string(),
        format!(
            "whether the thin solid's inner walls stay clear of each other could not be \
             certified: an edge of one wall leaves a corner tangent to another wall, and the \
             validity check did not decide which side of that wall it bends to. {}",
            geom_core::NOT_YET_ENDING
        )
    );
}

/// **The band refusal carries why the band did not construct**: the
/// two arms want opposite repairs (a smaller tolerance for an overflow,
/// a larger one for a collapse), so the sentence names which one.
/// Rendered rather than driven: no `Tol` constructor in the tree hands
/// out a tolerance whose band fails (`m10_5_clearance_interval`'s door).
#[test]
fn the_band_refusal_says_which_band_failed() {
    let empty = BandError::Empty {
        zero: 1e-310,
        escalate: 1e-310,
    };
    let refusal = ClearanceRefusal::ToleranceHasNoBand(empty);
    assert_eq!(
        refusal.to_string(),
        format!("the run's tolerance admits no linear band: {empty}"),
        "the band's own sentence rides the refusal"
    );
    assert_eq!(
        refusal.payload(),
        format!("{empty:?}"),
        "the goldening form carries the band error"
    );
}

/// **The report's human form says the refusal in words**, not its
/// goldening payload: a second scope naming no face refuses before
/// anything is evaluated, and the line names that scope's body.
#[test]
fn a_refused_report_renders_the_refusal_in_words() {
    let nothing = Selection {
        at: tagged(),
        body: 0,
        faces: FaceScope::Named(Vec::new()),
    };
    let whole = Selection::body_of(RecipeNodeId::new(0, 7));
    let doc = ProfileDoc::empty_derived("cleartext_render", Tol::witness());
    let leaf = ParamBox::from_axes(BTreeMap::new());
    let report = crate::fixture::dials_clearance(
        &doc,
        &leaf,
        &whole,
        &nothing,
        editor_core::clearance::ClearanceBound::at_least(0.1),
        Tol::witness(),
    );
    let rendered = report.render().to_string();
    assert_eq!(
        rendered.lines().next(),
        Some(
            "REFUSED (empty_scope): the scope of body 0 of node 3fa9c1d2a0b1 names no face, so \
             there is nothing to measure"
        ),
        "the refused line names the second scope: {rendered}"
    );
}

/// **A refusal made on a cell pair names the pair's two faces**: a
/// budget, the `f64` grid, a sliver and a witness the verifier declined are each one
/// finding on two faces, said with the sides like every other pair's.
#[test]
fn a_budget_a_sliver_and_a_declined_witness_name_their_two_faces() {
    let k = FaceKey::default();
    let budget = |stop| EngineRefusal::Budget { stop, a: k, b: k };
    let grid = EngineRefusal::Floor {
        at: CellFloor::Cell,
        a: k,
        b: k,
    };
    assert_eq!(
        budget(CellBudget::Depth { max_cell_depth: 40 }).to_string(),
        "a cell pair of face FaceKey(null) of the first side and face FaceKey(null) of the \
         second side is still undecided with a cell at 2^-40 of its window's area, the depth \
         budget"
    );
    assert_eq!(
        budget(CellBudget::Pairs { max_cell_pairs: 7 }).to_string(),
        "the query examined 7 cell pairs, its budget, with pairs still undecided, the first of \
         them of face FaceKey(null) of the first side and face FaceKey(null) of the second side"
    );
    assert_eq!(
        grid.to_string(),
        "a cell pair of face FaceKey(null) of the first side and face FaceKey(null) of the \
         second side could not be bisected: its midpoint lands on an endpoint, so the f64 grid \
         itself is the bound"
    );
    assert_eq!(
        grid.payload(),
        "Cell first=FaceKey(null) second=FaceKey(null)"
    );
    let sliver = EngineRefusal::Sliver {
        predicate: topo::ClearanceRead::Margin.erased(),
        a: k,
        b: k,
        near: None,
    };
    assert_eq!(
        sliver.to_string(),
        "the separation of face FaceKey(null) of the first side and face FaceKey(null) of the \
         second side is past its bound by a length wholly inside topo::ClearanceRead::Margin's \
         ambiguity band, so no refinement can decide it"
    );
    assert_eq!(
        sliver.payload(),
        "topo::ClearanceRead::Margin first=FaceKey(null) second=FaceKey(null)"
    );
    let declined = EngineRefusal::WitnessUnverified {
        what: "the closest station pair is 1 apart".to_owned(),
        a: k,
        b: k,
    };
    assert_eq!(
        declined.to_string(),
        "a pair of face FaceKey(null) of the first side and face FaceKey(null) of the second \
         side the interval pass found below the lower bound or within the upper one was not \
         confirmed by the verifier: the closest station pair is 1 apart"
    );
    assert_eq!(
        declined.payload(),
        "first=FaceKey(null) second=FaceKey(null) the closest station pair is 1 apart"
    );
}

/// **A bracket of two faces that share nothing names its two faces and
/// the bracket**: at the band, and undecided at the bracket's own
/// budget, each said with the sides like every other pair's and with
/// what the bracket showed. A part's reading beside what two faces share
/// that stalls at the band names the part and its own bracket.
#[test]
fn a_bracket_at_the_band_or_its_budget_names_its_two_faces() {
    let k = FaceKey::default();
    let gap = EngineRefusal::BandGap {
        predicate: topo::ClearanceRead::SelfGap.erased(),
        a: k,
        b: k,
        separation: (5e-9, 0.05),
        near: None,
    };
    assert_eq!(
        gap.to_string(),
        "the least distance between face FaceKey(null) of the first side and face \
         FaceKey(null) of the second side, which share nothing, lies in [5e-9, 5e-2] m, its \
         lower end inside topo::ClearanceRead::SelfGap's ambiguity band when the bracket was wholly \
         in it or its refinement stalled, so the band decided nothing of them"
    );
    assert_eq!(
        gap.payload(),
        "topo::ClearanceRead::SelfGap first=FaceKey(null) second=FaceKey(null) [0.000000005, 0.05]"
    );
    assert_eq!(gap.name(), "band_gap");
    let beside = EngineRefusal::BandGap {
        predicate: topo::ClearanceRead::SelfGap.erased(),
        a: k,
        b: k,
        separation: (5e-9, 0.05),
        near: Some(Box::new(NearPart {
            shared: SharedCell::Face(k),
            of: Which::First,
            stranger: StrangerPart::Edge(EdgeKey::default()),
            length: (5e-9, 0.05),
        })),
    };
    assert_eq!(
        beside.to_string(),
        "beside face FaceKey(null) of face FaceKey(null) of the first side and face \
         FaceKey(null) of the second side, the least distance of the edge EdgeKey(null) of the \
         first face, which does not meet the shared cell, to the other face lies in [5e-9, 5e-2] m, its lower end inside \
         topo::ClearanceRead::SelfGap's ambiguity band when its refinement stalled, so the band \
         decided nothing of it",
        "a part's stall beside what two faces share names the part, not the two faces' distance"
    );
    assert_eq!(
        beside.payload(),
        "topo::ClearanceRead::SelfGap first=FaceKey(null) second=FaceKey(null) [0.000000005, 0.05] \
         face FaceKey(null) first Edge(EdgeKey(null))"
    );
    let budget = EngineRefusal::BracketBudget {
        predicate: topo::ClearanceRead::SelfGap.erased(),
        a: k,
        b: k,
        stop: BracketBudget::Pairs {
            max_bracket_pairs: 4096,
        },
        separation: (5e-9, 0.05),
        near: None,
    };
    assert_eq!(
        budget.to_string(),
        "the least distance between face FaceKey(null) of the first side and face \
         FaceKey(null) of the second side, which share nothing, lies in [5e-9, 5e-2] m, across \
         the edge of topo::ClearanceRead::SelfGap's ambiguity band, still undecided when its bracket \
         reached 4096 cell pairs"
    );
    assert_eq!(
        budget.payload(),
        "topo::ClearanceRead::SelfGap max_bracket_pairs=4096 first=FaceKey(null) \
         second=FaceKey(null) [0.000000005, 0.05]"
    );
    assert_eq!(budget.name(), "bracket_budget");
    let deep = EngineRefusal::BracketBudget {
        predicate: topo::ClearanceRead::SelfGap.erased(),
        a: k,
        b: k,
        stop: BracketBudget::Depth { max_cell_depth: 40 },
        separation: (5e-9, 0.05),
        near: None,
    };
    assert_eq!(
        deep.to_string(),
        "the least distance between face FaceKey(null) of the first side and face \
         FaceKey(null) of the second side, which share nothing, lies in [5e-9, 5e-2] m, across \
         the edge of topo::ClearanceRead::SelfGap's ambiguity band, still undecided \
         with a cell at 2^-40 of its window's area, the depth budget"
    );
    assert_eq!(
        deep.payload(),
        "topo::ClearanceRead::SelfGap max_cell_depth=40 first=FaceKey(null) \
         second=FaceKey(null) [0.000000005, 0.05]"
    );
    assert_eq!(deep.name(), "bracket_budget");
    let spent = EngineRefusal::BracketBudget {
        predicate: topo::ClearanceRead::SelfGap.erased(),
        a: k,
        b: k,
        stop: BracketBudget::Pairs {
            max_bracket_pairs: 4096,
        },
        separation: (0.0, f64::INFINITY),
        near: Some(Box::new(NearPart {
            shared: SharedCell::Face(k),
            of: Which::First,
            stranger: StrangerPart::Edge(topo::EdgeKey::default()),
            length: (0.0, f64::INFINITY),
        })),
    };
    assert_eq!(
        spent.to_string(),
        "beside face FaceKey(null) of face FaceKey(null) of the first side and face \
         FaceKey(null) of the second side, the least distance of the edge EdgeKey(null) of the \
         first face, which does not meet the shared cell, to the other face lies in [0e0, inf] m, which topo::ClearanceRead::SelfGap's \
         ambiguity band does not decide, after 4096 cuts, its budget",
        "a part's spent budget names the part and its bracket"
    );
    assert_eq!(
        spent.payload(),
        "topo::ClearanceRead::SelfGap max_bracket_pairs=4096 first=FaceKey(null) \
         second=FaceKey(null) [0, inf] face FaceKey(null) first Edge(EdgeKey(null))"
    );
}

/// **An edge that meets what two faces share says how it refused**: one
/// with no rest says every point of it was decided within the level; one
/// whose head stopped short says how far it was followed, by which bound,
/// and never a distance found; and one whose rest did, that the distance is
/// the rest's and that the edge meets what they share.
#[test]
fn an_edge_beside_what_two_faces_share_says_how_it_refused() {
    let k = FaceKey::default();
    let e = EdgeKey::default();
    let whole = EngineRefusal::Sliver {
        predicate: topo::ClearanceRead::SelfGap.erased(),
        a: k,
        b: k,
        near: Some(Box::new(NearPart {
            shared: SharedCell::Face(k),
            of: Which::Second,
            stranger: StrangerPart::WholeEdge(e),
            length: (0.0, 1.1e-8),
        })),
    };
    assert_eq!(
        whole.to_string(),
        "beside face FaceKey(null) of face FaceKey(null) of the first side and face \
         FaceKey(null) of the second side, the edge EdgeKey(null) of the second face, which \
         meets the shared cell, was decided within 1.1e-8 of the other face at every point of \
         it, which topo::ClearanceRead::SelfGap does not decide past its band"
    );
    let head = |stop| EngineRefusal::Budget { stop, a: k, b: k }.to_string();
    let floor = |at| EngineRefusal::Floor { at, a: k, b: k }.to_string();
    let followed = "beside a cell shared by face FaceKey(null) of the first side and face \
                    FaceKey(null) of the second side, the edge EdgeKey(null), which meets it, \
                    was followed 5e-5 m from it, where it is still within the band of the other \
                    face, ";
    assert_eq!(
        head(CellBudget::HeadCuts {
            edge: e,
            reached: 5e-5,
            max_run_cuts: 4096,
        }),
        format!("{followed}in 4096 cuts, its budget, and where it leaves the band is not decided")
    );
    assert_eq!(
        floor(CellFloor::Head {
            edge: e,
            reached: 5e-5,
        }),
        format!(
            "{followed}until it no longer went on, its next piece undecided at the least length \
             the reading cuts to, and where it leaves the band is not decided"
        )
    );
    let rest = "the rest of the edge EdgeKey(null) of the second face, which meets the shared \
                cell, past where it is within the band beside that cell,";
    let stranger = StrangerPart::Rest(e);
    assert_eq!(
        floor(CellFloor::Run {
            of: Which::Second,
            stranger,
        }),
        format!(
            "beside a cell shared by face FaceKey(null) of the first side and face \
             FaceKey(null) of the second side, the distance of {rest} to the other face reached \
             a piece and a cell neither of which halves, so the f64 grid itself is the bound, \
             and is still neither past the band nor within it"
        )
    );
    let stalled = EngineRefusal::BandGap {
        predicate: topo::ClearanceRead::SelfGap.erased(),
        a: k,
        b: k,
        separation: (5e-9, 0.05),
        near: Some(Box::new(NearPart {
            shared: SharedCell::Face(k),
            of: Which::Second,
            stranger,
            length: (5e-9, 0.05),
        })),
    };
    assert!(
        stalled.to_string().contains(&format!(
            "the least distance of {rest} to the other face lies in"
        )),
        "{stalled}"
    );
}

/// **A refusal about one face names its side too**: two bodies'
/// arenas carry the same key values, so a bare key locates nothing in
/// a question over two of them. The measure door says the engine's
/// words with its operands as the sides, and a face name whose row
/// holds another kind of key reads as the kernel defect it is.
#[test]
fn a_one_face_refusal_names_its_side() {
    let k = FaceKey::default();
    let unsupported = EngineRefusal::Unsupported {
        carrier: "a free-form face, which no carrier kind makes injective",
        face: k,
        side: Which::Second,
    };
    assert_eq!(
        unsupported.to_string(),
        "the clearance engine cannot answer for face FaceKey(null) of the second side: it is a \
         free-form face, which no carrier kind makes injective",
        "the words claim no missing window and name the side"
    );
    assert_eq!(
        unsupported.payload(),
        "a free-form face, which no carrier kind makes injective second=FaceKey(null)",
        "the payload names the side"
    );
    let collapsed = EngineRefusal::CollapsedChart {
        face: k,
        side: Which::Second,
        vertex: topo::VertexKey::default(),
    };
    assert_eq!(
        collapsed.to_string(),
        "the chart of face FaceKey(null) of the second side collapses a chart side to its vertex \
         VertexKey(null) near a touching pair, and no certificate reads the chart there",
        "the collapsed chart names its side"
    );
    assert_eq!(
        collapsed.payload(),
        "second=FaceKey(null) VertexKey(null)",
        "the collapsed chart's payload names its side"
    );
    let name = StableName {
        kind: EntityKind::Face,
        node: tagged(),
        path: Vec::new(),
    };
    let defect = SelectionRefusal::KeyOfAnotherKind {
        name: Box::new(name),
        found: EntityKind::Edge,
    }
    .to_string();
    assert!(
        defect.contains(" names a face, and its row in the name table holds an edge")
            && defect.ends_with(geom_core::KERNEL_DEFECT_ENDING),
        "a row against its name's kind is the kernel's defect: {defect}"
    );
}

/// **A node whose value carries no bodies is not a bad index.** The
/// R1 reviewer fixture of WIRE PR 2474, adopted with its authorship:
/// a clearance pointed at a profile node used to answer "carries no
/// body at index 0", a different and false fact, because the door
/// threw away the `InterrogateError` that named the payload family.
#[test]
fn a_clearance_over_a_profile_node_says_the_value_carries_no_bodies() {
    let doc = ProfileDoc::empty_derived("cleartext_no_bodies", Tol::witness());
    let (doc, profile) = insert(
        doc,
        Node::Profile(fixture::desc(vec![fixture::square(0.0, 0.0, 1.0)])),
    );
    let (doc, block) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(2.0),
            slide: editor_core::straight(),
        },
    );
    let refusal = refused_selection(
        &doc,
        &Selection::body_of(profile),
        &Selection::body_of(block),
    );
    assert_eq!(
        refusal,
        SelectionRefusal::NoBodies {
            node: profile,
            payload: "profile",
        },
        "the payload family, not an index"
    );
    let said = refusal.to_string();
    assert!(
        said.contains("is a profile value and carries no bodies at all") && !said.contains("index"),
        "the words name the family and no index: {said}"
    );
}

/// **The named scope asks what a name denotes before how many entities
/// answer to it**, over the U cutter, whose subtract ties a face. A name
/// nothing answers to is unresolved; a name of another kind is not a
/// face, and the refusal names the kind; a tied face name is a tie,
/// naming every candidate and a tie's recourse, never a name that
/// resolved to nothing.
#[test]
fn a_named_scope_asks_what_a_name_denotes_before_how_many_answer() {
    let (doc, sub) = fixture::u_cutter_tie(ProfileDoc::empty_derived(
        "cleartext_u_cutter",
        Tol::witness(),
    ));
    let ev = fixture::run(&doc, &EvalOptions::default());
    let table = ev.table_at(sub).expect("the U subtract evaluates");
    let tied_of = |kind: EntityKind| {
        table.iter().find_map(|(n, e)| match e {
            Entry::Tied(c) if n.kind == kind => Some((n.clone(), c.len())),
            _ => None,
        })
    };
    let (tied_face, width) = tied_of(EntityKind::Face).expect("the U fixture ties a face");
    let edge = table
        .iter()
        .find_map(|(n, _)| (n.kind == EntityKind::Edge).then(|| n.clone()))
        .expect("the U subtract names an edge");
    let whole = Selection::body_of(sub);
    let scoped = |name: &StableName| Selection {
        at: sub,
        body: 0,
        faces: FaceScope::Named(vec![name.clone()]),
    };

    let refusal = refused_selection(&doc, &scoped(&tied_face), &whole);
    let SelectionRefusal::Tied { name, candidates } = &refusal else {
        panic!("a tied face name is its own refusal, got {refusal:?}");
    };
    assert_eq!(**name, tied_face, "the tie names the tied name");
    assert_eq!(candidates.len(), width, "the tie names every candidate");
    let said = refusal.to_string();
    assert!(
        said.starts_with(&format!("{width} faces answer to "))
            && said.contains("refine the reference until one candidate remains"),
        "the tie's words give the count and a tie's recourse: {said}"
    );
    for c in candidates {
        let editor_core::names::EntityKey::Face(k) = c.key else {
            panic!("a tied face name's candidates are faces: {c:?}");
        };
        let listed = format!("face {k} of body 0");
        assert!(
            said.contains(&listed),
            "the tie's words list {listed}: {said}"
        );
    }

    let refusal = refused_selection(&doc, &scoped(&edge), &whole);
    assert_eq!(
        refusal,
        SelectionRefusal::NotAFace {
            name: Box::new(edge.clone()),
            found: EntityKind::Edge,
        },
        "an edge name is not a face"
    );
    let said = refusal.to_string();
    assert!(
        said.contains(" denotes an edge, and a clearance is measured between faces"),
        "the not-a-face words name the edge: {said}"
    );

    let mut stranger = edge;
    stranger.node = tagged();
    let refusal = refused_selection(&doc, &scoped(&stranger), &whole);
    assert_eq!(
        refusal,
        SelectionRefusal::Unresolved {
            name: Box::new(stranger),
        },
        "a name no row answers to is unresolved, before its kind is asked"
    );
    assert!(
        refusal
            .to_string()
            .starts_with("nothing in the selected node's name table answers to "),
        "the unresolved words: {refusal}"
    );
}

/// **A face of another body is not "not a face"**: a family's
/// members are bodies of one value under one table, and a face name
/// of member 1 handed to a selection of body 0 refuses naming the
/// body its face is on.
#[test]
fn a_face_of_another_output_body_refuses_naming_that_body() {
    let doc = ProfileDoc::empty_derived("cleartext_other_body", Tol::witness());
    let (doc, profile) = insert(
        doc,
        Node::Profile(fixture::desc(vec![fixture::square(0.0, 0.0, 1.0)])),
    );
    let (doc, cube) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, _, row) = fixture::linear(doc, cube, [1.0, 0.0, 0.0], 3.0, 2);
    let ev = fixture::run(&doc, &EvalOptions::default());
    let table = ev.table_at(row).expect("the row evaluates");
    let elsewhere = table
        .iter()
        .find_map(|(n, e)| match e {
            Entry::Unique(ent) if n.kind == EntityKind::Face && ent.body == 1 => Some(n.clone()),
            _ => None,
        })
        .expect("member 1's faces are named");
    let scope = Selection {
        at: row,
        body: 0,
        faces: FaceScope::Named(vec![elsewhere.clone()]),
    };
    let refusal = refused_selection(&doc, &scope, &Selection::body_of(row));
    assert_eq!(
        refusal,
        SelectionRefusal::OtherBody {
            name: Box::new(elsewhere),
            body: 1,
        },
        "the body the face is on"
    );
    let said = refusal.to_string();
    assert!(
        said.ends_with(" denotes a face of body 1, not of the selected body"),
        "the words name the body: {said}"
    );
}
