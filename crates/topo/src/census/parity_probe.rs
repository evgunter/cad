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
    let mut local_asked: std::collections::BTreeMap<Vec<crate::FaceKey>, String> = Default::default();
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
        let local = local_faces(body, e);
        let local_v = if local.is_empty() {
            "-".to_string()
        } else {
            local_asked
                .entry(local.clone())
                .or_insert_with(|| {
                    let (Ok(band), Ok(g)) = (Band::linear(tol), crate::geometric(body, tol)) else {
                        return "unasked".into();
                    };
                    let budgets = crate::clearance::Budgets {
                        max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH,
                        max_cell_pairs: 65_536,
                    };
                    let n = local.len();
                    format!("{n}:{}", verdict_word(&crate::clearance::embedded(&g, local.clone(), band, budgets).verdict))
                })
                .clone()
        };
        let verdict = format!("{verdict} | local {local_v}");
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

fn local_faces<T: geom_core::Real>(body: &Body<T>, e: &ValidationError) -> Vec<crate::FaceKey> {
    use crate::Cell;
    use ValidationError as E;
    use crate::CensusContact as C;
    let mut cells: Vec<Cell> = Vec::new();
    match e {
        E::UnrecordedContact { contact, .. } => match contact {
            C::VertexVertex { a, b } => cells.extend([Cell::Vertex(*a), Cell::Vertex(*b)]),
            C::VertexOnFace { vertex, face } => cells.extend([Cell::Vertex(*vertex), Cell::Face(*face)]),
            C::VertexOnEdge { vertex, edge } => cells.extend([Cell::Vertex(*vertex), Cell::Edge(*edge)]),
            C::EdgeFaceOverlap { edge, face } | C::EdgeFacePierce { edge, face } => {
                cells.extend([Cell::Edge(*edge), Cell::Face(*face)])
            }
            C::EdgeEdgeOverlap { a, b } | C::EdgeEdgeCross { a, b, .. } => {
                cells.extend([Cell::Edge(*a), Cell::Edge(*b)])
            }
            C::ConformalPatch { finding } | C::FaceFaceTangent { finding } => {
                cells.extend([Cell::Face(finding.pair.a), Cell::Face(finding.pair.b)])
            }
        },
        E::FaceThroughEdgeWedge { edge, face, .. } | E::FaceThroughEdgeWedgeUndecided { edge, face, .. } => {
            cells.extend([Cell::Edge(*edge), Cell::Face(*face)])
        }
        E::CoincidentWedgesOverlap { edges: [a, b], .. }
        | E::CoincidentWedgesOverlapUndecided { edges: [a, b], .. } => cells.extend([Cell::Edge(*a), Cell::Edge(*b)]),
        E::CuspEdgesMissing { a, b, .. } | E::MaterialOnBothSides { a, b, .. } => {
            cells.extend([Cell::Face(*a), Cell::Face(*b)])
        }
        _ => {}
    }
    let mut faces = std::collections::BTreeSet::new();
    for c in cells {
        match c {
            Cell::Face(f) => {
                faces.insert(f);
            }
            Cell::Edge(e) => {
                if let Some(edge) = body.get_edge(e) {
                    for he in [edge.he_plus, edge.he_minus] {
                        if let Some(f) = body.face_of_half_edge(he) {
                            faces.insert(f);
                        }
                    }
                }
            }
            Cell::Vertex(v) => {
                if let Some(fs) = body.faces_of_vertex(v) {
                    faces.extend(fs);
                }
            }
        }
    }
    faces.into_iter().collect()
}

fn verdict_word(v: &crate::clearance::Embedding) -> String {
    match v {
        crate::clearance::Embedding::Embedded => "Embedded".into(),
        crate::clearance::Embedding::Crosses(c) => format!("Crosses{:?}", c.faces()),
        crate::clearance::Embedding::Refused(r) => format!("Refused:{}", short(format!("{r:?}"), 60)),
    }
}
