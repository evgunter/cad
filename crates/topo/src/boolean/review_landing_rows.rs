//! REVIEW PROBE of PR 11788, never merged. `REVIEW_MODE` / [`set`] picks what
//! `first_landing` does: 0 the head, 1 plain main, 2 the face asked of the found
//! place, 3 the own place handed on, 4 no place read as the found one, 5 the
//! locus's window 1e3 longer each way, 6 the refusal swallowed, 7 the head with
//! `own_meeting`'s verdicts held off the log.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout, clippy::type_complexity)]

use super::{ContactAcc, CurvedEvent, StandsOn};
use crate::body::Body;
use crate::boolean::{CoverSide, GluedPairs, Operand, tagged};
use crate::entity::{EdgeKey, FaceKey};
use crate::props::AtRestPolicy;
use crate::tangent_line::{LocusMeetings, span_on_locus, window};
use crate::test_support_fixtures::{
    CylFrame, CylKey, brick, cyl_wall_sheet, cyl_wall_sheet_tilted, steep_rim_beside_a_walls_end,
};
use geom_core::k_stats::Verdict;
use geom_core::{Band, Bounds, Decide, Interval, Point3, Sign, Tol, UnitVec3, Vec3};
use std::collections::BTreeMap;
use test_utils::fuzz::Rng;

use crate::tangent_line::review::{Boxed, MODE, SEEN};

/// How far the box `a` reaches from the box `b`, at its nearest.
fn gap(a: Boxed, b: Boxed) -> f64 {
    (0..3)
        .map(|i| (a[i].0 - b[i].1).max(b[i].0 - a[i].1).max(0.0).powi(2))
        .sum::<f64>()
        .sqrt()
}

#[derive(Clone, Copy, Debug)]
enum Pose {
    /// Ellipse edge, line locus, through the arm.
    Steep { slope: f64, top: f64, vertex: bool },
    /// Ellipse edge nearly along a circle locus.
    Ring { slope: f64, end: f64 },
    /// Circle edge, a line in its plane at the sine `s`.
    Arc { s: f64, end: f64 },
    /// The same, the line turning by `p` about a point `gap` off the circle.
    Turn { s: f64, end: f64, gap: f64 },
    /// Spline edge, a line at the sine `s`.
    Spline { s: f64, end: f64 },
}

#[derive(Clone, Debug)]
struct Got {
    lands: String,
    open: Vec<String>,
    verdicts: Vec<Verdict>,
    seen: Vec<(Option<Boxed>, Boxed)>,
}
impl Got {
    fn closed(&self) -> bool {
        self.open.is_empty() && matches!(&*self.lands, "In" | "End" | "Out")
    }
}

fn name<T: geom_core::Real>(e: &Result<CurvedEvent<T>, crate::boolean::BooleanError>) -> String {
    match e {
        Ok(CurvedEvent::None) => "Out".into(),
        Ok(CurvedEvent::Pierce { at: StandsOn::In(_), .. }) => "In".into(),
        Ok(CurvedEvent::Pierce { .. }) => "End".into(),
        Ok(CurvedEvent::Deferred) => "Deferred".into(),
        Ok(CurvedEvent::Lies { recorded, .. }) => format!("Lies{recorded}"),
        Ok(CurvedEvent::Along { .. }) => "Along".into(),
        Ok(CurvedEvent::Recorded) => "Recorded".into(),
        Ok(CurvedEvent::FaceFree { .. }) => "FaceFree".into(),
        Err(_) => "Err".into(),
    }
}

fn direct<T: Decide + Bounds + AtRestPolicy>(
    (a, edge): (&Body<T>, EdgeKey),
    (b, face): (&Body<T>, FaceKey),
    locus: &geom::Curve3<T>,
    band: Band,
) -> Result<CurvedEvent<T>, crate::boolean::BooleanError> {
    let view = a.proven_edge(edge);
    let curve = super::certified(view)?;
    let span = geom_brep::curve_pair::Span::new(curve.carrier(), curve.params());
    match span_on_locus(&span, (locus, window(locus, a, view)), band)? {
        LocusMeetings::Points(met) if met.ends.is_empty() && !met.inside.is_empty() => {
            Ok(super::first_landing(&met, (b, face), band)?
                .unwrap_or(CurvedEvent::Deferred))
        }
        _ => Ok(CurvedEvent::Deferred),
    }
}

/// The face of `b` whose every vertex `on` holds of.
fn face_on<T: Decide + AtRestPolicy>(b: &Body<T>, on: impl Fn([f64; 3]) -> bool) -> FaceKey {
    let mut all: BTreeMap<FaceKey, bool> = BTreeMap::new();
    for (k, e) in b.edges() {
        let (u, v) = b.edge_vertices(k).unwrap();
        for he in [e.he_plus, e.he_minus] {
            let f = b.face_of_half_edge(he).unwrap();
            for w in [u, v] {
                let p = b.get_point(b.get_vertex(w).unwrap().point).unwrap();
                let p = [p.x, p.y, p.z].map(|x| x.middle().unwrap());
                *all.entry(f).or_insert(true) &= on(p);
            }
        }
    }
    all.into_iter().find(|&(_, on)| on).unwrap().0
}

fn read<T: Decide + Bounds + AtRestPolicy>(p: T, pose: Pose, mode: u8) -> Got {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let k = T::from_f64;
    let line = |o: Point3<T>, d: Vec3<T>| {
        geom::Curve3::Line(geom::Line { origin: o, dir: UnitVec3::along(d) })
    };
    MODE.set(mode);
    SEEN.take();
    let run = |f: &mut dyn FnMut() -> Result<CurvedEvent<T>, crate::boolean::BooleanError>| {
        let bracket = geom_core::k_stats::Bracket::open();
        let event = f();
        (name(&event), bracket.finish())
    };
    let (lands, rec) = match pose {
        Pose::Steep { slope, top, vertex } => {
            let w = steep_rim_beside_a_walls_end(p, slope, top, vertex, tol);
            let (a, edge, inner, mut b, outer) = (w.inner, w.rim, w.wall, w.outer, w.face);
            let mut glue = GluedPairs::default();
            glue.one_sided.insert(
                (tagged(Operand::A, inner), tagged(Operand::B, outer)),
                CoverSide::Off(Sign::Negative),
            );
            let at = k(0.4) + p;
            let locus = geom::Line {
                origin: Point3::new(at.cos(), at.sin(), T::zero()),
                dir: UnitVec3::exact_z(),
            };
            glue.verified.loci.insert((inner, outer), crate::rim_wedge::Locus::Line(locus));
            let mut contacts = ContactAcc::default();
            run(&mut || {
                let x = (&a, Operand::A, edge);
                let event = super::curved_face_arm(
                    x.0, &mut b, x.1, a.proven_edge(edge), outer, &glue, &mut contacts, band, tol,
                )?;
                super::settled_on_locus(event, x, (&b, outer), &glue, band)
            })
        }
        Pose::Ring { slope, end } => {
            // The rim passes height zero at azimuth 0.4, rising `slope` a radian.
            let half = 0.3_f64;
            let tilt = slope / 0.2_f64.sin();
            let low = -tilt * (0.2_f64.cos() - half.cos());
            let mut a = Body::<T>::new();
            cyl_wall_sheet_tilted(
                &mut a, CylFrame::canonical(1.0), CylKey::OnSeed, (0.3, 0.9),
                (low, 0.3 * slope + 1.0), tilt, tol,
            );
            crate::pcurves::mint_pcurves(&mut a, tol).unwrap();
            let rim = a.edges().map(|(e, _)| e).find(|&e| {
                (a.proven_edge(e).certified())
                    .is_some_and(|c| matches!(c.carrier(), geom::Curve3::Ellipse(_)))
            });
            let mut b = Body::<T>::new();
            let f = cyl_wall_sheet(
                &mut b, CylFrame::canonical(1.0), (0.1, 0.4 + end), (-1.0, 1.0), tol,
            );
            let locus = geom::Curve3::circle(
                Point3::new(k(0.0), k(0.0), p),
                Vec3::new(k(0.0), k(0.0), k(1.0)),
                geom_core::Size::fixture(k(1.0)),
                Vec3::new(k(1.0), k(0.0), k(0.0)),
            );
            run(&mut || direct((&a, rim.unwrap()), (&b, f), &locus, band))
        }
        Pose::Arc { s, end } | Pose::Turn { s, end, .. } => {
            let mut a = Body::<T>::new();
            cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), (-0.3, 0.3), (0.0, 1.0), tol);
            let rim = a.edges().map(|(e, _)| e).find(|&e| {
                let (u, v) = a.edge_vertices(e).unwrap();
                [u, v].iter().all(|&w| {
                    let p = a.get_point(a.get_vertex(w).unwrap().point).unwrap();
                    p.z.middle().unwrap().abs() < 1e-3
                })
            });
            let b = brick::<T>((0.0, 2.0), (-1.0, end), (0.0, 1.0), tol);
            let f = face_on(&b, |p| p[2].abs() < 1e-3);
            let locus = if let Pose::Turn { gap, .. } = pose {
                let turn = k(s.asin()) + p;
                line(
                    Point3::new(k(1.0 + gap), k(0.0), k(0.0)),
                    Vec3::new(turn.sin(), turn.cos(), k(0.0)),
                )
            } else {
                line(
                    Point3::new(k(1.0) + p, k(0.0), k(0.0)),
                    Vec3::new(k(s), k((1.0 - s * s).sqrt()), k(0.0)),
                )
            };
            run(&mut || direct((&a, rim.unwrap()), (&b, f), &locus, band))
        }
        Pose::Spline { s, end } => {
            let mut a = brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
            let at = |a: &Body<T>, w| *a.get_point(a.get_vertex(w).unwrap().point).unwrap();
            let e = a.edges().map(|(e, _)| e).find(|&e| {
                let (u, v) = a.edge_vertices(e).unwrap();
                [u, v].iter().all(|&w| {
                    let p = at(&a, w);
                    p.x.middle().unwrap() > 0.5 && p.y.middle().unwrap() > 0.5
                })
            });
            let e = e.unwrap();
            let (u, v) = a.edge_vertices(e).unwrap();
            let (p0, p1) = (at(&a, u), at(&a, v));
            let rec = a.get_edge(e).unwrap();
            let [plus, minus] = [rec.he_plus, rec.he_minus]
                .map(|he| a.get_face(a.face_of_half_edge(he).unwrap()).unwrap().surface);
            let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let net = geom::NurbsCurve3::new(
                geom_core::spline::Knots::from(knots).map(T::from_f64).unwrap(), vec![p0, p1], vec![T::one(); 2],
            )
            .unwrap();
            let spec = geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::Intersection {
                    pair: geom_brep::SurfacePair::new(plus, minus),
                    selector: geom_brep::CurveSelector::Witness(p0.lerp(p1, k(0.5))),
                },
                carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(std::sync::Arc::new(net))),
                param_start: k(0.0),
                param_end: k(1.0),
            };
            a.set_edge_curve(e, spec, tol).unwrap();
            let b = brick::<T>((1.0, 2.0), (0.0, 2.0), (0.0, 0.5 + end), tol);
            let f = face_on(&b, |p| p[0] < 1.5);
            let locus = line(
                Point3::new(k(1.0), k(1.0) + p, k(0.5)),
                Vec3::new(k(0.0), k(s), k((1.0 - s * s).sqrt())),
            );
            run(&mut || direct((&a, e), (&b, f), &locus, band))
        }
    };
    MODE.set(0);
    let open = rec.escalations.iter().map(|e| format!("{}", e.source.predicate)).collect();
    Got { lands, open, verdicts: rec.verdicts, seen: SEEN.take() }
}

fn quiet<R>(f: impl FnOnce() -> R) -> Option<R> {
    std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).ok()
}
fn over(c: f64, w: f64) -> Interval {
    Interval::from_bounds(c - w, c + w)
}
fn secs() -> std::time::Duration {
    let s = std::env::var("REVIEW_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(40);
    std::time::Duration::from_secs(s)
}

/// E6: what each lane records, plain main, the head, and the head off the log.
#[test]
fn review_the_lanes_records() {
    let poses = [
        Pose::Steep { slope: 100.0, top: 2.5e-7, vertex: true },
        Pose::Steep { slope: 100.0, top: -2.5e-7, vertex: true },
        Pose::Steep { slope: 1.0, top: 0.1, vertex: false },
        Pose::Steep { slope: 1.0, top: -0.1, vertex: false },
        Pose::Steep { slope: 0.1, top: 0.1, vertex: false },
        Pose::Ring { slope: 1.0, end: 0.2 },
        Pose::Ring { slope: 0.01, end: 0.2 },
        Pose::Arc { s: 0.5, end: 0.2 },
        Pose::Spline { s: 0.5, end: 0.2 },
    ];
    for pose in poses {
        let Some(point) = quiet(|| read(0.0_f64, pose, 0)) else {
            println!("{pose:?}: does not build");
            continue;
        };
        let main = read(0.0_f64, pose, 1);
        println!(
            "{pose:?}\n   f64: {} open {:?}, {} verdicts; main's the same: {}",
            point.lands, point.open, point.verdicts.len(), point.verdicts == main.verdicts
        );
        for w in [0.0, 1e-13, 1e-11, 2.5e-10] {
            for mode in [1, 0] {
                let Some(b) = quiet(|| read(over(0.0, w), pose, mode)) else { continue };
                let first = (b.verdicts.iter().zip(&point.verdicts)).position(|(a, b)| a != b);
                let extra: Vec<_> = b.verdicts[point.verdicts.len().min(b.verdicts.len())..]
                    .iter().map(|v| format!("{}:{:?}:{:?}", v.predicate, v.sign, v.role)).collect();
                let at = first.map(|i| format!(
                    "{i}: f64 {}:{:?} box {}:{:?}",
                    point.verdicts[i].predicate, point.verdicts[i].sign,
                    b.verdicts[i].predicate, b.verdicts[i].sign
                ));
                println!(
                    "   +-{w:e} mode {mode}: {} open {:?} EQUAL {} ({} verdicts) first {at:?} extra {}",
                    b.lands, b.open, b.verdicts == point.verdicts, b.verdicts.len(), extra.len()
                );
            }
        }
    }
}

/// Claims 1, 3, 6: boxes against their members.
fn drive(tag: &str, seed: u64, mut draw: impl FnMut(&mut Rng) -> (Pose, f64, f64)) {
    std::panic::set_hook(Box::new(|_| {}));
    let mut rng = Rng::from_seed(seed);
    let from = std::time::Instant::now();
    let mut n: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown = 0;
    let mut worst = [0.0_f64; 2];
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    while from.elapsed() < secs() {
        let (pose, c, w) = draw(&mut rng);
        let boxes = [0_u8, 1].map(|m| quiet(|| read(over(c, w), pose, m)));
        let [Some(head), Some(main)] = boxes else {
            *n.entry("does not build".into()).or_default() += 1;
            continue;
        };
        *n.entry("boxes".into()).or_default() += 1;
        let mut us = vec![-1.0, -0.5, 0.0, 0.5, 1.0];
        us.extend((0..3).map(|_| rng.range(-1.0, 1.0)));
        let members: Vec<_> =
            us.iter().filter_map(|u| quiet(|| (*u, read(c + u * w, pose, 0)))).collect();
        for (what, b) in [("head", &head), ("main", &main)] {
            if !b.closed() {
                continue;
            }
            *n.entry(format!("{what} closed")).or_default() += 1;
            if let Some((u, m)) = members.iter().find(|(_, m)| m.closed() && m.lands != b.lands) {
                *n.entry(format!("{what} WRONG")).or_default() += 1;
                if what == "head" && shown < 5 {
                    shown += 1;
                    println!("{tag} HEAD WRONG {pose:?} c {c:e} w {w:e}: {} / {u} {}", b.lands, m.lands);
                }
            }
        }
        let agree = members.iter().all(|(_, m)| m.closed() && m.lands == main.lands);
        if main.closed() && !head.closed() && agree {
            *n.entry("main closed rightly, head open".into()).or_default() += 1;
        }
        for (own, found) in &head.seen {
            let Some(own) = own else {
                *n.entry("own: none".into()).or_default() += 1;
                continue;
            };
            let f = gap(*found, *own);
            worst[0] = worst[0].max(f);
            if f > zero {
                *n.entry("found place > eps from the places asked".into()).or_default() += 1;
            }
            if head.seen.len() == 1 {
                for (u, m) in &members {
                    if let [(Some(at), _)] = m.seen[..] {
                        let d = gap(at, *own);
                        worst[1] = worst[1].max(d);
                        if d > zero {
                            *n.entry("member's own OUTSIDE".into()).or_default() += 1;
                            if shown < 5 {
                                shown += 1;
                                println!("{tag} OUTSIDE by {d:e} {pose:?} c {c:e} w {w:e} u {u}");
                            }
                        }
                    }
                }
            }
        }
    }
    println!("{tag}: {n:#?}\n worst found-to-asked {:e}, member-to-asked {:e}", worst[0], worst[1]);
}

/// The face's end, some slides off, and the box's centre and half width.
fn near(rng: &mut Rng, sine: f64) -> (f64, f64, f64) {
    let slide = rng.log_uniform(1e-10, 1e-5);
    let w = slide * sine;
    let c = rng.range(-3.0, 3.0) * w;
    let far = if rng.below(2) == 0 { rng.range(-3.0, 3.0) } else { rng.range(-40.0, 40.0) };
    (c / sine + far * slide, c, w)
}
#[test]
fn review_drive_steep() {
    drive("steep", 1, |rng| {
        let slope = rng.log_uniform(1.0, 3000.0);
        let (top, c, w) = near(rng, 1.0 / slope);
        (Pose::Steep { slope, top, vertex: rng.below(4) != 0 }, c, w)
    });
}
#[test]
fn review_drive_ring() {
    drive("ring", 2, |rng| {
        let slope = rng.log_uniform(1e-4, 1.0);
        let (end, c, w) = near(rng, slope);
        (Pose::Ring { slope, end }, c, w)
    });
}
#[test]
fn review_drive_arc() {
    drive("arc", 3, |rng| {
        let s = rng.log_uniform(1e-4, 1.0);
        let (end, c, w) = near(rng, s);
        (Pose::Arc { s, end: -end }, c, w)
    });
}
#[test]
fn review_drive_spline() {
    drive("spline", 4, |rng| {
        let s = rng.log_uniform(1e-4, 1.0);
        let (end, c, w) = near(rng, s);
        (Pose::Spline { s, end: -end }, c, w)
    });
}

/// Claim 2: the ruling beside the rim's own end (azimuth 0.3), off it by
/// 1e-10 to 1e-2 either way, the face far past it.
#[test]
fn review_beside_the_edges_end() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut rng = Rng::from_seed(5);
    let from = std::time::Instant::now();
    let mut n: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown = 0;
    while from.elapsed() < secs() {
        let slope = rng.log_uniform(0.5, 100.0);
        let off = rng.log_uniform(1e-10, 1e-2) * if rng.below(4) == 0 { -1.0 } else { 1.0 };
        let w = off.abs().min(1e-7) * rng.log_uniform(1e-3, 3.0);
        let (pose, c) = (Pose::Steep { slope, top: 45.0, vertex: false }, -0.1 + off);
        let boxes = [0_u8, 1].map(|m| quiet(|| read(over(c, w), pose, m)));
        let [Some(head), Some(main)] = boxes else { continue };
        let members: Vec<_> = [-1.0, -0.5, 0.0, 0.5, 1.0]
            .iter().filter_map(|u| quiet(|| read(c + u * w, pose, 0))).collect();
        let say = |g: &Got| format!("{}{}", g.lands, if g.open.is_empty() { "" } else { "+open" });
        let mut all: Vec<_> = members.iter().map(say).collect();
        all.dedup();
        let key = format!("head {} main {} members {}", say(&head), say(&main), all.join(","));
        let differ = head.open.is_empty() && head.lands != "Err"
            && members.iter().any(|m| m.open.is_empty() && m.lands != head.lands);
        if differ && shown < 6 {
            shown += 1;
            println!("DIFFER slope {slope:e} off {off:e} w {w:e}: {key}");
        }
        *n.entry(key).or_default() += 1;
    }
    println!("{n:#?}");
}

/// Claim 5: at `f64` the head and plain main answer and record alike.
#[test]
fn review_f64_answers_as_main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut rng = Rng::from_seed(6);
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let from = std::time::Instant::now();
    let (mut n, mut lands, mut logs, mut worst) = ([0; 4], 0, 0, 0.0_f64);
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    while from.elapsed() < secs() {
        let which = rng.below(4) as usize;
        let sine = rng.log_uniform(1e-4, 1.0);
        let end = if rng.below(3) == 0 { rng.range(0.98, 1.02) } else { rng.range(0.0, 12.0) }
            * if rng.below(2) == 0 { eps } else { -eps };
        let pose = match which {
            0 => Pose::Steep { slope: 1.0 / sine.max(3e-3), top: end, vertex: rng.below(2) == 0 },
            1 => Pose::Ring { slope: sine, end },
            2 => Pose::Arc { s: sine, end },
            _ => Pose::Spline { s: sine, end },
        };
        let c = rng.range(-1.0, 1.0) * eps * sine;
        let Some((h, m)) = quiet(|| (read(c, pose, 0), read(c, pose, 1))) else { continue };
        n[which] += 1;
        *by.entry(format!("{which} {}{}", h.lands, if h.open.is_empty() { "" } else { "+open" }))
            .or_default() += 1;
        for (own, found) in &h.seen {
            worst = own.map_or(worst, |own| worst.max(gap(own, *found)));
        }
        if h.lands != m.lands || h.open != m.open {
            lands += 1;
            if lands < 6 {
                println!("F64 DIFFERS {pose:?} c {c:e}: head {} {:?} main {} {:?}", h.lands, h.open, m.lands, m.open);
            }
        }
        logs += usize::from(h.verdicts != m.verdicts);
    }
    println!("f64 eps {eps:e}: {n:?} poses, {lands} answer otherwise, {logs} record otherwise, own to found at most {:e} eps\n{by:#?}", worst / eps);
}

fn env(name: &str, or: (f64, f64)) -> (f64, f64) {
    let Ok(v) = std::env::var(name) else { return or };
    let (a, b) = v.split_once(':').unwrap();
    (a.parse().unwrap(), b.parse().unwrap())
}

/// The drives again, every range from the environment, so that one build
/// answers any follow-up: `RV_POSE` steep|arc|ring|spline, `RV_SINE`, `RV_SLIDE`
/// (metres, log), `RV_FAR` (the end's distance in slides, either side), `RV_OFF`
/// (the centre, in half widths), `RV_HEAD` (the mode read as the head),
/// `RV_SEED`. Prints, by the end's distance in slides, what closed.
#[test]
fn review_focused() {
    std::panic::set_hook(Box::new(|_| {}));
    let which = std::env::var("RV_POSE").unwrap_or_else(|_| "steep".into());
    let head_mode: u8 = std::env::var("RV_HEAD").ok().map_or(0, |m| m.parse().unwrap());
    let seed = std::env::var("RV_SEED").ok().map_or(11, |m| m.parse().unwrap());
    let sine = env("RV_SINE", (1.0 / 300.0, 1.0 / 50.0));
    let slide = env("RV_SLIDE", (1e-8, 1e-7));
    let far = env("RV_FAR", (0.0, 1.5));
    let off = env("RV_OFF", (0.0, 0.0));
    let mut rng = Rng::from_seed(seed);
    let from = std::time::Instant::now();
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    // boxes; head closed, wrong; main closed, wrong; lost though right
    let mut bins: BTreeMap<String, [usize; 6]> = BTreeMap::new();
    let (mut pairs, mut outside, mut worst, mut found_off) = (0, 0, 0.0_f64, 0.0_f64);
    let (mut none, mut undecided, mut shown) = (0, 0, 0);
    let mut panics: BTreeMap<String, usize> = BTreeMap::new();
    let (mut like, mut unlike, mut far_found, mut asked) = ([0; 2], [0; 2], 0, 0);
    let mut why: BTreeMap<String, usize> = BTreeMap::new();
    while from.elapsed() < secs() {
        let s = rng.log_uniform(sine.0, sine.1);
        let sl = rng.log_uniform(slide.0, slide.1);
        let turn_gap = rng.range(-0.95, 0.95) * zero;
        // Turning, a crossing at gap/s moves by gap/s^2 for each radian.
        let w = if which == "turn" { rng.log_uniform(1e-3, 0.3) * s } else { sl * s };
        let side = if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let c = rng.range(off.0, off.1 + 1e-300) * w;
        let d = rng.range(far.0, far.1);
        let end = c / s + side * d * sl;
        let pose = match &*which {
            "steep" => Pose::Steep { slope: 1.0 / s, top: end, vertex: true },
            "ring" => Pose::Ring { slope: s, end },
            "arc" => Pose::Arc { s, end: -end },
            "turn" => Pose::Turn { s, end: -end, gap: turn_gap },
            _ => Pose::Spline { s, end: -end },
        };
        let (Some(head), Some(main)) =
            (quiet(|| read(over(c, w), pose, head_mode)), quiet(|| read(over(c, w), pose, 1)))
        else {
            let kinds = [head_mode, 1].map(|m| quiet(|| read(over(c, w), pose, m)).is_none());
            *panics.entry(format!("head {} main {}", kinds[0], kinds[1])).or_insert(0) += 1;
            continue;
        };
        let mut us = vec![-1.0, -0.75, -0.5, 0.0, 0.5, 0.75, 1.0];
        us.extend((0..3).map(|_| rng.range(-1.0, 1.0)));
        let members: Vec<_> =
            us.iter().filter_map(|u| quiet(|| (*u, read(c + u * w, pose, 1)))).collect();
        let wrong = |b: &Got| b.closed() && members.iter().any(|(_, m)| m.closed() && m.lands != b.lands);
        // The whole record, box against each member that lands as it does.
        for (i, b) in [&head, &main].into_iter().enumerate() {
            if b.closed() {
                for (_, m) in members.iter().filter(|(_, m)| m.closed() && m.lands == b.lands) {
                    if m.verdicts == b.verdicts { like[i] += 1 } else { unlike[i] += 1 }
                }
            }
        }
        let step = (far.1 - far.0) / 8.0;
        let bin = bins.entry(format!("{:6.2}", far.0 + step * ((d - far.0) / step).floor())).or_default();
        bin[0] += 1;
        bin[1] += usize::from(head.closed());
        bin[2] += usize::from(wrong(&head));
        bin[3] += usize::from(main.closed());
        bin[4] += usize::from(wrong(&main));
        let agree = members.iter().all(|(_, m)| m.closed() && m.lands == main.lands);
        if main.closed() && !head.closed() && agree {
            bin[5] += 1;
            let first = head.open.first().cloned().unwrap_or_else(|| format!("nothing open: {}", head.lands));
            *why.entry(first).or_default() += 1;
        }
        if wrong(&head) && shown < 5 {
            shown += 1;
            println!("WRONG {pose:?} c {c:e} w {w:e} {}", head.lands);
        }
        if head.seen.is_empty() && main.closed() { undecided += 1; }
        for (own, found) in &head.seen {
            let Some(own) = own else { none += 1; continue };
            asked += 1;
            found_off = found_off.max(gap(*found, *own));
            if gap(*found, *own) > zero {
                far_found += 1;
                if far_found < 4 { println!("FOUND FAR {:e} {pose:?} c {c:e} w {w:e}", gap(*found, *own)); }
            }
            for (_, m) in &members {
                // Main's members see nothing: read the member's own place here.
                let _ = m;
            }
            for u in &us {
                let Some(m) = quiet(|| read(c + u * w, pose, 0)) else { continue };
                if let [(Some(at), _)] = m.seen[..] {
                    pairs += 1;
                    let g = gap(at, *own);
                    worst = worst.max(g);
                    outside += usize::from(g > zero);
                }
            }
        }
    }
    println!("{which} head mode {head_mode} sine {sine:?} slide {slide:?} centre {off:?}");
    println!("end, slides off | boxes, head closed, head WRONG, main closed, main WRONG, right on main and open here");
    for (k, v) in bins { println!("{k} {v:?}"); }
    println!("members' own against the places asked: {pairs} pairs, {outside} outside by > eps, worst {worst:e}; found place off by {found_off:e}");
    println!("records: head like its members {} unlike {}; main {} / {}", like[0], unlike[0], like[1], unlike[1]);
    println!("places asked {asked}, found place > eps from them {far_found}; panics or no build {panics:?}");
    println!("no place proved {none}, undecided {undecided}; left open for {why:?}");
}

/// Claim 1 at the drive's own scalar, at the arm: `Sym<Interval>`, zero width
/// included, against `f64` members.
#[test]
fn review_records_at_sym() {
    type Boxed = geom_core::Sym<Interval>;
    let poses = [
        Pose::Steep { slope: 100.0, top: 2.5e-7, vertex: true },
        Pose::Steep { slope: 100.0, top: -2.5e-7, vertex: true },
        Pose::Steep { slope: 1.0, top: 0.1, vertex: false },
        Pose::Steep { slope: 1.0, top: -0.1, vertex: false },
        Pose::Steep { slope: 0.1, top: 0.1, vertex: false },
        Pose::Arc { s: 0.5, end: 0.2 },
        Pose::Arc { s: 0.05, end: 0.2 },
    ];
    for pose in poses {
        for w in [0.0, 1e-13, 1e-11, 1e-10, 2.5e-10] {
            let budget = geom_core::SymBudget { max_terms: 4096, max_degree: 128 };
            for mode in [0, 1] {
                let Some((b, _)) = quiet(|| {
                    geom_core::sym::with_session(budget, || {
                        let p = Boxed::param_over(
                            geom_core::ParamSymbol::new(test_utils::symbol_id("review_p")),
                            Interval::from_bounds(-w, w), -w, w,
                        );
                        read(p, pose, mode)
                    })
                }) else { println!("{pose:?} {w:e} mode {mode}: PANIC"); continue };
                let same = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|u| {
                    let m = read(u * w, pose, 0);
                    (m.lands == b.lands, m.verdicts == b.verdicts, m.open.is_empty())
                });
                println!("{pose:?} +-{w:e} mode {mode}: {} open {:?}; (lands, record, member closed) {same:?}",
                    b.lands, b.open.first());
            }
        }
    }
}
