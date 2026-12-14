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
    /// ([`crate::test_support_fixtures::sphere_cap`]) and its rim's
    /// disc: the cap's two vertices and two edges all lie on the rim the
    /// disc shares, so the cap has no part beside the disc and only the
    /// wholeness ask reads it.
    fn asks(h: f64) -> Option<EngineRefusal> {
        asks_in(
            h,
            Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        )
    }

    /// [`asks`] with the cap's sphere charted by `frame`.
    fn asks_in(h: f64, frame: Frame<f64>) -> Option<EngineRefusal> {
        let tol = Tol::witness();
        let (body, cap) = crate::test_support_fixtures::sphere_cap_framed(h - 1.0, frame, tol);
        let disc = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| k != cap)
            .expect("the rim's disc");
        body.asks_of([disc, cap], Band::linear(tol).unwrap())
            .unwrap_or_else(|e| panic!("the cap {h} deep: no window: {e:?}"))
    }

    /// **A cap a thousandth and a ten-thousandth deep has a point past
    /// the band from its disc, and one half a band deep has none**: its
    /// boundary gives no witness (every point of it is on the disc), so
    /// the witness is a station of a cell of the cap decided inside, near
    /// its pole. Half a band deep, no point of the cap stands past the
    /// band from the disc, and the ask refuses on its budget.
    #[test]
    fn a_caps_point_past_the_band_from_the_disc_on_its_rim_is_found() {
        let band = Band::linear(Tol::witness()).unwrap().escalate();
        for h in [1e-3, 1e-4] {
            let read = asks(h);
            assert!(read.is_none(), "the cap {h} deep: {read:?}");
        }
        let thin = asks(0.5 * band);
        assert!(
            matches!(
                thin,
                Some(EngineRefusal::Budget {
                    stop: CellBudget::RunCuts { .. },
                    ..
                })
            ),
            "the cap half a band deep: {thin:?}"
        );
    }

    /// **A thin cap across its sphere chart's seam is found past the band
    /// from its disc**: the cap a thousand bands and a hundred bands deep
    /// (a hundred-thousandth and a millionth at the witness tolerance),
    /// its middle on the seam at the chart's equator (the sphere charted
    /// about `+y` from `−z`), so its window runs the whole turn of
    /// longitude while the cap spans a few thousandths of it. Its
    /// boundary, the rim, lies on the disc; only a station of a cell
    /// decided inside can clear, and a cell is decided inside only once
    /// it is narrower than the cap. Seven halvings each way of the window
    /// leave cells a hundred and twenty-eighth of a turn wide, wider than
    /// the cap. Red where the search stops at a count of halvings rather
    /// than at the band's scale.
    #[test]
    fn a_thin_cap_across_its_charts_seam_is_found_past_the_band_from_its_disc() {
        let band = Band::linear(Tol::witness()).unwrap().escalate();
        for h in [1e3 * band, 1e2 * band] {
            let read = asks_in(
                h,
                Frame::new(Point3::origin(), Vec3::unit_y(), -Vec3::unit_z()),
            );
            assert!(read.is_none(), "the cap {h} deep across the seam: {read:?}");
        }
    }

    /// REVIEW PROBE (claims 6, 13): caps of several depths, both orders,
    /// both charts, timed.
    #[test]
    fn review_probe_thin_caps() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap().escalate();
        let frames = [
            ("pole", Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())),
            ("seam", Frame::new(Point3::origin(), Vec3::unit_y(), -Vec3::unit_z())),
        ];
        let only: Option<f64> = std::env::var("NR_CAP").ok().and_then(|s| s.parse().ok());
        for (name, frame) in frames {
            for k in [0.5, 1.2, 2.0, 3.0, 5.0, 10.0, 30.0, 100.0, 1000.0, 1e5] {
                if only.is_some_and(|o| o != k) {
                    continue;
                }
                let h = k * band;
                let (body, cap) = crate::test_support_fixtures::sphere_cap_framed(h - 1.0, frame, tol);
                let disc = body.faces().map(|(f, _)| f).find(|&f| f != cap).unwrap();
                for (order, faces) in [("disc,cap", [disc, cap]), ("cap,disc", [cap, disc])] {
                    let t = std::time::Instant::now();
                    let read = body.asks_of(faces, Band::linear(tol).unwrap());
                    eprintln!(
                        "[probe] cap {name} {k} bands deep, asked {order}: {} in {:.2?}",
                        match &read {
                            Ok(None) => "None (clear)".to_string(),
                            Ok(Some(r)) => r.payload(),
                            Err(e) => format!("no window: {}", e.payload()),
                        },
                        t.elapsed()
                    );
                }
            }
        }
    }
}
