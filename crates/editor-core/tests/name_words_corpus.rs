//! **A name's words tell it apart, within a readable sentence**, over
//! every name the corpus mints (`work/recipe/names-render-a-faces-leaf-
//! role-in-words.md`, "A name's words tell it apart", ruled on #3906;
//! the gate's shape ruled on #4069, `work/recipe/refusals-with-the-
//! longest-scoped-names-overrun-the-budget.md`).
//!
//! Every node's name table of every corpus document, evaluated once:
//!
//! - the full form — what a speaker holding no table says — never says
//!   two names of one table alike, from the document or by tag;
//! - the words a speaker holding the evaluation says
//!   ([`Speaker::within`]) never say two names a node holds alike in
//!   its whole table, tied names and every body included;
//! - the names' own lengths hold their ratchet ([`NAME_WORDS`]), and
//!   every word said holds its digest ([`SAID_DIGEST`]), so a wrong word
//!   of the same length shows too;
//! - every refusal that forwards a name, said through the door
//!   production says it through with the corpus's 90th-percentile name,
//!   meets the refusal standard (`test_utils::refusal::problems`), but
//!   for the word budget of the rows [`OVER_BUDGET`] admits. The
//!   longest names' rows are printed, not gated.
//!
//! Documents built outside the corpus to attack the joins are held to
//! the same uniqueness
//! (`documents_outside_the_corpus_read_apart_too`), each Boolean's join
//! says its operation (`each_boolean_join_says_its_operation`), two
//! copies of one body read apart where a sentence names a face of each
//! (`two_copies_of_one_body_read_apart_where_a_sentence_names_both`),
//! and saying a failed row within the largest table costs no search
//! after its first saying (`a_failed_row_said_within_the_largest_table_is_cheap_again`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::time::Instant;

use crate::corpus::{self, Recorder};
use crate::fixture::{self, len};
use editor_core::{
    EntityKind, EvalOptions, Evaluation, FaceName, Formula, HitTestError, InterrogateError,
    NameTable, NameTables, Node, NodeError, NodeErrorKind, PickHit, ProfileDoc, RecipeNodeId,
    ResolveError, RoleSeg, SelectRefusal, Speaker, StableName,
    names::{VerbatimEdge, verbatim_edge},
    resolve::Diagnosis,
    resolve::RecipeEditRef,
};
use topo::BooleanOp;

/// **The rows admitted over the word budget at the 90th-percentile
/// name, and the most words each may render**: a ceiling, so a row
/// that grows fails and a row that shrinks does not.
///
/// One row: every placed body's names are held twice, by the body and
/// by its world copy, so the 90th-percentile name is a longer one of
/// the same corpus (37 words in full).
///
/// The row forwards two names, and the corpus's 90th-percentile name
/// is a die pip's band face joined into the cutting tool and cut into
/// the die: every member of a union says its join (FORK-DM4), so that
/// name says two joins where a pair boolean's `a` operand said none.
/// It says its claimed name by tag, which says each read a carry came
/// through.
///
/// Every construction is the root of its own space, so a later operand
/// of a union is placed against the first before it is joined, and the
/// name says that read too ("joined at Union … from Place …"), and its
/// claimed name says one more read by tag
/// (`name-words-budget-grew-under-placed-copy-wrapping`).
///
/// Seven of its words are its recourse's: "Recourse: update the
/// reference to a version of the part that names it" says thirteen,
/// and the clause it replaced ("so the crossing does not re-verify")
/// said six.
///
/// 91, where it was 87, with no name grown: a full revolve's walls are
/// one band each (PR 7414), so the die documents' pip rims each say one
/// name where two seam-split arcs said two, the corpus says some 23,000
/// fewer words of them (`NAME_WORDS`' totals), and its 90th percentile
/// lands on a longer name (36 words in full).
const OVER_BUDGET: &[(&str, usize)] = &[("NodeErrorKind::CrossingUnverified", 91)];

/// **The names' own lengths in words, p50, p99, max and the total**: a
/// face said within its table, then every name a node holds said in
/// full. A ratchet: a number that grows fails, one that shrinks lowers
/// it. The total moves with a word said once more by every name of a
/// kind, which the quantiles of a long tail need not, and with every
/// document the corpus gains.
///
/// What makes the names as long as they are: a copy says its body's
/// name under "the world copy of …"; a member of a union, an intersect
/// or a subtract says its join and the read it came in through ("…,
/// joined at Union … from Extrude …"); a seam's sides, a crossing's
/// edge and face, a merged face's seams and a killed edge's pieces are
/// said as the boolean's own table names them, by the read and the
/// rim they stand on; a run of lines is said line by line against the
/// rest, with its sense; and a member said as a split's port says the
/// split and its half. The longer sentences are the right names, not a
/// regression: a change that lengthens them says in its PR which names
/// grew and why, and lowers the pin with any that shrank.
// Main's, unjudged: `path_sweeps` joined the corpus, and apart from it
// the totals fell to 45 322 and 317 258
// (`work/green/main-red-eighteen-corpus-documents-placed-bits-and-persisted-text-moved-after-8d4547cd.md`).
// Twelve words since: `plate_param`'s profile writes two loops, so its
// four cap names say which one they close, "over loop 0".
const NAME_WORDS: [(&str, [usize; 4]); 2] = [
    ("scoped faces", [16, 40, 57, 46_100]),
    ("full", [19, 110, 196, 321_948]),
];

/// **A digest of every word the corpus's names say** — each name a
/// node holds, in full from the document, by tag, and within the
/// evaluation, in the corpus's order: a wrong word of the same length
/// moves it where [`NAME_WORDS`] cannot see. A tag is read by when the
/// corpus first says it ([`untagged`]), so a re-minted id moves nothing;
/// a document the corpus gains does. The PR that moves it says which
/// words moved.
// Main's, unjudged, as [`NAME_WORDS`], but for one move since: by tag, a
// name that a cut, a blend or a shell keeps no longer says ", through read
// … at node …" for that operation, which it is not named by (N1), and
// `plate_param`'s caps say "over loop 0".
const SAID_DIGEST: u64 = 0x2893_395f_305f_df14;

/// The tables an evaluation answers for a name it does not hold: a
/// vanished name is in no table of the run that refuses it, and a
/// deleted node has none.
struct Gone;

impl NameTables for Gone {
    fn tables(&self, _: RecipeNodeId) -> Vec<&NameTable> {
        Vec::new()
    }
}

/// A name said, its words counted, with the document it was said from.
#[derive(Clone)]
struct Counted {
    words: usize,
    doc: usize,
    name: StableName,
}

/// What one evaluated document says of its names.
#[derive(Default)]
struct Census {
    /// Each group of names said alike, one line each.
    alike: Vec<String>,
    /// Each name a node holds itself, in full.
    full: Vec<(usize, StableName)>,
    /// The same names, within the evaluation.
    scoped: Vec<(usize, StableName)>,
    /// Every full form said, for what a join says.
    said: Vec<String>,
    /// Every form of every name a node holds itself, in order.
    every: Vec<String>,
}

/// Every name of every node's table of `doc`, said in full (from the
/// document and by tag) and within `ev`, each form checked for names
/// said alike.
fn census(label: &str, doc: &ProfileDoc, ev: &Evaluation<f64>) -> Census {
    let full = Speaker::of(doc);
    let scoped = full.within(ev);
    let mut out = Census::default();
    // Each output's table on its own (NAMES N1: a split's halves are two
    // tables, a name in both said once in each).
    for (id, table) in doc.ids().into_iter().flat_map(|id| {
        crate::fixture::tables(ev, id)
            .into_iter()
            .map(move |t| (id, t))
    }) {
        let continues = doc
            .node(id)
            .and_then(|node| verbatim_edge(doc, node))
            .is_some_and(|edge| matches!(edge, VerbatimEdge::Continued { .. }));
        let mut groups: [BTreeMap<String, usize>; 3] = Default::default();
        for (name, _) in table.iter() {
            let said = editor_core::test_support::text(full.at(id).name(name));
            let by_tag = name.to_string();
            *groups[0].entry(said.clone()).or_default() += 1;
            *groups[1].entry(by_tag.clone()).or_default() += 1;
            // A name another node minted is said within that node's
            // table, which a copy repeats row for row: it is counted
            // there, and checked here against the names this table mixes
            // it with. An operation that continues a body makes a new one
            // and holds names of its own beside those it passes on, so
            // every name is counted at it.
            let within = editor_core::test_support::text(scoped.at(id).name(name));
            *groups[2].entry(within.clone()).or_default() += 1;
            if name.node != id && !continues {
                out.said.push(said);
                continue;
            }
            out.full
                .push((said.split_whitespace().count(), name.clone()));
            out.scoped
                .push((within.split_whitespace().count(), name.clone()));
            out.every.extend([said.clone(), by_tag, within]);
            out.said.push(said);
        }
        for (form, group) in ["from the document", "by tag", "within the evaluation"]
            .iter()
            .zip(&groups)
        {
            out.alike.extend(
                group
                    .iter()
                    .filter(|(_, n)| **n > 1)
                    .map(|(said, n)| format!("[{label}] {form}, x{n}: {said}")),
            );
        }
    }
    out
}

/// `said` with each tag ([`test_utils::refusal::tag`]'s twelve hex
/// digits, an id's own) replaced by its place among the tags in the order
/// they are first said.
fn untagged(said: &[String]) -> Vec<String> {
    let mut met: BTreeMap<String, usize> = BTreeMap::new();
    let tag = |word: &str| {
        word.len() == 12 && word.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    };
    said.iter()
        .map(|text| {
            text.split_inclusive(|c: char| !c.is_ascii_alphanumeric())
                .map(|piece| {
                    let word = piece.trim_end_matches(|c: char| !c.is_ascii_alphanumeric());
                    if !tag(word) {
                        return piece.to_owned();
                    }
                    let next = met.len();
                    let place = *met.entry(word.to_owned()).or_insert(next);
                    format!("@{place}{}", &piece[word.len()..])
                })
                .collect()
        })
        .collect()
}

/// FNV-1a over `said`, each string ended by a zero byte.
fn digest<'a>(said: impl IntoIterator<Item = &'a String>) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for text in said {
        for byte in text.bytes().chain([0]) {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    hash
}

/// p50, p99, max and total of `names`' words.
fn spread(names: &[Counted]) -> [usize; 4] {
    let mut words: Vec<usize> = names.iter().map(|n| n.words).collect();
    words.sort_unstable();
    let at = |q: usize| words[(words.len() - 1) * q / 100];
    [at(50), at(99), at(100), words.iter().sum()]
}

/// The name at the `q`th percentile of `names` by words, and the
/// nearest other name of its document, for a row that names two.
fn at_percentile(names: &[Counted], q: usize) -> (Counted, Counted) {
    let mut sorted = names.to_vec();
    sorted.sort_by_key(|n| n.words);
    let at = (sorted.len() - 1) * q / 100;
    let one = sorted[at].clone();
    let two = (1..sorted.len())
        .flat_map(|d| [at.checked_add(d), at.checked_sub(d)])
        .flatten()
        .filter_map(|i| sorted.get(i))
        .find(|other| other.doc == one.doc)
        .expect("a document holds two names")
        .clone();
    (one, two)
}

#[test]
fn every_corpus_name_reads_apart_and_forwards_within_the_refusal_budget() {
    let mut docs = corpus::documents();
    docs.push(corpus::cup::document());
    docs.push(corpus::vessel::document());
    let evals: Vec<Evaluation<f64>> = docs
        .iter()
        .map(|d| fixture::run(&d.doc, &EvalOptions::default()))
        .collect();
    let mut alike = Vec::new();
    let mut said = Vec::new();
    let mut every = Vec::new();
    let (mut full, mut scoped) = (Vec::new(), Vec::new());
    for (di, (d, ev)) in docs.iter().zip(&evals).enumerate() {
        let one = census(d.name, &d.doc, ev);
        alike.extend(one.alike);
        said.extend(one.said);
        every.extend(one.every);
        let counted = |(words, name)| Counted {
            words,
            doc: di,
            name,
        };
        full.extend(one.full.into_iter().map(counted));
        scoped.extend(one.scoped.into_iter().map(counted));
    }
    assert!(
        alike.is_empty(),
        "distinct names of one table are said alike:\n{}",
        alike.join("\n")
    );

    // A boolean's B is said by its operation, never by the node's kind.
    let by_kind: Vec<&String> = said.iter().filter(|s| s.contains(" at Boolean ")).collect();
    assert!(
        by_kind.is_empty(),
        "a join says the Boolean's kind, not its operation: {by_kind:?}"
    );

    let faces: Vec<Counted> = scoped
        .iter()
        .filter(|n| n.name.kind == EntityKind::Face)
        .cloned()
        .collect();
    let words = [("scoped faces", spread(&faces)), ("full", spread(&full))];
    let hash = digest(&untagged(&every));
    println!("the names' words, p50 p99 max total: {words:?}; digest {hash:#018x}");
    let mut moved = Vec::new();
    if words != NAME_WORDS {
        moved.push(format!(
            "the names say {words:?} words (p50, p99, max, total); NAME_WORDS pins {NAME_WORDS:?}: \
             a number that grew is a regression, one that shrank lowers the pin"
        ));
    }
    if hash != SAID_DIGEST {
        moved.push(format!(
            "the names' words digest to {hash:#018x}; SAID_DIGEST pins {SAID_DIGEST:#018x}: \
             some name says another word — re-pin it with the words that moved"
        ));
    }
    assert!(moved.is_empty(), "{}", moved.join("\n"));

    // The tail: printed, not gated.
    for (form, names, tables) in [("full", &full, false), ("scoped faces", &faces, true)] {
        let (one, two) = at_percentile(names, 100);
        let (doc, ev) = (&docs[one.doc].doc, &evals[one.doc]);
        let tables: &dyn NameTables = if tables { ev } else { &Gone };
        for (row, text) in refusals(&one.name, &two.name, doc, tables) {
            println!(
                "the longest {form} names, {row}: {} words",
                text.split_whitespace().count()
            );
        }
    }

    // The gate: each row at the 90th-percentile name. The bare resolve
    // rows say a name no table holds, so in full; the rest a face its
    // evaluation holds, within it.
    let mut rows = Vec::new();
    for (resolve, names) in [(true, &full), (false, &faces)] {
        let (one, two) = at_percentile(names, 90);
        let (doc, ev) = (&docs[one.doc].doc, &evals[one.doc]);
        println!(
            "the p90 names {}: {} words, {} words",
            if resolve { "in full" } else { "scoped" },
            one.words,
            two.words,
        );
        let tables: &dyn NameTables = if resolve { &Gone } else { ev };
        rows.extend(
            refusals(&one.name, &two.name, doc, tables)
                .into_iter()
                .filter(|(row, _)| row.starts_with("ResolveError::") == resolve),
        );
    }
    rows.extend(slot_rows(&docs, &evals));
    let mut over = Vec::new();
    for (row, text) in &rows {
        let words = text.split_whitespace().count();
        println!("{row}: {words} words: {text}");
        let allowed: &[&str] = match row.split("::").next() {
            Some("SelectRefusal") => &["select"],
            Some("HitTestError") => &["hit test"],
            _ => &[],
        };
        // The budget is the ratchet's below.
        let budget = format!("{row} renders {words} words, over");
        over.extend(
            test_utils::refusal::problems(row, text, allowed, false)
                .into_iter()
                .filter(|problem| !problem.starts_with(&budget)),
        );
        let admitted = OVER_BUDGET
            .iter()
            .find_map(|(admitted, most)| (admitted == row).then_some(*most));
        match admitted {
            None if words > test_utils::refusal::BUDGET => {
                over.push(format!(
                    "{row} renders {words} words, over the budget: {text}"
                ));
            }
            Some(most) if words > most => {
                over.push(format!(
                    "{row} renders {words} words, over its admitted {most}: {text}"
                ));
            }
            _ => {}
        }
    }
    assert!(
        over.is_empty(),
        "a refusal forwarding the corpus's 90th-percentile names misses the standard:\n{}",
        over.join("\n")
    );
}

/// **A node's resolve failure says which slot**: a corpus fillet's
/// last selected edge of several, stranded, as the tree row says it.
fn slot_rows(docs: &[corpus::CorpusDoc], evals: &[Evaluation<f64>]) -> Vec<(&'static str, String)> {
    let (doc, ev, fillet, var, at, edge) = docs
        .iter()
        .zip(evals)
        .find_map(|(d, ev)| {
            d.doc.ids().iter().find_map(|&id| match d.doc.node(id) {
                Some(Node::Fillet { selection, .. }) => {
                    let names = &d.doc.selection(*selection)?.names;
                    (names.len() > 1).then(|| {
                        (
                            &d.doc,
                            ev,
                            id,
                            *selection,
                            names.len() - 1,
                            names.last().cloned(),
                        )
                    })
                }
                _ => None,
            })
        })
        .expect("the corpus fillets more than one edge");
    let edge = edge.expect("a last edge");
    let stranded = NodeError {
        node: fillet,
        kind: NodeErrorKind::SelectResolve {
            slot: editor_core::OperandSlot::Selection,
            var,
            error: Box::new(ResolveError::NodeGone {
                name: edge.clone(),
                edit: RecipeEditRef::NodeDeleted { node: edge.node },
            }),
            reference: at,
        },
        escalations: Default::default(),
        verdicts: std::sync::Arc::default(),
        marks: std::sync::Arc::default(),
        sym: std::sync::Arc::default(),
        keys: None,
    }
    .spoken(doc, ev);
    assert!(
        stranded
            .to_string()
            .contains(&format!("this fillet's edge {at} is stranded: ")),
        "the row says the slot: {stranded}"
    );
    vec![("NodeErrorKind::SelectResolve", stranded.to_string())]
}

/// Every refusal production says that forwards a name, naming `a` (and
/// `b` where it names two), through the door a frame holding the
/// evaluation says it through: `spoken(doc, tables)`. The pick tie is
/// the status line's too (`frame::pick_refusal` says the refusal's own
/// words). The three kind refusals of `NodeErrorKind`
/// carry a kind only evaluation constructs, so they are not here; each
/// says its name in a sentence shorter than `InBand`'s.
fn refusals(
    a: &StableName,
    b: &StableName,
    doc: &ProfileDoc,
    tables: &dyn NameTables,
) -> Vec<(&'static str, String)> {
    let face = |n: &StableName| {
        FaceName::new(StableName {
            kind: EntityKind::Face,
            node: n.node,
            path: n.path.clone(),
        })
        .expect("a face kind is a face name")
    };
    let band = || geom_core::Indeterminate {
        margin: geom_core::MarginDiag::value(3e-11),
        band: geom_core::Band::new(1e-12, 1e-9).expect("zero < escalate"),
        predicate: Some(geom_brep::PlaneEqRead::Offset.erased()),
        terminal_sliver: false,
    };
    let hit = |name: &StableName| PickHit {
        name: name.clone(),
        node: name.node,
        body: 0,
        t: 1.0,
        point: geom_core::Point3::new(0.0, 0.0, 0.0),
    };
    let instance = RecipeNodeId::new(0, test_utils::refusal::tagged(1));
    vec![
        (
            "ResolveError::Vanished",
            // The upstream name is one `a` cites, said by its kind.
            ResolveError::Vanished {
                name: a.clone(),
                diagnosis: Diagnosis::Cascade { through: b.clone() },
                last_good: None,
            }
            .spoken(doc, tables)
            .to_string(),
        ),
        (
            "ResolveError::NodeGone",
            ResolveError::NodeGone {
                name: a.clone(),
                edit: RecipeEditRef::NodeDeleted { node: a.node },
            }
            .spoken(doc, tables)
            .to_string(),
        ),
        (
            "SelectRefusal::InBand",
            SelectRefusal::InBand {
                name: Box::new(a.clone()),
                read: editor_core::SelectionRead::PlaneDistance,
                source: band(),
            }
            .spoken(doc, tables)
            .to_string(),
        ),
        (
            "SelectRefusal::TiedDisagrees",
            SelectRefusal::TiedDisagrees {
                name: Box::new(a.clone()),
                matched: 1,
                candidates: 3,
            }
            .spoken(doc, tables)
            .to_string(),
        ),
        (
            "SelectRefusal::Unreadable",
            SelectRefusal::Unreadable {
                name: Box::new(a.clone()),
                error: InterrogateError::WholeBody,
            }
            .spoken(doc, tables)
            .to_string(),
        ),
        (
            "NodeErrorKind::CrossingUnverified",
            NodeError {
                node: instance,
                kind: NodeErrorKind::CrossingUnverified {
                    instance,
                    outer: Box::new(face(a)),
                    name: Box::new(b.clone()),
                },
                escalations: Default::default(),
                verdicts: std::sync::Arc::default(),
                marks: std::sync::Arc::default(),
                sym: std::sync::Arc::default(),
                keys: None,
            }
            .spoken(doc, tables)
            .to_string(),
        ),
        (
            "HitTestError::Ambiguous",
            HitTestError::Ambiguous {
                hits: vec![hit(a), hit(b)],
            }
            .spoken(doc, tables)
            .to_string(),
        ),
    ]
}

fn extrude(r: &mut Recorder, profile: RecipeNodeId, distance: f64) -> RecipeNodeId {
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(distance),
        slide: editor_core::straight(),
    })
}

/// A copy of `input` slid `by` in `target`'s own coordinates.
fn moved(
    r: &mut Recorder,
    target: RecipeNodeId,
    input: RecipeNodeId,
    by: [f64; 3],
) -> RecipeNodeId {
    r.against(target, input, &editor_core::Frame::translation(by))
}

fn boolean(r: &mut Recorder, op: BooleanOp, a: RecipeNodeId, b: RecipeNodeId) -> RecipeNodeId {
    r.insert(match op {
        BooleanOp::Subtract => Node::Subtract {
            from: a.into(),
            tool: b.into(),
        },
        BooleanOp::Union => Node::Union {
            members: editor_core::Bodies::spelled(vec![a.into(), b.into()]),
        },
        BooleanOp::Intersect => Node::Intersect {
            members: editor_core::Bodies::spelled(vec![a.into(), b.into()]),
        },
    })
}

fn square(x: f64, y: f64, h: f64) -> Vec<(f64, f64)> {
    vec![
        (x - h, y - h),
        (x + h, y - h),
        (x + h, y + h),
        (x - h, y + h),
    ]
}

const XY: ([f64; 3], [f64; 3]) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);

/// The height a pin's base stands at on its block.
const PIN_Z: f64 = 0.75;

/// A block and a square pin's master, extruded once on its own xy; its
/// copies stand `PIN_Z` up the block.
fn block_and_pin(r: &mut Recorder) -> (RecipeNodeId, RecipeNodeId) {
    let block = r.profile([0.0; 3], XY.0, XY.1, vec![square(2.0, 1.0, 2.0)]);
    let block = extrude(r, block, 1.0);
    let pin = r.profile([0.0; 3], XY.0, XY.1, vec![square(0.5, 0.5, 0.125)]);
    (block, extrude(r, pin, 0.5))
}

/// **Documents built to attack the joins read apart too**: copies of
/// one master carried through chained Subtracts and an n-ary Union,
/// then also unioned on as bosses; a grid of pins (one family over two indices) subtracted and
/// split through the pockets; a profile of four loops, three of them
/// alike, and two profiles of one shape joined by a Boolean and by an
/// n-ary Union; round pins cut, and unioned, by three successive
/// Booleans, a fillet over one pocket's whole rim, and the filleted
/// body unioned twice.
#[test]
fn documents_outside_the_corpus_read_apart_too() {
    let mut docs: Vec<(String, ProfileDoc)> = Vec::new();

    let mut r = Recorder::new();
    let (block, pin) = block_and_pin(&mut r);
    let copies = [0.0, 0.75, 1.5, 2.25].map(|x| moved(&mut r, block, pin, [x, 0.0, PIN_Z]));
    let first = boolean(&mut r, BooleanOp::Subtract, block, copies[0]);
    let second = boolean(&mut r, BooleanOp::Subtract, first, copies[1]);
    let (doc, union) = fixture::union_over(r.doc.clone(), &copies[2..]);
    r.doc = doc;
    let cut = boolean(&mut r, BooleanOp::Subtract, second, union);
    docs.push(("copies".to_owned(), r.doc.clone()));
    let bosses =
        [[0.0, 1.0, PIN_Z + 0.5], [0.75, 1.0, PIN_Z + 0.5]].map(|at| moved(&mut r, block, pin, at));
    let once = boolean(&mut r, BooleanOp::Union, cut, bosses[0]);
    boolean(&mut r, BooleanOp::Union, once, bosses[1]);
    docs.push(("copies and bosses".to_owned(), r.doc.clone()));

    let mut r = Recorder::new();
    let (block, pin) = block_and_pin(&mut r);
    let pin = moved(&mut r, block, pin, [0.0, 0.0, PIN_Z]);
    // A grid of pins: `j` within `i`, one placement over both, and the
    // union of its family.
    let i = r.index("i", Formula::count(3));
    r.push(editor_core::DocEdit::DeclareVar {
        name: editor_core::VarName::from_static("j"),
        def: editor_core::VarDecl::Index {
            count: Formula::count(2),
            after: Some(Formula::var(i, editor_core::Dimension::Count)),
        },
    });
    let j = r.doc.var_named("j").expect("the inner index");
    let slides = [
        fixture::slides_along(i, [1.0, 0.0, 0.0], 0.75),
        fixture::slides_along(j, [0.0, 1.0, 0.0], 1.0),
    ]
    .concat();
    let pins = r.copies(pin, slides);
    let grid = r.insert(Node::Union {
        members: editor_core::Bodies::Family(pins.into()),
    });
    let cut = boolean(&mut r, BooleanOp::Subtract, block, grid);
    let tool = fixture::plane_on(&r.doc, block, [0.0, 0.5, 0.0], [0.0, 1.0, 0.0]);
    r.insert(Node::Split {
        target: cut.into(),
        tool,
    });
    docs.push(("family and split".to_owned(), r.doc.clone()));

    let mut r = Recorder::new();
    let loops = |o: f64| {
        vec![
            square(2.0 + o, 2.0 + o, 2.0),
            square(1.0 + o, 1.0 + o, 0.25),
            square(3.0 + o, 1.0 + o, 0.25),
            square(1.0 + o, 3.0 + o, 0.25),
        ]
    };
    let lower = r.profile([0.0; 3], XY.0, XY.1, loops(0.0));
    let lower = extrude(&mut r, lower, 0.5);
    let upper = r.profile([0.0; 3], XY.0, XY.1, loops(0.1));
    let upper = extrude(&mut r, upper, 0.5);
    let raised = moved(&mut r, lower, upper, [0.0, 0.0, 0.25]);
    boolean(&mut r, BooleanOp::Union, lower, raised);
    let apart =
        [(lower, 0.0), (upper, 0.25)].map(|(at, z)| moved(&mut r, lower, at, [6.0, 0.0, z]));
    let (doc, _) = fixture::union_over(r.doc.clone(), &[apart[0], apart[1], lower]);
    docs.push(("loops and two profiles".to_owned(), doc));

    for op in [BooleanOp::Subtract, BooleanOp::Union] {
        let mut r = Recorder::new();
        let block = r.profile([0.0; 3], XY.0, XY.1, vec![square(2.0, 1.0, 2.0)]);
        let block = extrude(&mut r, block, 1.0);
        let pin = r.insert(Node::Profile(editor_core::ProfileProgram {
            loops: vec![
                editor_core::LoopProgram::circle(0.5, 0.5, 0.2)
                    .expect("a circle")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }));
        let pin = extrude(&mut r, pin, 0.5);
        let copies = [0.0, 1.0, 2.0].map(|x| moved(&mut r, block, pin, [x, 0.0, PIN_Z]));
        let first = boolean(&mut r, op, block, copies[0]);
        let second = boolean(&mut r, op, first, copies[1]);
        let third = boolean(&mut r, op, second, copies[2]);
        let ev = fixture::run(&r.doc, &EvalOptions::default());
        let rim: Vec<StableName> = ev
            .table_at(third)
            .unwrap_or_else(|| panic!("the round pins evaluate: {:?}", corpus::failures(&ev)))
            .iter()
            .map(|(name, _)| name)
            .filter(|name| {
                name.kind == EntityKind::Edge && editor_core::role_leaf(name).node == second
            })
            .cloned()
            .collect();
        assert!(
            !rim.is_empty(),
            "the second pin's rim is named at the third Boolean"
        );
        let fillet = r.insert(Node::fillet(third, len(0.05), rim));
        let twice = [[0.0; 3], [0.0, 5.5, 0.0]].map(|at| moved(&mut r, fillet, fillet, at));
        let (doc, _) = fixture::union_over(r.doc.clone(), &twice);
        docs.push((format!("round pins, {op:?}"), doc));
    }

    docs.push(("glued rim cut by a third block".to_owned(), glued_rim().0));

    let mut alike = Vec::new();
    for (label, doc) in &docs {
        let ev = fixture::run(doc, &EvalOptions::default());
        let failures = corpus::failures(&ev);
        assert!(failures.is_empty(), "[{label}] evaluates: {failures:?}");
        alike.extend(census(label, doc, &ev).alike);
    }
    assert!(
        alike.is_empty(),
        "distinct names of one table are said alike:\n{}",
        alike.join("\n")
    );
}

/// The three-block glued rim (`fixture::glued_rim`, glued flush) as
/// one document, and its union.
fn glued_rim() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("name_words_glued_rim", geom_core::Tol::witness());
    let (doc, members) = fixture::glued_rim(0.0)(doc);
    fixture::union_over(doc, &members)
}

/// **Each seam in a run of seams is said by its two faces**, in full
/// and within the evaluation alike: the three-block glued rim, where
/// `c`'s wall cuts the rim of `b` glued on `a`, holds two vertices that
/// are each the run of three seams and share the seam of `a`'s top and
/// `c`'s wall. Said within the evaluation, a seam said as "an edge"
/// says nothing of where the vertex is, and two such runs differ only
/// in the seams the detail opened.
#[test]
fn a_run_of_seams_says_each_seam_by_its_faces() {
    let (doc, u) = glued_rim();
    let ev = fixture::run(&doc, &EvalOptions::default());
    let full = Speaker::of(&doc);
    let within = full.within(&ev);
    let runs: Vec<StableName> = fixture::table(&ev, u)
        .iter()
        .map(|(name, _)| name)
        .filter(|name| {
            matches!(name.path.as_slice(), [RoleSeg::EdgeCrossing(run)]
                if run.len() == 3
                    && run.iter().all(|l| matches!(l.line.path.as_slice(), [RoleSeg::Seam { .. }])))
        })
        .cloned()
        .collect();
    assert_eq!(
        runs.len(),
        2,
        "two vertices are runs of three seams: {runs:?}"
    );
    for (form, by) in [("in full", full), ("within the evaluation", within)] {
        let said: Vec<String> = runs
            .iter()
            .map(|n| editor_core::test_support::text(by.at(u).name(n)))
            .collect();
        for s in &said {
            assert_eq!(
                s.matches("the seam of ").count(),
                3,
                "{form}: each seam is said by its faces: {s}"
            );
            assert!(
                !s.contains("an edge"),
                "{form}: no seam is said as an edge: {s}"
            );
        }
        assert_ne!(said[0], said[1], "{form}: the two runs read apart");
    }
}

/// **A kept name spoken again after its step was dropped says the step
/// by its tag**, never the row it sat at, which is now another step's;
/// a kept step that only moved is said at its new row. Either way the
/// name reads as it would spoken fresh from the new document.
#[test]
fn respoken_after_a_dropped_step() {
    use crate::corpus::reshaped_rod::{CREASE, bump_ids, lateral_edge, rod_ids, rod_loop};
    use editor_core::{
        DocEdit, Node, ProfileDoc, ProfileProgram, ProfileVertexRef, RoleSeg, apply,
    };

    let tol = fixture::tol();
    let doc = ProfileDoc::empty_derived("respoken-after-a-dropped-step", tol);
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![rod_loop(false).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, rod) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: fixture::len(2.0),
            slide: editor_core::straight(),
        },
    );
    let crease = lateral_edge(&doc, rod, CREASE);
    let [RoleSeg::LateralEdge(ProfileVertexRef::Piece { step, .. })] = crease.path.as_slice()
    else {
        panic!("the crease is a lateral edge over a step's piece: {crease:?}");
    };
    let row = rod_ids(&doc, profile)
        .iter()
        .position(|id| id == step)
        .expect("the plain rod draws the crease's step");
    let kept = doc.spoken_name(&crease);
    let said = editor_core::test_support::said_text(&kept);
    assert!(
        said.contains(&format!("loop 0 step {row} ")),
        "spoken from the plain rod, the step is its row: {said}"
    );
    let reshape = |drop: bool| {
        let mut ids = bump_ids(&doc, profile);
        if drop {
            let at = ids[0]
                .iter()
                .position(|id| *id == Some(*step))
                .expect("the bump keeps the crease's step");
            ids[0][at] = None;
        }
        apply(
            &doc,
            &DocEdit::SetProgram {
                node: profile,
                loops: vec![rod_loop(true).into()],
                ids,
                fresh: Vec::new(),
            },
            tol,
        )
        .expect("the reshaping applies")
        .doc
    };

    let dropped = reshape(true);
    let respoken = editor_core::test_support::said_text(&kept.respoken(&dropped));
    assert!(
        !respoken.contains(&format!("loop 0 step {row} ")),
        "a dropped step keeps no row another step now holds: {respoken}"
    );
    assert!(
        respoken.contains(&format!("the profile step {step}")),
        "a dropped step is said by its tag: {respoken}"
    );
    assert_eq!(
        respoken,
        editor_core::test_support::said_text(&dropped.spoken_name(&crease))
    );

    let moved = reshape(false);
    let respoken = editor_core::test_support::said_text(&kept.respoken(&moved));
    assert!(
        respoken.contains(&format!("loop 0 step {} ", row + 2)),
        "a kept step that moved is said at its new row: {respoken}"
    );
    assert_eq!(
        respoken,
        editor_core::test_support::said_text(&moved.spoken_name(&crease))
    );
}

/// **Each Boolean's B join says its operation**: a pin cut in, joined
/// and intersected at a Boolean of each operation, every name the
/// Boolean carries through its B saying the operation and the node.
#[test]
fn each_boolean_join_says_its_operation() {
    for (op, verb, noun) in [
        (BooleanOp::Subtract, "cut in", "Subtract"),
        (BooleanOp::Union, "joined", "Union"),
        (BooleanOp::Intersect, "intersected", "Intersect"),
    ] {
        let mut r = Recorder::new();
        let (block, pin) = block_and_pin(&mut r);
        let pin = moved(&mut r, block, pin, [0.0, 0.0, PIN_Z]);
        let at = boolean(&mut r, op, block, pin);
        let ev = fixture::run(&r.doc, &EvalOptions::default());
        let table = ev
            .table_at(at)
            .unwrap_or_else(|| panic!("{op:?} evaluates: {:?}", corpus::failures(&ev)));
        let by = Speaker::of(&r.doc);
        let pin_read = fixture::out(&r.doc, pin);
        // A member's join also says the read it came in through; a
        // subtract's tool is its one cut-in read, said by the verb alone.
        let from = match op {
            BooleanOp::Subtract => String::new(),
            BooleanOp::Union | BooleanOp::Intersect => {
                format!(" from Place {}", test_utils::refusal::tag(pin.0.digest()))
            }
        };
        let join = format!(
            ", {verb} at {noun} {}{from}",
            test_utils::refusal::tag(at.0.digest())
        );
        let through_b: Vec<String> = table
            .iter()
            .map(|(name, _)| name)
            .filter(|name| {
                matches!(
                    name.path.as_slice(),
                    [RoleSeg::From { read, .. }] if *read == pin_read
                )
            })
            .map(|name| editor_core::test_support::text(by.at(at).name(name)))
            .collect();
        assert!(
            !through_b.is_empty(),
            "{op:?}: the pin's faces come through B"
        );
        for said in &through_b {
            assert!(said.ends_with(&join), "{op:?}: {said}");
        }
    }
}

/// **`LeafRole::nodes` names the feature and each node a join says**,
/// and no node a carry leaves unsaid: a face joined in at a union or
/// cut in at a subtract names the boolean, a face carried through a
/// subtract's `from` — the body's own continuation, said in the
/// feature's words alone — does not, and a name with no path names its
/// own node. The viewer says which node a pick is on only where this
/// list does not hold it (`viewer::nodes::PickedName`).
#[test]
fn leaf_role_nodes_name_the_feature_and_each_join() {
    for op in [BooleanOp::Subtract, BooleanOp::Union] {
        let mut r = Recorder::new();
        let (block, pin) = block_and_pin(&mut r);
        let pin = moved(&mut r, block, pin, [0.0, 0.0, PIN_Z]);
        let at = boolean(&mut r, op, block, pin);
        let ev = fixture::run(&r.doc, &EvalOptions::default());
        let table = ev
            .table_at(at)
            .unwrap_or_else(|| panic!("{op:?} evaluates: {:?}", corpus::failures(&ev)));
        let by = Speaker::of(&r.doc);
        let through = |read, made: RecipeNodeId| {
            table
                .iter()
                .map(|(name, _)| name)
                .find(|name| match name.path.as_slice() {
                    [RoleSeg::From { read: r, .. }] => *r == read,
                    // A subtract passes on the names of its `from`.
                    [_] => name.kind == EntityKind::Face && name.node == made,
                    _ => false,
                })
                .unwrap_or_else(|| panic!("{op:?}: a face comes through {read:?}"))
                .clone()
        };
        let (a, b) = (
            through(fixture::out(&r.doc, block), block),
            through(fixture::out(&r.doc, pin), pin),
        );
        let nodes = |name: &StableName| editor_core::leaf_role(name).nodes(by.at(at));
        let feature = |name: &StableName| editor_core::role_leaf(name).node;
        assert_eq!(
            nodes(&b),
            [feature(&b), at],
            "{op:?}: the joined member's face names its feature, then the boolean"
        );
        let a_nodes = match op {
            // A subtract's `from` is the body's continuation, said
            // nowhere in the words.
            BooleanOp::Subtract => vec![feature(&a)],
            _ => vec![feature(&a), at],
        };
        assert_eq!(nodes(&a), a_nodes, "{op:?}: the first operand's face");
    }
    let bare = StableName {
        kind: EntityKind::Face,
        node: RecipeNodeId::new(0, 7),
        path: Vec::new(),
    };
    assert_eq!(
        editor_core::leaf_role(&bare).nodes(Speaker::TAG.unread()),
        [RecipeNodeId::new(0, 7)],
        "a name with no path is said as its own node's"
    );
}

/// **Two copies of one body read apart where a sentence names a face of
/// each**: the copies' faces carry names alike, since a name says the
/// node that made it and not the node holding it, so the pick's tie
/// says each face's node.
#[test]
fn two_copies_of_one_body_read_apart_where_a_sentence_names_both() {
    let mut r = Recorder::new();
    let block = r.profile([0.0; 3], XY.0, XY.1, vec![square(0.5, 0.5, 0.5)]);
    let block = extrude(&mut r, block, 1.0);
    let one = moved(&mut r, block, block, [0.0, 0.0, 0.0]);
    let two = moved(&mut r, block, block, [0.5, 0.0, 0.0]);
    let doc = r.doc;
    let ev = fixture::run(&doc, &EvalOptions::default());
    // The copies' end caps carry one name: the extrude's.
    let face = fixture::fname(
        block,
        editor_core::test_support::cap_role(
            &doc,
            block,
            editor_core::CapEnd::End,
            geom_core::Tol::witness(),
        ),
    );
    let by = Speaker::of(&doc).within(&ev);
    let (at_one, at_two) = (
        editor_core::test_support::node_text(&doc.spoken(one)),
        editor_core::test_support::node_text(&doc.spoken(two)),
    );
    let hit = |node| PickHit {
        name: face.clone(),
        node,
        body: 0,
        t: 1.0,
        point: geom_core::Point3::new(0.0, 0.0, 0.0),
    };
    let tie = HitTestError::Ambiguous {
        hits: vec![hit(one), hit(two)],
    }
    .spoken(&doc, &ev);
    let said = editor_core::test_support::text(by.at(one).name(&face));
    assert!(
        tie.to_string().contains(&format!("{said} on {at_one}"))
            && tie.to_string().contains(&format!("{said} on {at_two}")),
        "each face is said with the copy holding it: {tie}"
    );
}

/// How many faces `node`'s table names that `node` itself heads.
fn own_faces(ev: &editor_core::Evaluation<f64>, node: editor_core::RecipeNodeId) -> usize {
    ev.table_at(node).map_or(0, |t| {
        t.iter()
            .filter(|(name, _)| name.node == node && name.kind == EntityKind::Face)
            .count()
    })
}

/// **A failed row said within the largest corpus table costs no search
/// again**: the tree says a failed node's row every frame, and the
/// detail each name is said at is worked out once per table. Measured
/// on the corpus's largest table: the first saying pays the table's
/// search, every later one says words alone.
#[test]
fn a_failed_row_said_within_the_largest_table_is_cheap_again() {
    let mut docs = corpus::documents();
    docs.push(corpus::cup::document());
    docs.push(corpus::vessel::document());
    let (doc, ev, node) = docs
        .iter()
        .map(|d| (&d.doc, fixture::run(&d.doc, &EvalOptions::default())))
        .filter_map(|(doc, ev)| {
            let node = doc
                .ids()
                .iter()
                .copied()
                .filter(|&id| ev.value(id).is_some())
                .max_by_key(|&id| own_faces(&ev, id))?;
            Some((doc, ev, node))
        })
        // The largest table of faces a node names itself: a copy's
        // table is its source's names (D′3), which it does not head.
        .max_by_key(|(_, ev, node)| own_faces(ev, *node))
        .expect("the corpus evaluates");
    let faces: Vec<StableName> = ev
        .table_at(node)
        .expect("the largest table's node")
        .iter()
        .map(|(name, _)| name.clone())
        .filter(|name| name.node == node && name.kind == EntityKind::Face)
        .collect();
    let row = |a: &StableName, b: &StableName| {
        NodeError {
            node,
            kind: NodeErrorKind::CrossingUnverified {
                instance: node,
                outer: Box::new(FaceName::new(a.clone()).expect("a face")),
                name: Box::new(b.clone()),
            },
            escalations: Default::default(),
            verdicts: std::sync::Arc::default(),
            marks: std::sync::Arc::default(),
            sym: std::sync::Arc::default(),
            keys: None,
        }
        .spoken(doc, &ev)
    };
    let (a, b) = (&faces[0], &faces[faces.len() - 1]);
    let first = Instant::now();
    let said = row(a, b);
    let first = first.elapsed();
    const FRAMES: u32 = 60;
    let again = Instant::now();
    for _ in 0..FRAMES {
        assert_eq!(row(a, b), said, "the row says the same words each frame");
    }
    let again = again.elapsed() / FRAMES;
    println!(
        "{} names in the largest table: the first saying {first:?}, each later one {again:?}",
        ev.table_at(node).map_or(0, |t| t.iter().count())
    );
    assert!(
        again * 4 < first,
        "a later saying searches the table again: the first took {first:?}, each later one \
         {again:?}"
    );
}
