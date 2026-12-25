//! **Whole agreeing ladders over a box, against members of it and through
//! the driver's read** ([`geom_core::ladder::climb_agreeing`]).
//!
//! A ladder of 2 to 4 rungs is drawn, of every kind of rung, some that read
//! several places and some that read a ladder inside. The box is read, and
//! members of it, the ones at which a place turns among them. A box that a
//! leaf certifies on (an answer, no escalation, and the record of its middle
//! member) holds no member that answers otherwise or refuses.

use geom_core::k_stats::{
    Answered, AttemptEnd, Bracket, CandidateRead, Ended, MarkItem, Recorded, Unanswered, ask,
    read_in_turn_with,
};
use geom_core::ladder::{Answering, Climb, Rung, climb, climb_agreeing};
use geom_core::test_support::members::Draw;
use geom_core::test_support::{RawEnds, StandIn};
use geom_core::{Band, Decide, Interval, Margin, Sign};

const EPS: f64 = 1e-9;
const K: f64 = 10.0;

fn band() -> Band {
    Band::new(EPS, K * EPS).expect("a band")
}

/// A place that moves with the parameter, in the tolerance's units.
#[derive(Clone, Copy, Debug)]
struct Place {
    c: f64,
    k: f64,
}

/// How a reading that has no margin is kept.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Blocked,
    Unsettled,
    Capped,
}

/// One rung.
#[derive(Clone, Debug)]
enum Node {
    /// A place read against the band: nonzero answers its sign, zero passes.
    At(Place),
    /// The same, kept on no margin where the second place is within `thr`.
    Limit(Kind, Place, Place, f64),
    /// Kept on no margin where the place is within `thr`, and else a pass that
    /// leaves nothing on the record.
    Silent(Kind, Place, f64),
    /// A pass, a limit at every scalar.
    Pass,
    Always(Kind),
    /// A refusal of the whole question where the place reads negative.
    Abort(Place),
    /// A search inside: the first that answers, its kept readings live.
    First(Vec<Node>),
    /// An agreeing ladder inside.
    Agreeing(Vec<Node>),
    /// A question asked around an agreeing ladder.
    Asked(Vec<Node>),
    /// A question of the reader door, asked of each in turn: an attempt that
    /// ends on no margin says so ([`AttemptEnd::Unread`] for a limit).
    Turn(Vec<Node>),
    /// A place read and set aside where it is undecided, for what comes next.
    Else(Place, Box<Node>),
}

/// What a scalar needs beside `Decide`: a place, and whether a limit stands.
trait Lane: Decide {
    fn place(self, at: Place) -> Self;
    fn near(self, at: Place, thr: f64) -> bool;
}
impl Lane for f64 {
    fn place(self, at: Place) -> Self {
        (at.c + at.k * self) * EPS
    }
    fn near(self, at: Place, thr: f64) -> bool {
        (at.c + at.k * self).abs() < thr
    }
}
impl Lane for Interval {
    fn place(self, at: Place) -> Self {
        (Interval::from_f64(at.c) + Interval::from_f64(at.k) * self) * Interval::from_f64(EPS)
    }
    /// Where some member is.
    fn near(self, at: Place, thr: f64) -> bool {
        let x = Interval::from_f64(at.c) + Interval::from_f64(at.k) * self;
        x.lo() < thr && x.hi() > -thr
    }
}
use geom_core::Real;

type Read = Rung<Sign, &'static str>;

fn decide<T: Lane>(p: T, at: Place) -> Read {
    Rung::asked(StandIn::Reading, Margin::of(p.place(at)), band(), |d| {
        (d.sign != Sign::Zero).then_some(d.sign)
    })
    .map_kept(|_| "margin")
}

fn kept(kind: Kind) -> Read {
    match kind {
        Kind::Blocked => Rung::Blocked("blocked"),
        Kind::Unsettled => Rung::Unsettled("unsettled"),
        Kind::Capped => Rung::Capped("capped"),
    }
}

/// A climb inside as a rung, its refusal by its own kind.
fn standing(e: &'static str) -> Read {
    match e {
        "blocked" => Rung::Blocked(e),
        "unsettled" => Rung::Unsettled(e),
        "capped" => Rung::Capped(e),
        _ => Rung::InBand(e),
    }
}

fn read<T: Lane>(p: T, node: &Node) -> Read {
    match node {
        Node::At(at) => decide(p, *at),
        Node::Limit(kind, near, at, thr) => {
            if p.near(*near, *thr) {
                kept(*kind)
            } else {
                decide(p, *at)
            }
        }
        Node::Silent(kind, near, thr) if p.near(*near, *thr) => kept(*kind),
        Node::Pass | Node::Silent(..) => Rung::Passes,
        Node::Always(kind) => kept(*kind),
        Node::Abort(at) => match decide(p, *at) {
            Rung::Answers(Sign::Negative) => Rung::Aborts(Sign::Zero),
            other => other,
        },
        // A plain climb leaves nothing on the record of a rung kept on no margin
        // that it answers past, so this reader refuses on it instead.
        Node::First(inside) => {
            let mut limit = None;
            let climbed = climb(Answering::First, inside, |n| {
                let got = read(p, n);
                if let Rung::Blocked(e) | Rung::Unsettled(e) | Rung::Capped(e) = got {
                    limit.get_or_insert(e);
                }
                got
            });
            match climbed {
                Climb::Answered { answer, .. } => limit.map_or(Rung::Answers(answer), standing),
                Climb::Passed => Rung::Passes,
                Climb::Undecided(e) => standing(e),
            }
        }
        Node::Agreeing(inside) => agreeing(p, inside),
        Node::Asked(inside) => {
            let asked = ask(
                StandIn::Another,
                || match agreeing(p, inside) {
                    Rung::Answers(s) | Rung::Aborts(s) => Ok(Answered::<Sign, ()>::bare(s)),
                    Rung::Passes => Ok(Answered::bare(Sign::Zero)),
                    Rung::InBand(e) | Rung::Blocked(e) | Rung::Unsettled(e) | Rung::Capped(e) => {
                        Err(e)
                    }
                },
                |_| AttemptEnd::Unread,
            );
            match asked {
                Ok(s) if s.answer == Sign::Zero => Rung::Passes,
                Ok(s) => Rung::Answers(s.answer),
                Err(e) => standing(e),
            }
        }
        Node::Turn(inside) => {
            let read = read_in_turn_with(StandIn::Another, inside, |n, earlier| {
                let got = read(p, n);
                // The door's own condition is that attempts agree, so one that
                // would answer past another does not settle.
                if !earlier.is_empty() && !matches!(got, Rung::InBand(_) | Rung::Blocked(_)) {
                    return Ok(Err(Ended {
                        ending: AttemptEnd::Unsettled,
                        report: "unsettled",
                    }));
                }
                Ok::<_, core::convert::Infallible>(match got {
                    Rung::Answers(s) | Rung::Aborts(s) => Ok(Answered::<Sign, ()>::bare(s)),
                    Rung::Passes => Ok(Answered::bare(Sign::Zero)),
                    Rung::Blocked(e) => Err(Ended {
                        ending: AttemptEnd::Unread,
                        report: e,
                    }),
                    Rung::InBand(e) => Err(Ended {
                        ending: AttemptEnd::Unread,
                        report: e,
                    }),
                    Rung::Unsettled(e) | Rung::Capped(e) => Err(Ended {
                        ending: AttemptEnd::Unsettled,
                        report: e,
                    }),
                })
            });
            match read {
                Ok(Ok(s)) if s.answer == Sign::Zero => Rung::Passes,
                Ok(Ok(s)) => Rung::Answers(s.answer),
                Ok(Err(Unanswered::Escalated { .. })) => Rung::InBand("a question's margin"),
                Ok(Err(Unanswered::Unrecorded { .. })) => Rung::Blocked("blocked"),
                Err(never) => match never {},
            }
        }
        Node::Else(at, next) => match decide(p, *at) {
            Rung::InBand(_) | Rung::Blocked(_) | Rung::Passes => read(p, next),
            answered => answered,
        },
    }
}

/// Two answers that differ are an answer of their own (`Zero`), as a crossing
/// is.
fn agreeing<T: Lane>(p: T, rungs: &[Node]) -> Read {
    match climb_agreeing::<T, _, _, _>(rungs, |n| read(p, n), |a, b| a == b) {
        Ok(Climb::Answered { answer, .. }) => Rung::Answers(answer),
        Ok(Climb::Passed) => Rung::Passes,
        Ok(Climb::Undecided(e)) => standing(e),
        Err(_) => Rung::Aborts(Sign::Zero),
    }
}

/// What a run came to.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Said {
    Sign(Sign),
    Passed,
    Refused,
}

/// Ladders in a row, each asked where the one before placed nothing, as
/// `topo::stands::ladder_agreeing` asks its.
fn run<T: Lane>(p: T, ladders: &[Vec<Node>]) -> (Said, Recorded, Vec<bool>) {
    let bracket = Bracket::open();
    let mut undecided = false;
    let mut said = Said::Passed;
    let mut each = Vec::new();
    for rungs in ladders {
        match agreeing(p, rungs) {
            Rung::Answers(s) | Rung::Aborts(s) => {
                said = Said::Sign(s);
                undecided = false;
                break;
            }
            Rung::Passes => each.push(false),
            _ => {
                undecided = true;
                each.push(true);
            }
        }
    }
    if undecided {
        said = Said::Refused;
    }
    (said, bracket.finish(), each)
}

/// What the driver makes of a leaf (`editor_core::drive::classify_replay`, a
/// node that built or failed typed).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Verdict {
    Certified,
    Refused,
    Split,
}

fn classify(leaf: &(Said, Recorded, Vec<bool>), witness: &(Said, Recorded, Vec<bool>)) -> Verdict {
    if let Some(first) = leaf.1.escalations.first() {
        return if first.source.terminal_sliver {
            Verdict::Refused
        } else {
            Verdict::Split
        };
    }
    let same = leaf.1.verdicts == witness.1.verdicts && leaf.1.marks == witness.1.marks;
    if same && leaf.0 != Said::Refused {
        return Verdict::Certified;
    }
    if leaf.0 == Said::Refused || first_is_unread(&leaf.1, &witness.1) {
        return Verdict::Split;
    }
    Verdict::Refused
}

/// Whether the records first differ at a candidate the leaf left unread
/// (`editor_core::resolve::compare`).
fn first_is_unread(leaf: &Recorded, witness: &Recorded) -> bool {
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Step {
        V(geom_core::k_stats::Verdict),
        M(geom_core::k_stats::Site, MarkItem),
    }
    let walk = |r: &Recorded| {
        let mut out = Vec::new();
        let mut marks = r.marks.iter().peekable();
        for (k, v) in r.verdicts.iter().enumerate() {
            while let Some(m) = marks.next_if(|m| m.before <= k) {
                out.push(Step::M(m.site, m.item));
            }
            out.push(Step::V(*v));
        }
        out.extend(marks.map(|m| Step::M(m.site, m.item)));
        out
    };
    let (l, w) = (walk(leaf), walk(witness));
    let at = (0..l.len().max(w.len())).find(|&i| l.get(i) != w.get(i));
    let named = |s: Option<&Step>| match s {
        Some(Step::M(_, MarkItem::Named(read, pair))) => Some((*read, *pair)),
        _ => None,
    };
    let Some(at) = at else { return false };
    match (named(l.get(at)), named(w.get(at))) {
        (Some((read, q)), Some((_, p))) => q <= p && read == CandidateRead::Unread,
        (Some((read, _)), None) => read == CandidateRead::Unread,
        _ => false,
    }
}

fn place(d: &mut Draw) -> Place {
    Place {
        c: d.pick(&[0.0, 0.5, 2.0, 5.0, 9.0, 12.0, 30.0, 1e4]) * d.pick(&[-1.0, 1.0]),
        k: d.pick(&[0.0, 0.0, 1.0, -1.0]),
    }
}

fn node(d: &mut Draw, depth: usize) -> Node {
    node_of(d, depth, &[0, 0, 0, 0, 1, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])
}

fn node_of(d: &mut Draw, depth: usize, kinds: &[usize]) -> Node {
    let kind = d.pick(&[Kind::Blocked, Kind::Unsettled, Kind::Capped]);
    let inside = |d: &mut Draw| {
        let n = d.pick(&[1, 2, 3]);
        (0..n).map(|_| node(d, depth - 1)).collect::<Vec<_>>()
    };
    let roll = d.pick(kinds);
    match roll {
        1 => Node::Limit(kind, place(d), place(d), d.pick(&[1.0, 10.0])),
        2 => Node::Pass,
        3 => Node::Always(kind),
        4 => Node::Abort(place(d)),
        5 if depth > 0 => Node::First(inside(d)),
        6 if depth > 0 => Node::Agreeing(inside(d)),
        7 if depth > 0 => Node::Asked(inside(d)),
        8 if depth > 0 => Node::Else(place(d), Box::new(node(d, depth - 1))),
        10 => Node::Silent(kind, place(d), d.pick(&[1.0, 10.0])),
        9 if depth > 0 => Node::Turn(inside(d)),
        _ => Node::At(place(d)),
    }
}

fn members(lo: f64, hi: f64) -> Vec<f64> {
    let mut at: Vec<f64> = (0..=8)
        .map(|i| lo + (hi - lo) * f64::from(i) / 8.0)
        .collect();
    for c in [0.0, 0.5, 2.0, 5.0, 9.0, 12.0, 30.0] {
        for e in [0.999, 1.001, 9.99, 10.01] {
            at.extend([c + e, c - e, e - c, -c - e]);
        }
    }
    at.retain(|p| (lo..=hi).contains(p));
    at
}

#[derive(Debug, Default)]
struct Count {
    certified: usize,
    split: usize,
    refused: usize,
    /// Certified, and a member answers otherwise or refuses.
    falsely: usize,
    /// Of those, the ones whose witness left other ladders open.
    crossed: usize,
    /// Answered with nothing left open, whatever the witness's record, and a
    /// member answers otherwise or refuses.
    wrong: usize,
    shown: Vec<String>,
}

fn fuzz(seed: u64, n: usize, depth: usize, rows: &[usize]) -> Count {
    let mut d = Draw(seed);
    let mut count = Count::default();
    for _ in 0..n {
        let how_many = d.pick(rows);
        let ladders: Vec<Vec<Node>> = (0..how_many)
            .map(|_| {
                let rungs = d.pick(&[2, 3, 4]);
                (0..rungs).map(|_| node(&mut d, depth)).collect()
            })
            .collect();
        let half = d.pick(&[0.1, 0.6, 3.0, 10.0]);
        let leaf = run(Interval::from_bounds(-half, half), &ladders);
        let witness = run(0.0_f64, &ladders);
        let verdict = classify(&leaf, &witness);
        match verdict {
            Verdict::Certified => count.certified += 1,
            Verdict::Split => count.split += 1,
            Verdict::Refused => count.refused += 1,
        }
        let open = !leaf.1.escalations.is_empty()
            || leaf.0 == Said::Refused
            || (leaf.1.marks.iter())
                .any(|m| matches!(m.item, MarkItem::Named(CandidateRead::Unread, _)));
        if verdict != Verdict::Certified && open {
            continue;
        }
        let other = members(-half, half)
            .into_iter()
            .map(|p| (p, run(p, &ladders).0))
            .find(|(_, said)| *said != leaf.0);
        if let Some((p, said)) = other {
            count.wrong += 1;
            if verdict == Verdict::Certified {
                count.falsely += 1;
                count.crossed += usize::from(leaf.2 != witness.2);
                if count.shown.len() < 6 {
                    count.shown.push(format!(
                        "±{half}: {:?} and at {p} {said:?}\n    {ladders:?}",
                        leaf.0
                    ));
                }
            }
        }
    }
    count
}

fn show(what: &str, c: &Count) {
    eprintln!(
        "{what}: certified {} split {} refused {} | falsely {} ({} with other ladders open) wrong {}",
        c.certified, c.split, c.refused, c.falsely, c.crossed, c.wrong
    );
    for s in &c.shown {
        eprintln!("  {s}");
    }
}

/// **A flat ladder, of every kind of rung, certifies no box falsely.**
#[test]
fn flat() {
    let c = fuzz(1, 100_000, 0, &[1]);
    show("flat", &c);
    assert_eq!(c.falsely, 0);
}

/// The same of ladders whose rungs read ladders and questions. Red by the first
/// two rows below, the shapes that it finds.
#[test]
fn nested() {
    let c = fuzz(2, 1_000_000, 2, &[1]);
    show("nested", &c);
    assert_eq!(c.falsely, 0);
}

/// The same of two or three ladders in a row. Red by
/// [`a_ladder_open_in_the_box_and_its_witness_is_certified_past`]; no name of
/// one ladder is ever taken for another's.
#[test]
fn in_a_row() {
    let c = fuzz(3, 100_000, 0, &[2, 3]);
    show("in a row", &c);
    assert_eq!(c.crossed, 0);
    assert_eq!(c.falsely, 0);
}

fn at(c: f64, k: f64) -> Place {
    Place { c, k }
}

/// Whether `ladders` certify over `±half`, and what the box and `member` say.
fn read_at(ladders: &[Vec<Node>], half: f64, member: f64) -> (Verdict, Said, Said) {
    let leaf = run(Interval::from_bounds(-half, half), ladders);
    let witness = run(0.0_f64, ladders);
    (classify(&leaf, &witness), leaf.0, run(member, ladders).0)
}

/// **A ladder inside a rung that kept a reading that did not settle beside one
/// in band throughout**: the ladder ranks the margin first and says the other
/// by [`Rung::Unsettled`]'s own flag, which a question reads
/// (`k_stats::read_in_turn_with`) and the agreeing ladder does not.
#[test]
fn a_rung_whose_inner_ladder_did_not_settle_is_not_passed() {
    let inner = Node::First(vec![
        Node::Limit(Kind::Unsettled, at(-9.0, -1.0), at(-1e4, 1.0), 10.0),
        Node::At(at(-5.0, 0.0)),
    ]);
    let got = read_at(&[vec![Node::At(at(12.0, 0.0)), inner]], 10.0, 2.5);
    assert!(got.0 != Verdict::Certified || got.1 == got.2, "{got:?}");
}

/// **A question one of whose attempts ended on a limit** beside one in band
/// throughout: its escalation is final (`AttemptEnd::Unread`), and the limit
/// is on no record. No caller here ranks it so: `topo::ray_walk` puts a limit
/// first, and its rung is then a limit's.
#[test]
fn a_rung_whose_question_met_a_limit_is_not_passed() {
    let question = Node::Turn(vec![
        Node::Limit(Kind::Blocked, at(0.5, -1.0), at(-12.0, 0.0), 1.0),
        Node::At(at(5.0, 0.0)),
    ]);
    let got = read_at(&[vec![question, Node::At(at(12.0, 0.0))]], 3.0, -3.0);
    assert!(got.0 != Verdict::Certified || got.1 == got.2, "{got:?}");
}

/// **A ladder open on one rung in the box and in its witness**, and the next
/// one answers (`topo::stands::ladder_agreeing`): the two records are equal, so
/// the leaf certifies, and a member decides the first ladder otherwise.
#[test]
fn a_ladder_open_in_the_box_and_its_witness_is_certified_past() {
    let first = vec![
        Node::Pass,
        Node::Limit(Kind::Blocked, at(0.5, 1.0), at(12.0, 0.0), 1.0),
    ];
    let next = vec![Node::At(at(-12.0, 0.0)), Node::Pass];
    let got = read_at(&[first, next], 10.0, -10.0);
    assert!(got.0 != Verdict::Certified || got.1 == got.2, "{got:?}");
}

/// **A rung kept in band on nothing at all** (`Refusal::InBand`, a walk no ray
/// of which settled) says nothing of the members: the row that goes red with
/// `Run::passed`'s first arm taken out, as no other did.
#[test]
fn a_rung_in_band_on_no_margin_is_not_passed_over_a_box() {
    let bracket = Bracket::open();
    let got = climb_agreeing::<Interval, _, _, _>(
        [Rung::InBand("no ray settled"), Rung::Answers(1)],
        |rung| rung,
        |a, b| a == b,
    );
    let named = (bracket.finish().marks.iter())
        .any(|m| matches!(m.item, MarkItem::Named(CandidateRead::Unread, _)));
    assert!(matches!(got, Ok(Climb::Undecided(_))) && named, "{got:?}");
}

/// The leaves a drive over `±half` ends on under a depth of `depth`, and the
/// width of the box that certifies: `(certified, refused, at the floor, width)`.
fn drive(ladders: &[Vec<Node>], (lo, hi): (f64, f64), depth: usize) -> (usize, usize, usize, f64) {
    let witness = run(0.0_f64, ladders);
    let mut stack = vec![(lo, hi, depth)];
    let mut out = (0, 0, 0, 0.0);
    while let Some((lo, hi, left)) = stack.pop() {
        match classify(&run(Interval::from_bounds(lo, hi), ladders), &witness) {
            Verdict::Certified => {
                out.0 += 1;
                out.3 += hi - lo;
            }
            Verdict::Refused => out.1 += 1,
            Verdict::Split if left == 0 => out.2 += 1,
            Verdict::Split => {
                let mid = 0.5 * (lo + hi);
                stack.extend([(lo, mid, left - 1), (mid, hi, left - 1)]);
            }
        }
    }
    out
}

#[test]
#[ignore = "a measurement"]
fn leaves_of_margins() {
    measure(&[0, 0, 0, 2, 4]);
}

#[test]
#[ignore = "a measurement"]
fn leaves() {
    measure(&[0, 0, 0, 0, 1, 1, 2, 3, 4, 10]);
}

fn measure(kinds: &[usize]) {
    let mut d = Draw(4);
    let mut total = (0, 0, 0, 0.0);
    let (mut spent, mut driven, mut most) = (0, 0, 0);
    for _ in 0..20_000 {
        let rungs = d.pick(&[2, 3, 4]);
        let ladder = vec![
            (0..rungs)
                .map(|_| node_of(&mut d, 0, kinds))
                .collect::<Vec<_>>(),
        ];
        if !matches!(run(0.0_f64, &ladder).0, Said::Sign(_)) {
            continue;
        }
        driven += 1;
        let half = d.pick(&[0.1, 0.6, 3.0, 10.0]);
        let got = drive(&ladder, (-half, half), 8);
        let leaves = got.0 + got.1 + got.2;
        spent += usize::from(got.0 == 0 && got.2 == leaves && leaves == 256);
        most = most.max(leaves);
        total = (
            total.0 + got.0,
            total.1 + got.1,
            total.2 + got.2,
            total.3 + got.3 / (2.0 * half),
        );
    }
    eprintln!(
        "driven {driven}: certified {} refused {} at the floor {} share certified {:.1}; {spent} spent whole, most leaves {most}",
        total.0, total.1, total.2, total.3
    );
}
