//! The bodies of `rows.rs`, compiled once per scalar.

mod at_f64;
mod at_interval;

/// **The wholeness ask on a cap whose whole boundary is the rim it
/// shares**, read by the two asks alone ([`crate::clearance::AsksOf`],
/// no walk), at `f64`.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod cap_rows {
    use crate::clearance::{AsksOf as _, CellBudget, EngineRefusal};
    use geom::Frame;
    use geom_core::{Band, Point3, Tol, Vec3};

    /// The two asks of the sphere cap `h` deep below its rim
    /// ([`crate::test_support_fixtures::sphere_cap_framed`], its sphere
    /// charted by `frame`) and its rim's disc, asked disc first and cap
    /// first: the cap's two vertices and two edges all lie on the rim the
    /// disc shares, so the cap has no part beside the disc and only the
    /// wholeness ask reads it.
    fn asks_in(h: f64, frame: Frame<f64>) -> [Option<EngineRefusal>; 2] {
        let tol = Tol::witness();
        let (body, cap) = crate::test_support_fixtures::sphere_cap_framed(h - 1.0, frame, tol);
        let disc = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| k != cap)
            .expect("the rim's disc");
        [[disc, cap], [cap, disc]].map(|faces| {
            body.asks_of(faces, Band::linear(tol).unwrap())
                .unwrap_or_else(|e| panic!("the cap {h} deep: no window: {e:?}"))
        })
    }

    /// [`asks_in`], or `None` where the cap's body is not built at this
    /// ε (its pcurves do not mint: R1's chart a microradian off the pole,
    /// at ε `1e-6`).
    fn asks_if_built(h: f64, frame: Frame<f64>) -> Option<[Option<EngineRefusal>; 2]> {
        std::panic::catch_unwind(|| asks_in(h, frame)).ok()
    }

    /// The band the asks read at, the cap's depth unit.
    fn band() -> f64 {
        Band::linear(Tol::witness()).unwrap().escalate()
    }

    /// **The charts the cap scan reads**, for a cap `h` deep (one chart is
    /// posed by the cap's rim): R1's seven (about `+z`, `−z`, across the
    /// seam, about `(1, 2, 3)` and `(0.3, −1, 0.2)`, a microradian off the
    /// pole, and about the rim's own point), among them R2's two pinned
    /// ones (the pole and the seam), and R2's ten tilted frames from a
    /// fixed seed: seventeen charts.
    fn scan_charts(h: f64) -> Vec<(String, Frame<f64>)> {
        let z = h - 1.0;
        let r = (1.0 - z * z).sqrt();
        let mut out: Vec<(String, Frame<f64>)> = vec![
            (
                "pole".into(),
                Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ),
            (
                "antipole".into(),
                Frame::new(Point3::origin(), -Vec3::unit_z(), Vec3::unit_x()),
            ),
            (
                "seam".into(),
                Frame::new(Point3::origin(), Vec3::unit_y(), -Vec3::unit_z()),
            ),
            (
                "tilt".into(),
                Frame::new(
                    Point3::origin(),
                    Vec3::new(1.0, 2.0, 3.0),
                    Vec3::new(3.0, 0.0, -1.0),
                ),
            ),
            (
                "tilt2".into(),
                Frame::new(
                    Point3::origin(),
                    Vec3::new(0.3, -1.0, 0.2),
                    Vec3::new(1.0, 0.3, 0.0),
                ),
            ),
            (
                "nearpole".into(),
                Frame::new(
                    Point3::origin(),
                    Vec3::new(1e-6, 0.0, 1.0),
                    Vec3::new(0.0, 1.0, 0.0),
                ),
            ),
            (
                "rimpole".into(),
                Frame::new(
                    Point3::origin(),
                    Vec3::new(r, 0.0, z),
                    Vec3::new(0.0, 1.0, 0.0),
                ),
            ),
        ];
        let mut x = 0.371_f64;
        let mut next = || {
            x = (x * 7.913 + 0.137).fract();
            2.0 * x - 1.0
        };
        for k in 0..10 {
            let axis = Vec3::new(next(), next(), next() + 0.05);
            let r = Vec3::new(next() + 0.02, next(), next());
            out.push((format!("tilted{k}"), Frame::new(Point3::origin(), axis, r)));
        }
        out
    }

    /// Probe: each chart and depth of the cap scan, at the search's own
    /// budget, with the witness search's counts for each search that did
    /// not find its witness (and how many cells each that did read).
    #[test]
    #[ignore = "probe: prints the cap scan's causes"]
    fn cap_scan_causes() {
        use crate::clearance::witness_stats;
        let budget = witness_stats::budget();
        let depths = [
            0.5, 0.9, 1.02, 1.05, 1.1, 1.15, 1.2, 1.3, 1.5, 1.7, 2.0, 2.5, 3.0, 5.0, 10.0, 100.0,
            1000.0,
        ];
        for (ci, (chart, _)) in scan_charts(band()).into_iter().enumerate() {
            let t = std::time::Instant::now();
            let mut line = String::new();
            let mut notes = Vec::new();
            for &k in &depths {
                let frame = scan_charts(k * band())[ci].1;
                witness_stats::take();
                let Some(read) =
                    witness_stats::with_budget(budget, || asks_if_built(k * band(), frame))
                else {
                    line.push_str(&format!(" {k}:unbuilt"));
                    continue;
                };
                let searches = witness_stats::take();
                let mark: String = read
                    .iter()
                    .map(|r| match r {
                        None => 'C',
                        Some(EngineRefusal::Budget {
                            stop: CellBudget::WitnessCells { .. },
                            ..
                        }) => 'W',
                        Some(EngineRefusal::Budget {
                            stop: CellBudget::RunCuts { .. },
                            ..
                        }) => 'R',
                        Some(EngineRefusal::Sliver { .. }) => 'S',
                        Some(_) => '?',
                    })
                    .collect();
                line.push_str(&format!(" {k}:{mark}"));
                for s in searches {
                    if s.stop != "found" || k < 1.0 {
                        notes.push(format!("  {k} {s:?}"));
                    } else {
                        notes.push(format!("  {k} found read={}", s.read));
                    }
                }
            }
            eprintln!("[cap] {chart}:{line} ({:.1?})", t.elapsed());
            for n in notes {
                eprintln!("[cap] {chart}{n}");
            }
        }
    }

    /// A refusal the shallow caps give: the wholeness search spent its
    /// budget with cells still live (the rim's cells, whose feet on the
    /// disc straddle its trim, are bounded only by their width).
    fn spent(r: &Option<EngineRefusal>) -> bool {
        matches!(
            r,
            Some(EngineRefusal::Budget {
                stop: CellBudget::WitnessCells { .. },
                ..
            })
        )
    }

    /// **A cap past the band clears and one within it refuses, on three
    /// charts** (the fast form of the cap scan): at the sphere's chart
    /// pole, about `(1, 2, 3)` from `(3, 0, −1)`, and the tilted frame
    /// `tilted1` that refused deepest before the search was ordered by its
    /// floor, at 0.5 to a thousand bands, disc first and cap first. Every
    /// cap 1.1 bands deep or more clears; at 0.9 or less each order
    /// refuses as the search's budget spent with cells live
    /// ([`CellBudget::WitnessCells`]). Red where a count, or a chart,
    /// decides a cap with a point past the band.
    #[test]
    fn a_cap_past_the_band_clears_and_one_within_it_refuses_on_three_charts() {
        for (chart, frame) in scan_charts(band())
            .into_iter()
            .filter(|(n, _)| ["pole", "tilt", "tilted1"].contains(&n.as_str()))
        {
            for k in [0.5, 0.9, 1.1, 1.5, 2.0, 3.0, 1e3] {
                let read = asks_in(k * band(), frame);
                if k >= 1.1 {
                    assert!(
                        read.iter().all(Option::is_none),
                        "the cap {k} bands deep, chart {chart}: {read:?}"
                    );
                } else {
                    assert!(
                        read.iter().all(spent),
                        "the cap {k} bands deep, chart {chart}: {read:?}"
                    );
                }
            }
        }
    }

    /// **The cap scan** (its slow form): every chart [`scan_charts`]
    /// gives (R2's twelve, R1's seven, seventeen in all), at 0.5 to 3000
    /// bands, disc first and cap first, at the run's ε. On each chart:
    /// no cap clears below one that refuses; every cap 1.1 bands deep or
    /// more clears, and every cap at 0.9 or less refuses as the budget
    /// spent ([`CellBudget::WitnessCells`]); and the verdicts are the
    /// same at a quarter of the search's budget. It prints the most cells
    /// any clearing cap read before its witness, and the 1.02 and 1.05
    /// bands' table (not asserted).
    #[test]
    fn the_cap_scan_clears_past_the_band_on_every_chart_free_of_the_count() {
        use crate::clearance::witness_stats;
        let depths = [
            0.5, 0.9, 1.1, 1.15, 1.2, 1.3, 1.5, 1.7, 2.0, 2.5, 3.0, 4.0, 7.0, 13.0, 30.0, 70.0,
            300.0, 1000.0, 3000.0,
        ];
        let quarter = witness_stats::budget() / 4;
        let mut most = (0, String::new());
        for (ci, (chart, _)) in scan_charts(band()).into_iter().enumerate() {
            let mut refused_deeper_than_cleared = None;
            for &k in &depths {
                let frame = scan_charts(k * band())[ci].1;
                witness_stats::take();
                let Some(read) = asks_if_built(k * band(), frame) else {
                    println!(
                        "cap scan {chart} at {k} bands: not built at ε {}",
                        Tol::witness().eps()
                    );
                    continue;
                };
                for s in witness_stats::take().iter().filter(|s| s.stop == "found") {
                    if s.read > most.0 {
                        most = (s.read, format!("{chart} at {k} bands"));
                    }
                }
                let at_quarter = witness_stats::with_budget(quarter, || asks_in(k * band(), frame));
                let clear = read.iter().all(Option::is_none);
                assert_eq!(
                    clear,
                    at_quarter.iter().all(Option::is_none),
                    "{chart} at {k} bands: at the budget {read:?}, at a quarter {at_quarter:?}"
                );
                if k >= 1.1 {
                    assert!(clear, "{chart} at {k} bands: {read:?}");
                } else {
                    assert!(read.iter().all(spent), "{chart} at {k} bands: {read:?}");
                }
                if clear {
                    refused_deeper_than_cleared.get_or_insert(k);
                } else {
                    assert!(
                        refused_deeper_than_cleared.is_none(),
                        "{chart}: clear at {refused_deeper_than_cleared:?} bands and refused at {k}"
                    );
                }
            }
            let shallow: Vec<String> = [1.02, 1.05]
                .iter()
                .map(|&k| {
                    let frame = scan_charts(k * band())[ci].1;
                    witness_stats::take();
                    let Some(read) = asks_if_built(k * band(), frame) else {
                        return format!("{k}:unbuilt");
                    };
                    let live: Vec<usize> = witness_stats::take()
                        .iter()
                        .filter(|s| s.stop == "budget")
                        .map(|s| s.live_at_stop)
                        .collect();
                    let mark = if read.iter().all(Option::is_none) {
                        "C"
                    } else {
                        "R"
                    };
                    format!("{k}:{mark}{live:?}")
                })
                .collect();
            println!("cap scan {chart}: {}", shallow.join(" "));
        }
        println!("most cells read before a witness: {} ({})", most.0, most.1);
    }

    /// **A point off the cap is no witness for it**: the cap half a band
    /// deep, its sphere charted about `(1, 2, 3)` from `(3, 0, −1)`, so
    /// that its window is the whole sphere's chart and holds points of
    /// the sphere past the band from the disc outside the cap (the
    /// search reads them: its counts show stations off the cap read
    /// clear). The cap refuses, disc first and cap first. Red if a
    /// station is taken as a witness without the face's point door
    /// placing it on the cap: one such station clears the cap.
    #[test]
    fn a_point_off_the_cap_is_no_witness_for_it() {
        use crate::clearance::witness_stats;
        let frame = Frame::new(
            Point3::origin(),
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(3.0, 0.0, -1.0),
        );
        witness_stats::take();
        let read = asks_in(0.5 * band(), frame);
        let searches = witness_stats::take();
        assert!(
            searches.iter().any(|s| s.clear_off > 0),
            "the window reaches points off the cap past the band: {searches:?}"
        );
        assert!(
            read.iter().all(Option::is_some),
            "the cap half a band deep, charted about (1, 2, 3): {read:?}"
        );
    }

    /// REVIEW PROBE (delta 2, claim 2): new charts, finer depths, three budgets.
    #[test]
    fn review_probe_cap_scan_2() {
        use crate::clearance::witness_stats;
        let tol = Tol::witness();
        let band = band();
        let depths = [0.5, 0.9, 0.98, 1.02, 1.05, 1.1, 1.2, 1.35, 1.5, 1.7, 2.0, 2.5, 3.0, 7.0, 30.0, 300.0, 3000.0];
        let budgets: Vec<u32> = std::env::var("NR_BUDGETS").ok().map_or(vec![4096], |s| s.split(',').filter_map(|b| b.parse().ok()).collect());
        let n: usize = std::env::var("NR_FRAMES").ok().and_then(|s| s.parse().ok()).unwrap_or(40);
        let mut x = 0.6180339_f64;
        let mut next = || {
            x = (x * 9.871 + 0.2113).fract();
            2.0 * x - 1.0
        };
        let t0 = std::time::Instant::now();
        let first_frame: usize = std::env::var("NR_FIRST").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
        let mut bad = Vec::new();
        let mut most = 0u32;
        let (mut clear, mut refused, mut unbuilt) = (0u32, 0u32, 0u32);
        for k in 0..n {
            let rnd = [next(), next(), next(), next(), next(), next()];
            if k < first_frame {
                continue;
            }
            for &kk in &depths {
                let h = kk * band;
                let z = h - 1.0;
                let r = (1.0 - z * z).sqrt();
                // Adversarial families: the chart's pole inside the cap, on its rim, just outside;
                // the seam through the cap at a high latitude; generic.
                let (name, axis, uref) = match k % 5 {
                    0 => ("pole-in-cap", Vec3::new(r * 0.9 * rnd[0], r * 0.9 * rnd[1] * 0.4, -1.0), Vec3::new(0.0, 1.0, r * 0.9 * rnd[1] * 0.4)),
                    1 => ("pole-near-rim", Vec3::new(r * (1.0 + 0.2 * rnd[0]), 0.0, z), Vec3::new(0.0, 1.0, 0.0)),
                    2 => ("seam-high-lat", Vec3::new(1e-3 * (1.5 + rnd[0]), 0.0, 1.0), Vec3::new(1.0, 0.0, -1e-3 * (1.5 + rnd[0]))),
                    3 => ("equator-skew", Vec3::new(1.0, rnd[0], 1e-4 * rnd[1]), Vec3::new(-rnd[0], 1.0, 0.0)),
                    _ => ("generic", Vec3::new(rnd[0], rnd[1], rnd[2] + 0.03), Vec3::new(rnd[3] + 0.02, rnd[4], rnd[5])),
                };
                let frame = std::panic::catch_unwind(|| Frame::new(Point3::origin(), axis, uref));
                let Ok(frame) = frame else { unbuilt += 1; continue };
                let mut per_budget = Vec::new();
                for &b in &budgets {
                    let got = std::panic::catch_unwind(|| {
                        let (body, cap) = crate::test_support_fixtures::sphere_cap_framed(z, frame, tol);
                        let disc = body.faces().map(|(f, _)| f).find(|&f| f != cap).unwrap();
                        witness_stats::take();
                        let out = witness_stats::with_budget(b, || {
                            [[disc, cap], [cap, disc]].map(|faces| match body.asks_of(faces, Band::linear(tol).unwrap()) {
                                Ok(None) => 'C',
                                Ok(Some(EngineRefusal::Budget { stop: CellBudget::WitnessCells { .. }, .. })) => 'W',
                                Ok(Some(EngineRefusal::Budget { stop: CellBudget::WitnessFloor, .. })) => 'F',
                                Ok(Some(EngineRefusal::Budget { .. })) => 'R',
                                Ok(Some(EngineRefusal::Sliver { .. })) => 'S',
                                Ok(Some(_)) => '?',
                                Err(_) => 'n',
                            })
                        });
                        let cells = witness_stats::take().iter().filter(|s| s.stop == "found").map(|s| s.read).max().unwrap_or(0);
                        (out, cells)
                    });
                    match got {
                        Ok(([a, c], cells)) => {
                            most = most.max(cells);
                            per_budget.push(format!("{a}{c}"));
                        }
                        Err(_) => per_budget.push("PP".into()),
                    }
                }
                let first = per_budget[0].clone();
                if first == "PP" {
                    unbuilt += 1;
                } else if first == "CC" {
                    clear += 1;
                } else {
                    refused += 1;
                }
                let moved = per_budget.iter().any(|p| *p != first);
                let wrong = (kk >= 1.02 && first != "CC" && first != "PP") || (kk <= 0.98 && first.contains('C')) || first.contains('W') || first.contains('F') || first.contains('R') || first.contains('n') || first.contains('?');
                if moved || wrong {
                    eprintln!("[probe] ODD frame {k} {name} axis {axis:?} depth {kk}: {per_budget:?}");
                    bad.push(String::new());
                }
            }
            eprintln!("[probe] frame {k} done at {:.0?}: {clear} clear, {refused} refused, {unbuilt} unbuilt, most {most}, odd {}", t0.elapsed(), bad.len());
        }
        eprintln!("[probe] cap scan 2: {clear} clear, {refused} refused, {unbuilt} unbuilt, most cells before a witness {most}, budgets {budgets:?}");
        for b in &bad {
            eprintln!("[probe] ODD {b}");
        }
    }
}
