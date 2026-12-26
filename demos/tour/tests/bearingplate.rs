//! `demo_tour::bearingplate`'s tests.

mod tests {
    use demo_tour::bearingplate::{MM, SPIGOT_GAP, apart, build, spigot_clears, stop};
    use pncad::geom_core::{RigidMotion, Tol};
    use pncad::topo::Isometry;

    /// The stop builds, and with it every assertion it makes: the
    /// published hole pattern, the drilled volumes and the fit.
    #[test]
    fn the_stop_builds_the_bracket_and_its_plate() {
        let stop = stop(Tol::witness());
        assert_eq!(stop.bodies.len(), 2, "the bracket and the plate");
    }

    /// **The fit checks can fail.** A plate 0.2 mm off centre fouls the
    /// pilot, a dowel fouls neither part once drilled for and a larger
    /// one fouls both, and the spigot's gap is not certified past its
    /// size.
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

        let clears =
            |gap| spigot_clears(&fit.bracket, &fit.plate, fit.flange.pilot.radius, gap, tol);
        assert!(clears(0.99 * SPIGOT_GAP), "the gap it has");
        assert!(!clears(1.01 * SPIGOT_GAP), "a gap it has not");
    }
}
