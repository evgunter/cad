//! `demo_tour::klein`'s tests.

mod verbs_gate_r1_probes {
    //! The bottle's two boolean walls, as a TEST rather than only as
    //! a run-the-whole-tour probe.
    //!
    //! `wall_probes` reaches these two through a full render pass, so
    //! a change to the boxes under the operand gate could only be
    //! re-measured by rebuilding and re-running the tour. That is a
    //! twenty-minute answer to a one-second question, and the walls
    //! are exactly what an operand-gate change moves.
    //!
    //! The scene's own reading of them, `joins_measure`, so the two
    //! cannot drift.

    use demo_tour::klein::*;
    use pncad::geom_core::Tol;

    #[test]
    fn the_bottle_joins_and_cuts_to_its_volumes() {
        let tol = Tol::witness();
        let Bottle { bulb, top } = bottle::<f64>(tol);
        joins_measure(&bulb, &top, tol);
    }
}

mod r1_mesh2_review_probes {
    //! R1 review probes for MESH-2 (PR #1421, issue 555): the
    //! flare-angle × rim-radius lottery cells, exercised through the
    //! public `mesh::tessellate` door on the real Klein bulb. The
    //! probe PRINTS each cell's outcome rather than asserting, so the
    //! identical file runs on the merge base (where the four cells
    //! should refuse) and on the head (where they should mesh).

    use core::f64::consts::PI;
    use demo_tour::klein::*;
    use pncad::geom_core::Tol;
    use pncad::sweep::Revolution;

    #[test]
    fn r1_lottery_cells_outcomes() {
        let tol = Tol::witness();
        for (alpha_deg, rim) in [
            (24.0_f64, 0.85_f64), // PR re-sweep cell
            (26.0, 0.75),         // PR re-sweep cell
            (30.0, 0.85),         // issue 555 cell
            (34.0, 1.00),         // issue 555 cell
            (30.0, 0.80),         // the shipped bottle: control, always meshed
            (28.0, 0.85),         // an "ok" neighbour in both sweeps
        ] {
            let body = bulb::<f64>(
                band::<f64>(&meridian_at(alpha_deg * PI / 180.0, RF, rim, RLOOP), tol),
                Revolution::Full,
                tol,
            );
            match pncad::mesh::tessellate(
                &demo_tour::booleans::at_rest(&body, pncad::geom_core::Tol::witness()),
                1e-2,
                tol,
            ) {
                Ok(m) => println!(
                    "R1PROBE cell ({alpha_deg}, {rim}): MESHED {} triangles",
                    pncad::mesh::validate::triangle_count(&m)
                ),
                Err(e) => println!("R1PROBE cell ({alpha_deg}, {rim}): REFUSED {e:?}"),
            }
        }
    }
}
