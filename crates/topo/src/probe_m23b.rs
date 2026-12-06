//! PROBE M23b (boxfinish/probe-3, never merged): every Dual finish logs
//! the test that ran it, the scalar, the body's structure and the
//! structural half of tier 3 on the dual body. Env-gated on
//! `PROBE_M23B_LOG`.

use std::io::Write;

pub(crate) fn log<T>(body: &crate::Replay<T>, how: &str, tol: geom_core::Tol)
where
    T: geom_core::Decide + geom_core::Bounds + crate::props::AtRestPolicy,
{
    let Ok(path) = std::env::var("PROBE_M23B_LOG") else {
        return;
    };
    let b: &crate::Body<T> = body;
    let test = std::env::var("NEXTEST_TEST_NAME")
        .ok()
        .or_else(|| std::thread::current().name().map(str::to_string))
        .unwrap_or_else(|| "?".into());
    let bin = std::env::var("NEXTEST_BINARY_ID").unwrap_or_default();
    let r = crate::validate::validate_geometric_structural(b, tol);
    let kinds = match &r {
        Ok(()) => "OK".to_string(),
        Err(es) => {
            let mut v: Vec<String> = es
                .iter()
                .map(|e| {
                    format!("{e:?}")
                        .split(|c: char| c == ' ' || c == '{' || c == '(')
                        .next()
                        .unwrap_or("")
                        .to_string()
                })
                .collect();
            v.sort();
            v.join(",")
        }
    };
    let full = match &r {
        Ok(()) => "OK".to_string(),
        Err(es) => format!("{es:?}").replace(['\t', '\n'], " "),
    };
    let counts = format!(
        "f{}/e{}/v{}",
        b.faces().count(),
        b.edges().count(),
        b.vertices().count()
    );
    let line = format!(
        "M23B\t{bin}\t{test}\t{}\t{how}\t{kinds}\t{counts}\t{full}\n",
        core::any::type_name::<T>()
    );
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("probe log");
    f.write_all(line.as_bytes()).expect("probe write");
}

pub(crate) fn counts<T: geom_core::Real>(b: &crate::Body<T>) -> String {
    format!(
        "f{}/e{}/v{}",
        b.faces().count(),
        b.edges().count(),
        b.vertices().count()
    )
}

/// The f64 finish of the same tests: its verdict, by refusal kind.
pub(crate) fn log_f64(counts: &str, how: &str, err: Option<&crate::NotFinished>) {
    let Ok(path) = std::env::var("PROBE_M23B_LOG") else {
        return;
    };
    let test = std::env::var("NEXTEST_TEST_NAME")
        .ok()
        .or_else(|| std::thread::current().name().map(str::to_string))
        .unwrap_or_else(|| "?".into());
    let bin = std::env::var("NEXTEST_BINARY_ID").unwrap_or_default();
    let (kinds, full) = match err {
        None => ("OK".to_string(), "OK".to_string()),
        Some(e) => {
            let full = format!("{e:?}").replace(['\t', '\n'], " ");
            let mut v: Vec<String> = e
                .as_slice()
                .iter()
                .map(|f| {
                    format!("{f:?}")
                        .split(|c: char| c == ' ' || c == '{' || c == '(')
                        .next()
                        .unwrap_or("")
                        .to_string()
                })
                .collect();
            v.sort();
            (v.join(","), full)
        }
    };
    let line = format!("F64\t{bin}\t{test}\tf64\t{how}\t{kinds}\t{counts}\t{full}\n");
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("probe log");
    f.write_all(line.as_bytes()).expect("probe write");
}

/// PROBE M27 item 4: nanoseconds spent inside the f64 finish's gate.
pub static GATE_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// PROBE M27: ns spent in a dual's edge mint (attach/reattach).
pub static DUAL_MINT_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
