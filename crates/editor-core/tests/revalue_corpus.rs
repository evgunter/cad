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
//! decision of the `p0` build that pairs with one of the `p1` build's has its margin's DAG re-valued at `p1`
//! (`geom_core::sym::revalue`), each node numbered as `Sym<f64>`
//! numbered it (EX2), and compared bit for bit with the margin the `p1` build decided. Where
//! the DAG is the computation the two are the same bits; a constant
//! that should have moved stays where `p0` put it, and they differ.
//!
//! A DAG that reaches an opaque value (`Real::from_computed`, an unnamed
//! axis) re-values to nothing and is counted, not compared: no identity
//! is proved over it either.
//!
//! **Not every decision is reached.** The choices are compared whole or to
//! a pinned parting, the checks to their first difference, and the at-rest
//! embedding question's walk, ask by ask, only to where the two walks may
//! part ([`ASKED`]'s table), and only what it decides on the scalar the
//! recorder reads.
//! A constant first read past one of those points goes unseen.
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
use editor_core::test_support::evaluate;
use editor_core::{CancelToken, EvalOptions, Evaluation, FreeVar, ProfileDoc, VarId};
use geom_core::predicate::Sign;
use geom_core::sym::revalue::{Decision, record, revalue};
use geom_core::{ParamSymbol, Predicate, Sym, Tol};

use crate::corpus;

geom_core::decisions! {
    /// What these rows' planted readings decide.
    enum Asked {
        Arm,
        AskA,
        AskB,
        AskCheck,
        AskFirst,
        AskNext,
        AskTurn,
        AskWalk,
        Doc,
        DocAfter,
        Op,
        Plant,
        ReaderExtra,
        ReaderLaundered,
        ReaderTie,
        Split,
    }
}

/// The relative move a variable takes at `p1`: small enough that the
/// two builds take the same decisions (asserted). It is `100·ε`, `1e-7`
/// at the default ε, so it stands where it does against the predicates'
/// zero bands at every ε the CI runs: those bands scale with ε, and a
/// move fixed in meters would sit inside a wide band at a coarse ε (an
/// exact zero moved by it no longer flips) and outside a narrow one at a
/// fine ε. So what flips, and where two builds part, is the same at every
/// ε, but where a margin stands on a mark to its last place: whether the
/// moved lengths round off the mark is a matter of the step's own bits.
/// Such a margin flips in `boss_union`, and nothing parts ([`Tie`]); it
/// parts `cut_cylinder`'s builds at the default ε alone
/// ([`revalue_cut_cylinder`]). How many margins change their bits under
/// the move is not the same either ([`holds_until_parting`]'s floors).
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
    laundered: BTreeSet<Predicate>,
    /// The same, after a decision the builds answered with different
    /// signs: possibly two margins under one name ([`tally`]).
    after_flip: BTreeSet<Predicate>,
    /// Every decision the builds answered with different signs: its
    /// index (from 1), predicate, and margin at `p0` and at `p1`.
    flips: Vec<(usize, Predicate, f64, f64)>,
    /// How the variables moved.
    mode: Option<Move>,
    /// Every predicate the `p0` build decided, with its count.
    seen: BTreeMap<Predicate, usize>,
    /// The predicates the `p0` build decided on a margin of exactly 0.
    zeros: BTreeSet<Predicate>,
    /// Where the two builds parted, when the census compared only the
    /// decisions before it: (decisions in common, decisions at `p0`,
    /// the `p0` predicate at the first difference).
    parted: Option<(usize, usize, Predicate)>,
    /// The checks paired and re-valued ([`compare_decisions`]): they
    /// align apart from the choices, and their launderings count in
    /// `laundered` with the rest.
    checks: usize,
    /// The embedding question's asks ([`compare_question`]), and the same
    /// with their copy picks left out. Each holds its own launderings:
    /// [`question_holds`] says which of the two a document is held by.
    asks: Asks,
    /// See `asks`.
    asks_less_picks: Asks,
}

/// What the embedding question's asks were compared by.
#[derive(Default, Debug)]
struct Asks {
    /// The decisions `p0` took in the asks compared.
    taken: usize,
    /// Those read, each ask up to where it ended.
    compared: usize,
    /// Of `compared`, those whose DAG reached an opaque value: no claim.
    opaque: usize,
    /// Of `compared`, those whose margin moved and re-valued: the asks'
    /// power, floored as [`Found::moved`] is.
    moved: usize,
    /// [`READS_THE_COPY`] margins the builds read on two copies.
    on_two_copies: usize,
    /// As [`Found::drifted`].
    drifted: usize,
    /// As [`Found::escalated`].
    escalated: usize,
    /// As [`Found::laundered`].
    laundered: BTreeSet<Predicate>,
    /// Where an ask ended before its end ([`AskParted::sound`]).
    parted: Vec<AskParted>,
}

/// Where the two builds' walks of one ask stop being comparable.
#[derive(Debug, Clone, Copy, PartialEq)]
struct AskParted {
    /// The decision, from 1 along the ask, and how many `p0` took in it.
    at: (usize, usize),
    /// The `p0` build's predicate there.
    predicate: Predicate,
    /// The decision there, answered with two signs; `None` where the
    /// builds took different decisions with no such answer before them.
    turned: Option<Turned>,
}

/// One decision the two builds answered with different signs.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Turned {
    /// Its margin at `p0` and at `p1`.
    margins: (f64, f64),
    /// The `p0` margin's DAG re-valued at `p1`, `None` where opaque.
    revalued: Option<f64>,
}

impl AskParted {
    /// **Whether an ask may end here**: at a decision answered with two
    /// signs because the variables' move turned it (its `p0` DAG re-valued
    /// at `p1` is the `p1` margin, bit for bit), or because rounding signs
    /// a zero (both margins within [`ROUNDING`]). A margin past rounding
    /// whose DAG claims nothing at `p1` is neither, however small beside
    /// the move, and walks that part with no answer turned took a branch
    /// the record does not hold.
    fn sound(&self) -> bool {
        self.turned.is_some_and(|t| {
            let (v0, v1) = t.margins;
            t.revalued.is_some_and(|r| r.to_bits() == v1.to_bits())
                || (v0.abs() <= ROUNDING && v1.abs() <= ROUNDING)
        })
    }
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

/// How far two builds' choices are compared.
#[derive(Clone, Copy, Debug)]
enum Until {
    /// To the end: builds that take different decisions answer nothing.
    End,
    /// To where the builds take different decisions.
    Parting,
    /// To the first choice under this predicate that the builds answer
    /// with different signs, or to the parting if that comes first. Past
    /// a turned choice of what to read, the two read different things
    /// and pair by name alone.
    Turn(Predicate),
}

/// The comparison under [`Move::Apart`], or under [`Move::InStep`]
/// where the first moves a branch.
fn compare(name: &str, doc: &ProfileDoc) -> Found {
    compare_moved(doc, Move::Apart, Until::End)
        .or_else(|| compare_moved(doc, Move::InStep, Until::End))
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
    let a = compare_moved(doc, Move::Apart, Until::Parting)
        .expect("a prefix comparison always answers");
    let b = compare_moved(doc, Move::InStep, Until::Parting)
        .expect("a prefix comparison always answers");
    if a.compared >= b.compared { a } else { b }
}

/// The build's `decisions` split into the choices and the checks
/// ([`geom_core::k_stats::Role`]): another sign of a check can only make
/// the build refuse, and both builds built, so a check parts no choice
/// and flips no row. The embedding question's checks are taken out first
/// ([`asks`]): an ask that ends unsoundly fails its row
/// ([`question_holds`]).
fn streams(decisions: &[Decision]) -> (Vec<Decision>, Vec<Decision>) {
    decisions
        .iter()
        .cloned()
        .partition(|d| d.role == geom_core::k_stats::Role::Choice)
}

/// The ledger row the embedding question's walk is unlogged under
/// (`docs/predicate-dimension-audit.md`), which the recorder tags its
/// decisions with.
const QUESTION: &str = "F41";

/// The picks of a copy of an angle, audit row F31's: each is between two
/// names of one point a turn apart, so no reader rests on which (the
/// row's own argument). A walk reads points that stand exactly half a
/// turn from an arc's middle, a margin of 0 in ℝ that the last bit signs,
/// and one copy asks a mark more than the other, so a stream that holds
/// them ends there. [`Found::asks_less_picks`] leaves them out; what that
/// loses is a constant that should have moved in one of these margins.
const COPY_PICKS: [Predicate; 4] = [
    geom_core::period::PeriodRow::NearMark.erased(),
    geom_core::period::PeriodRow::RunBehind.erased(),
    geom_core::period::PeriodRow::WindowEnd.erased(),
    geom::AzimuthCut::Near.erased(),
];

/// The reading that names which copy it was handed: the side of a span's
/// end on which a point past the span lies. It is past one end on one
/// copy and past the other end on the other, past the span on either.
const READS_THE_COPY: Predicate = geom_brep::SpanRead::EndSide.erased();

/// How far from zero rounding alone leaves a margin that is zero in ℝ: a
/// few units in the last place of a turn, the greatest number the walks'
/// ties are formed from on these documents, which stand within a few
/// metres of their origin. The ties read are at most two of them.
const ROUNDING: f64 = 16.0 * f64::EPSILON * core::f64::consts::TAU;

/// `decisions` split into the build's and the embedding question's, one
/// stream for each outermost [`QUESTION`] run, with where along the
/// record the run began (an ask is one run that reads its faces and one
/// that walks them; a run that decides nothing is no stream). The
/// question is asked of a body already built and can only refuse it, so
/// its decisions are checks ([`geom_core::k_stats::Role::Check`]); one
/// recorded as a choice stays with the build's, and parts them. The row
/// names the clearance engine, so a clearance asked inside a check scope
/// would be read as an ask here too; no build of the corpus asks one.
fn asks(decisions: &[Decision]) -> (Vec<Decision>, Vec<(usize, Vec<Decision>)>) {
    let mut build = Vec::new();
    let mut asks: Vec<(usize, Vec<Decision>)> = Vec::new();
    let mut open = None;
    for (at, d) in decisions.iter().enumerate() {
        match d.unlogged {
            Some(run) if run.row == QUESTION && d.role == geom_core::k_stats::Role::Check => {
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

/// The picks taken since the last decision kept, and that decision.
type Kept<'a> = (Vec<(Predicate, Option<Sign>)>, &'a Decision);

/// One ask without its [`COPY_PICKS`]: each decision kept, with the picks
/// taken since the one before it.
fn without_picks(ask: &[Decision]) -> Vec<Kept<'_>> {
    let mut picks = Vec::new();
    let mut kept = Vec::new();
    for d in ask {
        if COPY_PICKS.contains(&d.predicate) {
            picks.push((d.predicate, d.sign));
        } else {
            kept.push((std::mem::take(&mut picks), d));
        }
    }
    kept
}

/// The asks of the embedding question the two builds put to one body:
/// those before the choice the builds part at, every ask where they do
/// not. `common` is how many choices they took alike.
///
/// **Each ask is read up to where the walks may part**: the first
/// decision the builds answer with different signs, or take by another
/// predicate. The walk picks its next cell off such an answer, so past it
/// no later pair is known to be one decision, and a constant that should
/// have moved, first read there, goes uncounted. How much that leaves
/// unread is [`ASKED`]'s table.
///
/// It is read twice: as taken, and with the copy picks left out
/// ([`COPY_PICKS`]).
fn compare_question(
    found: &mut Found,
    [p0, p1]: [&[Decision]; 2],
    common: usize,
    env0: &dyn Fn(ParamSymbol) -> Option<f64>,
    env: &dyn Fn(ParamSymbol) -> Option<f64>,
) {
    let before = |all: &[Decision]| -> Vec<Vec<Decision>> {
        let parting = (all.iter().enumerate())
            .filter(|(_, d)| d.role == geom_core::k_stats::Role::Choice)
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
        compare_ask(&mut found.asks, &as_taken(a), &as_taken(b), env0, env);
        compare_ask(
            &mut found.asks_less_picks,
            &without_picks(a),
            &without_picks(b),
            env0,
            env,
        );
    }
}

/// One ask as taken: every decision kept, no pick set aside.
fn as_taken(ask: &[Decision]) -> Vec<Kept<'_>> {
    ask.iter().map(|d| (Vec::new(), d)).collect()
}

/// One ask of the two builds read into `asks` ([`compare_question`]).
///
/// **A [`READS_THE_COPY`] margin after a pick set aside that the builds
/// answered apart** is two margins, one for each copy: where the `p0`
/// DAG does not re-value to the `p1` margin, or claims nothing and the
/// signs differ, it is counted in `on_two_copies`, never compared, and
/// ends nothing. It is no tie and is not read as one: its margins stand
/// whole periods apart. Any other margin there is held as everywhere.
fn compare_ask(
    asks: &mut Asks,
    a: &[Kept<'_>],
    b: &[Kept<'_>],
    env0: &dyn Fn(ParamSymbol) -> Option<f64>,
    env: &dyn Fn(ParamSymbol) -> Option<f64>,
) {
    asks.taken += a.len();
    let mut picked_apart = false;
    for (k, ((picks0, x), (picks1, y))) in a.iter().zip(b).enumerate() {
        picked_apart |= picks0 != picks1;
        let ended = |turned| AskParted {
            at: (k + 1, a.len()),
            predicate: x.predicate,
            turned,
        };
        if x.predicate != y.predicate {
            asks.parted.push(ended(None));
            return;
        }
        let margins = (x.value.expect("Sym<f64>"), y.value.expect("Sym<f64>"));
        let revalued = revalue(x.node, env);
        let apart = revalued.map_or(x.sign != y.sign, |r| r.to_bits() != margins.1.to_bits());
        if picked_apart && x.predicate == READS_THE_COPY && apart {
            asks.on_two_copies += 1;
            continue;
        }
        let mut one = Found::default();
        let pair = [x, y].map(|d| std::slice::from_ref(*d));
        tally(&mut one, pair[0], pair[1], 1, env0, env);
        asks.compared += 1;
        asks.opaque += one.opaque;
        asks.moved += one.moved;
        asks.drifted += one.drifted;
        asks.escalated += one.escalated;
        asks.laundered.extend(one.laundered);
        if x.sign != y.sign {
            asks.parted.push(ended(Some(Turned { margins, revalued })));
            return;
        }
    }
    if a.len() != b.len() {
        asks.parted.push(AskParted {
            at: (a.len().min(b.len()) + 1, a.len()),
            predicate: a
                .get(b.len())
                .map_or(Predicate::UNNAMED, |(_, d)| d.predicate),
            turned: None,
        });
    }
}

/// How one document's asks are held.
struct Held {
    name: &'static str,
    /// Whether the asks are read with their copy picks left out.
    less_picks: bool,
    /// The least margins moved and re-valued: half the fewest any row of
    /// the document read at 1e-6, 1e-9 or 1e-12 when it was pinned.
    floor: usize,
}

/// **The rows' documents whose build decides inside the embedding
/// question on the scalar the recorder reads**, and how each is held.
/// Every other one is held at no decision there: a pair of plane faces is
/// often cleared with none, a part beside a face it is clear of is read by
/// its feet at `Interval` (`topo::clearance::part_distance`'s `by_feet`),
/// which this instrument does not see, and a document may finish no body.
/// Such a reading is no blind spot of the door's: only a decision at `Sym`
/// is put on its session's list (`geom_core::sym::deferred`), so a zero
/// decided at `Interval` is never discharged for other parameters.
///
/// What is read of it, in step at 1e-9. A margin re-valued that did not
/// move shows no constant, so the last column is the asks' power:
///
/// | document | decided | read | re-valued | moved and re-valued |
/// |---|---|---|---|---|
/// | `plate_param` | 310 | 7 | 0 | 0 |
///
/// Its ask is read as taken, and is red: the builds halve a cell across
/// one or the other of two widths that are one in ℝ, as the last bit picks
/// and no decision records, so from there they place stations on different
/// faces (`clearance::split_axis`). The floor is what it was pinned at
/// before the feet were read, which the ask passes, read whole, once that
/// pick is steadied
/// (`work/embedgate/revalue-reads-most-of-the-embedding-question-only-to-its-first-tie.md`).
const ASKED: [Held; 1] = [Held {
    name: "plate_param",
    less_picks: false,
    floor: 57,
}];

/// The asks of a row's document, held as [`ASKED`] names it.
fn question_holds(name: &str, found: &Found) {
    let held = match ASKED.iter().find(|row| row.name == name) {
        Some(row) if row.less_picks => asks_hold(&found.asks_less_picks, row.floor),
        Some(row) => asks_hold(&found.asks, row.floor),
        None if found.asks.taken == 0 => Ok(()),
        None => Err("the build now decides inside the embedding question: name it in ASKED".into()),
    };
    if let Err(why) = held {
        panic!("{name}: {why} ({found:?})");
    }
}

/// **The asks compared enough, laundered nothing, and each ended soundly**
/// ([`AskParted::sound`]).
fn asks_hold(asks: &Asks, floor: usize) -> Result<(), String> {
    if asks.moved < floor.max(1) {
        return Err(format!(
            "{} margins of the embedding question moved and re-valued, under the floor of {floor}",
            asks.moved
        ));
    }
    if asks.drifted > 0 || asks.escalated > 0 || !asks.laundered.is_empty() {
        return Err(format!(
            "the embedding question's margins: {} not the p0 build's own bits, {} escalated, and \
             laundered {:?}",
            asks.drifted, asks.escalated, asks.laundered
        ));
    }
    match asks.parted.iter().find(|p| !p.sound()) {
        None => Ok(()),
        Some(p) => Err(format!(
            "the builds' walks of the embedding question part at no tie: {p:?}"
        )),
    }
}

/// The two builds' decisions compared: the choices aligned
/// ([`in_step`]) and read ([`tally`]) as far as `until` says. The checks
/// are paired among themselves, up to their own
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
    until: Until,
    env0: &dyn Fn(ParamSymbol) -> Option<f64>,
    env: &dyn Fn(ParamSymbol) -> Option<f64>,
) -> Option<Found> {
    let ((d0, f0), (d1, f1)) = (streams(&asks(p0).0), streams(&asks(p1).0));
    let common = in_step(&d0, &d1);
    let common = match until {
        Until::Turn(turned) => (d0.iter().zip(&d1).take(common))
            .position(|(a, b)| a.predicate == turned && a.sign != b.sign)
            .map_or(common, |k| k + 1),
        Until::End | Until::Parting => common,
    };
    let parts = common < d0.len().max(d1.len());
    if parts && matches!(until, Until::End) {
        return None;
    }
    let mut found = Found {
        parted: parts.then(|| {
            let at = d0
                .get(common)
                .map_or(geom_core::UNNAMED_PREDICATE, |d| d.predicate);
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
        if v0 == 0.0 {
            found.zeros.insert(a.predicate);
        }
        let same = |x: f64, y: f64| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan());
        // A bound beside an identity's node re-values to nothing.
        let revalued = |env| (!a.bounds_another_real).then(|| revalue(a.node, env))?;
        if revalued(env0).is_some_and(|r| !same(r, v0)) {
            found.drifted += 1;
        }
        match revalued(env) {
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

/// The two builds of `doc` compared under `mode` as far as `until` says.
fn compare_moved(doc: &ProfileDoc, mode: Move, until: Until) -> Option<Found> {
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
        compare_decisions(&p0, &p1, until, &|s| env0.get(&s).copied(), &|s| {
            env.get(&s).copied()
        })
        .map(|found| Found {
            mode: Some(mode),
            ..found
        })
    })
    .0
}

/// What a gating row owes: a row states only the fields it owes at, and
/// one that owes nothing is `Owes::default()`.
#[derive(Clone, Copy, Debug, Default)]
struct Owes<'a> {
    /// The predicates whose margins re-value away from the `p1` build,
    /// each with the work item that owes its fix.
    laundered: &'a [(Predicate, &'a str)],
    /// The decisions the builds answer with different signs, by predicate
    /// IN ORDER, each with its item. They are held exactly, given or not:
    /// the row reds when an owed flip goes and when any other decision
    /// flips, under any name.
    flips: &'a [(Predicate, &'a str)],
    /// The predicates that may re-value away from the `p1` build after an
    /// owed flip. It is an upper bound: a named one may be absent,
    /// because its re-valued bits depend on the step (past a flip `p1`
    /// builds on the other branch, and a rounding-level margin there
    /// matches `p1`'s bits or not as [`step`], and so ε, moves); an
    /// unnamed one fails.
    after: &'a [Predicate],
    /// The flips that are a tie's rounding, which owe no fix ([`Tie`]).
    ties: &'a [Tie<'a>],
}

/// Decisions that stand exactly on a zero at `p0` and may be read a
/// rounding off it at `p1`, where no answer rests on the side read.
///
/// `most` and `within` are upper bounds, as `after` is: whether the moved
/// lengths round a margin off its zero depends on [`step`], and so on ε.
/// So a tie that no longer flips is not reported; one whose predicate
/// reads no exact zero at `p0` any more is.
///
/// Were an answer to turn on the side after all, the builds would take
/// different decisions from there on. The row then fails in [`compare`],
/// which finds no comparison to the end.
#[derive(Clone, Copy, Debug)]
struct Tie<'a> {
    predicate: Predicate,
    /// How many decisions may flip so.
    most: usize,
    /// How far off zero `p1` may read one, in the margin's own units.
    within: f64,
    /// The test that holds that no answer rests on the side: its file and
    /// its name.
    held_by: (&'a str, &'a str),
}

/// A few places of a turn: how far apart two roundings of one angle under
/// two turns can stand.
const ANGLE_ROUNDING: f64 = 4.0 * f64::EPSILON * std::f64::consts::TAU;

/// The flips no [`Tie`] covers, in order. A tie covers its first `most`
/// flips off an exact zero.
fn untied(flips: &[(usize, Predicate, f64, f64)], ties: &[Tie<'_>]) -> Vec<Predicate> {
    let mut left: Vec<usize> = ties.iter().map(|t| t.most).collect();
    flips
        .iter()
        .filter(|(_, p, at_p0, at_p1)| {
            let covering = ties.iter().zip(&mut left).find(|(t, left)| {
                t.predicate == *p && *at_p0 == 0.0 && at_p1.abs() <= t.within && **left > 0
            });
            covering.map(|(_, left)| *left -= 1).is_none()
        })
        .map(|(_, p, _, _)| *p)
        .collect()
}

/// `file`, from the repository's root.
fn in_repo(file: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(file)
}

/// One gating row: the document's decisions re-value to the `p1` build's,
/// and the builds answer them alike, except where `owes` says. A
/// laundering found and not yet fixed is a pinned red, never a skip; a
/// fix moves the pin.
fn holds(name: &str, mode: Move, floor: usize, owes: Owes<'_>) {
    let cd = corpus::documents()
        .into_iter()
        .find(|cd| cd.name == name)
        .unwrap_or_else(|| panic!("{name} is not a corpus document"));
    let found = compare(name, &cd.doc);
    question_holds(name, &found);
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
    let want: BTreeSet<Predicate> = owes.laundered.iter().map(|(p, _)| *p).collect();
    let got: BTreeSet<Predicate> = found.laundered.iter().copied().collect();
    assert_eq!(
        got, want,
        "{name}: the predicates whose margin re-values away from the p1 build (laundered: a \
         computed value re-entered as a constant) — {found:?}"
    );
    for (_, item) in owes.flips {
        assert!(
            in_repo(item).is_file(),
            "{name}: the owed flip's item {item} is no file"
        );
    }
    for tie in owes.ties {
        let (file, test) = tie.held_by;
        assert!(
            std::fs::read_to_string(in_repo(file))
                .is_ok_and(|text| text.contains(&format!("fn {test}("))),
            "{name}: the tie's holder {test} is not in {file}"
        );
        assert!(
            found.zeros.contains(&tie.predicate),
            "{name}: no {} reads an exact zero at p0, so the row names a tie it does not have",
            tie.predicate
        );
    }
    let got = untied(&found.flips, owes.ties);
    let want: Vec<Predicate> = owes.flips.iter().map(|(p, _)| *p).collect();
    assert_eq!(
        got, want,
        "{name}: the decisions the builds answered with different signs are not the owed \
         ones, in order ({owes:?}) — a row owes none unless it names them — {found:?}"
    );
    let want_after: BTreeSet<Predicate> = owes.after.iter().copied().collect();
    let unnamed: BTreeSet<Predicate> = found.after_flip.difference(&want_after).copied().collect();
    assert!(
        unnamed.is_empty(),
        "{name}: a margin re-values away from the p1 build after a decision the builds answered \
         with different signs, under {unnamed:?}, which the row does not name — a laundering, or \
         two margins decided under one name; read which with REVALUE_DETAIL=1 ({found:?})"
    );
}

/// A count pinned per ε row, each field named for the ε it holds at
/// (`at_least` at [`test_utils::least_eps`]).
struct PerRow {
    at_1e6: usize,
    at_1e9: usize,
    at_least: usize,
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
        } else if near(test_utils::least_eps()) {
            self.at_least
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
/// and no decision before it flips but the last in step, where that one
/// is a `turned` and is what parts them: the comparison ends at the first
/// `turned` that flips, though the builds may still agree by name past
/// it. The floor counts the choices' margins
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
    owed: &[(Predicate, &str)],
    (turned, parting): (Option<Predicate>, Predicate),
    item: &str,
) {
    let floor = moved.here(name);
    let cd = corpus::documents()
        .into_iter()
        .find(|cd| cd.name == name)
        .unwrap_or_else(|| panic!("{name} is not a corpus document"));
    let until = turned.map_or(Until::Parting, Until::Turn);
    let found = compare_moved(&cd.doc, Move::Apart, until).expect("a prefix comparison answers");
    question_holds(name, &found);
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
    let early: Vec<Predicate> = (found.flips.iter())
        .filter(|(k, p, _, _)| (*k, Some(*p)) != (found.compared, turned))
        .map(|(_, p, _, _)| *p)
        .collect();
    assert!(
        early.is_empty(),
        "{name}: a decision before the parting flipped: {early:?} ({found:?})"
    );
    let want: BTreeSet<Predicate> = owed.iter().map(|(p, _)| *p).collect();
    let got: BTreeSet<Predicate> = found.laundered.iter().copied().collect();
    assert_eq!(
        got, want,
        "{name}: the predicates re-valued away from the p1 build before the parting ({found:?})"
    );
}

/// `plate_param` under the apart move, to the zero it parts at. The last
/// decision in step is an `EntersRead::Enters` that reads exactly 0 at the
/// nominal and a side at `p1`, after which `p0` reads its tie by the
/// second order and `p1` does not. Until a point's rays left the record
/// (PR 9850) it parted earlier, at the ray-schedule gate's exact zero
/// (`topo::LoopRead::PolygonArm`), which is now no choice of the build. Before
/// that, its parting came later when the least turn lost its
/// identity shortcut: an identity chart decides its pole verdict and
/// conditioning, in step at both builds. It came 3 sooner when a chart's
/// spin was set from its frames at `Sym`, which decides no renormalized
/// axis. Validation stopped reading an adjacent line pair's
/// shared vertex (`profile::seg`'s `line_line`): the four corners, on
/// both builds, lost 16 each of `profile::Gate::ChordSide`, `profile::Gate::LineSpan` and
/// `profile::Gate::ContactAtSharedVertex`, so 48 fewer decisions are compared
/// before the parting, at every ε row. The checks paired do not move.
/// Fewer of the margins moved and re-valued: at the default ε 1994 ->
/// 1990 (floor 1993 -> 1989), and at 1e-6 the row reads 1952 (floor 1955
/// -> 1951). The 1e-12 row cleared its floor (since the least ε moved
/// to 1.37e-12 it reads 2128 moved, floor 2127; the boss 1721, floor 1720). Then the cylinder's
/// cross-section reading went through its axial class gate (PR 9136),
/// which decides an exact rim it used to skip: 16 more
/// `geom_brep::ChartClass::CylinderAxial` decisions in step, each pairing one
/// check, at every ε row.
/// Each edge's certification then asks the session box of the edge
/// first, one `geom_brep::SessionBoxRead::Reach` per certified edge, each read in the
/// stream (choice or check) of the step that certifies it: 78 more
/// decisions and as many checks come before the parting: measured with
/// the ask off and on in one binary, `3267 → 3345` compared and
/// `7464 → 7542` checks (the ask off reads main's pin, from SYM's re-pin
/// with PR 9136's axial gate,
/// `work/sym/a-sym-posed-reading-carries-a-value-its-node-does-not-compute.md`).
/// Tier 3 then reads whether an edge runs along a face inside its corner at
/// a vertex (`topo::edge_in_corner`, PR 9885): 248 more checks before the
/// checks' first difference, 72 `topo::EdgeAlongFaceRead::Ray`, 96 of a
/// corner's turn and sides, 64 of the edges tied there
/// (`topo::TiedVertexRead`'s `Ray` and `Sense`) and 16 of the face's normal
/// (`topo::FaceNormalRead::OnChart`).
/// The session box's doors then asked each carrier's stored extent
/// (`geom_brep::SessionBoxRead::StoredReach`): 106 of the decisions compared are its,
/// and the checks rose by 88, at every ε row.
/// Then an edge's limb on a plane stopped asking its distance bound
/// (`geom_brep::SectionLimbRead::HullSup`, PR 10346: 72 fewer), and more
/// of a run's ends are read as points (`geom_brep::EndRunRead::At`, PR
/// 9793: 22 more), at every ε row. The checks pair further, to one that
/// reads exactly 0 at `p0` and not at `p1`.
///
/// Among the checks are 20 of the reader of a loop's turn, for the
/// sixteen loops tier 3 asks it of: one each, and a second for the four
/// that run clockwise (`topo`'s `loop_winding::turn`).
#[test]
fn revalue_plate_param_apart_to_its_parting() {
    holds_until_parting(
        "plate_param",
        (4471, 5681),
        PerRow {
            at_1e6: 3008,
            at_1e9: 3034,
            at_least: 2901,
        },
        &[],
        (
            Some(geom_brep::EntersRead::Enters.erased()),
            geom_brep::EntersRead::SectorOrder2Arm.erased(),
        ),
        "work/inlane/under-the-apart-move-heat-sink-fins-parts-at-a-point-exactly-on-a-plane.md",
    );
}

/// `boss_union` under the apart move, to where it parts. Nothing is
/// read as laundered before the parting: the boss's copy is placed by a
/// mate, not the identity bundle, so it runs its map at `p0` as at `p1`
/// (FORK-REST), and the two builds visit the separating axes in one
/// order where `p0`'s exactly axis-aligned faces used to merge them
/// (the owed item's `topo::SeparatingRead::Gap` swap). Its parting came later, as
/// `plate_param`'s did, when the least turn lost its identity shortcut.
/// Then validation stopped reading an adjacent line pair's shared vertex
/// (`profile::seg`'s `line_line`): its four corners, on both
/// builds, ask 24 fewer decisions before the parting, at
/// every ε row; the checks paired do not move. Then the cylinder's
/// cross-section reading went through its axial class gate (PR 9136),
/// which decides an exact rim it used to skip: 12 more
/// `geom_brep::ChartClass::CylinderAxial` decisions in step, each pairing one
/// check, at every ε row. Then the within-band reader read a span
/// against its surface's stored frame only within the frame's reach
/// (PR 9167): 6 more `geom_brep::EdgeFacePose::StoredFrameReach` decisions in step,
/// pairing no check, at every ε row.
/// Each edge's certification then asks the session box of the edge
/// first: 51 more decisions in step and 42 more checks before the
/// parting, measured as `plate_param`'s is above (`2575 → 2626`
/// compared, `4042 → 4084` checks, the ask off and on in one binary; the
/// ask off reads main's pin). The two counters move apart because each
/// edge's ask is one `geom_brep::SessionBoxRead::Reach` decision, read in the stream
/// (choice or check) of the step that certifies the edge: measured, 51 of
/// the boss's asks before the parting are choices and 42 checks, where
/// the plate's split 78 and 78. The doors then asked each carrier's
/// stored extent (`geom_brep::SessionBoxRead::StoredReach`): 65 of the decisions
/// compared are its, and the checks rose by 67, at every ε row.
///
/// Six more compared since PR 10043 (`3013 → 3019`): the boss's circle is
/// drawn as three arcs, and a loop of three asks whether the corner
/// opposite each edge lies on it, for an arc its circle's side and its
/// span (`profile::Gate::CircleSide` and `ArcSpan`, three each).
///
/// Tier 3's reading of an edge along a face asks 174 more checks, as
/// `plate_param`'s does above: 42, 72, 48 and 12.
#[test]
fn revalue_boss_union_apart_to_its_parting() {
    // The counts and floors are this row's since a point's rays left the
    // record (PR 9850): the rays' steps are checks now, and no choice.
    // Before, the floor was 1462 until a point's distance from a wall read the rationalized
    // gap (1450: twelve margins that moved are the zero form now) and
    // the boss's arc stored its radius as its turn's literal times the
    // signed radius, read along its recorded radial (1406: forty-four
    // more).
    //
    // The nominal's axis-aligned faces are one axis each way and the
    // moved ones, tilted, are kept (`topo`'s `separating::face_axes`,
    // F61), so the builds read other axes from the first merge that turns
    // (PR 10046). The comparison ends there; the parting was
    // `pcurve_cylinder_chart_incident` after 2,954 before the merge was a
    // reading.
    holds_until_parting(
        "boss_union",
        (3020, 2781),
        PerRow {
            at_1e6: 1972,
            at_1e9: 1878,
            at_least: 1883,
        },
        &[],
        (
            Some(topo::SeparatingRead::SameAxis.erased()),
            topo::SeparatingRead::SameAxis.erased(),
        ),
        "work/inlane/under-the-guided-lift-boss-unions-bool-pair-gap-decisions-swap-order-under-the-apart-move.md",
    );
}

// The corpus documents this row runs: those a debug build replays twice
// at `Sym<f64>` in seconds. The others (`die`, `cup`, `tube_ring`, …) run
// through `revalue_census`; `kiss_carry` changes branch under both moves
// and is not compared, and `face_sketch` is not compared yet: it parts
// under the apart move (`work/inlane/under-the-apart-move-heat-sink-fins-parts-at-a-point-exactly-on-a-plane.md`).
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
                Owes {
                    laundered: &[$($owed),*],
                    flips: &[$($($flip),*)?],
                    after: &[$($($after),*)?],
                    ties: &[],
                },
            );
        }
    )*};
}

rows! {
    // In step: moved apart, an `EntersRead::Enters` is exactly 0 at the
    // nominal and the builds part after it
    // (`revalue_plate_param_apart_to_its_parting`).
    revalue_plate_param: "plate_param", InStep, 3938, [];
    revalue_die_chamfer: "die_chamfer", Apart, 1690, [];
    revalue_measured_web: "measured_web", Apart, 716, [];
    revalue_declared_tangency: "declared_tangency", Apart, 1217, [];
}

/// Apart: the cutter's placement reads a variable, so both builds run
/// its map and decide its transform and unit norms alike (were `p0` to
/// snap it at rest, the builds would part at `topo::PoseQueryRead::UnitNorm`).
///
/// Pinned red at the default ε. Since the arc-held ellipse's parameter
/// was anchored at zero (PR 9159), decision 971, a `period_near_mark`,
/// reads a margin of exactly 0 at the nominal. At the default ε the
/// apart move reads it one rounding positive (4.4e-16), the builds part
/// just after it, and the comparison falls back to the in-step move. At
/// 1e-6 and 1e-12 the move keeps the zero and the row holds
/// (`work/conic/cut-cylinders-apart-move-parts-at-a-period-mark-exactly-zero-at-its-anchor-since-9159.md`).
/// The in-step comparison's count includes the session box's ask of
/// each certified edge and of each carrier's stored extent, and four more
/// of a run's end (`geom_brep::EndRunRead::At`, PR 9793). A contact's touch
/// is read once for its record and not found first and read again, three
/// decisions fewer for each of four. The splitter asks no area of its
/// section, one fewer (PR 10664): 3114 compared. Which
/// way a loop turns is no choice among them: its reader records the
/// answer, and here only what its attempts read, as checks (`topo`'s
/// `loop_winding::turn`).
#[test]
fn revalue_cut_cylinder() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[geom_core::tolerance::DEFAULT_EPS],
        "revalue_cut_cylinder",
        &[
            "cut_cylinder: the row compared under another move than its pin",
            "compared: 3114,",
            "left: Some(InStep)",
            "right: Some(Apart)",
        ],
        || holds("cut_cylinder", Move::Apart, 1302, Owes::default()),
    );
}

/// In step: moved apart, its `topo::SeparatingRead::Gap` margins are decided in
/// another order and the builds part after decision 3996, the first
/// difference at #3997 (then `pcurve_chart_azimuth_frame`)
/// (`work/inlane/under-the-guided-lift-boss-unions-bool-pair-gap-decisions-swap-order-under-the-apart-move.md`,
/// which this row does not pin).
///
/// Its two ties are one reading on two rims, the boss's top and bottom:
/// whether a vertex of the rim it makes in the plate's top is on the
/// boss rim's arc over `(0, 2π/3)` (`topo`'s `ConicArc::hit`). Each rim is
/// cut in three, so the vertex at `4π/3` is opposite that arc's middle,
/// on a mark of `Period::near`. Its angle is an `atan2` of the moved
/// lengths, which keeps the mark at some steps and is one place off it at
/// others: off it at 1e-6 and 1e-12, on it at the default ε.
///
/// No side is read there. Each boss rim stands 0.5 m from the plate's
/// top, and `Span::read` answers a point off the carrier before it reads
/// an end's side or anything else off the copy. So this is not the reader
/// ledger row F31 marks *Not yet*, `Span::witness_params`, whose
/// witnesses can turn on a tie.
#[test]
fn revalue_boss_union() {
    holds(
        "boss_union",
        Move::InStep,
        3236,
        Owes {
            ties: &[Tie {
                predicate: geom_core::period::PeriodRow::NearMark.erased(),
                most: 2,
                within: ANGLE_ROUNDING,
                held_by: (
                    "crates/geom-brep/src/curve_pair/span_rows.rs",
                    "a_point_off_a_circle_is_off_an_arc_with_no_side_read",
                ),
            }],
            ..Owes::default()
        },
    );
}

/// **A tie covers a rounding off an exact zero, and no more of them than
/// it names** ([`untied`]).
#[test]
fn a_tie_covers_only_its_count_and_its_rounding() {
    let (tied, other) = (Asked::Plant.erased(), Asked::Doc.erased());
    let ties = [Tie {
        predicate: tied,
        most: 2,
        within: ANGLE_ROUNDING,
        held_by: ("", ""),
    }];
    let ulp = 8.881784197001252e-16;
    let owed = |flips: &[(Predicate, f64, f64)]| {
        let flips: Vec<_> = (flips.iter().enumerate())
            .map(|(k, &(p, at_p0, at_p1))| (k + 1, p, at_p0, at_p1))
            .collect();
        untied(&flips, &ties)
    };
    let one = (tied, 0.0, ulp);
    assert!(owed(&[one, (tied, 0.0, -ulp)]).is_empty(), "two roundings");
    assert_eq!(owed(&[one, one, one]), [tied], "a third");
    assert_eq!(owed(&[(tied, 0.0, -1.0e-4)]), [tied], "past a rounding");
    assert_eq!(owed(&[(tied, ulp, -ulp)]), [tied], "off no exact zero");
    assert_eq!(owed(&[(other, 0.0, ulp)]), [other], "another predicate");
}

/// Apart, a pinned red, and a main red before it was pinned: a census of
/// the loft's edge pairs reads two edges as exactly parallel at the
/// nominal (margin `0.0`), so the apart move flips it at decision 242 of
/// 1539 and the row compares in step — at the merge bases of the PR that
/// pinned it (#6341) as with it
/// (`work/inlane/under-the-apart-move-heat-sink-fins-parts-at-a-point-exactly-on-a-plane.md`).
#[test]
fn revalue_loft_prism() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "loft_prism under the apart move",
        &[
            "loft_prism: the row compared under another move than its pin",
            "after_flip: {}, flips: [], mode: Some(InStep), seen: {",
            "left: Some(InStep)\n right: Some(Apart)",
        ],
        || holds("loft_prism", Move::Apart, 259, Owes::default()),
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
        &test_utils::pinned_red::every_row(),
        "heat_sink_fins under the apart move",
        &[
            "heat_sink_fins: the row compared under another move than its pin",
            "after_flip: {}, flips: [], mode: Some(InStep), seen: {",
            "left: Some(InStep)\n right: Some(Apart)",
        ],
        || holds("heat_sink_fins", Move::Apart, 1353, Owes::default()),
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
            compare_moved(&cd.doc, Move::Apart, Until::Parting)
                .expect("a prefix comparison always answers")
        } else {
            compare_moved(&cd.doc, Move::Apart, Until::End)
                .or_else(|| compare_moved(&cd.doc, Move::InStep, Until::End))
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
            zeros,
            checks,
            asks,
            asks_less_picks,
        } = &found;
        eprintln!(
            "{} ({:.1?}) {mode:?}: compared {compared}, moved {moved}, drifted {drifted}, opaque {opaque}, escalated {escalated}, \
             laundered {laundered:?}, after_flip {after_flip:?}, flips {flips:?}, parted {parted:?}, \
             checks {checks}, {asks:?}, less their picks {asks_less_picks:?}",
            cd.name,
            t.elapsed()
        );
        if std::env::var_os("REVALUE_SEEN").is_some() {
            eprintln!("  seen {seen:?}, exact zeros {zeros:?}");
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
    let decide = |m: Sym<f64>| geom_core::k_stats::decide(Asked::Plant, Margin::of(m), band);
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
/// scope (`k_stats::checking`, as the side reader casts its rays) a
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
    let decide = |name: Asked, m: Sym<f64>| geom_core::k_stats::decide(name, Margin::of(m), band);
    let build = |d: f64| {
        let x = Sym::<f64>::from_f64(2.0) + Sym::param(w, d);
        record(|| {
            let _ = decide(Asked::Doc, x);
            geom_core::k_stats::checking(|| {
                let xx = x * x;
                let _ = decide(Asked::ReaderLaundered, xx - Sym::from_f64(xx.value()));
                let _ = decide(Asked::ReaderTie, Sym::param(w, d) - Sym::from_f64(0.25));
                if d > 0.3 {
                    let _ = decide(Asked::ReaderExtra, x);
                }
            });
            let _ = decide(Asked::DocAfter, x * x);
        })
        .1
    };
    let p1 = session(|| build(0.5));
    let found = session(|| {
        let p0 = build(0.25);
        assert!(
            p0.iter().any(|d| d.role == geom_core::k_stats::Role::Check),
            "the recorder tags the checks"
        );
        compare_decisions(&p0, &p1, Until::End, &|s| (s == w).then_some(0.25), &|s| {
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
        BTreeSet::from([Asked::ReaderLaundered.erased()]),
        "the checks' laundering is caught"
    );
}

/// What is done to two builds' records, `p0`'s first, before they are
/// read.
type Edit = fn(&mut [Decision], &mut Vec<Decision>);

/// What a plant asks for in [`planted`].
#[derive(Default)]
struct Plant<'a> {
    /// The ask's decisions, given `x` and how far it moved.
    ask: Option<&'a dyn Fn(Sym<f64>, f64)>,
    /// Decided after the ask, as choices.
    after: Option<&'a dyn Fn(Sym<f64>, f64)>,
    /// See [`Edit`].
    edit: Option<Edit>,
}

/// Decides `m` under `name`, at a unit row's band.
fn plant(name: impl geom_core::Names, m: Sym<f64>) {
    let band = geom_core::Band::new(1.0e-9, 1.0e-8).unwrap();
    let _ = geom_core::k_stats::decide(name, geom_core::Margin::of(m), band);
}

/// [`plant`] by sign alone, as the walks' ties are read.
fn plant_signed(name: impl geom_core::Names, m: Sym<f64>) {
    let _ = geom_core::k_stats::decide(name, geom_core::Margin::of(m), geom_core::Band::least());
}

/// An ask of the embedding question: its decisions checks, under its row.
fn planted_ask(walk: impl FnOnce()) {
    geom_core::k_stats::checking(|| geom_core::k_stats::unlogged(QUESTION, walk));
}

/// Two builds, `x` at 0 and at 1e-6, compared to their choices' parting:
/// each decides a choice, asks, decides a check, then what comes after.
fn planted(p: &Plant) -> Found {
    use geom_core::Real;
    let w = ParamSymbol::new(12);
    let build = |d: f64| {
        let x = Sym::param(w, d);
        record(|| {
            plant(Asked::AskFirst, Sym::from_f64(1.0) + x);
            if let Some(ask) = p.ask {
                planted_ask(|| ask(x, d));
            }
            geom_core::k_stats::checking(|| plant(Asked::AskCheck, Sym::from_f64(5.0) + x));
            if let Some(after) = p.after {
                after(x, d);
            }
        })
        .1
    };
    let mut p1 = session(|| build(1.0e-6));
    session(|| {
        let mut p0 = build(0.0);
        if let Some(edit) = p.edit {
            edit(&mut p0, &mut p1);
        }
        let at = |d: f64| move |s: ParamSymbol| (s == w).then_some(d);
        compare_decisions(&p0, &p1, Until::Parting, &at(0.0), &at(1.0e-6))
            .expect("a prefix answers")
    })
}

/// A walk's margin that moves and re-values.
fn walks(x: Sym<f64>) {
    use geom_core::Real;
    plant(Asked::AskWalk, Sym::from_f64(2.0) + x);
}

/// **An ask is read to its first turn, which must be a tie, and parts
/// nothing else.** Past the turn nothing is read, though a constant that
/// should have moved stands there; the build's choices and the check
/// after the ask are read whole.
#[test]
fn an_ask_ends_at_a_tie_and_parts_nothing_else() {
    use geom_core::Real;
    let ending = |turn: &dyn Fn(Sym<f64>, f64) -> Sym<f64>| {
        planted(&Plant {
            ask: Some(&|x, d| {
                walks(x);
                plant_signed(Asked::AskTurn, turn(x, d));
                plant(Asked::AskWalk, Sym::from_f64(3.0 + d));
            }),
            after: Some(&|x, _| plant(Asked::AskNext, Sym::from_f64(4.0) + x)),
            ..Plant::default()
        })
    };
    let moved = ending(&|x, _| x);
    assert_eq!(
        (moved.compared, moved.checks, moved.parted),
        (2, 1, None),
        "the build is read whole: {moved:?}"
    );
    assert!(moved.flips.is_empty(), "{moved:?}");
    assert_eq!(
        (moved.asks.taken, moved.asks.compared, moved.asks.moved),
        (3, 2, 2),
        "the ask is read to its turn: {moved:?}"
    );
    assert_eq!(asks_hold(&moved.asks, 2), Ok(()), "the move turned it");
    assert!(asks_hold(&moved.asks, 3).is_err(), "under the floor");

    // The signs part, and no DAG says why.
    let opaque = |at: f64| ending(&move |_, d| Sym::from_computed(if d == 0.0 { 0.0 } else { at }));
    assert_eq!(asks_hold(&opaque(-1.0e-15).asks, 1), Ok(()), "rounding");
    for at in [1.0e-12, 1.0e-6, -0.5] {
        let found = opaque(at);
        assert!(asks_hold(&found.asks, 1).is_err(), "{at:e}: {found:?}");
    }

    let constant = ending(&|_, d| Sym::from_f64(d));
    assert_eq!(
        constant.asks.laundered,
        BTreeSet::from([Asked::AskTurn.erased()])
    );
    assert!(asks_hold(&constant.asks, 1).is_err(), "{constant:?}");
}

/// **What else fails an ask**: nothing re-valued, a DAG that is not the
/// `p0` build's own bits, a margin escalated, and walks that part with no
/// answer turned, by another predicate or by ending sooner.
#[test]
fn an_ask_that_shows_nothing_or_parts_at_no_answer_fails() {
    use geom_core::Real;
    let refused = |what: &str, ask: &dyn Fn(Sym<f64>, f64), edit: Option<Edit>| {
        let found = planted(&Plant {
            ask: Some(ask),
            edit,
            ..Plant::default()
        });
        assert!(asks_hold(&found.asks, 1).is_err(), "{what}: {found:?}");
        found
    };
    refused("nothing decided", &|_, _| (), None);
    refused(
        "nothing re-valued",
        &|_, d| plant(Asked::AskWalk, Sym::from_computed(2.0 + d)),
        None,
    );
    let constant = refused(
        "a constant that turns nothing",
        &|x, d| {
            walks(x);
            plant(Asked::AskWalk, Sym::from_f64(2.0 + d));
        },
        None,
    );
    assert!(constant.asks.parted.is_empty(), "{constant:?}");
    let twice = |x: Sym<f64>, _: f64| {
        walks(x);
        walks(x);
    };
    let drifted = refused("drifted", &twice, Some(|a, _| a[1].value = Some(2.5)));
    assert_eq!(drifted.asks.drifted, 1, "{drifted:?}");
    let escalated = refused(
        "escalated",
        &twice,
        Some(|a, b| {
            a[1].sign = None;
            b[1].sign = None;
        }),
    );
    assert_eq!(escalated.asks.escalated, 1, "{escalated:?}");
    let other = refused(
        "another predicate",
        &|x, d| {
            walks(x);
            plant(
                if d == 0.0 { Asked::AskA } else { Asked::AskB },
                x + Sym::from_f64(1.0),
            );
        },
        None,
    );
    assert_eq!(other.asks.parted[0].turned, None, "{other:?}");
    let sooner = |ends: f64| {
        move |x: Sym<f64>, d: f64| {
            walks(x);
            if d != ends {
                walks(x);
            }
        }
    };
    refused("p0 ends sooner", &sooner(0.0), None);
    refused("p1 ends sooner", &sooner(1.0e-6), None);
}

/// **Only the asks before the builds' parting are read**, since past it
/// the two are put to two bodies; and builds in step that ask a different
/// number of times are refused outright.
#[test]
fn an_ask_past_the_builds_parting_is_not_read() {
    use geom_core::Real;
    let laundered_ask = |d: f64| planted_ask(|| plant(Asked::AskWalk, Sym::from_f64(2.0 + d)));
    let past = planted(&Plant {
        ask: Some(&|x, _| walks(x)),
        after: Some(&|x, d| {
            let one = x + Sym::from_f64(1.0);
            plant(if d == 0.0 { Asked::AskA } else { Asked::AskB }, one);
            laundered_ask(d);
        }),
        ..Plant::default()
    });
    assert!(past.parted.is_some(), "the builds part: {past:?}");
    assert_eq!(past.asks.taken, 1, "the ask before it alone: {past:?}");
    assert_eq!(asks_hold(&past.asks, 1), Ok(()), "{past:?}");

    let more = std::panic::catch_unwind(|| {
        planted(&Plant {
            ask: Some(&|x, _| walks(x)),
            after: Some(&|_, d| {
                if d != 0.0 {
                    laundered_ask(d);
                }
            }),
            ..Plant::default()
        })
    });
    assert!(more.is_err(), "one build asks once more: {more:?}");
}

/// **With the copy picks left out, a pick the builds answer apart sets
/// aside the one reading that names the copy, and nothing else.** The
/// stream as taken ends at the pick.
#[test]
fn a_pick_answered_apart_sets_aside_only_the_reading_of_its_copy() {
    use geom_core::Real;
    // `named`: read a period off on the other copy, at `p1` alone.
    fn walk(picks: bool, named: impl geom_core::Names) -> Found {
        planted(&Plant {
            ask: Some(&move |x, d| {
                walks(x);
                if picks {
                    let mark = if d == 0.0 { 0.0 } else { -8.0e-16 };
                    plant_signed(
                        geom_core::period::PeriodRow::NearMark,
                        Sym::from_computed(mark),
                    );
                    if d != 0.0 {
                        plant(geom_core::period::PeriodRow::NearMark, Sym::from_f64(6.0));
                    }
                }
                let copy = if d == 0.0 { -0.7 } else { 1.4 };
                plant(named, x + Sym::from_f64(copy));
                walks(x);
            }),
            ..Plant::default()
        })
    }
    let apart = walk(true, geom_brep::SpanRead::EndSide);
    assert_eq!(asks_hold(&apart.asks_less_picks, 2), Ok(()), "{apart:?}");
    assert_eq!(
        (
            apart.asks_less_picks.on_two_copies,
            apart.asks_less_picks.compared
        ),
        (1, 2),
        "{apart:?}"
    );
    assert_eq!(apart.asks.compared, 2, "as taken, to the pick: {apart:?}");
    for (what, found) in [
        (
            "no pick was answered apart",
            walk(false, geom_brep::SpanRead::EndSide),
        ),
        ("another reading", walk(true, Asked::AskTurn)),
    ] {
        assert!(
            asks_hold(&found.asks_less_picks, 1).is_err(),
            "{what}: {found:?}"
        );
    }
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
    use geom_core::predicate::{Band, Margin};
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    let w = ParamSymbol::new(9);
    let decide = |name: Asked, m: Sym<f64>| geom_core::k_stats::decide(name, Margin::of(m), band);
    let build = |d: f64, branches: bool, laundered_split: bool| {
        let x = Sym::param(w, d);
        record(|| {
            let split = decide(
                Asked::Split,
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
            let _ = decide(Asked::Arm, arm);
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
        branching.laundered.is_empty()
            && branching.after_flip == BTreeSet::from([Asked::Arm.erased()]),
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
        self_flip.laundered == BTreeSet::from([Asked::Split.erased()]),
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
                let _ = geom_core::k_stats::decide(Asked::Op, Margin::of(m), band);
            }
        })
        .1
    };
    let p1 = session(|| decide_all(0.01));
    let names: Vec<&str> = ops(0.0).iter().map(|(n, _)| *n).collect();
    let drifted: Vec<&'static str> = session(|| {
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
            .filter(|(_, d)| d.role == geom_core::k_stats::Role::Check)
            .collect();
        let ties: Vec<(usize, Predicate)> = checks
            .iter()
            .filter(|(_, d)| d.value == Some(0.0))
            .map(|&(k, d)| (k + 1, d.predicate))
            .collect();
        let mut by_predicate: BTreeMap<Predicate, usize> = BTreeMap::new();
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
    let ev = editor_core::test_support::evaluate::<f64>(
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
