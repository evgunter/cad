//! `demo_tour::klein`'s tests.

mod loop_volume_grid {
    //! **The loop's volume over its knots, its degree and its place.**
    //! The same tube, swept with two semicircles or with eighth arcs a
    //! wall, at 9 or 17 stations, at v-degree 2 or 3, here or moved
    //! across the world origin: tier 3 decides each one's sign, the
    //! continuation meets the printed precision, and the bracket holds
    //! the body's own volume from an independent quadrature of its
    //! patches ([`demo_tour::patch_quadrature`]). The sweeps differ between
    //! cells (a coarse skin differs from A·L by up to 1 %), so each
    //! cell is held to its own body's oracle, not to A·L.

    use core::f64::consts::PI;
    use demo_tour::klein::*;
    use pncad::authoring::p2;
    use pncad::geom_core::Vec3;
    use pncad::geom_core::{RigidMotion, Tol};
    use pncad::prelude::circle_split;
    use pncad::prelude::{ConstructedLoop, circle};

    #[test]
    fn the_loops_volume_holds_its_own_quadrature_whatever_its_knots_degree_or_place() {
        let tol = Tol::witness();
        let m = meridian();
        let spine = exact_spine(&m);
        let ring = PI * (m.ro.powi(2) - m.ri.powi(2));
        // Across the origin: the loop's arcs straddle it.
        let across = Vec3::new(-1.2, 0.0, -1.8);
        for (arcs, stations, v_degree, moved) in [
            (2, 9, 2, false),
            (2, 9, 3, false),
            (4, 9, 3, false),
            (8, 9, 3, false),
            (2, 17, 3, true),
        ] {
            let cell = format!(
                "{arcs} arcs a wall, {stations} stations, v-degree {v_degree}{}",
                if moved {
                    ", moved across the origin"
                } else {
                    ""
                }
            );
            let section: Vec<ConstructedLoop<f64>> = [m.ro, m.ri]
                .into_iter()
                .map(|r| {
                    if arcs == 2 {
                        circle(p2(0.0, 0.0), r, tol).expect("a wall").into()
                    } else {
                        circle_split(p2(0.0, 0.0), r, arcs, 0.0, tol)
                            .expect("a wall")
                            .into()
                    }
                })
                .collect();
            let body = swept_loop::<f64>(&spine, &section, stations, v_degree, tol)
                .unwrap_or_else(|e| panic!("{cell}: the loop sweeps: {e:?}"));
            let body = if moved {
                let motion = RigidMotion::translation(across).expect("a translation");
                pncad::topo::transform_rigid(&body, &motion)
                    .unwrap_or_else(|e| panic!("{cell}: the loop moves: {e:?}"))
            } else {
                body
            };
            let measured = pncad::topo::validate_geometric_certificate(&body, tol)
                .unwrap_or_else(|e| panic!("{cell}: tier 3 refuses: {e:?}"))
                .measure(demo_tour::printed())
                .unwrap_or_else(|e| panic!("{cell}: the volume refuses: {e:?}"));
            assert_eq!(
                measured.stop,
                pncad::topo::Stop::Met,
                "{cell}: the volume stops short of the printed precision at ε = {:e}",
                tol.eps()
            );
            let props = measured.enclosure;
            let c = if moved {
                across
            } else {
                Vec3::new(0.0, 0.0, 0.0)
            };
            let about = [[c.x, c.y, c.z], [RLOOP + c.x, c.y, ZTOP + c.z]];
            let coarse = demo_tour::patch_quadrature::measure(&body, 16, &about, |_, _| ring);
            let oracle = demo_tour::patch_quadrature::measure(&body, 24, &about, |_, _| ring);
            let [v0, v1] = oracle.volume[..] else {
                unreachable!("two reference points")
            };
            assert!(
                (coarse.volume[0] - v0).abs() <= 1e-12 * v0 && (v0 - v1).abs() <= 1e-12 * v0,
                "{cell}: the oracle converges and its shell closes: {coarse:?} vs {oracle:?}"
            );
            println!(
                "{cell} at ε = {:e}: V = {} ± {:.1e}, oracle {v0}",
                tol.eps(),
                props.volume,
                props.volume_pad
            );
            assert!(
                (props.volume - v0).abs() <= props.volume_pad,
                "{cell}: the loop's V = {} ± {:.1e} misses its own quadrature's {v0}",
                props.volume,
                props.volume_pad
            );
        }
    }
}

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
    //! Same pins as the walls themselves — one matcher each,
    //! `wall3_pinned` and `wall4_pinned`, so the two cannot drift.
    //!
    //! Wall 4 is a SUBTRACT of the same pair, read through the doors
    //! the union reads, so it pins wall 3's refusal by identity.

    use demo_tour::klein::*;
    use pncad::geom_core::Tol;

    #[test]
    fn the_bottles_two_boolean_walls_name_the_pairs_the_scene_claims() {
        let tol = Tol::witness();
        let Bottle {
            bulb: bulb_body,
            top,
            ..
        } = bottle::<f64>(tol);

        let joined = pncad::topo::union(&bulb_body, &top, tol)
            .expect_err("the bottle's pieces still cannot be joined");
        println!("klein wall 3: {joined:?}");
        assert!(
            wall3_pinned(&joined, &bulb_body, &top),
            "wall 3 must refuse the germ frame of a cone face of the bulb against a spline wall of \
             the loop: {joined:?}"
        );

        let trimmed = pncad::topo::subtract(&bulb_body, &top, tol)
            .expect_err("the self-intersection still cannot be trimmed");
        println!("klein wall 4: {trimmed:?}");
        assert!(
            wall4_pinned(&trimmed, &joined, &bulb_body, &top),
            "wall 4 must refuse at wall 3's meeting: {trimmed:?}"
        );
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

/// **The Klein loop's caps hold against its walls where a wall seam
/// meets them.** The loop's section is two circles, each two half turns
/// the sweep cuts at their sub-arc joints into four quarter walls, so
/// each cap is a plane bounded by eight arcs of two circles. A cap cell holding a vertex where two arcs meet is read by
/// no presentation; the wall's departure from the cap's plane certifies
/// it, the wall's side on the shared edge read off its own restricted
/// iso net. The tour builds at `f64` only; the `Interval` twin of this
/// locus is `self_intersection_proves_injectivity`'s lens-loft row.
mod cap_corner_departure {
    use crate::common::cap_corner::{assert_holds, cap_wall_pairs};
    use demo_tour::klein::bottle;
    use pncad::geom_core::Tol;

    #[test]
    fn each_cap_of_the_loop_holds_against_its_walls_at_its_arc_vertices() {
        let tol = Tol::witness();
        let float = bottle::<f64>(tol).top;
        let pairs = cap_wall_pairs(&float);
        assert_eq!(pairs.len(), 16, "two caps against eight walls: {pairs:?}");
        let receipts: Vec<(usize, u32)> = pairs
            .iter()
            .map(|&pair| assert_holds("klein loop", &float, pair))
            .collect();
        assert_eq!(
            receipts,
            [[(1, 1); 8], [(3, 3); 8]].concat(),
            "each pair's (splits, deepest cell)"
        );
    }
}

/// **The loop's outer walls hold against its inner walls within the
/// default budget.** The loop's section is an annulus whose two circles
/// are each two half turns the sweep cuts at their sub-arc joints, so
/// its eight walls are four outer quarters and four inner quarters,
/// about 0.05 apart over a 2.8 body, and an outer wall shares no vertex
/// with an inner one. The walls of one circle are one ring of shared
/// vertices, so the outer and inner walls are the two rings. Some of
/// those pairs face each other tilted against the axes, where the distance test's
/// boxes stay apart only for cells about as small as the gap; the
/// support along a cell's normal separates them at cells of about
/// √(gap · radius). Each pair holds under the strict question at the
/// default depth and pair budget, in at most 4096 cell pairs, each
/// pair's count printed.
mod wall_gap_support {
    use std::collections::BTreeSet;

    use demo_tour::klein::bottle;
    use pncad::geom_core::{Band, Tol};
    use pncad::topo::clearance::{
        BoundVerdict, Budgets, ClearanceBound, DEFAULT_MAX_CELL_DEPTH, Side, Sweep, Which,
    };
    use pncad::topo::{Body, FaceKey, LoopBoundary, Surface, VertexKey};

    /// The vertices of `f`'s loops.
    fn vertices(body: &Body<f64>, f: FaceKey) -> BTreeSet<VertexKey> {
        body.face(f)
            .expect("a live face")
            .loops()
            .map(|(lk, _, _)| lk)
            .flat_map(|l| match body.get_loop(l).expect("a live loop").boundary {
                LoopBoundary::Empty { vertex } => vec![vertex],
                LoopBoundary::Cycle { first } => body
                    .loop_cycle(first)
                    .expect("a loop's cycle")
                    .into_iter()
                    .map(|he| body.get_half_edge(he).expect("a live half-edge").start)
                    .collect(),
            })
            .collect()
    }

    #[test]
    fn the_loops_outer_walls_hold_against_its_inner_walls_within_the_default_budget() {
        let tol = Tol::witness();
        let body = bottle::<f64>(tol).top;
        let walls: Vec<(FaceKey, BTreeSet<VertexKey>)> = body
            .faces()
            .filter(|(fk, _)| {
                matches!(
                    body.face_surface(*fk).expect("a live surface"),
                    Surface::Nurbs(_)
                )
            })
            .map(|(f, _)| (f, vertices(&body, f)))
            .collect();
        // The ring of walls through `walls[0]`: every wall reached from
        // it through a shared vertex.
        let mut ring: BTreeSet<FaceKey> = BTreeSet::from([walls[0].0]);
        while let Some(&(next, _)) = walls.iter().find(|(f, vs)| {
            !ring.contains(f)
                && walls
                    .iter()
                    .any(|(g, ws)| ring.contains(g) && !vs.is_disjoint(ws))
        }) {
            ring.insert(next);
        }
        let apart: Vec<(FaceKey, FaceKey)> = walls
            .iter()
            .enumerate()
            .flat_map(|(i, (f, a))| {
                walls[i + 1..]
                    .iter()
                    .filter(|(g, b)| a.is_disjoint(b) && ring.contains(f) != ring.contains(g))
                    .map(move |(g, _)| (*f, *g))
            })
            .collect();
        assert_eq!(
            (ring.len(), apart.len()),
            (4, 16),
            "four outer walls against four inner walls: {apart:?}"
        );
        let geometric = pncad::topo::geometric(&body, tol)
            .expect("tier 3's local battery passes the body the question is asked of");
        let window =
            |f, which| Side::windows_of(&geometric, vec![f], which).expect("a wall has a window");
        let sweep = Sweep {
            bound: ClearanceBound::StrictlyPositive,
            band: Band::linear(tol).expect("the run's tolerance forms a band"),
            budgets: Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: pncad::topo::clearance::GATE_MAX_CELL_PAIRS,
                max_decisions: pncad::topo::clearance::DEFAULT_MAX_DECISIONS,
                max_vertex_alone_depth: pncad::topo::clearance::DEFAULT_MAX_VERTEX_ALONE_DEPTH,
            },
        };
        for (a, b) in apart {
            let report = sweep.run(
                &window(a, Which::First),
                &window(b, Which::Second),
                true,
                |_| Err::<(), _>("no witness asked".to_owned()),
            );
            let r = &report.receipt;
            let examined = r.discharged + r.violated + r.refused;
            println!(
                "[dirsupport] klein loop {a:?} against {b:?}: {:?} {examined} pairs {:?} deepest {}",
                report.verdict, r, report.widths.deepest
            );
            assert!(
                matches!(report.verdict, BoundVerdict::Holds),
                "{a:?} against {b:?} holds: {:?} {r:?}",
                report.verdict
            );
            assert!(
                examined <= 4096,
                "{a:?} against {b:?} holds in at most 4096 cell pairs: {examined} {r:?}"
            );
        }
    }
}
