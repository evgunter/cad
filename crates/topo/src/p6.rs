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

/// The calling frames outside `topo`, `geom*` and std, innermost
/// first: `name@file:line` (the build's debug info is line tables only,
/// so a frame's name is short and its file says where it is).
pub fn callers() -> String {
    let text = std::backtrace::Backtrace::force_capture().to_string();
    let mut out: Vec<String> = Vec::new();
    let mut name: Option<String> = None;
    for l in text.lines() {
        let l = l.trim();
        if let Some(rest) = l.strip_prefix("at ") {
            let Some(n) = name.take() else { continue };
            let path = rest.replace("/home/user/cad/", "").replace("/home/user/probe6-main/", "");
            let skip = path.starts_with("/rustc")
                || path.contains("crates/topo/")
                || path.contains("crates/geom")
                || path.contains(".cargo/registry")
                || path.contains("library/");
            if skip {
                continue;
            }
            let n: String = {
                let mut o = String::new();
                let mut depth = 0i32;
                for ch in n.chars() {
                    match ch {
                        '<' => depth += 1,
                        '>' => depth -= 1,
                        _ if depth == 0 => o.push(ch),
                        _ => {}
                    }
                }
                o
            };
            let path = path.split("/src/").collect::<Vec<_>>().join("/");
            let entry = format!("{n}@{path}");
            if out.last() != Some(&entry) {
                out.push(entry);
            }
            if out.len() >= 6 {
                break;
            }
        } else if let Some((_, n)) = l.split_once(": ") {
            name = Some(n.to_owned());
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
