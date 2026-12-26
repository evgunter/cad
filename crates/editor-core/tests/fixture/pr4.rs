//! The M4 PR 4 diagnosis corpus (spec D7): a small set of
//! deliberately-broken documents — edits that vanish names — whose
//! typed `ResolveError`/`Diagnosis` outputs join the golden-digest
//! family. Scalar-generic: the corpus runs at f64 AND Interval, and
//! same verdicts ⇒ byte-identical resolution output (the tables agree
//! per PR 3's invariant, the verdict logs are scalar-free, and the
//! diagnosis is a function of both).
#![allow(dead_code)] // shared across test binaries

use editor_core::{
    CancelToken, CapEnd, DocEdit, EntityKind, EvalOptions, Evaluation, Node, ProfileDoc,
    RecipeNodeId, Resolution, RoleSeg, RunCtx, StableName, names::Entry, names::Qualifier,
};

use super::{insert, len, minted, slid, step, value_slot};
use geom_core::Tol;

/// The corpus's evaluator — the PRODUCTION path (realized BVH sweep),
/// per Ev's 2026-07-29 ruling on the M5 PR 8 diagnosis question:
/// the diagnosis ACCEPTANCE artifacts (this corpus + the golden
/// digest in `m4_pr4_ci`) pin what production users actually get.
/// Scenario A's flip-vanish row: the vanished name is a rim-edge piece
/// named by its ends, whose group went from two to one when the slab
/// that cut it slid clear. The disjoint run's pair space is pruned
/// (the AMENDED N5 semantics), so the union's two runs part at the
/// candidates its box queries hand on before any choice turns: the
/// slab's wall is still classified against `a`, but on a path the
/// other run did not take, so no flip is recorded and the row
/// diagnoses to the parting rung, naming the query. Engine-behavior tests
/// that are genuinely about behavior-GIVEN-verdicts stay under the
/// idealized sweep (`m4_pr4_diff`, `m4_pr4_resolve` — see their
/// headers); `m4_pr4_banked` pins both strategies side by side.
fn run<T>(doc: &editor_core::ProfileDoc, prior: Option<&Evaluation<T>>) -> Evaluation<T>
where
    T: editor_core::test_support::AnyEvaluate,
{
    editor_core::test_support::evaluate_any::<T>(
        doc,
        prior,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

fn block(
    doc: ProfileDoc,
    (x0, x1): (f64, f64),
    (y0, y1): (f64, f64),
    dz: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = insert(
        doc,
        Node::Profile(super::desc(vec![vec![
            (x0, y0),
            (x1, y0),
            (x1, y1),
            (x0, y1),
        ]])),
    );
    insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(dz),
            slide: editor_core::straight(),
        },
    )
}

/// Runs the whole diagnosis corpus at scalar `T`, producing labeled
/// `Resolution` outputs in a fixed order. Every scenario is
/// margin-fat at all CI ε rows (1e-6 … 1e-12): the verdicts — and
/// therefore the outputs, arena keys included — are identical across
/// rows and scalars.
pub fn diagnosis_corpus<T>() -> Vec<(&'static str, Resolution)>
where
    T: editor_core::test_support::AnyEvaluate,
{
    let mut out = Vec::new();

    // ---- Scenario A: a sliding slab (flip-vanish + cascade). ----
    // The slab crosses both of `a`'s top rims along x, whose genuine
    // valence-3 cuts at x = 0.45 and 0.55 hold each in two pieces named
    // by their ends; slid clear of `a`, it leaves the rims whole. No
    // vertex of the slab lies inside `a` in either run.
    let doc = ProfileDoc::empty_derived("pr4", Tol::witness());
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, b0) = block(doc, (-0.05, 0.05), (-1.0, 2.0), 2.5);
    let (doc, tr) = slid(doc, a, b0, [0.5, 0.0, 0.5]);
    let (doc, u) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![a.into(), tr.into()]),
        },
    );
    let (doc, k, pat) = crate::fixture::row(doc, u, ("k", 2), editor_core::TargetAxis::Y, 5.0);
    let ev1 = run::<T>(&doc, None);
    // The FIRST FromA rim-edge piece in table order — a
    // deterministic probe.
    let piece: StableName = ev1
        .table_at(u)
        .expect("union evaluates")
        .iter()
        .find_map(|(n, e)| {
            let hit = n.kind == EntityKind::Edge
                && matches!(
                    n.path.first(),
                    Some(RoleSeg::From { read, of: _ }) if *read == crate::fixture::out(&doc, a)
                )
                && matches!(n.path.last(), Some(RoleSeg::Fragment(Qualifier::Ends(_))));
            (hit && matches!(e, Entry::Unique(_))).then(|| n.clone())
        })
        .expect("a rim piece named by its ends exists");
    let inst = minted(
        EntityKind::Edge,
        pat,
        RoleSeg::Member {
            at: vec![(k, 1)],
            of: piece.clone().into(),
        },
    );
    let (doc2, _) = step(
        doc.clone(),
        DocEdit::SetParam {
            node: tr,
            slot: value_slot(
                &doc,
                tr,
                editor_core::Coord::slide(editor_core::TargetAxis::X),
            ),
            value: len(2.5).into(),
            fresh: Vec::new(),
        },
    );
    let ev2 = run::<T>(&doc2, Some(&ev1));
    let new = RunCtx {
        doc: &doc2,
        eval: &ev2,
    };
    let prior = RunCtx {
        doc: &doc,
        eval: &ev1,
    };
    out.push((
        "flip-vanish",
        crate::fixture::resolve_with_prior_at_mint(new, prior, &piece),
    ));
    out.push((
        "cascade",
        crate::fixture::resolve_with_prior_at_mint(new, prior, &inst),
    ));

    // ---- Scenario B: the index's count shrinks. ----
    let (doc3, _) = step(
        doc.clone(),
        DocEdit::DefineVar {
            var: editor_core::VarRef::Id(k),
            def: editor_core::VarDecl::Index {
                count: editor_core::Formula::count(1),
                after: None,
            },
            fresh: Vec::new(),
        },
    );
    let ev3 = run::<T>(&doc3, Some(&ev1));
    out.push((
        "structural-param",
        crate::fixture::resolve_with_prior_at_mint(
            RunCtx {
                doc: &doc3,
                eval: &ev3,
            },
            prior,
            &inst,
        ),
    ));

    // ---- Scenario C: a name minted by a deleted node (NodeGone). ----
    let docd = ProfileDoc::empty_derived("pr4", Tol::witness());
    let (docd, _) = block(docd, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (docd, db) = block(docd, (2.0, 3.0), (0.0, 1.0), 1.0);
    let cap_b = minted(
        EntityKind::Face,
        db,
        editor_core::test_support::cap_role(&docd, db, CapEnd::End, geom_core::Tol::witness()),
    );
    let (docd, _) = step(docd, DocEdit::DeleteNode { id: db });
    let evd = run::<T>(&docd, None);
    out.push((
        "node-gone",
        crate::fixture::resolve_at_mint(
            RunCtx {
                doc: &docd,
                eval: &evd,
            },
            &cap_b,
        ),
    ));

    // ---- Scenario D: the symmetric U tie (Ambiguous). ----
    let docu = ProfileDoc::empty_derived("pr4", Tol::witness());
    let (docu, ua) = block(docu, (0.0, 4.0), (0.0, 4.0), 4.0);
    let (docu, up) = insert(
        docu,
        Node::Profile(super::desc(vec![vec![
            (2.0, 1.0),
            (6.0, 1.0),
            (6.0, 3.0),
            (2.0, 3.0),
            (2.0, 2.5),
            (5.0, 2.5),
            (5.0, 1.5),
            (2.0, 1.5),
        ]])),
    );
    let (docu, ub) = insert(
        docu,
        Node::Extrude {
            profile: up.into(),
            distance: len(2.0),
            slide: editor_core::straight(),
        },
    );
    let (docu, ub) = slid(docu, ua, ub, [0.0, 0.0, 1.0]);
    let (docu, us) = insert(
        docu,
        Node::Subtract {
            from: ua.into(),
            tool: ub.into(),
        },
    );
    let evu = run::<T>(&docu, None);
    let tied: StableName = evu
        .table_at(us)
        .expect("U subtract evaluates")
        .iter()
        .find_map(|(n, e)| matches!(e, Entry::Tied(_)).then(|| n.clone()))
        .expect("the U fixture ties");
    out.push((
        "ambiguous",
        crate::fixture::resolve_at_mint(
            RunCtx {
                doc: &docu,
                eval: &evu,
            },
            &tied,
        ),
    ));

    out
}
