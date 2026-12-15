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

    /// REVIEW PROBE (delta claim 2): the cap table over more charts and depths.
    #[test]
    fn review_probe_cap_table() {
        let tol = Tol::witness();
        let band = band();
        let depths = [0.5, 0.9, 1.02, 1.05, 1.1, 1.2, 1.5, 2.0, 3.0, 5.0, 10.0, 30.0, 100.0, 1000.0, 1e5];
        let only: Option<String> = std::env::var("NR_CHART").ok();
        for chart in ["pole", "antipole", "seam", "tilt", "nearpole", "rimpole", "tilt2"] {
            if only.as_deref().is_some_and(|o| o != chart) {
                continue;
            }
            let mut line = String::new();
            let t = std::time::Instant::now();
            for k in depths {
                let h = k * band;
                let z = h - 1.0;
                let r = (1.0 - z * z).sqrt();
                let frame = match chart {
                    "pole" => Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    "antipole" => Frame::new(Point3::origin(), -Vec3::unit_z(), Vec3::unit_x()),
                    "seam" => Frame::new(Point3::origin(), Vec3::unit_y(), -Vec3::unit_z()),
                    "tilt" => Frame::new(Point3::origin(), Vec3::new(1.0, 2.0, 3.0), Vec3::new(3.0, 0.0, -1.0)),
                    "tilt2" => Frame::new(Point3::origin(), Vec3::new(0.3, -1.0, 0.2), Vec3::new(1.0, 0.3, 0.0)),
                    "nearpole" => Frame::new(Point3::origin(), Vec3::new(1e-6, 0.0, 1.0), Vec3::new(0.0, 1.0, 0.0)),
                    _ => Frame::new(Point3::origin(), Vec3::new(r, 0.0, z), Vec3::new(0.0, 1.0, 0.0)),
                };
                let got = std::panic::catch_unwind(|| {
                    let (body, cap) = crate::test_support_fixtures::sphere_cap_framed(z, frame, tol);
                    let disc = body.faces().map(|(f, _)| f).find(|&f| f != cap).unwrap();
                    [[disc, cap], [cap, disc]].map(|faces| match body.asks_of(faces, Band::linear(tol).unwrap()) {
                        Ok(None) => 'C',
                        Ok(Some(EngineRefusal::Budget { stop: CellBudget::WitnessCells { .. }, .. })) => 'W',
                        Ok(Some(EngineRefusal::Budget { stop: CellBudget::RunCuts { .. }, .. })) => 'R',
                        Ok(Some(EngineRefusal::Sliver { .. })) => 'S',
                        Ok(Some(_)) => '?',
                        Err(_) => 'n',
                    })
                });
                let cell = match got {
                    Ok([a, b]) => format!("{a}{b}"),
                    Err(_) => "PP".to_string(),
                };
                line.push_str(&format!(" {k}:{cell}"));
            }
            eprintln!("[probe] cap {chart}:{line} ({:.1?})", t.elapsed());
        }
    }
}
