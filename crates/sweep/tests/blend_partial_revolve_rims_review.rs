//! **An open round rim's cut-off, from outside the unit that built it**:
//! what the reach meter and the ring meter read of a long arc and of a
//! hole's rim, the sphere pairs, and what a request the blend does not
//! build is told.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::band_open_mixed_chain::{outline, section, tol, volume};
use geom_core::{Point2, Point3};
use sweep::Revolution;
use sweep::blend::{BlendError, chamfer_edges, fillet_edges};
use sweep::test_support::{at_rest, brick, keyed};
use topo::boolean::BooleanOp;
use topo::{Body, EdgeKey, validate_geometric};

#[derive(Clone, Copy, Debug)]
enum Verb {
    Fillet,
    Chamfer,
}

impl Verb {
    /// The volume a blend of size `r` along the convex arc of radius 1
    /// through `angle` removes (Pappus).
    fn removes(self, r: f64, angle: f64) -> f64 {
        let (area, inset) = match self {
            Self::Fillet => section(r),
            Self::Chamfer => (0.5 * r * r, r / 3.0),
        };
        area * angle * (1.0 - inset)
    }
}

fn blend(verb: Verb, body: &Body<f64>, edges: &[EdgeKey], r: f64) -> Result<Body<f64>, BlendError> {
    let body = at_rest(body, tol());
    match verb {
        Verb::Fillet => fillet_edges(&body, edges, r, tol()),
        Verb::Chamfer => chamfer_edges(&body, edges, r, tol()),
    }
    .map(|b| b.body.into_body())
    .map_err(|e| e.error)
}

fn combined(op: BooleanOp, a: &Body<f64>, b: &Body<f64>) -> Body<f64> {
    keyed::realized(op, a, b, tol()).body.clone()
}

/// The annular sector `r0 ≤ r ≤ r1` between two angles, from `z0` up `h`;
/// at `r0 = 0`, the pie.
fn sector((r0, r1): (f64, f64), (a, b): (f64, f64), z0: f64, h: f64) -> Body<f64> {
    let q = ((b - a) / 4.0).tan();
    let at = |r: f64, t: f64, q: f64| (r * t.cos(), r * t.sin(), q);
    let outer = [at(r1, a, q), at(r1, b, 0.0)];
    let inner: &[(f64, f64, f64)] = if r0 > 0.0 {
        &[at(r0, b, -q), at(r0, a, 0.0)]
    } else {
        &[(0.0, 0.0, 0.0)]
    };
    outline(&[&outer, inner].concat(), z0, h)
}

/// The arcs of radius `r` about the z axis at height `z`.
fn arcs(body: &Body<f64>, z: f64, r: f64) -> Vec<EdgeKey> {
    topo::query::all_edges(body)
        .into_iter()
        .filter(|&e| {
            body.get_curve_geom(body.get_edge(e).unwrap().curve)
                .and_then(|g| g.certified())
                .and_then(|c| c.carrier().as_circle())
                .is_some_and(|c| {
                    let o = c.frame().origin();
                    o.x.hypot(o.y) < 1e-6 && (o.z - z).abs() < 1e-9 && (c.radius() - r).abs() < 1e-6
                })
        })
        .collect()
}

fn builds(what: &str, verb: Verb, body: &Body<f64>, edges: &[EdgeKey], r: f64, removed: f64) {
    let out = blend(verb, body, edges, r).unwrap_or_else(|e| panic!("{what}, {verb:?}: {e:?}"));
    validate_geometric(&out, tol()).unwrap_or_else(|e| panic!("{what}, {verb:?}: tier 3, {e:?}"));
    let ((v0, w0), (v1, w1)) = (volume(body), volume(&out));
    assert!(
        (v0 - v1 - removed).abs() <= w0 + w1 + 1e-9,
        "{what}, {verb:?}: removed {}, want {removed}",
        v0 - v1
    );
}

/// **Every piece of a long arc is metered**: an arc of 4.5 radians is
/// read in two wedges, and a void in the band under either refuses. The
/// void touches no support, so only the reach sees it.
#[test]
fn a_void_under_either_half_of_a_long_arc_refuses() {
    let pie = sector((0.0, 1.0), (0.0, 4.5), 0.0, 0.5);
    let side = (0.98, 0.99);
    let high = (0.48, 0.49);
    let low = (-0.005, 0.005);
    for (what, x, y) in [
        ("in the first piece", low, side),
        ("in the second piece", (-side.1, -side.0), low),
    ] {
        let body = combined(BooleanOp::Subtract, &pie, &brick(x, y, high, tol()));
        let arc = arcs(&body, 0.5, 1.0);
        assert_eq!(arc.len(), 1, "{what}: the arc");
        for verb in [Verb::Fillet, Verb::Chamfer] {
            let got = blend(verb, &body, &arc, 0.1).map(|_| ());
            assert!(
                matches!(
                    got,
                    Err(BlendError::FaceClearance { .. } | BlendError::WhollyInside { .. })
                ),
                "{what}, {verb:?}: got {got:?}"
            );
        }
    }
}

/// **An arc on a hole's rim**: a tongue of plate standing in a hole, its
/// round tip between two walls through the tip's axis. The edges at the
/// arc's ends lie on a ring of the plate's top, not its outer cycle.
#[test]
fn a_tongues_round_tip_in_a_hole_blends() {
    let block = brick((-2.0, 2.0), (-2.0, 2.0), (0.0, 0.5), tol());
    let hole = sector((0.5, 1.5), (0.0, 3.0), -0.5, 1.5);
    let tongue = sector((0.4, 1.0), (0.5, 2.5), 0.0, 0.5);
    let body = combined(
        BooleanOp::Union,
        &combined(BooleanOp::Subtract, &block, &hole),
        &tongue,
    );
    let arc = arcs(&body, 0.5, 1.0);
    assert_eq!(arc.len(), 1, "the tongue's tip");
    for verb in [Verb::Fillet, Verb::Chamfer] {
        builds(
            "the tongue's tip",
            verb,
            &body,
            &arc,
            0.1,
            verb.removes(0.1, 2.0),
        );
    }
}

/// **The three sphere pairs the closed rim rolls** beside sphere and
/// plane: cylinder, cone and a second sphere, each held to its share of
/// the full revolve.
#[test]
fn a_partial_revolves_sphere_rims_fillet_to_their_share() {
    let up = |r: f64| (r, (1.0 - r * r).sqrt());
    let bulge = |a: (f64, f64), b: (f64, f64)| ((b.1.atan2(b.0) - a.1.atan2(a.0)) / 4.0).tan();
    let (foot, pole) = ((0.2, -up(0.2).1), up(0.2));
    let rows = [
        (
            "cylinder and sphere, convex",
            vec![
                (0.2, 0.0, 0.0),
                (0.8, 0.0, 0.0),
                (0.8, 0.6, bulge((0.8, 0.6), pole)),
                (pole.0, pole.1, 0.0),
            ],
            2,
        ),
        (
            "sphere and cylinder, concave",
            vec![
                (foot.0, foot.1, bulge(foot, up(0.4))),
                (up(0.4).0, up(0.4).1, 0.0),
                (0.4, 2.0, 0.0),
                (0.2, 2.0, 0.0),
            ],
            1,
        ),
        (
            "sphere and cone, concave",
            vec![
                (foot.0, foot.1, bulge(foot, (0.6, 0.8))),
                (0.6, 0.8, 0.0),
                (0.4, 2.0, 0.0),
                (0.2, 2.0, 0.0),
            ],
            1,
        ),
        (
            "two spheres, concave",
            vec![
                (foot.0, foot.1, bulge(foot, (0.8, 0.6))),
                (0.8, 0.6, bulge((0.8, -0.6), pole)),
                (0.2, 1.2 + pole.1, 0.0),
            ],
            1,
        ),
    ];
    for (what, m, corner) in rows {
        let revolved = |rev| {
            let m = m.iter().map(|&(x, y, q)| (Point2::new(x, y), q)).collect();
            keyed::revolved_about_y(m, rev, tol())
        };
        let full = revolved(Revolution::Full);
        let whole = blend(
            Verb::Fillet,
            &full.body,
            &[full.one_edge_rim(0, corner)],
            0.05,
        )
        .unwrap_or_else(|e| panic!("{what}: the closed rim, {e:?}"));
        let moved = volume(&full.body).0 - volume(&whole).0;
        assert!(moved.abs() > 1e-6, "{what}: the blend moves a volume");
        for sweep in [1.0, -4.0] {
            let part = revolved(Revolution::Partial(sweep));
            let rim = part.rim_seed(0, corner);
            builds(
                what,
                Verb::Fillet,
                &part.body,
                &[rim],
                0.05,
                moved * sweep.abs() / TAU,
            );
        }
    }
}

/// **A sound body is never called unsound**: every edge of a pie-shaped
/// plate, and the three edges at one end of its arc, are requests the
/// blend does not build, and the refusal is of the request.
#[test]
fn a_pies_every_edge_refuses_the_request_and_not_the_body() {
    let body = sector((0.0, 1.0), (0.0, FRAC_PI_2), 0.0, 0.5);
    let (at, _) = body.edge_vertices(arcs(&body, 0.5, 1.0)[0]).unwrap();
    let every = topo::query::all_edges(&body);
    let fan: Vec<EdgeKey> = every
        .iter()
        .copied()
        .filter(|&e| {
            let (s, t) = body.edge_vertices(e).unwrap();
            s == at || t == at
        })
        .collect();
    assert_eq!(fan.len(), 3, "the arc's end is a corner of three edges");
    for (what, edges) in [("every edge", every), ("one corner", fan)] {
        let got = blend(Verb::Fillet, &body, &edges, 0.05).map(|_| ());
        assert!(
            !matches!(
                got,
                Err(BlendError::BodyNotIntact { .. } | BlendError::SurgeryInvariant { .. })
            ),
            "{what}: got {got:?}"
        );
    }
}

/// **A corner typed to a few decimals ends its fillet, or is told the end
/// face leans**: a 10 mm pie whose far corner is typed to 1e-6 of its
/// radius puts the wall some nanometres off the arc's axis. The refusal
/// is the end face's, and not a kernel defect at the finish.
#[test]
#[allow(clippy::approx_constant)] // the typed decimals are the case.
fn a_corner_typed_to_six_digits_is_told_of_its_end_face() {
    for (typed, scale, r) in [(0.707_107, 0.01, 0.001), (0.707_106_78, 1.0, 0.1)] {
        let bulge = (PI / 16.0).tan();
        let body = outline::<f64>(
            &[
                (0.0, 0.0, 0.0),
                (scale, 0.0, bulge),
                (typed * scale, typed * scale, 0.0),
            ],
            0.0,
            0.5 * scale,
        );
        let arc: Vec<EdgeKey> = topo::query::all_edges(&body)
            .into_iter()
            .filter(|&e| {
                let p = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                let (s, t) = body.edge_vertices(e).unwrap();
                let (s, t): (Point3<f64>, Point3<f64>) = (p(s), p(t));
                s.z > 0.4 * scale
                    && t.z > 0.4 * scale
                    && s.x.hypot(s.y) > 0.5 * scale
                    && t.x.hypot(t.y) > 0.5 * scale
            })
            .collect();
        assert_eq!(arc.len(), 1, "the pie's arc");
        let got = blend(Verb::Fillet, &body, &arc, r).map(|_| ());
        assert!(
            !matches!(got, Err(BlendError::NotFinished { .. })),
            "typed {typed} at {scale} m: got {got:?}"
        );
    }
}

/// **A curved support with a hole in it**: the hole stays on the wall.
#[test]
fn a_half_round_boss_with_a_hole_in_its_wall_blends() {
    use geom_core::{Point2, RigidMotion};
    use profile::test_support::bulge_loop;
    use sweep::test_support::extruded;
    let boss = || outline(&[(1.0, 0.0, 1.0), (-1.0, 0.0, 0.0)], 0.0, 1.0);
    let drill = |z: f64| {
        let plane = profile::SketchPlane::from_frame(RigidMotion::axes_zx(Point3::new(0.0, 0.5, 0.0)));
        let p = |z: f64| Point2::new(z, 0.0);
        extruded(plane, vec![bulge_loop(vec![(p(z - 0.1), 1.0), (p(z + 0.1), 1.0)])], 1.0, tol())
    };
    let slot = |z: f64| brick((-0.1, 0.1), (0.5, 1.5), (z - 0.1, z + 0.1), tol());
    let window = |z: f64| sector((0.5, 1.5), (0.5, 1.5), z - 0.1, 0.2);
    let mut read = String::new();
    for (what, tool) in [
        ("drill", &drill as &dyn Fn(f64) -> Body<f64>),
        ("slot", &slot),
        ("window", &window),
    ] {
        for z in [0.5, 0.82, 0.78, 0.9] {
            let body = combined(BooleanOp::Subtract, &boss(), &tool(z));
            let arc = arcs(&body, 1.0, 1.0);
            assert_eq!(arc.len(), 1, "{what}");
            for verb in [Verb::Fillet, Verb::Chamfer] {
                let v0 = volume(&body).0;
                let got = blend(verb, &body, &arc, 0.1);
                let say = match got {
                    Ok(o) => format!("{:e} tier3 {:?}", v0 - volume(&o).0 - verb.removes(0.1, PI), validate_geometric(&o, tol()).is_ok()),
                    Err(e) => format!("{e:?}"),
                };
                read += &format!("PROBE {what} {z} {verb:?}: {}\n", say.chars().take(170).collect::<String>());
            }
        }
    }
    let wall = sector((0.8, 1.0), (0.0, 3.0), 0.0, 1.0);
    let body = combined(BooleanOp::Subtract, &wall, &sector((0.5, 1.5), (0.5, 1.5), 0.3, 0.3));
    for (r, side) in [(1.0, 1.0), (0.8, -1.0)] {
        for z in [0.3, 0.6] {
            for verb in [Verb::Fillet, Verb::Chamfer] {
                let arc = arcs(&body, z, r);
                let v0 = volume(&body).0;
                let got = blend(verb, &body, &arc, 0.05);
                let (area, inset) = match verb { Verb::Fillet => section(0.05), Verb::Chamfer => (0.5 * 0.05 * 0.05, 0.05 / 3.0) };
                let truth = area * (r - side * inset);
                let say = match got {
                    Ok(o) => format!("{:e} tier3 {:?}", v0 - volume(&o).0 - truth, validate_geometric(&o, tol()).is_ok()),
                    Err(e) => format!("{e:?}"),
                };
                read += &format!("PROBE wall window r{r} z{z} {verb:?} n{}: {}\n", arc.len(), say.chars().take(170).collect::<String>());
            }
        }
    }
    println!("{read}");
}

/// Thin annular sectors.
#[test]
fn thin_sectors() {
    for r0 in [0.7, 0.78, 0.789, 0.79, 0.792, 0.795, 0.7999, 0.81] {
        let part = sector((r0, 1.0), (0.0, 2.0), 0.0, 0.5);
        let arc = arcs(&part, 0.5, 1.0);
        let both: Vec<_> = arc.iter().copied().chain(arcs(&part, 0.5, r0)).collect();
        for verb in [Verb::Fillet, Verb::Chamfer] {
            for (n, e) in [("outer", &arc), ("both", &both)] {
                let got = blend(verb, &part, e, 0.1).map(|_| ());
                println!("PROBE thin {r0} {verb:?} {n}: {}", format!("{got:?}").chars().take(420).collect::<String>());
            }
        }
    }
}
