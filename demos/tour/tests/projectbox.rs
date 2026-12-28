//! `demo_tour::projectbox`'s tests.

mod tests {
    use crate::common::coil_loft::{WIRE_H, coil_loft};
    use core::f64::consts::PI;
    use demo_tour::projectbox::stop;
    use pncad::authoring::p2;
    use pncad::geom_core::Tol;
    use pncad::prelude::circle_split;

    /// **The bored box, its halves and the spring pass their tiers,
    /// and the above half is three outer shells.** Building the stop
    /// asserts the chain's per-op volume oracle and Seamed kind, the
    /// halves' section rings, `plane_section`'s areas against their
    /// closed forms and the spring's volume and footing; this adds what `demo_tour::run_body`
    /// asserts on the tour pass (tier 3′ on the box with its contact
    /// records, tier 3 on every other body), and the above half's
    /// pieces: the cut frees the two bored bosses' tops, so that half is
    /// the walls' piece and two caps, each bounding material, and each a
    /// solid of its own.
    #[test]
    fn the_bored_box_its_halves_and_the_spring_pass_their_tiers_and_the_above_half_is_three_solids()
    {
        use pncad::topo::ShellRole;
        let tol = Tol::witness();
        let stop = stop(tol);
        let [boxbody, spring, above, below, spring_below] = &stop.bodies[..] else {
            panic!("the box, its spring, the box's two halves and the spring again");
        };
        let contacts = boxbody
            .contacts
            .as_ref()
            .expect("the box is a boolean result");
        pncad::topo::validate_pseudomanifold_certificate(&boxbody.body, contacts, tol)
            .expect("the box: tier 3′ with its contact records");
        for part in [spring, above, below, spring_below] {
            pncad::topo::validate_geometric_certificate(&part.body, tol)
                .unwrap_or_else(|e| panic!("{}: tier 3: {e:?}", part.name));
        }
        let shells: Vec<_> = above.body.shells().map(|(k, _)| k).collect();
        let roles: Vec<ShellRole> = pncad::topo::classify_shells_of(
            &demo_tour::booleans::at_rest(&above.body, tol),
            &shells,
            tol,
        )
        .expect("the above half's shells classify")
        .into_iter()
        .map(|c| c.role)
        .collect();
        assert_eq!(roles, [ShellRole::Outer; 3], "the above half's shell roles");
        assert_eq!(above.body.solids().count(), 3, "one solid per piece");
    }

    /// **A long rational loft's certified volume holds its own**: a round
    /// wire lofted along six turns ([`coil_loft`]), its bracket against an
    /// independent quadrature of its patches
    /// ([`demo_tour::patch_quadrature`]).
    #[test]
    fn a_round_wires_long_loft_measures_its_own_quadrature() {
        let tol = Tol::witness();
        let round = circle_split(p2(0.0, 0.0), WIRE_H, 4, 0.0, tol).expect("a round wire");
        let body = coil_loft(round.into(), tol);
        let cap = |_o: [f64; 3], _n: [f64; 3]| PI * WIRE_H * WIRE_H;
        let about = [[0.0; 3], [0.0, 0.0, 0.24]];
        let coarse = demo_tour::patch_quadrature::measure(&body, 24, &about, cap);
        let fine = demo_tour::patch_quadrature::measure(&body, 32, &about, cap);
        println!("round coil oracle: coarse {coarse:?}, fine {fine:?}");
        let rel = |a: f64, b: f64| (a - b).abs() / b.abs();
        assert!(
            rel(coarse.volume[0], fine.volume[0]) <= 1e-12
                && rel(coarse.area, fine.area) <= 1e-12
                && rel(fine.volume[0], fine.volume[1]) <= 1e-12,
            "the oracle converges and its shell closes: {coarse:?} vs {fine:?}"
        );
        let measured = pncad::topo::mass_properties(&body, tol, demo_tour::printed())
            .expect("the coil's volume");
        assert_eq!(
            measured.stop,
            pncad::topo::Stop::Met,
            "the volume stops short of the printed precision at ε = {:e}",
            tol.eps()
        );
        let props = measured.enclosure;
        assert!(
            (props.volume - fine.volume[0]).abs() <= props.volume_pad
                && (props.surface_area - fine.area).abs() <= props.area_pad,
            "V = {} ± {:.1e} and A = {} ± {:.1e} against the body's own {} and {}",
            props.volume,
            props.volume_pad,
            props.surface_area,
            props.area_pad,
            fine.volume[0],
            fine.area
        );
    }
}
