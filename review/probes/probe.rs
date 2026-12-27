//! Reviewer's probes (review branch only): random plane sections against
//! `review/probes/oracle.py`.
use super::*;
use std::time::Instant;

include!("rows.rs");

fn spots(polar: f64) -> Vec<Spheroid> {
    [
        (p3(0.0, 0.0, 0.0), 1.0),
        (p3(30.0, -20.0, 17.0), 0.2),
        (p3(3.0e4, -2.0e4, 1.7e4), 3.0),
    ]
    .into_iter()
    .map(|(centre, scale)| Spheroid { centre, scale, polar })
    .collect()
}

/// Every row: the cap, and what it leaves. Prints each miss.
#[test]
fn review_probe_random_sections() {
    let only: Option<String> = std::env::var("PROBE_KIND").ok();
    let mut bad = 0;
    let mut refused = 0;
    let mut worst_panels = 0usize;
    let mut worst_time = 0.0f64;
    let mut worst_wide = 0.0f64;
    for &(kind, polar, tilt, d, lo, hi, wlo, whi) in ROWS {
        if only.as_deref().is_some_and(|k| k != kind) {
            continue;
        }
        for s in spots(polar) {
            let sq = s.scale * s.scale;
            let section = (tilt, d);
            let rim = s.rim(section);
            let sphere = TAU * (1.0 - d);
            let vector = s.vector(section);
            let left: Vec<_> = [-1.0, 1.0]
                .into_iter()
                .filter(|up| up * tilt.cos() < d)
                .map(|up| s.pole(up))
                .collect();
            let cases: [(&str, Vec<LoopEdge<f64>>, Vec<Point3<f64>>, [f64; 2], f64); 2] = [
                (
                    "cap",
                    rim.clone(),
                    [-1.0, 1.0].into_iter().filter(|up| up * tilt.cos() > d).map(|up| s.pole(up)).collect(),
                    [lo * sq, hi * sq],
                    s.flux(sphere, vector),
                ),
                (
                    "rest",
                    backwards(&rim),
                    left,
                    [(wlo - hi) * sq, (whi - lo) * sq],
                    s.flux(2.0 * TAU - sphere, -vector),
                ),
            ];
            for (what, lp, held, [alo, ahi], flux) in cases {
                let t = Instant::now();
                let got = s.run(&[lp], &held, FaceSense::ALONG);
                let took = t.elapsed().as_secs_f64();
                worst_time = worst_time.max(took);
                match got {
                    Err(e) => {
                        refused += 1;
                        eprintln!("REFUSED {kind} {what} k={polar} tilt={tilt} d={d} scale={} : {e:?}", s.scale);
                    }
                    Ok(run) => {
                        let panels = run.spent / 236;
                        worst_panels = worst_panels.max(panels);
                        let a = run.bounds.area;
                        // the truth lies in [alo, ahi] up to the product's rounding
                        let ulps = s.rounding();
                        let size = ahi.abs().max(1e-300);
                        let miss = (a.lo() - ahi).max(alo - a.hi()).max(0.0) / ulps[0];
                        let wide = (a.hi() - a.lo()) / size;
                        worst_wide = worst_wide.max(wide);
                        let f = run.bounds.flux;
                        let fmiss = (f.lo() - flux).max(flux - f.hi()).max(0.0) / ulps[1];
                        if miss > 0.0 || fmiss > 0.0 {
                            bad += 1;
                            eprintln!(
                                "MISS {kind} {what} k={polar} tilt={tilt} d={d} scale={} area miss {miss:.3e} ulps wide {wide:.3e} flux miss {fmiss:.3e} ulps panels {panels} {took:.3}s got {a:?} want [{alo:e},{ahi:e}]",
                                s.scale
                            );
                        }
                        if took > 0.5 || panels > 400 {
                            eprintln!("SLOW {kind} {what} k={polar} tilt={tilt} d={d} scale={} panels {panels} {took:.3}s", s.scale);
                        }
                    }
                }
            }
        }
    }
    eprintln!("bad {bad} refused {refused} worst panels {worst_panels} worst time {worst_time:.3}s worst rel width {worst_wide:.3e}");
    assert!(bad == 0 && refused == 0);
}

include!("shifted.rs");

/// **Claim 4**: a section moved off its spheroid by 3e-10, inside the band.
/// Does the enclosure hold the area of the edge's radial image?
#[test]
fn review_probe_an_edge_off_the_spheroid() {
    let mut worst = 0.0_f64;
    for &(polar, tilt, d, shift, grow, truth, ideal) in SHIFTED {
        let s = Spheroid { centre: p3(0.0, 0.0, 0.0), scale: 1.0, polar };
        let [c, p, q] = s.section((tilt, d));
        let by = 1.0 + grow;
        let lp = stated(vec![Spheroid::conic([c * (1.0 + shift / d), p * by, q * by], s.centre, (0.0, TAU))]);
        let quadrature = reads_by_quadrature(&s.surface(), lp.iter(), band());
        let got = if quadrature {
            s.read(std::slice::from_ref(&lp), &[], FaceSense::ALONG)
        } else {
            closed(&s, &lp)
        };
        let lane = if quadrature { "quadrature" } else { "closed form" };
        match got {
            Err(e) => eprintln!("REFUSED {lane} k={polar} tilt={tilt} d={d} shift={shift} grow={grow:.2e}: {e:?}"),
            Ok(got) => {
                let a = got.area;
                let miss = (a.lo() - truth).max(truth - a.hi()).max(0.0);
                let wide = a.hi() - a.lo();
                worst = worst.max(miss / wide);
                eprintln!(
                    "{} {lane} k={polar} tilt={tilt} d={d} shift={shift:.0e} grow={grow:.2e}: got [{:.17e}, {:.17e}] width {wide:.2e} truth {truth:.17e} (ideal {ideal:.17e}) miss {miss:.3e} = {:.1} widths, {:.2e} of the area",
                    if miss > 0.0 { "MISS" } else { "ok  " },
                    a.lo(), a.hi(), miss / wide, miss / truth
                );
            }
        }
    }
    assert!(worst == 0.0, "worst miss {worst} widths");
}

include!("more.rs");

fn wedge_between(s: &Spheroid, section: Section, (u0, u1): (f64, f64)) -> Vec<LoopEdge<f64>> {
    let foot = |u| Spheroid::foot(section, u);
    let (tilt, _) = section;
    let turn = |u: f64| {
        let (sin, cos) = foot(u).sin_cos();
        (sin * u.sin()).atan2(sin * u.cos() * tilt.cos() - cos * tilt.sin())
    };
    let (t0, mut t1) = (turn(u0), turn(u1));
    while t1 < t0 {
        t1 += TAU;
    }
    let mut edges = vec![
        s.meridian(u0, (0.0, foot(u0))),
        Spheroid::conic(s.section(section), s.centre, (t0, t1)),
        LoopEdge { forward: false, ..s.meridian(u1, (0.0, foot(u1))) },
    ];
    for (e, i) in edges.iter_mut().zip(0_u32..) {
        (e.start, e.end) = (i, (i + 1) % 3);
    }
    stated(edges)
}

/// Holes (not concentric), the other sense, and wedges through the pole.
#[test]
fn review_probe_holes_and_wedges() {
    let mut bad = 0;
    let mut say = |name: String, s: &Spheroid, got: Result<FaceCutBounds, PropsError>, [alo, ahi]: [f64; 2]| match got {
        Err(e) => {
            bad += 1;
            eprintln!("REFUSED {name}: {e:?}");
        }
        Ok(got) => {
            let ulps = s.rounding();
            let a = got.area;
            let miss = (a.lo() - ahi).max(alo - a.hi()).max(0.0) / ulps[0];
            if miss > 0.0 {
                bad += 1;
                eprintln!("MISS {name}: {miss:.3e} ulps, got {a:?} want [{alo:e}, {ahi:e}]");
            }
        }
    };
    for &(polar, tilt, d, tilt2, d2, lo, hi) in HOLES {
        for s in spots(polar) {
            let sq = s.scale * s.scale;
            let (outer, hole) = (s.rim((tilt, d)), s.rim((tilt2, d2)));
            // poles in the cap and not in the hole
            let held: Vec<_> = [-1.0, 1.0]
                .into_iter()
                .filter(|up| up * tilt.cos() > d && up * tilt2.cos() < d2)
                .map(|up| s.pole(up))
                .collect();
            let name = format!("hole k={polar} ({tilt},{d}) less ({tilt2},{d2}) scale={}", s.scale);
            say(
                format!("{name} along"),
                &s,
                s.read(&[outer.clone(), backwards(&hole)], &held, FaceSense::ALONG),
                [lo * sq, hi * sq],
            );
            say(
                format!("{name} against"),
                &s,
                s.read(&[backwards(&outer), hole.clone()], &held, FaceSense::AGAINST),
                [lo * sq, hi * sq],
            );
            // loops handed in the other order
            say(
                format!("{name} hole first"),
                &s,
                s.read(&[backwards(&hole), outer.clone()], &held, FaceSense::ALONG),
                [lo * sq, hi * sq],
            );
        }
    }
    for &(polar, tilt, d, u0, u1, lo, hi, _sphere) in WEDGES {
        for s in spots(polar) {
            let sq = s.scale * s.scale;
            let lp = wedge_between(&s, (tilt, d), (u0, u1));
            let name = format!("wedge k={polar} ({tilt},{d}) u=({u0},{u1}) scale={}", s.scale);
            say(format!("{name} along"), &s, s.read(std::slice::from_ref(&lp), &[], FaceSense::ALONG), [lo * sq, hi * sq]);
            say(format!("{name} against"), &s, s.read(&[backwards(&lp)], &[], FaceSense::AGAINST), [lo * sq, hi * sq]);
        }
    }
    assert!(bad == 0, "{bad} bad");
}

/// A: a face read with the wrong poles held, or none: refused, or right?
#[test]
fn review_probe_wrong_held() {
    let s = Spheroid { centre: p3(0.0, 0.0, 0.0), scale: 1.0, polar: 1.5 };
    let row = CAPS[1].1;
    let whole = CAPS_WHOLE[1];
    for (section, cap, _) in row {
        let rim = s.rim(section);
        let (north, south) = (s.pole(1.0), s.pole(-1.0));
        for (name, lp, held, want) in [
            ("cap, none held", rim.clone(), vec![], cap),
            ("cap, north held", rim.clone(), vec![north], cap),
            ("cap, south held", rim.clone(), vec![south], cap),
            ("cap, both held", rim.clone(), vec![north, south], cap),
            ("rest, none held", backwards(&rim), vec![], whole - cap),
            ("rest, north held", backwards(&rim), vec![north], whole - cap),
            ("rest, south held", backwards(&rim), vec![south], whole - cap),
            ("rest, both held", backwards(&rim), vec![north, south], whole - cap),
        ] {
            match s.read(&[lp], &held, FaceSense::ALONG) {
                Err(e) => eprintln!("{section:?} {name}: refused {}", format!("{e:?}").chars().take(60).collect::<String>()),
                Ok(got) => {
                    let a = got.area;
                    let ok = a.lo() <= want * (1.0 + 1e-14) && want * (1.0 - 1e-14) <= a.hi();
                    eprintln!("{section:?} {name}: {} [{}, {}] want {want}", if ok { "right" } else { "WRONG" }, a.lo(), a.hi());
                }
            }
        }
    }
}

/// B: the band between the two methods, routed as the walk routes it.
#[test]
fn review_probe_the_band_refuses_nothing() {
    let mut refused = 0;
    for (i, polar) in [1.5, 10.0, 100.0, 0.1, 0.01].into_iter().enumerate() {
        for s in places(polar) {
            // nearly a parallel
            for d in [-0.6, 0.4, 0.99] {
                let upright = closed(&s, &s.rim((0.0, d))).unwrap();
                for tilt in [1e-10, 3e-10, 1e-9, 2e-9, 5e-9, 1e-8, 3e-8, 1e-7, 1e-6] {
                    let rim = s.rim((tilt, d));
                    let q = reads_by_quadrature(&s.surface(), rim.iter(), band());
                    let got = if q { s.read(std::slice::from_ref(&rim), &[], FaceSense::ALONG) } else { closed(&s, &rim) };
                    match got {
                        Err(e) => {
                            refused += 1;
                            eprintln!("REFUSED parallel k={polar} scale={} d={d} tilt={tilt} quadrature={q}: {}", s.scale, format!("{e:?}").chars().take(200).collect::<String>());
                        }
                        Ok(got) => {
                            let room = 10.0 * tilt * tilt * polar.max(1.0 / polar) * s.scale * s.scale + 1e-12 * upright.area.hi();
                            if !(got.area.lo() <= upright.area.hi() + room && upright.area.lo() - room <= got.area.hi()) {
                                eprintln!("PARTED parallel k={polar} scale={} d={d} tilt={tilt} quadrature={q}: {:?} {:?}", s.scale, got.area, upright.area);
                            }
                        }
                    }
                }
            }
            // nearly a meridian plane: half the spheroid
            let half = CAPS_WHOLE[i + 1] / 2.0 * s.scale * s.scale;
            for lean in [0.0, 1e-10, 1e-9, 3e-9, 1e-8, 1e-7, 1e-5] {
                for d in [0.0, 1e-10, 2e-9, 1e-7] {
                    let rim = s.rim((FRAC_PI_2 - lean, d));
                    let q = reads_by_quadrature(&s.surface(), rim.iter(), band());
                    let got = if q { s.read(std::slice::from_ref(&rim), &[], FaceSense::ALONG) } else { closed(&s, &rim) };
                    match got {
                        Err(e) => {
                            refused += 1;
                            eprintln!("REFUSED meridian k={polar} scale={} lean={lean} d={d} quadrature={q}: {}", s.scale, format!("{e:?}").chars().take(200).collect::<String>());
                        }
                        Ok(got) => {
                            let room = half * (4.0 * (lean + d) * polar.max(1.0 / polar) + 1e-13);
                            if !(got.area.lo() <= half + room && half - room <= got.area.hi()) {
                                eprintln!("PARTED meridian k={polar} scale={} lean={lean} d={d} quadrature={q}: {:?} {half}", s.scale, got.area);
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(refused == 0, "{refused} refused");
}

/// C: what an edge costs at its worst.
#[test]
fn review_probe_cost() {
    for polar in [100.0, 0.01, 300.0, 1000.0, 1.0e4, 1.0e-3, 1.0e-4] {
        let s = Spheroid { centre: p3(0.0, 0.0, 0.0), scale: 1.0, polar };
        for (tilt, d) in [
            (0.7, 0.3),
            (FRAC_PI_2, 1e-6),
            (FRAC_PI_2 - 1e-3, 2e-3),
            (FRAC_PI_2 - 1e-2, 0.0),
            (FRAC_PI_2 - 3e-2, 1e-2),
            (FRAC_PI_2 - 0.1, 0.05),
            (FRAC_PI_2 - 0.3, 0.2),
            (1.0, 0.0),
            (0.2, 0.0),
            (0.05, 0.0),
            (0.01, 0.0),
            (0.3, (0.3_f64).cos()),
        ] {
            let rim = s.rim((tilt, d));
            let t = Instant::now();
            let got = s.run(std::slice::from_ref(&rim), &[], FaceSense::ALONG);
            let took = t.elapsed().as_secs_f64();
            match got {
                Err(e) => eprintln!("k={polar} ({tilt:.4},{d}): REFUSED after {took:.3}s: {}", format!("{e:?}").chars().take(120).collect::<String>()),
                Ok(run) => eprintln!(
                    "k={polar} ({tilt:.4},{d}): {} panels {took:.3}s rel width {:.2e}",
                    run.spent / 236,
                    (run.bounds.area.hi() - run.bounds.area.lo()) / run.bounds.area.hi()
                ),
            }
        }
    }
}

/// Claim 4, the flux: the author's row of a grown section, at a far place.
#[test]
fn review_probe_a_grown_section_far_from_the_origin() {
    for polar in [0.1, 1.0, 1.5, 10.0] {
        for s in places(polar) {
            for section in [(0.7, 0.3), (0.0, 0.3)] {
                let grown = |by: f64| {
                    let [c, p, q] = s.section(section);
                    stated(vec![Spheroid::conic([c, p * by, q * by], s.centre, (0.0, TAU))])
                };
                let read = |lp: &Vec<LoopEdge<f64>>| {
                    if section.0 == 0.0 { closed(&s, lp) } else { s.read(std::slice::from_ref(lp), &[], FaceSense::ALONG) }
                };
                let want = read(&s.rim(section)).unwrap();
                for grow in [1.0 + 3e-10, 1.0 - 3e-10] {
                    match read(&grown(grow)) {
                        Err(e) => eprintln!("k={polar} scale={} {section:?} {grow}: refused {}", s.scale, format!("{e:?}").chars().take(80).collect::<String>()),
                        Ok(got) => {
                            let holds = |g: Interval, w: Interval| g.lo() <= w.lo() && w.hi() <= g.hi();
                            let miss = (got.flux.lo() - want.flux.lo()).max(want.flux.hi() - got.flux.hi()).max(0.0);
                            eprintln!(
                                "k={polar} scale={} {section:?} grow {:+.0e}: area {} flux {} (flux miss {:.2e}, width {:.2e})",
                                s.scale,
                                grow - 1.0,
                                if holds(got.area, want.area) { "holds" } else { "MISSES" },
                                if holds(got.flux, want.flux) { "holds" } else { "MISSES" },
                                miss,
                                got.flux.hi() - got.flux.lo()
                            );
                        }
                    }
                }
            }
        }
    }
}

/// B, in full: the faces of the band that the closed form refuses.
#[test]
fn review_probe_the_band_in_full() {
    for (polar, scale_far, d, tilt) in [(10.0, false, 0.9999, 3e-9), (3.0, false, 0.9999, 3e-9), (100.0, false, 0.999999, 1e-9), (10.0, false, 0.99, 3e-10), (10.0, true, 0.99, 1e-9), (100.0, true, 0.99, 1e-10), (100.0, true, 0.99, 3e-10)] {
        let [home, far] = places(polar);
        let s = if scale_far { far } else { home };
        let rim = s.rim((tilt, d));
        let q = reads_by_quadrature(&s.surface(), rim.iter(), band());
        let lifted: Vec<LoopEdge<Interval>> = rim.iter().map(LoopEdge::read_brackets).collect();
        let qi = reads_by_quadrature(&s.surface().read_brackets(), lifted.iter(), band());
        eprintln!("k={polar} scale={} d={d} tilt={tilt}: reads_by_quadrature f64 {q}, Interval {qi}", s.scale);
        eprintln!("  closed form at Interval: {:?}", closed(&s, &rim).map(|b| b.area));
        let f = curved_face_holding(&s.surface(), &[&rim], &[], FaceSense::ALONG, band());
        eprintln!("  closed form at f64: {:?}", f.map(|b| b.area));
        eprintln!("  quadrature: {:?}", s.read(std::slice::from_ref(&rim), &[], FaceSense::ALONG).map(|b| b.area));
    }
}

include!("lenses.rs");

/// A section of the unit sphere about any axis: its centre and its two
/// semi-diameters, the second a quarter turn on about the axis.
fn section_about(s: &Spheroid, [tilt, azimuth, d]: [f64; 3]) -> ([Vec3<f64>; 3], [[f64; 3]; 3]) {
    let (st, ct) = tilt.sin_cos();
    let (sp, cp) = azimuth.sin_cos();
    let n = [st * cp, st * sp, ct];
    let e1 = [ct * cp, ct * sp, -st];
    let e2 = [-sp, cp, 0.0];
    let r = (1.0 - d * d).sqrt();
    let unit = [n.map(|x| x * d), e1.map(|x| x * r), e2.map(|x| x * r)];
    (unit.map(|v| s.at(v)), unit)
}

/// **A lens**: what two caps both hold, its two corners each between two
/// edges aslant.
#[test]
fn review_probe_lenses() {
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let mut bad = 0;
    for &(polar, c1, c2, lo, hi) in LENSES {
        for s in spots(polar) {
            let sq = s.scale * s.scale;
            let ((own1, unit1), (own2, unit2)) = (section_about(&s, c1), section_about(&s, c2));
            let normal = |[tilt, azimuth, _]: [f64; 3]| {
                let (st, ct) = tilt.sin_cos();
                let (sp, cp) = azimuth.sin_cos();
                [st * cp, st * sp, ct]
            };
            // Where circle `unit` is inside the other cap `(n, d)`: its span.
            let span = |unit: [[f64; 3]; 3], n: [f64; 3], d: f64| {
                let (a, b) = (dot(n, unit[1]), dot(n, unit[2]));
                let mid = b.atan2(a);
                let half = ((d - dot(n, unit[0])) / a.hypot(b)).acos();
                (mid - half, mid + half)
            };
            let mut edges = vec![
                Spheroid::conic(own1, s.centre, span(unit1, normal(c2), c2[2])),
                Spheroid::conic(own2, s.centre, span(unit2, normal(c1), c1[2])),
            ];
            for (e, i) in edges.iter_mut().zip(0_u32..) {
                (e.start, e.end) = (i, (i + 1) % 2);
            }
            let lp = stated(edges);
            let held: Vec<_> = [-1.0, 1.0]
                .into_iter()
                .filter(|up| up * c1[0].cos() > c1[2] && up * c2[0].cos() > c2[2])
                .map(|up| s.pole(up))
                .collect();
            for (what, lp, sense) in [("along", lp.clone(), FaceSense::ALONG), ("against", backwards(&lp), FaceSense::AGAINST)] {
                match s.read(&[lp], &held, sense) {
                    Err(e) => {
                        bad += 1;
                        eprintln!("REFUSED lens k={polar} {c1:?} {c2:?} scale={} {what}: {}", s.scale, format!("{e:?}").chars().take(160).collect::<String>());
                    }
                    Ok(got) => {
                        let a = got.area;
                        let miss = (a.lo() - hi * sq).max(lo * sq - a.hi()).max(0.0) / s.rounding()[0];
                        if miss > 0.0 {
                            bad += 1;
                            eprintln!("MISS lens k={polar} {c1:?} {c2:?} scale={} {what}: {miss:.3e} ulps, {:.3e} of the area; got {a:?} want [{:e}, {:e}]", s.scale, miss * s.rounding()[0] / (hi * sq), lo * sq, hi * sq);
                        }
                    }
                }
            }
        }
    }
    assert!(bad == 0, "{bad} bad");
}

include!("lens_sphere.rs");

/// Claim 6: a lens's flux about its spheroid's centre is `c·a²` times its
/// sphere's area.
#[test]
fn review_probe_lens_flux() {
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let mut worst = 0.0_f64;
    for (&(polar, c1, c2, _, _), &sphere) in LENSES.iter().zip(LENS_SPHERE) {
        let s = Spheroid { centre: p3(0.0, 0.0, 0.0), scale: 1.0, polar };
        let ((own1, unit1), (own2, unit2)) = (section_about(&s, c1), section_about(&s, c2));
        let normal = |[tilt, azimuth, _]: [f64; 3]| {
            let (st, ct) = tilt.sin_cos();
            let (sp, cp) = azimuth.sin_cos();
            [st * cp, st * sp, ct]
        };
        let span = |unit: [[f64; 3]; 3], n: [f64; 3], d: f64| {
            let (a, b) = (dot(n, unit[1]), dot(n, unit[2]));
            let mid = b.atan2(a);
            let half = ((d - dot(n, unit[0])) / a.hypot(b)).acos();
            (mid - half, mid + half)
        };
        let mut edges = vec![
            Spheroid::conic(own1, s.centre, span(unit1, normal(c2), c2[2])),
            Spheroid::conic(own2, s.centre, span(unit2, normal(c1), c1[2])),
        ];
        for (e, i) in edges.iter_mut().zip(0_u32..) {
            (e.start, e.end) = (i, (i + 1) % 2);
        }
        let held: Vec<_> = [-1.0, 1.0]
            .into_iter()
            .filter(|up| up * c1[0].cos() > c1[2] && up * c2[0].cos() > c2[2])
            .map(|up| s.pole(up))
            .collect();
        let got = s.read(&[stated(edges)], &held, FaceSense::ALONG).unwrap().flux;
        let want = polar * sphere;
        let miss = (got.lo() - want).max(want - got.hi()).max(0.0) / s.rounding()[1];
        worst = worst.max(miss);
        if miss > 1.0 {
            eprintln!("FLUX k={polar} {c1:?} {c2:?}: {miss:.2} ulps, got {got:?} want {want}");
        }
    }
    eprintln!("worst flux miss {worst:.3} ulps");
    assert!(worst <= 1.0);
}

/// Claim 7: radii and a centre known to a box. Does the box's enclosure hold
/// what each member's own reading holds?
#[test]
fn review_probe_boxed_surface() {
    let iv = Interval::from_bounds;
    for polar in [0.1, 1.5, 10.0, 100.0] {
        let s = Spheroid { centre: p3(0.0, 0.0, 0.0), scale: 1.0, polar };
        for section in [(0.7, 0.3), (0.3, 0.95), (1.2, 0.2)] {
            let rim = s.rim(section);
            let lp: Vec<LoopEdge<Interval>> = rim.iter().map(LoopEdge::read_brackets).collect();
            let (x, _, k) = axes();
            let lift = |v: Vec3<f64>| Vec3::new(Interval::from_f64(v.x), Interval::from_f64(v.y), Interval::from_f64(v.z));
            let surface = |a: Interval, c: Interval, o: Interval| Surface::Spheroid {
                frame: Frame::new(Point3::new(o, o, o), lift(k), lift(x)),
                radii: SpheroidRadii::fixture(a, c, Tol::witness()),
            };
            let read = |a: Interval, c: Interval, o: Interval| {
                spheroid_face_rounds::<f64>(&surface(a, c, o), &[&lp], &[], FaceSense::ALONG, Point3::origin(), band(), RoundWindow::at(0), &mut |_, _| Ok(true))
                    .map(|run| run.bounds)
            };
            for w in [1e-15, 1e-13, 1e-11] {
                let boxed = read(iv(1.0 - w, 1.0 + w), iv(polar * (1.0 - w), polar * (1.0 + w)), iv(-w, w));
                let boxed = match boxed {
                    Ok(b) => b,
                    Err(e) => {
                        eprintln!("k={polar} {section:?} w={w:e}: box REFUSED {}", format!("{e:?}").chars().take(100).collect::<String>());
                        continue;
                    }
                };
                let mut out = 0.0_f64;
                let mut widest = 0.0_f64;
                for (da, dc, d0) in [(-1.0, -1.0, 0.0), (1.0, 1.0, 0.0), (-1.0, 1.0, 1.0), (1.0, -1.0, -1.0), (0.0, 0.0, 0.0)] {
                    let p = Interval::from_f64;
                    let member = read(p(1.0 + da * w), p(polar * (1.0 + dc * w)), p(d0 * w)).unwrap();
                    for (b, m) in [(boxed.area, member.area), (boxed.flux, member.flux)] {
                        // The member's truth is inside its own enclosure; is that inside the box's?
                        out = out.max((b.lo() - m.lo()).max(m.hi() - b.hi()).max(0.0) / (m.hi() - m.lo()));
                        widest = widest.max((b.hi() - b.lo()) / (m.hi() - m.lo()));
                    }
                }
                eprintln!("k={polar} {section:?} w={w:e}: a member's enclosure stands out of the box's by {out:.3} of its width; the box's is {widest:.1} members wide");
            }
        }
    }
}

/// How large a prolate spheroid can be before a thin section near its pole
/// is no longer decided on it.
#[test]
fn review_probe_large_prolate() {
    for polar in [10.0, 30.0, 100.0] {
        for scale in [1.0, 10.0, 30.0, 100.0, 1000.0] {
            for centre in [p3(0.0, 0.0, 0.0), p3(300.0, -200.0, 170.0)] {
                let s = Spheroid { centre, scale, polar };
                for section in [(0.3, 0.95), (0.05, 0.99), (0.7, 0.3)] {
                    let got = s.read(&[s.rim(section)], &[], FaceSense::ALONG);
                    if let Err(e) = got {
                        eprintln!("k={polar} a={scale} at {:?} {section:?}: {}", centre.x, format!("{e:?}").chars().take(150).collect::<String>());
                    }
                }
            }
        }
    }
}
