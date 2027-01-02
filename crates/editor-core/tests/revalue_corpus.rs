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
use editor_core::test_support::evaluate;
use editor_core::{CancelToken, EvalOptions, Evaluation, FreeVar, ProfileDoc, VarId};
use geom_core::predicate::Sign;
use geom_core::sym::revalue::{Decision, Question, record, revalue};
use geom_core::{ParamSymbol, Predicate, Sym, Tol};

use crate::corpus;

geom_core::decisions! {
    /// What these rows' planted readings decide.
    enum Asked {
        Arm,
        Doc,
        DocAfter,
        Laundering,
        OffExtra,
        OffLast,
        OffTail,
        OffLaundered,
        OffUndecided,
        Op,
        Plant,
        ReaderExtra,
        ReaderLaundered,
        ReaderTie,
        Routed,
        Split,
        Step,
        StepExtra,
        StepLaundered,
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
/// Such a margin turns a question's steps alone ([`Found::turned_steps`]).
/// How many margins change their bits under the move is not the same either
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

/// What nothing read of one question's steps, before the builds part.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Left {
    /// The steps that re-value, past the first where the two routes differ,
    /// and that find none of `p1`'s ([`matched`]).
    unread: usize,
    /// The steps that reach an opaque value, and so re-value to nothing.
    opaque: usize,
}

/// A decision the two builds answered with different signs: its index (from
/// 1), predicate, and margin at `p0` and at `p1`.
type Flip = (usize, Predicate, f64, f64);

/// Where the verdicts on two builds' node records differ: the index (from
/// 1), and what each build's says there, `None` past its last.
type Said = (usize, Option<(Predicate, Sign)>, Option<(Predicate, Sign)>);

/// One list of pairs re-valued ([`tally`]).
#[derive(Default, Debug)]
struct Tally {
    /// The pairs.
    compared: usize,
    /// Those whose margin moved between `p0` and `p1` AND re-valued: a
    /// margin that moved but went opaque proves nothing, and neither does a
    /// document where nothing moved.
    moved: usize,
    /// Those whose DAG, re-valued at `p0` itself, is not the `p0` build's
    /// own bits: `revalue` has drifted from how `Sym` builds.
    drifted: usize,
    /// Those whose DAG reached an opaque value.
    opaque: usize,
    /// Those of a decision that the `p0` build's numeric channel left
    /// indeterminate over a real margin ([`Decision::answered`]): where a session that discharges as it decides could prove
    /// `Zero` ([`session`]).
    escalated: usize,
    /// Predicates whose re-valued margin is not the `p1` build's.
    laundered: BTreeSet<Predicate>,
    /// The same, after a decision the builds answered with different signs:
    /// possibly two margins under one name.
    after_flip: BTreeSet<Predicate>,
    /// Every decision the builds answered with different signs.
    flips: Vec<Flip>,
    /// Every predicate the `p0` build decided, with its count.
    seen: BTreeMap<Predicate, usize>,
}

/// What one document's comparison found ([`compare_decisions`]).
#[derive(Default, Debug)]
struct Found {
    /// The choices the two builds took, in step.
    compared: usize,
    /// The choices whose margin moved and re-valued: the row's power.
    moved: usize,
    /// [`Tally::drifted`], over the choices, the checks and the steps.
    drifted: usize,
    /// [`Tally::opaque`], over the choices and the checks: a step's is in
    /// `left`.
    opaque: usize,
    /// [`Tally::escalated`], over the choices and the checks.
    escalated: usize,
    /// [`Tally::laundered`], over all three.
    laundered: BTreeSet<Predicate>,
    /// [`Tally::after_flip`], over the choices and the checks.
    after_flip: BTreeSet<Predicate>,
    /// The choices the builds answered with different signs.
    flips: Vec<Flip>,
    /// How the variables moved.
    mode: Option<Move>,
    /// Every predicate the `p0` build's choices decided, with its count.
    seen: BTreeMap<Predicate, usize>,
    /// Where the two builds parted, when the census compared only the
    /// choices before it: (choices in common, choices at `p0`, the `p0`
    /// predicate at the first difference).
    parted: Option<(usize, usize, Predicate)>,
    /// The checks paired.
    checks: usize,
    /// The checks the builds answered with different signs.
    turned_checks: Vec<Flip>,
    /// The steps ([`Decision::off_record`]) before the builds part that were
    /// re-valued to the `p1` build's bits, or laundered.
    steps: usize,
    /// The steps before it that were not, by the question they are steps of
    /// ([`Question::name`]).
    left: BTreeMap<&'static str, Left>,
    /// The steps past the parting, which nothing reads.
    past: usize,
    /// The questions that hold a step the builds answered with different
    /// signs, before the two routes otherwise differ.
    turned_steps: usize,
    /// The steps read in order that the numeric channel left indeterminate:
    /// an attempt set aside is no reading of a node's, and one the node
    /// rests on is on its record (`on_record`).
    undecided_steps: usize,
    /// Where the verdicts on the builds' node records differ
    /// ([`records_differ`]).
    records: Vec<Said>,
    /// The escalations the `p0` build's nodes hold on their records: a
    /// scope whose verdicts are unlogged hands its escalations to the
    /// node where it refused, and this is where the row sees them.
    on_record: usize,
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

/// One build of a document.
struct Built {
    /// Its decisions, on a node's record or not.
    decisions: Vec<Decision>,
    /// The verdicts its nodes' records hold, a question's answer among them
    /// ([`geom_core::k_stats::read_in_turn_with`]), which is no margin and
    /// so no [`Decision`].
    said: Vec<(Predicate, Sign)>,
    /// How many escalations they hold.
    escalations: usize,
}

/// `doc`'s build under `opts`.
fn build(doc: &ProfileDoc, opts: &EvalOptions) -> Built {
    let ((said, escalations), decisions) = record(|| {
        let ev: Evaluation<Sym<f64>> =
            evaluate(doc, None, &CancelToken::new(), opts, Tol::witness());
        let nodes = || ev.order.iter().filter_map(|&id| ev.stand(id).ok());
        let said = nodes()
            .flat_map(|built| built.verdicts().iter().map(|v| (v.predicate, v.sign)))
            .collect();
        (said, nodes().map(|built| built.escalations().len()).sum())
    });
    Built {
        decisions,
        said,
        escalations,
    }
}

/// Where two builds' verdicts differ: each that turned, as long as the
/// names agree, and then the first of another name.
fn records_differ(p0: &[(Predicate, Sign)], p1: &[(Predicate, Sign)]) -> Vec<Said> {
    let named = p0.iter().zip(p1).take_while(|(a, b)| a.0 == b.0).count();
    (0..p0.len().max(p1.len()))
        .take(named + 1)
        .map(|k| (k + 1, p0.get(k).copied(), p1.get(k).copied()))
        .filter(|(_, a, b)| a != b)
        .collect()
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

/// `decisions` split into the choices and the checks
/// ([`geom_core::k_stats::Role`]), less those taken in an unlogged scope or
/// inside an attempt ([`Decision::off_record`]), which are read apart
/// ([`steps`]). Another sign of a check can only make the build refuse, and
/// both builds built, so a check cannot part or flip a document's row.
///
/// What is left is not all on a node's record: a reading run under
/// [`geom_core::k_stats::detached`] and dropped is among them, unmarked
/// (`work/scalar/a-reading-dropped-by-detached-stays-on-the-symbolic-layers-decision-log.md`).
fn streams(decisions: &[Decision]) -> (Vec<Decision>, Vec<Decision>) {
    (decisions.iter().filter(|d| d.off_record.is_none()).cloned())
        .partition(|d| d.role == geom_core::k_stats::Role::Choice)
}

/// The questions asked after one check and before the next.
struct Stretch {
    /// That check's predicate, `None` before the first.
    after: Option<Predicate>,
    asked: Vec<Asking>,
}

/// One question, as one build asked it.
struct Asking {
    question: Question,
    steps: Vec<Decision>,
}

/// **The decisions taken in an unlogged scope or inside an attempt**
/// ([`Decision::off_record`]), by question, and by where it was asked: one
/// list for each stretch from a choice to the next, and in it one for each
/// stretch from a check to the next. The route a question walks differs
/// from build to build, so two builds' steps pair within one question
/// ([`paired`]), and past where the routes differ by what they re-value to
/// ([`matched`]): a route that asks one step more hides nothing of the rest.
///
/// What a question's steps steer shows in its answer, which is on the node's
/// record and is no decision here: [`records_differ`] compares those.
///
/// Within a stretch the `k`-th question pairs with the `k`-th, as long as
/// their names agree. Where one build asks a question of one name once more,
/// the later ones pair out of step, and their margins read as laundered: the
/// row reds, and passes nothing over.
fn steps(decisions: &[Decision]) -> Vec<Vec<Stretch>> {
    let open = |after| Stretch {
        after,
        asked: Vec::new(),
    };
    let mut choices = vec![vec![open(None)]];
    for d in decisions {
        let Some(stretches) = choices.last_mut() else {
            unreachable!("one stretch at least")
        };
        if let Some(question) = d.off_record {
            let Some(Stretch { asked, .. }) = stretches.last_mut() else {
                unreachable!("one stretch at least")
            };
            match asked.last_mut() {
                Some(last) if last.question == question => last.steps.push(d.clone()),
                _ => asked.push(Asking {
                    question,
                    steps: vec![d.clone()],
                }),
            }
        } else if d.role == geom_core::k_stats::Role::Choice {
            choices.push(vec![open(None)]);
        } else {
            stretches.push(open(Some(d.predicate)));
        }
    }
    choices
}

/// The parameters a margin is re-valued at.
type Env<'a> = &'a dyn Fn(ParamSymbol) -> Option<f64>;

/// The two builds' decisions compared: the choices paired ([`paired`]) and
/// read ([`tally`]) as far as `until` says. The checks are paired among
/// themselves, up to their own
/// first difference, and re-valued as the choices are: a laundering
/// among them counts in `laundered`, while one of their flips, and what
/// follows it, parts and flips nothing. Past that difference a build may
/// have checked something the other did not (a ray aimed elsewhere),
/// and nothing on the record says which reading a decision belongs to,
/// so no later pair is known to be one decision
/// (`work/honejoin/revalue-pairs-the-ray-casters-decisions-only-to-their-first-difference.md`).
///
/// The steps are read question by question ([`steps`]), up to the last
/// choice the builds share.
fn compare_decisions(
    p0: &[Decision],
    p1: &[Decision],
    until: Until,
    env0: Env<'_>,
    env: Env<'_>,
) -> Option<Found> {
    let ((d0, f0), (d1, f1)) = (streams(p0), streams(p1));
    let common = paired(&d0, &d1, |p| matches!(until, Until::Turn(t) if t == p));
    let parts = common < d0.len().max(d1.len());
    if parts && matches!(until, Until::End) {
        return None;
    }
    let parted = parts.then(|| {
        let at = d0
            .get(common)
            .map_or(geom_core::UNNAMED_PREDICATE, |d| d.predicate);
        (common, d0.len(), at)
    });
    let choices = tally(d0.iter().zip(&d1).take(common), env0, env);
    let checked = paired(&f0, &f1, |_| false);
    let checks = tally(f0.iter().zip(&f1).take(checked), env0, env);
    let mut found = Found::of(choices, checks, parted);
    let (s0, s1) = (steps(p0), steps(p1));
    // What follows the last shared choice of two builds that part is read
    // on two routes.
    let shared = common + usize::from(!parts);
    found.past = (s0.iter().skip(shared).flatten())
        .flat_map(|stretch| &stretch.asked)
        .map(|asking| asking.steps.len())
        .sum();
    for (q0, q1) in s0.iter().zip(&s1).take(shared) {
        // Past two checks of other names no later stretch is known to be
        // one, and past two questions of other names no later question.
        let mut one = true;
        for (k, stretch) in q0.iter().enumerate() {
            one = one && q1.get(k).is_some_and(|other| other.after == stretch.after);
            let others = if one { q1[k].asked.as_slice() } else { &[] };
            let named = (stretch.asked.iter().zip(others))
                .take_while(|(a, b)| a.question.name == b.question.name)
                .count();
            for (j, asking) in stretch.asked.iter().enumerate() {
                let other = others[..named].get(j).map_or(&[][..], |b| &b.steps);
                found.question(asking, other, env0, env);
            }
        }
    }
    Some(found)
}

impl Found {
    /// The choices' and the checks' tallies. Each is taken apart field by
    /// field, so that a field of one cannot be dropped unsaid.
    fn of(choices: Tally, checks: Tally, parted: Option<(usize, usize, Predicate)>) -> Self {
        let Tally {
            compared,
            moved,
            mut drifted,
            mut opaque,
            mut escalated,
            mut laundered,
            mut after_flip,
            flips,
            seen,
        } = choices;
        let Tally {
            compared: checked,
            // The floors are the choices'.
            moved: _,
            drifted: drifted_checks,
            opaque: opaque_checks,
            // A check the f64 channel escalated is as much a gate failure as
            // a choice: tier 3's readings are checks.
            escalated: escalated_checks,
            laundered: laundered_checks,
            after_flip: after_flip_checks,
            flips: turned_checks,
            seen: _,
        } = checks;
        drifted += drifted_checks;
        opaque += opaque_checks;
        escalated += escalated_checks;
        laundered.extend(laundered_checks);
        after_flip.extend(after_flip_checks);
        Self {
            compared,
            moved,
            drifted,
            opaque,
            escalated,
            laundered,
            after_flip,
            flips,
            seen,
            parted,
            checks: checked,
            turned_checks,
            ..Self::default()
        }
    }

    /// Reads one question's steps against the other build's of the same
    /// question, none where it is not known to have asked it.
    fn question(&mut self, asking: &Asking, other: &[Decision], env0: Env<'_>, env: Env<'_>) {
        let steps = &asking.steps;
        let in_order = paired(steps, other, |_| true);
        let Tally {
            compared,
            moved: _,
            drifted,
            opaque,
            escalated,
            laundered,
            // The pairing ends at the first that turned, so nothing follows.
            after_flip: _,
            flips,
            seen: _,
        } = tally(steps.iter().zip(other).take(in_order), env0, env);
        self.drifted += drifted;
        self.undecided_steps += escalated;
        self.laundered.extend(laundered);
        self.turned_steps += flips.len();
        let rest: Vec<_> = (steps[in_order..].iter())
            .filter_map(|d| Some((d.predicate, revalued(d, env)?)))
            .collect();
        let others: Vec<_> = (other[in_order..].iter())
            .map(|d| (d.predicate, own(d)))
            .collect();
        let matched = matched(&rest, &others);
        self.steps += compared - opaque + matched;
        let left = Left {
            unread: rest.len() - matched,
            opaque: opaque + steps.len() - in_order - rest.len(),
        };
        if left != Left::default() {
            let all = self.left.entry(asking.question.name).or_default();
            all.unread += left.unread;
            all.opaque += left.opaque;
        }
    }
}

/// **How many decisions of two lists pair in order**: up to the first of
/// another name, or through the first that the builds answered with
/// different signs, under a predicate whose turn `ends` the pairing. Past a
/// turned choice of what to read, two builds read different things and
/// would pair by name alone.
fn paired(p0: &[Decision], p1: &[Decision], ends: impl Fn(Predicate) -> bool) -> usize {
    let named = (p0.iter().zip(p1))
        .take_while(|(a, b)| a.predicate == b.predicate)
        .count();
    (p0.iter().zip(p1).take(named))
        .position(|(a, b)| a.sign != b.sign && ends(a.predicate))
        .map_or(named, |k| k + 1)
}

/// **How many of `p0`'s steps find, in order, one of `p1`'s of their name
/// and of the bits they re-value to**: the longest such pairing. It reads
/// two routes past where they differ, where one name can be two margins. So
/// it cannot tell a step that one build alone takes from a laundering, and a
/// step left over may be either: that is why their count is pinned
/// ([`Left::unread`]).
fn matched(p0: &[(Predicate, f64)], p1: &[(Predicate, f64)]) -> usize {
    // The longest pairing of what is read so far with each prefix of `p1`.
    let mut longest = vec![0; p1.len() + 1];
    for a in p0 {
        let mut before = 0;
        for (k, b) in p1.iter().enumerate() {
            let here = if a.0 == b.0 && same(a.1, b.1) {
                before + 1
            } else {
                longest[k].max(longest[k + 1])
            };
            before = std::mem::replace(&mut longest[k + 1], here);
        }
    }
    longest[p1.len()]
}

/// Whether two margins are one, bit for bit.
fn same(x: f64, y: f64) -> bool {
    x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan())
}

/// The margin `d` decided.
fn own(d: &Decision) -> f64 {
    d.value.expect("Sym<f64>")
}

/// `d`'s margin re-valued at `env`, `None` where its DAG reaches an opaque
/// value. A bound beside an identity's node re-values to nothing too.
fn revalued(d: &Decision, env: Env<'_>) -> Option<f64> {
    (!d.bounds_another_real).then(|| revalue(d.node, env))?
}

/// Re-values each pair's `p0` margin at `p0` (`env0`, the drift self-check)
/// and at `p1` (`env`) against the `p1` build's. A mismatch is a
/// laundering, or, once an EARLIER decision was answered with another
/// sign at `p1`, kept apart in `after_flip`: past a flip the builds may
/// decide one predicate over two margins. A flip parts nothing itself.
fn tally<'a>(
    pairs: impl Iterator<Item = (&'a Decision, &'a Decision)>,
    env0: Env<'_>,
    env: Env<'_>,
) -> Tally {
    let mut found = Tally::default();
    for (k, (a, b)) in pairs.enumerate() {
        found.compared += 1;
        // A NaN margin is a domain violation, which no session
        // discharges.
        if !a.answered && !a.value.is_some_and(f64::is_nan) {
            found.escalated += 1;
        }
        *found.seen.entry(a.predicate).or_default() += 1;
        let (v0, v1) = (own(a), own(b));
        if revalued(a, env0).is_some_and(|r| !same(r, v0)) {
            found.drifted += 1;
        }
        match revalued(a, env) {
            None => found.opaque += 1,
            Some(r) => {
                if !same(v0, v1) {
                    found.moved += 1;
                }
                if !same(r, v1) {
                    let flipped = found.flips.first();
                    if std::env::var_os("REVALUE_DETAIL").is_some() {
                        eprintln!(
                            "  {} #{} {}: p0 {v0:e}, re-valued {r:e}, p1 {v1:e}{}",
                            flipped.map_or("laundered", |_| "after_flip"),
                            k + 1,
                            a.predicate,
                            flipped.map_or(String::new(), |(f, p, ..)| format!(" (flip #{f} {p})"))
                        );
                    }
                    let into = match flipped {
                        Some(_) => &mut found.after_flip,
                        None => &mut found.laundered,
                    };
                    into.insert(a.predicate);
                }
            }
        }
        if a.sign != b.sign {
            found.flips.push((k + 1, a.predicate, v0, v1));
        }
    }
    found
}

/// A row's pins of what nothing read of each question's steps
/// ([`Found::left`]), one for each that leaves any at some ε: those unread,
/// and those opaque.
type Pinned<'a> = &'a [(&'a str, PerRow, PerRow)];

/// Holds `found` to the row's pins, naming each question whose count moved.
///
/// # Panics
///
/// Where one did.
fn hold_left(name: &str, found: &Found, pins: Pinned<'_>) {
    let pin = |question: &str| {
        let pin = pins.iter().find(|(q, ..)| *q == question);
        pin.map_or(Left::default(), |(_, unread, opaque)| Left {
            unread: unread.here(name),
            opaque: opaque.here(name),
        })
    };
    let names: BTreeSet<&str> = (pins.iter().map(|(q, ..)| *q))
        .chain(found.left.keys().copied())
        .collect();
    let moved: Vec<String> = (names.into_iter())
        .map(|q| (q, pin(q), found.left.get(q).copied().unwrap_or_default()))
        .filter(|(_, pinned, now)| pinned != now)
        .map(|(q, pinned, now)| format!("{q}: {pinned:?} pinned, {now:?} now"))
        .collect();
    assert!(
        moved.is_empty(),
        "{name}: what nothing read of these questions' steps moved, each named by its ledger row \
         or by the key of what its attempts answer: {moved:?}. A LAUNDERING PAST WHERE A \
         QUESTION'S TWO ROUTES DIFFER SHOWS HERE AND NOWHERE ELSE, as a step more unread: look \
         for a computed value that re-enters as a constant in that question before the pin is \
         moved. Else the question takes another route, or more of its steps are opaque \
         ({found:?})"
    );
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
        let found = compare_decisions(
            &p0.decisions,
            &p1.decisions,
            until,
            &|s| env0.get(&s).copied(),
            &|s| env.get(&s).copied(),
        );
        found.map(|found| Found {
            mode: Some(mode),
            records: records_differ(&p0.said, &p1.said),
            on_record: p0.escalations,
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
    /// What nothing read of its questions' steps.
    left: Pinned<'a>,
}

/// Holds that a work item is a file, named from the repository's root.
#[track_caller]
fn is_filed(name: &str, item: &str) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert!(
        root.join(item).is_file(),
        "{name}: the owed item {item} is no file"
    );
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
    assert_eq!(
        found.on_record, 0,
        "{name}: a node's record holds an escalation ({found:?})"
    );
    assert!(
        found.steps > 0,
        "{name}: no question's step was re-valued, so the row says nothing of them ({found:?})"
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
        is_filed(name, item);
    }
    let got: Vec<Predicate> = found.flips.iter().map(|(_, p, _, _)| *p).collect();
    let want: Vec<Predicate> = owes.flips.iter().map(|(p, _)| *p).collect();
    assert_eq!(
        got, want,
        "{name}: the decisions the builds answered with different signs are not the owed \
         ones, in order ({owes:?}) — a row owes none unless it names them — {found:?}"
    );
    let turned = |(_, a, b): &Said| a.zip(*b).filter(|(a, b)| a.0 == b.0).map(|(a, _)| a.0);
    let got: Vec<Option<Predicate>> = found.records.iter().map(turned).collect();
    let want: Vec<Option<Predicate>> = want.into_iter().map(Some).collect();
    assert_eq!(
        got, want,
        "{name}: the verdicts on the two builds' node records differ elsewhere than at the owed \
         flips (`None`: they take verdicts of other names from there): a question's answer turns, \
         or its steps steer a build ({found:?})"
    );
    let want_after: BTreeSet<Predicate> = owes.after.iter().copied().collect();
    let unnamed: BTreeSet<Predicate> = found.after_flip.difference(&want_after).copied().collect();
    assert!(
        unnamed.is_empty(),
        "{name}: a margin re-values away from the p1 build after a decision the builds answered \
         with different signs, under {unnamed:?}, which the row does not name — a laundering, or \
         two margins decided under one name; read which with REVALUE_DETAIL=1 ({found:?})"
    );
    hold_left(name, &found, owes.left);
}

/// A count pinned per ε row, each field named for the ε it holds at
/// (`at_least` at [`test_utils::least_eps`]).
#[derive(Clone, Copy, Debug, Default)]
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
/// that moved: the checks align apart ([`streams`]). Past it the row says
/// nothing, which the document's in-step row covers, and `past` counts the
/// steps there, about half of `plate_param`'s and three in five of
/// `boss_union`'s.
///
/// The builds take the same decisions at every ε row, so `in_step` (the
/// choices compared before the parting), `checks` (the checks paired),
/// `steps` and `past` (the `p0` build's steps before the parting and past
/// it) are one pin for every row. Two counts are not. Which steps turn on a
/// rounding, and so what is left unread ([`Left::unread`]), is a matter of
/// the step's own bits. So is how many margins move: a margin keeps its bits
/// under the `100·ε` step at one ε and changes them at another, both
/// residuals at rounding level (a carrier on its surface, a map's residual,
/// an incidence read) and others (a chord's side, an arc's or a line's span,
/// a radial chart read), so `moved` is floored per row.
fn holds_until_parting(
    name: &str,
    [in_step, checks, steps, past]: [usize; 4],
    (moved, left): (PerRow, Pinned<'_>),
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
    for item in owed.iter().map(|(_, i)| *i).chain([item]) {
        is_filed(name, item);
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
        found.on_record, 0,
        "{name}: a node's record holds an escalation ({found:?})"
    );
    let want: BTreeSet<Predicate> = owed.iter().map(|(p, _)| *p).collect();
    let got: BTreeSet<Predicate> = found.laundered.iter().copied().collect();
    assert_eq!(
        got, want,
        "{name}: the predicates re-valued away from the p1 build before the parting ({found:?})"
    );
    let unread: usize = found.left.values().map(|l| l.unread + l.opaque).sum();
    assert_eq!(
        [
            found.compared,
            found.checks,
            found.steps + unread,
            found.past
        ],
        [in_step, checks, steps, past],
        "{name}: [choices in step before the parting, checks paired, steps before it, steps past \
         it] are not the pinned ones, which hold at every ε row ({found:?})"
    );
    hold_left(name, &found, left);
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
}

/// `plate_param` under the apart move, to the zero it parts at. The last
/// decision in step is an `EntersRead::Enters` that reads exactly 0 at the
/// nominal and a side at `p1`, after which `p0` reads its tie by the
/// second order and `p1` does not.
///
/// Among the decisions in step are the certification's asks of the session
/// box, of each edge and of each carrier's stored extent
/// (`geom_brep::SessionBoxRead`), and among the checks the reader of a
/// loop's turn: one for each loop tier 3 asks it of, and a second for each
/// that runs clockwise (`topo`'s `loop_winding::turn`). What settles a pair
/// of the profile's segments is among the steps, and the pair's answer among
/// the choices (`profile::Gate::SegmentsMeet`).
#[test]
fn revalue_plate_param_apart_to_its_parting() {
    // Pinned red at main's reading
    // (`work/attempts/four-revalue-rows-are-pinned-red-at-mains-reading.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "plate_param to its parting",
        &[
            "plate_param: [choices in step before the parting",
            "are not the pinned ones",
        ],
        || {
            holds_until_parting(
                "plate_param",
                [3897, 7298, 2610, 2477],
                (
                    PerRow {
                        at_1e6: 2727,
                        at_1e9: 2743,
                        at_least: 2734,
                    },
                    &[
                        (
                            "F73",
                            PerRow {
                                at_1e6: 1,
                                at_1e9: 1,
                                at_least: 1,
                            },
                            PerRow::default(),
                        ),
                        // A pair settled by one reading at the nominal and by another
                        // where it moved.
                        (
                            "profile::Gate::SegmentsMeet",
                            PerRow {
                                at_1e6: 10,
                                at_1e9: 10,
                                at_least: 10,
                            },
                            PerRow::default(),
                        ),
                    ],
                ),
                &[],
                (
                    Some(geom_brep::EntersRead::Enters.erased()),
                    geom_brep::EntersRead::SectorOrder2Arm.erased(),
                ),
                "work/inlane/under-the-apart-move-heat-sink-fins-parts-at-a-point-exactly-on-a-plane.md",
            );
        },
    );
}

/// `boss_union` under the apart move, to where it parts. Nothing is
/// read as laundered before the parting: the boss's copy is placed by a
/// mate, not the identity bundle, so it runs its map at `p0` as at `p1`
/// (FORK-REST), and the two builds visit the separating axes in one
/// order where `p0`'s exactly axis-aligned faces used to merge them
/// (the owed item's `topo::SeparatingRead::Gap` swap).
///
/// The nominal's axis-aligned faces are one axis each way and the moved
/// ones, tilted, are kept (`topo`'s `separating::face_axes`, F61), so the two
/// builds read other axes from the first merge that turns. A
/// merge is off the record, which goes on in step past it to where one build
/// asks for a chart incidence and the other does not.
#[test]
fn revalue_boss_union_apart_to_its_parting() {
    // Pinned red at main's reading
    // (`work/attempts/four-revalue-rows-are-pinned-red-at-mains-reading.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "boss_union to its parting",
        &[
            "boss_union: [choices in step before the parting",
            "are not the pinned ones",
        ],
        || {
            holds_until_parting(
                "boss_union",
                [2479, 3926, 3014, 3915],
                (
                    PerRow {
                        at_1e6: 1668,
                        at_1e9: 1663,
                        at_least: 1695,
                    },
                    &[(
                        "F54",
                        PerRow {
                            at_1e6: 4,
                            at_1e9: 34,
                            at_least: 8,
                        },
                        PerRow::default(),
                    )],
                ),
                &[],
                (None, geom_brep::ChartIncidence::Cylinder.erased()),
                "work/inlane/under-the-guided-lift-boss-unions-bool-pair-gap-decisions-swap-order-under-the-apart-move.md",
            );
        },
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
                    left: &[],
                },
            );
        }
    )*};
}

rows! {
    // In step: moved apart, an `EntersRead::Enters` is exactly 0 at the
    // nominal and the builds part after it
    // (`revalue_plate_param_apart_to_its_parting`).
    revalue_plate_param: "plate_param", InStep, 3270, [];
    revalue_die_chamfer: "die_chamfer", Apart, 1690, [];
    revalue_declared_tangency: "declared_tangency", Apart, 1217, [];
}

/// Apart. One step is left unread: an edge's two ends stand at one `x` at
/// the nominal, so the finish reads which comes first (`F73`, `geom_brep`'s
/// `first_by_coordinates`) at their `y`, and moved apart they part in `x`,
/// which answers it. Each build's margins re-value. Which end comes first
/// picks only the point that a reading is taken about, each as sound.
#[test]
fn revalue_measured_web() {
    let once = PerRow {
        at_1e6: 1,
        at_1e9: 1,
        at_least: 1,
    };
    holds(
        "measured_web",
        Move::Apart,
        716,
        Owes {
            left: &[("F73", once, PerRow::default())],
            ..Owes::default()
        },
    );
}

/// Apart: the cutter's placement reads a variable, so both builds run
/// its map and decide its transform and unit norms alike (were `p0` to
/// snap it at rest, the builds would part at `topo::PoseQueryRead::UnitNorm`).
///
/// Its steps turn on the period's marks as `boss_union`'s do
/// ([`revalue_boss_union`]), and at each ε a few are left unread. The
/// opaque ones are the same at every ε.
#[test]
fn revalue_cut_cylinder() {
    let opaque = |count| PerRow {
        at_1e6: count,
        at_1e9: count,
        at_least: count,
    };
    // Pinned red at main's reading
    // (`work/attempts/four-revalue-rows-are-pinned-red-at-mains-reading.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "cut_cylinder apart",
        &["cut_cylinder: what nothing read of these questions' steps moved"],
        || {
            holds(
                "cut_cylinder",
                Move::Apart,
                1302,
                Owes {
                    left: &[
                        (
                            "F54",
                            PerRow {
                                at_1e6: 8,
                                at_1e9: 0,
                                at_least: 0,
                            },
                            opaque(308),
                        ),
                        (
                            "topo::SideAtInfinityRead::Side",
                            PerRow {
                                at_1e6: 0,
                                at_1e9: 10,
                                at_least: 13,
                            },
                            opaque(46),
                        ),
                    ],
                    ..Owes::default()
                },
            );
        },
    );
}

/// In step: moved apart, the builds part
/// (`revalue_boss_union_apart_to_its_parting`).
///
/// Steps off the record turn here at every ε, each a `PeriodRow` mark an
/// angle stands on to its last place: a rim cut in three has a vertex
/// opposite each arc's middle, and an `atan2` of the moved lengths keeps
/// the mark at some steps and is one place off it at others. No decision on
/// the record turns with them. A build off a mark asks a step or two more,
/// and what is left unread is those, under one in a hundred of the steps.
#[test]
fn revalue_boss_union() {
    // Pinned red at main's reading
    // (`work/attempts/four-revalue-rows-are-pinned-red-at-mains-reading.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "boss_union in step",
        &["boss_union: the row compared under another move than its pin"],
        || {
            holds(
                "boss_union",
                Move::InStep,
                3236,
                Owes {
                    left: &[(
                        "F54",
                        PerRow {
                            at_1e6: 59,
                            at_1e9: 54,
                            at_least: 52,
                        },
                        PerRow::default(),
                    )],
                    ..Owes::default()
                },
            );
        },
    );
}

/// Apart. **What is left unread is how two edges meet**, asked of the loft's
/// straight cap edges, two of which are exactly parallel at the nominal, or
/// have two ends exactly level. The answer is one in both builds, and no
/// step of the other build is a partner to these:
///
/// - Two edges that are parallel at the nominal and tilted by the move, in 6
///   questions, 30 steps. The nominal reads what they share as a run (the
///   order of their ends along it, its length, and the gap between the
///   lines), and the moved build reads where they cross (the spans and the
///   gap there).
/// - Two edges that stay parallel, in 2 questions, one step each. Two pairs of
///   their ends tie in order at the nominal and part under the move, so the
///   run is measured to another end. The steps after it match.
///
/// So this move reads neither the order nor the length in the 6 questions.
/// [`the_loft_prism_reads_a_shared_run_in_step`] does, where both builds
/// read a run.
///
/// The opaque steps are the crossing of a spline wall and a cap, whose sine
/// is levered at a certified bound of the wall's curvature, an `f64` that
/// enters no scalar. Two of the eight take their arm from another candidate
/// in each build: at the nominal one wall bulges within a plane, bends
/// nowhere, and leaves the reach as the arm. Moved off that plane it is read
/// by a bound of its bend, and the arm is a sixth of the reach.
///
/// The loft's finish adds three questions' steps, and twelve crossings more:
///
/// - **which control point of a net bounds a direction** (`OneNetRead::Pair`,
///   its `Support` steps): the points tie at the nominal and part under the
///   move, so the two builds compare other pairs from there on. Each step's
///   own number moves, and none left unread stands in the moved build at the
///   number that it had at the nominal;
/// - **which end of an edge comes first** (`F73`), as `measured_web`'s
///   ([`revalue_measured_web`]), on two edges;
/// - **how far a sheet's piece is from a point** (`F74`,
///   `topo::CurvedSideRead::Piece`): a distance found by a search has no form
///   to re-value, so its steps are opaque.
#[test]
fn revalue_loft_prism() {
    let at_every = |count| PerRow {
        at_1e6: count,
        at_1e9: count,
        at_least: count,
    };
    let nets = PerRow {
        at_1e6: 234,
        at_1e9: 192,
        at_least: 135,
    };
    // Pinned red at the least ε, where `geom_brep::ContactRead::RowSpan` re-values
    // away from the moved build
    // (`work/leafrecord/loft-prisms-revalue-row-launders-a-row-span-at-the-least-eps.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[test_utils::least_eps()],
        "loft_prism apart",
        &[
            "loft_prism: the predicates whose margin re-values away from the p1 build",
            "laundered: {\"geom_brep::ContactRead::RowSpan\"}",
        ],
        || {
            holds(
                "loft_prism",
                Move::Apart,
                304,
                Owes {
                    left: &[
                        (EDGES_MEET, at_every(32), PerRow::default()),
                        (
                            "geom_brep::ContactRead::Crossing",
                            PerRow::default(),
                            at_every(20),
                        ),
                        ("geom_brep::OneNetRead::Pair", nets, PerRow::default()),
                        ("F73", at_every(2), PerRow::default()),
                        ("F74", PerRow::default(), at_every(52)),
                    ],
                    ..Owes::default()
                },
            );
        },
    );
    the_loft_prism_reads_a_shared_run_in_step();
}

/// How two straight edges meet, as a question is named.
const EDGES_MEET: &str = "topo::CensusRead::EdgesMeet";

/// **A shared run's order and length re-value to the moved build's bits.** In
/// step the loft is scaled whole, so edges parallel at the nominal stay so
/// and both builds read a run of them, and every length of it moves.
fn the_loft_prism_reads_a_shared_run_in_step() {
    let cd = corpus::documents()
        .into_iter()
        .find(|cd| cd.name == "loft_prism")
        .expect("loft_prism is a corpus document");
    let found = compare_moved(&cd.doc, Move::InStep, Until::End)
        .expect("in step the builds take the same decisions");
    assert!(
        !found.left.contains_key(EDGES_MEET),
        "a step of how two edges meet re-values to none of the scaled build's ({found:?})"
    );
    assert!(
        found.laundered.is_empty() && found.drifted == 0,
        "{found:?}"
    );
    let vars = continuous_vars(&cd.doc);
    let read = |at: BTreeMap<VarId, f64>, step: &str| -> Vec<f64> {
        let decisions = replayed(&at, |opts| build(&cd.doc, opts)).0.decisions;
        (decisions.iter())
            .filter(|d| d.off_record.is_some_and(|q| q.name == EDGES_MEET))
            .filter(|d| d.predicate.to_string() == step)
            .map(own)
            .collect()
    };
    for step in [
        "topo::CensusRead::SpanOrder",
        "topo::CensusRead::EdgesOverlap",
    ] {
        let nominal = read(vars.iter().map(|(id, _)| (*id, 0.0)).collect(), step);
        let scaled = read(offsets(&vars, Move::InStep), step);
        assert_eq!(
            nominal.len(),
            scaled.len(),
            "{step}: both builds read a run"
        );
        assert!(
            nominal.iter().zip(&scaled).any(|(a, b)| !same(*a, *b)),
            "{step}: no margin of it moves, so its re-valuing says nothing ({nominal:?})"
        );
    }
}

/// Apart: a point asked of a fin stands exactly on the plane of one of its
/// faces at the nominal, and no choice rests on it, since a boolean asks a
/// point only of the faces near it and records its side alone.
///
/// What is left unread stands past a tie, an exact zero at the nominal that
/// the move turns: two stored points of one coordinate, whose order then
/// falls to the next (F73). A point that three questions asked of a polygon,
/// whose first ray ran exactly along an edge, left steps unread until BYPIECE
/// PR 11074 handed each point question one solid's faces, whose ray walk stops
/// at its first count that is not zero: those steps are read in both builds
/// now, at every ε.
#[test]
fn revalue_heat_sink_fins() {
    let left = |at_1e6, at_1e9, at_least| PerRow {
        at_1e6,
        at_1e9,
        at_least,
    };
    holds(
        "heat_sink_fins",
        Move::Apart,
        1000,
        Owes {
            left: &[("F73", left(15, 15, 15), PerRow::default())],
            ..Owes::default()
        },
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
        let mut found = if std::env::var_os("REVALUE_APART").is_some() {
            compare_moved(&cd.doc, Move::Apart, Until::Parting)
                .expect("a prefix comparison always answers")
        } else {
            compare_moved(&cd.doc, Move::Apart, Until::End)
                .or_else(|| compare_moved(&cd.doc, Move::InStep, Until::End))
                .unwrap_or_else(|| compare_prefix(&cd.doc))
        };
        let seen = std::mem::take(&mut found.seen);
        eprintln!("{} ({:.1?}): {found:?}", cd.name, t.elapsed());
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
    let decide = |m: Sym<f64>| geom_core::k_stats::decide(Asked::Plant, Margin::of(m), band);
    let margins = |d: f64| {
        let x = at(d) * at(d);
        [
            x - Sym::from_f64(x.value()),
            x - at(d) * at(d),
            x - Sym::<f64>::from_computed(x.value()),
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
        (found.checks, found.turned_checks.len(), found.opaque),
        (2, 1, 0),
        "the two checks both builds took, of which the tie turned; the third is p1's alone"
    );
    assert_eq!(
        found.laundered,
        BTreeSet::from([Asked::ReaderLaundered.erased()]),
        "the checks' laundering is caught"
    );
}

/// **A decision taken in an unlogged scope aligns apart, and a laundering
/// among them is still caught.** Each build decides a document's
/// predicate, then in an unlogged scope a margin laundered through
/// `from_f64`, one left in the band's gap, and, at `p1` only, one more
/// ahead of the rest of its route, which ends on another laundered margin;
/// then the document's next. The document's decisions align, nothing flips,
/// parts or escalates, and the first laundering is reported. The last, past
/// where the routes part, matches nothing and is counted unread. Red where
/// the scopes' decisions are read with the document's (they part it, and the
/// undecided one counts), and where they are not read (the laundering is
/// missed).
#[test]
fn an_unlogged_laundering_is_caught_and_its_route_parts_nothing() {
    use geom_core::Real;
    use geom_core::predicate::{Band, Margin};
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    let w = ParamSymbol::new(13);
    let decide = |name: Asked, m: Sym<f64>| geom_core::k_stats::decide(name, Margin::of(m), band);
    let build = |d: f64| {
        let x = Sym::<f64>::from_f64(2.0) + Sym::param(w, d);
        record(|| {
            let _ = decide(Asked::Doc, x);
            #[expect(
                clippy::disallowed_methods,
                reason = "the row's subject: decisions the log does not hold"
            )]
            geom_core::k_stats::unlogged("a test row", || {
                let xx = x * x;
                let _ = decide(Asked::OffLaundered, xx - Sym::from_f64(xx.value()));
                let _ = decide(Asked::OffUndecided, Sym::from_f64(5.0e-9));
                if d > 0.3 {
                    let _ = decide(Asked::OffExtra, x);
                }
                let _ = decide(Asked::OffLast, x);
                let _ = decide(Asked::OffTail, xx - Sym::from_f64(xx.value()));
            });
            let _ = decide(Asked::DocAfter, x * x);
        })
        .1
    };
    let p1 = session(|| build(0.5));
    let found = session(|| {
        let p0 = build(0.25);
        assert_eq!(
            p0.iter().filter(|d| d.off_record.is_some()).count(),
            4,
            "the recorder tags the scope's decisions and no other"
        );
        compare_decisions(&p0, &p1, Until::End, &|s| (s == w).then_some(0.25), &|s| {
            (s == w).then_some(0.5)
        })
    })
    .expect("the document's decisions align: the scope's extra one parts nothing");
    assert_eq!(found.compared, 2, "the document's two decisions");
    assert_eq!(
        (found.escalated, found.parted, found.checks),
        (0, None, 0),
        "{found:?}"
    );
    assert!(found.flips.is_empty(), "{found:?}");
    assert_eq!(
        (found.steps, &found.left),
        (3, &unread("a test row", 1)),
        "past where the two routes part, the last is read and the tail is not"
    );
    assert_eq!(
        found.laundered,
        BTreeSet::from([Asked::OffLaundered.erased()]),
        "the scope's laundering is caught"
    );
}

/// **A step inside a question's attempt aligns apart, and a laundering in
/// one is still caught, whatever the question before it did.** Each build
/// asks two questions of the reader door, one after the other, between the
/// document's own decisions: of two names, and then of one name twice. The
/// first walks one step more at `p1`, ahead of the rest. The second's step is
/// laundered through `from_f64`. The document's decisions align and nothing
/// parts, and the laundering is reported. Red where the
/// attempts' steps are read with the document's (the first question parts
/// it), where they are not read, and where they pair as one stream, or as
/// one for each stretch of the record (the first question's extra step hides
/// the second's).
#[test]
fn a_laundering_inside_an_attempt_is_caught_past_a_parted_one() {
    use geom_core::Real;
    use geom_core::k_stats::{Ended, read_in_turn};
    use geom_core::predicate::{Band, Margin, Sign};
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    let w = ParamSymbol::new(14);
    let decide = |name: Asked, m: Sym<f64>| geom_core::k_stats::decide(name, Margin::of(m), band);
    let build = |d: f64, second: Asked| {
        let x = Sym::<f64>::from_f64(2.0) + Sym::param(w, d);
        let ask = |name: Asked, steps: &dyn Fn()| {
            let read = read_in_turn(name, [()], |()| {
                steps();
                Ok::<_, core::convert::Infallible>(Ok::<Sign, Ended<()>>(Sign::Positive))
            });
            assert!(matches!(read, Ok(Ok(Sign::Positive))));
        };
        record(|| {
            let _ = decide(Asked::Doc, x);
            ask(Asked::Routed, &|| {
                if d > 0.3 {
                    let _ = decide(Asked::StepExtra, x);
                }
                let _ = decide(Asked::Step, x);
            });
            ask(second, &|| {
                let xx = x * x;
                let _ = decide(Asked::StepLaundered, xx - Sym::from_f64(xx.value()));
            });
            let _ = decide(Asked::DocAfter, x * x);
        })
        .1
    };
    for second in [Asked::Laundering, Asked::Routed] {
        let p1 = session(|| build(0.5, second));
        let found = session(|| {
            let p0 = build(0.25, second);
            assert_eq!(
                p0.iter().filter(|d| d.off_record.is_some()).count(),
                2,
                "the recorder tags the attempts' decisions and no other"
            );
            compare_decisions(&p0, &p1, Until::End, &|s| (s == w).then_some(0.25), &|s| {
                (s == w).then_some(0.5)
            })
        })
        .expect("the document's decisions align: a question's extra step parts nothing");
        assert_eq!(
            (found.compared, found.steps, found.parted),
            (2, 2, None),
            "{found:?}"
        );
        assert_eq!(
            found.laundered,
            BTreeSet::from([Asked::StepLaundered.erased()]),
            "the second question's laundering is caught"
        );
    }
}

/// What a row reads where one question alone leaves steps, all unread.
fn unread(question: &'static str, unread: usize) -> BTreeMap<&'static str, Left> {
    BTreeMap::from([(question, Left { unread, opaque: 0 })])
}

/// **Past a step that turned, a laundering is counted and not named**: each
/// build takes in one scope a tie that `p1` answers `Positive`, a step kept
/// in the scalar, one laundered and one opaque. The builds read one route,
/// but past the turned step one name can be two margins: the second pairs by
/// what it re-values to, the third matches nothing and is unread, and the
/// last re-values to nothing. Red where the laundered or the opaque step
/// counts as read.
#[test]
fn a_laundering_past_a_turned_step_is_counted_unread() {
    use geom_core::Real;
    use geom_core::predicate::{Band, Margin};
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    let w = ParamSymbol::new(16);
    let decide = |name: Asked, m: Sym<f64>| geom_core::k_stats::decide(name, Margin::of(m), band);
    let build = |d: f64| {
        let x = Sym::<f64>::from_f64(2.0) + Sym::param(w, d);
        record(|| {
            #[expect(
                clippy::disallowed_methods,
                reason = "the row's subject: decisions the log does not hold"
            )]
            geom_core::k_stats::unlogged("a test row", || {
                let xx = x * x;
                let _ = decide(Asked::ReaderTie, Sym::param(w, d) - Sym::from_f64(0.25));
                let _ = decide(Asked::Step, x);
                let _ = decide(Asked::StepLaundered, xx - Sym::from_f64(xx.value()));
                let _ = decide(Asked::OffLast, Sym::<f64>::from_computed(xx.value()));
            });
        })
        .1
    };
    let p1 = session(|| build(0.5));
    let found = session(|| {
        compare_decisions(
            &build(0.25),
            &p1,
            Until::End,
            &|s| (s == w).then_some(0.25),
            &|s| (s == w).then_some(0.5),
        )
    })
    .expect("no choice, so none that parts");
    let left = Left {
        unread: 1,
        opaque: 1,
    };
    assert_eq!(
        (found.steps, found.turned_steps, &found.left),
        (2, 1, &BTreeMap::from([("a test row", left)])),
        "{found:?}"
    );
    assert!(found.laundered.is_empty(), "{found:?}");
}

/// **Two builds' records differ where a verdict turned, and where the first
/// of another name stands** ([`records_differ`]): a question's answer that
/// turns is seen there, and nowhere among the decisions.
#[test]
fn a_turned_answer_shows_on_the_record() {
    use geom_core::k_stats::{Ended, read_in_turn};
    let says = |sign| (Asked::Routed.erased(), sign);
    let (doc, after) = (
        (Asked::Doc.erased(), Sign::Positive),
        (Asked::DocAfter.erased(), Sign::Positive),
    );
    let built = |sign| {
        let bracket = geom_core::k_stats::Bracket::open();
        let _ = read_in_turn(Asked::Routed, [()], |()| {
            Ok::<_, core::convert::Infallible>(Ok::<Sign, Ended<()>>(sign))
        });
        let said = bracket.finish().verdicts;
        said.iter()
            .map(|v| (v.predicate, v.sign))
            .collect::<Vec<_>>()
    };
    assert_eq!(built(Sign::Negative), [says(Sign::Negative)]);
    let (p, n) = (says(Sign::Positive), says(Sign::Negative));
    assert!(records_differ(&[doc, p], &[doc, p]).is_empty());
    assert_eq!(
        records_differ(&[doc, p, after], &[doc, n]),
        [(2, Some(p), Some(n)), (3, Some(after), None)]
    );
}

/// **A step pairs only past the same check**: each build takes a check, a
/// step, a check and a step, and `p1` a check and a step more ahead of the
/// last two. The first steps pair. Then the checks differ, and no later step
/// of `p0` has a known partner, so it is left unread. Red where the steps
/// pair by their order alone: `p0`'s last then reads against `p1`'s extra
/// one, another margin, as a laundering.
#[test]
fn a_step_past_a_check_the_other_build_did_not_take_is_left_unread() {
    use geom_core::Real;
    use geom_core::predicate::{Band, Margin};
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    let w = ParamSymbol::new(15);
    let decide = |name: Asked, m: Sym<f64>| geom_core::k_stats::decide(name, Margin::of(m), band);
    let build = |d: f64| {
        let x = Sym::<f64>::from_f64(2.0) + Sym::param(w, d);
        let step = |after: Asked, m: Sym<f64>| {
            geom_core::k_stats::checking(|| {
                let _ = decide(after, x);
                #[expect(
                    clippy::disallowed_methods,
                    reason = "the row's subject: decisions the log does not hold"
                )]
                geom_core::k_stats::unlogged("a test row", || {
                    let _ = decide(Asked::Step, m);
                });
            });
        };
        record(|| {
            step(Asked::ReaderTie, x);
            if d > 0.3 {
                step(Asked::ReaderExtra, x * x * x);
            }
            step(Asked::DocAfter, x * x);
        })
        .1
    };
    let p1 = session(|| build(0.5));
    let found = session(|| {
        let p0 = build(0.25);
        compare_decisions(&p0, &p1, Until::End, &|s| (s == w).then_some(0.25), &|s| {
            (s == w).then_some(0.5)
        })
    })
    .expect("no choice, so none that parts");
    assert_eq!(
        (found.steps, &found.left),
        (1, &unread("a test row", 1)),
        "{found:?}"
    );
    assert!(found.laundered.is_empty(), "{found:?}");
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
            let pairs = p0.iter().zip(&p1).take(paired(&p0, &p1, |_| false));
            tally(pairs, &|s| (s == w).then_some(0.0), &|s| {
                (s == w).then_some(1.0e-6)
            })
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
    let (instrument, instrument_counts) = replayed(&at_p0, |opts| key(&build(doc, opts).decisions));
    let (door, door_counts) = editor_core::coincide::with_replay_session(
        EvalOptions {
            symbols: true,
            ..EvalOptions::default()
        },
        |opts| key(&build(doc, opts).decisions),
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
        let (decisions, _) = replayed(&BTreeMap::new(), |opts| build(&cd.doc, opts).decisions);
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
            loops: vec![
                LoopProgram::polygon_expr([
                    [len(-3.0), len(-0.5)],
                    [len(-2.0), len(-0.5)],
                    [len(-2.0), len(0.5)],
                    [len(-3.0), len(0.5)],
                ])
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, block) = fixture::insert(
        doc,
        Node::Extrude {
            profile: outline.into(),
            distance: len(0.5),
            slide: editor_core::straight(),
        },
    );
    let (doc, disc) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Circle {
                    centre: [len(0.0), len(0.0)],
                    radius: len(1.0),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, upright) = fixture::insert(
        doc,
        Node::Extrude {
            profile: disc.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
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
    let top = fixture::fname(
        upright,
        editor_core::test_support::cap_role(&doc, upright, CapEnd::End, geom_core::Tol::witness()),
    );
    let cap = editor_core::all_faces(&ev, cylinder)
        .into_iter()
        .find(|n| n.path == top.path)
        .expect("the copy's top cap");
    let drawn = editor_core::draw_on_face(
        &doc,
        BodyRead::plain(Operand::output(cylinder, 0)),
        cap,
        vec![
            LoopProgram::polygon_expr([
                [len(-0.2), len(-0.2)],
                [len(0.2), len(-0.2)],
                [len(0.2), len(0.2)],
                [len(-0.2), len(0.2)],
            ])
            .into(),
        ],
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
            slide: editor_core::straight(),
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
