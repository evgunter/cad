//! `demo_tour::projectbox`'s tests.

mod tests {
    use demo_tour::projectbox::stop;
    use pncad::geom_core::Tol;

    /// **The bored box and its halves pass their tiers, and the above
    /// half is three outer shells.** Building the stop
    /// asserts the chain's per-op volume oracle and Seamed kind, the
    /// halves' section rings and `plane_section`'s areas against their
    /// closed forms; this adds what `demo_tour::run_body`
    /// asserts on the tour pass (tier 3′ on each body with its contact
    /// records), and the above half's
    /// pieces: the cut frees the two bored bosses' tops, so that half is
    /// the walls' piece and two caps, each bounding material, and each a
    /// solid of its own.
    #[test]
    fn the_bored_box_and_its_halves_pass_their_tiers_and_the_above_half_is_three_solids() {
        use pncad::topo::ShellRole;
        let tol = Tol::witness();
        let stop = stop(tol);
        let [boxbody, above, below] = &stop.bodies[..] else {
            panic!("the box and its two halves");
        };
        for part in [boxbody, above, below] {
            let body = part.finish().expect("the scene hands it over finished");
            body.validate_pseudomanifold(body.records(), tol)
                .unwrap_or_else(|e| panic!("{}: tier 3′: {e:?}", part.name));
        }
        let above = above.finish().expect("the scene hands it over finished");
        let shells: Vec<_> = above.shells().map(|(k, _)| k).collect();
        let roles: Vec<ShellRole> = pncad::topo::classify_shells_of(above, &shells, tol)
            .expect("the above half's shells classify")
            .into_iter()
            .map(|c| c.role)
            .collect();
        assert_eq!(roles, [ShellRole::Outer; 3], "the above half's shell roles");
        assert_eq!(above.solids().count(), 3, "one solid per piece");
    }
}
