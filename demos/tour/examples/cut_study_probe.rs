//! Review probe of PR 11416: the cut and the uncut plate's drives beside
//! each other, and each certified leaf against `f64` members of it.
//!
//! `cargo run --profile ci-tour --example cut_study_probe -- drive|whole`
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::collections::BTreeMap;
use std::time::Instant;

use demo_tour::plate::{Plate, RADIUS_SIGMA, SPACING_HALF_WIDTH, WEB, WEB_BOUND, cut_plate, plate};
use pncad::analysis::{
    AnalysisPolicy, BoxAxis, DriveConfig, ParamBoxVerdict, analyzed_box, drive, stackup,
};
use pncad::document::{
    CancelToken, DocEdit, EvalOptions, Evaluation, FreeValue, Stop, apply, evaluate,
};
use pncad::geom_core::Tol;

const VARS: [&str; 3] = ["half_spacing", "hole_a_r", "hole_b_r"];

fn leaf_box(p: &Plate, leaf: &pncad::analysis::ParamBox) -> [(f64, f64); 3] {
    VARS.map(|n| match leaf.axes().get(&p.doc.var_named(n).unwrap()) {
        Some(BoxAxis::Varying { lo, hi }) => (*lo, *hi),
        _ => (0.0, 0.0),
    })
}

/// The web and every built body's cells, at `offsets`.
fn member(
    p: &Plate,
    offsets: [f64; 3],
    tol: Tol,
) -> (f64, Vec<(usize, usize, usize, Vec<String>)>) {
    let nominal = [1.55e-3, 1.25e-3, 1.25e-3];
    let mut doc = p.doc.clone();
    for ((n, at), by) in VARS.into_iter().zip(nominal).zip(offsets) {
        doc = apply(
            &doc,
            &DocEdit::SetVarValue {
                var: doc.var_named(n).unwrap().into(),
                value: FreeValue::Continuous(at + by),
            },
            tol,
        )
        .unwrap()
        .doc;
    }
    let ev: Evaluation<f64> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    )
    .unwrap();
    let web = ev.reading(&doc, p.web).unwrap_or(f64::NAN);
    let cells = doc
        .ids()
        .into_iter()
        .filter_map(|id| {
            let framed = ev.value(id)?.payload.one_body()??;
            let body = pncad::export::body_in_space(framed, tol).unwrap();
            let mut kinds: Vec<String> = body
                .faces()
                .map(|(k, _)| match body.face_surface(k) {
                    Ok(s) => format!("{s:?}").chars().take(5).collect(),
                    Err(_) => "none".to_owned(),
                })
                .collect();
            kinds.sort();
            Some((
                body.faces().count(),
                body.edges().count(),
                body.vertices().count(),
                kinds,
            ))
        })
        .collect();
    (web, cells)
}

fn draw(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

fn study(name: &str, p: &Plate, max_leaves: usize, tol: Tol) -> ParamBoxVerdict {
    let analyzed = analyzed_box(&p.doc, &AnalysisPolicy::default());
    let started = Instant::now();
    let verdict = drive(
        &p.doc,
        &analyzed,
        &DriveConfig {
            max_leaves,
            parallel: max_leaves > 1,
            ..DriveConfig::default()
        },
        &Stop::default(),
        tol,
    )
    .unwrap();
    let mut why: BTreeMap<String, usize> = BTreeMap::new();
    for l in verdict.refused() {
        let s: String = format!("{:?}", l.reason).chars().take(230).collect();
        // Numbers off, so that like reasons count together.
        let s: String = s.chars().filter(|c| !c.is_ascii_digit()).collect();
        *why.entry(s).or_insert(0) += 1;
    }
    println!(
        "{name}: {:?} in {:.1} s",
        verdict.receipt(),
        started.elapsed().as_secs_f64()
    );
    let mut why: Vec<_> = why.into_iter().collect();
    why.sort_by_key(|w| core::cmp::Reverse(w.1));
    for (s, n) in why.iter().take(4) {
        println!("  {n} x {s}");
    }
    verdict
}

fn main() {
    let tol = Tol::witness();
    let mode = std::env::args().nth(1).unwrap();
    if mode == "whole" {
        for s in [0.6, 0.62, 0.625, 0.64, 0.65] {
            for (name, of) in [("cut", cut_plate as fn(_, _, _, _) -> _), ("uncut", plate)] {
                let p: Plate = of(SPACING_HALF_WIDTH * s, RADIUS_SIGMA * s, WEB_BOUND, tol);
                study(&format!("eps {:e} whole {s} {name}", tol.eps()), &p, 1, tol);
            }
        }
        return;
    }
    let cut = cut_plate(SPACING_HALF_WIDTH, RADIUS_SIGMA, WEB_BOUND, tol);
    let uncut = plate(SPACING_HALF_WIDTH, RADIUS_SIGMA, WEB_BOUND, tol);
    let (vu, vc) = (
        study("uncut", &uncut, 512, tol),
        study("cut", &cut, 512, tol),
    );
    let boxes = |p: &Plate, v: &ParamBoxVerdict| {
        let mut b: Vec<_> = v
            .certified()
            .iter()
            .map(|l| leaf_box(p, &l.box_).map(|(a, b)| (a.to_bits(), b.to_bits())))
            .collect();
        b.sort();
        b
    };
    println!(
        "certified boxes the same set, bit for bit: {}",
        boxes(&cut, &vc) == boxes(&uncut, &vu)
    );
    let hull = |p: &Plate, v: &ParamBoxVerdict| {
        let analyzed = analyzed_box(&p.doc, &AnalysisPolicy::default());
        let r = stackup(
            &p.doc,
            p.web,
            &analyzed,
            v,
            None,
            true,
            None,
            &Stop::default(),
            tol,
        )
        .unwrap();
        (r.worst_case.lo, r.worst_case.hi)
    };
    let (hc, hu) = (hull(&cut, &vc), hull(&uncut, &vu));
    println!("stackup cut {hc:?} uncut {hu:?}");
    let (_, nominal) = member(&cut, [0.0; 3], tol);
    println!(
        "nominal cells {:?}",
        nominal.iter().map(|c| (c.0, c.1, c.2)).collect::<Vec<_>>()
    );
    let leaves: Vec<[(f64, f64); 3]> = vc
        .certified()
        .iter()
        .map(|l| leaf_box(&cut, &l.box_))
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let started = Instant::now();
    let parts: Vec<(usize, usize, usize, f64, f64, f64)> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..4)
            .map(|_| {
                scope.spawn(|| {
                    let (mut n, mut out, mut other) = (0, 0, 0);
                    let (mut lo, mut hi, mut off) = (f64::INFINITY, f64::NEG_INFINITY, 0.0_f64);
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(b) = leaves.get(i) else { break };
                        let mut seed = i as u64 * 7919 + 1;
                        for k in 0..20 {
                            // The eight corners, then draws.
                            let at = core::array::from_fn(|a| {
                                let t = if k < 8 {
                                    f64::from((k >> a) & 1)
                                } else {
                                    draw(&mut seed)
                                };
                                b[a].0 + (b[a].1 - b[a].0) * t
                            });
                            let (web, cells) = member(&cut, at, tol);
                            n += 1;
                            let affine = WEB + 2.0 * at[0] - at[1] - at[2];
                            off = off.max((web - affine).abs());
                            // Bounds are outward-rounded, `web` is `f64`.
                            if !(web >= hc.0 - 1e-15 && web <= hc.1 + 1e-15) {
                                out += 1;
                            }
                            if cells != nominal {
                                other += 1;
                            }
                            lo = lo.min(web);
                            hi = hi.max(web);
                        }
                    }
                    (n, out, other, lo, hi, off)
                })
            })
            .collect();
        hands.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let n: usize = parts.iter().map(|p| p.0).sum();
    let out: usize = parts.iter().map(|p| p.1).sum();
    let other: usize = parts.iter().map(|p| p.2).sum();
    let lo = parts.iter().fold(f64::INFINITY, |a, p| a.min(p.3));
    let hi = parts.iter().fold(f64::NEG_INFINITY, |a, p| a.max(p.4));
    let off = parts.iter().fold(0.0_f64, |a, p| a.max(p.5));
    println!(
        "{n} members of {} leaves in {:.1} s: {out} webs outside the hull, {other} with other \
         cells; webs [{lo:e}, {hi:e}], farthest from the affine web {off:e}",
        leaves.len(),
        started.elapsed().as_secs_f64()
    );
}
