//! **A local instrument, not for merge**: the shell's cavity question asked
//! at the scalars where [`super`] does not ask it.
//!
//! `CAVITY_GATE` says what is done there: unset or `off`, nothing; `log`, it
//! is asked and its answer goes to the log and nowhere else; `on`, it is asked
//! and its refusal is the shell's. `CAVITY_LOG` names the file that a line is
//! added to for each shell and each ask, whichever way the gate stands.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods)]

use std::io::Write as _;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Mode {
    Off,
    Log,
    On,
}

pub(crate) fn mode() -> Mode {
    static MODE: std::sync::OnceLock<Mode> = std::sync::OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("CAVITY_GATE").as_deref() {
        Err(_) | Ok("off") => Mode::Off,
        Ok("log") => Mode::Log,
        Ok("on") => Mode::On,
        Ok(other) => panic!("CAVITY_GATE is off, log or on, not {other}"),
    })
}

/// Which test is running: libtest names the thread, nextest the process.
fn who() -> String {
    let thread = std::thread::current().name().unwrap_or("?").to_owned();
    let run = std::env::var("NEXTEST_TEST_NAME").unwrap_or_else(|_| {
        let exe = std::env::args().next().unwrap_or_default();
        exe.rsplit('/').next().unwrap_or("").to_owned()
    });
    format!("{run}#{thread}")
}

/// One tab-separated line.
pub(crate) fn log(kind: &str, fields: &[String]) {
    let Ok(path) = std::env::var("CAVITY_LOG") else {
        return;
    };
    let clean = |s: &str| s.replace(['\t', '\n'], " ");
    let mut line = format!(
        "{kind}\t{:?}\t{}\t{}",
        mode(),
        std::process::id(),
        clean(&who())
    );
    for f in fields {
        line.push('\t');
        line.push_str(&clean(f));
    }
    line.push('\n');
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path);
    file.and_then(|mut f| f.write_all(line.as_bytes()))
        .unwrap_or_else(|e| panic!("the log {path}: {e}"));
}

/// A name for a body that two runs share: its corners, in no order.
pub(crate) fn body_name<T: geom_core::Real>(body: &crate::Body<T>) -> String {
    let mut at: Vec<String> = body
        .vertex_points()
        .map(|(_, p)| format!("{p:?}"))
        .collect();
    at.sort();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in at.concat().bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// Each carrier kind of `faces` and how many have it.
pub(crate) fn kinds<T: geom_core::Real>(body: &crate::Body<T>, faces: &[crate::FaceKey]) -> String {
    let mut n = std::collections::BTreeMap::new();
    for &f in faces {
        *n.entry(kind(body, f)).or_insert(0) += 1;
    }
    n.iter()
        .map(|(k, n)| format!("{k}{n}"))
        .collect::<Vec<_>>()
        .join(",")
}

pub(crate) fn kind<T: geom_core::Real>(body: &crate::Body<T>, face: crate::FaceKey) -> String {
    let said = body
        .get_face(face)
        .and_then(|f| body.get_surface(f.surface).ok())
        .map(|s| format!("{s:?}"));
    said.map_or("?".into(), |s| {
        s.split(|c: char| !c.is_alphanumeric())
            .next()
            .unwrap_or("?")
            .into()
    })
}

/// The faces that a refusal names.
pub(crate) fn faces_of(
    refusal: &crate::clearance::EngineRefusal,
) -> Option<(crate::FaceKey, crate::FaceKey)> {
    use crate::clearance::EngineRefusal as R;
    match refusal {
        R::Sliver { a, b, .. }
        | R::BandGap { a, b, .. }
        | R::BracketBudget { a, b, .. }
        | R::Budget { a, b, .. }
        | R::Floor { a, b, .. }
        | R::PoisonEnclosure { a, b }
        | R::Uncertified { a, b, .. }
        | R::TangentContact { a, b, .. }
        | R::TurnContradicted { a, b, .. } => Some((*a, *b)),
        R::Unsupported { face, .. } | R::CollapsedChart { face, .. } => Some((*face, *face)),
        _ => None,
    }
}
