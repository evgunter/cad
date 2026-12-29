//! `demo_tour::springs`'s tests.

mod tests {
    use core::f64::consts::PI;
    use demo_tour::springs::*;
    use pncad::geom_core::Tol;

    /// The stop builds, and with it the assertions `springs::stop` makes:
    /// both volumes and where both stand, the walls that keep their
    /// distance from the axis on the one spring and stray from it on the
    /// other, and the roll of the wire that strays.
    #[test]
    fn the_stop_builds_both_springs() {
        let stop = stop(Tol::witness());
        let names: Vec<_> = stop.bodies.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, ["spring_on_a_path", "spring_on_a_screw"]);
    }

    /// The round-wire spring's own volume and area, from an independent
    /// quadrature of its patches ([`demo_tour::patch_quadrature`]),
    /// against the [`ROUND_V`] and [`ROUND_A`] that the scene holds the
    /// kernel's certified bracket to.
    #[test]
    fn the_round_springs_own_quadrature_is_the_pinned_oracle() {
        let tol = Tol::witness();
        let body = on_a_path(round_wire(tol), PER_TURN, tol).expect("the round-wire spring");
        let cap = |_o: [f64; 3], _n: [f64; 3]| PI * WIRE_H * WIRE_H;
        let about = [[0.0; 3], [PATH_AXIS.0, PATH_AXIS.1, 0.08]];
        let coarse = demo_tour::patch_quadrature::measure(&body, 24, &about, cap);
        let fine = demo_tour::patch_quadrature::measure(&body, 32, &about, cap);
        println!("round spring oracle: coarse {coarse:?}, fine {fine:?}");
        let rel = |a: f64, b: f64| (a - b).abs() / b.abs();
        assert!(
            rel(coarse.volume[0], fine.volume[0]) <= 1e-12
                && rel(coarse.area, fine.area) <= 1e-12
                && rel(fine.volume[0], fine.volume[1]) <= 1e-12,
            "the oracle converges and its shell closes: {coarse:?} vs {fine:?}"
        );
        assert!(
            rel(fine.volume[0], ROUND_V) <= 1e-12 && rel(fine.area, ROUND_A) <= 1e-12,
            "the round spring measures V = {:e}, A = {:e} against the pinned {ROUND_V:e}, \
             {ROUND_A:e}",
            fine.volume[0],
            fine.area
        );
    }

    /// **The gap to `A·L` is discretization, not a volume error.** The
    /// stop caps the gap at [`COIL_GAP`]; a cap alone cannot tell a
    /// skinning gap from a wrong volume, so this doubles the stations a
    /// turn up to [`PER_TURN`] and asserts the gap stays negative (the
    /// slabs fall short of the tube), shrinks at least at second order
    /// and lands under the cap: a volume bias of either sign larger than
    /// the cap reds it. The doubling stops at [`PER_TURN`]: past it the
    /// gap meets the path's own shortfall from the helix, which no station
    /// count moves.
    #[test]
    fn the_path_springs_volume_gap_converges_at_least_at_second_order() {
        let tol = Tol::witness();
        let want = along_the_helix(4.0 * WIRE_H * WIRE_H);
        let gap = |per_turn| {
            let body = on_a_path(square_wire(tol), per_turn, tol).expect("the spring");
            let v = pncad::topo::mass_properties(
                &demo_tour::booleans::at_rest(&body, tol),
                tol,
                demo_tour::printed(),
            )
            .expect("the spring's volume")
            .enclosure
            .volume;
            (v - want) / want
        };
        let (coarse, fine) = (gap(PER_TURN / 2), gap(PER_TURN));
        println!("gap {coarse:.4e} -> {fine:.4e}");
        assert!(
            (-COARSE_GAP..0.0).contains(&coarse)
                && (-COIL_GAP..0.0).contains(&fine)
                && fine.abs() <= coarse.abs() / 4.0,
            "the A·L gap went {coarse:.3e} -> {fine:.3e} on doubling the stations"
        );
    }

    /// The cap on the gap at half [`PER_TURN`] stations a turn.
    const COARSE_GAP: f64 = 7e-5;
}
