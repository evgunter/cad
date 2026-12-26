//! `demo_tour::bearingplate`'s tests.

mod tests {
    use demo_tour::bearingplate::{MM, SPIGOT_GAP, apart, build, spigot_clears, stop};
    use pncad::geom_core::{RigidMotion, Tol};
    use pncad::topo::Isometry;
    use pncad::topo::clearance::BoundVerdict;

    /// The stop builds, and with it every assertion it makes: the
    /// published hole pattern, the drilled volumes and the fit.
    #[test]
    fn the_stop_builds_the_bracket_and_its_plate() {
        let stop = stop(Tol::witness());
        assert_eq!(stop.bodies.len(), 2, "the bracket and the plate");
    }

    /// **The fit checks can fail.** A plate 0.2 mm off centre fouls the
    /// pilot, a dowel larger than its hole fouls both parts, and half as
    /// much gap again as the spigot has is violated, with a pair of
    /// points that shows it.
    #[test]
    fn a_plate_off_centre_and_a_tight_gap_are_caught() {
        let tol = Tol::witness();
        let fit = build(tol);
        let aside = fit.flange.frame.u().get() * (0.2 * MM);
        let aside = Isometry::Proper(RigidMotion::translation(aside).expect("a finite move"));
        let off_centre = fit.plate.moved_by(&aside, tol).expect("the plate moves");
        assert!(
            !apart(&fit.bracket, &off_centre, tol),
            "off centre by 0.2 mm"
        );

        for at in fit.flange.dowels() {
            for (r, fits) in [(0.95 * MM, true), (1.05 * MM, false)] {
                let dowel = fit.flange.pin(at, r, tol);
                assert_eq!(apart(&fit.bracket, &dowel, tol), fits, "bracket, r = {r}");
                assert_eq!(apart(&fit.plate, &dowel, tol), fits, "plate, r = {r}");
            }
        }

        // A definite violation, told from a sweep that gave up.
        let pilot = fit.flange.pilot.radius;
        let clears = |gap| spigot_clears(&fit.bracket, &fit.plate, pilot, gap, tol);
        let held = clears(SPIGOT_GAP);
        assert!(matches!(held, BoundVerdict::Holds), "its gap: {held:?}");
        match clears(1.5 * SPIGOT_GAP) {
            BoundVerdict::Violated(d) => assert!(
                (SPIGOT_GAP - tol.eps()..1.5 * SPIGOT_GAP).contains(&d),
                "the pair that shows it is {d:e} m apart"
            ),
            other => panic!("a gap it has not: {other:?}"),
        }
    }
}
