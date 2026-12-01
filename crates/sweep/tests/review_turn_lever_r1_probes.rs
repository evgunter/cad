//! Reviewer r1's probes of PR 7262 (`oneround/turn-lever`): what the
//! wedge's definite sign is levered at, on a body, through `topo`'s
//! public doors. The same file runs on the unit's head and on its merge
//! base; `shim` is the one function that differs.
//!
//! Run: `cargo nextest run -p sweep -E 'test(review_turn_lever_r1)' --no-capture`

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use geom_core::{Band, Point2, Point3, Tol};
use topo::Body;

#[path = "review_turn_lever_r1_shim.rs"]
mod shim;

fn surfaces(body: &Body<f64>, edge: topo::EdgeKey) -> [geom::Surface<f64>; 2] {
    topo::edge_faces(body, edge).map(|f| body.face_surface(f).unwrap().clone())
}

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
    let at = |p: Point3<f64>, q: Point3<f64>| p.distance(q) <= 1e-6;
    let (o, top) = (Point3::origin(), Point3::new(0.0, 0.0, 100.0));
    let hinge = body
        .edges()
        .find(|&(k, _)| {
            let (s, e) = body.edge_vertices(k).unwrap();
            let pt = |v| topo::readback::vertex_point(&body, v).unwrap();
            let (a, b) = (pt(s), pt(e));
            (at(a, o) && at(b, top)) || (at(a, top) && at(b, o))
        })
        .map(|(k, _)| k)
        .expect("the hinge");
    let (below, above) = shim::lever(&body, hinge, band);
    let verdict = topo::edge_wedge(&body, hinge, band);
    let valid = topo::validate_geometric(&body, tol);
    let curve = body
        .get_curve_geom(body.get_edge(hinge).unwrap().curve)
        .unwrap()
        .certified()
        .unwrap();
    let true_max = theta.sin() * 1.0;
    println!(
        "STRIP eps={:e} K={} theta={theta:e}\n  lever below={below} above={above:?}\n  levered reading sin(theta)*below={:e} (escalate {:e})\n  TRUE greatest stand-off of either strip from the other's plane={true_max:e} (zero band {:e})\n  edge_wedge={verdict:?}\n  validate_geometric={valid:?}\n  description={:?}",
        tol.eps(),
        tol.k(),
        theta.sin() * below,
        band.escalate(),
        band.zero(),
        core::mem::discriminant(curve.description()),
    );
    let [a, b] = surfaces(&body, hinge);
    println!("  surfaces: {a:?}\n            {b:?}");
    assert!(true_max <= band.zero(), "the truth: every point within the zero band");
    assert!(
        matches!(verdict, Some(geom_brep::WedgeVerdict::Crease { .. })),
        "REVIEW: the strip's hinge is read a definite corner: {verdict:?}"
    );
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
    let rim = body
        .edges()
        .map(|(k, _)| k)
        .find(|&k| {
            let [a, b] = surfaces(&body, k);
            matches!(
                (&a, &b),
                (geom::Surface::Sphere { .. }, geom::Surface::Plane { .. })
                    | (geom::Surface::Plane { .. }, geom::Surface::Sphere { .. })
            )
        })
        .expect("the rim between the zone and the flat top");
    let (below, above) = shim::lever(&body, rim, band);
    let verdict = topo::edge_wedge(&body, rim, band);
    let valid = topo::validate_geometric(&body, tol);
    // The annulus's outer rim against the sphere.
    let out = ((r + w) * (r + w) + c * c).sqrt() - rho;
    println!(
        "  lever below={below:e} above={above:?}\n  levered reading sin(theta)*below={:e} (escalate {:e})\n  TRUE greatest stand-off: zone from plane={h:e}, annulus from sphere={out:e} (zero band {:e})\n  edge_wedge={verdict:?}\n  validate_geometric={valid:?}",
        theta.sin() * below,
        band.escalate(),
        band.zero(),
    );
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
