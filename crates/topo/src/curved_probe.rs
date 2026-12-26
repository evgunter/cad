//! Throwaway measurement.
#![allow(
    clippy::all,
    clippy::disallowed_methods,
    clippy::disallowed_macros,
    clippy::disallowed_types,
    missing_docs
)]
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write as _;

use geom_brep::curve_pair::{Hit, Span, SpanEnd};
use geom_core::{Band, Real, Vec3};

use crate::body::Body;
use crate::entity::{EntityId, FaceKey};

pub(crate) struct Timed(
    std::time::Instant,
    &'static str,
    pub(crate) u128,
    pub(crate) String,
);
impl Timed {
    pub(crate) fn start<T>() -> Self {
        let n = core::any::type_name::<T>();
        let short = if n == "f64" {
            "f64"
        } else if n.contains("Dual") {
            "Dual"
        } else if n.contains("Sym") {
            "Sym"
        } else if n.contains("Interval") {
            "Interval"
        } else {
            "other"
        };
        Self(std::time::Instant::now(), short, 0, String::new())
    }
}
impl Drop for Timed {
    fn drop(&mut self) {
        let dir = std::path::Path::new("/tmp/clprobe");
        let _ = std::fs::create_dir_all(dir);
        let out = format!(
            "{}V|{}|{}|{}\n",
            self.3,
            self.1,
            self.0.elapsed().as_nanos() - self.2,
            self.2
        );
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join(std::process::id().to_string()))
        {
            let _ = f.write_all(out.as_bytes());
        }
    }
}

pub(crate) fn read<T: geom::StoresFoot + geom_core::Bounds>(
    body: &Body<T>,
    band: Band,
    timed: &mut Timed,
) {
    let t0 = std::time::Instant::now();
    let mut out = String::new();
    let scalar = timed.1;
    let test = std::env::args()
        .nth(1)
        .filter(|a| !a.starts_with('-'))
        .or_else(|| std::env::args().find(|a| a.contains("::")))
        .unwrap_or_default();
    geom_core::k_stats::unlogged("F54", || {
        for (face, f) in body.faces.iter() {
            let Ok(surface) = body.get_surface(f.surface) else {
                continue;
            };
            if matches!(surface, geom::Surface::Plane { .. }) {
                continue;
            }
            one(
                body,
                face,
                surface,
                f.rings.len(),
                band,
                scalar,
                &test,
                &mut out,
            );
        }
    });
    timed.2 += t0.elapsed().as_nanos();
    timed.3.push_str(&out);
}

fn one<T: geom::StoresFoot + geom_core::Bounds>(
    body: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    rings: usize,
    band: Band,
    scalar: &str,
    test: &str,
    out: &mut String,
) {
    let sk = format!("{:?}", surface.kind());
    let mut loops: BTreeMap<crate::EdgeKey, Vec<usize>> = BTreeMap::new();
    for (i, (lp, _)) in body.proven_face(face).cycle_loops().enumerate() {
        for he in lp.cycle() {
            loops
                .entry(body.get_half_edge(he).unwrap().edge)
                .or_default()
                .push(i);
        }
    }
    struct R<'a, T: Real> {
        e: crate::EdgeKey,
        span: Span<'a, T>,
        pts: [geom_core::Point3<T>; 2],
        keys: [crate::geometry::PointKey; 2],
        on: Vec<usize>,
        part: Option<(usize, usize)>,
        kind: geom::CurveKind,
    }
    let mut reads: Vec<R<'_, T>> = Vec::new();
    for (&e, on) in &loops {
        let Some(curve) = body.proven_edge(e).certified() else {
            continue;
        };
        let (from, to) = crate::query::edge_ends(body, e);
        let keys = [from, to].map(|v| body.get_vertex(v).unwrap().point);
        let pts = [from, to].map(|v| body.linked_vertex_point(v, EntityId::Edge(e), "end"));
        let span = Span::new(curve.carrier(), curve.params())
            .joined(SpanEnd::Start, pts[0], band)
            .joined(SpanEnd::Stop, pts[1], band);
        let kind = curve.carrier().kind();
        match geom_brep::curve_pair::parts_that_run_on(&span, band) {
            Ok(ps) if ps.len() > 1 => {
                let n = ps.len();
                for (k, run) in ps.into_iter().enumerate() {
                    let mut s = Span::new(curve.carrier(), run);
                    if k == 0 {
                        s = s.joined(SpanEnd::Start, pts[0], band);
                    }
                    if k + 1 == n {
                        s = s.joined(SpanEnd::Stop, pts[1], band);
                    }
                    reads.push(R {
                        e,
                        span: s,
                        pts,
                        keys,
                        on: on.clone(),
                        part: Some((k, n)),
                        kind,
                    });
                }
            }
            Ok(_) => reads.push(R {
                e,
                span,
                pts,
                keys,
                on: on.clone(),
                part: None,
                kind,
            }),
            Err(why) => {
                let _ = writeln!(out, "U|{scalar}|{sk}|{kind:?}|{why:?}|{test}");
                reads.push(R {
                    e,
                    span,
                    pts,
                    keys,
                    on: on.clone(),
                    part: None,
                    kind,
                });
            }
        }
    }
    let pad = crate::boxes::sweep_pad(band);
    let boxes: Vec<bvh::Aabb> = reads
        .iter()
        .map(|r| crate::boxes::edge_box(body, r.e, pad))
        .collect();
    let tree = bvh::Bvh::build(&boxes);
    let mut hits = Vec::new();
    let (mut pairs, mut clear, mut corner, mut open, mut met, mut slow) = (0, 0, 0, 0, 0, 0u128);
    for k in 0..reads.len() {
        hits.clear();
        hits.extend(tree.searched(crate::loop_crossing::LOOP_EDGE_PAIRS, &boxes[k]));
        hits.sort_unstable();
        for &m in &hits {
            if m >= k {
                continue;
            }
            let (a, b) = (&reads[m], &reads[k]);
            let same = a.e == b.e;
            let key = |r: &R<'_, T>, x: SpanEnd| -> (Option<crate::geometry::PointKey>, usize) {
                let i = usize::from(x == SpanEnd::Stop);
                match r.part {
                    None => (Some(r.keys[i]), 0),
                    Some((p, n)) => {
                        if i == 0 {
                            if p == 0 {
                                (Some(r.keys[0]), 0)
                            } else {
                                (None, p)
                            }
                        } else if p + 1 == n {
                            (Some(r.keys[1]), 0)
                        } else {
                            (None, p + 1)
                        }
                    }
                }
            };
            let one_place = |x: SpanEnd, y: SpanEnd| {
                let (p, q) = (key(a, x), key(b, y));
                match (p.0, q.0) {
                    (Some(u), Some(v)) => u == v,
                    (None, None) => same && p.1 == q.1,
                    _ => false,
                }
            };
            let straight = |r: &R<'_, T>| r.kind == geom::CurveKind::Line;
            let ends: Vec<(SpanEnd, SpanEnd)> = [SpanEnd::Start, SpanEnd::Stop]
                .into_iter()
                .flat_map(|x| [SpanEnd::Start, SpanEnd::Stop].map(|y| (x, y)))
                .filter(|&(x, y)| one_place(x, y))
                .collect();
            if straight(a) && straight(b) && !ends.is_empty() {
                continue;
            }
            pairs += 1;
            let p = ends.first().map_or(a.pts[0], |&(x, _)| {
                if x == SpanEnd::Start {
                    a.pts[0]
                } else {
                    a.pts[1]
                }
            });
            let normal = match crate::face_normal::face_outward_normal_at(body, face, p, band) {
                Ok(Some(n)) => n.vec(),
                _ => {
                    let d = |r: &R<'_, T>, x: SpanEnd| {
                        let (t0, t1) = r.span.params();
                        r.span
                            .carrier()
                            .deriv(if x == SpanEnd::Start { t0 } else { t1 })
                            .normalize()
                    };
                    let (x, y) = ends
                        .first()
                        .copied()
                        .unwrap_or((SpanEnd::Start, SpanEnd::Start));
                    let c = d(a, x).cross(d(b, y));
                    let len = c.norm();
                    if matches!(len.structure_ends(), Some(e) if e.lo() > 0.01) {
                        c / len
                    } else {
                        let u = d(a, x);
                        let q = u.cross(Vec3::new(
                            T::from_f64(0.3),
                            T::from_f64(0.5),
                            T::from_f64(0.8),
                        ));
                        q.normalize()
                    }
                }
            };
            let t = std::time::Instant::now();
            let (got, fault) = crate::census::meet_unlogged_past(
                &a.span,
                &b.span,
                Some((&ends, None)),
                crate::census::MeetingAsked::Whole,
                band,
            );
            let took = t.elapsed().as_nanos();
            slow = slow.max(took);
            let off = |x: &Hit<T>, y: &Hit<T>| !matches!((x, y), (Hit::End(x), Hit::End(y)) if one_place(*x, *y));
            let (points, shared) = match &got {
                Ok(m) => (m.points.clone(), m.shared),
                Err(r) => (r.found.clone(), r.shared),
            };
            let n_off = points.iter().filter(|m| off(&m.on_a, &m.on_b)).count();
            let mut kinds = [format!("{:?}", a.kind), format!("{:?}", b.kind)];
            kinds.sort();
            let rel = if same {
                "self"
            } else if a.on.iter().any(|x| b.on.contains(x)) {
                "one"
            } else {
                "two"
            };
            let seam = [a, b].iter().filter(|r| r.on.len() > 1).count();
            if fault.is_some() || n_off > 0 {
                let label = if n_off > 0 { "MET" } else { "OPEN" };
                let hits: String = points
                    .iter()
                    .filter(|m| off(&m.on_a, &m.on_b))
                    .map(|m| {
                        format!(
                            "{}{}",
                            if matches!(m.on_a, Hit::End(_)) {
                                'e'
                            } else {
                                'i'
                            },
                            if matches!(m.on_b, Hit::End(_)) {
                                'e'
                            } else {
                                'i'
                            }
                        )
                    })
                    .collect();
                let why = fault
                    .map(|f| {
                        let s = format!("{f:?}");
                        let s = match s.find("predicate: ").or_else(|| s.find("row: ")) {
                            Some(i) => s[i..].chars().take(70).collect::<String>(),
                            None => s.chars().take(60).collect(),
                        };
                        s.replace('|', "/").replace('\n', " ")
                    })
                    .unwrap_or_default();
                let _ = writeln!(
                    out,
                    "D|{label}|{scalar}|{sk}|{}x{}|shared{}|{rel}|seam{seam}|run{}|{hits}|{why}|{took}|{test}",
                    kinds[0],
                    kinds[1],
                    ends.len(),
                    shared.is_some()
                );
            }
            if n_off > 0 {
                met += 1
            } else if fault.is_some() {
                open += 1
            } else if points.is_empty() {
                clear += 1
            } else {
                corner += 1
            }
        }
    }
    let _ = writeln!(
        out,
        "F|{scalar}|{sk}|{rings}|{pairs}|{clear}|{corner}|{open}|{met}|{slow}"
    );
}
