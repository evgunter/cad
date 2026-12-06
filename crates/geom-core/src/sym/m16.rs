//! Probe (M16). `BOXFINISH_M16=<file>` appends one line per decision the
//! value channel did not sign, with what enclosing the margin's form
//! over the parameters' brackets would read. `BOXFINISH_M16_ON=1` makes
//! that reading the answer (probe tree only).
#![allow(clippy::unwrap_used, clippy::expect_used, missing_docs)]

use super::{SESSION, Session, SymId, SymOp, early_form, plain_form, signed};
use crate::interval::Interval;
use crate::predicate::{Band, Decide, Sign};
use crate::real::Real;
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

fn sink() -> Option<&'static Mutex<std::fs::File>> {
    static SINK: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    SINK.get_or_init(|| {
        std::env::var("BOXFINISH_M16").ok().map(|p| {
            Mutex::new(
                std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(p)
                    .expect("the M16 sink opens"),
            )
        })
    })
    .as_ref()
}

/// The step set whose reading answers, where the ON switch is set
/// (`BOXFINISH_M16_ON=<bits>`; `1` alone is the shipped walk's reach).
fn answer_steps() -> Option<u8> {
    static ON: OnceLock<Option<u8>> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("BOXFINISH_M16_ON")
            .ok()
            .map(|v| v.parse::<u8>().unwrap_or(0) & !64)
    })
}

fn answers() -> bool {
    answer_steps().is_some()
}

fn values_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("BOXFINISH_M16_VALUES").is_some())
}

thread_local! {
    static VALUES: RefCell<HashMap<u128, (f64, f64)>> = RefCell::new(HashMap::new());
}

/// Probe side table: the lane value each node was minted with, on this
/// thread since the last [`context`].
pub(super) fn value_note<T: 'static>(id: SymId, value: &T) {
    if !values_on() {
        return;
    }
    use crate::real::Bounds;
    let any: &dyn std::any::Any = value;
    if let Some(v) = any.downcast_ref::<Interval>() {
        let (lo, hi) = (v.lo(), v.hi());
        VALUES.with(|t| t.borrow_mut().insert(id.bits(), (lo, hi)));
    }
}

#[must_use]
pub fn on() -> bool {
    sink().is_some() || answers() || m17_mode()
}

thread_local! {
    static CONTEXT: RefCell<String> = const { RefCell::new(String::new()) };
    static NODE: RefCell<String> = const { RefCell::new(String::new()) };
    static SAMPLED: RefCell<HashMap<&'static str, u32>> = RefCell::new(HashMap::new());
    static VALUED: RefCell<HashMap<&'static str, u32>> = RefCell::new(HashMap::new());
    static STRADDLED: RefCell<HashMap<&'static str, u32>> = RefCell::new(HashMap::new());
    static RENDERED: RefCell<HashMap<&'static str, u32>> = RefCell::new(HashMap::new());
    static DEFINITE: RefCell<HashMap<&'static str, u32>> = RefCell::new(HashMap::new());
    static POINTED: RefCell<HashMap<&'static str, u32>> = RefCell::new(HashMap::new());
}

/// Names what the following decisions belong to (a body, a leaf).
pub fn context(what: &str) {
    CONTEXT.with(|c| *c.borrow_mut() = what.to_owned());
    VALUES.with(|t| t.borrow_mut().clear());
    M17_MEMO.with(|t| t.borrow_mut().clear());
    M22_MEMO.with(|t| t.borrow_mut().clear());
}

/// Names the document node being evaluated on this thread.
pub fn node(id: &str) {
    NODE.with(|c| *c.borrow_mut() = id.to_owned());
}

/// The document node being evaluated on this thread.
#[must_use]
pub fn node_now() -> String {
    NODE.with(|c| c.borrow().clone())
}

/// The current context's name.
#[must_use]
pub fn context_now() -> String {
    CONTEXT.with(|c| c.borrow().clone())
}

/// A free line in the sink.
pub fn note(line: &str) {
    crate::k_stats::m20::line(&format!("NOTE\t{line}"));
    if let Some(f) = sink() {
        let _ = writeln!(f.lock().unwrap(), "NOTE\t{line}");
    }
}

#[derive(Clone, Copy)]
pub(super) struct Pre {
    plain_ns: u128,
    zero: bool,
    boxed: bool,
}

pub(super) fn prebuild(node: SymId) -> Pre {
    SESSION.with(|s| {
        let mut slot = s.borrow_mut();
        let Some(sess) = slot.as_mut() else {
            return Pre {
                plain_ns: 0,
                zero: false,
                boxed: false,
            };
        };
        if sess.budget.max_terms == 0 {
            return Pre {
                plain_ns: 0,
                zero: false,
                boxed: false,
            };
        }
        let boxed = sess.params.values().any(|&(lo, hi)| lo < hi);
        if m22_mode() == 1 && sink().is_none() {
            return Pre {
                plain_ns: 0,
                zero: false,
                boxed,
            };
        }
        let t0 = std::time::Instant::now();
        let plain = plain_form(sess, node);
        Pre {
            plain_ns: t0.elapsed().as_nanos(),
            zero: plain.is_zero(),
            boxed,
        }
    })
}

struct Read {
    class: String,
    lo: f64,
    hi: f64,
    sign: Option<Sign>,
}

fn classify(read: Result<Interval, String>, (vlo, vhi): (f64, f64), band: Band) -> Read {
    use crate::real::Bounds;
    match read {
        Err(why) => Read {
            class: format!("declines:{why}"),
            lo: f64::NAN,
            hi: f64::NAN,
            sign: None,
        },
        Ok(form) => {
            let (flo, fhi) = (form.lo(), form.hi());
            let (lo, hi) = (flo.max(vlo), fhi.min(vhi));
            if lo > hi {
                return Read {
                    class: "EMPTY".into(),
                    lo: flo,
                    hi: fhi,
                    sign: None,
                };
            }
            match Interval::from_bounds(lo, hi).sign_within(band) {
                Ok(d) => Read {
                    class: format!("{:?}", d.sign),
                    lo,
                    hi,
                    sign: Some(d.sign),
                },
                Err(_) if lo.abs().max(hi.abs()) < band.escalate() => Read {
                    class: "sliver".into(),
                    lo,
                    hi,
                    sign: None,
                },
                Err(_) => Read {
                    class: "straddles".into(),
                    lo,
                    hi,
                    sign: None,
                },
            }
        }
    }
}

/// The margin's graph at the member `f` of the way across every bracket.
fn member(sess: &Session, node: SymId, f: f64) -> Result<f64, String> {
    let mut memo: HashMap<SymId, Option<f64>> = HashMap::new();
    let mut blocked = None;
    let mut stack = vec![(node, false)];
    while let Some((id, expanded)) = stack.pop() {
        if memo.contains_key(&id) {
            continue;
        }
        let Some(n) = sess.node_of(id) else {
            memo.insert(id, None);
            blocked.get_or_insert("unknown-node".to_owned());
            continue;
        };
        if !expanded {
            stack.push((id, true));
            stack.extend(n.kids().iter().map(|k| (*k, false)));
            continue;
        }
        let kid = |i: usize| memo.get(&n.kids[i]).copied().flatten();
        let v = match n.op {
            SymOp::Param => match sess.params.get(&super::indet_param(n.payload)) {
                Some(&(lo, hi)) => Some(lo + f * (hi - lo)),
                None => {
                    blocked.get_or_insert("param-without-bracket".to_owned());
                    None
                }
            },
            SymOp::Opaque | SymOp::Hull | SymOp::Free => {
                blocked.get_or_insert(format!("{:?}", n.op));
                None
            }
            SymOp::Lit => Some(f64::from_bits(n.payload)),
            SymOp::Pi => Some(f64::pi()),
            SymOp::Add => (|| Some(kid(0)? + kid(1)?))(),
            SymOp::Sub => (|| Some(kid(0)? - kid(1)?))(),
            SymOp::Mul => match sess.node_of(n.kids[1]) {
                Some(inv) if inv.op == SymOp::Inv => {
                    (|| Some(kid(0)? / memo.get(&inv.kids[0]).copied().flatten()?))()
                }
                _ => (|| Some(kid(0)? * kid(1)?))(),
            },
            SymOp::Neg => kid(0).map(|x| -x),
            SymOp::Powi => kid(0).map(|x| Real::powi(x, n.payload as u32 as i32)),
            SymOp::Inv => kid(0).map(|x| 1.0 / x),
            SymOp::Sqrt => kid(0).map(Real::sqrt),
            SymOp::Abs => kid(0).map(Real::abs),
            SymOp::Sin => kid(0).map(|x| Real::sin_cos(x).0),
            SymOp::Cos => kid(0).map(|x| Real::sin_cos(x).1),
            SymOp::Tan => kid(0).map(Real::tan),
            SymOp::Asin => kid(0).map(Real::asin),
            SymOp::Acos => kid(0).map(Real::acos),
            SymOp::Atan => kid(0).map(Real::atan),
            SymOp::Floor => kid(0).map(Real::floor),
            SymOp::LessSin => kid(0).map(Real::less_sin),
            SymOp::Atan2 => (|| Some(Real::atan2(kid(0)?, kid(1)?)))(),
            SymOp::Min => (|| Some(Real::min(kid(0)?, kid(1)?)))(),
            SymOp::Max => (|| Some(Real::max(kid(0)?, kid(1)?)))(),
            SymOp::Copysign => (|| Some(Real::copysign(kid(0)?, kid(1)?)))(),
            SymOp::Select => (|| Some(Real::select_le_zero(kid(0)?, kid(1)?, kid(2)?)))(),
        };
        memo.insert(id, v);
    }
    memo.get(&node)
        .copied()
        .flatten()
        .ok_or_else(|| blocked.unwrap_or_else(|| "no-value".to_owned()))
}

/// The margin's graph enclosed op by op at ONE member of the box (`f`
/// of the way across every bracket), outward-rounded: the point reading.
fn point(sess: &Session, node: SymId, f: f64) -> Result<Interval, String> {
    use crate::real::Real as R;
    let mut memo: HashMap<SymId, Option<Interval>> = HashMap::new();
    let mut blocked = None;
    let mut stack = vec![(node, false)];
    while let Some((id, expanded)) = stack.pop() {
        if memo.contains_key(&id) {
            continue;
        }
        let Some(n) = sess.node_of(id) else {
            memo.insert(id, None);
            blocked.get_or_insert("unknown-node".to_owned());
            continue;
        };
        if !expanded {
            stack.push((id, true));
            stack.extend(n.kids().iter().map(|k| (*k, false)));
            continue;
        }
        let kid = |i: usize| memo.get(&n.kids[i]).copied().flatten();
        let v: Option<Interval> = match n.op {
            SymOp::Param => match sess.params.get(&super::indet_param(n.payload)) {
                Some(&(lo, hi)) => Some(<Interval as R>::from_f64(lo + f * (hi - lo))),
                None => {
                    blocked.get_or_insert("param-without-bracket".to_owned());
                    None
                }
            },
            SymOp::Opaque | SymOp::Hull | SymOp::Free => {
                blocked.get_or_insert(format!("{:?}", n.op));
                None
            }
            SymOp::Lit => Some(<Interval as R>::from_f64(f64::from_bits(n.payload))),
            SymOp::Pi => Some(<Interval as R>::pi()),
            SymOp::Add => (|| Some(kid(0)? + kid(1)?))(),
            SymOp::Sub => (|| Some(kid(0)? - kid(1)?))(),
            SymOp::Mul => match sess.node_of(n.kids[1]) {
                Some(inv) if inv.op == SymOp::Inv => {
                    (|| Some(kid(0)? / memo.get(&inv.kids[0]).copied().flatten()?))()
                }
                _ => (|| Some(kid(0)? * kid(1)?))(),
            },
            SymOp::Neg => kid(0).map(|x| -x),
            SymOp::Powi => kid(0).map(|x| R::powi(x, n.payload as u32 as i32)),
            SymOp::Inv => kid(0).map(|x| <Interval as R>::from_f64(1.0) / x),
            SymOp::Sqrt => kid(0).map(R::sqrt),
            SymOp::Abs => kid(0).map(R::abs),
            SymOp::Sin => kid(0).map(|x| R::sin_cos(x).0),
            SymOp::Cos => kid(0).map(|x| R::sin_cos(x).1),
            SymOp::Tan => kid(0).map(R::tan),
            SymOp::Asin => kid(0).map(R::asin),
            SymOp::Acos => kid(0).map(R::acos),
            SymOp::Atan => kid(0).map(R::atan),
            SymOp::Floor => kid(0).map(R::floor),
            SymOp::LessSin => kid(0).map(R::less_sin),
            SymOp::Atan2 => (|| Some(R::atan2(kid(0)?, kid(1)?)))(),
            SymOp::Min => (|| Some(R::min(kid(0)?, kid(1)?)))(),
            SymOp::Max => (|| Some(R::max(kid(0)?, kid(1)?)))(),
            SymOp::Copysign => (|| Some(R::copysign(kid(0)?, kid(1)?)))(),
            SymOp::Select => (|| Some(R::select_le_zero(kid(0)?, kid(1)?, kid(2)?)))(),
        };
        memo.insert(id, v);
    }
    match memo.get(&node).copied().flatten() {
        Some(v) if v.is_certified() => Ok(v),
        Some(_) => Err("poison".to_owned()),
        None => Err(blocked.unwrap_or_else(|| "no-value".to_owned())),
    }
}

/// An ask whose margin is a domain violation: it never reaches the tier.
pub(super) fn invalid(today_err: bool) {
    if let Some(f) = sink() {
        let _ = writeln!(
            f.lock().unwrap(),
            "INVALID\t{}\t{}\t{}\t{}",
            CONTEXT.with(|c| c.borrow().clone()),
            crate::k_stats::current_predicate(),
            if today_err { "undecided" } else { "decided" },
            NODE.with(|c| c.borrow().clone())
        );
    }
}

/// A sample of the asks the VALUE signs: is each member's `f64` margin
/// inside the leaf's value enclosure?
pub(super) fn definite(node: SymId, enc: (f64, f64)) {
    if m17_mode() {
        return;
    }
    let Some(sink) = sink() else { return };
    let name = crate::k_stats::current_predicate();
    let take = DEFINITE.with(|m| {
        let mut m = m.borrow_mut();
        let n = m.entry(name).or_insert(0);
        *n += 1;
        *n <= 20
    });
    if !take {
        return;
    }
    SESSION.with(|s| {
        let slot = s.borrow();
        let Some(sess) = slot.as_ref() else { return };
        if !sess.params.values().any(|&(lo, hi)| lo < hi) {
            return;
        }
        let ms: Vec<String> = [0.0, 0.25, 0.5, 0.75, 1.0]
            .iter()
            .map(|&f| match member(sess, node, f) {
                Ok(v) => format!(
                    "{}:{v:e}",
                    if enc.0 <= v && v <= enc.1 {
                        "in"
                    } else {
                        "OUT"
                    }
                ),
                Err(why) => format!("NA:{why}"),
            })
            .collect();
        let _ = writeln!(
            sink.lock().unwrap(),
            "DEF\t{}\t{name}\t{:e}\t{:e}\t{}",
            CONTEXT.with(|c| c.borrow().clone()),
            enc.0,
            enc.1,
            ms.join(",")
        );
    });
}

/// The margin's graph: every node that can stand as an indeterminate,
/// and the forms of each hull's two children.
struct Graph {
    kinds: HashMap<u128, (signed::M16Kind, u128)>,
    hulls: HashMap<u128, [std::sync::Arc<super::form::Form>; 2]>,
}

fn graph(sess: &mut Session, node: SymId) -> Graph {
    use signed::M16Kind as K;
    let mut kinds = HashMap::new();
    let mut hull_kids = Vec::new();
    let mut seen: HashMap<SymId, ()> = HashMap::new();
    let mut stack = vec![node];
    while let Some(id) = stack.pop() {
        if seen.insert(id, ()).is_some() {
            continue;
        }
        let Some(n) = sess.node_of(id) else {
            kinds.insert(id.bits(), (K::Node(SymOp::Opaque), id.bits()));
            continue;
        };
        kinds.entry(id.bits()).or_insert((K::Node(n.op), id.bits()));
        match n.op {
            SymOp::Param => {
                let indet = super::indet_param(n.payload);
                if !sess.params.contains_key(&indet) {
                    kinds.insert(indet, (K::BareParam, id.bits()));
                }
            }
            SymOp::Opaque => {
                kinds.insert(n.opaque_indet(), (K::Opaque, id.bits()));
            }
            SymOp::Free => {
                kinds.insert(super::INDET_FREE, (K::Free, id.bits()));
            }
            SymOp::Hull => {
                let indet = super::indet_hull(n.kids[0], n.kids[1]);
                kinds.insert(indet, (K::Hull, id.bits()));
                hull_kids.push((indet, n.kids[0], n.kids[1]));
            }
            _ => {}
        }
        stack.extend(n.kids().iter().copied());
    }
    let hulls = hull_kids
        .into_iter()
        .map(|(indet, a, b)| (indet, [plain_form(sess, a), plain_form(sess, b)]))
        .collect();
    Graph { kinds, hulls }
}

const STEPS: [u8; 7] = [0, 1, 3, 7, 15, 47, 111];

type Frozen = HashMap<u128, (SymOp, u64, Vec<std::sync::Arc<super::form::Form>>)>;

/// One reading at `steps`: the plain form, else the early one. Frozen
/// nodes the walk meets are opened (their children's plain forms built)
/// and the walk repeated, a bounded number of times.
#[allow(clippy::too_many_arguments)]
fn read_at(
    sess: &mut Session,
    forms: (&super::form::Form, Option<&super::form::Form>),
    g: &Graph,
    frozen: &mut Frozen,
    values: &HashMap<u128, (f64, f64)>,
    steps: u8,
    enc: (f64, f64),
    band: Band,
) -> (Read, &'static str, u128) {
    let t0 = std::time::Instant::now();
    let mut rounds = 0;
    loop {
        let (out, want) = {
            let cx = signed::M16Ctx {
                params: &sess.params,
                atoms: &sess.atoms,
                steps,
                graph: &g.kinds,
                hulls: &g.hulls,
                values,
                frozen,
                memo: RefCell::new(HashMap::new()),
                want: std::cell::Cell::new(None),
            };
            let p = classify(signed::m16_form(forms.0, &cx, 0), enc, band);
            let out = if p.sign.is_some() || p.class == "EMPTY" {
                (p, "plain")
            } else {
                match forms.1 {
                    Some(early) => {
                        cx.memo.borrow_mut().clear();
                        let e = classify(signed::m16_form(early, &cx, 0), enc, band);
                        if e.sign.is_some() || e.class == "EMPTY" || p.class.starts_with("declines")
                        {
                            (e, "early")
                        } else {
                            (p, "plain")
                        }
                    }
                    None => (p, "plain"),
                }
            };
            (out, cx.want.get())
        };
        let decided = out.0.sign.is_some() || out.0.class == "EMPTY";
        match want {
            Some(id) if !decided && rounds < 400 && !frozen.contains_key(&id) => {
                rounds += 1;
                let entry = match sess.node_of(SymId(id)) {
                    Some(n) => {
                        let kids = n.kids().to_vec();
                        (
                            n.op,
                            n.payload,
                            kids.into_iter().map(|k| plain_form(sess, k)).collect(),
                        )
                    }
                    None => (SymOp::Opaque, 0, Vec::new()),
                };
                frozen.insert(id, entry);
            }
            _ => return (out.0, out.1, t0.elapsed().as_nanos()),
        }
    }
}

/// Records the reading at each cumulative step; `Some(sign)` only when
/// the reading is switched on as the answer and decides where today's
/// path is undecided.
pub(super) fn probe(
    node: SymId,
    enc: (f64, f64),
    band: Band,
    pre: Pre,
    today: &'static str,
    ladder_ns: u128,
) -> Option<Sign> {
    if !pre.boxed {
        return None;
    }
    if m17_mode() {
        return probe17(node, enc, band, today);
    }
    SESSION.with(|s| {
        let mut slot = s.borrow_mut();
        let sess = slot.as_mut()?;
        let name = crate::k_stats::current_predicate();
        let undecided = today == "undecided";
        let plain = plain_form(sess, node);
        if !undecided && plain.is_zero() {
            if let (Some(f), true) = (sink(), std::env::var_os("BOXFINISH_M16_FULL").is_some()) {
                let _ = writeln!(
                    f.lock().unwrap(),
                    "ZERO\t{}\t{name}\t{today}\t{}",
                    CONTEXT.with(|c| c.borrow().clone()),
                    enc.0 <= 0.0 && 0.0 <= enc.1
                );
            }
            return None;
        }
        let early = sess.rules.early.then(|| early_form(sess, node));
        let g = graph(sess, node);
        let values = VALUES.with(|t| std::mem::take(&mut *t.borrow_mut()));
        let mut frozen = Frozen::new();
        let sampled = |cap: u32,
                       table: &'static std::thread::LocalKey<
            RefCell<HashMap<&'static str, u32>>,
        >| {
            table.with(|m| {
                let mut m = m.borrow_mut();
                let n = m.entry(name).or_insert(0);
                *n += 1;
                *n <= cap
            })
        };
        let take_values = values_on() && undecided && sampled(40, &VALUED);
        let on = answer_steps();
        let steps: Vec<u8> = if !undecided {
            vec![15]
        } else if let (Some(on), None) = (on, sink()) {
            vec![on]
        } else {
            STEPS
                .iter()
                .copied()
                .filter(|st| {
                    let cap = std::env::var("BOXFINISH_M16_STEPS_MAX")
                        .ok()
                        .and_then(|v| v.parse::<u8>().ok())
                        .unwrap_or(u8::MAX);
                    *st <= cap && (st & 64 == 0 || take_values)
                })
                .collect()
        };
        let reads: Vec<(u8, Read, &'static str, u128)> = steps
            .iter()
            .map(|&st| {
                let (r, form, ns) = read_at(
                    sess,
                    (&plain, early.as_deref()),
                    &g,
                    &mut frozen,
                    &values,
                    st,
                    enc,
                    band,
                );
                (st, r, form, ns)
            })
            .collect();
        VALUES.with(|t| *t.borrow_mut() = values);
        let answer = on.and_then(|on| {
            reads
                .iter()
                .find(|(st, ..)| *st == on)
                .and_then(|(_, r, ..)| r.sign)
        });
        let best = reads.iter().rev().find(|(st, ..)| st & 64 == 0);
        let straddles = best.is_some_and(|(_, r, ..)| r.class == "straddles");
        let want_members = match best.and_then(|(_, r, ..)| r.sign) {
            Some(_) => sampled(if undecided { 400 } else { 20 }, &SAMPLED),
            None => undecided && straddles && sampled(60, &STRADDLED),
        };
        let members = if want_members {
            [0.0, 0.25, 0.5, 0.75, 1.0]
                .map(|f| match member(sess, node, f) {
                    Ok(v) => match v.sign_within(band) {
                        Ok(d) => format!("{:?}:{v:e}", d.sign),
                        Err(_) => format!("Undecided:{v:e}"),
                    },
                    Err(why) => format!("NA:{why}"),
                })
                .join(",")
        } else {
            String::new()
        };
        let decided = best.and_then(|(_, r, ..)| r.sign).is_some();
        let p_cell = if decided && (undecided || sampled(20, &POINTED)) {
            match point(sess, node, 0.5) {
                Ok(p) => {
                    use crate::real::Bounds;
                    let class = match p.sign_within(band) {
                        Ok(d) => format!("{:?}", d.sign),
                        Err(_) => "straddles".to_owned(),
                    };
                    format!("{class}|{:e}|{:e}", p.lo(), p.hi())
                }
                Err(why) => format!("declines:{why}||"),
            }
        } else {
            String::new()
        };
        let keep = undecided
            || std::env::var_os("BOXFINISH_M16_FULL").is_some()
            || reads.iter().any(|(_, r, ..)| r.class == "EMPTY");
        if let (Some(f), true) = (sink(), keep) {
            let cells: Vec<String> = reads
                .iter()
                .map(|(st, r, form, ns)| {
                    format!("{st}|{}|{form}|{:e}|{:e}|{ns}", r.class, r.lo, r.hi)
                })
                .collect();
            let _ = writeln!(
                f.lock().unwrap(),
                "ASK2\t{}\t{name}\t{today}\t{:e}\t{:e}\t{:e}\t{:e}\t{}\t{}\t{}\t{}\t{p_cell}\t{}",
                CONTEXT.with(|c| c.borrow().clone()),
                enc.0,
                enc.1,
                band.zero(),
                band.escalate(),
                pre.plain_ns,
                ladder_ns,
                cells.join(";"),
                members,
                NODE.with(|c| c.borrow().clone()),
            );
            if undecided && straddles && sampled(2, &RENDERED) {
                let _ = writeln!(
                    f.lock().unwrap(),
                    "REP\t{}\t{name}\tvalue=[{:e},{:e}]\tplain=<{}>\tearly=<{}>",
                    CONTEXT.with(|c| c.borrow().clone()),
                    enc.0,
                    enc.1,
                    super::report::m16_render(sess, &plain),
                    early
                        .as_deref()
                        .map_or(String::new(), |e| super::report::m16_render(sess, e)),
                );
            }
        }
        (answers() && undecided).then_some(answer).flatten()
    })
}

// ---- probe (M17): the centred (mean-value) reading on the expression graph ----

fn m17_sink_mode() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("BOXFINISH_M17").is_some())
}

/// `1`: the centred reading answers; `2`: it, else its once-bisected form.
fn m17_answers() -> u8 {
    static ON: OnceLock<u8> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("BOXFINISH_M17_ON")
            .ok()
            .map_or(0, |v| v.parse::<u8>().unwrap_or(1))
    })
}

fn m17_form() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("BOXFINISH_M17_FORM").is_some())
}

fn m17_tight() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("BOXFINISH_M17_TIGHT").is_some())
}

pub(super) fn m17_mode() -> bool {
    m17_sink_mode() || m17_answers() != 0
}

/// Member points: five along the box's diagonal, then the eight corners
/// of the first three moving parameters (the others at their middle).
const NM: usize = 13;

fn frac(j: usize, param: usize) -> f64 {
    if j < 5 {
        [0.0, 0.25, 0.5, 0.75, 1.0][j]
    } else if param < 3 {
        f64::from((((j - 5) >> param) & 1) as u8)
    } else {
        0.5
    }
}

const F_HULL: u8 = 1;
const F_SELECT: u8 = 2;
const F_KINK: u8 = 4;
const F_FREE: u8 = 8;
const F_OPAQUE: u8 = 16;

/// One node of the forward pass: its enclosure over the box, its
/// gradient's enclosure over the box, its enclosure at the centre, and
/// its `f64` value at five members.
#[derive(Clone)]
struct N17 {
    v: Option<Interval>,
    g: Result<Vec<Interval>, String>,
    c: Option<Interval>,
    m: [f64; NM],
    flags: u8,
}

thread_local! {
    static M17_MEMO: RefCell<HashMap<(u8, u128), N17>> = RefCell::new(HashMap::new());
    static HULLED: RefCell<HashMap<&'static str, u32>> = RefCell::new(HashMap::new());
}

fn hull2(a: Interval, b: Interval) -> Interval {
    use crate::real::Bounds;
    Interval::from_bounds(a.lo().min(b.lo()), a.hi().max(b.hi()))
}

fn cert(x: Interval) -> Option<Interval> {
    x.is_certified().then_some(x)
}

/// The moving parameters (bracket of non-zero width), in a fixed order.
fn moving(sess: &Session) -> Vec<(u128, (f64, f64))> {
    let mut out: Vec<(u128, (f64, f64))> = sess
        .params
        .iter()
        .filter(|(_, b)| b.0 < b.1)
        .map(|(k, b)| (*k, *b))
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// The forward pass over `node`'s graph: `boxes` are the moving
/// parameters' brackets for this variant (`variant` keys the leaf memo;
/// members are evaluated for variant 0 only).
#[allow(clippy::too_many_lines)]
fn forward(sess: &Session, node: SymId, boxes: &[(u128, (f64, f64))], variant: u8) -> N17 {
    use crate::real::{Bounds, Real as R};
    let np = boxes.len();
    let lit = |x: f64| <Interval as R>::from_f64(x);
    let zero_g = || vec![Interval::zero(); np];
    M17_MEMO.with(|memo| {
        let mut memo = memo.borrow_mut();
        let mut stack = vec![(node, false)];
        while let Some((id, expanded)) = stack.pop() {
            if memo.contains_key(&(variant, id.bits())) {
                continue;
            }
            let Some(n) = sess.node_of(id) else {
                memo.insert(
                    (variant, id.bits()),
                    N17 {
                        v: None,
                        g: Err("unknown-node".into()),
                        c: None,
                        m: [f64::NAN; NM],
                        flags: F_OPAQUE,
                    },
                );
                continue;
            };
            if !expanded {
                stack.push((id, true));
                stack.extend(n.kids().iter().map(|k| (*k, false)));
                continue;
            }
            let kid = |i: usize| memo.get(&(variant, n.kids[i].bits())).cloned();
            let k: Vec<N17> = (0..n.kids().len()).filter_map(kid).collect();
            let flags = k.iter().fold(0u8, |a, x| a | x.flags);
            let kv = |i: usize| k.get(i).and_then(|x| x.v);
            let kc = |i: usize| k.get(i).and_then(|x| x.c);
            let kg = |i: usize| -> Result<Vec<Interval>, String> {
                k.get(i).map_or(Err("missing-kid".into()), |x| x.g.clone())
            };
            let km = |i: usize| k.get(i).map_or([f64::NAN; NM], |x| x.m);
            let map1 = |f: &dyn Fn(Interval) -> Interval,
                        i: usize|
             -> (Option<Interval>, Option<Interval>) {
                (kv(i).map(f).and_then(cert), kc(i).map(f).and_then(cert))
            };
            let m1 = |f: &dyn Fn(f64) -> f64| km(0).map(f);
            let m2 = |f: &dyn Fn(f64, f64) -> f64| {
                let (a, b) = (km(0), km(1));
                core::array::from_fn(|j| f(a[j], b[j]))
            };
            // g = sum of coefficient * kid gradient
            let lin = |terms: &[(Interval, usize)]| -> Result<Vec<Interval>, String> {
                let mut out = zero_g();
                for (coef, i) in terms {
                    let g = kg(*i)?;
                    for j in 0..np {
                        out[j] = out[j] + *coef * g[j];
                    }
                }
                if out.iter().all(|x| x.is_certified()) {
                    Ok(out)
                } else {
                    Err("poison:gradient".into())
                }
            };
            let hullg = |a: Result<Vec<Interval>, String>, b: Result<Vec<Interval>, String>| {
                let (a, b) = (a?, b?);
                Ok((0..np).map(|j| hull2(a[j], b[j])).collect::<Vec<_>>())
            };
            let mut fl = flags;
            let (v, c, g, m): (
                Option<Interval>,
                Option<Interval>,
                Result<Vec<Interval>, String>,
                [f64; NM],
            ) = match n.op {
                SymOp::Param => {
                    let indet = super::indet_param(n.payload);
                    match boxes.iter().position(|(k, _)| *k == indet) {
                        Some(i) => {
                            let (lo, hi) = boxes[i].1;
                            let mut g = zero_g();
                            g[i] = lit(1.0);
                            let (wlo, whi) = sess.params.get(&indet).copied().unwrap_or((lo, hi));
                            (
                                Some(Interval::from_bounds(lo, hi)),
                                Some(lit(0.5 * (lo + hi))),
                                Ok(g),
                                core::array::from_fn(|j| wlo + frac(j, i) * (whi - wlo)),
                            )
                        }
                        None => match sess.params.get(&indet) {
                            Some(&(lo, hi)) => (
                                Some(Interval::from_bounds(lo, hi)),
                                Some(Interval::from_bounds(lo, hi)),
                                Ok(zero_g()),
                                [lo; NM],
                            ),
                            None => (
                                None,
                                None,
                                Err("param-without-bracket".into()),
                                [f64::NAN; NM],
                            ),
                        },
                    }
                }
                SymOp::Lit => {
                    let x = f64::from_bits(n.payload);
                    (Some(lit(x)), Some(lit(x)), Ok(zero_g()), [x; NM])
                }
                SymOp::Pi => {
                    let p = <Interval as R>::pi();
                    (Some(p), Some(p), Ok(zero_g()), [core::f64::consts::PI; NM])
                }
                SymOp::Free => {
                    fl |= F_FREE;
                    (None, None, Err("free".into()), [f64::NAN; NM])
                }
                SymOp::Opaque => {
                    fl |= F_OPAQUE;
                    (None, None, Err("opaque".into()), [f64::NAN; NM])
                }
                SymOp::Add | SymOp::Sub => {
                    let s = if n.op == SymOp::Add { 1.0 } else { -1.0 };
                    let f = |a: Option<Interval>, b: Option<Interval>| match (a, b) {
                        (Some(a), Some(b)) => cert(a + lit(s) * b),
                        _ => None,
                    };
                    (
                        f(kv(0), kv(1)),
                        f(kc(0), kc(1)),
                        lin(&[(lit(1.0), 0), (lit(s), 1)]),
                        m2(&|a, b| a + s * b),
                    )
                }
                SymOp::Neg => {
                    let (v, c) = map1(&|x| -x, 0);
                    (v, c, lin(&[(lit(-1.0), 0)]), m1(&|x| -x))
                }
                SymOp::Mul => {
                    let f = |a: Option<Interval>, b: Option<Interval>| match (a, b) {
                        (Some(a), Some(b)) => cert(a * b),
                        _ => None,
                    };
                    let g = match (kv(0), kv(1)) {
                        (Some(a), Some(b)) => lin(&[(b, 0), (a, 1)]),
                        _ => Err(kg(0).err().or(kg(1).err()).unwrap_or("no-value".into())),
                    };
                    (f(kv(0), kv(1)), f(kc(0), kc(1)), g, m2(&|a, b| a * b))
                }
                SymOp::Inv => {
                    let inv = |x: Interval| lit(1.0) / x;
                    let (v, c) = map1(&inv, 0);
                    let g = match kv(0) {
                        Some(a) if a.lo() <= 0.0 && a.hi() >= 0.0 => Err("quotient-over-0".into()),
                        Some(a) => lin(&[(-(lit(1.0) / (a * a)), 0)]),
                        None => Err(kg(0).err().unwrap_or("no-value".into())),
                    };
                    (v, c, g, m1(&|x| 1.0 / x))
                }
                SymOp::Powi => {
                    let e = n.payload as u32 as i32;
                    let (v, c) = map1(&|x| R::powi(x, e), 0);
                    let g = match kv(0) {
                        Some(_) if e == 0 => Ok(zero_g()),
                        Some(a) => lin(&[(lit(f64::from(e)) * R::powi(a, e - 1), 0)]),
                        None => Err(kg(0).err().unwrap_or("no-value".into())),
                    };
                    (v, c, g, m1(&|x| R::powi(x, e)))
                }
                SymOp::Sqrt => {
                    let (v, c) = map1(&|x| R::sqrt(x), 0);
                    let g = match (kv(0), v) {
                        (Some(a), _) if a.lo() <= 0.0 => Err("sqrt-reaches-0".into()),
                        (Some(_), Some(r)) => lin(&[(lit(1.0) / (lit(2.0) * r), 0)]),
                        _ => Err(kg(0).err().unwrap_or("no-value".into())),
                    };
                    (v, c, g, m1(&|x| x.sqrt()))
                }
                SymOp::Abs => {
                    let (v, c) = map1(&|x| R::abs(x), 0);
                    let g = match kv(0) {
                        Some(a) if a.lo() >= 0.0 => kg(0),
                        Some(a) if a.hi() <= 0.0 => lin(&[(lit(-1.0), 0)]),
                        Some(_) => {
                            fl |= F_KINK;
                            hullg(kg(0), lin(&[(lit(-1.0), 0)]))
                        }
                        None => Err(kg(0).err().unwrap_or("no-value".into())),
                    };
                    (v, c, g, m1(&|x| x.abs()))
                }
                SymOp::Sin | SymOp::Cos => {
                    let sin = n.op == SymOp::Sin;
                    let pick = move |x: Interval| {
                        if sin {
                            R::sin_cos(x).0
                        } else {
                            R::sin_cos(x).1
                        }
                    };
                    let (v, c) = map1(&pick, 0);
                    let g = match kv(0) {
                        Some(a) => {
                            let (s, co) = R::sin_cos(a);
                            lin(&[(if sin { co } else { -s }, 0)])
                        }
                        None => Err(kg(0).err().unwrap_or("no-value".into())),
                    };
                    (v, c, g, m1(&|x| if sin { x.sin() } else { x.cos() }))
                }
                SymOp::Tan => {
                    let (v, c) = map1(&|x| R::tan(x), 0);
                    let g = match v {
                        Some(t) => lin(&[(lit(1.0) + t * t, 0)]),
                        None => Err(kg(0).err().unwrap_or("tan-over-pole".into())),
                    };
                    (v, c, g, m1(&|x| x.tan()))
                }
                SymOp::Atan => {
                    let (v, c) = map1(&|x| R::atan(x), 0);
                    let g = match kv(0) {
                        Some(a) => lin(&[(lit(1.0) / (lit(1.0) + a * a), 0)]),
                        None => Err(kg(0).err().unwrap_or("no-value".into())),
                    };
                    (v, c, g, m1(&|x| x.atan()))
                }
                SymOp::Asin | SymOp::Acos => {
                    let asin = n.op == SymOp::Asin;
                    let f = move |x: Interval| if asin { R::asin(x) } else { R::acos(x) };
                    let (v, c) = map1(&f, 0);
                    let g = match kv(0) {
                        Some(a) if a.lo() <= -1.0 || a.hi() >= 1.0 => Err("asin-reaches-1".into()),
                        Some(a) => {
                            let d = lit(1.0) / R::sqrt(lit(1.0) - a * a);
                            lin(&[(if asin { d } else { -d }, 0)])
                        }
                        None => Err(kg(0).err().unwrap_or("no-value".into())),
                    };
                    (v, c, g, m1(&|x| if asin { x.asin() } else { x.acos() }))
                }
                SymOp::Atan2 => {
                    let f = |a: Option<Interval>, b: Option<Interval>| match (a, b) {
                        (Some(y), Some(x)) => cert(R::atan2(y, x)),
                        _ => None,
                    };
                    let g = match (kv(0), kv(1)) {
                        (Some(y), Some(x)) if x.lo() <= 0.0 && y.lo() <= 0.0 && y.hi() >= 0.0 => {
                            Err("atan2-over-its-cut".into())
                        }
                        (Some(y), Some(x)) => {
                            let den = x * x + y * y;
                            if den.lo() <= 0.0 {
                                Err("atan2-over-its-cut".into())
                            } else {
                                lin(&[(x / den, 0), (-(y / den), 1)])
                            }
                        }
                        _ => Err(kg(0).err().or(kg(1).err()).unwrap_or("no-value".into())),
                    };
                    (f(kv(0), kv(1)), f(kc(0), kc(1)), g, m2(&|y, x| y.atan2(x)))
                }
                SymOp::Min | SymOp::Max => {
                    let min = n.op == SymOp::Min;
                    let f = |a: Option<Interval>, b: Option<Interval>| match (a, b) {
                        (Some(a), Some(b)) => cert(if min { R::min(a, b) } else { R::max(a, b) }),
                        _ => None,
                    };
                    let g = match (kv(0), kv(1)) {
                        (Some(a), Some(b)) if a.hi() <= b.lo() => {
                            if min {
                                kg(0)
                            } else {
                                kg(1)
                            }
                        }
                        (Some(a), Some(b)) if b.hi() <= a.lo() => {
                            if min {
                                kg(1)
                            } else {
                                kg(0)
                            }
                        }
                        (Some(_), Some(_)) => {
                            fl |= F_KINK;
                            hullg(kg(0), kg(1))
                        }
                        _ => Err(kg(0).err().or(kg(1).err()).unwrap_or("no-value".into())),
                    };
                    (
                        f(kv(0), kv(1)),
                        f(kc(0), kc(1)),
                        g,
                        m2(&|a, b| if min { a.min(b) } else { a.max(b) }),
                    )
                }
                SymOp::Hull => {
                    fl |= F_HULL;
                    let f = |a: Option<Interval>, b: Option<Interval>| match (a, b) {
                        (Some(a), Some(b)) => Some(hull2(a, b)),
                        _ => None,
                    };
                    (
                        f(kv(0), kv(1)),
                        f(kc(0), kc(1)),
                        hullg(kg(0), kg(1)),
                        [f64::NAN; NM],
                    )
                }
                SymOp::Select => {
                    let sel =
                        |c: Option<Interval>, a: Option<Interval>, b: Option<Interval>| match c {
                            Some(c) if c.hi() <= 0.0 => a,
                            Some(c) if c.lo() > 0.0 => b,
                            Some(_) => match (a, b) {
                                (Some(a), Some(b)) => Some(hull2(a, b)),
                                _ => None,
                            },
                            None => None,
                        };
                    let g = match kv(0) {
                        Some(c) if c.hi() <= 0.0 => kg(1),
                        Some(c) if c.lo() > 0.0 => kg(2),
                        Some(_) => {
                            fl |= F_SELECT;
                            hullg(kg(1), kg(2))
                        }
                        None => Err(kg(0).err().unwrap_or("no-value".into())),
                    };
                    let (cm, am, bm) = (km(0), km(1), km(2));
                    (
                        sel(kv(0), kv(1), kv(2)),
                        sel(kc(0), kc(1), kc(2)),
                        g,
                        core::array::from_fn(|j| if cm[j] <= 0.0 { am[j] } else { bm[j] }),
                    )
                }
                SymOp::LessSin => {
                    let (v, c) = map1(&|x| R::less_sin(x), 0);
                    let g = match kv(0) {
                        Some(a) => lin(&[(lit(1.0) - R::sin_cos(a).1, 0)]),
                        None => Err(kg(0).err().unwrap_or("no-value".into())),
                    };
                    (v, c, g, m1(&|x| x - x.sin()))
                }
                SymOp::Floor | SymOp::Copysign => {
                    (None, None, Err(format!("op:{:?}", n.op)), [f64::NAN; NM])
                }
            };
            let g = match (&v, g) {
                (None, Ok(_)) => Err("no-value-over-the-box".to_owned()),
                (_, g) => g,
            };
            let m = if variant == 0 { m } else { [f64::NAN; NM] };
            // TIGHT: each node's enclosure over the box is also read by its
            // own centred form, and the two are intersected.
            let v = match (m17_tight(), v, &g, c) {
                (true, Some(v), Ok(g), Some(c)) => {
                    let mut mv = c;
                    for (i, (_, (lo, hi))) in boxes.iter().enumerate() {
                        let mid = 0.5 * (lo + hi);
                        mv = mv + g[i] * Interval::from_bounds(lo - mid, hi - mid);
                    }
                    if mv.is_certified() && mv.lo().max(v.lo()) <= mv.hi().min(v.hi()) {
                        Some(Interval::from_bounds(
                            mv.lo().max(v.lo()),
                            mv.hi().min(v.hi()),
                        ))
                    } else {
                        Some(v)
                    }
                }
                (_, v, _, _) => v,
            };
            memo.insert(
                (variant, id.bits()),
                N17 {
                    v,
                    g,
                    c,
                    m,
                    flags: fl,
                },
            );
        }
        memo.get(&(variant, node.bits())).cloned().unwrap_or(N17 {
            v: None,
            g: Err("no-node".into()),
            c: None,
            m: [f64::NAN; NM],
            flags: 0,
        })
    })
}

/// The centred reading over `boxes`: `m(c) + Σ G_i (X_i − c_i)`, with its
/// centre term and its radius.
fn centred(
    n: &N17,
    boxes: &[(u128, (f64, f64))],
) -> Result<(Interval, Interval, f64, usize), String> {
    use crate::real::{Bounds, Real as R};
    let g = n.g.clone()?;
    let c = n.c.ok_or_else(|| "no-value-at-the-centre".to_owned())?;
    let mut acc = c;
    let mut radius = 0.0f64;
    let mut widest = (0usize, -1.0f64);
    for (i, (_, (lo, hi))) in boxes.iter().enumerate() {
        let mid = 0.5 * (lo + hi);
        let dx = Interval::from_bounds(lo - mid, hi - mid);
        acc = acc + g[i] * dx;
        let term = g[i].lo().abs().max(g[i].hi().abs()) * 0.5 * (hi - lo);
        radius += term;
        if term > widest.1 {
            widest = (i, term);
        }
    }
    let _ = <Interval as R>::from_f64(0.0);
    if acc.is_certified() {
        Ok((acc, c, radius, widest.0))
    } else {
        Err("poison:centred".into())
    }
}

pub(super) fn probe17(
    node: SymId,
    enc: (f64, f64),
    band: Band,
    today: &'static str,
) -> Option<Sign> {
    use crate::real::Bounds;
    if today != "undecided" {
        return None;
    }
    SESSION.with(|s| {
        let mut slot = s.borrow_mut();
        let sess = slot.as_mut()?;
        let name = crate::k_stats::current_predicate();
        let boxes = moving(sess);
        memo_guard(&boxes);
        // The affine reading answering with no sink: nothing else is computed.
        if m22_mode() == 1 && sink().is_none() {
            return m22_read(sess, node, enc, band).0.sign;
        }
        let t0 = std::time::Instant::now();
        let n = forward(sess, node, &boxes, 0);
        let mv = centred(&n, &boxes);
        let ns = t0.elapsed().as_nanos();
        let widest = mv.as_ref().ok().map(|x| x.3);
        let detail = mv.as_ref().ok().map(|(_, c, radius, _)| (c.lo(), c.hi(), *radius));
        let read = classify(mv.map(|x| x.0), enc, band);
        // One bisection of the READING along the parameter that carries most of the radius.
        let (bis, bis_sign) = match (read.sign, widest) {
            (None, Some(i)) if read.class != "EMPTY" => {
                let (lo, hi) = boxes[i].1;
                let mid = 0.5 * (lo + hi);
                let halves: Vec<Read> = [(lo, mid), (mid, hi)]
                    .iter()
                    .enumerate()
                    .map(|(h, half)| {
                        let mut b = boxes.clone();
                        b[i].1 = *half;
                        let variant = 1 + 2 * (i as u8) + h as u8;
                        let nh = forward(sess, node, &b, variant);
                        classify(centred(&nh, &b).map(|x| x.0), enc, band)
                    })
                    .collect();
                match (halves[0].sign, halves[1].sign) {
                    (Some(a), Some(b)) if a == b => (format!("both:{a:?}"), Some(a)),
                    (Some(a), Some(b)) => (format!("halves-differ:{a:?}/{b:?}"), None),
                    _ => (format!("{}/{}", halves[0].class, halves[1].class), None),
                }
            }
            _ => ("-".to_owned(), None),
        };
        if n.flags & F_HULL != 0 && sink().is_some() {
            let take = HULLED.with(|m| {
                let mut m = m.borrow_mut();
                let k = m.entry(name).or_insert(0);
                *k += 1;
                *k <= 3
            });
            if take {
                let line = M17_MEMO.with(|memo| {
                    let memo = memo.borrow();
                    let get = |id: SymId| memo.get(&(0u8, id.bits())).cloned();
                    let show = |x: Option<N17>| match x {
                        Some(x) => format!(
                            "box={} c={} m={}",
                            x.v.map_or("none".to_owned(), |v| format!("[{:e},{:e}]", v.lo(), v.hi())),
                            x.c.map_or("none".to_owned(), |v| format!("[{:e},{:e}]", v.lo(), v.hi())),
                            x.m.map(|v| format!("{v:e}")).join("/")
                        ),
                        None => "?".to_owned(),
                    };
                    let mut queue = std::collections::VecDeque::from([node]);
                    let mut seen: HashMap<SymId, ()> = HashMap::new();
                    while let Some(id) = queue.pop_front() {
                        if seen.insert(id, ()).is_some() {
                            continue;
                        }
                        let Some(nd) = sess.node_of(id) else { continue };
                        if nd.op == SymOp::Hull {
                            let ops: Vec<String> = nd
                                .kids()
                                .iter()
                                .map(|k| sess.node_of(*k).map_or("?".to_owned(), |x| format!("{:?}", x.op)))
                                .collect();
                            return format!(
                                "kid ops {ops:?}\tA: {}\tB: {}",
                                show(get(nd.kids[0])),
                                show(get(nd.kids[1]))
                            );
                        }
                        queue.extend(nd.kids().iter().copied());
                    }
                    "no hull found".to_owned()
                });
                if let Some(f) = sink() {
                    let _ = writeln!(
                        f.lock().unwrap(),
                        "HULL3\t{}\t{name}\t{line}",
                        CONTEXT.with(|c| c.borrow().clone())
                    );
                }
            }
        }
        let (aff, aff_ns, aff_flags) = m22_read(sess, node, enc, band);
        // members of the box outside the affine reading's enclosure (there must be none)
        let aff_out = M22_MEMO.with(|m| match m.borrow().get(&node.bits()) {
            Some(Ok(a)) => {
                use crate::real::Bounds;
                let slack = 1e-9 * (1.0 + a.v.lo().abs().max(a.v.hi().abs()));
                n.m.iter()
                    .filter(|x| x.is_finite() && (**x < a.v.lo() - slack || **x > a.v.hi() + slack))
                    .count()
            }
            _ => 0,
        });
        let (aff_out2, aff_unread2) = if hullcheck() {
            let enc_a = M22_MEMO.with(|m| match m.borrow().get(&node.bits()) {
                Some(Ok(a)) => Some(a.v),
                _ => None,
            });
            enc_a.map_or((0, NM), |e| member_intervals(sess, node, &boxes, e))
        } else {
            (0, 0)
        };
        if let Some(f) = sink() {
            let form_t0 = std::time::Instant::now();
            let form = if m17_form() {
                let plain = plain_form(sess, node);
                let early = sess.rules.early.then(|| early_form(sess, node));
                let g = graph(sess, node);
                let mut frozen = Frozen::new();
                let (r, _, _) =
                    read_at(sess, (&plain, early.as_deref()), &g, &mut frozen, &HashMap::new(), 47, enc, band);
                r.class
            } else {
                "-".to_owned()
            };
            let form_ns = form_t0.elapsed().as_nanos();
            let grads = match &n.g {
                Ok(g) => g.iter().map(|x| format!("{:e}:{:e}", x.lo(), x.hi())).collect::<Vec<_>>().join(","),
                Err(_) => String::new(),
            };
            let (clo, chi, radius) = detail.unwrap_or((f64::NAN, f64::NAN, f64::NAN));
            let line = format!(
                "ASK3\t{}\t{name}\t{:e}\t{:e}\t{:e}\t{:e}\t{}\t{}\t{:e}\t{:e}\t{:e}\t{:e}\t{:e}\t{}\t{}\t{}\t{}\t{}\t{ns}\t{}\t{}\t{:e}\t{:e}\t{aff_ns}\t{aff_flags}\t{form_ns}\t{aff_out}\t{aff_out2}\t{aff_unread2}\n",
                CONTEXT.with(|c| c.borrow().clone()),
                enc.0,
                enc.1,
                band.zero(),
                band.escalate(),
                n.flags,
                read.class,
                read.lo,
                read.hi,
                clo,
                chi,
                radius,
                grads,
                n.m.map(|x| format!("{x:e}")).join(","),
                bis,
                form,
                boxes.iter().map(|(_, (lo, hi))| format!("{:e}", 0.5 * (hi - lo))).collect::<Vec<_>>().join(","),
                NODE.with(|c| c.borrow().clone()),
                aff.class,
                aff.lo,
                aff.hi,
            );
            let _ = f.lock().unwrap().write_all(line.as_bytes());
        }
        match m22_mode() {
            0 => {}
            mode => {
                if let Some(sign) = aff.sign {
                    return Some(sign);
                }
                if mode >= 2 {
                    let plain = plain_form(sess, node);
                    let early = sess.rules.early.then(|| early_form(sess, node));
                    let g = graph(sess, node);
                    let mut frozen = Frozen::new();
                    let (r, _, _) = read_at(
                        sess,
                        (&plain, early.as_deref()),
                        &g,
                        &mut frozen,
                        &HashMap::new(),
                        7,
                        enc,
                        band,
                    );
                    if r.sign.is_some() {
                        return r.sign;
                    }
                }
            }
        }
        match m17_answers() {
            1 => read.sign,
            2 => read.sign.or(bis_sign),
            _ => None,
        }
    })
}

/// Probe (M17): an INVALID margin traced on its graph — the deepest node
/// whose enclosure over the box is not a value while its children's are.
pub(super) fn invalid_trace(node: SymId) {
    use crate::real::Bounds;
    if !m17_sink_mode() {
        return;
    }
    let Some(sink) = sink() else { return };
    SESSION.with(|s| {
        let slot = s.borrow();
        let Some(sess) = slot.as_ref() else { return };
        let boxes = moving(sess);
        if boxes.is_empty() {
            return;
        }
        let root = forward(sess, node, &boxes, 0);
        let show = |x: &N17| match x.v {
            Some(v) => format!("[{:e},{:e}]", v.lo(), v.hi()),
            None => "none".to_owned(),
        };
        let found = M17_MEMO.with(|memo| {
            let memo = memo.borrow();
            let get = |id: SymId| memo.get(&(0u8, id.bits())).cloned();
            let mut at = node;
            let mut steps = 0;
            loop {
                steps += 1;
                let Some(n) = sess.node_of(at) else {
                    return format!("unknown-node\t\t");
                };
                let bad = n
                    .kids()
                    .iter()
                    .copied()
                    .find(|k| get(*k).is_some_and(|x| x.v.is_none()));
                match bad {
                    Some(k) if steps < 10_000 => at = k,
                    _ => {
                        let kids: Vec<String> = n
                            .kids()
                            .iter()
                            .map(|k| match get(*k) {
                                Some(x) => format!(
                                    "{}{}@c{}m{}",
                                    show(&x),
                                    if x.flags & F_HULL != 0 { "+hull" } else { "" },
                                    x.c.map_or("none".to_owned(), |c| format!(
                                        "[{:e},{:e}]",
                                        c.lo(),
                                        c.hi()
                                    )),
                                    x.m.map(|v| format!("{v:e}")).join("/")
                                ),
                                None => "?".to_owned(),
                            })
                            .collect();
                        let back: Vec<String> = n
                            .kids()
                            .iter()
                            .map(|k| match sess.node_of(*k) {
                                Some(kn) => format!(
                                    "{:?}({})",
                                    kn.op,
                                    kn.kids()
                                        .iter()
                                        .map(|kk| match (sess.node_of(*kk), get(*kk)) {
                                            (Some(o), Some(x)) => format!(
                                                "{:?}{}{}m{:e}..{:e}",
                                                o.op,
                                                show(&x),
                                                if x.flags & F_HULL != 0 { "+hull" } else { "" },
                                                x.m.iter().copied().fold(f64::INFINITY, f64::min),
                                                x.m.iter()
                                                    .copied()
                                                    .fold(f64::NEG_INFINITY, f64::max)
                                            ),
                                            _ => "?".to_owned(),
                                        })
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                ),
                                None => "?".to_owned(),
                            })
                            .collect();
                        return format!(
                            "{:?}\t{}\t{} || one step back: {}",
                            n.op,
                            n.payload as u32 as i32,
                            kids.join(" ; "),
                            back.join(" ; ")
                        );
                    }
                }
            }
        });
        let band = crate::predicate::Band::linear(crate::tolerance::Tol::witness()).ok();
        let mv = match (centred(&root, &boxes), band) {
            (Ok((mv, _, radius, _)), Some(band)) => {
                let class = match mv.sign_within(band) {
                    Ok(d) => format!("{:?}", d.sign),
                    Err(_) => "straddles".to_owned(),
                };
                format!("MV={class}|{:e}|{:e}|r={radius:e}", mv.lo(), mv.hi())
            }
            (Err(why), _) => format!("MV=declines:{why}"),
            _ => "MV=?".to_owned(),
        };
        let _ = writeln!(
            sink.lock().unwrap(),
            "INV3\t{}\t{}\t{}\t{found}\t{}\t{}\t{}\t{}\t{mv}",
            CONTEXT.with(|c| c.borrow().clone()),
            crate::k_stats::current_predicate(),
            NODE.with(|c| c.borrow().clone()),
            root.c.map_or("mc=none".to_owned(), |c| format!(
                "mc=[{:e},{:e}]",
                c.lo(),
                c.hi()
            )),
            match &root.g {
                Ok(_) => "G=ok".to_owned(),
                Err(why) => format!("G=declines:{why}"),
            },
            root.m.map(|v| format!("{v:e}")).join(","),
            root.flags,
        );
    });
}

/// PROBE (wall-roots split): `BOXFINISH_SPLIT=1` times each decision by
/// predicate: the whole decision, its numeric reading, the point
/// reading, the ladder. Dumped by [`split::dump`].
pub mod split {
    use std::cell::Cell;
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Mutex, OnceLock};

    pub fn on() -> bool {
        static ON: OnceLock<bool> = OnceLock::new();
        *ON.get_or_init(|| std::env::var_os("BOXFINISH_SPLIT").is_some())
    }
    thread_local! {
        static PART: Cell<[u128; 3]> = const { Cell::new([0; 3]) };
        static TIER: Cell<Option<(bool, bool, bool)>> = const { Cell::new(None) };
    }
    static INTERNED: AtomicU64 = AtomicU64::new(0);
    static NEW: AtomicU64 = AtomicU64::new(0);
    /// asks, ns whole, ns numeric, ns point, ns ladder, undecided out,
    /// reached the tier, invalid, refuted, answered.
    static ROWS: Mutex<BTreeMap<&'static str, [u128; 10]>> = Mutex::new(BTreeMap::new());

    pub fn part(i: usize, ns: u128) {
        PART.with(|p| {
            let mut v = p.get();
            v[i] += ns;
            p.set(v);
        });
    }
    pub fn tier(invalid: bool, refuted: bool, answered: bool) {
        TIER.with(|t| t.set(Some((invalid, refuted, answered))));
    }
    pub fn interned(new: bool) {
        if on() {
            if new { &NEW } else { &INTERNED }.fetch_add(1, Ordering::Relaxed);
        }
    }
    pub fn decided(ns: u128, ok: bool) {
        let parts = PART.with(|p| p.replace([0; 3]));
        let tier = TIER.with(Cell::take);
        let name = crate::k_stats::current_predicate();
        let mut rows = ROWS.lock().unwrap();
        let r = rows.entry(name).or_insert([0; 10]);
        r[0] += 1;
        r[1] += ns;
        r[2] += parts[0];
        r[3] += parts[1];
        r[4] += parts[2];
        r[5] += u128::from(!ok);
        if let Some((invalid, refuted, answered)) = tier {
            r[6] += 1;
            r[7] += u128::from(invalid);
            r[8] += u128::from(refuted);
            r[9] += u128::from(answered);
        }
    }
    pub fn dump() {
        if !on() {
            return;
        }
        eprintln!(
            "[bf-split] interned={} new={}",
            INTERNED.load(Ordering::Relaxed),
            NEW.load(Ordering::Relaxed)
        );
        for (name, r) in ROWS.lock().unwrap().iter() {
            eprintln!(
                "[bf-split] {name}\tasks={}\tns={}\tnumeric_ns={}\tpoint_ns={}\tladder_ns={}\tundecided={}\ttier={}\tinvalid={}\trefuted={}\tanswered={}",
                r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7], r[8], r[9]
            );
        }
    }
}

// ---------------------------------------------------------------- M22
// PROBE (M22a): a first-order (affine) reading of a margin's graph over
// the leaf's brackets: `c + Σ k_i ε_i + r·[-1, 1]`, one `ε_i` per moving
// parameter, every rounding and every linearisation error lumped into
// `r`. `v` is the node's interval enclosure (the natural extension met
// with the affine range).

#[derive(Clone)]
struct Aff {
    c: f64,
    k: Vec<f64>,
    r: f64,
    v: Interval,
    flags: u8,
}

thread_local! {
    static M22_MEMO: RefCell<HashMap<u128, Result<Aff, String>>> = RefCell::new(HashMap::new());
}

/// `BOXFINISH_M22_ON`: `1` the affine reading answers an undecided
/// ask; `2` it, else the form reading (step 7).
fn m22_mode() -> u8 {
    static ON: OnceLock<u8> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("BOXFINISH_M22_ON")
            .ok()
            .map_or(0, |v| v.parse::<u8>().unwrap_or(1))
    })
}

/// `BOXFINISH_M22B_ON`: an INVALID margin is answered from the
/// expression: `1` by the affine reading, `2` by it, else the form.
fn m22b_mode() -> u8 {
    static ON: OnceLock<u8> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("BOXFINISH_M22B_ON")
            .ok()
            .map_or(0, |v| v.parse::<u8>().unwrap_or(1))
    })
}

thread_local! {
    static M22_BOXES: RefCell<Vec<(u128, (u64, u64))>> = const { RefCell::new(Vec::new()) };
}

/// `BOXFINISH_M22_FIRST`: the affine reading is asked BEFORE the point
/// reading and the ladder, and its answer returns at once.
pub(super) fn first(node: SymId, enc: Option<(f64, f64)>, band: Band) -> Option<Sign> {
    static ON: OnceLock<bool> = OnceLock::new();
    if !*ON.get_or_init(|| std::env::var_os("BOXFINISH_M22_FIRST").is_some()) || m22_mode() == 0 {
        return None;
    }
    let enc = enc?;
    SESSION.with(|s| {
        let mut slot = s.borrow_mut();
        let sess = slot.as_mut()?;
        let boxes = moving(sess);
        if boxes.is_empty() {
            return None;
        }
        memo_guard(&boxes);
        m28::KIND.with(|k| k.set(b'F'));
        m22_read(sess, node, enc, band).0.sign
    })
}

/// PROBE (M22, `BOXFINISH_M22_HULLCHECK`): the 13 members of the box,
/// each read as an INTERVAL through the graph at that point (a `Hull`
/// node reads the hull of its two arms there, a straddling selector
/// both arms), against the affine enclosure `enc`: how many members'
/// readings are not inside it, and how many could not be read.
fn member_intervals(
    sess: &Session,
    node: SymId,
    boxes: &[(u128, (f64, f64))],
    enc: Interval,
) -> (usize, usize) {
    use crate::real::Bounds;
    let (mut out, mut unread) = (0, 0);
    for j in 0..NM {
        let point: Vec<(u128, (f64, f64))> = boxes
            .iter()
            .enumerate()
            .map(|(i, (k, (lo, hi)))| {
                let m = lo + frac(j, i) * (hi - lo);
                (*k, (m, m))
            })
            .collect();
        let n = forward(sess, node, &point, 100 + j as u8);
        match n.v {
            Some(v) => {
                let slack = 1e-9 * (1.0 + enc.lo().abs().max(enc.hi().abs()));
                if v.lo() < enc.lo() - slack || v.hi() > enc.hi() + slack {
                    out += 1;
                }
            }
            None => unread += 1,
        }
    }
    (out, unread)
}

fn hullcheck() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("BOXFINISH_M22_HULLCHECK").is_some())
}

/// The graph readings' memos hold one box: another box clears them.
fn memo_guard(boxes: &[(u128, (f64, f64))]) {
    let key: Vec<(u128, (u64, u64))> = boxes
        .iter()
        .map(|(k, (lo, hi))| (*k, (lo.to_bits(), hi.to_bits())))
        .collect();
    M22_BOXES.with(|b| {
        let mut b = b.borrow_mut();
        if *b != key {
            M17_MEMO.with(|t| t.borrow_mut().clear());
            M22_MEMO.with(|t| t.borrow_mut().clear());
            *b = key;
        }
    });
}

/// PROBE (M22b): an ask whose value-channel margin is INVALID, read from
/// its expression by the form (its own domains checked) and by the
/// affine reading. One line; under `BOXFINISH_M22B_ON`, the answer.
pub(super) fn invalid_read(node: SymId, band: Band) -> Option<crate::predicate::Decided> {
    if !m17_sink_mode() && m22b_mode() == 0 {
        return None;
    }
    SESSION.with(|s| {
        let mut slot = s.borrow_mut();
        let sess = slot.as_mut()?;
        let boxes = moving(sess);
        if boxes.is_empty() {
            return None;
        }
        memo_guard(&boxes);
        let name = crate::k_stats::current_predicate();
        let enc = (f64::NEG_INFINITY, f64::INFINITY);
        m28::KIND.with(|k| k.set(b'I'));
        let (aff, aff_ns, aff_flags) = m22_read(sess, node, enc, band);
        let (inv_out, inv_unread) = if hullcheck() {
            let enc_a = M22_MEMO.with(|m| match m.borrow().get(&node.bits()) {
                Some(Ok(a)) => Some(a.v),
                _ => None,
            });
            enc_a.map_or((0, NM), |e| member_intervals(sess, node, &boxes, e))
        } else {
            (0, 0)
        };
        let want_form = m17_form() || m22b_mode() >= 2;
        let t0 = std::time::Instant::now();
        let form = want_form.then(|| {
            let plain = plain_form(sess, node);
            let early = sess.rules.early.then(|| early_form(sess, node));
            let g = graph(sess, node);
            let mut frozen = Frozen::new();
            let steps = if m22b_mode() >= 2 { 7 } else { 47 };
            read_at(
                sess,
                (&plain, early.as_deref()),
                &g,
                &mut frozen,
                &HashMap::new(),
                steps,
                enc,
                band,
            )
            .0
        });
        let form_ns = t0.elapsed().as_nanos();
        if let Some(f) = sink() {
            let line = format!(
                "INV4\t{}\t{name}\t{}\t{}\t{:e}\t{:e}\t{aff_ns}\t{aff_flags}\t{form_ns}\t{:e}\t{:e}\t{}\t{inv_out}\t{inv_unread}\n",
                CONTEXT.with(|c| c.borrow().clone()),
                form.as_ref().map_or("-", |r| r.class.as_str()),
                aff.class,
                aff.lo,
                aff.hi,
                band.zero(),
                band.escalate(),
                NODE.with(|c| c.borrow().clone()),
            );
            let _ = f.lock().unwrap().write_all(line.as_bytes());
        }
        let read = match m22b_mode() {
            0 => return None,
            1 => aff,
            _ => {
                if aff.sign.is_some() {
                    aff
                } else {
                    form?
                }
            }
        };
        read.sign?;
        Interval::from_bounds(read.lo, read.hi).sign_within(band).ok()
    })
}

fn a_iv(x: f64) -> Interval {
    <Interval as Real>::from_f64(x)
}

fn a_mag(x: Interval) -> f64 {
    use crate::real::Bounds;
    x.lo().abs().max(x.hi().abs())
}

/// The midpoint of `x` and an upper bound on its distance to either end.
fn a_mid(x: Interval) -> (f64, f64) {
    use crate::real::Bounds;
    let m = 0.5 * x.lo() + 0.5 * x.hi();
    let d = (a_iv(x.hi()) - a_iv(m))
        .hi()
        .max((a_iv(m) - a_iv(x.lo())).hi());
    (m, d.max(0.0))
}

/// The affine form's own range.
fn a_range(c: f64, k: &[f64], r: f64) -> Interval {
    use crate::real::Bounds;
    let mut rad = a_iv(r);
    for x in k {
        rad = rad + a_iv(x.abs());
    }
    let rad = a_iv(rad.hi());
    Interval::from_bounds((a_iv(c) - rad).lo(), (a_iv(c) + rad).hi())
}

/// An affine form from interval-valued centre, coefficients and
/// remainder, `nat` the node's natural interval enclosure.
fn a_make(
    c: Interval,
    k: &[Interval],
    r: Interval,
    nat: Interval,
    flags: u8,
) -> Result<Aff, String> {
    use crate::real::Bounds;
    if !c.is_certified() || !r.is_certified() || k.iter().any(|x| !x.is_certified()) {
        return Err("poison:affine".into());
    }
    let (cm, cd) = a_mid(c);
    let mut rr = a_iv(a_mag(r)) + a_iv(cd);
    let mut ks = Vec::with_capacity(k.len());
    for x in k {
        let (m, d) = a_mid(*x);
        ks.push(m);
        rr = rr + a_iv(d);
    }
    let r = rr.hi();
    if !(cm.is_finite() && r.is_finite() && ks.iter().all(|x| x.is_finite())) {
        return Err("poison:affine".into());
    }
    let range = a_range(cm, &ks, r);
    let v = if nat.is_certified() && nat.lo().max(range.lo()) <= nat.hi().min(range.hi()) {
        Interval::from_bounds(nat.lo().max(range.lo()), nat.hi().min(range.hi()))
    } else {
        range
    };
    Ok(Aff {
        c: cm,
        k: ks,
        r,
        v,
        flags,
    })
}

/// An enclosure with no symbol.
fn a_fresh(x: Interval, np: usize, flags: u8) -> Result<Aff, String> {
    if !x.is_certified() {
        return Err("poison:value".into());
    }
    a_make(x, &vec![Interval::zero(); np], Interval::zero(), x, flags)
}

/// `Σ w_j · x_j + add`, `nat` its natural enclosure.
fn a_lin(
    terms: &[(Interval, &Aff)],
    add: Interval,
    nat: Interval,
    flags: u8,
) -> Result<Aff, String> {
    let np = terms.first().map_or(0, |t| t.1.k.len());
    let mut c = add;
    let mut k = vec![Interval::zero(); np];
    let mut r = Interval::zero();
    for (w, x) in terms {
        c = c + *w * a_iv(x.c);
        for i in 0..np {
            k[i] = k[i] + *w * a_iv(x.k[i]);
        }
        r = r + a_iv(a_mag(*w)) * a_iv(x.r);
    }
    a_make(c, &k, r, nat, flags)
}

/// `f(x)` linearised about `x`'s centre: `f` over an interval, `df` its
/// derivative over an interval. The derivative is enclosed over the hull
/// of `x`'s range and its centre; where `f` or `df` is no value there the
/// image over the range enters whole, and where that is no value either
/// the reading declines with `why`.
fn a_unary(
    x: &Aff,
    f: &dyn Fn(Interval) -> Interval,
    df: &dyn Fn(Interval) -> Interval,
    why: &str,
) -> Result<Aff, String> {
    let fx = f(x.v);
    if !fx.is_certified() {
        return Err(why.to_owned());
    }
    let around = hull2(x.v, a_iv(x.c));
    let (f0, d) = (f(a_iv(x.c)), df(around));
    if !(f(around).is_certified() && d.is_certified() && f0.is_certified()) {
        return a_fresh(fx, x.k.len(), x.flags | F_KINK);
    }
    let alpha = a_iv(a_mid(d).0);
    let e = (d - alpha) * (around - a_iv(x.c));
    a_lin(&[(alpha, x)], f0 - alpha * a_iv(x.c) + e, fx, x.flags)
}

/// `(a + b)/2 + t·(a − b)/2`, `t` in `[t_lo, t_hi]` within `[-1, 1]`.
fn a_between(a: &Aff, b: &Aff, t: (f64, f64), nat: Interval, flags: u8) -> Result<Aff, String> {
    let d = a_lin(
        &[(a_iv(1.0), a), (a_iv(-1.0), b)],
        Interval::zero(),
        a.v - b.v,
        0,
    )?;
    let half = a_iv(0.5);
    let spread = Interval::from_bounds(t.0, t.1) * Interval::from_bounds(0.0, a_mag(d.v)) * half;
    let both = Interval::from_bounds(-1.0, 1.0) * a_iv(a_mag(d.v)) * half;
    let add = if t.0 >= 0.0 || t.1 <= 0.0 {
        spread
    } else {
        both
    };
    a_lin(&[(half, a), (half, b)], add, nat, a.flags | b.flags | flags)
}

#[allow(clippy::too_many_lines)]
fn affine(sess: &Session, node: SymId, boxes: &[(u128, (f64, f64))]) -> Result<Aff, String> {
    use crate::real::{Bounds, Real as R};
    let np = boxes.len();
    M22_MEMO.with(|memo| {
        let mut memo = memo.borrow_mut();
        let mut stack = vec![(node, false)];
        while let Some((id, expanded)) = stack.pop() {
            if memo.contains_key(&id.bits()) {
                continue;
            }
            let Some(n) = sess.node_of(id) else {
                memo.insert(id.bits(), Err("unknown-node".into()));
                continue;
            };
            if !expanded {
                stack.push((id, true));
                stack.extend(n.kids().iter().map(|k| (*k, false)));
                continue;
            }
            let kid = |i: usize| -> Result<Aff, String> {
                memo.get(&n.kids[i].bits())
                    .cloned()
                    .unwrap_or_else(|| Err("missing-kid".into()))
            };
            let value = || VALUES.with(|t| t.borrow().get(&id.bits()).copied());
            let from_value = |flag: u8, why: &str| match value() {
                Some((lo, hi)) => a_fresh(Interval::from_bounds(lo, hi), np, flag),
                None => Err(why.to_owned()),
            };
            let out: Result<Aff, String> = (|| match n.op {
                SymOp::Param => {
                    let indet = super::indet_param(n.payload);
                    match boxes.iter().position(|(k, _)| *k == indet) {
                        Some(i) => {
                            let (lo, hi) = boxes[i].1;
                            let x = Interval::from_bounds(lo, hi);
                            let mut k = vec![Interval::zero(); np];
                            k[i] = (a_iv(hi) - a_iv(lo)) * a_iv(0.5);
                            let c = (a_iv(hi) + a_iv(lo)) * a_iv(0.5);
                            a_make(c, &k, Interval::zero(), x, 0)
                        }
                        None => match sess.params.get(&indet) {
                            Some(&(lo, hi)) => a_fresh(Interval::from_bounds(lo, hi), np, 0),
                            None => Err("param-without-bracket".into()),
                        },
                    }
                }
                SymOp::Lit => a_fresh(a_iv(f64::from_bits(n.payload)), np, 0),
                SymOp::Pi => a_fresh(<Interval as R>::pi(), np, 0),
                SymOp::Free => from_value(F_FREE, "free-without-value"),
                SymOp::Opaque => from_value(F_OPAQUE, "opaque-without-value"),
                SymOp::Floor | SymOp::Copysign => from_value(F_OPAQUE, "op-without-value"),
                SymOp::Add | SymOp::Sub => {
                    let (a, b) = (kid(0)?, kid(1)?);
                    let s = if n.op == SymOp::Add { 1.0 } else { -1.0 };
                    a_lin(
                        &[(a_iv(1.0), &a), (a_iv(s), &b)],
                        Interval::zero(),
                        a.v + a_iv(s) * b.v,
                        a.flags | b.flags,
                    )
                }
                SymOp::Neg => {
                    let a = kid(0)?;
                    a_lin(&[(a_iv(-1.0), &a)], Interval::zero(), -a.v, a.flags)
                }
                SymOp::Mul => {
                    let (a, b) = (kid(0)?, kid(1)?);
                    let rad = |x: &Aff| {
                        let mut s = a_iv(x.r);
                        for q in &x.k {
                            s = s + a_iv(q.abs());
                        }
                        a_iv(s.hi())
                    };
                    let cross = Interval::from_bounds(-1.0, 1.0) * rad(&a) * rad(&b);
                    let (ac, bc) = (a_iv(a.c), a_iv(b.c));
                    // a·b = ac·bc + ac·(b − bc) + bc·(a − ac) + (a − ac)(b − bc)
                    a_lin(
                        &[(bc, &a), (ac, &b)],
                        cross - ac * bc,
                        a.v * b.v,
                        a.flags | b.flags,
                    )
                }
                SymOp::Inv => {
                    let a = kid(0)?;
                    if a.v.lo() <= 0.0 && a.v.hi() >= 0.0 {
                        return Err("domain:quotient-over-0".into());
                    }
                    let one = a_iv(1.0);
                    a_unary(
                        &a,
                        &|x| one / x,
                        &|x| -(one / (x * x)),
                        "domain:quotient-over-0",
                    )
                }
                SymOp::Powi => {
                    let a = kid(0)?;
                    let e = n.payload as u32 as i32;
                    if e == 0 {
                        return a_fresh(a_iv(1.0), np, a.flags);
                    }
                    a_unary(
                        &a,
                        &|x| R::powi(x, e),
                        &|x| a_iv(f64::from(e)) * R::powi(x, e - 1),
                        "domain:powi",
                    )
                }
                SymOp::Sqrt => {
                    let a = kid(0)?;
                    if a.v.hi() < 0.0 {
                        return Err("domain:sqrt-below-0".into());
                    }
                    if a.v.lo() <= 0.0 || a.c <= 0.0 {
                        // the root's slope is unbounded at zero: its image enters whole
                        let x = Interval::from_bounds(a.v.lo().max(0.0), a.v.hi());
                        return a_fresh(R::sqrt(x), np, a.flags | F_KINK);
                    }
                    a_unary(
                        &a,
                        &|x| R::sqrt(x),
                        &|x| a_iv(1.0) / (a_iv(2.0) * R::sqrt(x)),
                        "domain:sqrt",
                    )
                }
                SymOp::Abs => {
                    let a = kid(0)?;
                    if a.v.lo() >= 0.0 {
                        Ok(a)
                    } else if a.v.hi() <= 0.0 {
                        a_lin(&[(a_iv(-1.0), &a)], Interval::zero(), -a.v, a.flags)
                    } else {
                        let neg = a_lin(&[(a_iv(-1.0), &a)], Interval::zero(), -a.v, a.flags)?;
                        // |x| = max(x, −x): the half-sum is 0, the half-difference |x|
                        a_between(&a, &neg, (0.0, 1.0), R::abs(a.v), F_KINK)
                    }
                }
                SymOp::Sin => {
                    let a = kid(0)?;
                    a_unary(&a, &|x| R::sin_cos(x).0, &|x| R::sin_cos(x).1, "domain:sin")
                }
                SymOp::Cos => {
                    let a = kid(0)?;
                    a_unary(
                        &a,
                        &|x| R::sin_cos(x).1,
                        &|x| -R::sin_cos(x).0,
                        "domain:cos",
                    )
                }
                SymOp::Tan => {
                    let a = kid(0)?;
                    a_unary(
                        &a,
                        &|x| R::tan(x),
                        &|x| a_iv(1.0) + R::tan(x) * R::tan(x),
                        "domain:tan-over-pole",
                    )
                }
                SymOp::Atan => {
                    let a = kid(0)?;
                    a_unary(
                        &a,
                        &|x| R::atan(x),
                        &|x| a_iv(1.0) / (a_iv(1.0) + x * x),
                        "domain:atan",
                    )
                }
                SymOp::Asin => {
                    let a = kid(0)?;
                    a_unary(
                        &a,
                        &|x| R::asin(x),
                        &|x| a_iv(1.0) / R::sqrt(a_iv(1.0) - x * x),
                        "domain:asin-past-1",
                    )
                }
                SymOp::Acos => {
                    let a = kid(0)?;
                    a_unary(
                        &a,
                        &|x| R::acos(x),
                        &|x| -(a_iv(1.0) / R::sqrt(a_iv(1.0) - x * x)),
                        "domain:acos-past-1",
                    )
                }
                SymOp::LessSin => {
                    let a = kid(0)?;
                    a_unary(
                        &a,
                        &|x| R::less_sin(x),
                        &|x| a_iv(1.0) - R::sin_cos(x).1,
                        "domain:less-sin",
                    )
                }
                SymOp::Atan2 => {
                    let (y, x) = (kid(0)?, kid(1)?);
                    let image = R::atan2(y.v, x.v);
                    if !image.is_certified() {
                        return Err("domain:atan2-over-its-cut".into());
                    }
                    let (yr, xr) = (hull2(y.v, a_iv(y.c)), hull2(x.v, a_iv(x.c)));
                    let den = xr * xr + yr * yr;
                    let f0 = R::atan2(a_iv(y.c), a_iv(x.c));
                    if (xr.lo() <= 0.0 && yr.lo() <= 0.0 && yr.hi() >= 0.0)
                        || den.lo() <= 0.0
                        || !f0.is_certified()
                    {
                        return a_fresh(image, np, y.flags | x.flags | F_KINK);
                    }
                    let (dy, dx) = (xr / den, -(yr / den));
                    let (ay, ax) = (a_iv(a_mid(dy).0), a_iv(a_mid(dx).0));
                    let e = (dy - ay) * (yr - a_iv(y.c)) + (dx - ax) * (xr - a_iv(x.c));
                    a_lin(
                        &[(ay, &y), (ax, &x)],
                        f0 - ay * a_iv(y.c) - ax * a_iv(x.c) + e,
                        image,
                        y.flags | x.flags,
                    )
                }
                SymOp::Min | SymOp::Max => {
                    let (a, b) = (kid(0)?, kid(1)?);
                    let min = n.op == SymOp::Min;
                    if a.v.hi() <= b.v.lo() {
                        Ok(if min { a } else { b })
                    } else if b.v.hi() <= a.v.lo() {
                        Ok(if min { b } else { a })
                    } else {
                        // (a + b)/2 ∓ |a − b|/2
                        let nat = if min {
                            R::min(a.v, b.v)
                        } else {
                            R::max(a.v, b.v)
                        };
                        let hi = if a.v.hi() >= b.v.hi() {
                            (&a, &b)
                        } else {
                            (&b, &a)
                        };
                        let _ = hi;
                        let d = a_lin(
                            &[(a_iv(1.0), &a), (a_iv(-1.0), &b)],
                            Interval::zero(),
                            a.v - b.v,
                            0,
                        )?;
                        let s = Interval::from_bounds(0.0, a_mag(d.v)) * a_iv(0.5);
                        let half = a_iv(0.5);
                        a_lin(
                            &[(half, &a), (half, &b)],
                            if min { -s } else { s },
                            nat,
                            a.flags | b.flags | F_KINK,
                        )
                    }
                }
                SymOp::Hull => {
                    let (a, b) = (kid(0)?, kid(1)?);
                    a_between(&a, &b, (-1.0, 1.0), hull2(a.v, b.v), F_HULL)
                }
                SymOp::Select => {
                    let c = kid(0)?;
                    if c.v.hi() <= 0.0 {
                        kid(1)
                    } else if c.v.lo() > 0.0 {
                        kid(2)
                    } else {
                        let (a, b) = (kid(1)?, kid(2)?);
                        a_between(&a, &b, (-1.0, 1.0), hull2(a.v, b.v), F_SELECT)
                    }
                }
            })();
            memo.insert(id.bits(), out);
        }
        memo.get(&node.bits())
            .cloned()
            .unwrap_or_else(|| Err("no-node".into()))
    })
}

/// The affine reading of `node` over the session's moving brackets:
/// its class against `enc` and `band`, its bounds, its cost, its flags.
fn m22_read(sess: &Session, node: SymId, enc: (f64, f64), band: Band) -> (Read, u128, u8) {
    let boxes = moving(sess);
    let before = M22_MEMO.with(|m| m.borrow().len());
    let t0 = std::time::Instant::now();
    let a = affine(sess, node, &boxes);
    let ns = t0.elapsed().as_nanos();
    let flags = a.as_ref().map_or(0, |x| x.flags);
    let read = classify(a.map(|x| x.v), enc, band);
    if m28::leaf_on() {
        let misses = M22_MEMO.with(|m| m.borrow().len()) - before;
        m28::read(sess, node, ns, misses as u64, &read.class);
        m28::KIND.with(|k| k.set(b'U'));
    }
    (read, ns, flags)
}

// ---------------------------------------------------------------------
// PROBE (M28): the cost of a read against the size of what it reads.
// `BOXFINISH_M28=<file>`: one `R28` line per first-order read (its time,
// the memo entries it computed, and — outside the timer — the reach,
// depth and distinct parameters of the graph under it), one `L28` line
// per leaf (session sizes, reads, the reading's time, rss).
// `BOXFINISH_M28_ALL=1`: the reading is also taken (observe only) at
// every decide the value settles, so its cost at EVERY read is timed.
// ---------------------------------------------------------------------

pub mod m28 {
    use super::{SESSION, Session, SymId, SymOp};
    use std::cell::{Cell, RefCell};
    use std::collections::{HashMap, HashSet};
    use std::io::Write;
    use std::sync::{Mutex, OnceLock};

    fn sink() -> Option<&'static Mutex<std::io::BufWriter<std::fs::File>>> {
        static SINK: OnceLock<Option<Mutex<std::io::BufWriter<std::fs::File>>>> = OnceLock::new();
        SINK.get_or_init(|| {
            std::env::var("BOXFINISH_M28").ok().map(|p| {
                Mutex::new(std::io::BufWriter::new(
                    std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(p)
                        .expect("the M28 sink opens"),
                ))
            })
        })
        .as_ref()
    }

    #[must_use]
    pub fn on() -> bool {
        sink().is_some() && !lean()
    }

    /// `BOXFINISH_M28_LEAN=1`: the leaf line alone (timing runs).
    fn lean() -> bool {
        static ON: OnceLock<bool> = OnceLock::new();
        *ON.get_or_init(|| std::env::var_os("BOXFINISH_M28_LEAN").is_some())
    }

    /// The leaf line is written (lean or full).
    #[must_use]
    pub fn leaf_on() -> bool {
        sink().is_some()
    }

    #[must_use]
    pub fn all() -> bool {
        static ON: OnceLock<bool> = OnceLock::new();
        *ON.get_or_init(|| std::env::var_os("BOXFINISH_M28_ALL").is_some())
    }

    pub fn flush() {
        if let Some(f) = sink() {
            let _ = f.lock().unwrap().flush();
        }
    }

    thread_local! {
        /// The kind of read in flight: `U` undecided, `I` invalid, `F` asked first, `A` all.
        pub(in crate::sym) static KIND: Cell<u8> = const { Cell::new(b'U') };
        /// Per leaf: reads, the reading's ns, memo misses, reach summed.
        static LEAF: Cell<(u64, u128, u64, u64)> = const { Cell::new((0, 0, 0, 0)) };
        /// Per leaf: by root node, how often it was read (repeat reads).
        static ROOTS: RefCell<HashMap<u128, u32>> = RefCell::new(HashMap::new());
        /// Per leaf: the union of nodes reached by all reads.
        static UNION: RefCell<HashSet<u128>> = RefCell::new(HashSet::new());
        /// Per leaf: kinds of op minted in this session at sites that read validity / arms.
        static ALLNS: Cell<(u64, u128)> = const { Cell::new((0, 0)) };
        /// Per leaf: domain-op evaluations (total, argument not settled by
        /// the interval) and arm choices (total, not settled).
        static OPS: Cell<(u64, u64, u64, u64)> = const { Cell::new((0, 0, 0, 0)) };
        /// Per leaf, by op: evaluations and those the interval leaves open.
        static BYOP: RefCell<HashMap<String, (u64, u64)>> = RefCell::new(HashMap::new());
    }

    /// An op evaluated at the lane scalar: does its interval settle the
    /// argument's domain (validity) or the arm it takes (arm choice)?
    pub(in crate::sym) fn mint<T: 'static>(op: SymOp, a: &T, b: Option<&T>) {
        use crate::interval::Interval;
        use crate::real::Bounds;
        let iv = |x: &T| (x as &dyn std::any::Any).downcast_ref::<Interval>().map(|v| (v.lo(), v.hi()));
        let Some((lo, hi)) = iv(a) else { return };
        let other = b.and_then(iv);
        let (dom, arm, settled) = match op {
            SymOp::Sqrt => (true, false, lo >= 0.0),
            SymOp::Inv => (true, false, lo > 0.0 || hi < 0.0),
            SymOp::Asin | SymOp::Acos => (true, false, lo >= -1.0 && hi <= 1.0),
            SymOp::Atan2 => (true, false, other.is_some_and(|(l2, h2)| l2 > 0.0 || h2 < 0.0) || lo > 0.0 || hi < 0.0),
            SymOp::Abs | SymOp::Copysign => (false, true, lo >= 0.0 || hi <= 0.0),
            SymOp::Select => (false, true, hi <= 0.0 || lo > 0.0),
            SymOp::Min | SymOp::Max => (
                false,
                true,
                other.is_some_and(|(l2, h2)| hi <= l2 || h2 <= lo),
            ),
            _ => return,
        };
        BYOP.with(|m| {
            let mut m = m.borrow_mut();
            let e = m.entry(format!("{op:?}")).or_insert((0, 0));
            e.0 += 1;
            e.1 += u64::from(!settled);
        });
        OPS.with(|c| {
            let (dt, du, at, au) = c.get();
            c.set(if dom {
                (dt + 1, du + u64::from(!settled), at, au)
            } else if arm {
                (dt, du, at + 1, au + u64::from(!settled))
            } else {
                (dt, du, at, au)
            });
        });
    }

    /// Reach, longest path and distinct parameters under `node`.
    fn shape(sess: &Session, node: SymId) -> (u64, u32, u32, HashMap<&'static str, u32>, Vec<u128>) {
        let mut depth: HashMap<u128, u32> = HashMap::new();
        let mut params: HashSet<u64> = HashSet::new();
        let mut ops: HashMap<&'static str, u32> = HashMap::new();
        let mut stack = vec![(node, false)];
        let mut reached = Vec::new();
        while let Some((id, expanded)) = stack.pop() {
            if !expanded && depth.contains_key(&id.bits()) {
                continue;
            }
            let Some(n) = sess.node_of(id) else {
                depth.insert(id.bits(), 0);
                continue;
            };
            if !expanded {
                depth.insert(id.bits(), u32::MAX); // in progress
                stack.push((id, true));
                stack.extend(n.kids().iter().map(|k| (*k, false)));
                continue;
            }
            let d = 1 + n
                .kids()
                .iter()
                .map(|k| depth.get(&k.bits()).copied().filter(|x| *x != u32::MAX).unwrap_or(0))
                .max()
                .unwrap_or(0);
            depth.insert(id.bits(), d);
            reached.push(id.bits());
            if n.op == SymOp::Param {
                params.insert(n.payload);
            }
            let tag = match n.op {
                SymOp::Sqrt | SymOp::Inv | SymOp::Asin | SymOp::Acos | SymOp::Atan2 => "dom",
                SymOp::Min | SymOp::Max | SymOp::Select | SymOp::Abs | SymOp::Copysign => "arm",
                SymOp::Hull => "hull",
                SymOp::Opaque | SymOp::Free | SymOp::Floor => "opq",
                _ => "",
            };
            if !tag.is_empty() {
                *ops.entry(tag).or_insert(0) += 1;
            }
        }
        let reach = reached.len() as u64;
        let d = depth.get(&node.bits()).copied().unwrap_or(0);
        (reach, d, params.len() as u32, ops, reached)
    }

    /// One read's record (`ns` the reading's time, `misses` the memo
    /// entries it computed).
    pub(in crate::sym) fn read(sess: &Session, node: SymId, ns: u128, misses: u64, class: &str) {
        let Some(f) = sink() else { return };
        if lean() {
            LEAF.with(|c| {
                let (n, t, m, r) = c.get();
                c.set((n + 1, t + ns, m + misses, r));
            });
            return;
        }
        let (reach, depth, params, ops, reached) = shape(sess, node);
        LEAF.with(|c| {
            let (n, t, m, r) = c.get();
            c.set((n + 1, t + ns, m + misses, r + reach));
        });
        let repeat = ROOTS.with(|r| {
            let mut r = r.borrow_mut();
            let k = r.entry(node.bits()).or_insert(0);
            *k += 1;
            *k
        });
        UNION.with(|u| u.borrow_mut().extend(reached));
        let ops: String = {
            let mut v: Vec<_> = ops.into_iter().collect();
            v.sort();
            v.iter().map(|(k, n)| format!("{k}={n}")).collect::<Vec<_>>().join(",")
        };
        let kind = KIND.with(Cell::get) as char;
        let _ = writeln!(
            f.lock().unwrap(),
            "R28\t{}\t{}\t{}\t{kind}\t{ns}\t{misses}\t{reach}\t{depth}\t{params}\t{repeat}\t{class}\t{ops}\t{:032x}",
            super::CONTEXT.with(|c| c.borrow().clone()),
            crate::k_stats::current_predicate(),
            super::NODE.with(|c| c.borrow().clone()),
            node.bits()
        );
    }

    /// `BOXFINISH_M28_SEL=1`: every Select whose condition the interval
    /// leaves open has the condition read from its expression (observe only).
    #[must_use]
    pub fn sel() -> bool {
        static ON: OnceLock<bool> = OnceLock::new();
        *ON.get_or_init(|| std::env::var_os("BOXFINISH_M28_SEL").is_some())
    }

    thread_local! {
        /// Per leaf: open selects read, their ns, misses, decided by the reading.
        static SEL: Cell<(u64, u128, u64, u64)> = const { Cell::new((0, 0, 0, 0)) };
    }

    pub(in crate::sym) fn select_read<T: 'static>(cond: SymId, value: &T) {
        use crate::interval::Interval;
        use crate::real::Bounds;
        let Some(v) = (value as &dyn std::any::Any).downcast_ref::<Interval>() else { return };
        if v.hi() <= 0.0 || v.lo() > 0.0 {
            return;
        }
        SESSION.with(|s| {
            let mut slot = s.borrow_mut();
            let Some(sess) = slot.as_mut() else { return };
            let boxes = super::moving(sess);
            if boxes.is_empty() {
                return;
            }
            super::memo_guard(&boxes);
            let before = super::M22_MEMO.with(|m| m.borrow().len());
            let t0 = std::time::Instant::now();
            let a = super::affine(sess, cond, &boxes);
            let ns = t0.elapsed().as_nanos();
            let misses = (super::M22_MEMO.with(|m| m.borrow().len()) - before) as u64;
            let decided = a.as_ref().is_ok_and(|a| a.v.hi() <= 0.0 || a.v.lo() > 0.0);
            SEL.with(|c| {
                let (n, t, m, d) = c.get();
                c.set((n + 1, t + ns, m + misses, d + u64::from(decided)));
            });
        });
    }

    /// The reading taken at a decide the value settled (observe only).
    pub(in crate::sym) fn every(node: SymId) {
        if !all() {
            return;
        }
        SESSION.with(|s| {
            let mut slot = s.borrow_mut();
            let Some(sess) = slot.as_mut() else { return };
            let boxes = super::moving(sess);
            if boxes.is_empty() {
                return;
            }
            super::memo_guard(&boxes);
            let t0 = std::time::Instant::now();
            let _ = super::affine(sess, node, &boxes);
            let ns = t0.elapsed().as_nanos();
            ALLNS.with(|c| {
                let (n, t) = c.get();
                c.set((n + 1, t + ns));
            });
        });
    }

    thread_local! {
        static SNAP: Cell<(usize, usize, usize, usize, usize)> = const { Cell::new((0, 0, 0, 0, 0)) };
    }

    /// Session sizes, taken inside the leaf's session (its last replay).
    pub fn snapshot() {
        if sink().is_none() {
            return;
        }
        let s = SESSION.with(|s| {
            s.borrow().as_ref().map_or((0, 0, 0, 0, 0), |sess| {
                (
                    sess.nodes.len(),
                    sess.nodes.capacity(),
                    sess.forms.len(),
                    sess.forms_early.len(),
                    sess.atoms.len(),
                )
            })
        });
        SNAP.with(|c| c.set(s));
    }

    /// The per-leaf line; resets the per-leaf tallies.
    pub fn leaf(label: &str, dt_ms: f64, verdict: &str) {
        let (n, t, m, r) = LEAF.with(|c| c.replace((0, 0, 0, 0)));
        let (an, at) = ALLNS.with(|c| c.replace((0, 0)));
        let (dt, du, art, aru) = OPS.with(|c| c.replace((0, 0, 0, 0)));
        let (sn, st, sm, sd) = SEL.with(|c| c.replace((0, 0, 0, 0)));
        let byop = BYOP.with(|m| std::mem::take(&mut *m.borrow_mut()));
        let byop: String = {
            let mut v: Vec<_> = byop.into_iter().collect();
            v.sort();
            v.iter().map(|(k, (a, b))| format!("{k}:{a}/{b}")).collect::<Vec<_>>().join(",")
        };
        let roots = ROOTS.with(|x| std::mem::take(&mut *x.borrow_mut()));
        let union = UNION.with(|x| std::mem::take(&mut *x.borrow_mut())).len();
        let memo = super::M22_MEMO.with(|x| x.borrow().len());
        let Some(f) = sink() else { return };
        let (nodes, cap, forms, early, atoms) = SNAP.with(|c| c.replace((0, 0, 0, 0, 0)));
        let _ = writeln!(
            f.lock().unwrap(),
            "L28\t{label}\t{dt_ms:.3}\t{verdict}\treads={n}\tread_ns={t}\tmisses={m}\treach_sum={r}\tdistinct_roots={}\tunion={union}\tmemo={memo}\tall_reads={an}\tall_ns={at}\tsel_reads={sn}\tsel_ns={st}\tsel_misses={sm}\tsel_decided={sd}\tdom={dt}\tdom_open={du}\tarm={art}\tarm_open={aru}\tnodes={nodes}\tcap={cap}\tforms={forms}\tearly={early}\tatoms={atoms}\tnode_bytes={}\trss_kb={}\tbyop={byop}",
            roots.len(),
            std::mem::size_of::<(SymId, super::super::SymNode)>(),
            crate::k_stats::probe_tally::rss_kb(),
        );
    }

}
