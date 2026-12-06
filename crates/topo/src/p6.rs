//! PROBE (boxfinish/probe-6, M31): never merged. `P6_MOVELOG=<file>`
//! appends one line per move of a held body (`FinishedBody::moved_by`
//! at `AtRestBody`, `LeafBody::moved_by` at both leaf kinds) and per
//! take: the scalar, which impl, proper/improper, ns, the outcome (the
//! first finding's text), and the calling frames outside `topo`.
#![allow(clippy::unwrap_used, clippy::expect_used, missing_docs)]

use std::io::Write as _;
use std::sync::{Mutex, OnceLock};

fn path() -> Option<&'static std::ffi::OsString> {
    static P: OnceLock<Option<std::ffi::OsString>> = OnceLock::new();
    P.get_or_init(|| std::env::var_os("P6_MOVELOG")).as_ref()
}

static FILE: Mutex<Option<std::fs::File>> = Mutex::new(None);

pub fn line(s: &str) {
    let Some(p) = path() else { return };
    let mut f = FILE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if f.is_none() {
        *f = Some(std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap());
    }
    let _ = writeln!(f.as_mut().unwrap(), "{s}");
}

pub fn start() -> Option<std::time::Instant> {
    path().map(|_| std::time::Instant::now())
}

/// The calling frames outside `topo`, innermost first, generics stripped.
pub fn callers() -> String {
    let text = std::backtrace::Backtrace::force_capture().to_string();
    let mut out: Vec<String> = Vec::new();
    for l in text.lines() {
        let l = l.trim();
        let Some((_, name)) = l.split_once(": ") else { continue };
        let keep = ["editor_core::", "pncad::", "demo_tour::", "sweep::", "pncad_py::", "<editor_core", "<pncad", "<demo_tour", "<sweep"]
            .iter()
            .any(|p| name.starts_with(p))
            || (name.contains("::tests") || name.contains("all::"));
        if !keep || name.contains("p6::") {
            continue;
        }
        let mut n = String::new();
        let mut depth = 0i32;
        for ch in name.chars() {
            match ch {
                '<' => depth += 1,
                '>' => depth -= 1,
                _ if depth == 0 => n.push(ch),
                _ => {}
            }
        }
        let n = n.trim_end_matches(|c: char| c.is_ascii_hexdigit() || c == ':' || c == 'h').to_owned();
        if out.last() != Some(&n) {
            out.push(n);
        }
        if out.len() >= 8 {
            break;
        }
    }
    out.join(" < ")
}

fn thread() -> String {
    std::thread::current().name().unwrap_or("-").to_owned()
}

pub fn log<T, B>(
    t: Option<std::time::Instant>,
    kind: &str,
    iso: &crate::Isometry<T>,
    r: &Result<B, crate::MoveError>,
) where
    T: geom_core::Real,
{
    let Some(t) = t else { return };
    let ns = t.elapsed().as_nanos();
    let how = match iso {
        crate::Isometry::Proper(_) => "proper",
        crate::Isometry::Improper(_) => "improper",
    };
    let outcome = match r {
        Ok(_) => "ok".to_owned(),
        Err(e) => {
            let d = format!("{e:?}");
            format!("REFUSED {}", &d[..d.len().min(300)])
        }
    };
    line(&format!(
        "MOVE\t{}\t{}\t{kind}\t{how}\t{ns}\t{outcome}\t{}",
        thread(),
        core::any::type_name::<T>(),
        callers()
    ));
}

pub fn log_take<T, B>(t: Option<std::time::Instant>, r: &Result<B, crate::NotFinished>) {
    let Some(t) = t else { return };
    let ns = t.elapsed().as_nanos();
    let outcome = match r {
        Ok(_) => "ok".to_owned(),
        Err(e) => {
            let d = format!("{e:?}");
            format!("REFUSED {}", &d[..d.len().min(300)])
        }
    };
    line(&format!(
        "TAKE\t{}\t{}\t{ns}\t{outcome}\t{}",
        thread(),
        core::any::type_name::<T>(),
        callers()
    ));
}
