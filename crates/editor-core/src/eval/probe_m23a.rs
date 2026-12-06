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
) {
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
