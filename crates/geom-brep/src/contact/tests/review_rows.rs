//! REVIEW ROWS for PR 10661 at fec243dca9, never merge.
#![allow(clippy::pedantic)]
use super::*;

/// One wall of degree `p` along `x ∈ [0, 1]` on `knots`, its row weighted by
/// `w`, stepping off by `side` in `y` and by `z` (each a middle and a half
/// width).
fn wall<T: Decide>(p_: usize, knots: &[f64], w: &[f64], side: f64, z: &[T]) -> geom::NurbsSurface<T> {
    let n = z.len();
    let last = knots.len() - 1;
    let run = |(i, &k): (usize, &f64)| {
        let m = if i == 0 || i == last { p_ + 1 } else { 1 };
        (c(k), core::num::NonZeroUsize::new(m).unwrap())
    };
    let along = geom_core::spline::Knots::new(knots.iter().enumerate().map(run).collect(), p_).unwrap();
    let x = greville(p_, knots);
    let control = (0..n)
        .flat_map(|i| [p([x[i], 0.0, 0.0]), Point3::new(c(x[i]), c(side), z[i])])
        .collect();
    let weights = (0..n).flat_map(|i| [c(w[i]), c(w[i])]).collect();
    geom::NurbsSurface::new(along, Strip::degree_one(&[0.0, 1.0]), control, weights).unwrap()
}

fn greville(p_: usize, knots: &[f64]) -> Vec<f64> {
    let mut full = vec![knots[0]; p_];
    full.extend(knots);
    full.extend(vec![knots[knots.len() - 1]; p_]);
    (0..knots.len() - 1 + p_).map(|i| full[i + 1..=i + p_].iter().sum::<f64>() / p_ as f64).collect()
}

/// What two walls read along the first's own row, and the record.
fn read_walls<T: Decide>(a: &geom::NurbsSurface<T>, b: &geom::NurbsSurface<T>, line_edge: bool, arm: f64) -> Option<(String, Vec<String>, Vec<String>)> {
    let carrier: Curve3<T> = if line_edge {
        Curve3::line(p([0.0; 3]), geom_core::UnitVec3::exact_x())
    } else {
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                a.knot_values_u().clone(),
                a.control().iter().step_by(2).copied().collect(),
                a.weights().iter().step_by(2).copied().collect(),
            )
            .unwrap(),
        ))
    };
    let span = (T::zero(), T::one());
    let image = || crate::Pcurve::iso_row(T::zero(), span, span);
    let (sa, sb) = (Surface::Nurbs(std::sync::Arc::new(a.clone())), Surface::Nurbs(std::sync::Arc::new(b.clone())));
    let cert = |s: &Surface<T>| crate::PcurveCache::certify(image(), span.0, span.1, &carrier, s, band()).ok();
    let (ha, hb) = (cert(&sa)?, cert(&sb)?);
    let arm = geom_core::test_support::fixture_lever(c(arm));
    let bracket = geom_core::k_stats::Bracket::open();
    let got = contact_over(
        [(&sa, Some(&ha)), (&sb, Some(&hb))],
        &carrier,
        span,
        ContactArms { crossing: LazyArm::known(arm), touching: crate::ReachBounds::exact(arm) },
        band(),
    );
    let log = bracket.finish();
    let class = match got {
        None => "None".to_owned(),
        Some(Ok(Contact::Crossing(k))) => format!("{:?}", k.sign),
        Some(Ok(Contact::Touching)) => "Touching".to_owned(),
        Some(Ok(Contact::Mixed { .. })) => "Mixed".to_owned(),
        Some(Ok(Contact::Crossings { .. })) => "Crossings".to_owned(),
        Some(Err(e)) => format!("Err {:?}", e.predicate),
    };
    Some((
        class,
        log.verdicts.iter().map(|v| format!("{:?} {:?}", v.predicate, v.sign)).collect(),
        log.escalations.iter().map(|e| format!("{:?}", e.predicate())).collect(),
    ))
}

/// Question 3, a rational curve: one weight far from the others.
#[test]
fn review_a_weighted_edges_direction() {
    let knots = [0.0, 0.3, 0.7, 1.0];
    for degree in [1_usize, 2, 3] {
        let n = knots.len() - 1 + degree;
        for heavy in [1.0, 1e2, 1e3, 1e4, 1e5] {
            let mut w = vec![1.0; n];
            w[n / 2] = heavy;
            let a = wall::<f64>(degree, &knots, &w, 1.0, &vec![0.0; n]);
            let b = wall::<f64>(degree, &knots, &w, -1.0, &vec![0.7; n]);
            let t = wall::<f64>(degree, &knots, &w, -1.0, &vec![0.0; n]);
            let rd = |b| read_walls(&a, b, false, 1.0).map(|r| r.0);
            // At 1e5 either can be left unread, by the band in force.
            if heavy < 1e5 {
                assert_eq!(rd(&t).as_deref(), Some("Touching"), "degree {degree}, one weight {heavy:e}");
                assert_eq!(rd(&b).as_deref(), Some("Positive"), "degree {degree}, one weight {heavy:e}");
            }
        }
    }
}

/// Question 4: creases that close at an end, and open cuts, over a box of
/// heights and at its members: a definite class is the member's, and a
/// member that reads the box's class leaves its record.
#[test]
fn review_a_boxs_class_and_record_are_its_members() {
    let mut rng = test_utils::fuzz::start("review_closing_box");
    let e = band().zero();
    let rounds: usize = std::env::var("RN").ok().and_then(|s| s.parse().ok()).unwrap_or(1500);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for _ in 0..rounds {
        let degree = 1 + rng.below(3);
        let at = [0.5, 1e-6, 1.0 - 1e-6][rng.below(3)];
        let mk = |rng: &mut test_utils::fuzz::Rng| {
            let mut k = vec![0.0, 1.0];
            for _ in 0..rng.below(3) {
                k.push((at + rng.range(-12.0, 12.0) * e).clamp(2.0 * e, 1.0 - 2.0 * e));
            }
            if rng.below(2) == 0 { k.push(rng.range(0.1, 0.9)); }
            k.sort_by(f64::total_cmp);
            k.dedup_by(|a, b| (*a - *b).abs() < 1e-2 * e);
            k
        };
        let (ka, kb) = (mk(&mut rng), mk(&mut rng));
        let half = [0.0, rng.log_uniform(1e-3 * e, 10.0 * e), rng.log_uniform(1e-6, 1e-2)][rng.below(3)];
        let law = rng.below(5);
        let slope = rng.range(0.05, 1.0);
        let lift = [0.0, 0.0, rng.range(-3.0, 3.0) * e][rng.below(3)];
        let f = |x: f64| match law {
            0 => slope * x + lift,
            1 => slope * (1.0 - x) + lift,
            2 => slope * x * (1.0 - x) + lift,
            3 => slope,
            _ => lift,
        };
        let (xa, xb) = (greville(degree, &ka), greville(degree, &kb));
        let own: Vec<f64> = xb.iter().map(|_| rng.range(-1.0, 1.0)).collect();
        let a_z = vec![0.0; xa.len()];
        let member = |s: f64| {
            let z: Vec<f64> = xb.iter().zip(&own).map(|(&x, o)| f(x) + s * o * half).collect();
            read_walls::<f64>(&wall(degree, &ka, &vec![1.0; xa.len()], 1.0, &a_z), &wall(degree, &kb, &vec![1.0; xb.len()], -1.0, &z), true, 1.0)
        };
        let boxed_z: Vec<Interval> = xb.iter().map(|&x| Interval::from_bounds(f(x) - half, f(x) + half)).collect();
        let boxed = read_walls::<Interval>(
            &wall(degree, &ka, &vec![1.0; xa.len()], 1.0, &vec![Interval::from_f64(0.0); xa.len()]),
            &wall(degree, &kb, &vec![1.0; xb.len()], -1.0, &boxed_z),
            true,
            1.0,
        );
        let Some(boxed) = boxed else { *tally.entry("uncertified".into()).or_default() += 1; continue };
        let definite = |s: &str| matches!(s, "Positive" | "Negative" | "Touching");
        for s in [-1.0, 0.0, 1.0] {
            let Some(m) = member(s) else { continue };
            let what = match (definite(&boxed.0), boxed.0 == m.0, boxed.1 == m.1 && boxed.2 == m.2) {
                (true, true, true) => "definite, alike, one record",
                (true, true, false) => "definite, alike, RECORDS PART",
                (true, false, r) => if r { "WRONG CLASS ON ONE RECORD" } else { "definite, member reads otherwise" },
                (false, _, true) => "box undecided or mixed, one record",
                (false, _, false) => "box undecided or mixed",
            };
            *tally.entry(format!("{} {what}", if half == 0.0 { "no width:" } else { "wide:" })).or_default() += 1;
            if (matches!(what, "definite, alike, RECORDS PART" | "definite, member reads otherwise" | "WRONG CLASS ON ONE RECORD") || (half == 0.0 && what == "box undecided or mixed" && s == 0.0)) && shown < 12 {
                shown += 1;
                println!("{what}: law {law} degree {degree} half {half:e} lift {lift:e} at {at} member {s}\n  knots {:?} {:?}\n  box {boxed:?}\n  member {m:?}", ka, kb);
            }
        }
    }
    println!("{tally:#?}");
    assert!(tally.keys().all(|k| !k.contains("PART") && !k.contains("WRONG") && !k.contains("otherwise")), "{tally:?}");
}

/// REVIEW, red at fec243dca9 and green at 8b48500c20: **a smooth arc rim is read by an image nothing
/// certified**, as main reads it (`SideImage::of_edge` of a `Pcurve` there):
/// the arc rims' reader takes the walls' own copies and stands on no
/// certificate.
#[test]
fn review_an_arc_rim_by_a_derived_image() {
    let up = ring::<f64>((1.0, 1.0));
    let carrier = circle(0.0, 1.0);
    for (what, below) in [("the wall below", (1.0, -1.0)), ("the annulus", (2.0, 0.0))] {
        let other = ring::<f64>(below);
        let image = |s: &Surface<f64>| crate::edge_nurbs::pick_arc_rim(&carrier, (0.0, 1.0), s, band()).unwrap().unwrap();
        for certified in [true, false] {
            let side = |s: &Surface<f64>| {
                Some(if certified { crate::SideImage::of_edge(held(s, &carrier, image(s))) } else { crate::SideImage::derived(image(s)) })
            };
            // The wall below is turned to face as the one above does.
            let face = |surface, along| crate::SideFace { surface, sense: crate::FaceSense::of_same_sense(along) };
            let walk = crate::WedgeWalk::along_edge(face(&up, true), face(&other, below.1 == 0.0), &carrier, 0.0, 1.0)
                .on_charts(side(&up), side(&other))
                .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
            let reach = crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0));
            let got = crate::edge_wedge_over(&walk, reach, band());
            assert!(matches!(got, crate::WedgeVerdict::Seam { .. } | crate::WedgeVerdict::Crease { .. }), "{what}, certified {certified}: {got:?}");
        }
    }
}

/// Question 5: a seam read at a point where the edge has no tangent, or one
/// that is rounding.
#[test]
fn review_a_seam_at_a_point_with_no_tangent() {
    let e = band().zero();
    // Degree 2, its first two points one: `C′(0) = 0`.
    for nudge in [[0.0; 3], [0.0, 1e-17, 0.0], [0.0, 0.0, 1e-17], [1e-17, 0.0, 0.0]] {
        let row = [[0.0; 3], nudge, [1.0, 0.0, 0.0]];
        let curve = geom::NurbsCurve3::new(bezier(3), row.map(p).to_vec(), vec![1.0; 3]).unwrap();
        let carrier = Curve3::Nurbs(std::sync::Arc::new(curve));
        for own_row in [nudge, [0.9 * e, 0.0, 0.0], [0.5, 0.0, 0.0]] {
            let mk = |y: f64, z: f64| {
                let control = [[0.0; 3], own_row, [1.0, 0.0, 0.0]]
                    .iter()
                    .flat_map(|&q| [p(q), p([q[0], q[1] + y, q[2] + z])])
                    .collect();
                geom::NurbsSurface::new(bezier(3), bezier(2), control, vec![1.0; 6]).unwrap()
            };
            let (a, b, t) = (mk(1.0, 0.0), mk(-1.0, 0.7), mk(-1.0, 0.0));
            let image = crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
            let side = |chart| crate::SeamFace::Spline { chart, uv: (0.0, 0.0), allowance: None, row: EdgeOnRow::at(&image, &carrier, 0.0) };
            let read = |b| {
                let got = crate::classify_seam(
                    [side(&a), side(b)],
                    p([0.0; 3]),
                    Some(carrier.deriv(0.0)),
                    crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                    Some(crate::NurbsLane::<f64>::certified()),
                    band(),
                );
                format!("{got:?}").chars().take(110).collect::<String>()
            };
            // A wall whose row runs where the edge stands is not certified on it.
            if own_row != [0.5, 0.0, 0.0] {
                assert!(read(&b).starts_with("Err") && read(&t).starts_with("Err"), "{nudge:?}, {own_row:?}: {} {}", read(&b), read(&t));
            }
        }
    }
    let kept = crate::PcurveCache::certify(
        crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0)),
        0.0,
        1.0,
        &Curve3::Nurbs(std::sync::Arc::new(geom::NurbsCurve3::new(bezier(3), vec![p([0.0; 3]), p([0.0; 3]), p([1.0, 0.0, 0.0])], vec![1.0; 3]).unwrap())),
        &Surface::Nurbs(std::sync::Arc::new(geom::NurbsSurface::new(bezier(3), bezier(2), [[0.0; 3], [0.0; 3], [1.0, 0.0, 0.0]].iter().flat_map(|&q| [p(q), p([q[0], 1.0, 0.0])]).collect(), vec![1.0; 6]).unwrap())),
        band(),
    );
    assert!(kept.is_err(), "a carrier that stands still at its end is certified");
}

/// REVIEW, red at fec243dca9 and green at 8b48500c20: **a crease that closes at the edge's end is the
/// edge's crease with a knot within the band of that end too** (C7). The
/// sliver of a span before the knot holds no sine past the band and reads a
/// touch, where the piece past it reads a crossing; the edge is refused as
/// one that turns. Main leaves the sliver out and reads the crease where
/// both walls hold the knot.
#[test]
fn review_a_crease_that_closes_beside_a_knot_near_the_end() {
    let e = band().zero();
    let mut wrong = Vec::new();
    for near in [0.3, 0.9] {
        for both in [false, true] {
            for back in [false, true] {
                let turn = |k: Vec<f64>| if back { k.iter().rev().map(|x| 1.0 - x).collect() } else { k };
                let kb: Vec<f64> = turn(vec![0.0, near * e, 1.0]);
                let ka = if both { kb.clone() } else { vec![0.0, 1.0] };
                let z: Vec<f64> = kb.iter().map(|&x| if back { 1.0 - x } else { x }).collect();
                let a = wall::<f64>(1, &ka, &vec![1.0; ka.len()], 1.0, &vec![0.0; ka.len()]);
                let b = wall::<f64>(1, &kb, &vec![1.0; kb.len()], -1.0, &z);
                let got = read_walls(&a, &b, true, 1.0).unwrap().0;
                let (sa, sb) = (Surface::Nurbs(std::sync::Arc::new(a)), Surface::Nurbs(std::sync::Arc::new(b)));
                let carrier = Curve3::line(p([0.0; 3]), geom_core::UnitVec3::exact_x());
                let row = |s: &Surface<f64>| Some(crate::SideImage::of_edge(held(s, &carrier, crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0)))));
                let face = |surface| crate::SideFace { surface, sense: crate::FaceSense::ALONG };
                let walk = crate::WedgeWalk::along_edge(face(&sa), face(&sb), &carrier, 0.0, 1.0)
                    .on_charts(row(&sa), row(&sb))
                    .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
                let reach = crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0));
                let wedge = crate::edge_wedge_over(&walk, reach, band());
                println!("a knot {near} bands off, on both {both}, at the finish {back}: {got}; the wedge {wedge:?}");
                if got != "Positive" {
                    wrong.push((near, both, back, got));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// REVIEW, red at fec243dca9 and green at 8b48500c20: the same through the wedge fold, on walls smooth
/// across the knot, where main reads a crease. A wall of degree 1 has no arm
/// over its knot, so there the fold reads no class on either.
#[test]
fn review_the_fold_beside_a_knot_near_the_end() {
    let e = band().zero();
    for degree in [1_usize, 2, 3] {
        for near in [0.0, 0.3, 0.9] {
            let k = if near == 0.0 { vec![0.0, 1.0] } else { vec![0.0, near * e, 1.0] };
            let x = greville(degree, &k);
            let n = x.len();
            let a = wall::<f64>(degree, &k, &vec![1.0; n], 1.0, &vec![0.0; n]);
            let b = wall::<f64>(degree, &k, &vec![1.0; n], -1.0, &x);
            let got = read_walls(&a, &b, true, 1.0).unwrap().0;
            let (sa, sb) = (Surface::Nurbs(std::sync::Arc::new(a)), Surface::Nurbs(std::sync::Arc::new(b)));
            let carrier = Curve3::line(p([0.0; 3]), geom_core::UnitVec3::exact_x());
            let image = || crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
            let row = |s: &Surface<f64>| Some(crate::SideImage::of_edge(held(s, &carrier, image())));
            let face = |surface| crate::SideFace { surface, sense: crate::FaceSense::ALONG };
            let walk = crate::WedgeWalk::along_edge(face(&sa), face(&sb), &carrier, 0.0, 1.0)
                .on_charts(row(&sa), row(&sb))
                .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
            let reach = crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0));
            let whole = crate::edge_wedge_over(&walk, reach, band());
            assert!(
                degree == 1 || matches!(whole, crate::WedgeVerdict::Crease { .. }),
                "degree {degree}, a knot {near} bands off: {got}; {whole:?}"
            );
        }
    }
}

/// REVIEW: **what is not read of an edge is within the band of its ends**,
/// measured along it: walls with runs of knots at the ends and inside, the
/// edge over all of them or a part, a line or a spline as fast as a thousand
/// metres a parameter, from the band long to a metre. The stretches run on
/// from one to the next, and leave out no more than the band at each end.
#[test]
fn review_nothing_past_the_band_of_an_end_is_left_out() {
    fn ends_of<T: Decide>(rows: [&[f64]; 2], (t0, t1): (f64, f64), speed: f64, spline: bool) -> Option<Vec<((f64, f64), bool)>> {
        let chart = |knots: &[f64]| {
            let mut w = Strip::along(knots, [0.0, 1.0, 0.0]);
            for q in &mut w.row { q[0] *= speed; }
            w
        };
        let carrier: Curve3<T> = if spline { chart(rows[0]).curve() } else {
            assert!(speed == 1.0);
            Curve3::line(p([0.0; 3]), geom_core::UnitVec3::exact_x())
        };
        let span = (c::<T>(t0), c::<T>(t1));
        let edge = EdgeSpans::of(&carrier, span).unwrap();
        let rows: Vec<_> = rows.iter().map(|knots| {
            let strip = chart(knots);
            let surface = strip.surface::<T>();
            PosedRow::of(surface.spline_chart().unwrap(), &strip.image((t0, t1)), span, band())?.ok()
        }).collect::<Option<_>>()?;
        let read = stretches(&edge, &[&rows[0], &rows[1]], span, band()).ok()?;
        Some(read.iter().map(|s| ((s.ends.0.middle().unwrap(), s.ends.1.middle().unwrap()), s.open)).collect())
    }
    let mut rng = test_utils::fuzz::start("review_left_out");
    let e = band().zero();
    let mut most = 0.0_f64;
    let (mut read, mut empty, mut left) = (0, 0, 0);
    for _ in 0..4000 {
        let spline = rng.below(2) == 0;
        let speed = if spline { [1.0, 1e3, 1e-2][rng.below(3)] } else { 1.0 };
        let q = e / speed;
        let len = [1.0, 40.0 * q, rng.log_uniform(0.5 * q, 30.0 * q)][rng.below(3)];
        let part = [0.0, 0.25 * len][rng.below(2)];
        let span = (part, len - part);
        let knots = |rng: &mut test_utils::fuzz::Rng| {
            let mut k = vec![0.0, len];
            for site in [span.0, span.1, 0.5 * len] {
                let gap = [0.2, 0.6, 0.95, 3.0][rng.below(4)];
                let way = if site == span.1 { -1.0 } else { 1.0 };
                let mut x = site;
                for _ in 0..rng.below(4) {
                    x += way * gap * q * rng.range(0.5, 1.0);
                    k.push(x);
                }
            }
            k.retain(|x| (0.0..=len).contains(x));
            k.sort_by(f64::total_cmp);
            k.dedup_by(|a, b| (*a - *b).abs() < 1e-3 * q);
            k
        };
        let a = knots(&mut rng);
        let b = if spline || rng.below(2) == 0 { a.clone() } else { knots(&mut rng) };
        for got in [ends_of::<f64>([&a, &b], span, speed, spline), ends_of::<Interval>([&a, &b], span, speed, spline)].into_iter().flatten() {
            let what = format!("{a:?} {b:?} over {span:?}, speed {speed}: {got:?}");
            let shut: Vec<(f64, f64)> = got.iter().map(|g| g.0).collect();
            let (Some(first), Some(last)) = (shut.first(), shut.last()) else {
                empty += 1;
                assert!((span.1 - span.0) * speed <= 2.02 * e, "nothing read: {what}");
                continue;
            };
            read += 1;
            let (head, tail) = ((first.0 - span.0) * speed / e, (span.1 - last.1) * speed / e);
            most = most.max(head).max(tail);
            left += usize::from(head > 1e-3 || tail > 1e-3);
            assert!(head <= 1.01 && tail <= 1.01, "{head} and {tail} bands left out: {what}");
            for w in shut.windows(2) {
                // One cut is one place to within the band.
                assert!((w[1].0 - w[0].1) * speed <= 1.01 * e, "a gap inside: {what}");
            }
        }
    }
    println!("LEFT read {read}, nothing to read {empty}, something left out {left}, at most {most} bands");
    assert!(left > 0 && read > left);
}

/// REVIEW: **a crease that closes at an end is read past any run of knots
/// within the band of it**, one to four on both walls or on one, at either
/// end or both; and one that turns past the band of an end is no crease.
#[test]
fn review_a_closing_crease_beside_runs_of_knots() {
    let mut rng = test_utils::fuzz::start("review_closing_runs");
    let e = band().zero();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for _ in 0..600 {
        let run = |rng: &mut test_utils::fuzz::Rng| -> Vec<f64> {
            let mut k = vec![0.0, 1.0];
            for _ in 0..rng.below(4) { k.push(rng.range(0.05, 0.95) * e); }
            for _ in 0..rng.below(4) { k.push(1.0 - rng.range(0.05, 0.95) * e); }
            k.sort_by(f64::total_cmp);
            k.dedup_by(|a, b| (*a - *b).abs() < 1e-2 * e);
            k
        };
        let ka = run(&mut rng);
        let kb = if rng.below(2) == 0 { ka.clone() } else { run(&mut rng) };
        let law = rng.below(4);
        let z = |x: f64| match law {
            0 => x,
            1 => 1.0 - x,
            2 => 4.0 * x * (1.0 - x),
            // Turns in the middle.
            _ => x - 0.5,
        };
        let kb = if law >= 2 && !kb.contains(&0.5) { let mut k = kb; k.push(0.5); k.sort_by(f64::total_cmp); k } else { kb };
        fn go<T: Decide>(ka: &[f64], kb: &[f64], z: &[f64]) -> String {
            let a = wall::<T>(1, ka, &vec![1.0; ka.len()], 1.0, &vec![T::zero(); ka.len()]);
            let b = wall::<T>(1, kb, &vec![1.0; kb.len()], -1.0, &z.iter().map(|&z| c(z)).collect::<Vec<_>>());
            read_walls(&a, &b, true, 1.0).map_or("uncertified".into(), |r| r.0)
        }
        let z: Vec<f64> = kb.iter().map(|&x| z(x)).collect();
        for (scalar, got) in [("f64", go::<f64>(&ka, &kb, &z)), ("Interval", go::<Interval>(&ka, &kb, &z))] {
            // Undecided is no wrong class, and is counted.
            let want = match law {
                3 => !matches!(got.as_str(), "Positive" | "Negative" | "Touching"),
                _ => got == "Positive" || got.starts_with("Err"),
            };
            assert!(want, "law {law} at {scalar}: {got}, knots {ka:?} {kb:?}");
            let slivers = |k: &Vec<f64>| k.iter().filter(|&&x| x > 0.0 && x < 1.0 && x != 0.5).count();
            let near = if slivers(&ka) + slivers(&kb) == 0 { "no knot near an end" } else if ka.iter().chain(&kb).any(|&x| x > 0.0 && x < 0.1) { "knots near the start" } else { "near the finish alone" };
            *tally.entry(format!("law {law}, {near}, one net {}: {got}", slivers(&ka) == slivers(&kb))).or_default() += 1;
        }
    }
    println!("RUNS {tally:#?}");
}

#[test]
fn review_a_hat_with_no_knot_near_its_ends() {
    for slope in [0.1, 1.0, 2.0, 5.0] {
        for ks in [vec![0.0, 1.0], vec![0.0, 0.5, 1.0]] {
            let z: Vec<f64> = vec![0.0, 0.5 * slope, 0.0];
            let a = wall::<f64>(1, &ks, &vec![1.0; ks.len()], 1.0, &vec![0.0; ks.len()]);
            let b = wall::<f64>(1, &[0.0, 0.5, 1.0], &[1.0; 3], -1.0, &z);
            println!("HAT slope {slope}, {} knots on the flat wall: {:?}", ks.len(), read_walls(&a, &b, true, 1.0).unwrap().0);
        }
    }
}

#[test]
fn review_a_steep_closing_crease_beside_a_knot() {
    let e = band().zero();
    for slope in [1.0, 2.0, 4.0] {
        for near in [0.0, 0.2, 0.45, 0.9] {
            let k = if near == 0.0 { vec![0.0, 1.0] } else { vec![0.0, near * e, 1.0] };
            let z: Vec<f64> = k.iter().map(|x| slope * x).collect();
            let a = wall::<f64>(1, &k, &vec![1.0; k.len()], 1.0, &vec![0.0; k.len()]);
            let b = wall::<f64>(1, &k, &vec![1.0; k.len()], -1.0, &z);
            println!("STEEP slope {slope}, a knot {near} bands off: {:?}", read_walls(&a, &b, true, 1.0).unwrap().0);
        }
    }
}
