//! The rows on the rim-tangent loft
//! ([`crate::common::rim_tangent_loft`]): its joins with the bottle's bulb,
//! and what its spline walls ask of the kernel.

use crate::common::rim_tangent_loft::rim_tangent_loft;
use demo_tour::klein::{ZTOP, meridian};
use pncad::geom_core::Tol;
use pncad::prelude::SurfaceKind;
use pncad::topo::{AtRestBody, BooleanError, BooleanResult, Surface};

/// **What the loft is for**: a side of its outer wall starts on the
/// neck's rim, leans off it by about 1.24°, and comes back to touch the
/// neck's cylinder past the neck's end.
#[test]
fn a_side_of_the_loft_leaves_the_rim_leaning_and_touches_the_cylinder_again_past_it() {
    let m = meridian();
    let loft = rim_tangent_loft::<f64>(Tol::witness());
    // A point of a wall's low-`u` side, at the fraction `f` of the way up.
    let at = |s: &Surface<f64>, f: f64| {
        let Surface::Nurbs(net) = s else {
            unreachable!("filtered to spline walls")
        };
        let (u, v) = (net.knot_values_u().values(), net.knot_values_v().values());
        let (v0, v1) = (v[0], v[v.len() - 1]);
        s.eval(u[0], v0 + (v1 - v0) * f)
    };
    // The side is the wall's edge in the plane tangent to the cylinder at
    // (0, ±ro): it is on the cylinder where its x is zero.
    let crown = loft
        .described_surfaces()
        .map(|(_, s)| s)
        .filter(|s| matches!(s, Surface::Nurbs(_)))
        .find(|s| {
            let p = at(s, 0.0);
            p.x.abs() < 1e-12 && (p.y.abs() - m.ro).abs() < 1e-12
        })
        .expect("a wall's side starts at the rim's crown");
    let (x, z): (Vec<f64>, Vec<f64>) = (0..=4000)
        .map(|k| at(crown, f64::from(k) / 4000.0 * 0.02))
        .map(|p| (p.x, p.z - ZTOP))
        .unzip();
    let lean = (-x[1] / z[1]).atan().to_degrees();
    assert!(
        (1.1..1.35).contains(&lean),
        "the loft leans {lean}° at the rim"
    );
    let back = (2..x.len())
        .find(|&k| x[k - 1] < 0.0 && x[k] >= 0.0)
        .expect("the side comes back to the cylinder");
    assert!(
        (0.045..0.06).contains(&z[back]),
        "the side touches the cylinder again {} m past the rim",
        z[back]
    );
}

/// Where the bulb ∪ the loft stops at ε 1e-12: one edge is not described, a
/// quarter of the neck's inner rim, whose certificate cannot decide one arc
/// beside the tangent end, where `f64`'s rounding over the sine there is
/// wider than ε
/// (`work/sectarms/a-tangent-rims-certificate-refuses-beside-the-node-at-1e-12.md`).
fn union_stop(e: &BooleanError) -> bool {
    use pncad::geom_brep::{CertifyError, PlaneNurbsRefusal};
    use pncad::topo::EulerOpError;
    let BooleanError::EdgeUndescribed {
        edge,
        cause: Some(cause),
        fitted: false,
        ..
    } = e
    else {
        return false;
    };
    format!("{edge:?}") == "EdgeKey(59v3)"
        && matches!(
            **cause,
            EulerOpError::DescriptionUncertified {
                error: CertifyError::PlaneNurbs(PlaneNurbsRefusal::TubeNotOneArc { .. }),
                ..
            }
        )
}

/// What the bulb and the loft share, as certified at ε 1e-9 (centre, pad),
/// m³: `intersect` of the two, measured once on 2026-12-23.
const SHARED: (f64, f64) = (0.004_039_279_9, 5.9e-8);

/// Holds a join of the bulb and the loft to `solids` solids, to the volume
/// of the operands `of` less [`SHARED`], and to its own mesh at δ, which is
/// closed and wound.
///
/// # Panics
///
/// Where the join refuses, comes back empty or as another count of solids,
/// does not mesh closed and wound, or misses either volume.
fn joined_measures(
    what: &str,
    built: Result<BooleanResult<f64>, BooleanError>,
    solids: usize,
    of: &[&AtRestBody<f64>],
    tol: Tol,
) {
    const DELTA: f64 = 1e-3;
    let built = built.unwrap_or_else(|e| {
        panic!(
            "{what} built at ε {:e} when last measured, and refuses again ({e:?})",
            tol.eps()
        )
    });
    let built = built
        .body()
        .unwrap_or_else(|| panic!("{what} came back EMPTY"));
    let built = &built.body;
    assert_eq!(built.solids().count(), solids, "{what}: its solids");
    let measured = |body: &AtRestBody<f64>| {
        pncad::topo::mass_properties(body, tol, demo_tour::printed())
            .unwrap_or_else(|e| panic!("{what}: a volume refuses {e:?}"))
            .enclosure
    };
    let (shared, held) = SHARED;
    let (volume, pad) = of.iter().fold((-shared, held), |(volume, pad), body| {
        let own = measured(body);
        (volume + own.volume, pad + own.volume_pad)
    });
    let left = measured(built);
    assert!(
        (volume - left.volume).abs() <= pad + left.volume_pad,
        "{what}: {} ± {:.1e} m³ misses its operands' {volume} ± {pad:.1e}",
        left.volume,
        left.volume_pad
    );
    let mesh = pncad::mesh::tessellate(built, DELTA, tol)
        .unwrap_or_else(|e| panic!("{what} does not mesh at δ {DELTA:e}: {e:?}"));
    pncad::mesh::validate::check_mesh(&mesh)
        .unwrap_or_else(|e| panic!("{what}: its mesh is not closed: {e:?}"));
    pncad::mesh::validate::check_winding(&mesh)
        .unwrap_or_else(|e| panic!("{what}: its mesh has an unresolved triangle: {e:?}"));
    pncad::mesh::validate::check_volume(&mesh, left.volume, left.surface_area, DELTA)
        .unwrap_or_else(|e| panic!("{what}: its volume misses its mesh's: {e:?}"));
    println!(
        "{what}, at ε {:e}: {solids} solid(s), volume {:.7} ± {:.1e} m³, \
         their mesh at δ {DELTA:e} {:.7}",
        tol.eps(),
        left.volume,
        left.volume_pad,
        pncad::mesh::validate::signed_volume(&mesh)
    );
}

/// **The bulb's union with the loft**: a spline wall tangent to a cylinder
/// along the rim they share, at one point of it, which touches the
/// cylinder's surface again past the face. It is one solid, which holds the
/// two less what they share; at ε 1e-12 it stops ([`union_stop`]). Red
/// without the interior-loop guard asking about the two faces first.
#[test]
fn the_bulb_and_the_loft_join_at_the_tangent_rim() {
    let tol = Tol::witness();
    let bulb = demo_tour::klein::bottle::<f64>(tol).bulb;
    let loft = rim_tangent_loft::<f64>(tol);
    let joined = pncad::topo::union(&bulb, &loft, tol);
    if tol.eps() > 1e-12 {
        joined_measures("the bulb and the loft", joined, 1, &[&bulb, &loft], tol);
    } else {
        let stop = joined.expect_err("the union stops");
        assert!(union_stop(&stop), "the union's stop: {stop:?}");
    }
}

/// The other join of the pair above: two solids, since the bulb is a thin
/// wall and the loft a hollow tube, so the cut takes a ring out of the wall
/// and leaves the disc inside the tube's bore loose.
#[test]
fn the_bulb_less_the_loft_is_cut_where_the_loft_passes_through_it() {
    let tol = Tol::witness();
    let bulb = demo_tour::klein::bottle::<f64>(tol).bulb;
    let loft = rim_tangent_loft::<f64>(tol);
    let cut = pncad::topo::subtract(&bulb, &loft, tol);
    joined_measures("the bulb less the loft", cut, 2, &[&bulb], tol);
}

/// **The loft is a good body**: tier 3 holds it, its mesh closes and holds
/// its certified volume within the chordal band, and its STEP file comes
/// back with that volume. No scene has a wall fitted along a bent path, so
/// this row is where such a wall is meshed and exported.
#[test]
fn the_loft_is_valid_meshes_and_round_trips() {
    let tol = Tol::witness();
    let loft = rim_tangent_loft::<f64>(tol);
    pncad::topo::validate_geometric(&loft, tol).expect("tier 3 holds the loft");
    let exact = pncad::topo::mass_properties(&loft, tol, demo_tour::printed())
        .expect("the loft measures")
        .enclosure;
    let delta = 1e-2;
    let mesh = pncad::mesh::tessellate(&loft, delta, tol).expect("the loft meshes");
    pncad::mesh::validate::check_mesh(&mesh).expect("the loft's mesh closes");
    pncad::mesh::validate::check_volume(&mesh, exact.volume, exact.surface_area, delta)
        .expect("the mesh holds the loft's volume");
    let back = demo_tour::step_round_trip("the rim-tangent loft", &loft, tol);
    assert!(
        (back.volume - exact.volume).abs() <= 1e-6 * exact.volume,
        "the file's body has the loft's volume: {} against {}",
        back.volume,
        exact.volume
    );
}

mod volume_grid {
    //! **The loft's volume over its knots, its degree and its place.**
    //! The same tube, swept with two semicircles or with eighth arcs a
    //! wall, at 9 or 17 stations, at v-degree 2 or 3, here or moved
    //! across the world origin: tier 3 decides each one's sign, the
    //! continuation meets the printed precision, and the bracket holds
    //! the body's own volume from an independent quadrature of its
    //! patches ([`demo_tour::patch_quadrature`]). The sweeps differ between
    //! cells (a coarse skin differs from A·L by up to 1 %), so each
    //! cell is held to its own body's oracle, not to A·L.

    use crate::common::rim_tangent_loft::{exact_spine, swept_loop};
    use core::f64::consts::PI;
    use demo_tour::klein::*;
    use pncad::authoring::p2;
    use pncad::geom_core::Vec3;
    use pncad::geom_core::{RigidMotion, Tol};
    use pncad::prelude::circle_split;
    use pncad::prelude::{ConstructedLoop, circle};

    #[test]
    fn the_lofts_volume_holds_its_own_quadrature_whatever_its_knots_degree_or_place() {
        let tol = Tol::witness();
        let m = meridian();
        let spine = exact_spine();
        let ring = PI * (m.ro.powi(2) - m.ri.powi(2));
        // Across the origin: the loft's arcs straddle it.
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
                .unwrap_or_else(|e| panic!("{cell}: the loft sweeps: {e:?}"));
            let body = if moved {
                let motion = RigidMotion::translation(across).expect("a translation");
                pncad::topo::transform_rigid(&body, &motion)
                    .unwrap_or_else(|e| panic!("{cell}: the loft moves: {e:?}"))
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
                "{cell}: the loft's V = {} ± {:.1e} misses its own quadrature's {v0}",
                props.volume,
                props.volume_pad
            );
        }
    }
}

/// **The loft's caps hold against its walls where a wall seam
/// meets them.** Its section is two circles, each two half turns
/// the sweep cuts at their sub-arc joints into four quarter walls, so
/// each cap is a plane bounded by eight arcs of two circles. A cap cell holding a vertex where two arcs meet is read by
/// no presentation; the wall's departure from the cap's plane certifies
/// it, the wall's side on the shared edge read off its own restricted
/// iso net. The tour builds at `f64` only; the `Interval` twin of this
/// locus is `self_intersection_proves_injectivity`'s lens-loft row.
mod cap_corner_departure {
    use crate::common::cap_corner::{assert_holds, cap_wall_pairs};
    use crate::common::rim_tangent_loft::rim_tangent_loft;
    use pncad::geom_core::Tol;

    #[test]
    fn each_cap_of_the_loft_holds_against_its_walls_at_its_arc_vertices() {
        let tol = Tol::witness();
        let float = rim_tangent_loft::<f64>(tol);
        let pairs = cap_wall_pairs(&float);
        assert_eq!(pairs.len(), 16, "two caps against eight walls: {pairs:?}");
        let receipts: Vec<(usize, u32)> = pairs
            .iter()
            .map(|&pair| assert_holds("rim-tangent loft", &float, pair))
            .collect();
        assert_eq!(
            receipts,
            [[(1, 1); 8], [(3, 3); 8]].concat(),
            "each pair's (splits, deepest cell)"
        );
    }
}

/// **The loft's outer walls hold against its inner walls within the
/// default budget.** Its section is an annulus whose two circles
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

    use crate::common::rim_tangent_loft::rim_tangent_loft;
    use pncad::analysis::DEFAULT_MAX_LEAVES;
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
    fn the_lofts_outer_walls_hold_against_its_inner_walls_within_the_default_budget() {
        let tol = Tol::witness();
        let body = rim_tangent_loft::<f64>(tol);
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
                // The clearance door's pair budget is the drive's leaf
                // budget (`editor_core::clearance::DEFAULT_MAX_CELL_PAIRS`).
                max_cell_pairs: DEFAULT_MAX_LEAVES,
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
                "[dirsupport] rim-tangent loft {a:?} against {b:?}: {:?} {examined} pairs {:?} deepest {}",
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
