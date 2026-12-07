//! MEASUREMENT ONLY (embedgate/gate-measure, not for merge): one row per
//! at-rest gate ask to `$CAD_GATE_LOG/<pid>.log`.
#![allow(missing_docs, clippy::all, clippy::pedantic, clippy::restriction)]

use crate::clearance::{Embedding, EmbeddingReport, EngineRefusal as R};
use crate::{Body, FaceKey};
use std::io::Write as _;

/// `CAD_GATE_OFF`: the gate asks nothing.
pub fn off() -> bool {
    std::env::var_os("CAD_GATE_OFF").is_some()
}

/// `CAD_GATE_PASS`: log and pass, so a walk reads every body.
pub fn pass() -> bool {
    std::env::var_os("CAD_GATE_PASS").is_some()
}

fn test_name() -> String {
    std::env::args()
        .skip(1)
        .find(|a| !a.starts_with('-'))
        .unwrap_or_default()
}

fn bin() -> String {
    let a = std::env::args().next().unwrap_or_default();
    let base = a.rsplit('/').next().unwrap_or("").to_owned();
    // nextest/cargo test binaries are `<name>-<hash>`
    match base.rsplit_once('-') {
        Some((n, h)) if h.len() == 16 && h.chars().all(|c| c.is_ascii_hexdigit()) => n.to_owned(),
        _ => base,
    }
}

/// The finish site: the first frame of the stack outside the gate's own
/// modules, by function path.
fn site() -> String {
    if std::env::var_os("CAD_GATE_NOSITE").is_some() {
        return "-".to_owned();
    }
    let bt = std::backtrace::Backtrace::force_capture().to_string();
    if std::env::var_os("CAD_GATE_BTDUMP").is_some() {
        write(&format!("BT\n{bt}\n"));
    }
    let skip = [
        "src/gate_measure.rs",
        "src/validate.rs",
        "src/props.rs",
        "src/finish.rs",
        "k_stats",
        "/rustc/",
        "/.cargo/",
    ];
    let mut out: Vec<String> = Vec::new();
    let mut name = String::new();
    for line in bt.lines() {
        let l = line.trim();
        if let Some(at) = l.strip_prefix("at ") {
            if skip.iter().any(|s| at.contains(s)) {
                continue;
            }
            let file = at.rsplit_once(':').map_or(at, |(f, _)| f);
            let file = file.rsplit_once(':').map_or(file, |(f, _)| f);
            let relative = file.starts_with("./");
            let file = file.trim_start_matches("./");
            if out.len() < 2 {
                out.push(format!("{file}@{name}"));
            }
            if relative && std::env::var_os("CAD_GATE_DEMO").is_some() {
                out.push(format!("DEMO {file}@{name}"));
                break;
            }
            if out.len() == 2 && std::env::var_os("CAD_GATE_DEMO").is_none() {
                break;
            }
        } else if let Some((_, n)) = l.split_once(": ") {
            name = n.trim().chars().take(80).collect();
        }
    }
    out.join(" < ")
}

fn write(line: &str) {
    let Ok(dir) = std::env::var("CAD_GATE_LOG") else {
        return;
    };
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(format!("{dir}/{}.log", std::process::id()))
    {
        let _ = f.write_all(line.as_bytes());
    }
}

fn kind<T: geom_core::Real>(body: &Body<T>, f: FaceKey) -> String {
    body.face_surface(f)
        .map_or("?".to_owned(), |s| format!("{:?}", s.kind()))
}

pub fn log<T: geom_core::Real>(body: &Body<T>, faces: usize, r: &EmbeddingReport, secs: f64) {
    if std::env::var_os("CAD_GATE_LOG").is_none() {
        return;
    }
    let (verdict, named): (String, Vec<FaceKey>) = match &r.verdict {
        Embedding::Embedded => ("Embedded".into(), vec![]),
        Embedding::Crosses(c) => (
            format!("Crosses d={:e}", c.distance),
            vec![c.faces.0, c.faces.1],
        ),
        Embedding::Refused(refusal) => {
            let named = match refusal {
                R::Unsupported { face, .. } | R::CollapsedChart { face, .. } => vec![*face],
                R::Uncertified { a, b, .. }
                | R::PoisonEnclosure { a, b }
                | R::BoxDependent { a, b, .. }
                | R::Sliver { a, b, .. }
                | R::Budget { a, b, .. }
                | R::TurnContradicted { a, b, .. }
                | R::WitnessUnverified { a, b, .. } => vec![*a, *b],
                R::EmptyScope { .. } => vec![],
            };
            let what = match refusal {
                R::Uncertified { shared, arm, .. } => {
                    let at = match shared {
                        crate::clearance::SharedCell::Vertex(_) => "vertex",
                        crate::clearance::SharedCell::Edge(_) => "edge",
                        crate::clearance::SharedCell::Face(_) => "face",
                    };
                    format!("Uncertified {arm:?} at {at}")
                }
                R::Budget { stop, .. } => format!("Budget {stop:?}"),
                R::Unsupported { carrier, .. } => format!("Unsupported {carrier}"),
                R::Sliver { predicate, .. } => format!("Sliver {predicate}"),
                R::WitnessUnverified { what, .. } => format!("WitnessUnverified {what}"),
                other => format!("{other:?}")
                    .split([' ', '{', '('])
                    .next()
                    .unwrap_or("")
                    .to_owned(),
            };
            (format!("Refused {what}"), named)
        }
    };
    let kinds: Vec<String> = named.iter().map(|&f| kind(body, f)).collect();
    if std::env::var_os("CAD_GATE_STDERR").is_some() && !matches!(r.verdict, Embedding::Embedded) {
        eprintln!("GATE-NOT-EMBEDDED {verdict} {kinds:?} faces={faces} secs={secs:.3}");
    }
    let rc = &r.receipt;
    write(&format!(
        "GATE\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.6}\t{}\t{}\t{}\t{}\n",
        bin(),
        test_name(),
        std::any::type_name::<T>(),
        faces,
        rc.candidates,
        rc.splits,
        rc.discharged,
        secs,
        verdict,
        kinds.join("/"),
        body.solids().count(),
        site(),
    ));
}

pub fn log_unread<T: geom_core::Real>(body: &Body<T>, finding: &crate::ValidationError) {
    if std::env::var_os("CAD_GATE_LOG").is_none() {
        return;
    }
    let what = match finding {
        crate::ValidationError::SelfContactUnread { kind, .. } => {
            format!("SelfContactUnread {kind:?}")
        }
        other => format!("{other:?}")
            .split([' ', '{', '('])
            .next()
            .unwrap_or("")
            .to_owned(),
    };
    write(&format!(
        "GATE\t{}\t{}\t{}\t0\t0\t0\t0\t0\tUnread {what}\t\t{}\t{}\n",
        bin(),
        test_name(),
        std::any::type_name::<T>(),
        body.solids().count(),
        site(),
    ));
}

pub fn log_whole<T: geom_core::Real>(body: &Body<T>) {
    if std::env::var_os("CAD_GATE_LOG").is_none() {
        return;
    }
    write(&format!(
        "GATE\t{}\t{}\t{}\t0\t0\t0\t0\t0\tWhole\t\t{}\t{}\n",
        bin(),
        test_name(),
        std::any::type_name::<T>(),
        body.solids().count(),
        site(),
    ));
}

pub fn log_self_contact<T: geom_core::Real>(body: &Body<T>, kind: &str) {
    if std::env::var_os("CAD_GATE_LOG").is_none() {
        return;
    }
    write(&format!(
        "GATE\t{}\t{}\t{}\t0\t0\t0\t0\t0\tSelfContact {kind}\t\t{}\t{}\n",
        bin(),
        test_name(),
        std::any::type_name::<T>(),
        body.solids().count(),
        site(),
    ));
}
