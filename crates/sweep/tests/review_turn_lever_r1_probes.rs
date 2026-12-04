//! Reviewer r1's probes of PR 7262 (`oneround/turn-lever`): what the
//! wedge's definite sign is levered at, on a body, through `topo`'s
//! public doors. The same file runs on the unit's head and on its merge
//! base; `shim` is the one function that differs.
//!
//! Run: `cargo nextest run -p sweep --profile ci -E 'test(/review_turn_lever_r1/)' --no-capture`

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use geom_core::{Band, Point2, Point3, Tol};
use topo::Body;

use crate::review_turn_lever_r1_shim as shim;

fn dump(body: &Body<f64>) {
    for (k, _) in body.edges() {
        let (s, e) = body.edge_vertices(k).unwrap();
        let pt = |v| topo::readback::vertex_point(body, v).unwrap();
        let kinds = topo::edge_faces(body, k).map(|f| body.face_surface(f).map(|s| format!("{s:?}").chars().take(60).collect::<String>()));
        println!("  edge {k:?}: {:?} -> {:?} faces {kinds:?}", pt(s), pt(e));
    }
}

/// **The strip.** A prism 100 long whose profile turns by `theta` at the
/// origin between two sides one metre wide: the hinge edge runs 100
/// along `z` between two plane strips 100 x 1. No point of either strip
/// stands more than `sin(theta) * 1` off the other's plane.
#[test]
fn the_strip_hinged_on_its_long_side() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    // Half the zero band over the strip's width: every point of each
    // strip is within eps/2 of the other strip's plane.
    let theta = 0.5 * band.zero();
    let verts = [(-1.0, 0.0), (0.0, 0.0), (theta.cos(), theta.sin()), (0.0, 5.0)]
        .map(|(x, y)| (Point2::new(x, y), 0.0))
        .to_vec();
    let body: Body<f64> = sweep::test_support::prism(verts, 100.0, tol);
    dump(&body);
    // The sketch door reads the turn at the segments' own lengths, in
    // band of straight, and merges the two sides into one: three side
    // walls, no hinge.
    println!(
        "STRIP through the sketch door at theta={theta:e}: {} faces, {} edges; the turn is merged",
        body.faces().count(),
        body.edges().count()
    );
    assert_eq!(body.faces().count(), 5, "three walls and two caps: the turn is merged");
}

/// **One curved edge.** A ring whose flat top `y = 0` (an annulus `w`
/// wide outside radius `r`) meets a zone of a wide sphere (`w` wide
/// inside radius `r`) along the circle of radius `r`. The sphere's
/// radius is chosen so the zone's inner rim rises about half the zero
/// band above the plane: no point of the zone stands more than that off
/// the plane.
#[test]
fn a_shallow_zone_on_a_flat_ring() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let w = 1e5 * tol.eps();
    let r = 3.0 * tol.k() * w;
    // The dihedral at the rim: the zone rises about w * theta at its
    // inner rim.
    let theta = 0.5 * band.zero() / w;
    let rho = r / theta.sin();
    let c = (rho * rho - r * r).sqrt();
    let b = r - w;
    let h = (rho * rho - b * b).sqrt() - c;
    let sweep_angle = (h + c).atan2(b) - c.atan2(r);
    let bulge = (sweep_angle / 4.0).tan();
    let verts = vec![
        (Point2::new(b, -w), 0.0),
        (Point2::new(r + w, -w), 0.0),
        (Point2::new(r + w, 0.0), 0.0),
        (Point2::new(r, 0.0), bulge),
        (Point2::new(b, h), 0.0),
    ];
    println!(
        "ZONE eps={:e} K={} w={w:e} r={r:e} rho={rho:e} theta={theta:e} h={h:e} bulge={bulge:e}",
        tol.eps(),
        tol.k()
    );
    let body = match sweep::test_support::try_revolved_about_y_at::<f64>(
        verts,
        sweep::Revolution::Full,
        tol,
    ) {
        Ok(body) => body,
        Err(e) => {
            println!("  the revolve door refuses the zone: {e:?}");
            return;
        }
    };
    dump(&body);
    let spheres = body
        .faces()
        .filter(|&(f, _)| matches!(body.face_surface(f), Ok(geom::Surface::Sphere { .. })))
        .count();
    println!("ZONE through the revolve door: {spheres} sphere faces; the band-flat arc is read as a line and merged");
    assert_eq!(spheres, 0, "the arc within the band of its chord is merged into the flat top");
}

/// **The strip, through the boolean.** A block `[-1, 1] x [0, 5] x
/// [0, 100]` less a box whose top face is the plane through the `z`
/// axis turned `theta` up from the block's floor: the cut shaves a
/// sliver `theta` thick at `x = 1` off the floor's half `x > 0` and
/// leaves the hinge `x = y = 0`, 100 long, between two strips 1 wide.
#[test]
fn the_strip_cut_by_a_boolean() {
    use geom_core::{RigidMotion, UnitVec3};
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for factor in [0.5, 3.0, 20.0] {
        let theta = factor * band.zero();
        let block = sweep::test_support::finished(
            "the block",
            topo::test_support::brick::<f64>((-1.0, 1.0), (0.0, 5.0), (0.0, 100.0), tol),
            tol,
        );
        let tool = topo::test_support::brick::<f64>((-3.0, 3.0), (-3.0, 0.0), (-10.0, 110.0), tol);
        let turn = RigidMotion::rotation(UnitVec3::exact_z(), theta).unwrap();
        let tool = sweep::test_support::finished(
            "the turned tool",
            topo::transform_rigid(&tool, &turn).unwrap(),
            tol,
        );
        println!(
            "CUT theta={factor} eps: true greatest stand-off {:e} (zero {:e}, escalate {:e})",
            theta.sin(),
            band.zero(),
            band.escalate()
        );
        let out = match topo::subtract(&block, &tool, tol) {
            Ok(topo::BooleanResult::Body(b)) => b.body,
            other => {
                let text = format!("{other:?}");
                println!("  subtract: {}", text.chars().take(700).collect::<String>());
                continue;
            }
        };
        let body: &Body<f64> = &out;
        println!("  subtract built: {} faces, {} edges", body.faces().count(), body.edges().count());
        let at = |p: Point3<f64>, q: Point3<f64>| p.distance(q) <= 1e-6;
        let (o, top) = (Point3::origin(), Point3::new(0.0, 0.0, 100.0));
        let Some(hinge) = body
            .edges()
            .find(|&(k, _)| {
                let (s, e) = body.edge_vertices(k).unwrap();
                let pt = |v| topo::readback::vertex_point(body, v).unwrap();
                let (a, b) = (pt(s), pt(e));
                (at(a, o) && at(b, top)) || (at(a, top) && at(b, o))
            })
            .map(|(k, _)| k)
        else {
            println!("  no hinge edge in the result");
            continue;
        };
        let (below, above) = shim::lever(body, hinge, band);
        let verdict = topo::edge_wedge(body, hinge, band);
        let valid = topo::validate_geometric(body, tol);
        println!(
            "  HINGE lever below={below} above={above:?}; levered reading {:e}\n  edge_wedge={verdict:?}\n  validate_geometric={valid:?}",
            theta.sin() * below
        );
    }
}

/// **The strip, through topo's Euler operators and its edge
/// certification** (`topo::test_support::prism`: `mvfs`/`mev`/`mef`, a
/// Newell plane per face, every edge certified as its faces'
/// intersection, the door `certify_edge_spec`).
#[test]
fn the_strip_built_by_euler_operators() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for factor in [0.5, 0.1, 0.25] {
        let theta = factor * band.zero();
        let profile = [(-1.0, 0.0), (0.0, 0.0), (theta.cos(), theta.sin()), (0.0, 5.0)];
        println!(
            "EULER theta={factor} eps: TRUE greatest stand-off of either strip from the other's plane {:e} (zero {:e}, escalate {:e})",
            theta.sin(),
            band.zero(),
            band.escalate()
        );
        let built = std::panic::catch_unwind(|| topo::test_support::prism::<f64>(&profile, 100.0, tol));
        let Ok(prism) = built else {
            println!("  the builder refuses (panicked)");
            continue;
        };
        let body: &Body<f64> = &prism.body;
        let at = |p: Point3<f64>, q: Point3<f64>| p.distance(q) <= 1e-6;
        let (o, top) = (Point3::origin(), Point3::new(0.0, 0.0, 100.0));
        let hinge = body
            .edges()
            .find(|&(k, _)| {
                let (s, e) = body.edge_vertices(k).unwrap();
                let pt = |v| topo::readback::vertex_point(body, v).unwrap();
                let (a, b) = (pt(s), pt(e));
                (at(a, o) && at(b, top)) || (at(a, top) && at(b, o))
            })
            .map(|(k, _)| k)
            .expect("the hinge");
        let (below, above) = shim::lever(body, hinge, band);
        let verdict = topo::edge_wedge(body, hinge, band);
        let valid = topo::validate_geometric(body, tol);
        let curve = body
            .get_curve_geom(body.get_edge(hinge).unwrap().curve)
            .unwrap()
            .certified()
            .map(|c| format!("{:?}", c.description()).chars().take(40).collect::<String>());
        println!(
            "  HINGE lever below={below} above={above:?}; levered reading sin(theta)*below={:e}\n  stored description={curve:?}\n  edge_wedge={verdict:?}\n  validate_geometric={valid:?}",
            theta.sin() * below
        );
    }
}

/// **Curved edges at rest**: every edge of the dome (a sphere zone on a
/// flat annulus, bored) and of the tiny lune's host, its lever from each
/// side and its wedge.
#[test]
fn curved_edges_levers_at_rest() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for (name, body) in [
        ("dome(1)", sweep::test_support::dome(1.0, tol)),
        ("lentil", sweep::test_support::lentil(tol)),
    ] {
        println!("CURVED {name}");
        for (k, _) in body.edges() {
            let kinds = topo::edge_faces(&body, k).map(|f| {
                body.face_surface(f)
                    .map(|s| format!("{s:?}").chars().take(8).collect::<String>())
            });
            let (s, e) = body.edge_vertices(k).unwrap();
            let pt = |v| topo::readback::vertex_point(&body, v).unwrap();
            let (below, above) = shim::lever(&body, k, band);
            let verdict = topo::edge_wedge(&body, k, band)
                .map(|v| format!("{v:?}").chars().take(60).collect::<String>());
            println!(
                "  {k:?} {kinds:?} {:?}->{:?}\n    below={below:.6} above={above:?} wedge={verdict:?}",
                pt(s),
                pt(e)
            );
        }
    }
}

/// **What a first ask costs, and how often one is made** (C9): the
/// at-rest gate and `validate_geometric` over bodies of the suite, timed
/// (the least of several runs), with the levered decisions' verdicts
/// counted by sign. On head a Zero at the bound from below is decided
/// again at the bound from above under the same name, so a class's
/// Zeros on head less its Zeros on the merge base is how often a cover
/// was asked for.
#[test]
fn what_validate_costs_and_how_often_it_reads_zero() {
    use std::collections::BTreeMap;
    use std::time::Instant;
    let tol = Tol::witness();
    let bodies: Vec<(&str, Body<f64>)> = vec![
        ("dome", sweep::test_support::dome(1.0, tol)),
        ("spool", sweep::test_support::spool(sweep::Revolution::Full, tol)),
        ("swept_elbow", sweep::test_support::swept_elbow(tol)),
        ("lofted_cylinder", sweep::test_support::lofted_cylinder(2.0, tol)),
        ("bowl", sweep::test_support::bowl(tol)),
        ("lantern", sweep::test_support::lantern(tol)),
        ("waisted", sweep::test_support::waisted(tol)),
        ("block, 4 edges filleted", filleted_block(4, tol)),
        ("block, 8 edges filleted", filleted_block(8, tol)),
    ];
    for (name, body) in &bodies {
        let mut best = (f64::MAX, f64::MAX);
        for _ in 0..7 {
            let t = Instant::now();
            let ok = topo::validate_geometric(body, tol).is_ok();
            let v = t.elapsed().as_secs_f64();
            let t = Instant::now();
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = sweep::test_support::at_rest(body, tol);
            }));
            let r = t.elapsed().as_secs_f64();
            best = (best.0.min(v), best.1.min(r));
            assert!(ok, "{name} validates");
        }
        let ((), read) = geom_core::k_stats::detached(|| {
            let _ = topo::validate_geometric(body, tol);
        });
        let mut signs: BTreeMap<(&str, String), u64> = BTreeMap::new();
        for v in &read.recorded().verdicts {
            if [
                "dihedral_wedge",
                "tangent_second_order",
                "tangent_tube_margin",
                "material_wedge_side",
                "pcurve_singular_turn",
                "reach_inversion",
            ]
            .contains(&v.predicate)
            {
                *signs.entry((v.predicate, format!("{:?}", v.sign))).or_default() += 1;
            }
        }
        println!(
            "PERF {name}: faces={} edges={} validate={:.2}ms at_rest={:.2}ms escalations={}\n   {signs:?}",
            body.faces().count(),
            body.edges().count(),
            best.0 * 1e3,
            best.1 * 1e3,
            read.recorded().escalations.len(),
        );
    }
}

/// A block `4 x 4 x 2` with `n` of its edges filleted at 0.3: the four
/// along `z` first, then the four of the top along `x` and `y` (which
/// meet the first four's fillets at mixed corners where the door builds
/// them; a refusal falls back to the four).
fn filleted_block(n: usize, tol: Tol) -> Body<f64> {
    let block: Body<f64> = sweep::test_support::block(4.0, 4.0, 2.0, tol);
    let pt = |v| topo::readback::vertex_point(&block, v).unwrap();
    let mut along_z = Vec::new();
    let mut top = Vec::new();
    for (k, _) in block.edges() {
        let (s, e) = block.edge_vertices(k).unwrap();
        let (a, b) = (pt(s), pt(e));
        if (a.z - b.z).abs() > 1.0 {
            along_z.push(k);
        } else if a.z > 1.0 && b.z > 1.0 {
            top.push(k);
        }
    }
    let at_rest = sweep::test_support::at_rest(&block, tol);
    let pick: Vec<_> = along_z.iter().chain(&top).copied().take(n).collect();
    match sweep::blend::fillet_edges(&at_rest, &pick, 0.3, tol) {
        Ok(out) => Body::clone(&out.body),
        Err(e) => {
            println!("PERF the {n}-edge fillet refuses ({}); falling back to the four along z", format!("{e:?}").chars().take(120).collect::<String>());
            Body::clone(&sweep::blend::fillet_edges(&at_rest, &along_z, 0.3, tol).unwrap().body)
        }
    }
}

/// **A turn on the mark between stored edges, refused on head inside a
/// cover's own lift** (found by the decision tally, C13): the sphere and
/// cone of `a_swept_cusp_is_legal_at_rest`'s wire case, revolved whole.
/// `validate_geometric` passes on head and on the merge base; on head
/// its escalation log holds a `pcurve_singular_turn` refusal the merge
/// base's does not, and the merge base decides no singular turn at all.
#[test]
fn a_cusp_bodys_validate_logs_a_turn_refusal() {
    use profile::{Open, Profile, SketchPlane, Start};
    let tol = Tol::witness();
    let loop_: profile::ProfileLoop<f64> = Open
        .at(Point2::new(0.0, 1.0))
        .angle(std::f64::consts::FRAC_PI_2, tol)
        .unwrap()
        .line(std::f64::consts::SQRT_2 - 1.0, tol)
        .unwrap()
        .turn(-3.0 * std::f64::consts::FRAC_PI_4, tol)
        .unwrap()
        .line(1.0, tol)
        .unwrap()
        .cusp()
        .tangent_arc_to(Start, tol)
        .unwrap()
        .into();
    let profile = Profile::new(SketchPlane::xy(), vec![loop_]).validate(tol).unwrap();
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: geom_core::Vec2::new(0.0, 1.0),
    };
    let (built, read) = geom_core::k_stats::detached(|| {
        sweep::revolve(&profile, axis, sweep::Revolution::Full, tol).unwrap()
    });
    report("revolve", "built", &read);
    let body: &Body<f64> = &built.body;
    let (valid, read) = geom_core::k_stats::detached(|| topo::validate_geometric(body, tol));
    report("validate_geometric", &format!("{valid:?}"), &read);
    let (marks, read) = geom_core::k_stats::detached(|| topo::contact_marks(body, tol).is_ok());
    report("contact_marks", &format!("ok={marks}"), &read);
}

fn report(door: &str, outcome: &str, read: &geom_core::k_stats::Detached) {
    let read = read.recorded();
    println!(
        "CUSP {door}: {outcome}; {} verdicts, {} escalations",
        read.verdicts.len(),
        read.escalations.len()
    );
    for e in &read.escalations {
        println!("CUSP   escalation {}: {e:?}", e.predicate());
    }
    for v in read
        .verdicts
        .iter()
        .filter(|v| v.predicate == "pcurve_singular_turn" || v.predicate == "pcurve_singular_sheet")
    {
        println!("CUSP   verdict {} {:?}", v.predicate, v.sign);
    }
}

/// **E2 of the delta read: a facet on a cap.** A bored cylinder of
/// radius 1 about `y`, its flat top at `y = 1`, less a box whose floor is
/// the plane through the chord `x = -d, y = 1` turned `theta` down from
/// the top. The cut leaves a plane facet, a lune `c` long and `c²/8`
/// wide, meeting the top along the chord. The chord's two ends are the
/// only vertices of either face, so the points' reach is `c/2`; the
/// top's cover reaches about 2. Two planes, so no curvature arm folds.
#[test]
fn a_facet_on_a_cap_r1() {
    use geom_core::{RigidMotion, UnitVec3, Vec3};
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for (c, turns) in [(0.1_f64, [0.5_f64, 1.0, 1.5, 3.0]), (0.02, [1.0, 3.0, 6.0, 9.0])] {
        for k in turns {
            // theta in units of escalate / 2 (the cover's reach is about 2).
            let theta = k * band.escalate();
            let d = (1.0 - c * c / 4.0).sqrt();
            println!(
                "FACET c={c} theta={theta:e}: reading at the points' reach {:e}, at the cover's {:e} (zero {:e}, escalate {:e}); facet width {:e}, TRUE greatest stand-off of the facet from the top's plane {:e}",
                theta.sin() * c / 2.0,
                theta.sin() * (1.0 + d),
                band.zero(),
                band.escalate(),
                1.0 - d,
                (1.0 - d) * theta.sin()
            );
            let cyl = sweep::test_support::revolved_about_y(
                [(0.3, 0.0), (1.0, 0.0), (1.0, 1.0), (0.3, 1.0)]
                    .map(|(x, y)| (Point2::new(x, y), 0.0))
                    .to_vec(),
                sweep::Revolution::Full,
                tol,
            );
            let cyl = sweep::test_support::finished("the bored cylinder", cyl, tol);
            let tool = topo::test_support::brick::<f64>((-3.0, 3.0), (0.0, 3.0), (-3.0, 3.0), tol);
            let tool = topo::transform_rigid(
                &tool,
                &RigidMotion::rotation(UnitVec3::exact_z(), theta).unwrap(),
            )
            .unwrap();
            let tool = topo::transform_rigid(
                &tool,
                &RigidMotion::translation(Vec3::new(-d, 1.0, 0.0)).unwrap(),
            )
            .unwrap();
            let tool = sweep::test_support::finished("the turned box", tool, tol);
            let out = match topo::subtract(&cyl, &tool, tol) {
                Ok(topo::BooleanResult::Body(b)) => b.body,
                other => {
                    let text = format!("{other:?}");
                    println!("  subtract: {}", text.chars().take(600).collect::<String>());
                    continue;
                }
            };
            let body: &Body<f64> = &out;
            let hinge = body.edges().map(|(e, _)| e).find(|&e| {
                let (s, t) = body.edge_vertices(e).unwrap();
                let pt = |v| topo::readback::vertex_point(body, v).unwrap();
                let (a, b) = (pt(s), pt(t));
                let on = |p: Point3<f64>| (p.x + d).abs() < 1e-6 && (p.y - 1.0).abs() < 1e-6;
                on(a) && on(b)
                    && a.distance(b) > c / 2.0
                    && topo::edge_faces(body, e)
                        .iter()
                        .all(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Plane { .. })))
            });
            let Some(hinge) = hinge else {
                println!("  built ({} faces), no chord between two planes", body.faces().count());
                continue;
            };
            let (below, above) = shim::lever(body, hinge, band);
            let verdict = topo::edge_wedge(body, hinge, band)
                .map(|v| format!("{v:?}").chars().take(160).collect::<String>());
            let valid = topo::validate_geometric(body, tol)
                .map_err(|e| format!("{e:?}").chars().take(400).collect::<String>());
            println!(
                "  BUILT {} faces; chord lever below={below} above={above:?}\n  edge_wedge={verdict:?}\n  validate_geometric={valid:?}",
                body.faces().count()
            );
        }
    }
}
