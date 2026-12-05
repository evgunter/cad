
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rv_probe {
    use super::{Cone, Dir, Picture, Reading, Sector, Sign};
    use geom_brep::LeverBounds;
    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Point3, UnitVec3, Vec3};

    fn band() -> Band {
        Band::new(1e-9, 1.5e-9).unwrap()
    }
    fn exact(x: f64, y: f64, z: f64, arm: f64) -> Dir<f64> {
        Dir::at(UnitVec3::squared(Vec3::new(x, y, z)), LeverBounds::Exact(fixture_lever(arm)))
    }
    fn between(x: f64, y: f64, z: f64, lo: f64, hi: f64) -> Dir<f64> {
        Dir::at(
            UnitVec3::squared(Vec3::new(x, y, z)),
            LeverBounds::Between { below: fixture_lever(lo), above: fixture_lever(hi) },
        )
    }

    /// P1: a probe's side of a sector's plane is levered at the probe's own
    /// arm, not the lesser of the probe's and the sector's rays'.
    #[test]
    fn p1_a_side_of_a_short_sectors_plane_is_read_at_the_probes_long_arm() {
        let p = Point3::origin();
        let m = Vec3::new(0.0, 0.0, 1.0);
        let sector = Sector { outward: m, apex: p, wedges: vec![(exact(1.0, 0.0, 0.0, 1.0), exact(0.0, 1.0, 0.0, 1.0))], closed: false };
        let cone = Cone::of(p, vec![sector]).unwrap();
        let rd = Reading::plain(band());
        let probe_long = exact(1.0, 1.0, 1e-11, 1e3);
        let probe_short = exact(1.0, 1.0, 1e-11, 1.0);
        let long = cone.side(&cone.sectors[0], probe_long, rd);
        let short = cone.side(&cone.sectors[0], probe_short, rd);
        let place = cone.sectors[0].place(p, probe_long, rd).ok();
        let against = cone.reads_given(probe_long, &[], rd).ok();
        panic!("P1 long-arm probe side {long:?}; same direction at arm 1 side {short:?}; place {place:?}; material {against:?}");
    }

    /// P2: the ruling's worked counterexample.
    #[test]
    fn p2_the_worked_counterexample() {
        let p = Point3::origin();
        let n = Vec3::new(0.0, 0.0, 1.0);
        let c0 = (1.0f64 - 0.09).sqrt();
        let c1 = (1.0f64 - 0.04).sqrt();
        let u0 = between(c0, 0.0, 0.3, 1.0, 3.0);
        let u1 = between(0.0, c1, -0.2, 1.0, 3.0);
        let rd = Reading::plain(band());
        let mid = Picture::mid(u0, u1);
        let meet = Picture::meet(u0, u1, Picture::offset(u0, p, n), Picture::offset(u1, p, n));
        panic!(
            "P2 mid side {:?} (offset {:e}, arm {:?}); meet offset {:e} side {:?}; u0 {:?} u1 {:?}",
            Picture::side(mid, p, n, rd).ok(), Picture::offset(mid, p, n), mid.arm(),
            Picture::offset(meet, p, n), Picture::side(meet, p, n, rd).ok(),
            Picture::side(u0, p, n, rd).ok(), Picture::side(u1, p, n, rd).ok()
        );
    }

    /// P3: opposite directions' mid; P4: the slack rule's Zero.
    #[test]
    fn p3_p4_opposites_and_slack_zero() {
        let p = Point3::origin();
        let n = Vec3::new(0.0, 0.0, 1.0);
        let a = exact(1.0, 0.0, 0.0, 1.0);
        let b = exact(-1.0, 0.0, 0.0, 1.0);
        let mid = Picture::mid(a, b);
        let rd = Reading::plain(band());
        let side = Picture::side(mid, p, n, rd).ok();
        let turn = Picture::turn(a, p, n, mid, rd).ok();
        let clears = Picture::clears(a, p, b, super::ArcReach::Near, rd).is_ok();
        let tied = Reading::tied(band(), 1e-9);
        let z = Picture::side(exact(1.0, 0.0, 5e-10, 1.0), p, n, tied).ok();
        let z2 = Picture::side(exact(1.0, 0.0, 2.4e-9, 1.0), p, n, tied).ok();
        let z3 = Picture::side(exact(1.0, 0.0, 4e-9, 1.0), p, n, tied).ok();
        panic!("P3 mid of opposites {:?} side {side:?} turn {turn:?} clears {clears}; P4 slack 2e-9: d=5e-10 -> {z:?}, d=2.4e-9 -> {z2:?}, d=4e-9 -> {z3:?}", mid.unit().get());
    }

    /// P5: a turn Zero against a drawn probe places it on the bound.
    #[test]
    fn p5_a_drawn_probes_zero_is_placed_on_a_bound() {
        let p = Point3::origin();
        let m = Vec3::new(0.0, 0.0, 1.0);
        let a = exact(1.0, 0.0, 0.0, 1.0);
        let b = exact(0.0, 1.0, 0.0, 1.0);
        let sector = Sector { outward: m, apex: p, wedges: vec![(a, b)], closed: false };
        let rd = Reading::plain(band());
        let far = exact(1.0, 5e-10, 0.0, 1e3);
        let drawn = Dir::drawn(far.unit(), far, a);
        panic!("P5 undrawn long probe place {:?}; drawn (arm 1) place {:?}; turn sign {:?}", sector.place(p, far, rd).ok(), sector.place(p, drawn, rd).ok(), Picture::turn(a, p, m, far, rd).ok() == Some(Sign::Zero));
    }
}
