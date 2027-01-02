//! A plane along an edge of a curved operand: an in-plane line edge
//! between a plane and a cylinder (convex on a D-shaped bar, reflex on a
//! D-shaped hole); the convex graze of a cylinder and of a cone, which
//! lands the body whole on its material's side; and the concave graze
//! of a round hole, a conical socket, a counterbore, a filleted hole and
//! a cove, which refuses the knife edge it would mint.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::SurfaceKind;
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::{Extrusion, extrude};
use topo::splitting::{SplitPart, SplitPlane, split};
use topo::{
    Body, Cell, EdgeKey, Fate, KnifeEdgeSite, SplitError, SplitReduceError, mass_properties,
    validate_closed,
};

type Loop = Vec<((f64, f64), f64)>;

fn extruded(loops: Vec<Loop>) -> Body<f64> {
    extruded_loops(
        loops
            .into_iter()
            .map(|l| {
                bulge_loop(
                    l.into_iter()
                        .map(|((x, y), b)| (Point2::new(x, y), b))
                        .collect(),
                )
            })
            .collect(),
    )
}

fn extruded_loops(loops: Vec<profile::ProfileLoop<f64>>) -> Body<f64> {
    let vp = Profile::new(SketchPlane::xy(), loops)
        .validate(Tol::witness())
        .unwrap();
    extrude(
        &vp,
        Extrusion::straight(1.0, ExtrudeSide::Along),
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

fn plane(o: (f64, f64), n: (f64, f64)) -> SplitPlane<f64> {
    let l = n.0.hypot(n.1);
    topo::test_support::split_plane(
        Point3::new(o.0, o.1, 0.0),
        Vec3::new(n.0 / l, n.1 / l, 0.0),
        Tol::witness(),
    )
}

fn volume(label: &str, part: &SplitPart<f64>) -> Option<f64> {
    part.body().map(|b| {
        assert_eq!(validate_closed(b), Ok(()), "{label}");
        mass_properties(
            b,
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume
    })
}

fn close(got: Option<f64>, want: Option<f64>) -> bool {
    match (got, want) {
        (None, None) => true,
        (Some(g), Some(w)) => (g - w).abs() <= 1e-9 * w.max(1.0),
        _ => false,
    }
}

fn outer() -> Loop {
    vec![
        ((-2.0, -2.0), 0.0),
        ((2.0, -2.0), 0.0),
        ((2.0, 2.0), 0.0),
        ((-2.0, 2.0), 0.0),
    ]
}

/// The half-disc bar (arc from (0.5, 0) over (0, 0.5), then the
/// diameter back): its line edge at (0.5, 0) is convex, flat face to
/// cylinder wall. A plane along it with both faces on one side, tilted
/// or tangent to the wall, puts the whole bar on that side.
#[test]
fn a_plane_along_a_convex_flat_to_wall_edge_lands_the_bar_whole() {
    let d = extruded(vec![vec![((0.5, 0.0), 1.0), ((-0.5, 0.0), 0.0)]]);
    let d = sweep::test_support::finished("the d", d, Tol::witness());
    let v = std::f64::consts::PI / 8.0;
    for n in [(-1.0, 1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0)] {
        let label = format!("n = {n:?}");
        let r = split(&d, &plane((0.5, 0.0), n), Tol::witness())
            .unwrap_or_else(|e| panic!("{label}: {e:?}"));
        let want = if n.0 < 0.0 {
            (Some(v), None)
        } else {
            (None, Some(v))
        };
        let got = (volume(&label, &r.above), volume(&label, &r.below));
        assert!(
            close(got.0, want.0) && close(got.1, want.1),
            "{label}: {got:?}, want {want:?}"
        );
    }
}

/// The same edge as a D-shaped HOLE in a 4 × 4 square: reflex from the
/// material, with the reversed-sense wall. Below −x + y = −0.5 lies
/// 3.5² / 2 of the square; the hole lies wholly above.
#[test]
fn a_plane_along_a_reflex_flat_to_wall_edge_cuts_through() {
    let above = 16.0 - 6.125 - std::f64::consts::PI / 8.0;
    for (label, hole) in [
        ("cw", vec![((0.5, 0.0), 0.0), ((-0.5, 0.0), -1.0)]),
        ("ccw", vec![((0.5, 0.0), 1.0), ((-0.5, 0.0), 0.0)]),
    ] {
        let b = extruded(vec![outer(), hole]);
        let b = sweep::test_support::finished("the b", b, Tol::witness());
        for (s, want) in [(1.0, (above, 6.125)), (-1.0, (6.125, above))] {
            let label = format!("{label}, s = {s}");
            let r = split(&b, &plane((0.5, 0.0), (-s, s)), Tol::witness())
                .unwrap_or_else(|e| panic!("{label}: {e:?}"));
            let got = (volume(&label, &r.above), volume(&label, &r.below));
            assert!(
                close(got.0, Some(want.0)) && close(got.1, Some(want.1)),
                "{label}: {got:?}, want {want:?}"
            );
        }
    }
}

/// Azimuths a graze is posed at: the quarter points (the profile's
/// seams and the rulings between them) and six off-axis angles.
const THETAS: [f64; 10] = [
    0.0,
    std::f64::consts::FRAC_PI_2,
    std::f64::consts::PI,
    3.0 * std::f64::consts::FRAC_PI_2,
    0.3,
    1.1,
    2.0,
    2.9,
    4.0,
    5.5,
];

fn unit(t: f64) -> (f64, f64) {
    (t.cos(), t.sin())
}

/// Where a knife edge's contact is read: along an edge lying in the
/// plane (a seam, or a flat's edge with the wall), or through a vertex
/// where the contact crosses a rim mid-wall.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Contact {
    Edge,
    Vertex,
}

/// A concave graze has material on both sides of the plane, and the
/// hole's piece would meet the cut face tangentially along the contact:
/// a knife edge, which the split does not build yet.
/// The reduction reads it where it finds the wall tangent and refuses
/// it there ([`SplitError::knife_edge`]), naming the wall and the
/// contact. An answer here is wrong whatever its volumes, and it need
/// not even carry an edge for the contact: sent with its material, the
/// graze answers the true volumes with the hole's wall touching the
/// cut face's interior along the ruling, which tier 3 passes.
fn refuses_the_knife_edge(
    label: &str,
    body: &Body<f64>,
    p: &SplitPlane<f64>,
    wall: SurfaceKind,
    contact: Contact,
) {
    let operand = sweep::test_support::finished("the operand", body.clone(), Tol::witness());
    let e = match split(&operand, p, Tol::witness()) {
        Ok(r) => {
            let got = (volume(label, &r.above), volume(label, &r.below));
            panic!("{label}: answered {got:?}");
        }
        Err(e) => e,
    };
    let Some(knife) = e.knife_edge() else {
        panic!("{label}: refused {e:?}, not the graze's knife edge");
    };
    assert!(
        matches!(e, SplitError::Reduce(_)),
        "{label}: read in the reduction, not later: {e:?}"
    );
    let named = body.face_surface(knife.wall);
    assert_eq!(
        named.map(geom::Surface::kind),
        Ok(wall),
        "{label}: the refusal names the grazed wall"
    );
    match knife.at {
        KnifeEdgeSite::Edge(edge) => {
            assert_eq!(contact, Contact::Edge, "{label}: read along {edge:?}");
            let (v0, v1) = body.edge_vertices(edge).expect("an operand edge");
            let ends = [v0, v1];
            for v in ends {
                let q = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                assert!(
                    (q - p.origin).dot(p.normal.get()).abs() <= Tol::witness().eps(),
                    "{label}: the contact edge lies in the plane"
                );
            }
        }
        KnifeEdgeSite::Vertex(_) => {
            assert_eq!(contact, Contact::Vertex, "{label}: read at a vertex");
        }
    }
}

/// A round hole (radius 0.5, both loop orientations) in a 4 × 4 plate,
/// grazed from inside at every azimuth of [`THETAS`] with either
/// normal: it refuses ([`refuses_the_knife_edge`]), along the seam
/// edge at θ ∈ {0, π}.
#[test]
fn a_concave_graze_of_a_round_hole_refuses() {
    for (label, hole) in [
        ("cw", vec![((-0.5, 0.0), -1.0), ((0.5, 0.0), -1.0)]),
        ("ccw", vec![((-0.5, 0.0), 1.0), ((0.5, 0.0), 1.0)]),
    ] {
        let b = extruded(vec![outer(), hole]);
        for t in THETAS {
            let u = unit(t);
            for s in [1.0, -1.0] {
                let label = format!("{label}, θ = {t}, s = {s}");
                let seam = t == 0.0 || t == std::f64::consts::PI;
                refuses_the_knife_edge(
                    &label,
                    &b,
                    &plane((0.5 * u.0, 0.5 * u.1), (s * u.0, s * u.1)),
                    SurfaceKind::Cylinder,
                    if seam { Contact::Edge } else { Contact::Vertex },
                );
            }
        }
    }
}

/// The round hole's wall and a plane δ off tangency (δ < 0 inside the
/// hole), at every azimuth of [`THETAS`] with either normal, read
/// across the band by the decision each pose reaches. Within ε on either
/// side, the entity on the plane is ON and rule (a) refuses the wall's
/// knife edge ([`refuses_the_knife_edge`]), the rim's contact read at
/// its extremum rather than at one of the residue's two roots (4.5e-5
/// apart along the rim at δ = −ε/2, ε = 1e-9). In the band the seam
/// vertex's side (`topo::SplitClassifyRead::VertexSide`) or the rim's reach
/// (`geom_brep::EdgeFacePose::BellyGraze`) escalates. Beyond it the split answers,
/// each side at its closed form ([`plate_side`]).
#[test]
fn a_plane_off_a_hole_wall_reads_each_decision_across_the_band() {
    let tol = Tol::witness();
    let (eps, k) = (tol.eps(), tol.k());
    let b = extruded(vec![outer(), vec![((-0.5, 0.0), 1.0), ((0.5, 0.0), 1.0)]]);
    let operand = sweep::test_support::finished("the plate", b.clone(), tol);
    for t in THETAS {
        let u = unit(t);
        let seam = t == 0.0 || t == std::f64::consts::PI;
        for d in [-100.0, -2.0, -0.5, 0.0, 0.5, 2.0, 100.0].map(|m| m * eps) {
            for s in [1.0, -1.0] {
                let label = format!("θ = {t}, δ = {d:e}, s = {s} at ε = {eps:e}");
                let r = 0.5 + d;
                let p = plane((r * u.0, r * u.1), (s * u.0, s * u.1));
                if d.abs() <= eps {
                    let contact = if seam { Contact::Edge } else { Contact::Vertex };
                    refuses_the_knife_edge(&label, &b, &p, SurfaceKind::Cylinder, contact);
                    continue;
                }
                let got = split(&operand, &p, tol);
                if d.abs() >= k * eps {
                    let r = got.unwrap_or_else(|e| panic!("{label}: refused {e:?}"));
                    let (plus, minus) =
                        (plate_side(u, 0.5 + d), plate_side((-u.0, -u.1), -0.5 - d));
                    let want = if s > 0.0 {
                        (plus, minus)
                    } else {
                        (minus, plus)
                    };
                    let got = (volume(&label, &r.above), volume(&label, &r.below));
                    assert!(
                        close(got.0, Some(want.0)) && close(got.1, Some(want.1)),
                        "{label}: {got:?}, want {want:?}"
                    );
                    continue;
                }
                let predicate =
                    match got {
                        Err(SplitError::Reduce(SplitReduceError::SliverVertex {
                            diag, ..
                        })) if seam => diag.predicate,
                        Err(SplitError::Reduce(SplitReduceError::CrossingEscalated {
                            fault:
                                topo::CrossWhy::Pose(geom_brep::curve_face::PoseRefusal::InBand {
                                    rung: geom_brep::curve_face::PoseRung::BellyGraze,
                                    diag,
                                }),
                            ..
                        })) if !seam => diag.predicate,
                        other => panic!("{label}: in band, refused {other:?}"),
                    };
                let want = if seam {
                    topo::SplitClassifyRead::VertexSide.erased()
                } else {
                    geom_brep::EdgeFacePose::BellyGraze.erased()
                };
                assert_eq!(predicate, want, "{label}");
            }
        }
    }
}

/// The volume of the 4 × 4 plate (depth 1) with its r = 0.5 hole on the
/// side `x·u > c` of a line, `u` a unit direction: the square clipped
/// to the half-plane, less the hole's circular segment beyond the line.
fn plate_side(u: (f64, f64), c: f64) -> f64 {
    let sq = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
    let h = |p: (f64, f64)| p.0 * u.0 + p.1 * u.1 - c;
    let mut kept = Vec::new();
    for i in 0..4 {
        let (p, q) = (sq[i], sq[(i + 1) % 4]);
        if h(p) > 0.0 {
            kept.push(p);
        }
        if (h(p) > 0.0) != (h(q) > 0.0) {
            let t = h(p) / (h(p) - h(q));
            kept.push((p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1)));
        }
    }
    let n = kept.len();
    let area = (0..n)
        .map(|i| {
            let (p, q) = (kept[i], kept[(i + 1) % n]);
            p.0 * q.1 - q.0 * p.1
        })
        .sum::<f64>()
        / 2.0;
    let r = 0.5f64;
    let segment = if c.abs() >= r {
        if c < 0.0 {
            std::f64::consts::PI * r * r
        } else {
            0.0
        }
    } else {
        r * r * (c / r).acos() - c * (r * r - c * c).sqrt()
    };
    area - segment
}

/// The section query at the round hole's graze, along its seam and off
/// it, either normal: the wall touches the section along a line, which
/// a region list cannot state, and the query refuses that contact in
/// its own words (`SectionError::KnifeEdge`) rather than in the split's.
#[test]
fn a_section_tangent_to_a_hole_wall_refuses_its_contact() {
    let b = extruded(vec![outer(), vec![((-0.5, 0.0), 1.0), ((0.5, 0.0), 1.0)]]);
    let b = sweep::test_support::finished("the plate", b, Tol::witness());
    for t in [0.0, 1.1] {
        let u = unit(t);
        for s in [1.0, -1.0] {
            let label = format!("θ = {t}, s = {s}");
            let p = plane((0.5 * u.0, 0.5 * u.1), (s * u.0, s * u.1));
            match topo::splitting::plane_section(&b, &p, Tol::witness()) {
                Err(e @ topo::SectionError::KnifeEdge(_)) => {
                    let text = e.render(geom_brep::recourse::Reading::Build);
                    assert!(text.contains("section plane"), "{label}: {text}");
                    assert!(!text.contains("piece"), "{label}: {text}");
                }
                other => panic!("{label}: expected the section's knife edge, got {other:?}"),
            }
        }
    }
}

/// A cylinder grazed from outside at every azimuth of [`THETAS`]: along
/// its seams (x = ±0.5, smooth edges), along the rulings between them
/// (the cap rims' straight-sector duplicates) and off-axis. Its wall
/// bends into its material, so all of it lies on the material side and
/// the whole cylinder lands there, under either orientation of the
/// plane. The section the plane makes is empty.
#[test]
fn a_convex_graze_of_a_cylinder_lands_it_whole() {
    let disc = extruded(vec![vec![((-0.5, 0.0), 1.0), ((0.5, 0.0), 1.0)]]);
    let disc = sweep::test_support::finished("the disc", disc, Tol::witness());
    let v = std::f64::consts::PI / 4.0;
    for t in THETAS {
        let u = unit(t);
        for s in [1.0, -1.0] {
            let label = format!("θ = {t}, s = {s}");
            let p = plane((0.5 * u.0, 0.5 * u.1), (s * u.0, s * u.1));
            let section = topo::splitting::plane_section(&disc, &p, Tol::witness())
                .unwrap_or_else(|e| panic!("{label}: section: {e:?}"));
            assert!(section.regions.is_empty(), "{label}: a section");
            let r = split(&disc, &p, Tol::witness()).unwrap_or_else(|e| panic!("{label}: {e:?}"));
            let want = if s > 0.0 {
                (None, Some(v))
            } else {
                (Some(v), None)
            };
            let got = (volume(&label, &r.above), volume(&label, &r.below));
            assert!(
                close(got.0, want.0) && close(got.1, want.1),
                "{label}: {got:?}, want {want:?}"
            );
        }
    }
}

/// The convex ruling and seam grazes at `T = Interval`: the whole
/// cylinder on one side, its volume enclosing π/4.
#[test]
fn a_convex_graze_of_a_cylinder_lands_it_whole_at_interval() {
    use crate::common::interval::{iv, p2, p3, v3};
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let lp = bulge_loop(vec![(p2(-0.5, 0.0), iv(1.0)), (p2(0.5, 0.0), iv(1.0))]);
    let vp = Profile::new(SketchPlane::<Interval>::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    let body = extrude(
        &vp,
        Extrusion::straight(iv(1.0), ExtrudeSide::Along),
        Tol::witness(),
    )
    .unwrap()
    .body;
    let body = sweep::test_support::finished("the body", body, Tol::witness());
    let pi4 = std::f64::consts::PI / 4.0;
    for (o, n, above) in [
        (p3(0.0, 0.5, 0.0), v3(0.0, 1.0, 0.0), false),
        (p3(0.0, 0.5, 0.0), v3(0.0, -1.0, 0.0), true),
        (p3(0.5, 0.0, 0.0), v3(1.0, 0.0, 0.0), false),
    ] {
        let label = format!("{o:?}, {n:?}");
        let plane = topo::test_support::split_plane(o, n, Tol::witness());
        let r = split(&body, &plane, Tol::witness()).unwrap_or_else(|e| panic!("{label}: {e:?}"));
        let (whole, empty) = if above {
            (&r.above, &r.below)
        } else {
            (&r.below, &r.above)
        };
        assert!(empty.body().is_none(), "{label}: two-sided");
        let v = mass_properties(
            whole.body().expect("the whole cylinder"),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume_bracket();
        assert!(
            v.lo() - 1e-12 <= pi4 && pi4 <= v.hi() + 1e-12,
            "{label}: [{}, {}]",
            v.lo(),
            v.hi()
        );
    }
}

/// Planes just off the cylinder's top ruling, inside (a thin circular
/// segment above) and outside (the whole below), both normals. An
/// answer is the true one, or — inside, where the segment is below
/// rounding scale or its depth within ε — the whole, on its material
/// side; the tightest inside offsets refuse.
#[test]
fn a_near_graze_of_a_cylinder_never_answers_wrongly() {
    let disc = extruded(vec![vec![((-0.5, 0.0), 1.0), ((0.5, 0.0), 1.0)]]);
    let disc = sweep::test_support::finished("the disc", disc, Tol::witness());
    let (r, v) = (0.5f64, std::f64::consts::PI / 4.0);
    for d in [1e-13, 1e-11, 1e-9, 1e-7, 1e-5, 1e-4] {
        for (inside, off) in [(true, r - d), (false, r + d)] {
            let seg = if inside {
                r * r * (off / r).acos() - off * (r * r - off * off).sqrt()
            } else {
                0.0
            };
            for s in [1.0, -1.0] {
                let label = format!("δ = {d:e}, inside = {inside}, s = {s}");
                let Ok(res) = split(&disc, &plane((0.0, off), (0.0, s)), Tol::witness()) else {
                    continue;
                };
                let opt = |x: f64| (x > 0.0).then_some(x);
                let want = if s > 0.0 {
                    (opt(seg), opt(v - seg))
                } else {
                    (opt(v - seg), opt(seg))
                };
                let got = (volume(&label, &res.above), volume(&label, &res.below));
                let graze = seg < 1e-12 || (inside && d <= Tol::witness().eps());
                // The disc's material lies below its top ruling, so a
                // whole answer lands on the side the normal points away from.
                let on_material = if s > 0.0 {
                    got.0.is_none()
                } else {
                    got.1.is_none()
                };
                let whole =
                    graze && on_material && got.0.xor(got.1).is_some_and(|g| (g - v).abs() < 1e-9);
                assert!(
                    (close(got.0, want.0) && close(got.1, want.1)) || whole,
                    "{label}: {got:?}, want {want:?}"
                );
            }
        }
    }
}

/// A convex graze beside a real cut: a U whose left arm ends in an arc
/// of bulge 1/2 over its unit top (apex at y = 2.25) and whose right
/// arm stands to y = 3, split by y = 2.25. The plane touches the arc's
/// apex and cuts the right arm; the contact adds nothing to the
/// section, so the right arm's top, 1 × 0.75, is the one piece across
/// it, and the circular segment stays below.
#[test]
fn a_convex_graze_beside_a_real_cut_adds_nothing_to_the_section() {
    let b = 0.5f64;
    let u = extruded(vec![vec![
        ((0.0, 0.0), 0.0),
        ((3.0, 0.0), 0.0),
        ((3.0, 3.0), 0.0),
        ((2.0, 3.0), 0.0),
        ((2.0, 1.0), 0.0),
        ((1.0, 1.0), 0.0),
        ((1.0, 2.0), b),
        ((0.0, 2.0), 0.0),
    ]]);
    let u = sweep::test_support::finished("the u", u, Tol::witness());
    // The segment over a unit chord: angle 4·atan(b), radius
    // (1 + b²)/(4b).
    let (angle, radius) = (4.0 * b.atan(), (1.0 + b * b) / (4.0 * b));
    let segment = radius * radius * (angle - angle.sin()) / 2.0;
    let (top, rest) = (0.75, 6.0 + segment - 0.75);
    for s in [1.0, -1.0] {
        let label = format!("s = {s}");
        let r = split(&u, &plane((0.5, 2.0 + b / 2.0), (0.0, s)), Tol::witness())
            .unwrap_or_else(|e| panic!("{label}: {e:?}"));
        let want = if s > 0.0 { (top, rest) } else { (rest, top) };
        let got = (volume(&label, &r.above), volume(&label, &r.below));
        assert!(
            close(got.0, Some(want.0)) && close(got.1, Some(want.1)),
            "{label}: {got:?}, want {want:?}"
        );
    }
}

/// A body of revolution about y: `pts` is the x–y profile, revolved a
/// full turn.
fn revolved(pts: &[(f64, f64)]) -> Body<f64> {
    use crate::revolve_common::{axis_y, validated};
    use profile::RawLoop;
    let lp = profile::ProfileLoop::polygon(pts.iter().map(|&(x, y)| Point2::new(x, y)));
    sweep::revolve(
        &validated(vec![lp]),
        axis_y(),
        sweep::Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

/// The plane tangent to the cone `ρ = r0 + slope·y` along its ruling at
/// azimuth `u` (a unit x–z direction), with its normal `s ·` the cone's
/// outward gradient `u − slope·ŷ`.
fn cone_tangent(r0: f64, slope: f64, u: (f64, f64), s: f64) -> SplitPlane<f64> {
    let n = Vec3::new(s * u.0, -s * slope, s * u.1);
    topo::test_support::split_plane(
        Point3::new(r0 * u.0, 0.0, r0 * u.1),
        n / n.norm(),
        Tol::witness(),
    )
}

/// **A split records each edge its join killed with the edge it was
/// split from** (`SplitNaming::joined_lineage`): the cone graze cuts the
/// frustum's rims where the plane touches them, and the side the
/// frustum lands on joins those pieces back, at every azimuth of [`THETAS`]
/// but the seam's, where the touch is at the rims' own vertices. The rows are
/// held to the split's own divisions (`SplitNaming::edge_pieces`). Red if the
/// split drops a row, adds one, or records a parent other than the edge the
/// killed one was cut from.
///
/// A collar on a stem at the frustum's wide end is cut by the plane, which
/// reads no graze of a body on one side of it.
#[test]
fn a_cone_graze_records_each_rejoined_piece_with_the_edge_it_was_split_from() {
    let narrowing = [
        (0.0, -2.0),
        (3.0, -2.0),
        (3.0, -1.5),
        (0.25, -1.5),
        (0.25, 0.0),
        (1.0, 0.0),
        (0.5, 1.0),
        (0.0, 1.0),
    ];
    let widening = [
        (0.0, 0.0),
        (0.5, 0.0),
        (1.0, 1.0),
        (0.25, 1.0),
        (0.25, 2.5),
        (3.0, 2.5),
        (3.0, 3.0),
        (0.0, 3.0),
    ];
    for (name, body, r0, slope, [at_seam, off_it]) in [
        ("narrowing", revolved(&narrowing), 1.0, -0.5, [2, 3]),
        ("widening", revolved(&widening), 0.5, 0.5, [2, 2]),
    ] {
        let body = sweep::test_support::finished("the operand", body, Tol::witness());
        // The frustum's rims, at `y` 0 and 1, by the radius of each.
        let rims: Vec<EdgeKey> = body
            .edges()
            .filter(|(_, e)| {
                [e.he_plus, e.he_minus].into_iter().all(|he| {
                    let v = body.get_half_edge(he).unwrap().start;
                    let p = topo::readback::vertex_point(&body, v).unwrap();
                    let r = p.x.hypot(p.z);
                    [0.0, 1.0]
                        .iter()
                        .any(|y| (p.y - y).abs() < 1e-9 && (r - (r0 + slope * y)).abs() < 1e-9)
                })
            })
            .filter(|(e, _)| {
                body.edge(*e)
                    .and_then(|e| e.certified())
                    .is_some_and(|c| c.carrier().conic().is_some())
            })
            .map(|(e, _)| e)
            .collect();
        assert_eq!(rims.len(), 2, "{name}: a rim at each end");
        for t in THETAS {
            for s in [1.0, -1.0] {
                let label = format!("{name}, θ = {t}, s = {s}");
                let r = split(&body, &cone_tangent(r0, slope, unit(t), s), Tol::witness())
                    .unwrap_or_else(|e| panic!("{label}: {e:?}"));
                let pieces = &r.naming.edge_pieces;
                let gone = r.naming.edge_joins.iter().map(|(_, j)| j.gone);
                let want: std::collections::BTreeMap<EdgeKey, EdgeKey> = gone
                    .clone()
                    .filter_map(|e| Some((e, pieces.from(e)?)))
                    .collect();
                assert_eq!(
                    r.naming.joined_lineage, want,
                    "{label}: the joined-away rows"
                );
                // Written down, and not taken from the split's own rows.
                assert_eq!(
                    r.naming.joined_lineage.len(),
                    if t == 0.0 { at_seam } else { off_it },
                    "{label}: how many pieces are joined away"
                );
                let joined: Vec<EdgeKey> = r
                    .naming
                    .edge_joins
                    .iter()
                    .map(|(_, j)| {
                        core::iter::successors(Some(j.gone), |&e| pieces.from(e))
                            .last()
                            .unwrap()
                    })
                    .collect();
                for rim in &rims {
                    assert_eq!(
                        joined.contains(rim),
                        t != 0.0,
                        "{label}: the rim {rim:?} is joined again off the seam: {joined:?}"
                    );
                }
            }
        }
    }
}

/// A cone frustum grazed from outside along a ruling, narrowing and
/// widening upward (the two nappes of the stored cone), at every
/// azimuth of [`THETAS`] (the revolve's seam is at +x): the wall bends
/// into its material, so the whole frustum, `7π/12`, lands on the
/// material side.
#[test]
fn a_convex_graze_of_a_cone_lands_it_whole() {
    let v = 7.0 * std::f64::consts::PI / 12.0;
    for (name, body, r0, slope) in [
        (
            "narrowing",
            revolved(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 1.0)]),
            1.0,
            -0.5,
        ),
        (
            "widening",
            revolved(&[(0.0, 0.0), (0.5, 0.0), (1.0, 1.0), (0.0, 1.0)]),
            0.5,
            0.5,
        ),
    ] {
        for t in THETAS {
            for s in [1.0, -1.0] {
                let label = format!("{name}, θ = {t}, s = {s}");
                match split(
                    &sweep::test_support::finished("the operand", body.clone(), Tol::witness()),
                    &cone_tangent(r0, slope, unit(t), s),
                    Tol::witness(),
                ) {
                    Ok(r) => {
                        let want = if s > 0.0 {
                            (None, Some(v))
                        } else {
                            (Some(v), None)
                        };
                        let got = (volume(&label, &r.above), volume(&label, &r.below));
                        assert!(
                            close(got.0, want.0) && close(got.1, want.1),
                            "{label}: {got:?}, want {want:?}"
                        );
                    }
                    Err(e) => panic!("{label}: {e:?}"),
                }
            }
        }
    }
}

/// A plane tangent to the r = 0.5 wall of a revolved step, the graze
/// sharing its rim vertex with the step's flat, which the plane crosses
/// (y = 0.5, normal radial at azimuth θ). Material lies on the boss
/// side, `beyond` past the plane.
fn step_tangent(t: f64, s: f64) -> SplitPlane<f64> {
    let u = unit(t);
    topo::test_support::split_plane(
        Point3::new(0.5 * u.0, 0.5, 0.5 * u.1),
        Vec3::new(s * u.0, 0.0, s * u.1),
        Tol::witness(),
    )
}

/// The circular segment of a disc of radius `r` beyond a chord at `d`.
fn segment(r: f64, d: f64) -> f64 {
    r * r * (d / r).acos() - d * (r * r - d * d).sqrt()
}

/// A boss (r = 0.5, y ∈ [1, 2]) on a disc (r = 2, y ∈ [0, 1]), the
/// plane tangent to the boss's wall at every azimuth of [`THETAS`]: the
/// boss lands whole on the disc's side, and the disc's far segment
/// beyond the plane is the one piece across it. The boss's top circle is
/// divided at its tangency and joined whole again: the lineage states its
/// pieces, with the vertex between them that the join killed. Red where an edge
/// division names only vertices on a section face: the split then refuses that
/// vertex, `FinishDesync::CellUnstated`.
#[test]
fn a_convex_graze_of_a_boss_on_a_step_cuts_only_the_step() {
    use std::f64::consts::PI;
    let boss = revolved(&[
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (0.5, 1.0),
        (0.5, 2.0),
        (0.0, 2.0),
    ]);
    let boss = sweep::test_support::finished("the boss", boss, Tol::witness());
    let on_top = |he| {
        let v = boss.get_half_edge(he).unwrap().start;
        let p = topo::readback::vertex_point(&boss, v).unwrap();
        (p.y - 2.0).abs() < 1e-9 && p.x.hypot(p.z) > 0.25
    };
    let tops: Vec<EdgeKey> = boss
        .edges()
        .filter(|(_, e)| on_top(e.he_plus) && on_top(e.he_minus))
        .map(|(e, _)| e)
        .collect();
    let mut divided = 0;
    let beyond = segment(2.0, 0.5);
    let rest = 4.0 * PI + PI / 4.0 - beyond;
    for t in THETAS {
        for s in [1.0, -1.0] {
            let label = format!("θ = {t}, s = {s}");
            let r = split(&boss, &step_tangent(t, s), Tol::witness())
                .unwrap_or_else(|e| panic!("{label}: {e:?}"));
            let want = if s > 0.0 {
                (beyond, rest)
            } else {
                (rest, beyond)
            };
            let got = (volume(&label, &r.above), volume(&label, &r.below));
            assert!(
                (got.0.unwrap() - want.0).abs() <= 1e-7 * want.0.max(1.0)
                    && (got.1.unwrap() - want.1).abs() <= 1e-7 * want.1.max(1.0),
                "{label}: {got:?}, want {want:?}"
            );
            let lineage = r.lineage();
            for &e in &tops {
                if let Fate::Divided(d) = lineage.fate(Cell::Edge(e)) {
                    assert!(d.pieces.len() >= 2, "{label}: {:?}", d.pieces);
                    assert!(
                        d.minted.iter().any(|c| matches!(c, Cell::Vertex(_))),
                        "{label}: the tangency vertex between its pieces: {d:?}"
                    );
                    divided += 1;
                }
            }
        }
    }
    assert!(divided > 0, "the top circle is divided at some azimuth");
}

/// The 6 × 4 rectangle on `[0, 6] × [0, 4]` with its corners rounded
/// r = 0.5 through the fillet door (constructed tangent joints: smooth
/// edges between each flat and its corner wall). Its NE corner wall is
/// centred at (5.5, 3.5).
fn rounded_outline() -> profile::ProfileLoop<f64> {
    use profile::{Start, start};
    let (w, h, r, t) = (6.0, 4.0, 0.5, Tol::witness());
    start(Point2::new(w / 2.0, 0.0))
        .toward(1.0, 0.0, t)
        .unwrap()
        .fillet(r, t)
        .unwrap()
        .at(Point2::new(w, h / 2.0), t)
        .unwrap()
        .toward(0.0, 1.0, t)
        .unwrap()
        .fillet(r, t)
        .unwrap()
        .at(Point2::new(w / 2.0, h), t)
        .unwrap()
        .toward(-1.0, 0.0, t)
        .unwrap()
        .fillet(r, t)
        .unwrap()
        .at(Point2::new(0.0, h / 2.0), t)
        .unwrap()
        .toward(0.0, -1.0, t)
        .unwrap()
        .fillet(r, t)
        .unwrap()
        .to(Start, t)
        .unwrap()
        .into()
}

/// A 6 × 4 slab whose corners are rounded r = 0.5 through the fillet
/// door (constructed tangent joints, smooth edges between each flat and
/// its corner wall), grazed along its NE corner wall at angle φ and
/// coplanar with the flats the corner continues (φ = 0, π/2): the slab
/// lands whole on the material side.
#[test]
fn a_convex_graze_of_a_filleted_corner_lands_the_slab_whole() {
    let (w, h, r, t) = (6.0, 4.0, 0.5, Tol::witness());
    let body = extruded_loops(vec![rounded_outline()]);
    let body = sweep::test_support::finished("the body", body, t);
    let v = w * h - (4.0 - std::f64::consts::PI) * r * r;
    let c = (w - r, h - r);
    for phi in [
        0.0f64,
        0.3,
        std::f64::consts::FRAC_PI_4,
        1.2,
        std::f64::consts::FRAC_PI_2,
    ] {
        let n = unit(phi);
        for s in [1.0, -1.0] {
            let label = format!("φ = {phi}, s = {s}");
            let p = plane((c.0 + r * n.0, c.1 + r * n.1), (s * n.0, s * n.1));
            match split(&body, &p, t) {
                Ok(res) => {
                    let want = if s > 0.0 {
                        (None, Some(v))
                    } else {
                        (Some(v), None)
                    };
                    let got = (volume(&label, &res.above), volume(&label, &res.below));
                    assert!(
                        close(got.0, want.0) && close(got.1, want.1),
                        "{label}: {got:?}, want {want:?}"
                    );
                }
                Err(e) => panic!("{label}: {e:?}"),
            }
        }
    }
}

/// Revolved holes grazed from inside at every azimuth of [`THETAS`],
/// with either normal, refuse ([`refuses_the_knife_edge`]; along the
/// revolve's seam at θ = 0): a conical
/// socket (a cylinder of radius 3 with the narrowing frustum's cone as
/// a through hole, the plane tangent to the hole's wall along a
/// ruling), and a counterbore (a bore of r = 0.5 under one of r = 1 in
/// a disc of r = 2, the plane tangent to the narrow bore's wall,
/// crossing the counterbore's floor).
#[test]
fn a_concave_graze_of_a_revolved_hole_refuses() {
    let socket = revolved(&[(1.0, 0.0), (3.0, 0.0), (3.0, 1.0), (0.5, 1.0)]);
    let bore = revolved(&[
        (0.5, 0.0),
        (2.0, 0.0),
        (2.0, 2.0),
        (1.0, 2.0),
        (1.0, 1.0),
        (0.5, 1.0),
    ]);
    for t in THETAS {
        for s in [1.0, -1.0] {
            let label = format!("socket, θ = {t}, s = {s}");
            let contact = if t == 0.0 {
                Contact::Edge
            } else {
                Contact::Vertex
            };
            let p = cone_tangent(1.0, -0.5, unit(t), s);
            refuses_the_knife_edge(&label, &socket, &p, SurfaceKind::Cone, contact);
            let label = format!("counterbore, θ = {t}, s = {s}");
            let p = step_tangent(t, s);
            refuses_the_knife_edge(&label, &bore, &p, SurfaceKind::Cylinder, contact);
        }
    }
}

/// [`rounded_outline`] as a hole in a 10 × 8 plate, grazed from inside
/// along its NE corner wall at the convex slab's angles, under either
/// normal. Each refuses its knife edge ([`refuses_the_knife_edge`]):
/// coplanar with a flat the corner continues (φ = 0, π/2), along the
/// smooth edge between the flat and the wall; at the interior angles,
/// through the vertices where the contact crosses the caps' rims.
#[test]
fn a_concave_graze_of_a_filleted_hole_refuses() {
    use profile::RawLoop;
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};
    let plate = profile::ProfileLoop::polygon([
        Point2::new(-2.0, -2.0),
        Point2::new(8.0, -2.0),
        Point2::new(8.0, 6.0),
        Point2::new(-2.0, 6.0),
    ]);
    let body = extruded_loops(vec![plate, rounded_outline()]);
    let (r, c) = (0.5, (5.5, 3.5));
    for phi in [0.0f64, 0.3, FRAC_PI_4, 1.2, FRAC_PI_2] {
        let n = unit(phi);
        for s in [1.0, -1.0] {
            let label = format!("φ = {phi}, s = {s}");
            let p = plane((c.0 + r * n.0, c.1 + r * n.1), (s * n.0, s * n.1));
            let flat = phi == 0.0 || phi == FRAC_PI_2;
            let contact = if flat { Contact::Edge } else { Contact::Vertex };
            refuses_the_knife_edge(&label, &body, &p, SurfaceKind::Cylinder, contact);
        }
    }
}

/// An L-bracket whose inner corner is a declared concave cove (r = 0.5,
/// centre (1.5, 1.5)), grazed from the corner's side at angles across
/// the cove, under either normal: each refuses its knife edge
/// ([`refuses_the_knife_edge`]) through the vertices where the contact
/// crosses the caps' rims.
#[test]
fn a_concave_graze_of_a_cove_refuses() {
    let q = (std::f64::consts::PI / 8.0).tan();
    let lp = bulge_loop(vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(3.0, 0.0), 0.0),
        (Point2::new(3.0, 1.0), 0.0),
        (Point2::new(1.5, 1.0), -q),
        (Point2::new(1.0, 1.5), 0.0),
        (Point2::new(1.0, 3.0), 0.0),
        (Point2::new(0.0, 3.0), 0.0),
    ]);
    let body = extruded_loops(vec![lp]);
    for phi in [3.3, 3.6, 4.0, 4.2, 4.5] {
        let n = unit(phi);
        for s in [1.0, -1.0] {
            let label = format!("φ = {phi}, s = {s}");
            let p = plane((1.5 + 0.5 * n.0, 1.5 + 0.5 * n.1), (s * n.0, s * n.1));
            refuses_the_knife_edge(&label, &body, &p, SurfaceKind::Cylinder, Contact::Vertex);
        }
    }
}

/// An ogee: a convex quarter wall (centre (1, 0)) running into a
/// concave one (centre (1, 2)) through a constructed tangent joint at
/// (1, 1), so `y = 1` is tangent to both along their shared edge. The
/// concave wall's piece meets the cut face in a knife edge, and the
/// refusal names that wall, under either normal, even though the
/// convex wall beside it would land with its material.
#[test]
fn a_concave_wall_beside_a_convex_one_refuses_its_knife_edge() {
    let q = (std::f64::consts::PI / 8.0).tan();
    let lp = bulge_loop(vec![
        (Point2::new(-1.0, 0.0), 0.0),
        (Point2::new(2.0, 0.0), q),
        (Point2::new(1.0, 1.0), -q),
        (Point2::new(0.0, 2.0), 0.0),
        (Point2::new(-1.0, 2.0), 0.0),
    ]);
    let body = extruded_loops(vec![lp]);
    let operand = sweep::test_support::finished("the ogee", body.clone(), Tol::witness());
    for s in [1.0, -1.0] {
        let label = format!("s = {s}");
        let p = plane((1.0, 1.0), (0.0, s));
        refuses_the_knife_edge(&label, &body, &p, SurfaceKind::Cylinder, Contact::Edge);
        let e = split(&operand, &p, Tol::witness()).unwrap_err();
        let wall = e.knife_edge().unwrap().wall;
        let centre = match body.face_surface(wall) {
            Ok(geom::Surface::Cylinder { frame, .. }) => {
                let origin = frame.origin();
                (origin.x, origin.y)
            }
            other => panic!("{label}: {other:?}"),
        };
        assert!(
            (centre.0 - 1.0).abs() < 1e-12 && (centre.1 - 2.0).abs() < 1e-12,
            "{label}: the concave wall is named, not the convex one: {centre:?}"
        );
    }
}

/// **A plane tangent to a rounded end and tilted off the long flat
/// beside it is read by where the flat stands.** A bar `20K` long and 1
/// wide, its near end a half-round, the flat and the wall meeting along a
/// smooth edge, cut by a plane through that edge tilted by
/// `sin θ ∈ {0.1, 0.3, 0.6}·ε` off the flat either way, at either smooth
/// edge, under either normal. The flat's far end stands past `2Kε` off the
/// plane:
///
/// - tilted into the open, the flat runs away from the plane on the
///   material's side, both faces beside the edge are on that side over
///   their regions, and the bar lands whole there;
/// - tilted into the bar, the flat stands across and the plane cuts the
///   bar along it: a sliver under the flat, past `2Kε` thick at its far
///   end, and the rest.
///
/// A foot past the long flat keeps the body on both sides of the plane, so
/// that what the graze reads is asked of it too: the same answers, with the
/// foot cut off. At every ε row.
#[test]
fn a_plane_tangent_to_a_rounded_end_tilted_off_its_flat_goes_by_the_flat() {
    let tol = Tol::witness();
    let (eps, k) = (tol.eps(), tol.k());
    let l = 20.0 * k;
    let bar = |low: f64, high: f64| {
        let corners = vec![
            ((0.0, 0.0), 0.0),
            ((l, 0.0), 0.0),
            ((l, low), 0.0),
            ((l + 1.0, low), 0.0),
            ((l + 1.0, high), 0.0),
            ((l, high), 0.0),
            ((l, 1.0), 0.0),
            ((0.0, 1.0), 1.0),
        ];
        sweep::test_support::finished("the bar", extruded(vec![corners]), tol)
    };
    let (footed, plain) = (bar(-1.0, 2.0), bar(0.25, 0.75));
    let want = l + 0.5 + std::f64::consts::PI / 8.0;
    for (y, outward) in [(0.0, -1.0), (1.0, 1.0)] {
        for f in [0.1, 0.3, 0.6] {
            for (into, s) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                let st = f * eps * into;
                let label = format!("y = {y}, sin θ = {f}·ε, {into}, s = {s} at ε = {eps:e}");
                let p = plane((0.0, y), (-s * st, s * outward * (1.0 - st * st).sqrt()));
                let got = split(&plain, &p, tol);
                // The normal points out of the bar where `s` is +1.
                let whole = got.as_ref().ok().and_then(|r| {
                    let (own, other) = if s > 0.0 {
                        (&r.below, &r.above)
                    } else {
                        (&r.above, &r.below)
                    };
                    matches!(other, SplitPart::Empty).then(|| volume(&label, own))
                });
                if into > 0.0 {
                    assert!(
                        close(whole.flatten(), Some(want)),
                        "{label}: whole on its material's side: {whole:?}, {:.300}",
                        format!("{got:?}")
                    );
                } else {
                    let cut = got.unwrap_or_else(|e| panic!("{label}: the plane cuts it: {e:?}"));
                    let (sliver, rest) = if s > 0.0 {
                        (&cut.above, &cut.below)
                    } else {
                        (&cut.below, &cut.above)
                    };
                    let [sliver, rest] =
                        [sliver, rest].map(|part| volume(&label, part).expect("two parts"));
                    // A triangle on the flat, `l·sin θ` high.
                    let thin = 0.5 * l * l * f * eps;
                    assert!(
                        (sliver / thin - 1.0).abs() < 1e-3,
                        "{label}: the sliver {sliver:e} against {thin:e}"
                    );
                    assert!(
                        close(Some(sliver + rest), Some(want)),
                        "{label}: {sliver:e} and {rest} against {want}"
                    );
                }
                let cut = split(&footed, &p, tol).unwrap_or_else(|e| panic!("{label}: {e:?}"));
                let (foot, rest) = if s > 0.0 {
                    (&cut.above, &cut.below)
                } else {
                    (&cut.below, &cut.above)
                };
                let [foot, rest] =
                    [foot, rest].map(|part| volume(&label, part).expect("two parts"));
                // The foot stands 1 past the flat, and the plane leaves the
                // flat by `(l + 1)·sin θ` at most.
                let moved = (l + 1.0) * (l + 1.0) * f * eps;
                assert!(
                    (foot - 1.0).abs() <= moved.max(1e-9),
                    "{label}: the foot {foot}"
                );
                assert!(
                    close(Some(foot + rest), Some(want + 2.5)),
                    "{label}: {foot} and {rest} against {}",
                    want + 2.5
                );
            }
        }
    }
}

/// **A plane that leans off a bore's wall into the material cuts it.** A
/// washer of bore radius 1 mm, 3 mm outside and 0.1 long, cut through a
/// point of its bore's rim by the plane tangent to the bore there, leant
/// along the axis by `5ε`, `100ε` and `1e3·ε` over the radius into the
/// material: it touches the wall at that point and leaves no edge on it.
/// The thin wedge between them holds no edge that tier 3 would read, so
/// it is no knife edge, and both parts stand. Leant the other way, by
/// `100ε` and `1e3·ε`, the plane goes into the open bore and cuts too.
///
/// Red at `5ε`, in the band at the bore's radius, where a wedge is read
/// in a sector whose bounds are both read off the plane on one side. The
/// reduction is what asks, at every ε; at 1e-12 the section, an ellipse up
/// to 1e8 times as long as the bore is wide, does not close at the join to
/// rounding, and the parts are not measured there.
#[test]
fn a_plane_leaning_off_a_bores_wall_leaves_no_edge_on_it() {
    let tol = Tol::witness();
    let (r, l) = (1e-3, 0.1);
    let ring = [(r, 0.0), (3.0 * r, 0.0), (3.0 * r, l), (r, l)];
    let washer = sweep::test_support::revolved_about_y(
        ring.iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
        sweep::Revolution::Full,
        tol,
    );
    let washer = sweep::test_support::finished("the washer", washer, tol);
    let whole = std::f64::consts::PI * 8.0 * r * r * l;
    for k in [-5.0, -100.0, -1e3, 100.0, 1e3] {
        let lean = k * tol.eps() / r;
        let label = format!("leant {k}·ε over the radius");
        let by = plane((r, 0.0), (1.0, lean));
        topo::split_reduce(&washer, &by, tol).unwrap_or_else(|e| panic!("{label}: {e:?}"));
        if tol.eps() < 1e-9 {
            test_utils::vacuity::clause_not_asked(
                "a plane leaning off a bore's wall",
                "both parts stand",
                "the section, up to 1e8 times as long as wide, does not close at the join",
            );
            continue;
        }
        let got = split(&washer, &by, tol).unwrap_or_else(|e| panic!("{label}: {e:?}"));
        let parts = [&got.above, &got.below].map(|p| volume(&label, p).expect("two parts"));
        assert!(
            (parts[0] + parts[1] - whole).abs() <= 1e-6 * whole,
            "{label}: {parts:?} against {whole}"
        );
    }
}

/// **A bore under a slanted end is cut through its rim's vertex.** A
/// washer of bore radius 1, 3 outside and 1 thick, its lower end slanted
/// by `1e-3` and 0.3 rad so that the bore's seam meets the rim at its
/// lowest point, cut there by a plane leaning 0.01 and 1 rad off the
/// bore's tangent plane, one each. The rim is tangent to the cut at that vertex, and
/// all of the wall stands above it, the wedge's part of the wall too: what
/// is between the rim and the cut. Both parts stand and their volumes add
/// up.
///
/// Red where the wall's run is read past the tangent line of the cut and
/// not on the wedge's side of the plane: no point of it is known there.
#[test]
fn a_bore_under_a_slanted_end_is_cut_through_its_rim() {
    let tol = Tol::witness();
    let ring = [(1.0, 0.0), (3.0, 0.0), (3.0, 2.0), (1.0, 2.0)];
    let washer = sweep::test_support::revolved_about_y(
        ring.iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
        sweep::Revolution::Full,
        tol,
    );
    let washer = sweep::test_support::finished("the washer", washer, tol);
    let mid = Point3::new(0.0, 1.0, 0.0);
    for (slant, lean) in [(1e-3_f64, 0.01_f64), (0.3, 1.0)] {
        let end = Vec3::new(slant.sin(), slant.cos(), 0.0);
        let cut = split(
            &washer,
            &topo::test_support::split_plane(mid, end, tol),
            tol,
        )
        .unwrap_or_else(|e| panic!("the end slanted by {slant}: {e:?}"));
        let slanted = cut.above.body().expect("a slanted washer");
        let whole = volume("the slanted washer", &cut.above).expect("a slanted washer");
        let rim = Point3::new(1.0, 1.0 - slant.tan(), 0.0);
        let label = format!("slanted by {slant}, leant {lean}");
        let by = Vec3::new(lean.cos(), lean.sin(), 0.0);
        let got = split(slanted, &topo::test_support::split_plane(rim, by, tol), tol)
            .unwrap_or_else(|e| panic!("{label}: {e:?}"));
        let parts = [&got.above, &got.below].map(|p| volume(&label, p).expect("two parts"));
        assert!(
            (parts[0] + parts[1] - whole).abs() <= tol.eps().max(1e-7) * 10.0 * whole,
            "{label}: {parts:?} against {whole}"
        );
    }
}

/// **A point of the wall in band of the plane does not stop a cut another
/// point answers.** A 45° countersink drilled at 0.3 rad into a plate 1
/// thick, cut through the vertex its seam has on the plate's face by the
/// plane tangent to the cone there, leant `20ε` over the rim's radius
/// along the seam. The far end of the seam is farther from the edge the
/// cut leaves there than any other point known on the wall, and is a few ε
/// off the plane; the wall across the hole is far off it, and shows the
/// wedge a corner. Both parts stand and their volumes add up.
///
/// Red where the farthest point known on the wall refuses in band.
#[test]
fn a_countersink_drilled_at_a_slant_is_cut_just_off_its_wall() {
    use geom_core::Affine3;
    let tol = Tol::witness();
    let at_rest = |body| sweep::test_support::finished("an operand", body, tol);
    let plate = sweep::test_support::prism_at(
        [(-2.0, 0.0), (2.0, 0.0), (2.0, 1.0), (-2.0, 1.0)]
            .iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
        -2.0,
        4.0,
        tol,
    );
    let drill = sweep::test_support::revolved_about_y(
        [(0.0, -2.0), (0.3, -2.0), (0.3, 0.1), (1.3, 1.1), (0.0, 1.1)]
            .iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
        sweep::Revolution::Full,
        tol,
    );
    let to = Affine3::translation(Vec3::new(0.0, 0.5, 0.0))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 0.3);
    let drill =
        topo::transform_rigid(&at_rest(drill), &geom_core::test_support::rigid(&to, tol)).unwrap();
    let topo::BooleanResult::Body(sunk) =
        topo::subtract(&at_rest(plate), &at_rest(drill), tol).unwrap()
    else {
        panic!("a drilled plate")
    };
    let sunk = sunk.body;
    let whole = topo::test_support::pinned_volume("the drilled plate", &sunk, tol).volume;
    // The cone's ruling in the xy plane on +x, and its normal: 45° off the
    // axis, both turned with the drill.
    let (ruling, out) = ((0.3_f64).sin_cos(), std::f64::consts::FRAC_1_SQRT_2);
    let turned = |x: f64, y: f64| {
        Vec3::new(
            x * ruling.1 - y * ruling.0,
            x * ruling.0 + y * ruling.1,
            0.0,
        )
    };
    let (along, normal) = (turned(out, out), turned(out, -out));
    let apex = to.transform_point(Point3::new(0.0, -0.2, 0.0));
    let rim = apex + along * ((1.0 - apex.y) / along.y);
    let radius = (rim - apex).norm() * out;
    let lean = 20.0 * tol.eps() / radius;
    for s in [1.0, -1.0] {
        let by = (normal * lean.cos() + along * lean.sin()) * s;
        let got = split(&sunk, &topo::test_support::split_plane(rim, by, tol), tol)
            .unwrap_or_else(|e| panic!("normal {s}: {e:?}"));
        let parts = [&got.above, &got.below].map(|p| volume("a part", p).expect("two parts"));
        assert!(
            (parts[0] + parts[1] - whole).abs() <= tol.eps().max(1e-7) * 10.0 * whole,
            "normal {s}: {parts:?} against {whole}"
        );
    }
}
