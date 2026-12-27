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
