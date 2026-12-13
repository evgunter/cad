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
    use geom_core::{Band, Tol};

    /// The two asks of the sphere cap `h` deep below its rim
    /// ([`crate::test_support_fixtures::sphere_cap`]) and its rim's
    /// disc: the cap's two vertices and two edges all lie on the rim the
    /// disc shares, so the cap has no part beside the disc and only the
    /// wholeness ask reads it.
    fn asks(h: f64) -> Option<EngineRefusal> {
        let tol = Tol::witness();
        let (body, cap) = crate::test_support_fixtures::sphere_cap(h - 1.0, tol);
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
}
