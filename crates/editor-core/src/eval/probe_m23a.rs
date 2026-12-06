//! PROBE M23a (boxfinish/probe-3, never merged): at every node where the
//! record built a value and the dual run built a body, run the structural
//! half of tier 3 on the DUAL body and on the record's body, and compare
//! the combinatorial structure. Env-gated on `PROBE_M23A_LOG` (a file to
//! append TSV lines to).

use std::collections::BTreeMap;
use std::io::Write;

use geom_core::lift::{Bracket, Lift};

use geom_core::Tol;

use super::{Evaluation, Framed, NodeResult, ValuePayload, BooleanValue, SplitSide, EvalScalar};

fn kinds(r: &Result<(), Vec<topo::ValidationError>>) -> String {
    match r {
        Ok(()) => "OK".into(),
        Err(es) => {
            let mut v: Vec<String> = es
                .iter()
                .map(|e| {
                    let s = format!("{e:?}");
                    s.split(|c: char| c == ' ' || c == '{' || c == '(')
                        .next()
                        .unwrap_or("")
                        .to_string()
                })
                .collect();
            v.sort();
            v.join(",")
        }
    }
}

fn full(r: &Result<(), Vec<topo::ValidationError>>) -> String {
    match r {
        Ok(()) => "OK".into(),
        Err(es) => format!("{es:?}").replace(['\t', '\n'], " "),
    }
}

fn structure<T: topo::AtRestPolicy + geom_core::Decide>(b: &topo::Body<T>) -> (String, String) {
    let counts = format!(
        "s{}/sh{}/f{}/l{}/he{}/e{}/v{}",
        b.solids().count(),
        b.shells().count(),
        b.faces().count(),
        b.loops().count(),
        b.half_edges().count(),
        b.edges().count(),
        b.vertices().count()
    );
    let mut assign: Vec<String> = b
        .edges()
        .map(|(k, e)| format!("{k:?}>{:?}", e.curve))
        .chain(b.faces().map(|(k, f)| format!("{k:?}>{:?}{}", f.surface, f.sense)))
        .collect();
    assign.sort();
    (counts, assign.join(" "))
}


/// Every arena, key -> content: topology entities by their Debug (keys
/// only, so it is the incidence); points, carriers (+ params) and the
/// faces' surfaces through `Bracket` (a dual's value channel, an f64's
/// point interval), so equal strings are equal value bits.
fn deep<T: EvalScalar>(b: &topo::Body<T>) -> BTreeMap<&'static str, BTreeMap<String, String>> {
    let mut m: BTreeMap<&'static str, BTreeMap<String, String>> = BTreeMap::new();
    let br = |x: T| Bracket.of(x);
    m.insert("solids", b.solids().map(|(k, e)| (format!("{k:?}"), format!("{e:?}"))).collect());
    m.insert("shells", b.shells().map(|(k, e)| (format!("{k:?}"), format!("{e:?}"))).collect());
    m.insert("faces", b.faces().map(|(k, e)| (format!("{k:?}"), format!("{e:?}"))).collect());
    m.insert("loops", b.loops().map(|(k, e)| (format!("{k:?}"), format!("{e:?}"))).collect());
    m.insert("half_edges", b.half_edges().map(|(k, e)| (format!("{k:?}"), format!("{e:?}"))).collect());
    m.insert("edges", b.edges().map(|(k, e)| (format!("{k:?}"), format!("{e:?}"))).collect());
    m.insert("vertices", b.vertices().map(|(k, e)| (format!("{k:?}"), format!("{e:?}"))).collect());
    m.insert(
        "points",
        b.points()
            .map(|(k, p)| (format!("{k:?}"), format!("{:?}", (br(p.x), br(p.y), br(p.z)))))
            .collect(),
    );
    m.insert(
        "curves",
        b.curves()
            .map(|(k, c)| {
                let v = match c.certified() {
                    Some(ec) => {
                        let (t0, t1) = ec.params();
                        format!("{:?} [{:?},{:?}]", ec.carrier().map_scalar(Bracket), br(t0), br(t1))
                    }
                    None => "scaffold".to_string(),
                };
                (format!("{k:?}"), v)
            })
            .collect(),
    );
    m.insert(
        "surfaces",
        b.faces()
            .map(|(_, f)| {
                let v = match b.get_surface(f.surface) {
                    Ok(s) => format!("{:?}", s.map_scalar(Bracket)),
                    Err(e) => format!("miss {e:?}"),
                };
                (format!("{:?}", f.surface), v)
            })
            .collect(),
    );
    m
}

fn deep_diff<T: EvalScalar, B: EvalScalar>(d: &topo::Body<T>, r: &topo::Body<B>) -> String {
    let (dm, rm) = (deep(d), deep(r));
    let mut out = Vec::new();
    for (arena, da) in &dm {
        let ra = &rm[arena];
        let dk: Vec<_> = da.keys().collect();
        let rk: Vec<_> = ra.keys().collect();
        if dk != rk {
            out.push(format!("{arena}:KEYS({} vs {})", dk.len(), rk.len()));
            continue;
        }
        let bad: Vec<_> = da.iter().filter(|(k, v)| ra[*k] != **v).map(|(k, _)| k.clone()).collect();
        if !bad.is_empty() {
            out.push(format!("{arena}:CONTENT{{{}}}:{}", bad.len(), bad[0]));
        }
    }
    if out.is_empty() { "DEEP_EQ".into() } else { format!("DEEP_DIFF {}", out.join(";")) }
}

fn bodies<T: topo::AtRestPolicy + geom_core::Decide>(
    r: &NodeResult<T>,
) -> Vec<(String, Option<&Framed<T>>)> {
    match r {
        NodeResult::Ok(v) => match &v.payload {
            ValuePayload::Body(b) => vec![("body".into(), Some(b))],
            ValuePayload::Boolean(BooleanValue::Body { body, .. }) => {
                vec![("boolean".into(), Some(body))]
            }
            ValuePayload::Boolean(BooleanValue::Empty) => vec![("boolean".into(), None)],
            ValuePayload::Split { above, below } => {
                fn side<T: topo::AtRestPolicy + geom_core::Decide>(s: &SplitSide<T>) -> Option<&Framed<T>> {
                    match s {
                        SplitSide::Body(b) => Some(b),
                        SplitSide::Empty => None,
                    }
                }
                vec![("above".into(), side(above)), ("below".into(), side(below))]
            }
            _ => vec![],
        },
        NodeResult::Members(fam) => (0u8..8)
            .map_while(|port| fam.bodies(port).ok().map(|fb| (port, fb)))
            .flat_map(|(port, fb)| {
                fb.bodies()
                    .enumerate()
                    .map(move |(i, b)| (format!("p{port}m{i}"), b))
            })
            .collect(),
        NodeResult::Failed(_) | NodeResult::Poisoned { .. } => vec![],
    }
}

fn test_name() -> String {
    std::env::var("NEXTEST_TEST_NAME")
        .ok()
        .or_else(|| std::thread::current().name().map(str::to_string))
        .unwrap_or_else(|| "?".into())
}

fn compare<T: EvalScalar, B: EvalScalar>(
    out: &mut Vec<String>,
    doc: &str,
    place: &str,
    slot: &str,
    dual: &Framed<T>,
    rec: &Framed<B>,
    tol: Tol,
) {
    let d = topo::validate_geometric_structural(dual.body(), tol);
    let r = topo::validate_geometric_structural(rec.body(), tol);
    let (dc, da) = structure(dual.body());
    let (rc, ra) = structure(rec.body());
    let eq = if dc != rc {
        "COUNTS_DIFFER"
    } else if da != ra {
        "ASSIGN_DIFFER"
    } else {
        "EQ"
    };
    let deepd = deep_diff(dual.body(), rec.body());
    out.push(format!(
        "M23A\t{}\t{doc}\t{place}\t{slot}\tdual={}\trecord={}\t{eq}\t{deepd}\tdual_counts={dc}\trecord_counts={rc}\tdual_full={}\trecord_full={}",
        test_name(),
        kinds(&d),
        kinds(&r),
        full(&d),
        full(&r),
    ));
}

pub(crate) fn check<T: EvalScalar, B: EvalScalar>(
    doc: &crate::doc::Doc<crate::program::ProfileProgram>,
    ev: &Evaluation<T>,
    record: &Evaluation<B>,
    tol: Tol,
    opts: &super::EvalOptions,
) {
    #[cfg(feature = "probe")]
    q6_document(doc, opts, tol);
    #[cfg(not(feature = "probe"))]
    let _ = opts;
    let Ok(path) = std::env::var("PROBE_M23A_LOG") else {
        return;
    };
    let docs = format!("{:?}", doc.id());
    let mut out = Vec::new();
    out.push(format!(
        "M23A_EVAL\t{}\t{docs}\tnodes={}\trecord_nodes={}\tparts={}",
        test_name(),
        ev.nodes.len(),
        record.nodes.len(),
        ev.parts.probe_bodies().len()
    ));
    for (id, res) in &ev.nodes {
        let Some(rres) = record.nodes.get(id) else {
            out.push(format!("M23A_NOREC\t{}\t{docs}\t{id:?}", test_name()));
            continue;
        };
        {
            let kind = doc
                .node(*id)
                .map(|n| format!("{n:?}").split(|c: char| c == ' ' || c == '{' || c == '(').next().unwrap_or("").to_string())
                .unwrap_or_default();
            if matches!(res, NodeResult::Ok(_) | NodeResult::Members(_)) {
                q1_node(&mut out, &docs, &format!("{id:?}"), &kind, res, rres);
            }
        }
        let db = bodies(res);
        let rb = bodies(rres);
        if db.is_empty() && !rb.is_empty() {
            out.push(format!(
                "M23A_DUAL_NOBODY\t{}\t{docs}\t{id:?}\t{}",
                test_name(),
                match res {
                    NodeResult::Failed(e) => format!("{e:?}").replace(['\t', '\n'], " "),
                    NodeResult::Poisoned { through } => format!("poisoned {through:?}"),
                    _ => "other".into(),
                }
            ));
        }
        for ((slot, d), (_, r)) in db.iter().zip(rb.iter()) {
            match (d, r) {
                (Some(d), Some(r)) => {
                    compare(&mut out, &docs, &format!("{id:?}"), slot, d, r, tol);
                }
                (None, None) => {}
                _ => out.push(format!(
                    "M23A_EMPTY_MISMATCH\t{}\t{docs}\t{id:?}\t{slot}",
                    test_name()
                )),
            }
        }
    }
    let rparts = record.parts.probe_bodies();
    for (k, d) in ev.parts.probe_bodies() {
        if let Some((_, r)) = rparts.iter().find(|(rk, _)| *rk == k) {
            compare(&mut out, &docs, &format!("part:{k}"), "product", d, r, tol);
        } else {
            out.push(format!("M23A_PART_NOREC\t{}\t{docs}\t{k}", test_name()));
        }
    }
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("probe log");
    let mut s = out.join("\n");
    s.push('\n');
    f.write_all(s.as_bytes()).expect("probe write");
}

/// A part's inner run bound to a record: the record's inner bodies are
/// not held (only its refusals), so the dual bodies are checked alone.
pub(crate) fn check_alone<T: EvalScalar>(
    doc: &crate::doc::Doc<crate::program::ProfileProgram>,
    ev: &Evaluation<T>,
    tol: Tol,
) {
    let Ok(path) = std::env::var("PROBE_M23A_LOG") else {
        return;
    };
    let docs = format!("{:?}", doc.id());
    let mut out = vec![format!("M23A_PART_EVAL\t{}\t{docs}\tnodes={}", test_name(), ev.nodes.len())];
    for (id, res) in &ev.nodes {
        for (slot, d) in bodies(res) {
            if let Some(d) = d {
                let r = topo::validate_geometric_structural(d.body(), tol);
                let (dc, _) = structure(d.body());
                out.push(format!(
                    "M23A_INNER\t{}\t{docs}\t{id:?}\t{slot}\tdual={}\tdual_counts={dc}\tdual_full={}",
                    test_name(),
                    kinds(&r),
                    full(&r)
                ));
            }
        }
    }
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).expect("probe log");
    let mut s = out.join("\n");
    s.push('\n');
    f.write_all(s.as_bytes()).expect("probe write");
}

// ---------------------------------------------------------------------
// PROBE M27 Q6: operation counts per step at the recording scalar.
// ---------------------------------------------------------------------

thread_local! {
    static Q6: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
    static Q6_DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(crate) struct Q6Mark {
    #[cfg(feature = "probe")]
    before: [u64; 11],
    t: std::time::Instant,
    depth: usize,
}

pub(crate) fn q6_enter<T>() -> Option<Q6Mark> {
    if !core::any::type_name::<T>().ends_with("Probe") || Q6.with(|q| q.borrow().is_none()) {
        return None;
    }
    let depth = Q6_DEPTH.with(|d| {
        let v = d.get();
        d.set(v + 1);
        v
    });
    Some(Q6Mark {
        #[cfg(feature = "probe")]
        before: geom_core::k_stats::probe_ops::snap(),
        t: std::time::Instant::now(),
        depth,
    })
}

pub(crate) fn q6_leave<T: topo::AtRestPolicy + geom_core::Decide>(
    m: Q6Mark,
    doc: &crate::doc::Doc<crate::program::ProfileProgram>,
    id: crate::node::RecipeNodeId,
    at: &[(crate::VarId, i64)],
    result: &NodeResult<T>,
) {
    let us = m.t.elapsed().as_micros();
    Q6_DEPTH.with(|d| d.set(m.depth));
    #[cfg(feature = "probe")]
    let delta: Vec<u64> = {
        let after = geom_core::k_stats::probe_ops::snap();
        (0..11).map(|i| after[i] - m.before[i]).collect()
    };
    #[cfg(not(feature = "probe"))]
    let delta: Vec<u64> = vec![0; 11];
    let kind = doc
        .node(id)
        .map(|n| {
            format!("{n:?}")
                .split(|c: char| c == ' ' || c == '{' || c == '(')
                .next()
                .unwrap_or("")
                .to_string()
        })
        .unwrap_or_else(|| "?".into());
    let stored = format!("{result:?}").matches("Probe(").count();
    let line = format!(
        "Q6_NODE\t{:?}\t{id:?}\tmember={}\tdepth={}\t{kind}\t{}\tstored={stored}\tus={us}",
        doc.id(),
        !at.is_empty(),
        m.depth,
        delta.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
    );
    Q6.with(|q| {
        if let Some(v) = q.borrow_mut().as_mut() {
            v.push(line);
        }
    });
}

static Q6_SEEN: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Once per document content: evaluate at f64 (timed), at Probe with the
/// counters off (timed) and on (timed, per node), and log.
#[cfg(feature = "probe")]
pub(crate) fn q6_document(
    doc: &crate::doc::Doc<crate::program::ProfileProgram>,
    opts: &super::EvalOptions,
    tol: Tol,
) {
    use geom_core::k_stats::probe_ops;
    let Ok(path) = std::env::var("PROBE_Q6_LOG") else {
        return;
    };
    let pin = format!("{:?}", crate::persist::content_pin(doc, tol));
    {
        let mut seen = Q6_SEEN.lock().unwrap();
        if seen.contains(&pin) {
            return;
        }
        seen.push(pin);
    }
    let mut o = opts.of_record();
    o.parallel = false;
    let cancel = super::CancelToken::new();
    let g0 = topo::probe_gate_ns();
    let c0 = probe_ops::CERT_NS.load(core::sync::atomic::Ordering::Relaxed);
    let t = std::time::Instant::now();
    let ev_f = super::evaluate::<f64>(doc, None, &cancel, &o, tol);
    let us_f64 = t.elapsed().as_micros();
    let us_f64_gate = u128::from((topo::probe_gate_ns() - g0) / 1000);
    let us_f64_cert = u128::from((probe_ops::CERT_NS.load(core::sync::atomic::Ordering::Relaxed) - c0) / 1000);
    let mut od = opts.clone();
    od.parallel = false;
    let m0 = topo::probe_dual_mint_ns();
    let t = std::time::Instant::now();
    let ev_d = super::evaluate_recorded::<geom_core::Dual<f64>>(doc, None, &ev_f, &cancel, &od, tol);
    let us_dual = t.elapsed().as_micros();
    let us_dual_mint = u128::from((topo::probe_dual_mint_ns() - m0) / 1000);
    let dual_failed = ev_d.nodes.values().filter(|r| matches!(r, NodeResult::Failed(_))).count();
    drop(ev_d);
    // The driver's sequence (stackup.rs driver): one unseeded base,
    // then one seeded pass per toleranced axis with the base as prior.
    let mut ob = opts.clone();
    ob.parallel = false;
    ob.seed = None;
    let t = std::time::Instant::now();
    let base = super::evaluate_recorded::<geom_core::Dual<f64>>(doc, None, &ev_f, &cancel, &ob, tol);
    let us_base = t.elapsed().as_micros();
    let mut us_passes = Vec::new();
    for (var, _) in doc.free_vars().filter(|(_, f)| crate::analysis::is_axis(f)) {
        let mut op = ob.clone();
        op.seed = Some(var);
        let t = std::time::Instant::now();
        let _ = super::evaluate_recorded::<geom_core::Dual<f64>>(doc, Some(&base), &ev_f, &cancel, &op, tol);
        us_passes.push(t.elapsed().as_micros());
    }
    drop(base);
    let us_passes = us_passes.iter().map(u128::to_string).collect::<Vec<_>>().join(",");
    let free = doc.free_vars().count();
    let axes = doc.free_vars().filter(|(_, f)| crate::analysis::is_axis(f)).count();
    let stored_f64: usize = ev_f
        .nodes
        .values()
        .map(|r| float_literals(&format!("{r:?}")))
        .sum();
    drop(ev_f);
    let t = std::time::Instant::now();
    let _ = super::evaluate::<geom_core::Probe>(doc, None, &cancel, &o, tol);
    let us_probe_off = t.elapsed().as_micros();
    Q6.with(|q| *q.borrow_mut() = Some(Vec::new()));
    probe_ops::ON.store(true, core::sync::atomic::Ordering::SeqCst);
    let before = probe_ops::snap();
    let t = std::time::Instant::now();
    let ev_p = super::evaluate::<geom_core::Probe>(doc, None, &cancel, &o, tol);
    let us_probe_on = t.elapsed().as_micros();
    probe_ops::ON.store(false, core::sync::atomic::Ordering::SeqCst);
    let after = probe_ops::snap();
    let mut lines = Q6.with(|q| q.borrow_mut().take()).unwrap_or_default();
    {
        let mut sites = probe_ops::SITES.lock().unwrap();
        for (l, n) in sites.drain(..) {
            lines.push(format!("Q6_SITE\t{:?}\t{}:{}\t{n}", doc.id(), l.file(), l.line()));
        }
    }
    let total: Vec<String> = (0..11).map(|i| (after[i] - before[i]).to_string()).collect();
    let stored: usize = ev_p
        .nodes
        .values()
        .map(|r| format!("{r:?}").matches("Probe(").count())
        .sum();
    lines.insert(
        0,
        format!(
            "Q6_DOC\t{}\t{:?}\tnodes={}\tops={}\tstored_numbers={stored}\tf64_float_literals={stored_f64}\tus_f64={us_f64}\tus_f64_gate={us_f64_gate}\tus_f64_cert={us_f64_cert}\tus_dual={us_dual}\tus_base={us_base}\tus_passes={us_passes}\tus_dual_mint={us_dual_mint}\tdual_failed={dual_failed}\tfree_vars={free}\taxes={axes}\tus_probe_off={us_probe_off}\tus_probe_on={us_probe_on}",
            test_name(),
            doc.id(),
            ev_p.nodes.len(),
            total.join(",")
        ),
    );
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).expect("q6 log");
    let mut s = lines.join("\n");
    s.push('\n');
    f.write_all(s.as_bytes()).expect("q6 write");
}

/// Float literals in a Debug string (digits with a `.` or an exponent,
/// `NaN`, `inf`): the stored f64 numbers it printed.
fn float_literals(s: &str) -> usize {
    let b = s.as_bytes();
    let mut n = 0;
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let starts = (c.is_ascii_digit() || c == b'-')
            && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_'));
        if starts {
            let mut j = i + 1;
            while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'.' || b[j] == b'-' || b[j] == b'+') {
                j += 1;
            }
            let tok = &s[i..j];
            if tok.contains('.') || tok.contains('e') || tok.ends_with("inf") {
                n += 1;
            }
            i = j;
        } else {
            if s[i..].starts_with("NaN") {
                n += 1;
            }
            i += 1;
        }
    }
    n
}

// ---------------------------------------------------------------------
// PROBE M27 Q1/Q3: every float a node value prints, by Type.field, the
// dual reduced to its value channel; and the step and lower times.
// ---------------------------------------------------------------------

thread_local! {
    pub(crate) static STEP_US: std::cell::RefCell<BTreeMap<String, u128>> =
        const { std::cell::RefCell::new(BTreeMap::new()) };
}

pub(crate) fn step_timer<T>() -> Option<std::time::Instant> {
    (std::env::var_os("PROBE_M23A_LOG").is_some()
        && core::any::type_name::<T>().contains("Dual<f64>"))
    .then(std::time::Instant::now)
}

pub(crate) fn step_done(
    t: Option<std::time::Instant>,
    doc: &crate::doc::Doc<crate::program::ProfileProgram>,
    id: crate::node::RecipeNodeId,
    at: &[(crate::VarId, i64)],
) {
    if let Some(t) = t {
        if at.is_empty() {
            let us = t.elapsed().as_micros();
            STEP_US.with(|m| *m.borrow_mut().entry(format!("{:?}{id:?}", doc.id())).or_insert(0) += us);
        }
    }
}

/// `Dual { value: A, deriv: B }` -> `A` (Dual<f64> only).
fn dual_to_value(s: &str) -> String {
    let pat = "Dual { value: ";
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find(pat) {
        out.push_str(&rest[..i]);
        let after = &rest[i + pat.len()..];
        let Some(j) = after.find(", deriv: ") else {
            out.push_str(&rest[i..]);
            return out;
        };
        let value = &after[..j];
        let tail = &after[j + ", deriv: ".len()..];
        let Some(k) = tail.find(" }") else {
            out.push_str(&rest[i..]);
            return out;
        };
        out.push_str(value);
        rest = &tail[k + 2..];
    }
    out.push_str(rest);
    out
}

fn is_float(tok: &str) -> bool {
    let t = tok.trim_start_matches('-');
    (t.contains('.') || t.contains('e') || t == "inf" || t == "NaN")
        && t.chars().next().is_some_and(|c| c.is_ascii_digit() || c == 'i' || c == 'N')
}

/// Every float literal, labelled `Type.field`, as bits.
fn labelled_floats(s: &str) -> BTreeMap<String, Vec<u64>> {
    let b = s.as_bytes();
    let mut types: Vec<String> = vec!["_".into()];
    let mut field = String::from("_");
    let mut word = String::new();
    let mut last_word = String::new();
    let mut out: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i] as char;
        if c.is_ascii_alphanumeric() || c == '_' || c == '.' || ((c == '-' || c == '+') && word.is_empty()) || ((c == '-' || c == '+') && word.ends_with('e')) {
            word.push(c);
            i += 1;
            continue;
        }
        if !word.is_empty() {
            if is_float(&word) {
                if let Ok(v) = word.parse::<f64>() {
                    let label = format!("{}.{}", types.last().unwrap(), field);
                    out.entry(label).or_default().push(v.to_bits());
                }
            } else {
                last_word = word.clone();
            }
            word.clear();
        }
        match c {
            ':' if b.get(i + 1) == Some(&b' ') => field = last_word.clone(),
            '{' | '(' => types.push(last_word.clone()),
            '}' | ')' => {
                if types.len() > 1 {
                    types.pop();
                }
            }
            _ => {}
        }
        i += 1;
    }
    for v in out.values_mut() {
        v.sort_unstable();
    }
    out
}

/// One node: per label, dual-vs-record counts and mismatches.
pub(crate) fn q1_node<T: EvalScalar, B: EvalScalar>(
    out: &mut Vec<String>,
    doc: &str,
    id: &str,
    kind: &str,
    dual: &NodeResult<T>,
    rec: &NodeResult<B>,
) {
    if !core::any::type_name::<T>().contains("Dual<f64>") {
        return;
    }
    let t = std::time::Instant::now();
    let d = labelled_floats(&dual_to_value(&format!("{dual:?}")));
    let r = labelled_floats(&format!("{rec:?}"));
    let mut cells = Vec::new();
    let mut eq = 0usize;
    let mut bad = 0usize;
    for label in d.keys().chain(r.keys()).collect::<std::collections::BTreeSet<_>>() {
        let (dv, rv) = (d.get(label), r.get(label));
        match (dv, rv) {
            (Some(dv), Some(rv)) if dv == rv => eq += dv.len(),
            (Some(dv), Some(rv)) => {
                bad += 1;
                cells.push(format!("MISMATCH:{label}:{}/{}", dv.len(), rv.len()));
            }
            (Some(dv), None) => cells.push(format!("DUAL_ONLY:{label}:{}", dv.len())),
            (None, Some(rv)) => cells.push(format!("RECORD_ONLY:{label}:{}", rv.len())),
            (None, None) => {}
        }
    }
    let us = t.elapsed().as_micros();
    let step = STEP_US.with(|m| m.borrow().get(&format!("{doc}{id}")).copied());
    out.push(format!(
        "Q1_NODE\t{}\t{doc}\t{id}\t{kind}\tequal_numbers={eq}\tmismatched_labels={bad}\tlower_us={us}\tstep_us={}\t{}",
        test_name(),
        step.map_or("?".into(), |s| s.to_string()),
        cells.join(" ")
    ));
}
