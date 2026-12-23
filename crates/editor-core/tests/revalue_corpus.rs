//! **No computed value re-enters the symbolic lane as a constant**
//! (FORK-S4F; ERROR-DESIGN E12; `work/intent/a-computed-value-re-enters-as-a-constant.md`).
//!
//! A symbolic `Zero` is a theorem about the DAG its decision saw, and
//! that DAG is the computation only while every computed value stays in
//! the scalar. A value read out to `f64` and re-entered through
//! `Real::from_f64` is a constant where the computation had a function
//! of the variables, and a `Zero` over it is a theorem about the wrong
//! function.
//!
//! The row: every corpus document is evaluated at `Sym<f64>` with EVERY
//! continuous free variable a symbol, twice — at its nominal (`p0`) and
//! with each variable moved by its own small offset (`p1`). Each
//! decision the `p0` build took has its margin's DAG re-valued at `p1`
//! (`geom_core::sym::revalue`), each node numbered as `Sym<f64>`
//! numbered it (EX2), and compared bit for bit with the margin the `p1` build decided. Where
//! the DAG is the computation the two are the same bits; a constant
//! that should have moved stays where `p0` put it, and they differ.
//!
//! A DAG that reaches an opaque value (`Real::from_computed`, an unnamed
//! axis) re-values to nothing and is counted, not compared: no identity
//! is proved over it either.
//!
//! Every build runs in the coincidence door's own replay session
//! ([`editor_core::coincide::with_replay_session`]: deferring, at the
//! door's budget), so the instrument reads exactly what
//! the door replays
//! (`the_instrument_and_the_door_replay_in_one_session`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-core/src/sym.rs",
    "crates/geom-core/src/sym/",
    "crates/geom-core/src/real.rs",
    "crates/geom/src/",
    "crates/geom-brep/src/",
    "crates/topo/src/",
    "crates/sweep/src/",
    "crates/editor-core/src/",
    "crates/editor-core/tests/corpus/",
    "crates/editor-core/tests/fixture/",
];

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::{CancelToken, EvalOptions, Evaluation, FreeVar, ProfileDoc, VarId, evaluate};
use geom_core::sym::revalue::{Decision, record, revalue};
use geom_core::{ParamSymbol, Sym, Tol};

use crate::corpus;

/// The relative move a variable takes at `p1`: small enough that the
/// two builds take the same decisions (asserted). It is `100·ε`, `1e-7`
/// at the default ε, so it stands where it does against the predicates'
/// zero bands at every ε the CI runs: those bands scale with ε, and a
/// move fixed in meters would sit inside a wide band at a coarse ε (an
/// exact zero moved by it no longer flips) and outside a narrow one at a
/// fine ε. So what flips, and where two builds part, is the same at every
/// ε; how many margins change their bits under the move is not
/// ([`holds_until_parting`]'s floors).
fn step() -> f64 {
    1.0e-7 * (Tol::witness().eps() / geom_core::tolerance::DEFAULT_EPS)
}

/// How the variables move from `p0` to `p1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Move {
    /// Each by its own multiple of [`step`], so no two move in step.
    Apart,
    /// All by the same relative [`step`], a zero one not at all: two
    /// variables of equal value stay equal, so a coincidence the
    /// document holds by value (a kiss, a flush seat) holds at `p1` too.
    /// The fallback for a document whose branches [`Move::Apart`]
    /// moves, and the pinned move of two gating rows (`plate_param`,
    /// `boss_union`), each saying why. On a document of
    /// lengths it is a dilation — of every length, the profile's
    /// included — so a
    /// laundered quantity that depends only on ratios of the variables
    /// (an angle, a unit normal's component, a fraction of a domain)
    /// does not move under it: a row pinned in step has no coverage of
    /// those past its apart move's parting, an open item, and before it
    /// an apart row holds the document ([`holds_until_parting`]).
    InStep,
}

/// What one document's comparison found.
#[derive(Default, Debug)]
struct Found {
    /// Decisions the two builds took, in step.
    compared: usize,
    /// Decisions whose margin moved between `p0` and `p1` AND re-valued
    /// — the row's power: a margin that moved but went opaque proves
    /// nothing, and neither does a document where nothing moved.
    moved: usize,
    /// Decisions whose DAG, re-valued at `p0` itself, is not the `p0`
    /// build's own bits: `revalue` has drifted from how `Sym` builds.
    drifted: usize,
    /// Decisions whose DAG reached an opaque value.
    opaque: usize,
    /// Decisions the `p0` build's numeric channel left indeterminate
    /// over a real margin: where a session that discharges as it
    /// decides could prove `Zero` ([`session`]).
    escalated: usize,
    /// Predicates whose re-valued margin is not the `p1` build's.
    laundered: BTreeSet<&'static str>,
    /// The same, after a decision the builds answered with different
    /// signs: possibly two margins under one name ([`tally`]).
    after_flip: BTreeSet<&'static str>,
    /// Every decision the builds answered with different signs: its
    /// index (from 1), predicate, and margin at `p0` and at `p1`.
    flips: Vec<(usize, &'static str, f64, f64)>,
    /// How the variables moved.
    mode: Option<Move>,
    /// Every predicate the `p0` build decided, with its count.
    seen: BTreeMap<&'static str, usize>,
    /// Where the two builds parted, when the census compared only the
    /// decisions before it: (decisions in common, decisions at `p0`,
    /// the `p0` predicate at the first difference).
    parted: Option<(usize, usize, &'static str)>,
    /// The checks paired and re-valued ([`compare_decisions`]): they
    /// align apart from the choices, and their launderings count in
    /// `laundered` with the rest.
    checks: usize,
    /// The embedding question's decisions compared ([`compare_question`]),
    /// each ask up to its first parting. A laundering among them counts
    /// in `laundered` with the rest.
    asked: usize,
    /// Where each of its asks parted, for [`ties`].
    asks_parted: Vec<AskParted>,
}

/// Where the two builds' walks of one ask of the embedding question stop
/// being comparable.
#[derive(Debug, Clone, Copy, PartialEq)]
struct AskParted {
    /// The decision, from 1 along the ask, and how many `p0` took in it.
    at: (usize, usize),
    /// The `p0` build's predicate there.
    predicate: &'static str,
    /// The margins at `p0` and `p1` of a decision answered with two
    /// signs; `None` where the builds took different decisions with no
    /// such answer before them.
    margins: Option<(f64, f64)>,
}

fn continuous_vars(doc: &ProfileDoc) -> Vec<(VarId, f64)> {
    doc.free_vars()
        .filter_map(|(id, p)| match *p {
            FreeVar::Continuous { value, .. } => Some((id, value)),
            _ => None,
        })
        .collect()
}

fn offsets(vars: &[(VarId, f64)], mode: Move) -> BTreeMap<VarId, f64> {
    vars.iter()
        .enumerate()
        .map(|(i, &(id, value))| {
            let step = step();
            let d = match mode {
                Move::Apart if value == 0.0 => step,
                Move::Apart => step * value.abs() * (1.0 + 0.37 * i as f64),
                Move::InStep => step * value,
            };
            (id, d)
        })
        .collect()
}

fn options(offsets: &BTreeMap<VarId, f64>) -> EvalOptions {
    let axes = offsets
        .iter()
        .map(|(id, &d)| (*id, BoxAxis::Varying { lo: d, hi: d }))
        .collect();
    EvalOptions {
        param_box: Some(Arc::new(ParamBox::from_axes(axes))),
        ..EvalOptions::default()
    }
}

/// A unit row's session: the door's replay session
/// ([`editor_core::coincide::with_replay_session`]), opened for its
/// tier and recorder alone. A unit row evaluates no document, so the
/// options the session hands over are not read.
fn session<R>(f: impl FnOnce() -> R) -> R {
    editor_core::coincide::with_replay_session(EvalOptions::default(), |_| f()).0
}

/// `doc`'s decisions under the box `at`, in the door's replay session
/// ([`editor_core::coincide::with_replay_session`]): the
/// instrument reads exactly what the door replays.
fn replayed<R>(
    at: &BTreeMap<VarId, f64>,
    f: impl FnOnce(&EvalOptions) -> R,
) -> (R, geom_core::SymCounts) {
    editor_core::coincide::with_replay_session(options(at), f)
}

fn build(doc: &ProfileDoc, opts: &EvalOptions) -> Vec<Decision> {
    record(|| {
        let ev: Evaluation<Sym<f64>> =
            evaluate(doc, None, &CancelToken::new(), opts, Tol::witness());
        ev.order.len()
    })
    .1
}

/// The comparison under [`Move::Apart`], or under [`Move::InStep`]
/// where the first moves a branch.
fn compare(name: &str, doc: &ProfileDoc) -> Found {
    compare_moved(doc, Move::Apart, false)
        .or_else(|| compare_moved(doc, Move::InStep, false))
        .unwrap_or_else(|| {
            panic!(
                "{name}: the builds at p0 and p1 took different decisions under both moves — \
                 the move changed a branch"
            )
        })
}

/// The census's reading of a document whose branches both moves
/// change: the decisions before the first difference, which the two
/// builds took along one path, under whichever move keeps more of them.
/// Weaker than [`compare`] — a branch taken without a decision before
/// that point would show here as a laundering — and never a gating row.
fn compare_prefix(doc: &ProfileDoc) -> Found {
    let a = compare_moved(doc, Move::Apart, true).expect("a prefix comparison always answers");
    let b = compare_moved(doc, Move::InStep, true).expect("a prefix comparison always answers");
    if a.compared >= b.compared { a } else { b }
}

/// `decisions` split into the choices and the checks
/// ([`geom_core::scope::Role`]): another sign of a check can only make
/// the build refuse, and both builds built, so a check cannot part or
/// flip a document's row.
fn streams(decisions: &[Decision]) -> (Vec<Decision>, Vec<Decision>) {
    decisions
        .iter()
        .cloned()
        .partition(|d| d.role == geom_core::scope::Role::Choice)
}

/// The ledger row the embedding question's walk is unlogged under
/// (`docs/predicate-dimension-audit.md`), which the recorder tags its
/// decisions with.
const QUESTION: &str = "F41";

/// `decisions` split into the build's and the embedding question's, one
/// stream for each ask, with where along the record the ask began. The
/// question is asked of a body already built and can only refuse it, so
/// its decisions are checks ([`geom_core::scope::Role::Check`]); one
/// recorded as a choice stays with the build's, and parts them.
fn asks(decisions: &[Decision]) -> (Vec<Decision>, Vec<(usize, Vec<Decision>)>) {
    let mut build = Vec::new();
    let mut asks: Vec<(usize, Vec<Decision>)> = Vec::new();
    let mut open = None;
    for (at, d) in decisions.iter().enumerate() {
        match d.unlogged {
            Some(run) if run.row == QUESTION && d.role == geom_core::scope::Role::Check => {
                if open != Some(run.run) {
                    asks.push((at, Vec::new()));
                    open = Some(run.run);
                }
                asks.last_mut().expect("an ask is open").1.push(d.clone());
            }
            _ => build.push(d.clone()),
        }
    }
    (build, asks)
}

/// The asks of the embedding question the two builds put to one body:
/// those before the choice the builds part at, every ask where they do
/// not. `common` is how many choices they took alike.
///
/// **Each ask is read up to its first parting**: the first decision the
/// builds answer with different signs, or take by another predicate. The
/// walk picks its next cell off such an answer, so past it the two walks
/// read different cells and no later pair is known to be one decision. A
/// constant that should have moved, first read past that point, goes
/// uncounted: the loss of not reading a walk's cells by name. The parting
/// itself is held to be a tie ([`ties`]).
fn compare_question(
    found: &mut Found,
    [p0, p1]: [&[Decision]; 2],
    common: usize,
    env0: &dyn Fn(ParamSymbol) -> Option<f64>,
    env: &dyn Fn(ParamSymbol) -> Option<f64>,
) {
    let before = |all: &[Decision]| -> Vec<Vec<Decision>> {
        let parting = (all.iter().enumerate())
            .filter(|(_, d)| d.role == geom_core::scope::Role::Choice)
            .nth(common)
            .map_or(all.len(), |(at, _)| at);
        (asks(all).1.into_iter())
            .filter(|(at, _)| *at < parting)
            .map(|(_, ask)| ask)
            .collect()
    };
    let (a0, a1) = (before(p0), before(p1));
    if found.parted.is_none() {
        assert_eq!(
            a0.len(),
            a1.len(),
            "builds in step asked the embedding question a different number of times"
        );
    }
    for (a, b) in a0.iter().zip(&a1) {
        let alike = in_step(a, b);
        let turned = (a.iter().zip(b).take(alike)).position(|(x, y)| x.sign != y.sign);
        let read = turned.map_or(alike, |k| k + 1);
        let mut ask = Found::default();
        tally(&mut ask, a, b, read, env0, env);
        found.asked += ask.compared;
        found.drifted += ask.drifted;
        found.escalated += ask.escalated;
        found.laundered.extend(ask.laundered);
        if let Some(k) = turned {
            found.asks_parted.push(AskParted {
                at: (k + 1, a.len()),
                predicate: a[k].predicate,
                margins: a[k].value.zip(b[k].value),
            });
        } else if alike < a.len().max(b.len()) {
            found.asks_parted.push(AskParted {
                at: (alike + 1, a.len()),
                predicate: a.get(alike).map_or("<end>", |d| d.predicate),
                margins: None,
            });
        }
    }
}

/// The rows' documents whose build takes no decision inside the
/// embedding question, held exactly by [`question_holds`]: a pair of
/// plane faces is often cleared with none, and a document may finish no
/// body.
const NOTHING_ASKED: [&str; 5] = [
    "declared_tangency",
    "die_chamfer",
    "heat_sink_fins",
    "loft_prism",
    "measured_web",
];

/// [`ties`] over a row's document, or no decision compared where the
/// document is one of [`NOTHING_ASKED`].
fn question_holds(name: &str, doc: &ProfileDoc, found: &Found) {
    if NOTHING_ASKED.contains(&name) {
        assert_eq!(
            found.asked, 0,
            "{name}: the build now decides inside the embedding question: take the document off \
             the list ({found:?})"
        );
        return;
    }
    let moved = found.mode.expect("a comparison names its move");
    if let Err(why) = ties(found, reach(doc, moved)) {
        panic!("{name}: {why} ({found:?})");
    }
}

/// **The embedding question was compared, and each ask parted at a tie
/// alone**: a decision whose margin is within `reach` of zero at both
/// builds, `reach` being how far the variables moved all together. A
/// margin past it answered with another sign was not turned by the move,
/// and walks that part with no answer turned took a branch the record
/// does not hold.
fn ties(found: &Found, reach: f64) -> Result<(), String> {
    if found.asked == 0 {
        return Err("no decision of the embedding question was compared".into());
    }
    let tie =
        |p: &&AskParted| (p.margins).is_some_and(|(v0, v1)| v0.abs() <= reach && v1.abs() <= reach);
    match found.asks_parted.iter().find(|p| !tie(p)) {
        None => Ok(()),
        Some(p) => Err(format!(
            "the embedding question parted at no tie, past a reach of {reach:e}: {p:?}"
        )),
    }
}

/// How far the variables of `doc` moved all together under `mode`: the
/// tie bound of [`ties`].
fn reach(doc: &ProfileDoc, mode: Move) -> f64 {
    offsets(&continuous_vars(doc), mode)
        .values()
        .map(|d| d.abs())
        .sum()
}

/// The two builds' decisions compared: the choices aligned
/// ([`in_step`]) and read ([`tally`]); `None` where they part, unless
/// `prefix`. The checks are paired among themselves, up to their own
/// first difference, and re-valued as the choices are: a laundering
/// among them counts in `laundered`, while one of their flips, and what
/// follows it, parts and flips nothing. Past that difference a build may
/// have checked something the other did not (a ray aimed elsewhere),
/// and nothing on the record says which reading a decision belongs to,
/// so no later pair is known to be one decision
/// (`work/honejoin/revalue-pairs-the-ray-casters-decisions-only-to-their-first-difference.md`).
/// The embedding question's are checks too, each ask compared as a
/// stream of its own ([`compare_question`]), so a tie inside its walk
/// ends the reading of that ask and of no other check.
fn compare_decisions(
    p0: &[Decision],
    p1: &[Decision],
    prefix: bool,
    env0: &dyn Fn(ParamSymbol) -> Option<f64>,
    env: &dyn Fn(ParamSymbol) -> Option<f64>,
) -> Option<Found> {
    let ((d0, f0), (d1, f1)) = (streams(&asks(p0).0), streams(&asks(p1).0));
    let common = in_step(&d0, &d1);
    let parts = common < d0.len().max(d1.len());
    if parts && !prefix {
        return None;
    }
    let mut found = Found {
        parted: parts.then(|| {
            let at = d0.get(common).map_or("<end>", |d| d.predicate);
            (common, d0.len(), at)
        }),
        ..Found::default()
    };
    tally(&mut found, &d0, &d1, common, env0, env);
    let mut reader = Found::default();
    tally(&mut reader, &f0, &f1, in_step(&f0, &f1), env0, env);
    found.checks = reader.compared;
    found.drifted += reader.drifted;
    // A check the f64 channel escalated is as much a gate failure as a
    // choice: tier 3's readings are checks, and a row's `escalated == 0`
    // holds them too.
    found.escalated += reader.escalated;
    found.laundered.extend(reader.laundered);
    compare_question(&mut found, [p0, p1], common, env0, env);
    Some(found)
}

/// How many decisions the two builds took by the same predicate.
fn in_step(p0: &[Decision], p1: &[Decision]) -> usize {
    p0.iter()
        .zip(p1)
        .take_while(|(a, b)| a.predicate == b.predicate)
        .count()
}

/// Reads the first `common` decisions of the two builds into `found`:
/// each `p0` margin re-valued at `p0` (`env0`, the drift self-check)
/// and at `p1` (`env`) against the `p1` build's. A mismatch is a
/// laundering, or, once an EARLIER decision was answered with another
/// sign at `p1`, kept apart in `after_flip`: past a flip the builds may
/// decide one predicate over two margins. A flip parts nothing itself.
fn tally(
    found: &mut Found,
    p0: &[Decision],
    p1: &[Decision],
    common: usize,
    env0: &dyn Fn(ParamSymbol) -> Option<f64>,
    env: &dyn Fn(ParamSymbol) -> Option<f64>,
) {
    let mut flipped = None;
    for (k, (a, b)) in p0.iter().zip(p1).take(common).enumerate() {
        found.compared += 1;
        // A NaN margin is a domain violation, which no session
        // discharges.
        if a.sign.is_none() && !a.value.is_some_and(f64::is_nan) {
            found.escalated += 1;
        }
        *found.seen.entry(a.predicate).or_default() += 1;
        let (v0, v1) = (a.value.expect("Sym<f64>"), b.value.expect("Sym<f64>"));
        let same = |x: f64, y: f64| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan());
        if revalue(a.node, env0).is_some_and(|r| !same(r, v0)) {
            found.drifted += 1;
        }
        match revalue(a.node, env) {
            None => found.opaque += 1,
            Some(r) => {
                if !same(v0, v1) {
                    found.moved += 1;
                }
                if !same(r, v1) {
                    let after = flipped.is_some();
                    if std::env::var_os("REVALUE_DETAIL").is_some() {
                        eprintln!(
                            "  {} #{} {}: p0 {v0:e}, re-valued {r:e}, p1 {v1:e}{}",
                            if after { "after_flip" } else { "laundered" },
                            k + 1,
                            a.predicate,
                            flipped.map_or(String::new(), |(f, p)| format!(" (flip #{f} {p})"))
                        );
                    }
                    if after {
                        found.after_flip.insert(a.predicate);
                    } else {
                        found.laundered.insert(a.predicate);
                    }
                }
            }
        }
        if a.sign != b.sign {
            found.flips.push((k + 1, a.predicate, v0, v1));
            if flipped.is_none() {
                flipped = Some((k + 1, a.predicate));
            }
        }
    }
}

/// `None` when the two builds did not take the same decisions, unless
/// `prefix`, which compares the decisions before the first difference.
fn compare_moved(doc: &ProfileDoc, mode: Move, prefix: bool) -> Option<Found> {
    let vars = continuous_vars(doc);
    let at_p1 = offsets(&vars, mode);
    let at_p0: BTreeMap<VarId, f64> = at_p1.keys().map(|id| (*id, 0.0)).collect();
    let env_at = |at: &BTreeMap<VarId, f64>| -> BTreeMap<ParamSymbol, f64> {
        at.iter()
            .map(|(id, d)| (ParamSymbol::new(id.0.digest()), *d))
            .collect()
    };
    let (env, env0) = (env_at(&at_p1), env_at(&at_p0));
    let p1 = replayed(&at_p1, |opts| build(doc, opts)).0;
    replayed(&at_p0, |opts| {
        let p0 = build(doc, opts);
        compare_decisions(&p0, &p1, prefix, &|s| env0.get(&s).copied(), &|s| {
            env.get(&s).copied()
        })
        .map(|found| Found {
            mode: Some(mode),
            ..found
        })
    })
    .0
}

/// One gating row: the document's decisions re-value to the `p1`
/// build's except at the predicates `owed` names, each with the work
/// item that owes its fix — a laundering found and not yet fixed is a
/// pinned red, never a skip. A fix moves the pin.
///
/// `flips` is the same for a decision the builds answer with different
/// signs: the flipping decisions' predicates IN ORDER, each with its
/// item. They are held exactly, given or not: the row reds when an owed
/// flip goes and when any other decision flips, under any name, so a row
/// that names none owes none.
///
/// `after` names the predicates that may re-value away from the `p1`
/// build after an owed flip. It is an upper bound: a named after-flip
/// predicate may be absent, because its re-valued bits depend on the step
/// (past a flip `p1` builds on the other branch, and a rounding-level
/// margin there matches `p1`'s bits or not as [`step`], and so ε, moves);
/// an unnamed one fails.
fn holds(
    name: &str,
    mode: Move,
    floor: usize,
    owed: &[(&str, &str)],
    flips: &[(&str, &str)],
    after: &[&str],
) {
    let cd = corpus::documents()
        .into_iter()
        .find(|cd| cd.name == name)
        .unwrap_or_else(|| panic!("{name} is not a corpus document"));
    let found = compare(name, &cd.doc);
    question_holds(name, &cd.doc, &found);
    assert_eq!(
        found.drifted, 0,
        "{name}: a decision's DAG re-valued at p0 is not the p0 build's own bits — revalue no \
         longer computes an op as Sym builds it (EX2) ({found:?})"
    );
    assert_eq!(
        found.mode,
        Some(mode),
        "{name}: the row compared under another move than its pin — under the in-step move a \
         laundered quantity that depends only on ratios of the variables does not move, so a \
         row's move is pinned and a change of it is read ({found:?})"
    );
    assert_eq!(
        found.escalated, 0,
        "{name}: a decision the f64 channel escalated, where a session that discharges as it \
         decides could prove Zero and take another branch than this deferring one ({found:?})"
    );
    assert!(
        found.moved >= floor,
        "{name}: {} margins moved and re-valued, under the row's floor of {floor} — the row \
         compares less than it did ({found:?})",
        found.moved
    );
    let want: BTreeSet<&str> = owed.iter().map(|(p, _)| *p).collect();
    let got: BTreeSet<&str> = found.laundered.iter().copied().collect();
    assert_eq!(
        got, want,
        "{name}: the predicates whose margin re-values away from the p1 build (laundered: a \
         computed value re-entered as a constant) — {found:?}"
    );
    for (_, item) in flips {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(item);
        assert!(
            path.is_file(),
            "{name}: the owed flip's item {item} is no file"
        );
    }
    let got: Vec<&str> = found.flips.iter().map(|(_, p, _, _)| *p).collect();
    let want: Vec<&str> = flips.iter().map(|(p, _)| *p).collect();
    assert_eq!(
        got, want,
        "{name}: the decisions the builds answered with different signs are not the owed \
         ones, in order ({flips:?}) — a row owes none unless it names them — {found:?}"
    );
    let want_after: BTreeSet<&str> = after.iter().copied().collect();
    let unnamed: BTreeSet<&str> = found.after_flip.difference(&want_after).copied().collect();
    assert!(
        unnamed.is_empty(),
        "{name}: a margin re-values away from the p1 build after a decision the builds answered \
         with different signs, under {unnamed:?}, which the row does not name — a laundering, or \
         two margins decided under one name; read which with REVALUE_DETAIL=1 ({found:?})"
    );
}

/// A count pinned per ε row, each field named for the ε it holds at.
struct PerRow {
    at_1e6: usize,
    at_1e9: usize,
    at_1e12: usize,
}

impl PerRow {
    /// The count for this run's ε row; any other ε has none and fails
    /// loud rather than reading a neighbour's.
    fn here(&self, name: &str) -> usize {
        let eps = Tol::witness().eps();
        let near = |e: f64| (eps / e - 1.0).abs() < 1.0e-3;
        if near(1.0e-6) {
            self.at_1e6
        } else if near(1.0e-9) {
            self.at_1e9
        } else if near(1.0e-12) {
            self.at_1e12
        } else {
            panic!("{name}: no count at eps = {eps:e}: measure one and add it")
        }
    }
}

/// **A gating row under [`Move::Apart`] for a document whose apart move
/// parts**, read over the decisions before the parting: the coverage a
/// row pinned [`Move::InStep`] lacks (a laundered quantity that depends
/// only on ratios of the variables, a plane's normal or an angle, does
/// not move under a dilation), up to where the builds part. The parting
/// is held exactly: it falls at `parting`, the work item `item` owes it,
/// and no decision before it flips. The floor counts the choices' margins
/// that moved: the checks align apart ([`streams`]). Past it the row says nothing, which
/// the document's in-step row covers.
///
/// The builds take the same decisions at every ε row, so `in_step` (the
/// decisions compared before the parting) and `checks` (the checks
/// paired) are one pin for every row. How many margins move is not: a
/// margin keeps its bits under the `100·ε` step at one ε and changes
/// them at another, both residuals at rounding level (a carrier on its
/// surface, a map's residual, an incidence read) and others (a chord's
/// side, an arc's or a line's span, a radial chart read), so `moved` is
/// floored per row.
fn holds_until_parting(
    name: &str,
    (in_step, checks): (usize, usize),
    moved: PerRow,
    owed: &[(&str, &str)],
    parting: &str,
    item: &str,
) {
    let floor = moved.here(name);
    let cd = corpus::documents()
        .into_iter()
        .find(|cd| cd.name == name)
        .unwrap_or_else(|| panic!("{name} is not a corpus document"));
    let found = compare_moved(&cd.doc, Move::Apart, true).expect("a prefix comparison answers");
    question_holds(name, &cd.doc, &found);
    for item in owed.iter().map(|(_, i)| *i).chain([item]) {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(item);
        assert!(path.is_file(), "{name}: the owed item {item} is no file");
    }
    assert_eq!(
        found.drifted, 0,
        "{name}: a DAG re-valued at p0 is not the p0 build's own bits (EX2) ({found:?})"
    );
    assert_eq!(
        found.escalated, 0,
        "{name}: a decision the f64 channel escalated ({found:?})"
    );
    assert_eq!(
        (found.compared, found.checks),
        (in_step, checks),
        "{name}: (decisions in step before the parting, checks paired) are not the pinned ones, \
         which hold at every ε row ({found:?})"
    );
    assert!(
        found.moved >= floor,
        "{name}: {} margins moved and re-valued before the parting, under the floor of {floor} \
         ({found:?})",
        found.moved
    );
    let at = found.parted.map(|(_, _, at)| at);
    assert_eq!(
        at,
        Some(parting),
        "{name}: the apart move parts elsewhere than its owed parting ({found:?})"
    );
    let early: Vec<&str> = (found.flips.iter())
        .filter(|(k, p, _, _)| (*k, *p) != (found.compared, parting))
        .map(|(_, p, _, _)| *p)
        .collect();
    assert!(
        early.is_empty(),
        "{name}: a decision before the parting flipped: {early:?} ({found:?})"
    );
    let want: BTreeSet<&str> = owed.iter().map(|(p, _)| *p).collect();
    let got: BTreeSet<&str> = found.laundered.iter().copied().collect();
    assert_eq!(
        got, want,
        "{name}: the predicates re-valued away from the p1 build before the parting ({found:?})"
    );
}

/// `plate_param` under the apart move, to the ray-schedule gate's exact
/// zero it parts at. Its parting came later when the least turn lost its
/// identity shortcut: an identity chart decides its pole verdict and
/// conditioning, in step at both builds. It came 3 sooner when a chart's
/// spin was set from its frames at `Sym`, which decides no renormalized
/// axis. Validation stopped reading an adjacent line pair's
/// shared vertex (`profile::seg`'s `line_line`): the four corners, on
/// both builds, lost 16 each of `chord_side`, `line_span` and
/// `contact_at_shared_vertex`, so 48 fewer decisions are compared
/// before the parting, at every ε row. The checks paired do not move.
/// Fewer of the margins moved and re-valued: at the default ε 1994 ->
/// 1990 (floor 1993 -> 1989), and at 1e-6 the row reads 1952 (floor 1955
/// -> 1951). The 1e-12 row still clears its floor. Then the cylinder's
/// cross-section reading went through its axial class gate (PR 9136),
/// which decides an exact rim it used to skip: 16 more
/// `pcurve_cylinder_chart_axial` decisions in step, each pairing one
/// check, at every ε row.
/// Each edge's certification then asks the session box of the edge
/// first, one `session_box_reach` per certified edge, each read in the
/// stream (choice or check) of the step that certifies it: 78 more
/// decisions and as many checks come before the parting: measured with
/// the ask off and on in one binary, `3267 → 3345` compared and
/// `7464 → 7542` checks (the ask off reads main's pin, from SYM's re-pin
/// with PR 9136's axial gate,
/// `work/sym/a-sym-posed-reading-carries-a-value-its-node-does-not-compute.md`).
#[test]
fn revalue_plate_param_apart_to_its_parting() {
    holds_until_parting(
        "plate_param",
        (3345, 7542),
        PerRow {
            at_1e6: 1951,
            at_1e9: 1989,
            at_1e12: 1802,
        },
        &[],
        "point_in_loop_arm",
        "work/inlane/under-the-guided-lift-plate-params-apart-move-parts-at-a-point-exactly-on-its-loop.md",
    );
}

/// `boss_union` under the apart move, to where it parts. Nothing is
/// read as laundered before the parting: the boss's copy is placed by a
/// mate, not the identity bundle, so it runs its map at `p0` as at `p1`
/// (FORK-REST), and the two builds visit the separating axes in one
/// order where `p0`'s exactly axis-aligned faces used to merge them
/// (the owed item's `bool_pair_gap` swap). Its parting came later, as
/// `plate_param`'s did, when the least turn lost its identity shortcut.
/// Then validation stopped reading an adjacent line pair's shared vertex
/// (`profile::seg`'s `line_line`): its four corners, on both
/// builds, ask 24 fewer decisions before the parting, at
/// every ε row; the checks paired do not move. Then the cylinder's
/// cross-section reading went through its axial class gate (PR 9136),
/// which decides an exact rim it used to skip: 12 more
/// `pcurve_cylinder_chart_axial` decisions in step, each pairing one
/// check, at every ε row. Then the within-band reader read a span
/// against its surface's stored frame only within the frame's reach
/// (PR 9167): 6 more `curve_face_stored_frame_reach` decisions in step,
/// pairing no check, at every ε row.
/// Each edge's certification then asks the session box of the edge
/// first: 51 more decisions in step and 42 more checks before the
/// parting, measured as `plate_param`'s is above (`2575 → 2626`
/// compared, `4042 → 4084` checks, the ask off and on in one binary; the
/// ask off reads main's pin). The two counters move apart because each
/// edge's ask is one `session_box_reach` decision, read in the stream
/// (choice or check) of the step that certifies the edge: measured, 51 of
/// the boss's asks before the parting are choices and 42 checks, where
/// the plate's split 78 and 78.
#[test]
fn revalue_boss_union_apart_to_its_parting() {
    // 1462 until a point's distance from a wall read the rationalized
    // gap (1450: twelve margins that moved are the zero form now) and
    // the boss's arc stored its radius as its turn's literal times the
    // signed radius, read along its recorded radial (1406: forty-four
    // more).
    holds_until_parting(
        "boss_union",
        (2626, 4084),
        PerRow {
            at_1e6: 1414,
            at_1e9: 1406,
            at_1e12: 1402,
        },
        &[],
        // PCERT E1c (every mint reads incidence first, PR 5889): the apart move now parts
        // at the read every mint makes first, before the radial decision.
        "pcurve_cylinder_chart_incident",
        "work/inlane/under-the-guided-lift-boss-unions-bool-pair-gap-decisions-swap-order-under-the-apart-move.md",
    );
}

// The corpus documents this row runs: those a debug build replays twice
// at `Sym<f64>` in seconds. The others (`die`, `cup`, `tube_ring`, …) run
// through `revalue_census`; `kiss_carry` changes branch under both moves
// and is not compared, and `face_sketch` is not compared yet: it parts
// under the apart move (`work/inlane/a-rest-contacts-volume-backstop-decides-its-equality-by-rounding.md`).
// Each row's move is pinned, and its floor is half the margins it moved
// and re-valued when it was pinned, so a change that makes a row opaque or
// static, or sends it to the weaker move, goes red.
macro_rules! rows {
    ($($row:ident: $doc:literal, $mode:ident, $floor:literal, [$($owed:expr),*]
        $(, flips [$($flip:expr),*], after [$($after:expr),*])?;)*) => {$(
        #[test]
        fn $row() {
            holds(
                $doc,
                Move::$mode,
                $floor,
                &[$($owed),*],
                &[$($($flip),*)?],
                &[$($($after),*)?],
            );
        }
    )*};
}

rows! {
    // In step: moved apart, the ray-schedule gate's margin is exactly 0
    // at the nominal (`point_in_loop_arm`, an axis-aligned face normal on
    // a schedule member, decision 6035), so the builds
    // part after it, from decision 6036 of 15539
    // (`work/inlane/under-the-guided-lift-plate-params-apart-move-parts-at-a-point-exactly-on-its-loop.md`).
    revalue_plate_param: "plate_param", InStep, 3938, [];
    revalue_die_chamfer: "die_chamfer", Apart, 1690, [];
    revalue_measured_web: "measured_web", Apart, 716, [];
    revalue_declared_tangency: "declared_tangency", Apart, 1217, [];
}

/// Apart: the cutter's placement reads a variable, so both builds run
/// its map and decide its transform and unit norms alike (were `p0` to
/// snap it at rest, the builds would part at `pose_unit_norm`).
///
/// Pinned red at the default ε. Since the arc-held ellipse's parameter
/// was anchored at zero (PR 9159), decision 971, a `period_near_mark`,
/// reads a margin of exactly 0 at the nominal. At the default ε the
/// apart move reads it one rounding positive (4.4e-16), the builds part
/// just after it, and the comparison falls back to the in-step move. At
/// 1e-6 and 1e-12 the move keeps the zero and the row holds
/// (`work/conic/cut-cylinders-apart-move-parts-at-a-period-mark-exactly-zero-at-its-anchor-since-9159.md`).
/// The in-step comparison's count includes the session box's ask of
/// each certified edge: 2569 compared, 2537 before certification asked
/// it (PR 7272; main's tip reads 2537).
#[test]
fn revalue_cut_cylinder() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[geom_core::tolerance::DEFAULT_EPS],
        "revalue_cut_cylinder",
        &[
            "cut_cylinder: the row compared under another move than its pin",
            "compared: 2569,",
            "left: Some(InStep)",
            "right: Some(Apart)",
        ],
        || holds("cut_cylinder", Move::Apart, 1302, &[], &[], &[]),
    );
}

/// In step: moved apart, its `bool_pair_gap` margins are decided in
/// another order and the builds part after decision 3996, the first
/// difference at #3997 (then `pcurve_chart_azimuth_frame`)
/// (`work/inlane/under-the-guided-lift-boss-unions-bool-pair-gap-decisions-swap-order-under-the-apart-move.md`,
/// which this row does not pin).
///
/// In step it is a pinned red at 1e-6 and 1e-12: the builds answer two
/// `period_near_mark` decisions with different signs, each on a margin
/// of exactly 0 against `8.9e-16`, where the row owes no flip
/// (`work/onecopy/main-red-revalue-boss-union-answers-two-period-near-mark-decisions-on-either-side-since-6482.md`).
#[test]
fn revalue_boss_union() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6, 1e-12],
        "boss_union in step",
        &[
            "boss_union: the decisions the builds answered with different signs are not the owed ones",
            "\"period_near_mark\", 0.0, 8.881784197001252e-16), (",
            "\"period_near_mark\", 0.0, 8.881784197001252e-16)], mode: Some(InStep), seen: {",
            "left: [\"period_near_mark\", \"period_near_mark\"]\n right: []",
        ],
        || holds("boss_union", Move::InStep, 3236, &[], &[], &[]),
    );
}

/// Apart, a pinned red, and a main red before it was pinned: a census of
/// the loft's edge pairs reads two edges as exactly parallel at the
/// nominal (margin `0.0`), so the apart move flips it at decision 242 of
/// 1539 and the row compares in step — at the merge bases of the PR that
/// pinned it (#6341) as with it
/// (`work/inlane/under-the-apart-move-loft-prism-parts-at-an-exactly-parallel-edge-pair.md`).
#[test]
fn revalue_loft_prism() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &test_utils::pinned_red::EVERY_ROW,
        "loft_prism under the apart move",
        &[
            "loft_prism: the row compared under another move than its pin",
            "after_flip: {}, flips: [], mode: Some(InStep), seen: {",
            "left: Some(InStep)\n right: Some(Apart)",
        ],
        || holds("loft_prism", Move::Apart, 259, &[], &[], &[]),
    );
}

/// Apart, a pinned red: a point-in-solid plane test the union of the
/// family decides reads a margin of exactly 0 at the nominal, so the
/// builds part after decision 6956 of 22250 and the row compares in step
/// at every ε
/// (`work/inlane/under-the-apart-move-heat-sink-fins-parts-at-a-point-exactly-on-a-plane.md`).
#[test]
fn revalue_heat_sink_fins() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &test_utils::pinned_red::EVERY_ROW,
        "heat_sink_fins under the apart move",
        &[
            "heat_sink_fins: the row compared under another move than its pin",
            "after_flip: {}, flips: [], mode: Some(InStep), seen: {",
            "left: Some(InStep)\n right: Some(Apart)",
        ],
        || holds("heat_sink_fins", Move::Apart, 1353, &[], &[], &[]),
    );
}

/// The census over the whole corpus, one document per run with
/// `REVALUE_DOC=<name>` (`REVALUE_SEEN=1` lists every predicate decided).
#[test]
#[ignore = "evidence: REVALUE_DOC=<name> cargo nextest run -p editor-core --run-ignored only -E 'test(revalue_census)' --no-capture"]
fn revalue_census() {
    let only = std::env::var("REVALUE_DOC").ok();
    let docs = corpus::documents();
    if let Some(o) = only.as_deref() {
        let names: Vec<&str> = docs.iter().map(|cd| cd.name).collect();
        assert!(
            names.contains(&o),
            "REVALUE_DOC={o} is not a corpus document: {names:?}"
        );
    }
    for cd in docs {
        if only.as_deref().is_some_and(|o| o != cd.name) {
            continue;
        }
        let t = std::time::Instant::now();
        // `REVALUE_APART=1`: the apart move only, read to where it parts.
        let found = if std::env::var_os("REVALUE_APART").is_some() {
            compare_moved(&cd.doc, Move::Apart, true).expect("a prefix comparison always answers")
        } else {
            compare_moved(&cd.doc, Move::Apart, false)
                .or_else(|| compare_moved(&cd.doc, Move::InStep, false))
                .unwrap_or_else(|| compare_prefix(&cd.doc))
        };
        let Found {
            compared,
            moved,
            drifted,
            opaque,
            escalated,
            laundered,
            after_flip,
            flips,
            mode,
            seen,
            parted,
            checks,
            asked,
            asks_parted,
        } = &found;
        eprintln!(
            "{} ({:.1?}) {mode:?}: compared {compared}, moved {moved}, drifted {drifted}, opaque {opaque}, escalated {escalated}, \
             laundered {laundered:?}, after_flip {after_flip:?}, flips {flips:?}, parted {parted:?}, \
             checks {checks}, asked {asked}, asks parted {asks_parted:?}",
            cd.name,
            t.elapsed()
        );
        if std::env::var_os("REVALUE_SEEN").is_some() {
            eprintln!("  seen {seen:?}");
        }
    }
}

/// The instrument against a planted laundering, so the corpus row's
/// silence is evidence: a margin `x − lit(x)`, where `lit(x)` is `x`
/// read out to `f64` and re-entered as a constant, is re-valued as
/// laundered; the same value kept in the scalar is not; and entered
/// through `from_computed` it is opaque, never compared.
#[test]
fn a_planted_laundering_is_seen_and_from_computed_is_opaque() {
    use geom_core::Real;
    use geom_core::predicate::{Band, Margin};
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    let w = ParamSymbol::new(7);
    // `p0`: w = 0.25 over a nominal of 2; `p1` moves it.
    let at = |d: f64| Sym::<f64>::from_f64(2.0) + Sym::param(w, d);
    let decide = |m: Sym<f64>| geom_core::k_stats::decide("revalue_plant", Margin::of(m), band);
    let margins = |d: f64| {
        let x = at(d) * at(d);
        [
            x - Sym::from_f64(x.value()),
            x - at(d) * at(d),
            x - Sym::from_computed(x.value()),
        ]
    };
    let p1: Vec<Decision> = session(|| {
        record(|| {
            for m in margins(0.5) {
                let _ = decide(m);
            }
        })
        .1
    });
    let rows: Vec<Option<bool>> = session(|| {
        let p0 = record(|| {
            for m in margins(0.25) {
                let _ = decide(m);
            }
        })
        .1;
        p0.iter()
            .zip(&p1)
            .map(|(a, b)| {
                revalue(a.node, &|s| (s == w).then_some(0.5))
                    .map(|r| r.to_bits() == b.value.unwrap().to_bits())
            })
            .collect()
    });
    assert_eq!(
        rows,
        [Some(false), Some(true), None],
        "laundered / kept in the scalar / from_computed, each re-valued at p1 against the p1 build"
    );
}

/// **The checks align apart, and a laundering among them is still
/// caught.** Each build decides a document's predicate, then in a check
/// scope (`scope::checking`, as the side reader casts its rays) a
/// margin laundered through `from_f64`, a tie exact at `p0` that `p1`
/// answers `Positive`, and, at `p1` only, one more; then the document's
/// next. The choices align and nothing flips or parts, while the
/// checks' laundering, paired before its flip, is reported as any other.
#[test]
fn a_check_laundering_is_caught_and_its_flips_part_nothing() {
    use geom_core::Real;
    use geom_core::predicate::{Band, Margin};
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    let w = ParamSymbol::new(11);
    let decide =
        |name: &'static str, m: Sym<f64>| geom_core::k_stats::decide(name, Margin::of(m), band);
    let build = |d: f64| {
        let x = Sym::<f64>::from_f64(2.0) + Sym::param(w, d);
        record(|| {
            let _ = decide("revalue_doc", x);
            geom_core::scope::checking(|| {
                let xx = x * x;
                let _ = decide("revalue_reader_laundered", xx - Sym::from_f64(xx.value()));
                let _ = decide("revalue_reader_tie", Sym::param(w, d) - Sym::from_f64(0.25));
                if d > 0.3 {
                    let _ = decide("revalue_reader_extra", x);
                }
            });
            let _ = decide("revalue_doc_after", x * x);
        })
        .1
    };
    let p1 = session(|| build(0.5));
    let found = session(|| {
        let p0 = build(0.25);
        assert!(
            p0.iter().any(|d| d.role == geom_core::scope::Role::Check),
            "the recorder tags the checks"
        );
        compare_decisions(&p0, &p1, false, &|s| (s == w).then_some(0.25), &|s| {
            (s == w).then_some(0.5)
        })
    })
    .expect("the choices align: the checks' extra one parts nothing");
    assert_eq!(found.compared, 2, "the document's two decisions");
    assert!(
        found.flips.is_empty(),
        "the checks' tie flips nothing: {found:?}"
    );
    assert_eq!(found.parted, None);
    assert_eq!(
        found.checks, 2,
        "the two checks both builds took; the third is p1's alone"
    );
    assert_eq!(
        found.laundered,
        BTreeSet::from(["revalue_reader_laundered"]),
        "the checks' laundering is caught"
    );
}

/// **The embedding question is read as its own stream, up to a tie.**
/// Each build decides a document's predicate, asks a question that turns
/// at `turn(x)` and then decides another number of things, and decides
/// the document's next. A tie at the nominal ends the ask and nothing
/// else; a sign turned over a margin the move does not reach is refused,
/// a constant that should have moved is laundered, and an ask that
/// decided nothing is refused.
#[test]
fn an_ask_parts_at_a_tie_alone_and_parts_nothing_else() {
    use geom_core::Real;
    use geom_core::predicate::{Band, Margin};
    use geom_core::scope::{checking, unlogged};
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    let w = ParamSymbol::new(12);
    let decide =
        |name: &'static str, m: Sym<f64>| geom_core::k_stats::decide(name, Margin::of(m), band);
    let compared = |turn: Option<&dyn Fn(Sym<f64>, f64) -> Sym<f64>>| {
        let build = |d: f64| {
            let x = Sym::param(w, d);
            record(|| {
                let _ = decide("revalue_first", Sym::from_f64(1.0) + x);
                checking(|| {
                    unlogged(QUESTION, || {
                        let Some(turn) = turn else { return };
                        let _ = decide("revalue_walk", Sym::from_f64(2.0) + x);
                        let _ = decide("revalue_turn", turn(x, d));
                        if d != 0.0 {
                            let _ = decide("revalue_walk", Sym::from_f64(3.0) + x);
                        }
                    });
                    let _ = decide("revalue_check", Sym::from_f64(5.0) + x);
                });
                let _ = decide("revalue_next", Sym::from_f64(4.0) + x);
            })
            .1
        };
        let p1 = session(|| build(1.0e-6));
        session(|| {
            let p0 = build(0.0);
            let at = |d: f64| move |s: ParamSymbol| (s == w).then_some(d);
            compare_decisions(&p0, &p1, false, &at(0.0), &at(1.0e-6))
        })
        .expect("the choices align: an ask parts nothing of the build")
    };
    let tie = compared(Some(&|x, _| x));
    assert_eq!(
        (tie.compared, tie.checks, tie.asked, tie.asks_parted.len()),
        (2, 1, 2, 1),
        "the document's two, the check after the ask, and the ask to its tie: {tie:?}"
    );
    assert!(tie.flips.is_empty() && tie.laundered.is_empty(), "{tie:?}");
    assert_eq!(ties(&tie, 1.0e-6), Ok(()), "{tie:?}");

    let real = compared(Some(&|x, _| x * Sym::from_f64(2.0e6) - Sym::from_f64(1.0)));
    assert!(ties(&real, 1.0e-6).is_err(), "a real margin: {real:?}");

    let constant = compared(Some(&|_, d| Sym::from_f64(d)));
    assert_eq!(
        constant.laundered,
        BTreeSet::from(["revalue_turn"]),
        "a constant that should have moved: {constant:?}"
    );

    let nothing = compared(None);
    assert!(
        ties(&nothing, 1.0e-6).is_err(),
        "nothing asked: {nothing:?}"
    );
}

/// A decision the two builds answer with different signs: a later
/// mismatch is kept apart from the launderings, and a later match still
/// counts. The branching build's split answers `Zero` on a margin that
/// cancels exactly at `p0` and `Negative` on its rounding at `p1`, and
/// its next decision is the same either way, over two margins. The
/// other build's split steers nothing, as `join.rs`'s `nearer` reads
/// `Zero` and `Positive` alike.
#[test]
fn a_decision_answered_with_another_sign_keeps_what_follows_apart() {
    use geom_core::Real;
    use geom_core::predicate::{Band, Margin, Sign};
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    let w = ParamSymbol::new(9);
    let decide =
        |name: &'static str, m: Sym<f64>| geom_core::k_stats::decide(name, Margin::of(m), band);
    let build = |d: f64, branches: bool, laundered_split: bool| {
        let x = Sym::param(w, d);
        record(|| {
            let split = decide(
                "revalue_split",
                if laundered_split {
                    x + (x - Sym::from_f64(x.value()))
                } else {
                    x
                },
            );
            let arm = if branches && !matches!(split, Ok(Sign::Zero)) {
                x * Sym::from_f64(3.0)
            } else {
                x
            };
            let _ = decide("revalue_arm", arm);
        })
        .1
    };
    let tallied = |branches: bool, laundered_split: bool| {
        let p1 = session(|| build(1.0e-6, branches, laundered_split));
        session(|| {
            let p0 = build(0.0, branches, laundered_split);
            assert_ne!(
                p0[0].sign, p1[0].sign,
                "the split answers differently at p0 and p1"
            );
            let mut found = Found::default();
            tally(
                &mut found,
                &p0,
                &p1,
                in_step(&p0, &p1),
                &|s| (s == w).then_some(0.0),
                &|s| (s == w).then_some(1.0e-6),
            );
            found
        })
    };
    let branching = tallied(true, false);
    assert!(
        branching.laundered.is_empty() && branching.after_flip == BTreeSet::from(["revalue_arm"]),
        "the arm after the split is two margins under one name: kept apart, never a laundering \
         ({branching:?})"
    );
    let steering_nothing = tallied(false, false);
    assert!(
        steering_nothing.laundered.is_empty()
            && steering_nothing.after_flip.is_empty()
            && steering_nothing.moved == 2,
        "a split that steers nothing leaves the arm paired and compared ({steering_nothing:?})"
    );
    let self_flip = tallied(false, true);
    assert!(
        self_flip.laundered == BTreeSet::from(["revalue_split"]),
        "the decision that flips is itself paired: its own mismatch is a laundering, never \
         after_flip ({self_flip:?})"
    );
}

/// Every op `revalue` reads, re-valued at `p1` against `Sym<f64>`'s own
/// build there: one decision per op, over two parameters, each inside
/// its op's domain at both points. Build and re-valuation number a node
/// by one function (EX2), so this row does not see a mis-numbered op
/// (the point row's op table does, against `Interval`'s own ops); it
/// names an op re-valuation declines, or one whose node at `p0` is not
/// its node at `p1`, either of which reads as a laundering on every
/// corpus row that reaches the op.
#[test]
fn revalue_mirrors_every_op_as_sym_builds_it() {
    use geom_core::Real;
    use geom_core::predicate::{Band, Margin};
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    let (x, y) = (ParamSymbol::new(11), ParamSymbol::new(12));
    let ops = |d: f64| -> Vec<(&'static str, Sym<f64>)> {
        let a = Sym::<f64>::from_f64(0.3) + Sym::param(x, d);
        let b = Sym::<f64>::from_f64(-1.7) + Sym::param(y, 2.0 * d);
        vec![
            ("add", a + b),
            ("sub", a - b),
            ("mul", a * b),
            ("div", a / b),
            ("neg", -a),
            ("powi", a.powi(3)),
            ("powi0", a.powi(0)),
            ("sqrt", a.sqrt()),
            ("abs", b.abs()),
            ("sin", b.sin()),
            ("cos", b.cos()),
            ("tan", a.tan()),
            ("asin", a.asin()),
            ("acos", a.acos()),
            ("atan", b.atan()),
            ("atan2", a.atan2(b)),
            ("min", a.min(b)),
            ("max", a.max(b)),
            ("floor", b.floor()),
            ("copysign", a.copysign(b)),
            ("select", b.select_le_zero(a, b)),
            ("pi", a * Sym::pi()),
            ("tau", a * Sym::tau()),
        ]
    };
    let decide_all = |d: f64| {
        record(|| {
            for (_, m) in ops(d) {
                let _ = geom_core::k_stats::decide("revalue_op", Margin::of(m), band);
            }
        })
        .1
    };
    let p1 = session(|| decide_all(0.01));
    let names: Vec<&str> = ops(0.0).iter().map(|(n, _)| *n).collect();
    let drifted: Vec<&str> = session(|| {
        let p0 = decide_all(0.0);
        let env = |s: ParamSymbol| {
            Some(if s == x {
                0.01
            } else if s == y {
                0.02
            } else {
                return None;
            })
        };
        p0.iter()
            .zip(&p1)
            .zip(&names)
            .filter(|((a, b), _)| {
                let v1 = b.value.unwrap();
                revalue(a.node, &env).is_none_or(|r| r.to_bits() != v1.to_bits())
            })
            .map(|(_, n)| *n)
            .collect()
    });
    assert_eq!(names.len(), p1.len(), "one decision per op");
    assert!(
        drifted.is_empty(),
        "ops whose re-valued margin is not Sym<f64>'s at p1: {drifted:?}"
    );
}

/// **The instrument and the door replay in one session.** `plate_param`'s
/// decisions at the nominal, built through the instrument's own door
/// ([`replayed`], the session every row opens) and as the coincidence
/// door replays it ([`editor_core::coincide::with_replay_session`] with
/// every variable a symbol), are one list, predicate and sign, with one
/// set of session counts. The instrument's session is the door's in
/// what it is: DEFERRING — no margin's form is built unless a reader
/// asks, so nothing is discharged eagerly. An eager session or another
/// budget's freezes in [`replayed`] parts the two readings.
#[test]
fn the_instrument_and_the_door_replay_in_one_session() {
    let cd = corpus::documents()
        .into_iter()
        .find(|d| d.name == "plate_param")
        .expect("plate_param is a corpus document");
    let doc = &cd.doc;
    let at_p0: BTreeMap<VarId, f64> = continuous_vars(doc)
        .iter()
        .map(|(id, _)| (*id, 0.0))
        .collect();
    let key = |d: &[Decision]| -> Vec<_> { d.iter().map(|x| (x.predicate, x.sign)).collect() };
    let (instrument, instrument_counts) = replayed(&at_p0, |opts| key(&build(doc, opts)));
    let (door, door_counts) = editor_core::coincide::with_replay_session(
        EvalOptions {
            symbols: true,
            ..EvalOptions::default()
        },
        |opts| key(&build(doc, opts)),
    );
    assert!(!instrument.is_empty(), "the replay decides");
    assert_eq!(
        (instrument_counts.symbolic, instrument_counts.frozen),
        (0, 0),
        "a deferring session discharges nothing eagerly: {instrument_counts:?}"
    );
    assert_eq!(
        (instrument, instrument_counts),
        (door, door_counts),
        "one session, one reading"
    );
}

/// **The side reader's exact ties at a document's nominal**
/// (`work/flush/the-side-readers-aims-decide-exact-ties-at-a-documents-nominal.md`):
/// every check whose margin is exactly 0 in a build at the nominal, for
/// every corpus document (the reader's rays are checks, among others).
/// Evidence, not a gate: run with
/// `cargo nextest run -p editor-core --run-ignored only -E 'test(reader_ties_at_the_nominal)' --no-capture`.
#[test]
#[ignore = "evidence: the side reader's exact ties at a nominal"]
fn reader_ties_at_the_nominal() {
    for cd in corpus::documents() {
        let (decisions, _) = replayed(&BTreeMap::new(), |opts| build(&cd.doc, opts));
        let checks: Vec<(usize, &Decision)> = decisions
            .iter()
            .enumerate()
            .filter(|(_, d)| d.role == geom_core::scope::Role::Check)
            .collect();
        let ties: Vec<(usize, &'static str)> = checks
            .iter()
            .filter(|(_, d)| d.value == Some(0.0))
            .map(|&(k, d)| (k + 1, d.predicate))
            .collect();
        let mut by_predicate: BTreeMap<&'static str, usize> = BTreeMap::new();
        for &(_, p) in &ties {
            *by_predicate.entry(p).or_default() += 1;
        }
        println!(
            "TIES {}: {} decisions, {} checks, {} exact ties {by_predicate:?} {ties:?}",
            cd.name,
            decisions.len(),
            checks.len(),
            ties.len()
        );
    }
}

/// **A chart on a face tilted by a variable at zero moves with it**: a
/// cylinder placed into a box's space spun about `x` by `a` at `0`, and a
/// square drawn on its top cap's chart and extruded. At `a = 0` the cap's
/// normal is the space's `z` in value alone, so a chart that read its
/// least turn as the identity off that value would be constant in `a`:
/// its margins, re-valued at a moved `a`, would stay where `p0` put them
/// while the `p1` build's moved. Under the apart move every variable at
/// zero moves by the step, so the row sees it: with the identity read off
/// the value, `p0` takes the identity branch and `p1` the general one, the
/// builds part, and the row falls back to the in-step move, which its
/// pinned mode refuses.
#[test]
fn revalue_a_chart_on_a_cap_tilted_at_zero() {
    use crate::fixture::{self, len};
    use editor_core::{
        BodyRead, CapEnd, Coord, Dimension, DocEdit, Formula, LoopProgram, Node, OnFace, Operand,
        ProfileProgram, TargetAxis, VarDecl, VarName,
    };
    let doc = ProfileDoc::empty_derived("revalue_zero_tilt", Tol::witness());
    let name = VarName::new("a").expect("a name");
    let (doc, _) = fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: name.clone(),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Angle, 0.0)),
        },
    );
    let a = Formula::named(name, Dimension::Angle);
    let (doc, outline) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon_expr([
                [len(-3.0), len(-0.5)],
                [len(-2.0), len(-0.5)],
                [len(-2.0), len(0.5)],
                [len(-3.0), len(0.5)],
            ])],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, block) = fixture::insert(
        doc,
        Node::Extrude {
            profile: outline.into(),
            distance: len(0.5),
        },
    );
    let (doc, disc) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Circle {
                centre: [len(0.0), len(0.0)],
                radius: len(1.0),
            }],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, upright) = fixture::insert(
        doc,
        Node::Extrude {
            profile: disc.into(),
            distance: len(1.0),
        },
    );
    let space = fixture::space(&doc, block);
    let placed = editor_core::Placed {
        mates: Vec::new(),
        values: vec![
            (Coord::Spin(Some(TargetAxis::X)), a),
            (Coord::Spin(Some(TargetAxis::Y)), fixture::ang(0.0)),
            (Coord::Spin(Some(TargetAxis::Z)), fixture::ang(0.0)),
            (Coord::slide(TargetAxis::X), len(0.0)),
            (Coord::slide(TargetAxis::Y), len(0.0)),
            (Coord::slide(TargetAxis::Z), len(0.0)),
        ],
    };
    let (doc, cylinder) = fixture::insert(
        doc,
        Node::place(
            BodyRead::plain(Operand::from(upright)),
            Operand::Var(space),
            placed.bundle(),
        ),
    );
    let ev = editor_core::evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let top = fixture::fname(upright, editor_core::RoleSeg::Cap(CapEnd::End));
    let cap = editor_core::all_faces(&ev, cylinder)
        .into_iter()
        .find(|n| n.path == top.path)
        .expect("the copy's top cap");
    let drawn = editor_core::draw_on_face(
        &doc,
        BodyRead::plain(Operand::output(cylinder, 0)),
        cap,
        vec![LoopProgram::polygon_expr([
            [len(-0.2), len(-0.2)],
            [len(0.2), len(-0.2)],
            [len(0.2), len(0.2)],
            [len(-0.2), len(0.2)],
        ])],
        OnFace {
            slides: [len(0.0), len(0.0)],
            traced: Vec::new(),
            ..OnFace::nearest()
        },
        &EvalOptions::default(),
        &CancelToken::new(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the square is drawn on the cap: {e}"));
    let (doc, _) = fixture::insert(
        drawn.doc,
        Node::Extrude {
            profile: drawn.profile.into(),
            distance: len(0.3),
        },
    );
    let found = compare("a chart on a cap tilted at zero", &doc);
    eprintln!("REVALUE zero tilt: {found:?}");
    assert_eq!(
        found.drifted, 0,
        "a DAG re-valued at p0 is not the p0 build's own bits (EX2) ({found:?})"
    );
    assert_eq!(found.mode, Some(Move::Apart), "{found:?}");
    assert!(found.laundered.is_empty(), "{found:?}");
    assert!(found.flips.is_empty(), "{found:?}");
    assert!(found.moved > 0, "{found:?}");
}
