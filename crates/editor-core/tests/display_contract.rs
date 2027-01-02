//! **The Display contract for editor-core's façade-carried refusals**
//! (#1111): a consumer renders a refusal through the layer's own words
//! rather than composing a sentence about somebody else's failure, so
//! every arm must state what happened in prose — and must never read
//! as the `Debug` struct dump.
//!
//! The variant identifier and the field-name punctuation are the
//! dump's fingerprints; asserting their ABSENCE is what keeps a future
//! `write!(f, "{self:?}")` from passing these tests.
//!
//! `HitTestError`'s own contract test lives with the hit-test suite,
//! beside the behaviour it renders.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::VarNameReason;
use editor_core::mate::SurfaceKind;
use editor_core::{
    CapEnd, Dimension, DimensionError, DocRef, DocumentId, EditError, EntityKind, EvalError,
    FreeValue, HitTestError, InterrogateError, LeverRefusal, Maintenance, MateFault, MateRef,
    MeshPickError, MetaVersionError, NamingError, NodeErrorKind, NodePickError, ParseError,
    PartFault, ProgramRefusal, ReachRefusal, RecipeNodeId, RecordedProgramError, ResolveFault,
    ResolveIndeterminate, RimShare, RoleSeg, SelectRefusal, SlotId, SnapshotError, StableName,
    StepArg, StepId, StepIdFault, StepSegmentsError, UnnamedEntity, VarName, resolve::Diagnosis,
};
use editor_core::{ListFault, Mispaired, NameLookupError, NodeStanding, SpokenName, SpokenNode};
use geom_core::BandError;
use test_utils::refusal::tagged;
use topo::construction::Construct;

/// The `Debug` field-name punctuation **this binary can ban**, which is
/// far short of what its refusal payloads carry.
///
/// Written ONCE for the binary rather than once per suite:
/// `m4_pr4_hit`'s hit-test row goes through the same roster, and the
/// divergence between its old one and this one is what a second
/// spelling cost.
///
/// **That scope is why the roster is two tokens and not twenty-odd.**
/// It is binary-wide, so a token may be banned only if NO rendering
/// anywhere in the binary opens on it as prose. `index:` is the live
/// counter-example — `MeshPickError::PositionOutOfRange` renders "pick
/// index: triangle … of patch …", which is a sentence — so `index:`
/// is unbannable here although it is a genuine payload field name.
/// Every other field these payloads carry is in the same position
/// until someone checks it against all eight enums' renderings.
///
/// **Which scope is right.** Per-enum, as `mesh` and `topo` spell it:
/// the ban is only as wide as the renderings it must hold against, so a
/// per-enum roster can carry that enum's whole payload vocabulary,
/// while a binary-wide one is bounded by the most prose-like door in
/// the binary. This one stays binary-wide because its eight enums share
/// one wrapper and one suite pair; splitting it is a change to make
/// when a site needs a token this roster cannot hold, not before.
const FIELDS: &[&str] = &["node:", "name:"];

/// [`test_utils::f6::assert_f6`] with this binary's field roster.
pub(crate) fn assert_f6<E: core::fmt::Debug + core::fmt::Display>(
    err: &E,
    wants: &[&str],
    dumps: &[&str],
) {
    test_utils::f6::assert_f6(err, wants, dumps, FIELDS);
}

/// [`test_utils::f6::assert_f6_every_variant`] with this binary's
/// field roster. The weld itself — what the census guarantees, and
/// what it still does not weld — is documented there, where the
/// mechanism is, rather than restated per adopting suite.
pub(crate) fn assert_f6_every_variant<E: core::fmt::Debug + core::fmt::Display>(
    cases: &[(E, Vec<&str>)],
    census: &test_utils::f6::VariantCensus<E>,
    also_banned: &[&str],
) {
    test_utils::f6::assert_f6_every_variant(cases, census, also_banned, FIELDS);
}

/// Every [`Dimension`]'s `Debug`, which is what a refusal that names a
/// dimension must not leak.
///
/// Taken off `Dimension::ALL` rather than written down, so a dimension
/// added to the lattice is forbidden at every site that uses this
/// without an edit — and it is ONE derivation, because two copies of
/// it are two lists to keep in step.
fn dimension_dump_words() -> Vec<String> {
    Dimension::ALL
        .iter()
        .map(|dim| format!("{dim:?}"))
        .collect()
}

/// Every [`Sign`](geom_core::predicate::Sign), so a ban list built from
/// it is the whole enum rather than the signs one row happens to
/// construct. The `match` is the exhaustiveness token: a sign added to
/// the lattice leaves it non-exhaustive and this file stops compiling,
/// which is what sends the author to the array beside it.
fn all_signs() -> Vec<geom_core::predicate::Sign> {
    use geom_core::predicate::Sign;
    let all = vec![Sign::Negative, Sign::Zero, Sign::Positive];
    for sign in &all {
        match sign {
            Sign::Negative | Sign::Zero | Sign::Positive => (),
        }
    }
    all
}

/// The `&str` view of a list of derived identifier words.
/// Node `n` as a refusal raised over a document holding it as a
/// `kind` with no label speaks it.
fn held(n: u64, kind: &'static str) -> SpokenNode {
    editor_core::test_support::spoken(RecipeNodeId::new(0, tagged(n)), Some(kind))
}

fn as_strs(words: &[String]) -> Vec<&str> {
    words.iter().map(String::as_str).collect()
}

/// A name of node 7's output: the end cap of an extrude.
fn face_name() -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: RecipeNodeId::new(0, tagged(7)),
        path: vec![editor_core::test_support::synthetic_cap(CapEnd::End)],
    }
}

/// [`face_name`] as a sentence speaks it over a document holding its
/// minting node as an extrude.
fn spoken_face_name() -> SpokenName {
    editor_core::test_support::spoken_name(face_name(), held(7, "Extrude"))
}

/// Constraint `n` of placement `n`, which a sentence with no document
/// at hand says as `constraint <n>:<digest> of node <tag>`.
fn mref(n: u64) -> MateRef {
    MateRef::new(
        RecipeNodeId::new(0, tagged(n)),
        editor_core::ConstraintId(editor_core::MintId::new(
            u32::try_from(n).expect("a small ordinal"),
            0,
        )),
    )
}

/// A stable name renders as its role and the feature that made it, in
/// words: the path as a structure is the machine channel; a person
/// reads it in words. The structure itself — the variant, the brackets
/// of the path — never reaches the sentence.
#[test]
fn stable_name_display_is_its_role_of_its_feature() {
    let shown = face_name().to_string();
    assert_eq!(shown, "the end cap of node 000000000007");
    assert!(
        !shown.contains("Cap") && !shown.contains('['),
        "the role path's structure leaked into prose: {shown:?}"
    );
}

test_utils::f6_variants! {
    /// `NodePickError`'s census: one ident per variant, feeding both
    /// the wildcard-free `match` rustc checks and the identifier
    /// roster the weld compares against the rendered cases. A variant
    /// added to the enum stops this file compiling, and writing it here
    /// is writing it into the roster, so it then reds until it has a
    /// case. What the weld does NOT hold is documented on
    /// [`test_utils::f6::assert_f6_every_variant`].
    const NODE_PICK_ERROR: NodePickError =
        [Standing, NotABody, NoSuchBody, Tessellate, Index];
}

#[test]
fn node_pick_error_display_names_its_content_not_its_struct() {
    let node = RecipeNodeId::new(0, tagged(4));
    let cases = [
        (
            NodePickError::NotABody { node },
            vec!["node 000000000004", "not body-denoting"],
        ),
        (
            NodePickError::NoSuchBody { node, body: 2 },
            vec!["node 000000000004", "index 2"],
        ),
        // The standing speaks under this door's prefix; the wrapped
        // kernel refusals are forwarded in their own doors' words, not
        // paraphrased — prefix included.
        (
            NodePickError::Standing(NodeStanding::Failed { node }),
            vec!["pick:", "node 000000000004", "failed"],
        ),
        (
            NodePickError::Tessellate(mesh::TessellateError::InvalidChordalTolerance {
                value: -1.0,
            }),
            vec!["tessellate:", "chordal tolerance"],
        ),
        (
            NodePickError::Index(MeshPickError::PositionOutOfRange {
                patch: 1,
                triangle: 5,
                index: 99,
            }),
            vec!["triangle 5", "patch 1", "position 99"],
        ),
    ];
    assert_f6_every_variant(&cases, &NODE_PICK_ERROR, &[]);
}

test_utils::f6_variants! {
    /// `NameLookupError`'s census — see [`NODE_PICK_ERROR`].
    const NAME_LOOKUP_ERROR: NameLookupError = [EvaluationOfAnotherDocument, Standing];
}

/// The name doors' refusal of the whole call names the lookup, and
/// then the pairing or the standing — never a hit test, which these
/// doors do not run.
#[test]
fn name_lookup_error_display_names_its_content_not_its_struct() {
    let expected = DocumentId::derive("name-lookup-expected");
    let found = DocumentId::derive("name-lookup-found");
    let cases = [
        (
            NameLookupError::EvaluationOfAnotherDocument(Mispaired { expected, found }),
            vec![
                "name lookup:".to_owned(),
                format!("of document {found}, not of document {expected}"),
                "two documents".to_owned(),
            ],
        ),
        (
            NameLookupError::Standing(NodeStanding::Poisoned {
                node: RecipeNodeId::new(0, tagged(6)),
                through: RecipeNodeId::new(0, tagged(2)),
            }),
            vec![
                "name lookup:".to_owned(),
                "node 000000000006".to_owned(),
                "poisoned".to_owned(),
                "node 000000000002".to_owned(),
            ],
        ),
    ];
    let cases: Vec<(NameLookupError, Vec<&str>)> = cases
        .iter()
        .map(|(e, want)| (*e, want.iter().map(String::as_str).collect()))
        .collect();
    assert_f6_every_variant(&cases, &NAME_LOOKUP_ERROR, &["Mispaired"]);
    for (refusal, _) in &cases {
        assert!(
            !refusal.to_string().contains("hit test"),
            "no hit test ran: {refusal}"
        );
    }
}

/// The name doors' per-entity refusal is a LOOKUP's, and its sentence
/// says so: it names the lookup, the entity by kind and body, and the
/// bug it is — and it names no hit test, because none ran.
/// `NodePick::patch_names` and `boundary_names` build their index by
/// a table read, and the viewer forwards this sentence whole into a
/// status line about a drawn patch or edge, so a "hit test:" here
/// would be a claim about an event that did not happen. The hit-test
/// door's own arm forwards this sentence under its own prefix
/// (`m4_pr4_hit`'s row), which is the one place that prefix is true.
#[test]
fn an_unnamed_entity_names_the_lookup_and_no_hit_test() {
    let unnamed = UnnamedEntity {
        node: RecipeNodeId::new(0, tagged(2)),
        entity: editor_core::names::EntityRef {
            body: 0,
            key: editor_core::names::EntityKey::Edge(topo::EdgeKey::default()),
        },
    };
    assert_f6(
        &unnamed,
        &[
            "name lookup:",
            "node 000000000002",
            "edge",
            "body 0",
            "kernel bug",
        ],
        &["UnnamedEntity", "Unnamed"],
    );
    let text = unnamed.to_string();
    assert!(
        !text.contains("hit test"),
        "the lookup's sentence claims no hit test: {text}"
    );
    assert_eq!(
        HitTestError::from(unnamed).to_string(),
        format!("hit test: {text}"),
        "the hit-test door forwards the lookup's sentence whole, under its own prefix"
    );
}

test_utils::f6_variants! {
    /// `NodeStanding`'s census — see [`NODE_PICK_ERROR`].
    const NODE_STANDING: NodeStanding = [NotInDocument, NotAsked, Members, Failed, Poisoned];
}

/// The standing names itself — the node, its state, where the repair
/// is — and no door: every door that carries it puts its own subject
/// in front (`node_standing`'s rows hold that half).
#[test]
fn node_standing_display_names_its_content_and_no_door() {
    let node = RecipeNodeId::new(0, tagged(6));
    let cases = [
        (
            NodeStanding::NotInDocument { node },
            vec!["node 000000000006", "not a node of the document"],
        ),
        (
            NodeStanding::NotAsked { node },
            vec![
                "node 000000000006",
                "not asked for",
                "evaluate the whole document",
            ],
        ),
        (
            NodeStanding::Members { node },
            vec![
                "node 000000000006",
                "once per member",
                "no one value",
                "read its members",
            ],
        ),
        (
            NodeStanding::Failed { node },
            vec!["node 000000000006", "failed", "own failure"],
        ),
        (
            NodeStanding::Poisoned {
                node,
                through: RecipeNodeId::new(0, tagged(2)),
            },
            vec![
                "node 000000000006",
                "poisoned",
                "node 000000000002",
                "upstream",
            ],
        ),
    ];
    assert_f6_every_variant(&cases, &NODE_STANDING, &[]);
    for (standing, _) in &cases {
        let text = standing.to_string();
        for door in [
            "hit test",
            "pick",
            "lookup",
            "export",
            "select",
            "reference",
        ] {
            assert!(
                !text.contains(door),
                "the standing names no door ({door}): {text}"
            );
        }
    }
}

#[test]
fn resolve_indeterminate_display_names_its_content_not_its_struct() {
    assert_f6(
        &ResolveIndeterminate {
            standing: NodeStanding::Poisoned {
                node: RecipeNodeId::new(0, tagged(6)),
                through: RecipeNodeId::new(0, tagged(2)),
            },
        },
        &[
            "indeterminate",
            "minting node",
            "node 000000000006",
            "poisoned",
            "node 000000000002",
            "upstream",
        ],
        &["ResolveIndeterminate", "Poisoned", "standing:"],
    );
}

test_utils::f6_variants! {
    /// `InterrogateError`'s census — see [`NODE_PICK_ERROR`].
    ///
    /// `pub(crate)` because `lib_u5_interrogate` welds the ladder rungs
    /// it drives against this same roster. A census of its own there
    /// would be a second list of the same enum's identifiers: rustc
    /// keeps both in step, so they could not drift, but the enum has
    /// one roster in this binary and this is it.
    pub(crate) const INTERROGATE_ERROR: InterrogateError = [
        Standing,
        NoSuchName,
        Ambiguous,
        WrongKind,
        WholeBody,
        NoBodies,
        NoSuchBody,
        Readback,
        SeveralOutputs,
    ];
}

#[test]
fn interrogate_error_display_names_its_content_not_its_struct() {
    let node = RecipeNodeId::new(0, tagged(7));
    let through = RecipeNodeId::new(0, tagged(3));
    let cases = [
        (
            InterrogateError::Standing(NodeStanding::Poisoned { node, through }),
            vec!["node 000000000007", "node 000000000003", "poisoned"],
        ),
        (InterrogateError::NoSuchName, vec!["stale", "another node"]),
        (
            InterrogateError::Ambiguous { candidates: 4 },
            vec!["4 entities", "no single geometry"],
        ),
        // Kinds render as prose nouns, never `Debug`.
        (
            InterrogateError::WrongKind {
                wanted: EntityKind::Face,
                found: EntityKind::Edge,
            },
            vec!["kind mismatch", "reads face", "denotes edge"],
        ),
        (
            InterrogateError::WholeBody,
            vec!["whole body", "faces, edges, or vertices"],
        ),
        (
            InterrogateError::NoBodies { payload: "pose" },
            vec!["pose", "no bodies"],
        ),
        (
            InterrogateError::NoSuchBody { index: 2 },
            vec!["index 2", geom_core::KERNEL_DEFECT_ENDING],
        ),
        // The kernel's own words are forwarded, not paraphrased.
        (
            InterrogateError::Readback(topo::ReadbackError::NoCarrier),
            vec!["scaffolding", "tier 2 refuses at rest"],
        ),
        (
            InterrogateError::SeveralOutputs { node },
            vec!["several outputs", "names of its own", "by its port"],
        ),
    ];
    assert_f6_every_variant(&cases, &INTERROGATE_ERROR, &[]);
}

/// `SelectRefusal`'s exhaustiveness token — **the one here that the
/// compiler does not keep**. `SelectRefusal` carries
/// `#[non_exhaustive]`, so a `match` outside `editor-core` is REQUIRED
/// to carry a wildcard arm and rustc checks nothing about the arms
/// above it: a variant added to the enum compiles fine here. What the
/// arms still buy is the other half — a variant renamed or removed
/// breaks the pattern and the file stops compiling, exactly as for the
/// six ordinary enums. Only ADDITION is unchecked, and the wildcard
/// below does not repair it: reaching the panic needs a case that
/// constructs the new variant, which is the vacuity this file exists to
/// close. The census beside the enum, inside the crate where the
/// attribute does not apply (`crates/editor-core/src/names/geompred.rs`,
/// `mod census`), holds the enum's VARIANT SET; nothing ties this
/// file's hand-written roster below, or its rendering cases, to that
/// census, so a variant added there still reaches this file only by
/// hand. The other six are not weakened to match this one.
fn select_refusal_is_exhaustive(e: &SelectRefusal) {
    match e {
        SelectRefusal::InBand { .. }
        | SelectRefusal::TiedDisagrees { .. }
        | SelectRefusal::Unreadable { .. }
        | SelectRefusal::LeanUnread { .. }
        | SelectRefusal::TurnUnread { .. }
        | SelectRefusal::NoTurnAsked
        | SelectRefusal::NotAPlane { .. }
        | SelectRefusal::FaceUnresolved { .. }
        | SelectRefusal::NotALength { .. }
        | SelectRefusal::BadValue(_)
        | SelectRefusal::Band(_) => (),
        other => panic!("`SelectRefusal` grew a variant with no arm here: {other:?}"),
    }
}

/// `SelectRefusal`'s census, built by hand rather than by
/// [`test_utils::f6_variants!`] — the ONE site in this tree that
/// cannot use the macro, for the reason stated on
/// [`select_refusal_is_exhaustive`]: the macro writes a wildcard-free
/// `match`, which a `#[non_exhaustive]` enum from another crate does
/// not permit. So the token and the roster are two spellings here, as
/// they were everywhere before, and only a rename or a removal is
/// rustc's.
const SELECT_REFUSAL: test_utils::f6::VariantCensus<SelectRefusal> =
    test_utils::f6::VariantCensus::hand_written(
        select_refusal_is_exhaustive,
        &[
            "InBand",
            "TiedDisagrees",
            "Unreadable",
            "LeanUnread",
            "TurnUnread",
            "NoTurnAsked",
            "NotAPlane",
            "FaceUnresolved",
            "NotALength",
            "BadValue",
            "Band",
        ],
    );

/// An in-band margin with a named predicate — the shape a selection
/// refusal carries out of the funnel.
fn in_band(predicate: geom_core::Predicate) -> geom_core::Indeterminate {
    geom_core::Indeterminate {
        margin: geom_core::MarginDiag::value(3e-11),
        band: geom_core::Band::new(1e-12, 1e-9).expect("zero < escalate"),
        predicate,
        terminal_sliver: false,
    }
}

#[test]
fn select_refusal_display_names_its_content_not_its_struct() {
    // `NotALength` states the dimension it read, and states it as a
    // word, so the dimension identifiers are banned here too.
    let dimension_words = dimension_dump_words();
    let also_banned = as_strs(&dimension_words);

    let cases = [
        (
            SelectRefusal::InBand {
                name: Box::new(face_name()),
                read: editor_core::SelectionRead::PlaneDistance,
                source: in_band(editor_core::SelectionRead::PlaneDistance.erased()),
            },
            vec![
                "the end cap",
                "node 000000000007",
                "whether the face (",
                "is in or out of the selection is undecided",
                "ambiguity band",
            ],
        ),
        (
            SelectRefusal::TiedDisagrees {
                name: Box::new(face_name()),
                matched: 1,
                candidates: 3,
            },
            vec![
                "the end cap",
                "node 000000000007",
                "3 candidates",
                "1 match",
            ],
        ),
        (
            SelectRefusal::Unreadable {
                name: Box::new(face_name()),
                error: InterrogateError::WholeBody,
            },
            vec!["the end cap", "node 000000000007", "whole body"],
        ),
        (
            SelectRefusal::LeanUnread {
                name: Box::new(face_name()),
                error: editor_core::LeanUnread::Kind(geom::SurfaceKind::Nurbs),
            },
            vec!["the end cap", "node 000000000007", "leans is not bounded"],
        ),
        (
            SelectRefusal::TurnUnread {
                name: Box::new(face_name()),
                others: 2,
                error: editor_core::TurnUnread::Unclassed,
            },
            vec![
                "the end cap",
                "node 000000000007",
                "turns is not known",
                "along the whole edge",
                "2 others of the edges asked about are the same",
                "earlier in the query, where there is one",
            ],
        ),
        (
            SelectRefusal::NoTurnAsked,
            vec!["turn no way at all", "convex, smooth and concave"],
        ),
        (
            SelectRefusal::NotAPlane {
                face: Box::new(face_name()),
            },
            vec![
                "the end cap",
                "node 000000000007",
                "not planar",
                "planar face",
            ],
        ),
        (
            SelectRefusal::FaceUnresolved {
                face: Box::new(face_name()),
            },
            vec!["the end cap", "node 000000000007", "names no readable face"],
        ),
        (
            SelectRefusal::NotALength {
                dim: Dimension::Angle,
            },
            vec!["distance is a distance", "dimension angle"],
        ),
        (
            SelectRefusal::BadValue(EvalError::ContinuousExprInCountEval {
                found: Dimension::Length,
            }),
            vec![
                "the stated value did not evaluate",
                "does not evaluate as a count",
            ],
        ),
        // The F6 shape only; the arm's REACHABILITY and the payload
        // it must forward are pinned through the real doors in
        // `wire_band_cause`, which is where a `BandError` can be
        // obtained from `Band::linear` rather than written down.
        (
            SelectRefusal::Band(BandError::Empty {
                zero: 5e-324,
                escalate: 5e-324,
            }),
            vec!["ambiguity band", "ambient tolerance", "not below"],
        ),
    ];
    assert_f6_every_variant(&cases, &SELECT_REFUSAL, &also_banned);
}

test_utils::f6_variants! {
    /// `ResolveFault`'s census — see [`NODE_PICK_ERROR`].
    const RESOLVE_FAULT: ResolveFault = [NotHeld, EpsilonSeam, Unresolved];
}

#[test]
fn resolve_fault_display_names_its_content_not_its_struct() {
    let cases = [
        (
            ResolveFault::NotHeld,
            vec!["version is not held", "never retargeted silently"],
        ),
        (
            ResolveFault::EpsilonSeam,
            vec!["recorded tolerance", "one process, one ε"],
        ),
        (
            ResolveFault::Unresolved,
            vec!["did not resolve", "unknown id"],
        ),
    ];
    assert_f6_every_variant(&cases, &RESOLVE_FAULT, &[]);
}

test_utils::f6_variants! {
    /// `ParseError`'s census — see [`NODE_PICK_ERROR`].
    const PARSE_ERROR: ParseError = [
        UnexpectedChar,
        UnexpectedEnd,
        UnexpectedToken,
        TrailingInput,
        MalformedNumber,
        IntegerOverflow,
        RatioPartNotInteger,
        UnknownUnit,
        UnknownFunction,
        WrongArity,
        UnknownSizeLength,
        NoNumber,
        UnknownParam,
        Dimension,
    ];
}

#[test]
fn parse_error_display_names_its_content_not_its_struct() {
    let cases = [
        (
            ParseError::UnexpectedChar { pos: 3, ch: '#' },
            vec!["byte 3", "alphabet"],
        ),
        (
            ParseError::UnexpectedEnd {
                pos: 5,
                expected: "an operand",
            },
            vec!["byte 5", "an operand"],
        ),
        (
            ParseError::RatioPartNotInteger {
                pos: 0,
                text: "2/3.5".to_string(),
            },
            vec![
                "byte 0",
                "\"2/3.5\"",
                "parts are integers",
                "write the decimal",
            ],
        ),
        (
            ParseError::UnexpectedToken {
                pos: 2,
                found: ")".to_string(),
                expected: "an operand",
            },
            vec!["byte 2", "an operand"],
        ),
        (
            ParseError::TrailingInput {
                pos: 8,
                found: "mm".to_string(),
            },
            vec!["byte 8", "complete expression"],
        ),
        (
            ParseError::MalformedNumber {
                pos: 0,
                text: "1e".to_string(),
            },
            vec!["byte 0", "malformed"],
        ),
        (
            ParseError::IntegerOverflow {
                pos: 0,
                text: "9223372036854775808".to_string(),
            },
            vec!["byte 0", "counts are exact"],
        ),
        (
            ParseError::UnknownUnit {
                pos: 4,
                symbol: "furlong".to_string(),
            },
            vec!["byte 4", "unit table is closed"],
        ),
        (
            ParseError::UnknownFunction {
                pos: 0,
                name: "tanh".to_string(),
            },
            vec!["byte 0", "not a function"],
        ),
        (
            ParseError::WrongArity {
                pos: 0,
                name: "atan2",
                expected: 2,
                found: 1,
            },
            vec!["byte 0", "atan2", "2 argument", "with 1"],
        ),
        (
            ParseError::UnknownSizeLength {
                pos: 5,
                word: "lead".to_string(),
            },
            vec!["byte 5", "lead", "a diameter and a pitch"],
        ),
        (
            ParseError::NoNumber {
                pos: 4,
                name: VarName::new("screw").expect("a name"),
                kind: editor_core::VarKind::ThreadSize,
            },
            vec!["byte 4", "a thread's size", "screw.diameter or screw.pitch"],
        ),
        (
            ParseError::UnknownParam {
                pos: 0,
                name: "width".to_string(),
            },
            vec!["byte 0", "not a parameter"],
        ),
        // The text door forwards the smart constructor's own refusal
        // and adds only the position, so the dimension checker's words
        // are what a reader sees.
        (
            ParseError::Dimension {
                pos: 6,
                error: DimensionError::MulNeedsScalar {
                    left: Dimension::Length,
                    right: Dimension::Length,
                },
            },
            vec!["byte 6", "needs a scalar operand", "length x length"],
        ),
    ];
    assert_f6_every_variant(&cases, &PARSE_ERROR, &[]);
}

test_utils::f6_variants! {
    /// `VarNameReason`'s census — see [`NODE_PICK_ERROR`]. The
    /// lexer's finding inside `VarNameFault`, which is what
    /// `VarName::new` refuses with.
    const PARAM_NAME_REASON: VarNameReason = [
        Blank,
        OutsideAlphabet,
        NotAnIdentifier,
        NotOneToken,
        Padded,
        Keyword,
    ];
}

#[test]
fn param_name_reason_display_names_its_content_not_its_struct() {
    let cases = [
        (VarNameReason::Blank, vec!["blank", "one identifier"]),
        (
            VarNameReason::OutsideAlphabet { pos: 5, ch: '#' },
            vec!["byte 5", "'#'", "outside the expression alphabet"],
        ),
        (
            VarNameReason::NotAnIdentifier {
                pos: 0,
                found: "1".to_string(),
            },
            vec!["byte 0", "\"1\"", "not an identifier"],
        ),
        (
            VarNameReason::NotOneToken {
                pos: 1,
                found: "+".to_string(),
            },
            vec!["byte 1", "\"+\"", "after the identifier"],
        ),
        (VarNameReason::Padded, vec!["padded", "whitespace"]),
        (VarNameReason::Keyword, vec!["keyword", "reads as itself"]),
    ];
    assert_f6_every_variant(&cases, &PARAM_NAME_REASON, &[]);
    // The wrapper frames the reason after the quoted text, and quotes
    // for the parse door's reason: these are bytes an author typed.
    let shown = editor_core::VarNameFault {
        offered: " width ".to_string(),
        reason: VarNameReason::Padded,
    }
    .to_string();
    assert_f6(
        &shown,
        &["parameter name \" width \" is padded"],
        &["Padded"],
    );
}

/// Every rendering of a [`Dimension`] a user can reach, in one place.
///
/// A dimension is a quantity KIND — what a value measures — not an
/// address, so refusal prose says the common noun and never the
/// variant identifier; `Dimension`'s `Display` is the one home of that
/// rule and `with_article` supplies the article the value decides
/// ("an angle", not "a angle"). Each row forbids the identifiers that
/// would appear if the arm went back to `Debug`, so a reverted arm
/// fails here rather than passing on a sentence that still reads
/// almost right.
#[test]
fn a_dimension_reaches_refusal_prose_as_a_word_not_as_its_variant() {
    let name = VarName::from_static("width");
    let dump_words = dimension_dump_words();
    let dumps = as_strs(&dump_words);

    // The edit door.
    assert_f6(
        &EditError::SlotDimensionMismatch {
            slot: SlotId::Radius,
            expected: editor_core::SlotKind::Is(editor_core::VarKind::Length),
            found: Dimension::Angle,
            read: profile::ReadAs::Loops,
        },
        &["needs a length expression", "got an angle"],
        &dumps,
    );
    assert_f6(
        &EditError::PayloadVarKind {
            var: editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), Some(name.clone())),
            node: held(3, "Measure"),
            declared: editor_core::VarKind::Length,
            referenced: Dimension::Count.into(),
        },
        &["is declared length", "reads it as count"],
        &dumps,
    );
    assert_f6(
        &EditError::AssertionDimension {
            node: held(5, "Assertion"),
            measured: Dimension::Length,
            bound: Dimension::Angle,
        },
        &["bounds a length with an angle", "bound it with a length"],
        &dumps,
    );
    assert_f6(
        &EditError::SlotVarKind {
            var: Box::new(editor_core::SpokenVar::new(
                editor_core::VarId::new(0, 7),
                Some(name.clone()),
            )),
            node: held(3, "Extrude"),
            slot: SlotId::Distance,
            found: editor_core::VarKind::Scalar,
            expected: editor_core::SlotKind::Is(editor_core::VarKind::Length),
        },
        &["is declared scalar", "reads it as length"],
        &dumps,
    );
    assert_f6(
        &EditError::VarValueKindMismatch {
            var: editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), Some(name.clone())),
            declared: Dimension::Length,
            offered: FreeValue::Count(2),
        },
        &["is declared length"],
        &dumps,
    );
    assert_f6(
        &EditError::VarCountHasNoDistribution {
            var: editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), Some(name.clone())),
        },
        &["is a count", "structural parameter", "no distribution"],
        &dumps,
    );

    // The construction-time dimension checker.
    assert_f6(
        &DimensionError::Mismatch {
            op: "+",
            left: Dimension::Length,
            right: Dimension::Angle,
        },
        &["to length and angle"],
        &dumps,
    );
    assert_f6(
        &DimensionError::MulNeedsScalar {
            left: Dimension::Length,
            right: Dimension::Length,
        },
        &["needs a scalar operand", "length x length"],
        &dumps,
    );
    assert_f6(
        &DimensionError::DivNeedsScalarDivisor {
            left: Dimension::Length,
            right: Dimension::Length,
        },
        &["needs a scalar divisor", "length / length"],
        &dumps,
    );
    assert_f6(
        &DimensionError::TrigNeedsAngle {
            op: "sin",
            found: Dimension::Count,
        },
        &["needs an angle operand", "got a count"],
        &dumps,
    );
    assert_f6(
        &DimensionError::NotCount {
            found: Dimension::Scalar,
        },
        &["a count operand is required", "got a scalar"],
        &dumps,
    );
    assert_f6(
        &DimensionError::DisplayUnitMismatch {
            unit: Dimension::Length,
            literal: Dimension::Angle,
        },
        &["measures length", "literal is angle"],
        &dumps,
    );
    assert_f6(
        &DimensionError::ConstantOutOfRange {
            text: "1e-20".to_string(),
        },
        &["the constant 1e-20 is out of range", "at most 2^53"],
        &dumps,
    );
    assert_f6(
        &DimensionError::RatioNotReduced { num: 2, den: 4 },
        &["the constant 2/4 is not in lowest terms"],
        &dumps,
    );

    // The evaluator.
    assert_f6(
        &EvalError::VarKindMismatch {
            var: editor_core::VarId::new(0, 7),
            bound: Dimension::Angle,
            read: Dimension::Length,
        },
        &["read as length", "bound as angle"],
        &dumps,
    );
    assert_f6(
        &EvalError::ContinuousExprInCountEval {
            found: Dimension::Length,
        },
        &["a length expression does not evaluate as a count"],
        &dumps,
    );
    assert_f6(
        &EvalError::Unlowered(editor_core::LowerFault::Quantity {
            dim: Dimension::Length,
        }),
        &[
            "a written length is a variable the edit door mints",
            "only a document's edit door resolves it",
        ],
        &dumps,
    );
    assert_f6(
        &NodeErrorKind::AssertionDimension {
            measured: Dimension::Length,
            bound: Dimension::Angle,
        },
        &["bound is an angle", "constrains is a length"],
        &dumps,
    );

    assert_f6(
        &SnapshotError::AssertionBound {
            node: held(5, "Assertion"),
            measured: Dimension::Length,
            bound: Dimension::Angle,
        },
        &["bounds a length value with an angle expression"],
        &dumps,
    );
    assert_f6(
        &SnapshotError::ObservedRead {
            node: held(5, "Extrude"),
            slot: editor_core::SlotId::Distance,
            var: editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), None),
        },
        &[
            "slot distance reads",
            "a measured value, which only an assertion reads",
        ],
        &dumps,
    );
}

test_utils::f6_variants! {
    /// `SnapshotError`'s census — see [`NODE_PICK_ERROR`]. This is the
    /// load door's whole persisted-refusal vocabulary, so a new
    /// invariant that earns an arm earns a rendered case with it.
    const SNAPSHOT_ERROR: SnapshotError = [
        NodeNotMinted,
        ImportFileId,
        OperandUnminted,
        PlacementReadsNoSource,
        SourceReadKind,
        SourceReadRank,
        SlotVarKind,
        SelectionShape,
        SelectionBody,
        PoseShape,
        LineShape,
        AxisLine,
        ReadCycle,
        WitnessSite,
        WitnessOnMissingNode,
        LabelOnMissingNode,
        VarKind,
        OutputSignature,
        VarNotMinted,
        NameOnMissingVar,
        IndexSeat,
        VarNameTwice,
        TextIds,
        ReaderOfUnmintedVar,
        SlotVarKind,
        PayloadVarKind,
        AnonymousVarUnread,
        SharedVarNeedsName,
        ThreadsUnnamed,
        DefinitionReadsUnmintedVar,
        DefinitionVarKind,
        DefinitionCycle,
        DefinitionTooLarge,
        EpsilonInvalid,
        ProductRead,
        PickPath,
        ConstraintNotMinted,
        MateRefused,
        InputList,
        LoftShape,
        AssertionBound,
        ObservedRead,
        MetadataUnversioned,
        StepIds,
        SectionIds,
        StrutIds,
        MintLogOrder,
        NameReadNotMinted,
        AppearanceReadNotABody,
        NameStepNotMinted,
        NameFileNotMinted,
    ];
}

/// A node refusal that names a slot names it through [`SlotId::label`],
/// never its `Debug`: a profile slot is a struct variant, and its braces
/// are what the binding's prose predicate refuses — so a dumped slot
/// would panic the binding at the arm meant to refuse gracefully.
#[test]
fn a_node_refusal_names_its_slot_by_its_label() {
    let slot = SlotId::Profile {
        loop_: 0,
        step: 2,
        arg: StepArg::CenterX,
    };
    let dumps = ["Profile", "CenterX", "loop_", "{", "}"];
    assert_f6(
        &NodeErrorKind::Expr {
            slot,
            source: EvalError::ContinuousExprInCountEval {
                found: Dimension::Length,
            },
        },
        &["the expression at slot loop 0 step 2 · centre x failed"],
        &dumps,
    );
    assert_f6(
        &NodeErrorKind::MissingSlot { slot },
        &["expected its loop 0 step 2 · centre x input"],
        &dumps,
    );
}

/// Every arm of the persistence door's snapshot vocabulary states what
/// is wrong with the document and where, and none of them reads as the
/// `Debug` dump.
///
/// The payload-carrying arms forward their payload's own `Display`
/// (`InputFault`, `MetaVersionError`) rather than restating it — so
/// each case below asks for the payload's words, which is what proves
/// the forwarding happened.
#[test]
fn snapshot_error_display_names_its_content_not_its_struct() {
    // The node a document holds, labelled, and one it does not.
    let node = || {
        editor_core::test_support::spoken_labelled(
            RecipeNodeId::new(0, tagged(5)),
            "Extrude",
            editor_core::Label::new("base plate").expect("a label"),
        )
    };
    let absent = |n| SpokenNode::absent(RecipeNodeId::new(0, tagged(n)));
    let cases = [
        (
            SnapshotError::NodeNotMinted { id: node() },
            vec!["\"base plate\" (000000000005) is not in the document's mint log"],
        ),
        (
            SnapshotError::PlacementReadsNoSource {
                node: node(),
                read: editor_core::SpokenVar::new(editor_core::VarId::new(9, tagged(9)), None),
            },
            vec![
                "\"base plate\" (000000000005) reads #9:",
                "as its source directly",
                "through a source",
            ],
        ),
        (
            SnapshotError::SourceReadKind {
                var: editor_core::SpokenVar::new(editor_core::VarId::new(9, tagged(9)), None),
                found: editor_core::VarKind::Profile,
            },
            vec!["is a source reading a profile", "a source reads one body"],
        ),
        (
            SnapshotError::SourceReadRank {
                var: editor_core::SpokenVar::new(editor_core::VarId::new(9, tagged(9)), None),
                found: 1,
                rank: 2,
            },
            vec![
                "a member by 1 index, where its family has 2",
                "read at its family's rank",
            ],
        ),
        (
            SnapshotError::OperandUnminted {
                node: node(),
                slot: editor_core::OperandSlot::Target,
                var: editor_core::SpokenVar::new(editor_core::VarId::new(9, tagged(9)), None),
            },
            vec![
                "\"base plate\" (000000000005)'s target reads #9:",
                "mint log does not hold as a variable",
                "written before an operand was a read",
            ],
        ),
        (
            SnapshotError::SlotVarKind {
                node: node(),
                slot: editor_core::SlotId::Operand(editor_core::OperandSlot::Target),
                var: Box::new(editor_core::SpokenVar::new(
                    editor_core::VarId::new(9, tagged(9)),
                    None,
                )),
                found: editor_core::VarKind::Profile,
                expected: editor_core::SlotKind::Is(editor_core::VarKind::Body),
            },
            vec![
                "\"base plate\" (000000000005)'s target reads #9:",
                "which is a profile, where it takes a body",
            ],
        ),
        (
            SnapshotError::SelectionShape {
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), None),
                fault: editor_core::SelectionFault::Repeated { first: 0, again: 1 },
            },
            vec!["is not a selection a door writes", "name 1 repeats name 0"],
        ),
        (
            SnapshotError::SelectionBody {
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), None),
                fault: editor_core::SelectionBodyFault::Kind {
                    body: Box::new(editor_core::SpokenVar::new(
                        editor_core::VarId::new(0, 8),
                        None,
                    )),
                    found: editor_core::VarKind::Profile,
                },
            },
            vec!["selects in", "which is a profile, not a body"],
        ),
        (
            SnapshotError::PoseShape {
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), None),
                fault: editor_core::pose::PoseFault::DoubleFlip,
            },
            vec!["is not a pose a door writes", "flips a flip"],
        ),
        (
            SnapshotError::LineShape {
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), None),
                fault: editor_core::LineFault::Unminted {
                    step: editor_core::StepId::new(0, 8),
                },
            },
            vec!["is not a line of a profile a door writes", "mint log"],
        ),
        (
            SnapshotError::AxisLine {
                node: held(5, "Revolve"),
                fault: editor_core::LineFault::OtherCoordinates {
                    of: editor_core::RecipeNodeId::new(0, 6),
                },
            },
            vec![
                "Revolve 000000000005 cannot turn about its line",
                "which is drawn in other coordinates",
            ],
        ),
        (
            SnapshotError::ReadCycle { at: absent(9) },
            vec![
                "the nodes' reads close a loop through node 000000000009",
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
            ],
        ),
        (
            SnapshotError::WitnessSite { node: node() },
            vec![
                "a witness is attached to \"base plate\" (000000000005)",
                "bears no sketch",
            ],
        ),
        (
            SnapshotError::WitnessOnMissingNode { node: absent(5) },
            vec!["a witness is attached to node 000000000005", "not live"],
        ),
        (
            SnapshotError::LabelOnMissingNode { node: absent(5) },
            vec!["a label is attached to node 000000000005", "not live"],
        ),
        (
            SnapshotError::VarKind {
                var: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("width")),
                ),
                kind: editor_core::VarKind::Length,
                def: editor_core::VarKind::Angle,
            },
            vec![
                "width is stored as kind length",
                "definition is of kind angle",
            ],
        ),
        (
            SnapshotError::OutputSignature {
                node: editor_core::test_support::spoken(RecipeNodeId::new(0, tagged(5)), None),
                fault: Box::new(editor_core::OutputFault::NodeAbsent {
                    var: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(7)), None),
                }),
            },
            vec!["is stored as an output of node 000000000005", "not live"],
        ),
        (
            SnapshotError::OutputSignature {
                node: held(5, "Extrude"),
                fault: Box::new(editor_core::OutputFault::PortOutside {
                    var: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(7)), None),
                    port: 1,
                    ports: 1,
                }),
            },
            vec!["is stored as port 1 of", "whose signature has 1 port(s)"],
        ),
        (
            SnapshotError::OutputSignature {
                node: held(5, "Extrude"),
                fault: Box::new(editor_core::OutputFault::Kind {
                    var: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(7)), None),
                    port: "body",
                    stored: editor_core::VarKind::Length,
                    signature: editor_core::VarKind::Body,
                }),
            },
            vec![
                "is stored as a length",
                "the body port of",
                "defines a body",
                "the file was written when that operation had other ports",
                "Recourse: regenerate the file",
            ],
        ),
        (
            SnapshotError::OutputSignature {
                node: held(5, "Revolve"),
                fault: Box::new(editor_core::OutputFault::Twice {
                    port: "axis",
                    first: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(7)), None),
                    second: editor_core::SpokenVar::new(
                        editor_core::VarId::new(0, tagged(8)),
                        None,
                    ),
                }),
            },
            vec!["are both stored as the axis port of"],
        ),
        (
            SnapshotError::OutputSignature {
                node: held(5, "Split"),
                fault: Box::new(editor_core::OutputFault::Missing { port: "below" }),
            },
            vec!["defines a below port and no variable is stored for it"],
        ),
        (
            SnapshotError::VarNotMinted {
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(7)), None),
            },
            vec![
                "#0:0000000000070000 is not in the document's mint log",
                "never minted",
            ],
        ),
        (
            SnapshotError::AnonymousVarUnread {
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(7)), None),
            },
            vec![
                "#0:0000000000070000 has no name and nothing reads it",
                "one something reads",
            ],
        ),
        (
            SnapshotError::SharedVarNeedsName {
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(7)), None),
            },
            vec![
                "#0:0000000000070000 has no name and more than one reader",
                "regenerate the file",
            ],
        ),
        (
            SnapshotError::ThreadsUnnamed {
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(7)), None),
            },
            vec![
                "#0:0000000000070000 is a table of threads or a thread's size and has no name",
                "regenerate the file",
            ],
        ),
        (
            SnapshotError::DefinitionReadsUnmintedVar {
                var: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("h")),
                ),
                read: editor_core::VarId::new(0, tagged(8)),
            },
            vec![
                "the definition of h reads variable #0:0000000000080000",
                "never minted",
            ],
        ),
        (
            SnapshotError::DefinitionVarKind {
                var: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("h")),
                ),
                read: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(8)),
                    Some(VarName::from_static("w")),
                ),
                declared: editor_core::VarKind::Angle,
                referenced: Dimension::Length.into(),
            },
            vec!["w is declared angle but the definition of h reads it as length"],
        ),
        (
            SnapshotError::DefinitionCycle {
                var: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("w")),
                ),
                through: vec![
                    editor_core::SpokenVar::new(
                        editor_core::VarId::new(0, tagged(7)),
                        Some(VarName::from_static("w")),
                    ),
                    editor_core::SpokenVar::new(
                        editor_core::VarId::new(0, tagged(8)),
                        Some(VarName::from_static("h")),
                    ),
                ],
            },
            vec!["the definition of w reads w back, through w, then h, then w"],
        ),
        (
            SnapshotError::DefinitionTooLarge {
                var: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("h")),
                ),
                nodes: 4097,
            },
            vec![
                "h expands",
                "to 4097 expression nodes, past the bound of 4096",
            ],
        ),
        (
            SnapshotError::NameOnMissingVar {
                var: editor_core::VarId::new(0, tagged(7)),
                name: VarName::from_static("width"),
            },
            vec![
                "the name width is attached to variable #0:0000000000070000",
                "not live",
            ],
        ),
        (
            SnapshotError::IndexSeat {
                var: editor_core::VarId::new(0, tagged(7)),
                other: editor_core::VarId::new(0, tagged(8)),
                fault: editor_core::persist::IndexSeatFault::YieldIndex,
            },
            vec!["yields #0:0000000000080000, which is an index"],
        ),
        (
            SnapshotError::TextIds {
                var: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("part_number")),
                ),
                fault: editor_core::TextIdFault::Count {
                    characters: 3,
                    given: 2,
                },
            },
            vec![
                "part_number",
                "no text that an edit wrote",
                "3 characters and 2 identities",
            ],
        ),
        (
            SnapshotError::VarNameTwice {
                name: VarName::from_static("width"),
                a: editor_core::VarId::new(0, tagged(7)),
                b: editor_core::VarId::new(0, tagged(8)),
            },
            vec!["width is held by two variables (#0:0000000000070000) (#0:0000000000080000)"],
        ),
        (
            SnapshotError::ReaderOfUnmintedVar {
                node: node(),
                var: editor_core::VarId::new(0, tagged(7)),
            },
            vec![
                "\"base plate\" (000000000005) reads variable #0:0000000000070000",
                "never minted",
            ],
        ),
        (
            SnapshotError::SlotVarKind {
                node: node(),
                slot: SlotId::Distance,
                var: Box::new(editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("depth")),
                )),
                found: editor_core::VarKind::Angle,
                expected: editor_core::SlotKind::Is(editor_core::VarKind::Length),
            },
            vec!["depth", "as a length", "declared angle"],
        ),
        (
            SnapshotError::PayloadVarKind {
                node: held(5, "Measure"),
                var: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("depth")),
                ),
                declared: editor_core::VarKind::Angle,
                referenced: Dimension::Length.into(),
            },
            vec![
                // The NODE, which is this arm's whole reason for
                // existing beside the slot one: a payload expression
                // has no slot, so the node is the only address the
                // refusal can carry.
                "Measure 000000000005: its payload expression",
                "depth",
                "as a length",
                "declared angle",
            ],
        ),
        (
            SnapshotError::ProductRead {
                read: editor_core::VarId::new(0, 7),
                fault: editor_core::ProductReadFault::Unresolved,
            },
            vec!["the product slot reads", "it names no live variable"],
        ),
        (
            SnapshotError::PickPath {
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), None),
                at: Some(0),
            },
            vec!["picks no piece", "step 1 of its path names no one operand"],
        ),
        (
            SnapshotError::EpsilonInvalid {
                value: 0.0,
                k: geom_core::tolerance::DEFAULT_K,
            },
            vec!["recorded ε", "is not admissible", "at least 1.37e-12 m"],
        ),
        (
            SnapshotError::ConstraintNotMinted {
                node: held(5, "Place"),
                constraint: editor_core::ConstraintId(editor_core::MintId::new(
                    3,
                    0x3fa9_c1d2_a0b1_c3d4,
                )),
            },
            vec![
                "Place 000000000005's constraint #3 was minted as no \
                 constraint's id, or is held twice",
            ],
        ),
        (
            SnapshotError::MateRefused {
                node: held(5, "Place"),
                constraint: editor_core::ConstraintId(editor_core::MintId::new(
                    3,
                    0x3fa9_c1d2_a0b1_c3d4,
                )),
                fault: Box::new(editor_core::MateFault::KindsDiffer {
                    mate: editor_core::MateRef::new(
                        RecipeNodeId::new(0, tagged(5)),
                        editor_core::ConstraintId(editor_core::MintId::new(
                            3,
                            0x3fa9_c1d2_a0b1_c3d4,
                        )),
                    ),
                    on: editor_core::VarKind::Plane,
                    to: editor_core::VarKind::Frame,
                }),
            },
            vec![
                "Place 000000000005's constraint #3 is refused:",
                "equates an `on` pose of kind plane with a `to` pose of kind frame; a mate's two poses \
                 are of one kind",
            ],
        ),
        (
            SnapshotError::InputList {
                node: held(5, "Union"),
                fault: ListFault::IndexedFamily,
            },
            vec!["Union 000000000005: the family argument carries an index"],
        ),
        (
            SnapshotError::LoftShape {
                node: held(5, "Loft"),
                fault: editor_core::LoftFault::TooFewSections { have: 1 },
            },
            vec![
                "Loft 000000000005 is a loft through 1 section, and a loft passes through two or more",
            ],
        ),
        (
            SnapshotError::AssertionBound {
                node: held(5, "Assertion"),
                measured: Dimension::Length,
                bound: Dimension::Angle,
            },
            vec!["Assertion 000000000005 bounds a length value with an angle expression"],
        ),
        (
            SnapshotError::ObservedRead {
                node: held(5, "Extrude"),
                slot: editor_core::SlotId::Distance,
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), None),
            },
            vec!["Extrude 000000000005's slot distance reads"],
        ),
        (
            SnapshotError::MetadataUnversioned {
                name: editor_core::test_support::spoken_name(
                    StableName {
                        kind: EntityKind::Face,
                        node: RecipeNodeId::new(0, tagged(5)),
                        path: vec![editor_core::test_support::synthetic_cap(CapEnd::Start)],
                    },
                    node(),
                ),
                key: "swatch".to_string(),
                error: MetaVersionError::MissingVersion,
            },
            vec![
                "metadata \"swatch\" on the start cap of \"base plate\" (000000000005)",
                "\"v\" version field",
            ],
        ),
        (
            SnapshotError::StepIds {
                node: held(5, "Profile"),
                fault: StepIdFault::Repeated {
                    step: StepId::new(0, tagged(3)),
                },
            },
            vec![
                "Profile 000000000005's step ids",
                "the profile step 000000000003's id stands for two steps",
            ],
        ),
        (
            SnapshotError::SectionIds {
                node: held(5, "Loft"),
                fault: editor_core::SectionIdBreak::Repeated {
                    section: editor_core::SectionId::new(0, tagged(3)),
                },
            },
            vec![
                "Loft 000000000005 holds the loft section 000000000003",
                "as a second section in the document",
            ],
        ),
        (
            SnapshotError::StrutIds {
                node: held(5, "Loft"),
                fault: editor_core::StrutIdBreak::Repeated {
                    strut: editor_core::StrutId::new(0, tagged(3)),
                },
            },
            vec![
                "Loft 000000000005 holds the loft strut 000000000003",
                "as a second strut in the document",
            ],
        ),
        (
            SnapshotError::MintLogOrder {
                entry: editor_core::mint::Minted::Step(StepId::new(0, tagged(6))),
            },
            vec![
                "does not count up from one at step 000000000006",
                "which no mint writes",
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
            ],
        ),
        (
            SnapshotError::NameReadNotMinted {
                name: editor_core::test_support::spoken_name(
                    StableName {
                        kind: EntityKind::Face,
                        node: RecipeNodeId::new(0, tagged(5)),
                        path: vec![RoleSeg::From {
                            read: editor_core::VarId::new(0, tagged(9)),
                            of: StableName {
                                kind: EntityKind::Face,
                                node: RecipeNodeId::new(0, tagged(4)),
                                path: vec![editor_core::test_support::synthetic_cap(
                                    editor_core::CapEnd::End,
                                )],
                            }
                            .into(),
                        }],
                    },
                    node(),
                ),
                read: editor_core::VarId::new(0, tagged(9)),
            },
            vec![
                "carries the read",
                "mint log does not hold",
                "never minted it",
            ],
        ),
        (
            SnapshotError::ImportFileId {
                node: node(),
                fault: editor_core::FileIdBreak::Unminted,
            },
            vec![
                "carries no id",
                "every door that writes one mints it",
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
            ],
        ),
        (
            SnapshotError::ImportFileId {
                node: node(),
                fault: editor_core::FileIdBreak::NotMinted {
                    file: editor_core::FileId::new(0, tagged(8)),
                },
            },
            vec![
                "the imported file",
                "mint log does not hold as a file's",
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
            ],
        ),
        (
            SnapshotError::ImportFileId {
                node: node(),
                fault: editor_core::FileIdBreak::Repeated {
                    file: editor_core::FileId::new(0, tagged(8)),
                },
            },
            vec![
                "a second import's file",
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
            ],
        ),
        (
            SnapshotError::AppearanceReadNotABody {
                name: editor_core::test_support::spoken_name(
                    StableName {
                        kind: EntityKind::Face,
                        node: RecipeNodeId::new(0, tagged(5)),
                        path: vec![editor_core::test_support::synthetic_cap(
                            editor_core::CapEnd::End,
                        )],
                    },
                    node(),
                ),
                read: editor_core::VarId::new(0, tagged(9)),
            },
            vec![
                "an appearance entry on",
                "no output holding a body",
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
            ],
        ),
        (
            SnapshotError::NameStepNotMinted {
                name: editor_core::test_support::spoken_name(
                    StableName {
                        kind: EntityKind::Face,
                        node: RecipeNodeId::new(0, tagged(5)),
                        path: vec![RoleSeg::Lateral(
                            editor_core::ProfileEdgeRef::Piece {
                                step: StepId::new(0, tagged(8)),
                                role: editor_core::PieceRole::Leg,
                                member: Vec::new(),
                            }
                            .into(),
                        )],
                    },
                    node(),
                ),
                step: StepId::new(0, tagged(8)),
            },
            vec![
                "of \"base plate\" (000000000005) spells",
                "spells the profile step 000000000008",
                "mint log does not hold",
            ],
        ),
        (
            SnapshotError::NameFileNotMinted {
                name: editor_core::test_support::spoken_name(
                    StableName {
                        kind: EntityKind::Face,
                        node: RecipeNodeId::new(0, tagged(5)),
                        path: Vec::new(),
                    },
                    node(),
                ),
                file: editor_core::FileId::new(0, tagged(8)),
            },
            vec![
                "spells the imported file 000000000008",
                "mint log does not hold",
            ],
        ),
    ];
    assert_f6_every_variant(&cases, &SNAPSHOT_ERROR, &[]);
}

/// **The variable-read convention, measured in both halves** — the
/// names at each door, and the MAPPING of name to address.
///
/// The rule the two doors follow is stated once, on `EditError`'s own
/// enum doc; this row is its guard and states none of it again.
///
/// **Half one, the set.** The names are read back off `Debug`, the one
/// runtime value that carries them, and each door's are compared with
/// the `{address} x {fact}` product written as a product rather than as
/// a third list of names: the edit door refuses all three facts, the
/// load door the kind fact alone (a name leaf and an unminted reader
/// are refusals of a FILE, with walks of their own). A door that
/// re-mints a name of its own reds here, and so does a rename applied
/// at one door only.
///
/// **Half two, the mapping.** A set has no opinion about WHICH arm
/// carries which member, so half one alone survives swapping a slot arm
/// with its payload twin. Half two ties each name to its address
/// through the one place the address is externally visible, the
/// rendered sentence, which names a slot at a slot arm and says
/// "payload expression" at a payload arm, at both doors.
#[test]
fn the_two_doors_spell_the_var_read_refusals_the_same_way_and_each_reports_its_address() {
    /// The variant identifier a `Debug` dump opens with, up to the
    /// first byte that cannot be part of one, paired with what the arm
    /// renders. `Debug` carries the name and `Display` carries the
    /// address, and both halves below read this one pair.
    fn arm<T: core::fmt::Debug + core::fmt::Display>(value: &T) -> (String, String) {
        let variant = format!("{value:?}")
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        (variant, value.to_string())
    }

    let node = || held(5, "Extrude");
    let name = VarName::from_static("width");
    let var = || editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), Some(name.clone()));

    let edit_door: Vec<(String, String)> = vec![
        arm(&EditError::SlotUnknownVarName {
            name: name.clone(),
            node: node(),
            slot: SlotId::Radius,
        }),
        arm(&EditError::SlotVarKind {
            var: Box::new(var()),
            node: node(),
            slot: SlotId::Radius,
            found: editor_core::VarKind::Length,
            expected: editor_core::SlotKind::Is(editor_core::VarKind::Angle),
        }),
        arm(&EditError::SlotUnresolvedVar {
            var: var(),
            node: node(),
            slot: SlotId::Radius,
        }),
        arm(&EditError::PayloadUnknownVarName {
            name: name.clone(),
            node: node(),
        }),
        arm(&EditError::PayloadVarKind {
            var: var(),
            node: node(),
            declared: editor_core::VarKind::Length,
            referenced: Dimension::Angle.into(),
        }),
        arm(&EditError::PayloadUnresolvedVar {
            var: var(),
            node: node(),
        }),
    ];
    let load_door: Vec<(String, String)> = vec![
        arm(&SnapshotError::SlotVarKind {
            node: node(),
            slot: SlotId::Radius,
            var: Box::new(var()),
            found: editor_core::VarKind::Length,
            expected: editor_core::SlotKind::Is(editor_core::VarKind::Angle),
        }),
        arm(&SnapshotError::PayloadVarKind {
            node: node(),
            var: var(),
            declared: editor_core::VarKind::Length,
            referenced: Dimension::Angle.into(),
        }),
    ];

    let product = |facts: &[&'static str]| {
        let mut names: Vec<String> = ["Slot", "Payload"]
            .into_iter()
            .flat_map(|address| facts.iter().map(move |fact| format!("{address}{fact}")))
            .collect();
        names.sort();
        names
    };

    let names_of = |arms: &[(String, String)]| {
        let mut names: Vec<String> = arms.iter().map(|(variant, _)| variant.clone()).collect();
        names.sort();
        names
    };
    assert_eq!(
        names_of(&edit_door),
        product(&["UnknownVarName", "VarKind", "UnresolvedVar"]),
        "the edit door's variable-read refusals have left the address-then-fact convention"
    );
    assert_eq!(
        names_of(&load_door),
        product(&["VarKind"]),
        "the load door's variable-read refusals have left the address-then-fact convention"
    );

    for (door, arms) in [("edit", &edit_door), ("load", &load_door)] {
        for (variant, rendered) in arms {
            let says_slot = rendered.contains("slot ");
            let says_payload = rendered.contains("payload expression");
            if let Some(fact) = variant.strip_prefix("Slot") {
                assert!(
                    says_slot && !says_payload,
                    "the {door} door's {variant} claims a SLOT address (fact {fact}) but renders \
                     {rendered:?}"
                );
            } else if let Some(fact) = variant.strip_prefix("Payload") {
                assert!(
                    says_payload && !says_slot,
                    "the {door} door's {variant} claims a PAYLOAD address (fact {fact}) but \
                     renders {rendered:?}"
                );
            } else {
                panic!("{door} door: {variant} does not open with an address word");
            }
        }
    }
}

/// A predicate flip names the two signs as words and says what was
/// decided in words: `Sign` has a `Display`, and the predicate's name
/// is routing, kept to `Debug`.
#[test]
fn a_predicate_flip_names_its_signs_as_words() {
    let sign_debug: Vec<String> = all_signs().iter().map(|s| format!("{s:?}")).collect();
    let sign_words = as_strs(&sign_debug);
    assert_f6(
        &Diagnosis::PredicateFlip {
            predicate: editor_core::names::NameRead::OnMemberEdge.erased(),
            from: geom_core::predicate::Sign::Positive,
            to: geom_core::predicate::Sign::Negative,
        },
        &["the margin deciding a point's place along an edge flipped from positive to negative"],
        // Every `Sign`, not the two this row happens to construct: a
        // rendering that leaked `Zero` would be just as much a dump.
        // `PredicateFlip` is `Diagnosis`'s own identifier, and this row
        // renders that one arm.
        &[
            sign_words.as_slice(),
            &[
                "PredicateFlip",
                editor_core::names::NameRead::OnMemberEdge.key(),
            ],
        ]
        .concat(),
    );
    // A predicate with no words says so in the kernel's one phrase for
    // it, never by its name: tier 3's check 7, wordless on purpose
    // (`edit_refusal_recourse::WORDLESS` says why).
    let unnamed = Diagnosis::PredicateFlip {
        predicate: topo::AtRestRead::VolumeExact.erased(),
        from: geom_core::predicate::Sign::Zero,
        to: geom_core::predicate::Sign::Positive,
    }
    .to_string();
    assert!(
        unnamed.starts_with(&format!("the margin of {}", geom_core::UNNAMED_DECISION))
            && !unnamed.contains(topo::AtRestRead::VolumeExact.key()),
        "{unnamed}"
    );
}

/// The border delta names the walls in words through the stable
/// name's own `Display`, both directions, and says "no wall" where a
/// direction has none.
#[test]
fn a_border_delta_names_the_walls_that_moved() {
    let wall = |n| StableName {
        kind: EntityKind::Face,
        node: RecipeNodeId::new(0, tagged(n)),
        path: vec![editor_core::test_support::synthetic_cap(CapEnd::End)],
    };
    assert_f6(
        &Diagnosis::BorderDelta {
            node: RecipeNodeId::new(0, tagged(7)),
            gone: vec![wall(3), wall(4)],
            new: vec![],
        },
        &[
            "at node 000000000007",
            &format!("no longer borders {} and {}", wall(3), wall(4)),
            "borders no wall it did not",
        ],
        &["BorderDelta", "gone", "new"],
    );
    assert_f6(
        &Diagnosis::BorderDelta {
            node: RecipeNodeId::new(0, tagged(7)),
            gone: vec![],
            new: vec![wall(5)],
        },
        &[
            "no longer borders no wall",
            &format!("borders {} it did not", wall(5)),
        ],
        &["BorderDelta"],
    );
}

/// The group-size diagnosis states the group fact and nothing more:
/// how many entities the group the emitter divided the fragment's
/// parent into held and holds, the same sentence at every count, which
/// seams on the parent only one run spells — every cutter, each with
/// its role in words so two walls of one extrude read as two, or none
/// and why the tables cannot say — and no cause. Exact sentences, so a
/// clause that claims more cannot slip in.
#[test]
fn a_resized_group_states_the_group_fact_and_claims_no_flip() {
    use editor_core::{
        CapEnd, EntityKind, NameRef, ProfileEdgeRef, ProfileVertexRef, RoleSeg, StableName,
        resolve::GroupCutters,
    };
    let vertex = StableName {
        kind: EntityKind::Vertex,
        node: RecipeNodeId::new(0, tagged(5)),
        path: vec![RoleSeg::CapVertex(
            CapEnd::End,
            ProfileVertexRef::Piece {
                step: StepId::new(0, tagged(1)),
                role: editor_core::PieceRole::Leg,
                member: Vec::new(),
            },
        )],
    };
    let wall = |step| StableName {
        kind: EntityKind::Face,
        node: RecipeNodeId::new(0, tagged(6)),
        path: vec![RoleSeg::Lateral(
            ProfileEdgeRef::Piece {
                step: StepId::new(0, tagged(step)),
                role: editor_core::PieceRole::Leg,
                member: Vec::new(),
            }
            .into(),
        )],
    };
    // A union member's wall, as a union's seams spell it.
    let member_wall = StableName {
        kind: EntityKind::Face,
        node: RecipeNodeId::new(0, tagged(8)),
        path: vec![RoleSeg::From {
            read: editor_core::VarId::new(0, tagged(7)),
            of: NameRef::new(wall(2)),
        }],
    };
    let cases = [
        (
            GroupCutters::Read {
                gone: vec![vertex.clone()],
                new: vec![],
            },
            "the parent's seams with the end cap vertex over the start of the profile \
             step 000000000001 of node 000000000005 are gone",
        ),
        (
            GroupCutters::Read {
                gone: vec![],
                new: vec![member_wall],
            },
            // By tag the carry says the read the member's wall came in
            // through and the node that carried it; what that node made
            // of it is the document's to say.
            "the parent has new seams with the side wall over the profile step \
             000000000002 of node 000000000006, through read 000000000007 at node \
             000000000008",
        ),
        (
            GroupCutters::Read {
                gone: vec![wall(1), wall(3)],
                new: vec![wall(0)],
            },
            "the parent's seams with 2 cutters (the side wall over the profile step \
             000000000001 of node 000000000006; the side wall over the profile step \
             000000000003 of node 000000000006) are gone, and the parent has new seams with the \
             side wall over the profile step 000000000000 of node 000000000006",
        ),
        (
            GroupCutters::Read {
                gone: vec![],
                new: vec![],
            },
            "the parent's seams name the same cutters in both runs",
        ),
        (
            GroupCutters::NotSeamBounded,
            "which cutter changed is not on record, because this group is not bounded by \
             seams on one parent name",
        ),
        (
            GroupCutters::TiedParents,
            "which cutter changed is not on record, because tied parents share the name \
             the seams are spelled on",
        ),
        (
            GroupCutters::NoSeamOnRecord,
            "which cutter changed is not on record, because the last-good run spells no \
             seam on the parent",
        ),
        (
            GroupCutters::SeamUnread,
            "which cutter changed is not on record, because a seam on the parent is \
             spelled in a shape this reading does not follow",
        ),
    ];
    for (was, now) in [(2, 1), (3, 0), (2, 3)] {
        for (cutters, clause) in &cases {
            let d = Diagnosis::GroupResized {
                node: RecipeNodeId::new(0, tagged(8)),
                was,
                now,
                cutters: cutters.clone(),
            };
            assert_eq!(
                d.to_string(),
                format!(
                    "at node 000000000008, the group this fragment's parent was divided into held \
                     {was} entities in the last-good run and holds {now} now; {clause}; and \
                     no verdict flip was found that explains the change"
                )
            );
            assert_f6(
                &d,
                &[],
                &[
                    "GroupResized",
                    "GroupCutters",
                    "Read",
                    "NotSeamBounded",
                    "TiedParents",
                    "NoSeamOnRecord",
                    "SeamUnread",
                    "CapVertex",
                    "Lateral",
                    "FromMember",
                    "ProfileEdgeRef",
                    "loop_index",
                ],
            );
        }
    }
}

/// **A parting says where in words and claims no cause**: the site is
/// said by what it asks, a query's search or a test's question, and
/// its static name and the step ride `Debug`, as a predicate's name
/// does.
#[test]
fn a_parting_says_where_and_claims_no_cause() {
    use geom_core::k_stats::{QuerySite, TestSite};
    let node = RecipeNodeId::new(0, tagged(8));
    let rows = [
        (
            Diagnosis::Parted {
                node,
                site: QuerySite::new("bool_glue_pairs", "the faces whose boxes meet a face's")
                    .site(),
                step: 19,
            },
            "at node 000000000008, the two runs part where the search for the faces whose \
             boxes meet a face's found other candidates, before any verdict flipped; which \
             change made it do so is not on record",
            "bool_glue_pairs",
        ),
        (
            Diagnosis::Parted {
                node,
                site: TestSite::new(
                    "blend_reach_cell_clear",
                    "a metered cell reads surely clear",
                )
                .site(),
                step: 19,
            },
            "at node 000000000008, the two runs part where the test whether a metered cell \
             reads surely clear answered otherwise, before any verdict flipped; which change \
             made it do so is not on record",
            "blend_reach_cell_clear",
        ),
    ];
    for (d, want, name) in rows {
        assert_eq!(d.to_string(), want);
        assert_f6(&d, &[], &["Parted", name, "19"]);
    }
}

/// The two scopes of the with-history lanes say which one answered,
/// in exact sentences: a path arm claims the name's derivation path,
/// and the upstream arm claims only that its node feeds the minting
/// node without being on the path. Exact, so a scope cannot quietly
/// claim the other's relation.
#[test]
fn the_path_and_upstream_scopes_state_which_one_answered() {
    use editor_core::{resolve::RecipeEditRef, resolve::UpstreamCause};
    use geom_core::predicate::Sign;
    let count = SlotId::VDegree.label(profile::ReadAs::Loops);
    let path = [
        (
            Diagnosis::PredicateFlip {
                predicate: topo::SolidPointRead::OnPlane.erased(),
                from: Sign::Negative,
                to: Sign::Positive,
            },
            "the margin deciding which side of a face's plane a point lies on flipped from \
             negative to positive on the name's derivation path"
                .to_owned(),
        ),
        (
            Diagnosis::StructuralParam {
                node: RecipeNodeId::new(0, tagged(9)),
                param: SlotId::VDegree,
            },
            format!("a count changed on the derivation path: slot {count} of node 000000000009"),
        ),
        (
            Diagnosis::IndexCount {
                node: RecipeNodeId::new(0, tagged(9)),
                index: editor_core::VarId::new(0, tagged(2)),
            },
            "the count of read 000000000002, an index node 000000000009 on the derivation path \
             is repeated over, changed"
                .to_owned(),
        ),
        (
            Diagnosis::RecipeEdit {
                edit: RecipeEditRef::NodeDeleted {
                    node: RecipeNodeId::new(0, tagged(4)),
                },
            },
            "the recorded reference disagrees with the recipe as it stands on the derivation \
             path (node 000000000004 was deleted)"
                .to_owned(),
        ),
    ];
    let upstream = |cause| Diagnosis::Upstream {
        node: RecipeNodeId::new(0, tagged(11)),
        cause,
    };
    let tail =
        ", upstream of node 00000000000b, which decided the name, but not on its derivation path";
    let up = [
        (
            upstream(UpstreamCause::PredicateFlip {
                predicate: topo::SolidPointRead::OnPlane.erased(),
                at: RecipeNodeId::new(0, tagged(10)),
                from: Sign::Negative,
                to: Sign::Positive,
            }),
            format!(
                "the margin deciding which side of a face's plane a point lies on flipped from \
                 negative to positive at node 00000000000a{tail}"
            ),
        ),
        (
            upstream(UpstreamCause::StructuralParam {
                node: RecipeNodeId::new(0, tagged(10)),
                param: SlotId::VDegree,
            }),
            format!("a count changed: slot {count} of node 00000000000a{tail}"),
        ),
        (
            upstream(UpstreamCause::IndexCount {
                node: RecipeNodeId::new(0, tagged(10)),
                index: editor_core::VarId::new(0, tagged(2)),
            }),
            format!(
                "the count of read 000000000002, an index node 00000000000a is repeated over, changed{tail}"
            ),
        ),
        (
            upstream(UpstreamCause::RecipeEdit {
                edit: RecipeEditRef::NodeDeleted {
                    node: RecipeNodeId::new(0, tagged(4)),
                },
            }),
            format!("the recipe changed (node 000000000004 was deleted){tail}"),
        ),
    ];
    for (d, want) in path.into_iter().chain(up) {
        assert_eq!(d.to_string(), want);
        assert_f6(
            &d,
            &[],
            &[
                "Upstream",
                "UpstreamCause",
                "PredicateFlip",
                "StructuralParam",
                "IndexCount",
                "RecipeEdit",
            ],
        );
    }
}

/// An entity kind carries the article that agrees with it, because the
/// value decides which one is correct: three of the four kinds take
/// "a" and `Edge` takes "an", so a sentence that hard-codes one is
/// wrong for every edge-kind refusal it can reach.
///
/// [`editor_core::NotAFaceName`] — what the mate head's one
/// constructor answers — is RAISED with an edge wherever a boundary
/// turns data into a head, so its article is live. (A name in words is
/// article-led by its role, so a sentence forwarding one supplies none.)
#[test]
fn an_entity_kind_carries_the_article_that_agrees_with_it() {
    let edge_name = StableName {
        kind: EntityKind::Edge,
        node: RecipeNodeId::new(0, tagged(7)),
        path: vec![editor_core::test_support::synthetic_cap(CapEnd::End)],
    };

    let shown = editor_core::FaceName::new(edge_name.clone())
        .expect_err("an edge is not a face name")
        .to_string();
    assert!(
        shown.contains("an edge"),
        "an edge-kind head refusal reads as \"a edge\": {shown:?}"
    );
    let shown = editor_core::FaceName::new(StableName {
        kind: EntityKind::Vertex,
        node: edge_name.node,
        path: edge_name.path.clone(),
    })
    .expect_err("a vertex is not a face name")
    .to_string();
    assert!(
        shown.contains("a vertex"),
        "the consonant kinds must keep \"a\": {shown:?}"
    );
}

/// **An overconstraint names each constraint and what the bundle
/// leaves** (FORK-S3O): one constraint as "constraint", several as
/// "each of constraints", and the freedoms left in words, ending on
/// [`editor_core::OVERCONSTRAINED_RECOURSE`].
#[test]
fn an_overconstraint_names_each_constraint_and_what_the_bundle_leaves() {
    let placement = RecipeNodeId::new(0, tagged(6));
    let id = |k: u64| mref(k).id;
    let one = MateFault::Overconstrained {
        placement,
        constraints: vec![id(3)],
        finer: None,
        free: 0,
    };
    assert_f6(
        &one,
        &[
            "fixes an equation the rest of its bundle already fixes",
            "the bundle pins its copy",
            editor_core::OVERCONSTRAINED_RECOURSE,
        ],
        &["Overconstrained"],
    );
    let two = MateFault::Overconstrained {
        placement,
        constraints: vec![id(3), id(5)],
        finer: None,
        free: 1,
    };
    let shown = two.to_string();
    for want in [
        "each of constraints",
        "the bundle leaves its copy one freedom",
    ] {
        assert!(shown.contains(want), "{shown:?} is missing {want:?}");
    }
    let shown = MateFault::Overconstrained {
        placement,
        constraints: vec![id(3), id(5)],
        finer: None,
        free: 3,
    }
    .to_string();
    assert!(shown.contains("leaves its copy 3 freedoms"), "{shown:?}");

    // The one mate that says both is named first, by what each side reads.
    use editor_core::VarKind as K;
    for (kind, order, wants) in [
        (
            K::Pivot,
            [(id(5), K::Axis), (id(3), K::Plane)],
            [
                "write one pivot mate in their place",
                "'s axis cut by constraint",
                "'s sense",
            ],
        ),
        (
            K::Frame,
            [(id(3), K::Axis), (id(5), K::Point)],
            [
                "where the point is off the axis",
                "the frame through constraint",
                "flipped where",
            ],
        ),
    ] {
        let shown = MateFault::Overconstrained {
            placement,
            constraints: vec![id(3), id(5)],
            finer: Some(editor_core::mate::FinerOrder {
                kind,
                order: order.to_vec(),
            }),
            free: 0,
        }
        .to_string();
        let ends = format!("; or {}", editor_core::OVERCONSTRAINED_RECOURSE);
        for want in wants.into_iter().chain([ends.as_str()]) {
            assert!(shown.contains(want), "{shown:?} is missing {want:?}");
        }
    }
}

/// **A lever refusal names the instance and says why its part's reach
/// is not in hand**, one sentence per arm — the resolver's own voice
/// for a part that does not resolve, the face and its kind for one
/// that cannot be bounded, the face for a malformed body, and the
/// plain fact for a faceless body, a non-finite reach, and a member
/// that stands on no instance.
#[test]
fn a_lever_refusal_names_the_instance_and_why() {
    let instance = RecipeNodeId::new(0, tagged(7));
    let part = DocRef {
        id: DocumentId::derive("display-contract-lever"),
        pin: editor_core::content_pin(
            &editor_core::ProfileDoc::empty(
                DocumentId::derive("display-contract-lever"),
                geom_core::Tol::witness(),
            ),
            geom_core::Tol::witness(),
        )
        .unwrap(),
    };
    let mut body = topo::Body::<f64>::new();
    let face = body
        .mvfs(
            geom_core::Point3::new(0.0, 0.0, 0.0),
            geom_brep::FaceSense::ALONG,
        )
        .unwrap()
        .face;
    let reach = |refusal| LeverRefusal::Reach {
        instance,
        part,
        refusal,
    };
    assert_f6(
        &reach(ReachRefusal::PartUnresolved {
            fault: PartFault::NoResolver,
        }),
        &["instance 000000000007", "no part resolver"],
        &["PartUnresolved", "NoResolver"],
    );
    assert_f6(
        &reach(ReachRefusal::FaceUnbounded {
            face,
            kind: SurfaceKind::Nurbs,
        }),
        &["instance 000000000007", "nurbs face", "cannot be bounded"],
        &["FaceUnbounded", "Nurbs"],
    );
    assert_f6(
        &reach(ReachRefusal::FacePending { face }),
        &["instance 000000000007", "no surface yet", "Recourse"],
        &["FacePending"],
    );
    assert_f6(
        &reach(ReachRefusal::MalformedBody { face }),
        &["instance 000000000007", "not well formed"],
        &["MalformedBody"],
    );
    assert_f6(
        &reach(ReachRefusal::NoExtent),
        &["instance 000000000007", "no faces"],
        &["NoExtent"],
    );
    assert_f6(
        &reach(ReachRefusal::NoFiniteBound),
        &["instance 000000000007", "non-finite"],
        &["NoFiniteBound"],
    );
    assert_f6(
        &LeverRefusal::Shape {
            shape: instance,
            refusal: ReachRefusal::NoExtent,
        },
        &["the body node 000000000007 copies", "no faces"],
        &["Shape", "NoExtent"],
    );
    assert_f6(
        &LeverRefusal::OutOfRange {
            parts: 2.0,
            datum: f64::INFINITY,
        },
        &[
            "2 m of its parts' reach",
            "a length of its datum that is not finite",
            "too long",
            geom_core::RANGE_RECOURSE,
        ],
        &["OutOfRange"],
    );
    let said = LeverRefusal::OutOfRange {
        parts: 2.0,
        datum: f64::INFINITY,
    }
    .to_string();
    assert!(
        !said.contains("inf"),
        "a length that is not finite has no metre figure: {said}"
    );
}

test_utils::f6_variants! {
    /// `NamingError`'s census: one ident per variant, feeding both the
    /// wildcard-free `match` rustc checks and the identifier roster the
    /// weld compares against the rendered cases.
    ///
    /// This enum's sentences are checked in its own crate
    /// (`names::emit`'s `display_tests`), which is where the framing a
    /// variant must open with lives. What that suite cannot do is
    /// notice a variant with no sample at all: its coverage check
    /// compares sampled indices against `0..rows.len()`, which a
    /// variant APPENDED past the end satisfies — measured, by adding a
    /// probe variant and watching it stay green. This census is what
    /// closes that.
    pub(crate) const NAMING_ERROR: NamingError = [
        Duplicate,
        EntityNamed,
        KindMismatch,
        ShortTie,
        Unnamed,
        MissingUpstream,
        Emission,
        SplitLineage,
        Settle,
        UnsupportedSeamVertex,
        SeamVertexPartners,
        SharedRim,
        ChordOffRim,
        MemberEdgeTied,
        CarrierUnplaced,
        PartnerUnread,
        UnsupportedCrossingSenses,
        UnsupportedSeamSides,
        UnsupportedJoin,
        UnsupportedUnionName,
        HoldingsUnread,
        LostRegionsUnread,
        WayInZeroBand,
        BandVerdictsDisagree,
        Band,
        Escalated,
        PastWidth,
    ];
}

/// Two distinct keys of each kind, out of ONE real arena — slotmap keys
/// have no hand constructor, and two bodies hand out the same index
/// twice. Nothing below depends on their values.
fn keys() -> (topo::EdgeKey, topo::FaceKey, topo::VertexKey) {
    let mut body = topo::Body::<f64>::new();
    let born = body
        .mvfs(
            geom_core::Point3::new(0.0, 0.0, 0.0),
            geom_brep::FaceSense::ALONG,
        )
        .expect("mvfs births a solid, shell, face and lone vertex");
    let edge = body
        .mev_line(
            topo::construction::MevSite::Lone {
                r#loop: born.r#loop,
            },
            geom_core::Point3::new(1.0, 0.0, 0.0),
            geom_core::Tol::witness(),
        )
        .expect("mev_line adds an edge")
        .edge;
    (edge, born.face, born.vertex)
}

/// **An entity offered a second name refuses as that, through the
/// public seating doors**, carrying the name it already holds, and
/// renders it as the kernel defect it is.
#[test]
fn a_second_name_on_one_entity_refuses_as_entity_named() {
    use editor_core::{EntityNamed, NameTable, SeatingRefusal, names::EntityKey, names::EntityRef};
    let (_, face, _) = keys();
    let cap = |end| StableName {
        kind: EntityKind::Face,
        node: RecipeNodeId::new(0, tagged(7)),
        path: vec![editor_core::test_support::synthetic_cap(end)],
    };
    let ent = EntityRef {
        body: 0,
        key: EntityKey::Face(face),
    };
    let mut table = NameTable::new();
    table.insert(cap(CapEnd::Start), ent).expect("a fresh row");
    let refused = table
        .insert(cap(CapEnd::End), ent)
        .expect_err("the face already holds a name");
    assert_eq!(
        refused,
        SeatingRefusal::EntityNamed(EntityNamed {
            name: Box::new(cap(CapEnd::End)),
            held: Box::new(cap(CapEnd::Start)),
        }),
        "`insert` reports the name the face holds"
    );
    let shown = NamingError::from(refused).to_string();
    for wanted in [
        "kernel bug",
        "the end cap",
        "the start cap",
        "already names",
    ] {
        assert!(
            shown.contains(wanted),
            "rendered without {wanted:?}: {shown}"
        );
    }
    let twice = NameTable::new()
        .insert_tied(cap(CapEnd::End), vec![ent, ent])
        .expect_err("one face offered twice");
    assert_eq!(
        twice,
        SeatingRefusal::EntityNamed(EntityNamed {
            name: Box::new(cap(CapEnd::End)),
            held: Box::new(cap(CapEnd::End)),
        }),
        "`insert_tied` refuses one face offered twice as the name it is offered"
    );
    let shown = NamingError::from(twice).to_string();
    assert!(
        shown.contains("the end cap") && shown.contains("offered the same face twice"),
        "the list's repeat is the fact it states: {shown}"
    );
    assert!(
        !shown.contains("already names"),
        "a face offered twice is not said to hold a name already: {shown}"
    );
}

/// **Every `NamingError` renders its subject, and no variant escapes
/// the census.**
///
/// The emitter's refusals are the one route by which a naming failure
/// reaches a human (Python's typed exception text is exactly this
/// string), and this crate's own `display_tests` check what each
/// SENTENCE says — which framing it opens with, that it leaks no braced
/// payload, that it carries its subject. What they cannot check is that
/// every variant has a sample at all. This does, and the two live
/// together rather than one replacing the other.
#[test]
fn naming_error_display_names_its_content_not_its_struct() {
    let (edge, face, vertex) = keys();
    let cases = [
        (
            NamingError::Duplicate {
                name: Box::new(StableName {
                    kind: EntityKind::Face,
                    node: RecipeNodeId::new(0, tagged(7)),
                    path: vec![editor_core::test_support::synthetic_cap(CapEnd::End)],
                }),
            },
            vec!["minted twice"],
        ),
        (
            NamingError::EntityNamed {
                name: Box::new(StableName {
                    kind: EntityKind::Face,
                    node: RecipeNodeId::new(0, tagged(7)),
                    path: vec![editor_core::test_support::synthetic_cap(CapEnd::End)],
                }),
                held: Box::new(StableName {
                    kind: EntityKind::Face,
                    node: RecipeNodeId::new(0, tagged(7)),
                    path: vec![editor_core::test_support::synthetic_cap(CapEnd::Start)],
                }),
            },
            vec!["seated on a face", "already names"],
        ),
        (
            NamingError::KindMismatch {
                name: Box::new(StableName {
                    kind: EntityKind::Face,
                    node: RecipeNodeId::new(0, tagged(7)),
                    path: vec![editor_core::test_support::synthetic_cap(CapEnd::End)],
                }),
                found: EntityKind::Vertex,
            },
            vec!["names a face", "seated on a vertex"],
        ),
        (
            NamingError::ShortTie {
                name: Box::new(StableName {
                    kind: EntityKind::Face,
                    node: RecipeNodeId::new(0, tagged(7)),
                    path: vec![editor_core::test_support::synthetic_cap(CapEnd::End)],
                }),
                candidates: 0,
            },
            vec!["a tie of no candidates"],
        ),
        (
            NamingError::Unnamed {
                kind: EntityKind::Edge,
                body: 3,
            },
            vec!["edge", "output body 3", "unnamed"],
        ),
        (
            NamingError::MissingUpstream {
                node: RecipeNodeId::new(0, tagged(11)),
            },
            vec!["upstream node 00000000000b"],
        ),
        (
            NamingError::Emission {
                what: "a carried edge's group names no operand",
            },
            vec!["a carried edge's group names no operand"],
        ),
        (
            NamingError::SplitLineage(topo::SplitLineageCycle { edge }),
            vec!["split lineage of edge"],
        ),
        (
            NamingError::UnsupportedSeamVertex {
                vertex,
                shape: editor_core::SeamVertexShape::NoEdgePair,
            },
            vec!["seam vertex", "half-decided"],
        ),
        (
            NamingError::UnsupportedCrossingSenses {
                vertex,
                shape: editor_core::CrossingSensesShape::PiecesBothSides,
            },
            vec!["crossing vertex", "on both sides of the other operand"],
        ),
        (
            NamingError::UnsupportedSeamSides {
                edge,
                shape: editor_core::SeamSidesShape::NotTwoFaces,
            },
            vec!["does not lie between two faces"],
        ),
        (
            NamingError::UnsupportedJoin {
                edge,
                shape: editor_core::JoinShape::Outright,
            },
            vec!["joined edge", "minted outright"],
        ),
        (
            NamingError::UnsupportedUnionName {
                name: Box::new(StableName {
                    kind: EntityKind::Vertex,
                    node: RecipeNodeId::new(0, tagged(41)),
                    path: vec![editor_core::test_support::synthetic_cap(CapEnd::End)],
                }),
                shape: editor_core::UnionNameShape::JunctionLinesCollide,
            },
            vec!["union name", "node 000000000029", "one member-space line"],
        ),
        (
            NamingError::WayInZeroBand {
                edge,
                shape: editor_core::WayShape::Line,
            },
            vec!["on another segment's line", "ambiguity factor K"],
        ),
        (
            NamingError::BandVerdictsDisagree {
                vertex,
                shape: editor_core::DisagreeShape::PiecesAtOneVertex,
            },
            vec!["two pieces of one member line", "longer than the band"],
        ),
        (
            NamingError::SharedRim {
                node: RecipeNodeId::new(0, tagged(23)),
                face,
                other: face,
                found: RimShare::Several,
            },
            vec!["operand node 000000000017", "more than one edge"],
        ),
        (
            NamingError::SeamVertexPartners {
                vertex,
                candidates: [3, 4]
                    .map(|node| StableName {
                        kind: EntityKind::Vertex,
                        node: RecipeNodeId::new(0, tagged(node)),
                        path: vec![RoleSeg::CapVertex(
                            CapEnd::End,
                            editor_core::ProfileVertexRef::Piece {
                                step: StepId::new(0, tagged(0)),
                                role: editor_core::PieceRole::Leg,
                                member: Vec::new(),
                            },
                        )],
                    })
                    .to_vec(),
            },
            vec![
                "seam vertex",
                "2 differently named vertices",
                "of the profile step 000000000000 of node 000000000003",
                "of the profile step 000000000000 of node 000000000004",
            ],
        ),
        (
            NamingError::ChordOffRim {
                edge,
                node: RecipeNodeId::new(0, tagged(29)),
                face: topo::FaceKey::default(),
            },
            vec!["two pieces of face", "operand node 00000000001d"],
        ),
        (
            NamingError::CarrierUnplaced {
                edge: topo::EdgeKey::default(),
                carrier: geom::CurveKind::Nurbs,
            },
            vec!["gives no parameter for a point", "holds a point"],
        ),
        (
            NamingError::PartnerUnread {
                vertex: topo::VertexKey::default(),
                partner: topo::VertexKey::default(),
                unread: topo::UnreadPartner {
                    operand: topo::Operand::A,
                    vertex: topo::VertexKey::default(),
                    partner: topo::VertexKey::default(),
                    in_band: topo::EdgeInBand {
                        edge: topo::HalfEdgeKey::default(),
                        face: None,
                        predicate: None,
                    },
                },
            },
            vec![
                "reads within the tolerance of the partner's faces",
                "no edge there is classed",
                "clearly on or off the other operand's faces",
            ],
        ),
        (
            NamingError::Settle(topo::SettleError::Dead {
                vertex: topo::VertexKey::default(),
                reached: topo::Cell::Vertex(topo::VertexKey::default()),
            }),
            vec!["a vertex of a Boolean's result settles on a cell the result does not hold"],
        ),
        (
            NamingError::MemberEdgeTied {
                member: editor_core::VarId::new(0, tagged(37)),
                edge: Box::new(StableName {
                    kind: EntityKind::Edge,
                    node: RecipeNodeId::new(0, tagged(37)),
                    path: vec![RoleSeg::LateralEdge(editor_core::ProfileVertexRef::Piece {
                        step: StepId::new(0, tagged(2)),
                        role: editor_core::PieceRole::Leg,
                        member: Vec::new(),
                    })],
                }),
            },
            vec![
                // By tag a member read is said by its whole id.
                "member read 000000000025's edge",
                "is read where one edge is needed",
                "the member ties that name to several edges",
            ],
        ),
        (
            NamingError::HoldingsUnread {
                face: None,
                refusal: topo::HeldRefusal::UncutRemainder {
                    face: topo::FaceKey::default(),
                },
            },
            vec![
                "which member faces a region the boolean discarded holds area of",
                "could not be read",
                "a region no step cut",
            ],
        ),
        (
            NamingError::LostRegionsUnread(topo::OverlapRefusal::OppositeSenses),
            vec![
                "whether two regions the boolean discarded from one face touch",
                "could not be read",
                "the two faces face opposite ways",
            ],
        ),
        (
            NamingError::Band(BandError::Empty {
                zero: 5e-324,
                escalate: 5e-324,
            }),
            vec!["naming band", "5e-324"],
        ),
        (
            NamingError::Escalated {
                source: geom_core::Indeterminate {
                    margin: geom_core::predicate::MarginDiag::INVALID,
                    band: geom_core::Band::new(1e-9, 1e-6).expect("a valid band"),
                    predicate: editor_core::names::NameRead::OnMemberEdge.erased(),
                    terminal_sliver: false,
                },
            },
            vec!["a point's place along an edge, which a name rests on, is undecided"],
        ),
        (
            NamingError::PastWidth {
                what: editor_core::names::Numbered::InputPosition,
                index: 7,
            },
            vec!["input 7 does not fit the u32", "Recourse: join the inputs"],
        ),
    ];
    assert_f6_every_variant(&cases, &NAMING_ERROR, &[]);
}

/// **A slot refusal addresses its slot in the slot vocabulary's own
/// words** ([`SlotId::label`], [`StepArg::label`]), not in the enum's
/// — for every slot address alike, because one predicate decides them
/// (`Node::formula_dimension_fault`) and one arm renders them.
///
/// **What the ban list holds.** What a reverted arm would leak is a
/// `SlotId` or a `StepArg` identifier. Those are read off the very
/// values the cases carry ([`test_utils::f6::variant_identifier`]) so
/// a variant renamed in `src/` cannot leave this list saying the old
/// name. `SlotId::Profile` carries a brace in its `Debug` as well, so
/// that arm is held twice.
#[test]
fn a_slot_refusal_addresses_its_slot_in_the_slot_vocabulary() {
    let profile_slot = SlotId::Profile {
        loop_: 1,
        step: 3,
        arg: StepArg::CenterX,
    };
    let scalar_slot = SlotId::Radius;
    let component_slot = SlotId::AxisLine(editor_core::LineMove::SlideX);
    let banned = [
        test_utils::f6::variant_identifier(&profile_slot),
        test_utils::f6::variant_identifier(&StepArg::CenterX),
        test_utils::f6::variant_identifier(&scalar_slot),
        test_utils::f6::variant_identifier(&component_slot),
        "{".to_string(),
    ];
    let also_banned = as_strs(&banned);
    for (slot, found, words) in [
        (
            profile_slot,
            Dimension::Angle,
            &[
                "slot loop 1 step 3 · centre x",
                "needs a length expression",
                "got an angle",
            ][..],
        ),
        (
            scalar_slot,
            Dimension::Count,
            &["slot radius", "needs a length expression", "got a count"][..],
        ),
        (
            component_slot,
            Dimension::Scalar,
            &["slot axis slide x", "got a scalar"][..],
        ),
    ] {
        assert_f6(
            &EditError::SlotDimensionMismatch {
                slot,
                expected: editor_core::SlotKind::Is(editor_core::VarKind::Length),
                found,
                read: profile::ReadAs::Loops,
            },
            words,
            &also_banned,
        );
    }
}

/// **A step order wrong at every value states where it fails**, as
/// the edit and load doors both carry it (`ProgramRefusal`, which
/// `PersistError::ProfileProgram` carries unchanged): an order the
/// lattice has no row for, one the replay refuses at every value, and a pen
/// step that is no run. A step argument's KIND is not here: a program
/// slot is a slot like any other, refused by the document-wide slot
/// read walk ([`SnapshotError::SlotVarKind`]).
///
/// None of them says the transition table's own names, a tip state's or a
/// verb's: `profile`'s `ReplayError` does, for its own reader.
#[test]
fn a_program_fault_states_where_its_step_order_fails() {
    let order = profile::OrderFault::NoFirstLeg;
    let cases = [
        (
            ProgramRefusal::Transition {
                loop_: 0,
                step: 2,
                state: profile::TipState::Entry,
                verb: None,
            },
            vec!["loop 0", "it stops after step 1"],
        ),
        (
            ProgramRefusal::Order {
                loop_: 1,
                step: 3,
                kind: order.kind(),
                rendered: order.to_string(),
            },
            vec!["loop 1 step 3", "nothing is drawn yet"],
        ),
        (
            ProgramRefusal::Trace(editor_core::TraceRefusal {
                loop_: 0,
                step: 4,
                face: None,
                fault: editor_core::TraceStepFault::NotARun,
            }),
            vec!["step 4"],
        ),
    ];
    for (refusal, words) in &cases {
        assert_f6(refusal, words, &["Entry", "tip state"]);
    }
}

test_utils::f6_variants! {
    /// `Maintenance`'s census — see [`NODE_PICK_ERROR`].
    const MAINTENANCE: Maintenance = [
        Strand,
        StrandedSelection,
        StrandedAppearance,
        StrandedRead,
        StrandedAxis,
        StrandedStrut,
        StrandedSpace,
        ProductOutsideWorld,
        ValueDropped,
        ValueRemeasured,
        AnonymousVarRemoved,
        YieldRemoved,
        BoundDropped,
    ];
}

/// **What an accepted edit DID reads as prose too** — the strand count
/// beside the cascade count is rendered from these sentences.
///
/// The strand sentence's relative clause binds to the NODE: the name
/// is what survives a strand, so a sentence reading "a name, which
/// this edit deleted" would name the wrong casualty.
/// The appearance arm names the STORE where the payload arm names a
/// carrying node, because that is the difference between the two
/// carriers, and it offers both repairs: `Rebind` moves the key,
/// `ClearAppearance` retires it, and only the second works without a
/// live node to move to.
#[test]
fn maintenance_display_says_what_the_edit_did() {
    let spaces =
        editor_core::ProfileDoc::empty_derived("display-spaces", geom_core::Tol::witness());
    let cases = [
        (
            Maintenance::Strand {
                node: held(5, "Shell"),
                name: spoken_face_name(),
                took: editor_core::Took::Node,
            },
            vec![
                "Shell 000000000005 carries a name for the end cap of Extrude \
                 000000000007",
                // The sentence says what the edit took, never that the
                // name went.
                "this edit deleted Extrude 000000000007, which minted the name",
                "resolves to nothing until it is rebound",
            ],
        ),
        (
            Maintenance::StrandedSelection {
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), None),
                readers: vec![held(5, "Shell")],
                name: spoken_face_name(),
                took: editor_core::Took::Piece,
            },
            vec![
                "Shell 000000000005 selects the end cap of Extrude 000000000007",
                "this edit kept a step it names but no longer draws that piece",
                "so Shell 000000000005 refuses until the name is rebound",
            ],
        ),
        (
            Maintenance::Strand {
                node: held(5, "Shell"),
                name: spoken_face_name(),
                took: editor_core::Took::Run,
            },
            vec!["this edit kept the pieces it names but joined or broke their run"],
        ),
        (
            Maintenance::Strand {
                node: held(5, "Shell"),
                name: spoken_face_name(),
                took: editor_core::Took::Corner,
            },
            vec![
                "this edit kept the pieces it names but continued one into the other at the \
                 corner it names",
            ],
        ),
        (
            Maintenance::StrandedAppearance {
                body: editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), None),
                name: spoken_face_name(),
                took: editor_core::Took::Piece,
            },
            vec![
                "the appearance store holds an attachment under a name for the end cap of \
                 Extrude 000000000007",
                "this edit kept a step it names but no longer draws that piece",
                "rebound, re-attached in a live body or cleared",
            ],
        ),
        (
            Maintenance::StrandedRead {
                node: held(5, "Fillet"),
                slot: editor_core::OperandSlot::Target,
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(7)), None),
            },
            vec![
                "Fillet 000000000005's target reads #0:0000000000070000",
                "this edit deleted with its operation",
                "until the target reads a live value",
            ],
        ),
        (
            Maintenance::StrandedAxis {
                node: held(5, "Revolve"),
                of: held(7, "Profile"),
                piece: editor_core::DrawnPiece {
                    step: editor_core::StepId::new(0, 8),
                    role: profile::PieceRole::Leg,
                    member: Vec::new(),
                },
            },
            vec![
                "Revolve 000000000005's axis runs along the leg, which this edit took from \
                 Profile 000000000007",
                "refuses until its axis is another line",
            ],
        ),
        (
            Maintenance::StrandedStrut {
                node: held(5, "Loft"),
                strut: 1,
                section: 0,
                of: held(7, "Profile"),
                piece: editor_core::DrawnPiece {
                    step: editor_core::StepId::new(0, 8),
                    role: profile::PieceRole::Leg,
                    member: Vec::new(),
                },
            },
            vec![
                "Loft 000000000005's strut 2 ends on section 1 at the leg, which this edit took from \
                 Profile 000000000007",
                "refuses until its match is written again",
            ],
        ),
        (
            Maintenance::StrandedSpace {
                node: held(5, "Union"),
                a: spaces.spoken_space(editor_core::VarId::WORLD),
                b: spaces.spoken_space(editor_core::VarId::new(0, tagged(7))),
            },
            vec![
                "Union 000000000005 reads the world and the space #0:0000000000070000",
                "this edit left in two spaces",
                "refuses until its reads are in one space",
            ],
        ),
        (
            Maintenance::ProductOutsideWorld {
                read: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(7)), None),
                space: spaces.spoken_space(editor_core::VarId::new(0, tagged(7))),
            },
            vec![
                "the product reads",
                "which this edit moved into",
                "refuses until it reads a body in the world",
            ],
        ),
        (
            Maintenance::ValueDropped {
                placement: held(5, "Place"),
                coord: editor_core::Coord::Spin(Some(editor_core::TargetAxis::X)),
                by: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(7)), None),
            },
            vec![
                "Place 000000000005's spin about x read #0:0000000000070000",
                "this edit dropped the value",
            ],
        ),
        (
            Maintenance::ValueRemeasured {
                placement: held(5, "Place"),
                coord: editor_core::Coord::slide(editor_core::TargetAxis::Y),
                by: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(7)), None),
            },
            vec![
                "Place 000000000005's slide along y read #0:0000000000070000",
                "it measured the freedom again where the copy stands",
            ],
        ),
        (
            Maintenance::AnonymousVarRemoved {
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(7)), None),
                distribution: None,
            },
            vec![
                "nothing reading #0:0000000000070000",
                "went with its reader",
            ],
        ),
        (
            Maintenance::AnonymousVarRemoved {
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(7)), None),
                distribution: Some(editor_core::Distribution::Normal { sigma: 0.001 }),
            },
            vec![
                "nothing reading #0:0000000000070000",
                "the tolerance it carried went with it",
            ],
        ),
        (
            Maintenance::YieldRemoved {
                binder: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(3)), None),
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, tagged(7)), None),
            },
            vec!["yields #0:0000000000070000 no more", "the edit removed it"],
        ),
        (
            Maintenance::BoundDropped {
                assertion: held(5, "Assertion"),
                end: editor_core::BoundEnd::Low,
                reads: vec![
                    editor_core::SpokenVar::new(
                        editor_core::VarId::new(0, tagged(3)),
                        Some(editor_core::VarName::from_static("wall")),
                    ),
                    editor_core::SpokenVar::new(
                        editor_core::VarId::new(0, tagged(7)),
                        Some(editor_core::VarName::from_static("gap")),
                    ),
                ],
            },
            vec![
                "Assertion 000000000005's low bound read wall and gap",
                "the shape written holds no such end, so this edit dropped the bound",
            ],
        ),
    ];
    assert_f6_every_variant(&cases, &MAINTENANCE, &[]);
}

test_utils::f6_variants! {
    /// `RecordedProgramError`'s census — see [`NODE_PICK_ERROR`].
    /// Four arms are about the RECORDING the lift was handed, two about
    /// the notation written beside it, and a consumer telling those
    /// apart is the point of them being arms of their own rather than
    /// one. One of them, `NotationBeforeAnyStep`,
    /// is raised at the WRITING door rather than at the lift, so this
    /// census covers a sentence a caller can read without ever
    /// lifting anything.
    const RECORDED_PROGRAM_ERROR: RecordedProgramError = [
        Literal,
        SubdivisionCount,
        CarrierInChain,
        NoStepForVerb,
        NotationOffProgram,
        NotationBeforeAnyStep,
    ];
}

/// **Every recorded-program refusal states what the lift could not
/// take**, including the two that are about the notation rather than
/// the recording.
///
/// The two notation arms are the pair a caller has to tell apart: one
/// says the entry names an argument the recording has none of, the
/// other that the derived door was asked to write against nothing.
/// They differ by more than a step number, so the sentences differ by
/// more than a step number.
#[test]
fn a_recorded_program_refusal_says_what_the_lift_could_not_take() {
    let cases = [
        (
            RecordedProgramError::Literal(DimensionError::DisplayUnitMismatch {
                unit: Dimension::Angle,
                literal: Dimension::Length,
            }),
            vec!["recorded literal was refused", "measures angle"],
        ),
        (
            RecordedProgramError::NoStepForVerb(profile::Verb::FilletOne),
            vec!["document has no step", "`fillet_one`"],
        ),
        (
            RecordedProgramError::SubdivisionCount(1 << 40),
            vec!["subdivision count", "does not fit a u32"],
        ),
        (
            RecordedProgramError::CarrierInChain,
            vec!["complete-loop carrier step", "inside a chain"],
        ),
        (
            RecordedProgramError::NotationOffProgram {
                step: 3,
                arg: StepArg::TargetX,
            },
            vec!["target x", "step 3", "no argument at"],
        ),
        (
            RecordedProgramError::NotationBeforeAnyStep {
                arg: StepArg::Radius,
            },
            vec!["radius", "step just recorded", "nothing has been recorded"],
        ),
    ];
    assert_f6_every_variant(
        &cases,
        &RECORDED_PROGRAM_ERROR,
        &as_strs(&dimension_dump_words()),
    );
}

test_utils::f6_variants! {
    /// `StepIdFault`'s census — see [`NODE_PICK_ERROR`]. The ways a
    /// profile program's step ids can fail to be the document's minted
    /// names for its steps, at the edit door and the load door alike.
    const STEP_ID_FAULT: StepIdFault = [
        Preminted,
        LoopCount,
        Shape,
        NotThisProfiles,
        Repeated,
        NotMinted,
    ];
}

/// **Every step-id fault names the id or the count it is about**, and
/// the edit's arm that carries one frames it with the node.
#[test]
fn a_step_id_fault_names_the_id_or_the_count() {
    let cases = [
        (
            StepIdFault::Preminted,
            vec!["already carries step ids", "the insert mints them"],
        ),
        (
            StepIdFault::LoopCount { loops: 2, given: 3 },
            vec!["2 loops", "3 lists of step ids", "one list per loop"],
        ),
        (
            StepIdFault::Shape {
                loop_: 1,
                authored: 5,
                given: 4,
            },
            vec![
                "loop 1 authors 5 steps",
                "4 step ids",
                "one id per authored step",
            ],
        ),
        (
            StepIdFault::NotThisProfiles {
                step: StepId::new(0, tagged(9)),
            },
            vec![
                "the profile step 000000000009",
                "not a step of the program this node holds",
            ],
        ),
        (
            StepIdFault::Repeated {
                step: StepId::new(0, tagged(4)),
            },
            vec!["the profile step 000000000004's id stands for two steps"],
        ),
        (
            StepIdFault::NotMinted {
                step: StepId::new(0, tagged(12)),
            },
            vec![
                "the profile step 00000000000c",
                "not in the document's mint log",
                "never minted it",
            ],
        ),
    ];
    assert_f6_every_variant(&cases, &STEP_ID_FAULT, &[]);
    assert_f6(
        &EditError::StepIdsRefused {
            node: held(4, "Profile"),
            fault: StepIdFault::Repeated {
                step: StepId::new(0, tagged(2)),
            },
        },
        &[
            "Profile 000000000004's program cannot take the step ids given",
            "the profile step 000000000002's id stands for two steps",
        ],
        &["StepIdsRefused", "Repeated"],
    );
    assert_f6(
        &EditError::NameStepNeverMinted {
            name: editor_core::test_support::spoken_name(
                StableName {
                    kind: EntityKind::Edge,
                    node: RecipeNodeId::new(0, tagged(3)),
                    path: vec![RoleSeg::RimEdge(
                        CapEnd::End,
                        editor_core::ProfileEdgeRef::Piece {
                            step: StepId::new(0, tagged(9)),
                            role: editor_core::PieceRole::Leg,
                            member: Vec::new(),
                        }
                        .into(),
                    )],
                },
                held(3, "Extrude"),
            ),
            step: StepId::new(0, tagged(9)),
        },
        &[
            "the end rim edge over the profile step 000000000009 of Extrude \
             000000000003",
            "spells the profile step 000000000009",
            "never minted",
            "mint log does not hold it",
        ],
        &["NameStepNeverMinted"],
    );
    assert_f6(
        &EditError::SetProgramOnNonProfile {
            node: held(4, "Extrude"),
        },
        &[
            "Extrude 000000000004 holds no profile or path program",
            "no program to set",
        ],
        &["SetProgramOnNonProfile"],
    );
}

test_utils::f6_variants! {
    /// `StepSegmentsError`'s census — see [`NODE_PICK_ERROR`]. The
    /// step→profile-edge door's refusals (DM8): every arm is a question
    /// the door could not answer, so every arm must say which question
    /// in words a consumer can act on.
    const STEP_SEGMENTS_ERROR: StepSegmentsError =
        [NoSuchLoop, NoSuchStep, NoRecord, RecordShape, LoopOrder, RadiusNotAnArgument,
         EmissionOffTheLoop, CarrierRecordsEmissions, EmissionOffTheSteps, SpanOffTheLoop];
}

#[test]
fn step_segments_error_display_names_its_content_not_its_struct() {
    let cases = [
        (StepSegmentsError::NoSuchLoop { loops: 2 }, vec!["2 loops"]),
        (StepSegmentsError::NoSuchStep { steps: 5 }, vec!["5 steps"]),
        (
            StepSegmentsError::NoRecord { loop_: 1 },
            vec!["structure record", "loop 1"],
        ),
        (
            StepSegmentsError::RecordShape {
                loop_: 1,
                authored: 5,
                recorded: 4,
            },
            vec!["loop 1", "authors 5 steps", "describes 4"],
        ),
        (
            StepSegmentsError::LoopOrder { loop_index: 2 },
            vec!["loop 2", "do not nest"],
        ),
        // The WHOLE sentence, not three substrings of it: every
        // radius-role label already ends in the word "radius"
        // (`StepArg::label`), so a template that appended one of its
        // own rendered "carrier radius radius" and passed a
        // substring census without a murmur.
        (
            StepSegmentsError::RadiusNotAnArgument {
                step: 3,
                arg: editor_core::StepArg::CarrierRadius2,
            },
            vec![
                "the record says step 3's arrival carrier radius drew a segment, \
                 and that step holds no such argument",
            ],
        ),
        (
            StepSegmentsError::EmissionOffTheLoop {
                step: 2,
                arg: editor_core::StepArg::CarrierRadius,
                segment: 9,
                segments: 4,
            },
            vec![
                "the record says step 2's carrier radius drew segment 9 on a loop \
                 with 4 of them",
            ],
        ),
        (
            StepSegmentsError::CarrierRecordsEmissions {
                loop_: 0,
                emissions: 3,
            },
            vec![
                "loop 0 is a carrier form, whose one radius is the whole boundary's \
                 and draws no segment of its own, and its record carries 3 radius \
                 emissions",
            ],
        ),
        (
            StepSegmentsError::EmissionOffTheSteps {
                loop_: 1,
                step: 7,
                steps: 5,
            },
            vec![
                "the record says step 7 of loop 1 drew a radius, and it records 5 steps \
                 for that loop",
            ],
        ),
        (
            StepSegmentsError::SpanOffTheLoop {
                step: 2,
                end: 9,
                segments: 4,
            },
            vec!["step 2", "up to 9", "4 of them"],
        ),
    ];
    assert_f6_every_variant(&cases, &STEP_SEGMENTS_ERROR, &[]);
}

/// **A parameter name renders without quotes at every door but parse.**
///
/// [`VarName`] is a `String` newtype, so a `{:?}` over it renders the
/// name plus `Debug`'s quotes: prose, but carrying a delimiter the
/// sentence did not ask for, and the crate spelled it both ways. The
/// rule is the one [`VarName`]'s `Display` carries — a door that
/// FRAMES the name in a sentence of its own ("parameter width is
/// declared length") renders it bare, and the one door that echoes the
/// bytes an author typed, [`ParseError::UnknownParam`], keeps the
/// quotes, because there the delimiter is what says which bytes were
/// read.
///
/// The row is over the rendered SENTENCE rather than over the
/// placeholder, so it holds whether a quote returns as a `{:?}`, as a
/// literal pair written around the name, or through a `Debug` the
/// newtype is given later. One arm per door: the spelling is a property
/// of the door, and an arm added to one of these enums inherits
/// whichever spelling its neighbours use.
///
/// The certified-range and stackup doors are censused by
/// [`a_parameter_name_renders_unquoted_at_the_interval_only_doors`].
#[test]
fn a_parameter_name_renders_unquoted_at_every_door_but_parse() {
    use editor_core::{
        DocParamField, InlineError, MeasureUnavailable, NonFiniteSite, ParamBoxError, PersistError,
        SeedError, SplitError,
    };

    let name = VarName::from_static("width");
    let spoken = editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), Some(name.clone()));
    let node = || held(5, "Extrude");
    let framed: Vec<(&str, String)> = vec![
        (
            "EditError::SlotUnknownVarName",
            EditError::SlotUnknownVarName {
                name: name.clone(),
                node: held(5, "Extrude"),
                slot: SlotId::Radius,
            }
            .to_string(),
        ),
        (
            "EditError::ContinuousVarCannotBeCount",
            EditError::ContinuousVarCannotBeCount {
                var: spoken.clone(),
            }
            .to_string(),
        ),
        (
            "PersistError::DisplayUnit",
            PersistError::DisplayUnit {
                var: spoken.clone(),
                unit: Dimension::Angle,
                declared: Dimension::Length,
            }
            .to_string(),
        ),
        (
            "NonFiniteSite::DocParam",
            NonFiniteSite::DocParam {
                var: name.clone().into(),
                field: DocParamField::Nominal,
            }
            .to_string(),
        ),
        (
            "SnapshotError::SlotVarKind",
            SnapshotError::SlotVarKind {
                node: node(),
                slot: SlotId::Radius,
                var: Box::new(spoken.clone()),
                found: editor_core::VarKind::Length,
                expected: editor_core::SlotKind::Is(editor_core::VarKind::Angle),
            }
            .to_string(),
        ),
        (
            "SplitError::UncutVarReference",
            SplitError::UncutVarReference {
                var: Box::new(spoken.clone()),
                cut_node: held(1, "Extrude"),
                kept_node: held(2, "Extrude"),
            }
            .to_string(),
        ),
        (
            "SplitError::DefinitionStraddlesCut",
            SplitError::DefinitionStraddlesCut {
                var: Box::new(spoken.clone()),
                moving: editor_core::SpokenVar::new(editor_core::VarId::new(0, 8), None),
                staying: editor_core::SpokenVar::new(editor_core::VarId::new(0, 9), None),
                staying_held: true,
            }
            .to_string(),
        ),
        (
            "SplitError::DefinitionStraddlesCut (deleted)",
            SplitError::DefinitionStraddlesCut {
                var: Box::new(spoken.clone()),
                moving: editor_core::SpokenVar::new(editor_core::VarId::new(0, 8), None),
                staying: editor_core::SpokenVar::new(editor_core::VarId::new(0, 9), None),
                staying_held: false,
            }
            .to_string(),
        ),
        (
            "InlineError::VarNameConflict",
            InlineError::VarNameConflict { name: name.clone() }.to_string(),
        ),
        (
            "SeedError::UnknownVar",
            SeedError::UnknownVar {
                var: spoken.clone(),
            }
            .to_string(),
        ),
        (
            "ParamBoxError::UnknownParam",
            ParamBoxError::UnknownParam {
                param: spoken.clone(),
            }
            .to_string(),
        ),
        (
            "MeasureUnavailable::BandHasNoMeasure",
            MeasureUnavailable::BandHasNoMeasure {
                param: spoken.clone(),
            }
            .to_string(),
        ),
    ];
    assert_parameter_names_are_bare(&framed, &name);

    // The exception, and the reason it is one: the name is the bytes the
    // author wrote, which may be a typo, so the quotes delimit what was
    // read rather than decorating a name the document holds.
    let echoed = ParseError::UnknownParam {
        pos: 4,
        name: name.as_str().to_owned(),
    }
    .to_string();
    assert!(
        echoed.contains(&format!("{:?}", name.as_str())),
        "the parse door delimits the bytes it read: {echoed}"
    );
}

/// Each sentence names the parameter and does not quote it — the shared
/// predicate of
/// [`a_parameter_name_renders_unquoted_at_every_door_but_parse`] and its
/// certified-lane sibling, so the two cannot drift into asking
/// different questions of the same rule.
fn assert_parameter_names_are_bare(framed: &[(&str, String)], name: &VarName) {
    let quoted = format!("{:?}", name.as_str());
    for (door, shown) in framed {
        assert!(
            shown.contains(name.as_str()),
            "{door} does not name the parameter at all: {shown}"
        );
        assert!(
            !shown.contains(&quoted),
            "{door} quotes the parameter name, which is `Debug`'s delimiter and not this \
             sentence's: {shown}"
        );
    }
}

/// The two certified-lane doors, `range.rs` and `stackup.rs`, beside
/// [`a_parameter_name_renders_unquoted_at_every_door_but_parse`]'s.
#[test]
fn a_parameter_name_renders_unquoted_at_the_interval_only_doors() {
    use editor_core::{RangeRefusal, Unavailable};

    let name = VarName::from_static("width");
    let spoken = editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), Some(name.clone()));
    let framed: Vec<(&str, String)> = vec![
        (
            "RangeRefusal::NotAContinuousParam",
            RangeRefusal::NotAContinuousParam {
                param: spoken.clone(),
            }
            .to_string(),
        ),
        (
            "RangeRefusal::ParamIsDefined",
            RangeRefusal::ParamIsDefined {
                param: spoken.clone(),
            }
            .to_string(),
        ),
        (
            "Unavailable::TangentDegraded",
            Unavailable::TangentDegraded {
                var: spoken.clone(),
            }
            .to_string(),
        ),
    ];
    assert_parameter_names_are_bare(&framed, &name);
}

/// **An edit refusal does not say a noun its spoken node already
/// says.** A spoken node opens with its kind (`Measure 000000000004`),
/// so a template that still names the thing before it reads
/// "a length measure (Measure …)" or "the placement Place …". Every arm that
/// names a held node is rendered over a node of the kind it really
/// names, and the word before each spoken node must not be its kind.
#[test]
fn an_edit_refusal_does_not_repeat_the_noun_its_spoken_node_says() {
    let name = VarName::from_static("width");
    let rows: Vec<(EditError, Vec<SpokenNode>)> = vec![
        (
            EditError::AssertionDimension {
                node: held(5, "Assertion"),
                measured: Dimension::Length,
                bound: Dimension::Angle,
            },
            vec![held(5, "Assertion")],
        ),
        (
            EditError::ConstructionReadsObserved {
                node: held(5, "Extrude"),
                slot: editor_core::SlotId::Distance,
                var: Box::new(editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, 7),
                    None,
                )),
            },
            vec![held(5, "Extrude")],
        ),
        (
            EditError::PayloadUnknownVarName {
                name: name.clone(),
                node: held(4, "Measure"),
            },
            vec![held(4, "Measure")],
        ),
        (
            EditError::UpdateOnNonInstance {
                node: held(3, "Profile"),
            },
            vec![held(3, "Profile")],
        ),
        (
            EditError::WorldIsUndeletable {
                node: editor_core::test_support::spoken(RecipeNodeId::WORLD, Some("World")),
            },
            vec![editor_core::test_support::spoken(
                RecipeNodeId::WORLD,
                Some("World"),
            )],
        ),
        (
            EditError::ConstraintOnNonPlacement {
                node: held(3, "Profile"),
            },
            vec![held(3, "Profile")],
        ),
        (
            EditError::UnknownConstraint {
                node: held(4, "Place"),
                constraint: editor_core::ConstraintId(editor_core::MintId::new(2, 0)),
            },
            vec![held(4, "Place")],
        ),
        (
            EditError::PickPath {
                node: held(5, "Fillet"),
                slot: editor_core::SlotId::Radius,
                at: Some(0),
            },
            vec![held(5, "Fillet")],
        ),
        (
            EditError::UnresolvedInput {
                input: SpokenNode::absent(RecipeNodeId::new(0, tagged(9))),
            },
            vec![SpokenNode::absent(RecipeNodeId::new(0, tagged(9)))],
        ),
    ];
    for (error, said) in rows {
        let text = error.to_string();
        for node in said {
            let spoken = editor_core::test_support::node_text(&node);
            let at = text
                .find(&spoken)
                .unwrap_or_else(|| panic!("{error:?} does not say {spoken}: {text}"));
            let before = text[..at].trim_end_matches([' ', '(']);
            let word = before
                .rsplit(|c: char| !c.is_alphanumeric())
                .next()
                .unwrap_or("")
                .to_lowercase();
            let noun = spoken
                .split(' ')
                .next()
                .expect("a spoken node opens with a word")
                .to_lowercase();
            assert_ne!(word, noun, "the noun is said twice before {spoken}: {text}");
        }
    }
}

/// **The clearance goldening form prints a selection's node in full**: it
/// is a machine channel, where two ids must never print alike, while the
/// refusal's words say the node by its tag.
#[test]
fn a_clearance_selection_payload_prints_the_full_id_and_its_words_the_tag() {
    use editor_core::clearance::{ClearanceRefusal, SelectionRefusal};
    let node = RecipeNodeId::new(0, 0x3fa9_c1d2_a0b1_0042);
    let refusal = ClearanceRefusal::Selection(SelectionRefusal::NoSuchBody { node, index: 2 });
    assert_eq!(
        refusal.payload(),
        "no_such_body node=0:3fa9c1d2a0b10042 index=2"
    );
    let ClearanceRefusal::Selection(selection) = &refusal else {
        unreachable!("built above");
    };
    assert_eq!(
        selection.to_string(),
        "node 3fa9c1d2a0b1's value carries no body at index 2"
    );
    let standing = SelectionRefusal::NodeDidNotBuild(editor_core::NodeStanding::Poisoned {
        node,
        through: RecipeNodeId::new(0, 7),
    });
    assert_eq!(
        standing.payload(),
        "node_did_not_build poisoned node=0:3fa9c1d2a0b10042 through=0:0000000000000007"
    );
}

/// **A refusal whose recourse the recourse sweep labelled says one
/// recourse, marked**: the four rows the sweep rewrote, and a doubled
/// flip at both pose doors, whose fault once said its own recourse
/// inside each door's. No rendered-row gate held these before: an
/// unlabelled or a second recourse reds here by name.
#[test]
fn the_swept_rows_say_one_recourse_marked() {
    let rows: Vec<(&str, String)> = vec![
        (
            "SelectRefusal::NotAPlane",
            SelectRefusal::NotAPlane {
                face: Box::new(face_name()),
            }
            .to_string(),
        ),
        (
            "ParseError::RatioPartNotInteger",
            editor_core::ParseError::RatioPartNotInteger {
                pos: 3,
                text: "1.5/2".to_owned(),
            }
            .to_string(),
        ),
        (
            "RangeRefusal::CountSlot",
            editor_core::RangeRefusal::CountSlot {
                node: held(5, "Extrude"),
                slot: editor_core::SlotId::Distance,
            }
            .to_string(),
        ),
        (
            "RangeRefusal::ParamIsDefined",
            editor_core::RangeRefusal::ParamIsDefined {
                param: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, 7),
                    Some(VarName::from_static("width")),
                ),
            }
            .to_string(),
        ),
        (
            "RangeRefusal::SlotIsDefined",
            editor_core::RangeRefusal::SlotIsDefined {
                node: held(5, "Extrude"),
                slot: editor_core::SlotId::Distance,
            }
            .to_string(),
        ),
        (
            "NodePickError::NotABody",
            NodePickError::NotABody {
                node: RecipeNodeId::new(0, tagged(4)),
            }
            .to_string(),
        ),
        (
            "EditError::PoseShape(DoubleFlip)",
            EditError::PoseShape {
                node: held(5, "Place"),
                slot: editor_core::SlotId::Distance,
                fault: editor_core::pose::PoseFault::DoubleFlip,
            }
            .to_string(),
        ),
        (
            "SnapshotError::PoseShape(DoubleFlip)",
            SnapshotError::PoseShape {
                var: editor_core::SpokenVar::new(editor_core::VarId::new(0, 7), None),
                fault: editor_core::pose::PoseFault::DoubleFlip,
            }
            .to_string(),
        ),
    ];
    for (row, text) in rows {
        assert_eq!(
            test_utils::refusal::recourse_markers(&text),
            1,
            "{row} says one recourse, marked: {text}"
        );
        let problem = text.split("Recourse:").next().unwrap_or_default();
        assert!(
            !problem.contains("instead") && !problem.contains(" — "),
            "{row} says no recourse before its label: {text}"
        );
    }
}
