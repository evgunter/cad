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

    /// The cap's two charts: about `+z` from `+x`, its pole the chart's
    /// pole; and about `+y` from `−z`, its middle on the chart's seam at
    /// the equator, so the window runs the whole turn of longitude while
    /// the cap spans a few thousandths of it.
    fn charts() -> [(&'static str, Frame<f64>); 2] {
        [
            (
                "at the pole",
                Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ),
            (
                "across the seam",
                Frame::new(Point3::origin(), Vec3::unit_y(), -Vec3::unit_z()),
            ),
        ]
    }

    /// The band the asks read at, the cap's depth unit.
    fn band() -> f64 {
        Band::linear(Tol::witness()).unwrap().escalate()
    }

    /// The charts the cap scan reads: the two above, R1's seven and ten
    /// tilted frames from a fixed seed.
    fn scan_charts(h: f64) -> Vec<(String, Frame<f64>)> {
        let z = h - 1.0;
        let r = (1.0 - z * z).sqrt();
        let mut out: Vec<(String, Frame<f64>)> = vec![
            ("pole".into(), Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())),
            ("antipole".into(), Frame::new(Point3::origin(), -Vec3::unit_z(), Vec3::unit_x())),
            ("seam".into(), Frame::new(Point3::origin(), Vec3::unit_y(), -Vec3::unit_z())),
            ("tilt".into(), Frame::new(Point3::origin(), Vec3::new(1.0, 2.0, 3.0), Vec3::new(3.0, 0.0, -1.0))),
            ("tilt2".into(), Frame::new(Point3::origin(), Vec3::new(0.3, -1.0, 0.2), Vec3::new(1.0, 0.3, 0.0))),
            ("nearpole".into(), Frame::new(Point3::origin(), Vec3::new(1e-6, 0.0, 1.0), Vec3::new(0.0, 1.0, 0.0))),
            ("rimpole".into(), Frame::new(Point3::origin(), Vec3::new(r, 0.0, z), Vec3::new(0.0, 1.0, 0.0))),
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

    /// Probe: each refusal of the cap scan with the witness search's
    /// counts, at the budget `CAP_BUDGET` (default the search's own).
    #[test]
    #[ignore = "probe: prints the cap scan's causes"]
    fn cap_scan_causes() {
        use crate::clearance::witness_stats;
        let budget: u32 = std::env::var("CAP_BUDGET").ok().and_then(|v| v.parse().ok()).unwrap_or(witness_stats::budget());
        let only = std::env::var("CAP_CHART").ok();
        let depths: Vec<f64> = std::env::var("CAP_DEPTHS").ok().map_or(vec![0.5, 0.9, 1.02, 1.05, 1.1, 1.15, 1.2, 1.3, 1.5, 1.7, 2.0, 2.5, 3.0, 5.0, 10.0, 100.0, 1000.0], |v| v.split(',').map(|x| x.parse().unwrap()).collect());
        for (ci, (chart, _)) in scan_charts(band()).into_iter().enumerate() {
            if only.as_deref().is_some_and(|o| o != chart) {
                continue;
            }
            let t = std::time::Instant::now();
            let mut line = String::new();
            let mut notes = Vec::new();
            for &k in &depths {
                let frame = scan_charts(k * band())[ci].1;
                witness_stats::take();
                let read = witness_stats::with_budget(budget, || asks_in(k * band(), frame));
                let searches = witness_stats::take();
                let mark: String = read.iter().map(|r| match r {
                    None => 'C',
                    Some(EngineRefusal::Budget { stop: CellBudget::WitnessCells { .. }, .. }) => 'W',
                    Some(EngineRefusal::Budget { stop: CellBudget::RunCuts { .. }, .. }) => 'R',
                    Some(EngineRefusal::Sliver { .. }) => 'S',
                    Some(_) => '?',
                }).collect();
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

    /// **A cap with a point past the band from its disc is found clear,
    /// at every depth and in either chart**: its boundary, the rim, lies
    /// on the disc, so the witness is a station of the cap away from it,
    /// near its pole. From 1.2 bands deep to a thousand, at the chart's
    /// pole and across its seam.
    #[test]
    fn a_cap_with_a_point_past_the_band_is_found_clear_at_every_depth_and_chart() {
        for (chart, frame) in charts() {
            for k in [1.2, 2.0, 3.0, 5.0, 10.0, 30.0, 100.0, 1000.0] {
                let read = asks_in(k * band(), frame);
                assert!(
                    read.iter().all(Option::is_none),
                    "the cap {k} bands deep {chart}, disc first and cap first: {read:?}"
                );
            }
        }
    }

    /// **A cap within the band of its disc has no point to find and
    /// refuses**: half a band deep, at the chart's pole and across its
    /// seam.
    #[test]
    fn a_cap_within_the_band_of_its_disc_refuses() {
        for (chart, frame) in charts() {
            let read = asks_in(0.5 * band(), frame);
            assert!(
                read.iter().all(|r| matches!(
                    r,
                    Some(EngineRefusal::Budget {
                        stop: CellBudget::WitnessCells { .. },
                        ..
                    })
                )),
                "the cap half a band deep {chart}, disc first and cap first: {read:?}"
            );
        }
    }
}
