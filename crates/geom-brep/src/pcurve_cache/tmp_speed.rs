//! MEASUREMENT ONLY (embedchart/speed-rate-one-spelling-measure): both
//! spellings of a chart image's speed, side by side. `TMP_SPEED=new`
//! answers `speed_bound` from `rate_box`; `TMP_SPEED_LOG=<path>` appends
//! one line per ask: form, span, old, new.
use std::io::Write;
use std::sync::{Mutex, OnceLock};

use super::{NoSpeedBound, Pcurve};

type Speeds = Result<(f64, f64), NoSpeedBound>;

fn form(p: &Pcurve<f64>) -> &'static str {
    match p {
        Pcurve::Harmonic { .. } => "harmonic",
        Pcurve::IsoLine { .. } => "iso_line",
        Pcurve::IsoArc { .. } => "iso_arc",
        Pcurve::Fitted(_) => "fitted",
        Pcurve::General(_) => "general",
        Pcurve::Spiric { .. } => "spiric",
        Pcurve::FocalSection(_) => "focal",
        Pcurve::Projected(i) => match i.carrier() {
            super::FramedCarrier::Net(_) => "projected_net",
            super::FramedCarrier::Conic { .. } => "projected_conic",
            super::FramedCarrier::Line { .. } => "projected_line",
        },
    }
}

fn log() -> Option<&'static Mutex<std::fs::File>> {
    static LOG: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    LOG.get_or_init(|| {
        let path = std::env::var("TMP_SPEED_LOG").ok()?;
        let f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()?;
        Some(Mutex::new(f))
    })
    .as_ref()
}

fn new_chosen() -> bool {
    static NEW: OnceLock<bool> = OnceLock::new();
    *NEW.get_or_init(|| std::env::var("TMP_SPEED").is_ok_and(|v| v == "new"))
}

fn show(s: &Speeds) -> String {
    match s {
        Ok((u, v)) => format!("{u:e},{v:e}"),
        Err(e) => format!("ERR:{e:?},"),
    }
}

pub(super) fn chosen(p: &Pcurve<f64>, t0: f64, t1: f64, old: Speeds) -> Speeds {
    let log = log();
    if log.is_none() && !new_chosen() {
        return old;
    }
    let new = p.speed_from_rate(t0, t1);
    if let Some(log) = log {
        if let Ok(mut f) = log.lock() {
            let (su, sv) = sampled(p, t0, t1);
            let line = format!(
                "{},{t0:e},{t1:e},{},{},{su:e},{sv:e}\n",
                form(p),
                show(&old),
                show(&new)
            );
            let _ = f.write_all(line.as_bytes());
        }
    }
    if new_chosen() { new } else { old }
}

/// The largest chord slope over 512 equal steps of the span: a lower
/// bound on each axis' sup speed there (to second order).
fn sampled(p: &Pcurve<f64>, t0: f64, t1: f64) -> (f64, f64) {
    if !(t1 > t0) {
        return (0.0, 0.0);
    }
    let n = 512;
    let dt = (t1 - t0) / f64::from(n);
    let mut prev = p.eval(t0);
    let mut s = (0.0f64, 0.0f64);
    for k in 1..=n {
        let q = p.eval(t0 + dt * f64::from(k));
        s.0 = s.0.max((q.x - prev.x).abs() / dt);
        s.1 = s.1.max((q.y - prev.y).abs() / dt);
        prev = q;
    }
    s
}
