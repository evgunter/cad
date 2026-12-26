//! The check registry and its residents (DISCIPLINES-DESIGN DS6;
//! LONGTERM-IDEAS I1(0b)): `run_checks` / `enforce_checks` over real
//! evaluated documents.
//!
//! Claims pinned here:
//! - a deliberately disjoint union is ONE finding
//!   (`actual 2, expected 1`), at the union, and the assertion it
//!   carries quiets it;
//! - what is counted is a `⊔`'s arrivals and the product, never a cut's
//!   tool, and a finding sits at the earliest operation that comes out in
//!   more pieces than its operands state;
//! - an interior void is NOT a piece (`A ∖ B`, `B` strictly inside);
//! - severity changes only what is ACCEPTED: `Warn` and `Error`
//!   produce the identical report, `Error` refuses at
//!   `enforce_checks` (the ONLY refusing path), `Off` is VISIBLY
//!   skipped;
//! - the report is deterministic (D9): two runs, identical reports.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::{
    Advisory, CancelToken, CheckEvidence, CheckFinding, CheckId, CheckKind, ChecksConfig,
    ChecksError, ChecksReport, EvalOptions, Evaluation, FindingSubject, Node, PiecesAnswer,
    ProfileDoc, Quieting, RecipeNodeId, Severity, enforce_checks, run_checks, subject_body,
};
use fixture::{insert, len, on_frame, square};
use geom_core::Tol;

fn run(doc: &ProfileDoc) -> Evaluation<f64> {
    editor_core::test_support::evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

/// An extruded square: half-width `h` centered at `(cx, 0)` on its own
/// xy, extruded `dz` up.
fn slab(doc: ProfileDoc, cx: f64, h: f64, dz: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(cx, 0.0, h)],
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(dz),
            slide: editor_core::straight(),
        },
    )
}

/// [`slab`] placed against `root`, `z0` up its own z: the placement.
fn slab_on(
    doc: ProfileDoc,
    root: RecipeNodeId,
    cx: f64,
    h: f64,
    z0: f64,
    dz: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, b) = slab(doc, cx, h, dz);
    fixture::slid(doc, root, b, [0.0, 0.0, z0])
}

/// Two disjoint unit cubes, deliberately united and placed: one copy,
/// one body, two pieces. Answers the union.
fn disjoint_union() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("dsc-checks-disjoint", Tol::witness());
    let (doc, a) = slab(doc, 0.0, 0.5, 1.0);
    let (doc, b) = slab_on(doc, a, 3.0, 0.5, 0.0, 1.0);
    let (doc, result) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    let (doc, _placement) = fixture::place(doc, result);
    (doc, result)
}

/// `A ∖ B` with `B` strictly inside `A`: the void birth — one
/// component, two shells.
fn voided() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("dsc-checks-voided", Tol::witness());
    let (doc, a) = slab(doc, 0.0, 1.5, 3.0);
    let (doc, b) = slab_on(doc, a, 0.0, 0.5, 1.0, 1.0);
    let (doc, result) = insert(
        doc,
        Node::Subtract {
            from: a.into(),
            tool: b.into(),
        },
    );
    fixture::place(doc, result)
}

fn checks(doc: &editor_core::ProfileDoc, cfg: &ChecksConfig) -> ChecksReport {
    let ev = run(doc);
    run_checks(doc, &ev, cfg, &editor_core::Stop::default(), Tol::witness())
        .expect("checks run over a completed evaluation")
}

/// A count of pieces, as [`pieces`] reads it.
type Pieces<'r> = (
    &'r CheckFinding,
    (RecipeNodeId, Vec<u32>),
    (u32, u32),
    Option<&'r Quieting>,
);

/// The one finding of `report`, a count of pieces: where it sits, what it
/// counted against what is stated, and the assertion it carries.
fn pieces<'r>(doc: &ProfileDoc, report: &'r ChecksReport) -> Pieces<'r> {
    let [finding] = report.findings.as_slice() else {
        panic!("one finding: {report}")
    };
    let (
        FindingSubject::Output { read, member },
        CheckEvidence::Connectedness {
            actual,
            expected,
            answer,
        },
    ) = (&finding.subject, &finding.evidence)
    else {
        panic!("a count of pieces: {finding:?}")
    };
    assert_eq!(finding.check, CheckId::Connectedness);
    (
        finding,
        (operation(doc, *read), member.clone()),
        (*actual, *expected),
        match answer {
            PiecesAnswer::Assert(claim) => Some(claim),
            _ => None,
        },
    )
}

/// The operation `read` is an output of.
fn operation(doc: &ProfileDoc, read: editor_core::VarId) -> RecipeNodeId {
    doc.defined_by(read).expect("an operation's output").0
}

/// The one body `node` builds.
fn body_of(
    doc: &ProfileDoc,
    ev: &editor_core::Evaluation<f64>,
    node: RecipeNodeId,
) -> editor_core::Framed<f64> {
    let read = doc.output(node, 0).expect("an operation's output");
    let (body, _) = subject_body(doc, ev, read, &[]).expect("a body");
    body
}

#[test]
fn disjoint_union_is_one_finding() {
    let (doc, union) = disjoint_union();
    let report = checks(&doc, &ChecksConfig::default());
    assert_eq!(report.skipped, Vec::new());
    let (finding, at, counts, quieting) = pieces(&doc, &report);
    assert_eq!((at, counts), ((union, vec![]), (2, 1)));
    assert!(finding.quiet.is_none(), "{finding:?}");
    let claim = quieting.expect("the count can be asserted");
    assert_eq!(
        (claim.measure(), claim.bound()),
        (editor_core::MeasureVerb::Solids, 2)
    );
    let doc = fixture::label_every_node(doc, "Pins");
    let said = checks(&doc, &ChecksConfig::default())
        .spoken(&doc)
        .to_string();
    for words in [
        "comes out in 2 separate pieces, and nothing in the document says it should",
        "comes out in one piece, or, if the pieces are meant, assert solids(",
        ") = 2",
    ] {
        assert!(said.contains(words), "{words:?} is not in: {said}");
    }
    assert!(!said.contains("ChecksConfig"), "{said}");
}

/// **The assertion a count of pieces carries quiets it**: authored, the
/// same finding is quiet, naming the assertion, and offers nothing. A
/// family's count is quieted member by member.
///
/// *Breaks if* the walk reads another body than the one the claim counts.
#[test]
fn the_assertion_a_count_carries_quiets_it() {
    let cfg = ChecksConfig::default();
    let (row, each) = cut_row(&[0.0, 3.0, 6.0]);
    let (whole, union) = disjoint_union();
    for (what, doc, at) in [("one body", whole, union), ("a family", row, each)] {
        let report = checks(&doc, &cfg);
        assert!(
            report.findings.iter().all(CheckFinding::is_loud),
            "{what}: {report}"
        );
        let claim = report
            .findings
            .iter()
            .find_map(CheckFinding::carried_assertion)
            .unwrap_or_else(|| panic!("{what}: a finding carries its assertion: {report}"));
        let editor_core::CarriedAssertion::Claim(claim) = claim else {
            panic!("{what}: a whole claim: {claim:?}")
        };
        assert_eq!(claim.held_in(&doc), None, "{what}");
        let (after, assertion) =
            crate::a_check_carries_the_assertion_that_quiets_it::authored(what, &doc, claim);
        assert_eq!(claim.held_in(&after), Some(assertion), "{what}");
        let told = checks(&after, &cfg);
        assert_eq!(told.findings.len(), report.findings.len(), "{what}: {told}");
        for finding in &told.findings {
            assert_eq!(finding.quiet, Some(assertion), "{what}: {finding:?}");
            assert!(
                matches!(finding.subject, FindingSubject::Output { read, .. } if operation(&after, read) == at),
                "{what}: {finding:?}"
            );
            assert!(finding.carried_assertion().is_none(), "{what}");
        }
    }
}

/// **An assertion that fails, or that says another count, quiets
/// nothing**, and one that holds states its count to what is made from
/// the body: a union that adds a further stray piece is one of its own,
/// against the one piece a union states.
#[test]
fn an_assertion_speaks_for_its_own_count() {
    let (doc, union) = disjoint_union();
    let counted = |doc: ProfileDoc, node: RecipeNodeId, n: i64| {
        let (doc, solids) = insert(
            doc,
            Node::Measure {
                primitive: editor_core::MeasurePrimitive::Solids { of: node.into() },
            },
        );
        let value = doc.output(solids, 0).expect("a measure's output");
        let (doc, _) = insert(
            doc,
            Node::Assertion(editor_core::Claim::Value {
                value: editor_core::Formula::var(value, editor_core::Dimension::Count),
                bound: editor_core::Formula::count(n),
                relation: editor_core::AssertionRelation::Equal,
            }),
        );
        doc
    };
    let wrong = counted(doc.clone(), union, 3);
    let report = checks(&wrong, &ChecksConfig::default());
    let (finding, at, counts, _) = pieces(&doc, &report);
    assert_eq!((at, counts, finding.quiet), ((union, vec![]), (2, 1), None));

    let doc = counted(doc, union, 2);
    let (doc, stray) = slab_on(doc, union, 9.0, 0.5, 0.0, 1.0);
    let (doc, more) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![union.into(), stray.into()]),
        },
    );
    let (doc, _) = fixture::place(doc, more);
    let report = checks(&doc, &ChecksConfig::default());
    let found: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.check == CheckId::Connectedness)
        .map(|f| match (&f.subject, &f.evidence) {
            (
                FindingSubject::Output { read, .. },
                CheckEvidence::Connectedness {
                    actual, expected, ..
                },
            ) => (
                operation(&doc, *read),
                *actual,
                *expected,
                f.quiet.is_some(),
            ),
            _ => panic!("{f:?}"),
        })
        .collect();
    assert_eq!(
        found,
        [(more, 3, 1, false), (union, 2, 1, true)],
        "{report}"
    );
}

/// **A cut's tool is no part**: a slab with two pins that stand apart
/// taken out of it is one piece, and nothing is said of the pins.
#[test]
fn a_tool_in_pieces_is_no_finding() {
    let doc = ProfileDoc::empty_derived("dsc-checks-tool", Tol::witness());
    let (doc, plate) = slab(doc, 0.0, 4.0, 1.0);
    let (doc, a) = slab_on(doc, plate, -2.0, 0.5, -0.5, 2.0);
    let (doc, b) = slab_on(doc, plate, 2.0, 0.5, -0.5, 2.0);
    let (doc, pins) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    let (doc, holed) = insert(
        doc,
        Node::Subtract {
            from: plate.into(),
            tool: pins.into(),
        },
    );
    let (doc, _) = fixture::place(doc, holed);
    let ev = run(&doc);
    let solids = |node| body_of(&doc, &ev, node).body().solids().count();
    assert_eq!((solids(pins), solids(holed)), (2, 1), "the premise");
    let report = checks(&doc, &ChecksConfig::default());
    assert_eq!(report.findings, vec![], "{report}");
}

/// Three copies of a slab two wide, three apart, each less the slabs
/// standing across at `saws`: the document and the cut, a family.
fn cut_row(saws: &[f64]) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("dsc-checks-row", Tol::witness());
    let (doc, a) = slab(doc, 0.0, 1.0, 1.0);
    let (doc, _, row) = fixture::row(doc, a, ("k", 3), editor_core::TargetAxis::X, 3.0);
    let (mut doc, mut across) = (doc, Vec::new());
    for &x in saws {
        let (next, saw) = saw_on(doc, a, x);
        doc = next;
        across.push(saw.into());
    }
    let (doc, saws) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(across),
        },
    );
    let from = fixture::member_here(&doc, row.into());
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from,
            tool: saws.into(),
        },
    );
    let doc = fixture::yielded(doc, cut);
    let (doc, _) = fixture::place_each(doc, cut);
    (doc, cut)
}

/// **A member that a list leaves out is none of its arrivals**: of a row
/// whose member 1 is cut in two, the list less that member has no finding,
/// and the list less another has the one. Red if the count reads the
/// family whole.
#[test]
fn a_member_left_out_is_not_counted() {
    let (doc, cut) = cut_row(&[3.0]);
    let found = |doc: &ProfileDoc| {
        let findings = checks(doc, &ChecksConfig::default()).findings;
        let of_pieces = |found: &&CheckFinding| found.check == CheckId::Connectedness;
        findings.iter().filter(of_pieces).count()
    };
    assert_eq!(found(&doc), 1, "the premise");
    let each = doc
        .placements()
        .into_iter()
        .find(|&at| {
            fixture::on_world(&doc, at)
                && matches!(doc.node(at), Some(Node::Place { source, .. })
                    if doc.operation_of(source.read) == Some(cut))
        })
        .expect("the row placed");
    for (key, findings) in [(1, 0), (0, 1), (2, 1)] {
        let key = vec![vec![editor_core::Formula::count(key)]];
        let members = editor_core::Bodies::Spelled(vec![editor_core::Spell::less(each, key)]);
        let (doc, list) = insert(doc.clone(), Node::Assemble { members });
        let product = Some(editor_core::Operand::Node(list));
        let (doc, _) = fixture::step(doc, editor_core::DocEdit::SetProduct { product });
        assert_eq!(found(&doc), findings, "{:?}", doc.node(list));
    }
}

/// **One member of a family no binder yields carries no assertion**: no
/// read names it, and the one claim over the family would fail at the
/// others, so the finding refuses nothing at `Error` and says no
/// assertion.
#[test]
fn a_member_no_read_names_carries_no_assertion() {
    let doc = ProfileDoc::empty_derived("dsc-checks-unyielded", Tol::witness());
    let (doc, a) = slab(doc, 0.0, 1.0, 1.0);
    let (doc, _, row) = fixture::row(doc, a, ("k", 3), editor_core::TargetAxis::X, 3.0);
    let (doc, saw) = saw_on(doc, a, 3.0);
    let from = fixture::member_here(&doc, row.into());
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from,
            tool: saw.into(),
        },
    );
    // What the binder yields is a further operation of each cut.
    let (doc, far) = slab_on(doc, a, 90.0, 0.5, 0.0, 1.0);
    let (doc, trimmed) = insert(
        doc,
        Node::Subtract {
            from: cut.into(),
            tool: far.into(),
        },
    );
    let doc = fixture::yielded(doc, trimmed);
    let (doc, _) = fixture::place_each(doc, trimmed);
    let report = checks(&doc, &ChecksConfig::default());
    let (finding, at, counts, claim) = pieces(&doc, &report);
    assert_eq!((at, counts), ((cut, vec![1]), (2, 1)));
    assert!(claim.is_none(), "{finding:?}");
    assert!(finding.evidence.never_refuses());
    let said = finding.to_string();
    assert!(!said.contains("assert"), "{said}");
}

/// **A body copied into place is found once, where it was made**: three
/// copies of a cut slab are one finding, at the cut.
#[test]
fn copies_of_a_body_in_pieces_are_one_finding() {
    let (doc, cut) = cut_in_two();
    let (doc, _, row) = fixture::row(doc, cut, ("k", 3), editor_core::TargetAxis::X, 4.0);
    let (doc, _) = fixture::place_each(doc, row);
    let report = checks(&doc, &ChecksConfig::default());
    let (_, at, counts, _) = pieces(&doc, &report);
    assert_eq!((at, counts), ((cut, vec![]), (2, 1)));
}

/// A slab standing across `y`, half a unit thick, at `x`, in `root`'s
/// space.
fn saw_on(doc: ProfileDoc, root: RecipeNodeId, x: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, across) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(-0.25, -2.0), (0.25, -2.0), (0.25, 2.0), (-0.25, 2.0)]],
    );
    let (doc, saw) = insert(
        doc,
        Node::Extrude {
            profile: across.into(),
            distance: len(3.0),
            slide: editor_core::straight(),
        },
    );
    fixture::slid(doc, root, saw, [x, 0.0, -1.0])
}

/// A slab cut in two by a slab standing across it, not placed: the cut.
fn cut_in_two() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("dsc-checks-cut-in-two", Tol::witness());
    let (doc, a) = slab(doc, 0.0, 1.0, 1.0);
    let (doc, saw) = saw_on(doc, a, 0.0);
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: a.into(),
            tool: saw.into(),
        },
    );
    (doc, cut)
}

/// **A cut that leaves its part in two is found at the cut**, whatever
/// copies the part afterwards: the subtract is the earliest operation
/// with more pieces than what it reads states.
#[test]
fn a_part_cut_in_two_is_found_at_the_cut() {
    let (doc, cut) = cut_in_two();
    let (doc, _) = fixture::place(doc, cut);
    let report = checks(&doc, &ChecksConfig::default());
    let (_, at, _, _) = pieces(&doc, &report);
    assert_eq!(at, (cut, vec![]), "{report}");
}

#[test]
fn interior_void_is_not_a_component() {
    let (doc, _root) = voided();
    let report = checks(&doc, &ChecksConfig::default());
    // One Outer shell + one Void shell = ONE piece, at every ε row.
    assert_eq!(report.findings, vec![]);
}

/// **Counting a finished body decides nothing**: its finish read every
/// shell's role, and the check counts its solids. Red if the check reads a
/// role, or finishes the body, again.
#[test]
fn a_count_of_a_finished_body_decides_nothing() {
    let (doc, _root) = voided();
    let ev = run(&doc);
    let cfg = ChecksConfig {
        connectedness: Advisory::Warn,
        unproven_coincidence: Advisory::Off,
        at_rest: Severity::Off,
        unused: Advisory::Off,
    };
    let (stop, tol) = (editor_core::Stop::default(), Tol::witness());
    let bracket = geom_core::k_stats::Bracket::open();
    let report = editor_core::run_checks(&doc, &ev, &cfg, &stop, tol).expect("the check runs");
    assert_eq!(bracket.finish().verdicts.len(), 0);
    assert_eq!(report.findings, vec![]);
}

/// **A finished body has one outer shell to each solid**, which is what
/// lets the check count solids as pieces: over a solid with a cavity, and
/// over two solids in one body. The roles are read here by the kernel's
/// own walk, which the check does not run.
#[test]
fn a_finished_body_has_one_outer_shell_to_each_solid() {
    let mut read = Vec::new();
    for (doc, node) in [voided(), disjoint_union()] {
        let ev = run(&doc);
        let framed = body_of(&doc, &ev, node);
        let body = framed
            .holding()
            .finished(Tol::witness())
            .expect("a finished body");
        let roles = topo::classify_shells(&*body, Tol::witness()).expect("every role reads");
        let outer = roles
            .iter()
            .filter(|row| row.role == topo::ShellRole::Outer)
            .count();
        assert_eq!(outer, body.solids().count());
        read.push((outer, roles.len()));
    }
    assert_eq!(read, [(1, 2), (2, 2)], "outer shells, and shells");
}

#[test]
fn severity_error_refuses_at_enforce_only() {
    let (doc, _, _) = two_placements(0.5);
    let warn = ChecksConfig::default();
    let error = ChecksConfig {
        at_rest: Severity::Error,
        ..ChecksConfig::default()
    };
    // The severity knob changes NOTHING about what is found (DS3):
    // identical reports at Warn and Error.
    let report_warn = checks(&doc, &warn);
    let report_error = checks(&doc, &error);
    assert_eq!(report_warn, report_error);
    // Warn passes enforcement; Error refuses with the findings.
    assert!(enforce_checks(&report_warn, &warn).is_ok());
    let refusal = enforce_checks(&report_error, &error).unwrap_err();
    assert_eq!(refusal.findings, at_rest(&report_error));
    assert!(
        refusal
            .to_string()
            .contains("1 check finding(s) at Error severity"),
        "{refusal}"
    );
}

/// **A count of pieces reports and never refuses**: loud, and accepted by
/// the strictest configuration there is.
#[test]
fn a_body_in_pieces_never_refuses() {
    let (doc, _root) = disjoint_union();
    let strictest = ChecksConfig {
        at_rest: Severity::Error,
        ..ChecksConfig::default()
    };
    let report = checks(&doc, &strictest);
    let [finding] = report.findings.as_slice() else {
        panic!("one finding: {report}")
    };
    assert_eq!(finding.check, CheckId::Connectedness);
    assert!(finding.is_loud(), "{report}");
    assert!(enforce_checks(&report, &strictest).is_ok(), "{report}");
}

#[test]
fn off_is_visibly_skipped() {
    let (doc, _root) = disjoint_union();
    let off = ChecksConfig {
        connectedness: Advisory::Off,
        ..ChecksConfig::default()
    };
    let report = checks(&doc, &off);
    assert_eq!(report.findings, vec![]);
    // "Not checked" is an answer the report carries, distinct from
    // "checked and fine".
    assert_eq!(report.skipped, vec![CheckId::Connectedness]);
    assert!(report.to_string().contains("skipped"), "{report}");
    // Off never reaches enforcement: nothing was found, nothing
    // refuses.
    assert!(enforce_checks(&report, &off).is_ok());
}

#[test]
fn reports_are_deterministic() {
    let (doc, _root) = disjoint_union();
    let a = checks(&doc, &ChecksConfig::default());
    let b = checks(&doc, &ChecksConfig::default());
    assert_eq!(a, b);
}

/// **An `∩` states the product of what its operands state**: two plates
/// fused apart meet two posts fused apart in four pieces, each plate in
/// each post, as the document says.
///
/// *Breaks if* an `∩` states the most any one operand does, which is two.
#[test]
fn two_bodies_in_pieces_meet_in_every_pair() {
    let doc = ProfileDoc::empty_derived("dsc-checks-meet", Tol::witness());
    let fuse = |doc, a: RecipeNodeId, b: RecipeNodeId| {
        insert(
            doc,
            Node::Union {
                members: editor_core::Bodies::spelled(vec![a.into(), b.into()]),
            },
        )
    };
    let (doc, low) = slab(doc, 0.0, 4.0, 1.0);
    let (doc, high) = slab_on(doc, low, 0.0, 4.0, 3.0, 1.0);
    let (doc, left) = slab_on(doc, low, -2.0, 0.5, -0.5, 5.0);
    let (doc, right) = slab_on(doc, low, 2.0, 0.5, -0.5, 5.0);
    let (doc, plates) = fuse(doc, low, high);
    let (doc, posts) = fuse(doc, left, right);
    let (doc, met) = insert(
        doc,
        Node::Intersect {
            members: editor_core::Bodies::spelled(vec![plates.into(), posts.into()]),
        },
    );
    let (mut doc, _) = fixture::place(doc, met);
    let cfg = ChecksConfig::default();
    // Said of each fused operand, two pieces are what the document means.
    for union in [plates, posts] {
        let (placed, _) = fixture::place(doc.clone(), union);
        let report = checks(&placed, &cfg);
        let claim = report
            .findings
            .iter()
            .find(|f| matches!(f.subject, FindingSubject::Output { read, .. } if operation(&placed, read) == union))
            .and_then(CheckFinding::carried_assertion)
            .unwrap_or_else(|| panic!("the fused operand is a finding: {report}"));
        let editor_core::CarriedAssertion::Claim(claim) = claim else {
            panic!("a whole claim: {claim:?}")
        };
        (doc, _) =
            crate::a_check_carries_the_assertion_that_quiets_it::authored("meet", &doc, claim);
    }
    let ev = run(&doc);
    let body = body_of(&doc, &ev, met);
    assert_eq!(body.body().solids().count(), 4, "the premise");
    let report = checks(&doc, &cfg);
    assert!(
        report
            .findings
            .iter()
            .all(|f| f.check != CheckId::Connectedness || !f.is_loud()),
        "{report}"
    );
}

#[test]
fn connectedness_is_labeled_certified() {
    // The honesty label (DS6): the count is a theorem, and the label
    // says so — a heuristic resident must never be dressed as this.
    assert_eq!(CheckId::Connectedness.kind(), CheckKind::Certified);
}

/// An annihilated boolean: the intersection of two DISJOINT slabs —
/// an honest ∅ result (F8: `Empty` is a typed success) denoting zero
/// subjects — and its placement.
fn annihilated() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("dsc-checks-annihilated", Tol::witness());
    let (doc, a) = slab(doc, 0.0, 0.5, 1.0);
    let (doc, b) = slab_on(doc, a, 3.0, 0.5, 0.0, 1.0);
    let (doc, result) = insert(
        doc,
        Node::Intersect {
            members: editor_core::Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    // An empty body has no geometry for a mate to read, so its
    // placement is a loose copy: placed, in no product.
    insert(
        doc,
        crate::fixture::stood(editor_core::BodyRead::plain(result)),
    )
}

#[test]
fn an_annihilated_body_is_clean() {
    // ∅ is no more pieces than anything states.
    let (doc, _root) = annihilated();
    let report = checks(&doc, &ChecksConfig::default());
    assert_eq!(report.findings, vec![]);
}

/// The thin row (the review's P9 fixture, promoted): a slab whose `V/A`
/// sits INSIDE the ambiguity band — built relative to the run's ε AND
/// its K, so the row holds at every matrix point and at every
/// `CAD_AMBIGUITY_K`. For a unit-square slab of thickness `(1 + K)·ε`,
/// `V/A ≈ dz/2 = ((1 + K)/2)·ε`, strictly inside `(ε, K·ε)` for every
/// K > 1. Its one shell is its solid's outer shell by arity, so the
/// count reads one piece: no finding.
#[test]
fn a_thin_slab_counts_as_one_component() {
    let tol = Tol::witness();
    let dz = (1.0 + tol.k()) * tol.eps();
    let doc = ProfileDoc::empty_derived("dsc-checks-thin", Tol::witness());
    let (doc, thin) = slab(doc, 0.0, 0.5, dz);
    let (doc, _root) = fixture::place(doc, thin);
    let report = checks(&doc, &ChecksConfig::default());
    assert!(report.findings.is_empty(), "{report}");
}

/// The void side: a 3 m box holding a unit-square cavity `(1 + K)·ε`
/// thick, its `V/A` in band on the void side. A ray aimed at one of the
/// cavity's faces reads it a cavity off its two faces, a definite pair
/// (D10, Booleans), so the union builds one solid of two shells, and
/// the count reads one piece: no finding.
///
/// The sheet is what a unit cube cavity leaves when a box filling all
/// but its top `(1 + K)·ε` is united into it.
#[test]
fn a_thin_void_shell_is_a_cavity_and_the_count_reads_one() {
    let tol = Tol::witness();
    let t = (1.0 + tol.k()) * tol.eps();
    let doc = ProfileDoc::empty_derived("dsc-checks-thin-void", Tol::witness());
    let (doc, a) = slab(doc, 0.0, 1.5, 3.0);
    let (doc, b) = slab_on(doc, a, 0.0, 0.5, 1.0, 1.0);
    let (doc, hollow) = insert(
        doc,
        Node::Subtract {
            from: a.into(),
            tool: b.into(),
        },
    );
    // The filler a unit tall at first, so the union evaluates and its
    // copy stands in the world; then raised to leave the cavity `t`
    // thin over it.
    let (doc, filler) = slab(doc, 0.0, 0.8, 1.0);
    let (doc, c) = fixture::slid(doc, a, filler, [0.0, 0.0, 0.5]);
    let (doc, root) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![hollow.into(), c.into()]),
        },
    );
    let (doc, _placement) = fixture::place(doc, root);
    let (doc, _) = fixture::step(
        doc,
        editor_core::DocEdit::SetParam {
            node: filler,
            slot: editor_core::SlotId::Distance,
            value: len(1.5 - t).into(),
            fresh: Vec::new(),
        },
    );
    let report = checks(&doc, &ChecksConfig::default());
    assert!(report.findings.is_empty(), "{report}");
}

#[test]
fn a_findings_attribution_resolves_to_its_subject() {
    // The door from a finding back to the flagged body: the same
    // enumeration run_checks walks.
    let (doc, _root) = disjoint_union();
    let ev = run(&doc);
    let report = run_checks(
        &doc,
        &ev,
        &ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("checks run");
    let finding = &report.findings[0];
    let FindingSubject::Output { read, member } = &finding.subject else {
        panic!("a connectedness finding is about an operation's body")
    };
    let (body, contacts) = subject_body(&doc, &ev, *read, member)
        .expect("the attribution resolves against the evaluation it came from");
    // The flagged body IS the disjoint union: the two shells the
    // finding counted (their grouping into solids is the kernel's
    // business, not pinned here).
    assert_eq!(body.body().shells().count(), 2);
    // The subject's DECLARATIONS travel with it, so the tier-3′ gate
    // reached through an attribution asks about the same body the
    // producer minted. This union carries no records (no member holds one,
    // and its operands are three metres apart), so the honest claim
    // here is that the empty set is what arrived — not that the pair
    // is populated. The case where a non-empty set is the difference
    // between passing and refusing is a carried D-1 record set, which
    // needs a store and a referenced document; it is pinned at the
    // Python boundary instead
    // (`test_checks.py::TestSubjectBodyCarriesItsDeclarations`), which
    // is where the narrowing was measured.
    assert_eq!(*contacts, topo::ContactRecords::default());
    // An attribution with no subject resolves to None, not to a wrong
    // body.
    assert!(subject_body(&doc, &ev, *read, &[7]).is_none());
}

// ---------------------------------------------------------------------
// The at-rest resident
// ---------------------------------------------------------------------
//
// Claims pinned below:
// - two placements overlapping are ONE interference finding naming BOTH, and
//   the same two placements moved apart are clean;
// - placements that merely TOUCH are the lint's contact, never this
//   resident's finding;
// - one placement's own multi-solid body is NOT this resident's subject;
// - `Off` is visibly skipped, independently of the other resident;
// - `Error` refuses a loud overlap at `enforce_checks` and nowhere else;
// - the report is deterministic across runs.

/// Two slabs placed as two SEPARATE copies (no boolean joining them),
/// `b` centered at `cx`: the two placements, the shape a document
/// grows when a body is placed beside what it was meant to join.
fn two_placements(cx: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("dsc-checks-two-roots", Tol::witness());
    let (doc, a) = slab(doc, 0.0, 0.5, 1.0);
    let (doc, b) = slab(doc, cx, 0.5, 1.0);
    let (doc, a) = fixture::place(doc, a);
    let (doc, b) = fixture::place(doc, b);
    (doc, a, b)
}

/// The report's at-rest findings: a contact between two placed copies
/// is the census's row, which the `unproven-coincidence` check reports
/// instead.
fn at_rest(report: &editor_core::ChecksReport) -> Vec<CheckFinding> {
    report
        .findings
        .iter()
        .filter(|f| f.check == CheckId::AtRest)
        .cloned()
        .collect()
}

#[test]
fn overlapping_placements_are_one_interference_finding_naming_both() {
    // Half over each other: the census decides the two copies' material
    // overlaps, and the check bounds the overlap.
    let (doc, a, b) = two_placements(0.5);
    let report = checks(&doc, &ChecksConfig::default());
    assert_eq!(report.skipped, Vec::new());
    let found = at_rest(&report);
    let [finding] = found.as_slice() else {
        panic!("one interference finding: {report}")
    };
    let CheckEvidence::Interference { finding: overlap } = &finding.evidence else {
        panic!("an interference finding: {finding:?}")
    };
    let var = |n| doc.output(n, 0).expect("a placement's output");
    assert_eq!((overlap.a.var, overlap.b.var), (var(a), var(b)));
    assert!(finding.quiet.is_none() && overlap.is_loud());
    assert!(
        matches!(overlap.overlap, editor_core::Overlap::Bounded { .. }),
        "{overlap:?}"
    );
    // It says both copies in its own sentence.
    let rendered = finding.to_string();
    assert!(rendered.contains("overlap"), "{rendered}");
}

#[test]
fn placements_moved_apart_are_clean() {
    // Same two placements, far apart: the census finds no pair at all.
    let (doc, _, _) = two_placements(3.0);
    let report = checks(&doc, &ChecksConfig::default());
    assert_eq!(report.findings, Vec::new());
    assert_eq!(report.skipped, Vec::new());
}

#[test]
fn touching_placements_are_the_lints_contact_and_no_at_rest_finding() {
    // Face-to-face at x = 0.5: disjoint interiors, shared boundary. The
    // census records the contact as a row, the lint reports it, and the
    // at-rest check reports nothing of it.
    let (doc, _, _) = two_placements(1.0);
    let report = checks(&doc, &ChecksConfig::default());
    assert_eq!(at_rest(&report), Vec::new(), "{report}");
    let rests = report
        .findings
        .iter()
        .filter(|f| {
            matches!(
                &f.evidence,
                CheckEvidence::UnprovenCoincidence { row, .. }
                    if row.relation == topo::Relation::SameOpposite
            )
        })
        .count();
    assert_eq!(rests, 1, "one rest, the lint's: {report}");
}

/// A legitimately disjoint multi-solid body draws no at-rest finding:
/// `disjoint_union` is ONE placement denoting two solids, and the census reads nothing inside one arrival.
#[test]
fn a_deliberately_disjoint_body_draws_no_at_rest_finding() {
    let (doc, _) = disjoint_union();
    let report = checks(&doc, &ChecksConfig::default());
    assert!(
        report
            .findings
            .iter()
            .all(|f| f.check == CheckId::Connectedness),
        "{report}"
    );
}

/// **A world whose gather refuses**: a cube instance pinned to the
/// world and a second placed on it by a constraint whose side names a
/// face the part does not have, so that placement fails and the gather
/// refuses it typed. Answers the document, the options that resolve its
/// part, and the failed placement.
fn failed_placement_world(id: &str) -> (ProfileDoc, EvalOptions, RecipeNodeId) {
    use editor_core::{CapEnd, EntityKind, StableName};
    let mut store = fixture::resolver::PartStore::default();
    let part = ProfileDoc::empty_derived(&format!("{id}-part"), Tol::witness());
    let (part, profile) = on_frame(
        part,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.0, 0.0, 0.5)],
    );
    let (part, body) = insert(
        part,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (part_ref, body) = store.insert_part((part, body), Tol::witness());
    let opts = fixture::resolver::with_resolver(store);
    let doc = ProfileDoc::empty_derived(id, Tol::witness());
    let (doc, base) = fixture::insert_pinned(doc, crate::fixture::mated_instance(part_ref), &opts);
    let (doc, placed) = insert(doc, fixture::mated_instance(part_ref));
    let nowhere = StableName {
        kind: EntityKind::Face,
        node: RecipeNodeId::new(0, 99),
        path: vec![editor_core::test_support::synthetic_cap(CapEnd::End)],
    };
    let mate = fixture::rest(
        fixture::head_at(
            placed,
            fixture::resolver::in_part(placed, body, CapEnd::Start),
        ),
        fixture::head_at(base, nowhere),
    );
    let (doc, _) = fixture::constrain_at(doc, placed, mate);
    (doc, opts, placed)
}

#[test]
fn at_rest_off_is_visibly_skipped_and_independent() {
    let (doc, _, _) = two_placements(0.5);
    let cfg = ChecksConfig {
        at_rest: Severity::Off,
        ..ChecksConfig::default()
    };
    let report = checks(&doc, &cfg);
    assert_eq!(report.skipped, vec![CheckId::AtRest]);
    assert_eq!(at_rest(&report), Vec::new());

    // The other direction: turning connectedness off leaves the
    // at-rest resident running. Before this resident existed the
    // dispatch returned early on a single `Off`, which would have
    // silently taken the second one with it.
    let cfg = ChecksConfig {
        connectedness: Advisory::Off,
        ..ChecksConfig::default()
    };
    let report = checks(&doc, &cfg);
    assert_eq!(report.skipped, vec![CheckId::Connectedness]);
    assert_eq!(at_rest(&report).len(), 1, "{report}");

    // **And `Off` means the subject is never derived**, which is the
    // half a document that gathers cannot show: a document whose
    // gather REFUSES still reports, because with the subject-reading
    // residents off there is nothing to gather for. A placement whose
    // constraint names no face fails, and the gather refuses it.
    // Connectedness reads every arrival's value and would refuse the
    // failed one on its own, so it is off here too.
    let (doc, opts, _) = failed_placement_world("dsc-checks-unplaced");
    let ev = fixture::run(&doc, &opts);
    assert!(
        editor_core::product_recorded(&doc, &ev, Tol::witness()).is_err(),
        "the premise: this document's gather refuses"
    );
    let off = ChecksConfig {
        connectedness: Advisory::Off,
        unproven_coincidence: Advisory::Off,
        at_rest: Severity::Off,
        ..ChecksConfig::default()
    };
    let report = run_checks(
        &doc,
        &ev,
        &off,
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("with the subject-reading residents off, no gather is attempted");
    assert_eq!(
        report.skipped,
        vec![
            CheckId::Connectedness,
            CheckId::UnprovenCoincidence,
            CheckId::AtRest
        ]
    );
    // …and with the at-rest check on, the same document refuses on the
    // subject.
    let on = ChecksConfig {
        at_rest: Severity::Warn,
        ..off
    };
    assert!(
        matches!(
            run_checks(
                &doc,
                &ev,
                &on,
                &editor_core::Stop::default(),
                Tol::witness()
            ),
            Err(ChecksError::Product { .. })
        ),
        "the control: the resident that reads the subject is what needs one"
    );
}

/// INVARIANT: [`CheckId::ALL`] is EVERY check, in the order the
/// registry runs them — the list `ChecksConfig::needs_a_subject` folds
/// over, so a check missing from it would be a resident whose
/// subject-reading never made the registry gather.
///
/// The match is the compiler's own walk of the closed set: a new
/// variant fails to compile here until it is named, and the assertion
/// then fails until it is in `ALL`.
#[test]
fn the_registry_order_is_every_check() {
    // WHAT THIS CAN AND CANNOT DO: no test can prove a constant array
    // lists every variant of an enum. What the match below does is
    // fail to COMPILE when a variant is added, at which point its
    // position has to be written down here — and the assertion then
    // fails until `ALL` carries it. That is the walk, and it is the
    // same mechanism `ChecksConfig::severity` relies on.
    for check in CheckId::ALL {
        let position = match check {
            CheckId::Connectedness => 0,
            // Before the residents that read a subject, so a refusal
            // of one that reads none is reported ahead of a product
            // refusal; either refusal discards the whole report.
            CheckId::Unused => 1,
            CheckId::UnprovenCoincidence => 2,
            CheckId::AtRest => 3,
        };
        assert_eq!(
            CheckId::ALL[position],
            check,
            "{check} is not where the registry's order puts it"
        );
    }
    assert_eq!(
        CheckId::ALL.len(),
        4,
        "a variant added without a place in `ALL` is a resident the \
         registry would never gather for"
    );
    // ChecksReport's skipped list is SPACE-separated, so a check whose
    // rendered name carries a space makes two entries indistinguishable
    // from one. Red-capable: a name of "unproven coincidence" fires this.
    for check in CheckId::ALL {
        let name = check.to_string();
        assert!(
            !name.is_empty() && !name.contains(char::is_whitespace),
            "{name:?} is rendered into a space-separated list and must be one token"
        );
    }
    // The one resident that reads a subject is the one the registry
    // gathers for.
    assert!(!CheckId::Connectedness.reads_subject());
    assert!(CheckId::UnprovenCoincidence.reads_subject());
    assert!(CheckId::AtRest.reads_subject());
    // The order's own invariant, stated as a predicate rather than as
    // the three indices above: every subject-less resident precedes
    // every subject-reading one.
    let first_reader = CheckId::ALL.iter().position(|c| c.reads_subject());
    let last_nonreader = CheckId::ALL.iter().rposition(|c| !c.reads_subject());
    assert!(
        first_reader > last_nonreader,
        "a subject-reading resident runs before a subject-less one, so the latter's \
         findings are lost whenever the gather refuses"
    );
}

/// INVARIANT: the at-rest check refuses only a loud interference
/// finding, and only at `Error` (DS6: an assertion is its declarable
/// exception).
#[test]
fn at_rest_refuses_a_loud_interference_at_error_only() {
    let (doc, _, _) = two_placements(0.5);
    let warn = ChecksConfig::default();
    let report = checks(&doc, &warn);
    assert_eq!(at_rest(&report).len(), 1, "{report}");
    assert!(enforce_checks(&report, &warn).is_ok(), "Warn never gates");
    let error = ChecksConfig {
        at_rest: Severity::Error,
        ..ChecksConfig::default()
    };
    let refused = enforce_checks(&report, &error).expect_err("a loud overlap refuses at Error");
    assert_eq!(refused.findings, at_rest(&report));
}

#[test]
fn at_rest_findings_are_certified_and_deterministic() {
    assert_eq!(CheckId::AtRest.kind(), CheckKind::Certified);
    let (doc, _, _) = two_placements(0.5);
    let cfg = ChecksConfig::default();
    assert_eq!(checks(&doc, &cfg), checks(&doc, &cfg));
}
