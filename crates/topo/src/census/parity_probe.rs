//! SCRATCH (embed/census-question-parity): measurement only, never for main.
//! With `CAD_PARITY_PROBE` set, every census run whose findings include
//! one placed in ONE solid asks `clearance::embedded` of that solid and
//! prints a `PARITY` line per finding to stderr.

use crate::body::Body;
use crate::validate::ValidationError;
use geom_core::{Band, Tol};

thread_local! {
    static ONE_BODY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub(crate) static VIA_FINISH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static INSIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static COUNT: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

fn short(s: String, n: usize) -> String {
    let s = s.replace(['\n', '\t'], " ");
    if s.len() <= n { s } else { format!("{}…", &s[..s.char_indices().take_while(|(i, _)| *i < n).last().map_or(0, |(i, c)| i + c.len_utf8())]) }
}

pub(crate) fn probe<
    T: geom_core::Certifies
        + geom_core::CertifiedBounds
        + crate::props::AtRestPolicy
        + geom_brep::ScalarLanes,
>(
    body: &Body<T>,
    errors: &[ValidationError],
    tol: Tol,
) {
    if std::env::var_os("CAD_PARITY_PROBE").is_none() || errors.is_empty() {
        return;
    }
    if INSIDE.with(std::cell::Cell::get) {
        return;
    }
    let cap = COUNT.with(|c| {
        let n = c.get();
        c.set(n + 1);
        n
    });
    if cap >= 40 {
        return;
    }
    INSIDE.with(|i| i.set(true));
    let test = std::thread::current().name().unwrap_or("?").to_string();
    let via = if VIA_FINISH.with(std::cell::Cell::get) { "finish" } else { "census" };
    let scalar = format!("{}/{via}", std::any::type_name::<T>());
    let mut asked: std::collections::BTreeMap<crate::SolidKey, String> = Default::default();
    for e in errors {
        let placed = crate::census_finding_solids(body, e).or_else(|| {
            use ValidationError as E;
            let pair = match e {
                E::CuspEdgesMissing { a, b, .. } | E::MaterialOnBothSides { a, b, .. } => Some((*a, *b)),
                E::UnrecordedContact {
                    contact:
                        crate::CensusContact::FaceFaceTangent { finding }
                        | crate::CensusContact::ConformalPatch { finding },
                    ..
                } => Some((finding.pair.a, finding.pair.b)),
                _ => None,
            };
            if let Some((x, y)) = pair {
                return Some((body.solid_of_face(x)?, body.solid_of_face(y)?));
            }
            let solids: Vec<_> = body.solids().map(|(k, _)| k).collect();
            if solids.len() == 1 && !matches!(e, E::StaleContactDeclaration { .. }) {
                ONE_BODY.with(|f| f.set(true));
                return Some((solids[0], solids[0]));
            }
            None
        });
        let one_body = ONE_BODY.with(|f| f.replace(false));
        let Some((a, b)) = placed else {
            emit(format!("PARITY\t{test}\t{scalar}\t{:e}\tOTHER\t-\t{}", tol.eps(), short(format!("{e:?}"), 300)));
            continue;
        };
        if a != b {
            emit(format!("PARITY\t{test}\t{scalar}\t{:e}\tTWO-SOLIDS\t-\t{}", tol.eps(), short(format!("{e:?}"), 300)));
            continue;
        }
        let verdict = asked
            .entry(a)
            .or_insert_with(|| {
                let faces: Vec<crate::FaceKey> = body
                    .faces()
                    .map(|(k, _)| k)
                    .filter(|&k| body.solid_of_face(k) == Some(a))
                    .collect();
                let n = faces.len();
                let Ok(band) = Band::linear(tol) else {
                    return "NO-BAND".into();
                };
                let g = match crate::geometric(body, tol) {
                    Ok(g) => g,
                    Err(f) => return format!("TIER3-REFUSES {}", short(format!("{f:?}"), 200)),
                };
                let budgets = crate::clearance::Budgets {
                    max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 65_536,
                };
                let t0 = std::time::Instant::now();
                let r = crate::clearance::embedded(&g, faces, band, budgets);
                let dt = t0.elapsed().as_secs_f64();
                let v = match r.verdict {
                    crate::clearance::Embedding::Embedded => "Embedded".to_string(),
                    crate::clearance::Embedding::Crosses(c) => {
                        format!("Crosses {}", short(format!("{c:?}"), 220))
                    }
                    crate::clearance::Embedding::Refused(r) => {
                        format!("Refused {}", short(format!("{r:?}"), 260))
                    }
                };
                format!("[{n} faces, {dt:.2}s] {v}")
            })
            .clone();
        emit(format!(
            "PARITY\t{test}\t{scalar}\t{:e}\t{}\t{verdict}\t{}",
            tol.eps(),
            if one_body { "ONE-SOLID-BODY" } else { "ONE-SOLID" },
            short(format!("{e:?}"), 300)
        ));
    }
    INSIDE.with(|i| i.set(false));
}

fn emit(line: String) {
    use std::io::Write as _;
    let path = std::env::var_os("CAD_PARITY_OUT").unwrap_or_else(|| "/home/user/parity-scratch/parity.tsv".into());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}");
    }
}
