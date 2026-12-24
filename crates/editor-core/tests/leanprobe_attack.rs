//! REVIEW PROBE (never merged): the two bounds of a face's run against
//! the run measured in `leanprobe_truth.rs`, at `f64` and at the interval
//! scalar, and the set of leans against this file's own reading of the
//! rule.
#![allow(clippy::all, clippy::pedantic, dead_code)]

use editor_core::{BooleanValue, ValuePayload};
use geom::{Surface, SurfaceKind};
use geom_core::{Band, Interval, Point3, Tol, UnitVec3, Vec3};
use topo::query::face_lean;

use crate::truth::{FaceMesh, face_meshes};
use crate::zoo::{at_rest, eval, eval_boxed, global_pulls, unit, zoo};

/// The ends of an interval, read off its `Debug`.
pub fn ends(x: &Interval) -> (f64, f64) {
    let text = format!("{x:?}");
    let grab = |key: &str| {
        let from = text.find(key).map(|i| i + key.len());
        from.and_then(|i| {
            let rest = &text[i..];
            let end = rest.find([',', ' ', '}']).unwrap_or(rest.len());
            rest[..end].parse::<f64>().ok()
        })
        .unwrap_or(f64::NAN)
    };
    (grab("lo: "), grab("hi: "))
}

fn boxed_unit(v: Vec3<f64>, band: Band) -> UnitVec3<Interval> {
    let of = |x: f64| <Interval as geom_core::Real>::from_f64(x);
    UnitVec3::new(
        Vec3::new(of(v.x), of(v.y), of(v.z)),
        topo::PoseQueryRead::UnitNorm,
        band,
    )
    .unwrap()
}

/// Pulls through and beside the silhouette at points of the face, along
/// its rulings and its axis, and all round.
fn pulls_for(f: &FaceMesh, round: u32) -> Vec<Vec3<f64>> {
    let mut pulls = global_pulls(round);
    let axis = f.surface.frame().map(|fr| (fr.origin(), fr.axis()));
    let count = f.verts.len();
    let picks: usize = std::env::var("ATTACK_VERTS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3);
    for i in (0..picks)
        .map(|k| (k * (count - 1)) / picks.max(2).saturating_sub(1).max(1))
        .map(|i| i.min(count - 1))
    {
        let x = f.verts[i];
        let Some(n) = f.normal(x) else { continue };
        let k = if n.x.abs() < 0.6 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let t1 = n.cross(k);
        let t1 = t1 * (1.0 / t1.norm());
        let t2 = n.cross(t1);
        let mut dirs = vec![t1, t2, (t1 + t2) * 0.5_f64.sqrt()];
        if let Some((o, a)) = axis {
            // The axis's part along the surface, and a cone's ruling.
            let along = a - n * a.dot(n);
            if along.norm() > 1e-6 {
                dirs.push(along * (1.0 / along.norm()));
            }
            if matches!(f.surface, Surface::Cone { .. }) && (x - o).norm() > 1e-9 {
                dirs.push((x - o) * (1.0 / (x - o).norm()));
            }
            for tilt in [1e-6_f64, 1e-3, 0.1, 0.5] {
                let v = a * tilt.cos() + t1 * tilt.sin();
                pulls.push(v * (1.0 / v.norm()));
            }
            pulls.push(a);
            pulls.push(-a);
        }
        for d in dirs {
            for a in [0.0_f64, 1e-7, -1e-7, 1e-4, -1e-4, 1e-2, -1e-2, 0.2, -0.2] {
                let v = d * a.cos() + n * a.sin();
                pulls.push(v * (1.0 / v.norm()));
                pulls.push(-(v * (1.0 / v.norm())));
            }
        }
        pulls.push(n);
    }
    pulls
}

fn boxed_body<'a>(
    evi: &'a editor_core::Evaluation<Interval>,
    at: editor_core::RecipeNodeId,
) -> Option<&'a topo::Body<Interval>> {
    match evi.value(at).map(|v| &v.payload) {
        Some(ValuePayload::Body(b)) => Some(b.body()),
        Some(ValuePayload::Boolean(BooleanValue::Body { body, .. })) => Some(body.body()),
        _ => None,
    }
}

#[derive(Default)]
struct Count {
    ways: usize,
    leans: usize,
    not: usize,
    undecided: usize,
    above_under: usize,
    below_over: usize,
    wrong: usize,
    refuse_clear: usize,
    scalars: usize,
    boxed_bad: usize,
    worst_above: f64,
    worst_below: f64,
}

/// **Both bounds against the measured run**, at both scalars.
///
/// `ZOO_ONLY` narrows the bodies, `ATTACK_CHORDAL` sets the mesh (1e-3),
/// `ATTACK_ROUND` the pulls all round (30), `ATTACK_NO_BOXED` leaves the
/// interval scalar out.
#[test]
fn both_bounds_against_the_measured_run() {
    let band = Band::linear(Tol::witness()).unwrap();
    let t = Tol::witness().get();
    let (eps, k_eps) = (t.eps, t.k * t.eps);
    let only = std::env::var("ZOO_ONLY").ok();
    let chordal: f64 = std::env::var("ATTACK_CHORDAL")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1e-3);
    let round: u32 = std::env::var("ATTACK_ROUND")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(30);
    let with_boxed = std::env::var("ATTACK_NO_BOXED").is_err();
    let mut lines = Vec::new();
    let mut totals = Count::default();
    for (name, build) in zoo() {
        if only.as_ref().is_some_and(|o| !name.contains(o.as_str())) {
            continue;
        }
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (doc, at) = build();
            let ev = eval(&doc);
            at_rest(&ev, at).is_some().then_some((doc, at, ev))
        }));
        let Ok(Some((doc, at, ev))) = made else {
            println!("ATTACK {name}: SKIPPED (did not build)");
            continue;
        };
        let started = std::time::Instant::now();
        let body = at_rest(&ev, at).unwrap();
        let evi = with_boxed.then(|| eval_boxed(&doc));
        let boxed = evi.as_ref().and_then(|evi| boxed_body(evi, at));
        let Ok(meshes) =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| face_meshes(body, chordal)))
        else {
            println!("ATTACK {name}: SKIPPED (did not tessellate)");
            continue;
        };
        let polygonal = meshes.iter().all(|f| f.kind == SurfaceKind::Plane);
        let small = name.starts_with("micro") || name.starts_with("low-wall");
        for f in &meshes {
            let plane = f.kind == SurfaceKind::Plane;
            if (small && !plane)
                || (plane && std::env::var("ATTACK_NO_PLANES").is_ok())
                || (!plane && std::env::var("ATTACK_ONLY_PLANES").is_ok())
            {
                continue;
            }
            let mut c = Count::default();
            let h = f.diam / 300.0;
            let slack = 4.0 * chordal;
            // What the measured run may be out by, each way.
            let out = if plane {
                if polygonal {
                    1e-9 * f.diam + 1e-13
                } else {
                    4.0 * (chordal * f.diam).sqrt()
                }
            } else {
                12.0 * chordal + 4.0 * h
            };
            let what = format!(
                "{name} {:?}{} {:?}",
                f.kind,
                if f.same_sense { "" } else { "~" },
                f.face
            );
            for p in pulls_for(f, round) {
                let pull = unit(p, band);
                let p = pull.get();
                let Ok(read) = face_lean(body, f.face, pull, band) else {
                    continue;
                };
                let read_boxed =
                    boxed.and_then(|b| face_lean(b, f.face, boxed_unit(p, band), band).ok());
                for (way, run, e) in [("with", read.with, p), ("against", read.against, -p)] {
                    c.ways += 1;
                    let most_sine = f
                        .verts
                        .iter()
                        .filter_map(|v| f.normal(*v))
                        .map(|n| n.dot(e))
                        .fold(f64::NEG_INFINITY, f64::max);
                    let (mut truth, mut from) = if plane {
                        (f.plane_run(e), f.verts[0])
                    } else {
                        f.run(
                            e,
                            std::env::var("ATTACK_STARTS")
                                .ok()
                                .and_then(|s| s.parse().ok())
                                .unwrap_or(24),
                            h,
                            slack,
                        )
                    };
                    let said = format!(
                        "{what} {way} pull [{:.9}, {:.9}, {:.9}] below {:e} above {:e}",
                        p.x, p.y, p.z, run.below, run.above
                    );
                    if run.above < truth * 0.98 - out {
                        c.above_under += 1;
                        lines.push(format!(
                            "ABOVE-UNDER {said} measured {truth:e} from {from:?} most-sine {most_sine:.6}"
                        ));
                    }
                    if run.below > truth * 1.03 + out && !plane {
                        // Measured again from every vertex, finer.
                        let again = f.run(e, 4000, h * 0.5, slack);
                        if again.0 > truth {
                            (truth, from) = again;
                        }
                    }
                    if run.below > truth * 1.03 + out {
                        c.below_over += 1;
                        lines.push(format!(
                            "BELOW-OVER x{:.3} {said} measured {truth:e} most-sine {most_sine:.6}",
                            run.below / truth
                        ));
                    }
                    if truth > 0.0 {
                        c.worst_below = c.worst_below.max(run.below / truth);
                        if c.worst_above == 0.0 || run.above / truth < c.worst_above {
                            c.worst_above = run.above / truth;
                        }
                    }
                    let d = if run.below >= k_eps {
                        c.leans += 1;
                        if truth + out < eps {
                            c.wrong += 1;
                            lines.push(format!("WRONG-LEANS {said} measured {truth:e}"));
                        }
                        1
                    } else if run.above <= eps {
                        c.not += 1;
                        if truth - out > k_eps {
                            c.wrong += 1;
                            lines.push(format!("WRONG-NOT {said} measured {truth:e}"));
                        }
                        -1
                    } else {
                        c.undecided += 1;
                        if plane && polygonal && !(truth > 0.5 * eps && truth < 2.0 * k_eps) {
                            lines.push(format!(
                                "REFUSE-OUT-OF-BAND {said} measured {truth:e} most-sine {most_sine:.6}"
                            ));
                        } else if plane && polygonal {
                            lines.push(format!("REFUSE-IN-BAND {said} measured {truth:e}"));
                        }
                        if truth > 50.0 * out.max(k_eps) || most_sine < -0.05 {
                            c.refuse_clear += 1;
                            lines.push(format!(
                                "REFUSE-CLEAR {said} measured {truth:e} most-sine {most_sine:.6}"
                            ));
                        }
                        0
                    };
                    if let Some(rb) = &read_boxed {
                        let rb = if way == "with" { rb.with } else { rb.against };
                        let ((bl, bh), (al, ah)) = (ends(&rb.below), ends(&rb.above));
                        let db = if bl >= k_eps {
                            1
                        } else if ah <= eps {
                            -1
                        } else {
                            0
                        };
                        if db != d {
                            c.scalars += 1;
                            lines.push(format!(
                                "SCALARS {said} interval below [{bl:e}, {bh:e}] above [{al:e}, {ah:e}]"
                            ));
                        }
                        if !(bl <= truth * 1.03 + out) || !(ah >= truth * 0.98 - out) {
                            c.boxed_bad += 1;
                            lines.push(format!(
                                "BOXED-BOUND {said} interval below [{bl:e}, {bh:e}] above [{al:e}, {ah:e}] measured {truth:e}"
                            ));
                        }
                    }
                }
            }
            println!(
                "ATTACK {what:40} ways {:5} leans {:5} not {:5} undecided {:4} above-under {} below-over {} wrong {} refuse-clear {} scalars {} boxed-bad {} least above/run {:.3} most below/run {:.3}",
                c.ways,
                c.leans,
                c.not,
                c.undecided,
                c.above_under,
                c.below_over,
                c.wrong,
                c.refuse_clear,
                c.scalars,
                c.boxed_bad,
                c.worst_above,
                c.worst_below
            );
            totals.ways += c.ways;
            totals.leans += c.leans;
            totals.not += c.not;
            totals.undecided += c.undecided;
            totals.above_under += c.above_under;
            totals.below_over += c.below_over;
            totals.wrong += c.wrong;
            totals.refuse_clear += c.refuse_clear;
            totals.scalars += c.scalars;
            totals.boxed_bad += c.boxed_bad;
        }
        println!("ATTACK {name}: {:.1}s", started.elapsed().as_secs_f64());
    }
    let mut seen: std::collections::BTreeMap<String, usize> = Default::default();
    for line in &lines {
        let key: String = line.split(' ').take(5).collect::<Vec<_>>().join(" ");
        let key = key
            .split(' ')
            .filter(|w| !w.starts_with('x'))
            .collect::<Vec<_>>()
            .join(" ");
        let n = seen.entry(key).or_default();
        *n += 1;
        if *n <= 6 {
            println!("{line}");
        }
    }
    for (key, n) in &seen {
        println!("ATTACK-CLASS {key}: {n}");
    }
    println!(
        "ATTACK TOTAL ways {} leans {} not {} undecided {} above-under {} below-over {} wrong {} refuse-clear {} scalars {} boxed-bad {}",
        totals.ways,
        totals.leans,
        totals.not,
        totals.undecided,
        totals.above_under,
        totals.below_over,
        totals.wrong,
        totals.refuse_clear,
        totals.scalars,
        totals.boxed_bad
    );
}

/// **Every set of leans, at both scalars, against the rule read here**:
/// a face is in or out where every lean its decided ways leave possible is
/// in the set or every one is out, and the selection refuses where some
/// face is neither. A face whose lean is not read is undecided both ways.
#[test]
fn every_set_of_leans_answers_by_the_rule() {
    use editor_core::{
        EntityKind, GeomPred, Lean, LeanSet, NamePat, SelectRefusal, Selector, StableName,
        all_faces, face_carrier_kind, select_where,
    };
    let band = Band::linear(Tol::witness()).unwrap();
    let t = Tol::witness().get();
    let (eps, k_eps) = (t.eps, t.k * t.eps);
    let only = std::env::var("ZOO_ONLY").ok();
    let selector = Selector::of(NamePat::of_kind(EntityKind::Face));
    let ways = |lean: Lean| match lean {
        Lean::With => [true, false],
        Lean::Against => [false, true],
        Lean::Parallel => [false, false],
        Lean::Both => [true, true],
    };
    let (mut bad, mut asked, mut refused, mut shown) = (Vec::new(), 0, 0, 0);
    for (name, build) in zoo() {
        if only.as_ref().is_some_and(|o| !name.contains(o.as_str())) {
            continue;
        }
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (doc, at) = build();
            let ev = eval(&doc);
            at_rest(&ev, at).is_some().then_some((doc, at, ev))
        }));
        let Ok(Some((doc, at, ev))) = made else {
            continue;
        };
        let evi = eval_boxed(&doc);
        let body = at_rest(&ev, at).unwrap();
        let table = ev.table_at(at).unwrap();
        let key_of = |n: &StableName| match table.lookup(n) {
            Some(editor_core::names::Entry::Unique(found)) => match found.key {
                editor_core::names::EntityKey::Face(k) => Some(k),
                _ => None,
            },
            _ => None,
        };
        let names = all_faces(&ev, at);
        for pull in &names {
            if face_carrier_kind(&ev, at, pull) != Ok(SurfaceKind::Plane) {
                continue;
            }
            let Some(pk) = key_of(pull) else { continue };
            let (surface, same) = topo::readback::face_stored_surface(body, pk).unwrap();
            let a = surface.frame().unwrap().axis();
            let e = unit(if same { a } else { -a }, band);
            // What each face is known to lean, each way.
            let known: Vec<(StableName, [Option<bool>; 2])> = names
                .iter()
                .map(|n| {
                    let k = key_of(n).unwrap();
                    let known = match face_lean(body, k, e, band) {
                        Ok(read) => [read.with, read.against].map(|run| {
                            if run.below >= k_eps {
                                Some(true)
                            } else if run.above <= eps {
                                Some(false)
                            } else {
                                None
                            }
                        }),
                        Err(_) => [None, None],
                    };
                    (n.clone(), known)
                })
                .collect();
            for bits in 0u8..16 {
                let set = LeanSet::of(
                    Lean::ALL
                        .into_iter()
                        .enumerate()
                        .filter(|(i, _)| bits & (1 << i) != 0)
                        .map(|(_, l)| l),
                );
                // The rule, read here.
                let mut want: Result<Vec<StableName>, ()> = Ok(Vec::new());
                for (n, known) in &known {
                    let possible: Vec<bool> = Lean::ALL
                        .into_iter()
                        .enumerate()
                        .filter(|(_, l)| (0..2).all(|w| known[w].is_none_or(|k| k == ways(*l)[w])))
                        .map(|(i, _)| bits & (1 << i) != 0)
                        .collect();
                    if possible.iter().all(|b| *b) {
                        if let Ok(v) = &mut want {
                            v.push(n.clone());
                        }
                    } else if possible.iter().any(|b| *b) {
                        want = Err(());
                    }
                }
                let rule = [GeomPred::FaceLean {
                    pull: pull.clone(),
                    leans: set,
                }];
                let got = select_where(
                    &ev,
                    at,
                    &selector,
                    &rule,
                    &doc.var_env::<f64>(),
                    Tol::witness(),
                );
                let goti = select_where(
                    &evi,
                    at,
                    &selector,
                    &rule,
                    &doc.var_env::<Interval>(),
                    Tol::witness(),
                );
                asked += 1;
                let same_rule = match (&got, &want) {
                    (Ok(a), Ok(b)) => {
                        let (mut a, mut b) = (a.clone(), b.clone());
                        a.sort();
                        b.sort();
                        a == b
                    }
                    (Err(_), Err(())) => true,
                    _ => false,
                };
                let same_scalar = match (&got, &goti) {
                    (Ok(a), Ok(b)) => a == b,
                    (Err(_), Err(_)) => true,
                    _ => false,
                };
                if !same_rule || !same_scalar {
                    bad.push(format!(
                        "SET-BAD {name} set {set:?} rule-agrees {same_rule} scalars-agree {same_scalar}: f64 {:?} interval {:?} rule {:?}",
                        got.as_ref().map(Vec::len).map_err(|e| format!("{e}").chars().take(120).collect::<String>()),
                        goti.as_ref().map(Vec::len).map_err(|e| format!("{e}").chars().take(120).collect::<String>()),
                        want.as_ref().map(Vec::len)
                    ));
                }
                if let Err(e) = &got {
                    refused += 1;
                    if shown < 12 && (bits == 1 || bits == 10) {
                        shown += 1;
                        println!("REFUSAL {name} set {set:?}:\n    {e}\n    {e:?}");
                    }
                    if bits == 0 || bits == 15 {
                        bad.push(format!(
                            "SET-BAD {name}: the empty or the full set refused: {e}"
                        ));
                    }
                }
            }
        }
    }
    for line in bad.iter().take(60) {
        println!("{line}");
    }
    println!("SETS: asked {asked}, refused {refused}, bad {}", bad.len());
    assert!(bad.is_empty());
}
