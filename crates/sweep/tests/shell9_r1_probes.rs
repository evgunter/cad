//! **SHELL-9 R1 probes** — the review lane's rows for PR #2223 (the
//! closing pcurve mint in `shell` / `shell_open`).
//!
//! 1. A row dump over a corpus of the reviewer's choosing (the sf2b
//!    frustums and vase, SHELL-8's box beside a vessel, `verbs_shell`'s
//!    hollow operands opened, the tube torus),
//!    printed as `[r1rows]` lines for a base/head diff — panic-free, so
//!    the same file runs at the merge base where some bodies refuse.
//! 2. The end-to-end exercise from a consumer's seat.
//! 3. The drum's cause by execution (`validate_geometric` of the
//!    reverted cavity alone) and the sphere's closed forms re-derived.
//! 4. A hunt for a body that reaches `ShellError::Pcurve`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]

use core::f64::consts::PI;

use geom_core::{Point2, Tol, Vec2, Vec3};
use profile::{Profile, ProfileLoop, SketchPlane, test_support::bulge_loop};
use sweep::test_support::block;
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{Body, FaceKey, ShellError, ShellRole};

use super::common::bulge;
use super::common::latitude_seam::{but_check_12, collinear_cap_drum, door_cavity, split_cavity};
use super::common::shell_operands::{hollow_box, two_void_box, vessel};
use super::shell7_common::{point, polyline, tol, tube_torus, tube_torus_hollow};
use super::shell8_common::{beside, cap, outer_and_void_of};
use sweep::test_support::finished;

fn revolved(lp: ProfileLoop<f64>) -> Body<f64> {
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .expect("the meridian validates");
    revolve(
        &profile,
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        Revolution::Full,
        tol(),
    )
    .expect("the meridian revolves")
    .body
    .into_body()
}

/// `sf2b_axial`'s sphere-zone vase: a belly on a sphere centred on the
/// axis at `(0, h/2)`, between two caps normal to it.
fn sphere_zone_vase(r: f64, h: f64) -> Body<f64> {
    let c = Point2::new(0.0, h / 2.0);
    revolved(bulge_loop(vec![
        (Point2::new(0.0, 0.0), 0.0),
        (
            Point2::new(r, 0.0),
            bulge(Point2::new(r, 0.0), Point2::new(r, h), c),
        ),
        (Point2::new(r, h), 0.0),
        (Point2::new(0.0, h), 0.0),
    ]))
}

/// `sf2b_axial`'s cone frustum.
fn cone_frustum(r0: f64, r1: f64, h: f64) -> Body<f64> {
    polyline(
        &[(0.0, 0.0), (r0, 0.0), (r1, h), (0.0, h)],
        Revolution::Full,
    )
}

/// The unit ball centred at the origin, poles on `y`.
fn unit_ball() -> Body<f64> {
    sweep::test_support::ball_poled_y(1.0, Vec3::new(0.0, 0.0, 0.0), Tol::witness())
}

/// A torus of major `big` and minor `small` authored as `n` cocircular
/// arcs — same-surface latitude seams on a torus.
fn n_arc_torus(big: f64, small: f64, n: usize) -> Body<f64> {
    let c = Point2::new(big, 0.0);
    let pts: Vec<Point2<f64>> = (0..n)
        .map(|i| {
            let a = 2.0 * PI * i as f64 / n as f64 + 0.3;
            Point2::new(big + small * a.cos(), small * a.sin())
        })
        .collect();
    let verts: Vec<(Point2<f64>, f64)> = (0..n)
        .map(|i| (pts[i], bulge(pts[i], pts[(i + 1) % n], c)))
        .collect();
    revolved(bulge_loop(verts))
}

/// The planar faces whose plane is normal to `y` at height `y`.
fn cap_at_y(body: &Body<f64>, y: f64) -> Vec<FaceKey> {
    body.faces()
        .filter(|(fk, _)| {
            matches!(
                body.face_surface(*fk),
                Ok(geom::Surface::Plane { frame, .. })
                    if (frame.origin().y - y).abs() < 1e-9 && frame.axis().x.abs() < 1e-9 && frame.axis().z.abs() < 1e-9
            )
        })
        .map(|(k, _)| k)
        .collect()
}

/// One line per stored row: half-edge, face, the face's surface kind,
/// the parameter window and the image — `{:?}` is shortest round-trip,
/// so equal text is equal bits.
/// NOT `common::pcurve_rows::print_rows`: its own `[r1rows]` tag and a
/// surface-kind column this suite's diff reads.
fn dump_rows(label: &str, body: &Body<f64>) {
    let mut n = 0;
    for (he, cache) in body.pcurves() {
        n += 1;
        let face = body.face_of_half_edge(he).unwrap();
        let kind = body
            .face_surface(face)
            .map(|s| {
                format!("{s:?}")
                    .split(['{', ' '])
                    .next()
                    .unwrap_or("?")
                    .to_owned()
            })
            .unwrap_or_default();
        println!(
            "[r1rows] {label}: he {he:?} face {face:?} {kind} params {:?} pcurve {:?}",
            cache.params(),
            cache.pcurve()
        );
    }
    let t3 = topo::validate_geometric(body, tol());
    println!(
        "[r1rows] {label}: {n} rows, tier3 {}",
        if t3.is_ok() { "Ok" } else { "Err" }
    );
}

fn dump_shelled(label: &str, body: &Body<f64>, t: f64, open: &[FaceKey]) -> Option<Body<f64>> {
    match topo::shell_open(
        &finished("the operand", body.clone(), tol()),
        t,
        open,
        tol(),
        geom_core::WorkAllowance::ONE,
    ) {
        Ok(s) => {
            dump_rows(label, &s.body);
            Some(s.body.into_body())
        }
        Err(e) => {
            println!(
                "[r1rows] {label}: Err {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            );
            None
        }
    }
}

/// **Row dump, the reviewer's corpus.** Run with `--nocapture`, grep
/// `[r1rows]`, sort, diff across trees.
#[test]
fn r1_rows_corpus() {
    let t = 1.0 / 128.0;
    // sf2b's bodies.
    let vase = sphere_zone_vase(1.0, 2.0);
    dump_rows("operand vase", &vase);
    dump_shelled("vase sealed", &vase, t, &[]);
    dump_shelled("vase opened top", &vase, t, &cap_at_y(&vase, 2.0));
    dump_shelled(
        "vase opened both",
        &vase,
        t,
        &[cap_at_y(&vase, 2.0), cap_at_y(&vase, 0.0)].concat(),
    );
    let frustum = cone_frustum(1.0, 0.6, 2.0);
    dump_shelled("frustum sealed", &frustum, t, &[]);
    dump_shelled("frustum opened wide", &frustum, t, &cap_at_y(&frustum, 0.0));
    dump_shelled(
        "frustum opened narrow",
        &frustum,
        t,
        &cap_at_y(&frustum, 2.0),
    );
    // SHELL-8's multi-solid bodies.
    let pair = beside(
        &block(2.0, 3.0, 4.0, Tol::witness()),
        &vessel(1.0, 2.0),
        10.0,
    );
    dump_shelled("box beside vessel sealed", &pair, 0.1, &[]);
    let hollow_vessel = topo::shell(
        &finished("the operand", vessel(1.0, 2.0), tol()),
        0.1,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("hollows")
    .body;
    let pair_h = beside(&block(2.0, 3.0, 4.0, Tol::witness()), &hollow_vessel, 10.0);
    dump_rows("operand box beside hollow vessel", &pair_h);
    let vessel_solid = pair_h
        .solids()
        .find(|(_, s)| s.shells.len() == 2)
        .map(|(k, _)| k)
        .expect("the hollow solid");
    let (_, void) = outer_and_void_of(&pair_h, vessel_solid);
    let ceiling = cap(&pair_h, void, Vec3::new(0.0, 1.0, 0.0), 1.9);
    dump_shelled("box beside hollow vessel sealed", &pair_h, 0.02, &[]);
    dump_shelled(
        "box beside hollow vessel opened void ceiling",
        &pair_h,
        0.02,
        &ceiling,
    );
    // verbs_shell's hollow operands.
    let hb = hollow_box();
    dump_shelled("hollow box sealed", &hb, 0.05, &[]);
    let (two, gap_t) = two_void_box();
    dump_shelled("two-void box sealed", &two, gap_t / 2.0 * 0.75, &[]);
    // The torus family.
    dump_shelled("tube torus sealed", &tube_torus(2.0, 0.5), 0.05, &[]);
    dump_shelled(
        "tube torus hollow sealed",
        &tube_torus_hollow(2.0, 0.5, 0.2),
        0.05,
        &[],
    );
    dump_shelled(
        "three-arc torus sealed",
        &n_arc_torus(2.0, 0.5, 3),
        0.05,
        &[],
    );
    // A vase whose belly is two cocircular arcs.
    let c = Point2::new(0.0, 1.0);
    let m = Point2::new(2.0f64.sqrt(), 1.0);
    let two_arc_vase = revolved(bulge_loop(vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), bulge(Point2::new(1.0, 0.0), m, c)),
        (m, bulge(m, Point2::new(1.0, 2.0), c)),
        (Point2::new(1.0, 2.0), 0.0),
        (Point2::new(0.0, 2.0), 0.0),
    ]));
    dump_shelled("two-arc vase sealed", &two_arc_vase, t, &[]);
    dump_shelled(
        "two-arc vase opened top",
        &two_arc_vase,
        t,
        &cap_at_y(&two_arc_vase, 2.0),
    );
}

// ---------------------------------------------------------------------
// The end-to-end exercise
// ---------------------------------------------------------------------

/// Sphere zone of radius `rho` centred at height `c`, between `a` and `b`.
fn zone(rho: f64, c: f64, a: f64, b: f64) -> f64 {
    PI * (rho * rho * (b - a) - ((b - c).powi(3) - (a - c).powi(3)) / 3.0)
}

fn check_result(what: &str, body: &topo::AtRestBody<f64>, want: f64, tol_abs: f64) {
    assert_eq!(
        topo::validate_geometric(body, tol()),
        Ok(()),
        "{what}: tier 3"
    );
    let body_at_rest =
        topo::test_support::finished("the measured body", topo::Body::clone(body), tol());
    let roles = topo::classify_shells(&body_at_rest, tol()).expect("classifies");
    let outers = roles.iter().filter(|c| c.role == ShellRole::Outer).count();
    let voids = roles.iter().filter(|c| c.role == ShellRole::Void).count();
    let props = topo::mass_properties(
        &body_at_rest,
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("props");
    let rows = body.pcurves().count();
    println!(
        "[r1e2e] {what}: solids {} shells {} (outer {outers}, void {voids}) faces {} rows {rows} volume {} pad {} want {want} diff {:e}",
        body.solids().count(),
        body.shells().count(),
        body.faces().count(),
        props.enclosure.volume,
        props.enclosure.volume_pad,
        props.enclosure.volume - want
    );
    assert!(
        (props.enclosure.volume - want).abs() <= tol_abs + props.enclosure.volume_pad,
        "{what}: volume {} vs {want}",
        props.enclosure.volume
    );
    let mesh = mesh::tessellate(body, 1e-3, tol()).expect("tessellates");
    mesh::validate::check_mesh(&mesh).expect("watertight");
}

/// **From the consumer's seat**: the pole-touching ball hollowed; the
/// sphere-zone vase hollowed then opened at its cap; SHELL-8's box
/// beside a (hollow) vessel, opened on the vessel's void ceiling.
#[test]
fn r1_end_to_end() {
    // 1. The pole-touching ball: one wall in one band, no seam ring.
    let (r, t): (f64, f64) = (1.0, 0.05);
    let sphere = unit_ball();
    let out = topo::shell(
        &finished("the operand", sphere.clone(), tol()),
        t,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the ball shells");
    let want = 4.0 / 3.0 * PI * (r.powi(3) - (r - t).powi(3));
    check_result("ball", &out.body, want, 1e-12);
    // Every inner vertex — the two poles — is concentric at r − t.
    for &(new, old) in &out.naming.inner_vertices {
        let p = point(&out.body, new);
        let n = (p.x * p.x + p.y * p.y + p.z * p.z).sqrt();
        assert!(
            (n - (r - t)).abs() <= 1e-15,
            "{old:?} -> {new:?} at radius {n}"
        );
    }
    assert_eq!(out.naming.inner_vertices.len(), sphere.vertices().count());
    let cavity = 4.0 / 3.0 * PI * (r - t).powi(3);
    println!(
        "[r1e2e] closed forms: cavity {cavity} (spec 3.591364001828733), thin solid {want} (spec 0.5974262029576595)"
    );
    assert!(
        (cavity - 3.591_364_001_828_733).abs() < 1e-14,
        "closed form re-derived: {cavity}"
    );
    assert!((want - 0.597_426_202_957_659_5).abs() < 1e-15);

    // 2. The sphere-zone vase, hollowed then opened at its top cap.
    let (rv, h, tv) = (1.0, 2.0, 1.0 / 128.0);
    let vase = sphere_zone_vase(rv, h);
    let big = (rv * rv + (h / 2.0) * (h / 2.0)).sqrt();
    let outer = zone(big, h / 2.0, 0.0, h);
    let sealed = topo::shell(
        &finished("the operand", vase.clone(), tol()),
        tv,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the vase hollows");
    check_result(
        "vase sealed",
        &sealed.body,
        outer - zone(big - tv, h / 2.0, tv, h - tv),
        1e-11,
    );
    let opened = topo::shell_open(
        &finished("the operand", vase.clone(), tol()),
        tv,
        &cap_at_y(&vase, h),
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the vase opens");
    check_result(
        "vase opened top",
        &opened.body,
        // The wall ends on the cone of the sphere's radii through its mouth,
        // which cuts the cavity off lower down, along a cone of its own.
        {
            let slope = (h / 2.0) / big;
            let (top, inner) = (h / 2.0 + (big - tv) * slope, (big - tv) * rv / big);
            let frustum = PI / 3.0 * (h - top) * (rv * rv + rv * inner + inner * inner);
            outer - zone(big - tv, h / 2.0, tv, top) - frustum
        },
        1e-11,
    );
    assert_eq!(opened.naming.rims.len(), 1);

    // 3. SHELL-8: a box beside a hollow vessel, opened on the void ceiling.
    let hv = topo::shell(
        &finished("the operand", vessel(1.0, 2.0), tol()),
        0.1,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the vessel hollows")
    .body;
    let pair = beside(&block(2.0, 3.0, 4.0, Tol::witness()), &hv, 10.0);
    let vessel_solid = pair
        .solids()
        .find(|(_, s)| s.shells.len() == 2)
        .map(|(k, _)| k)
        .expect("the hollow solid");
    let (_, void) = outer_and_void_of(&pair, vessel_solid);
    let ceiling = cap(&pair, void, Vec3::new(0.0, 1.0, 0.0), 1.9);
    let t8 = 0.02;
    let out8 = topo::shell_open(
        &finished("the operand", pair.clone(), tol()),
        t8,
        &ceiling,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("opens on the void ceiling");
    let cyl = |rr: f64, hh: f64| PI * rr * rr * hh;
    let box_wall = 2.0 * 3.0 * 4.0 - (2.0 - 2.0 * t8) * (3.0 - 2.0 * t8) * (4.0 - 2.0 * t8);
    let outer_wall = cyl(1.0, 2.0) - cyl(1.0 - t8, 2.0 - 2.0 * t8);
    // The void: r 0.9, y in [0.1, 1.9]; its twin dilated by t8 (r 0.92,
    // y in [0.08, 1.92]) with the ceiling lifted back onto the mouth at
    // 1.9, minus the void itself.
    let inner_wall = cyl(0.9 + t8, 1.9 - (0.1 - t8)) - cyl(0.9, 1.8);
    check_result(
        "box beside hollow vessel, opened void ceiling",
        &out8.body,
        box_wall + outer_wall + inner_wall,
        1e-10,
    );
    assert_eq!(out8.body.solids().count(), 3);
    assert_eq!(out8.naming.rims.len(), 1);
}

// ---------------------------------------------------------------------
// Claim 3: the drum's cause by execution; claim 4: hunting the arm
// ---------------------------------------------------------------------

/// **The drum**: the reverted cavity alone, through `validate_geometric`,
/// beside check 12's split cap (the drum is construction state, and so
/// is its cavity: `split_cavity`). No `shell` step: `shell` takes a
/// finished operand, and a cap in three faces of one plane is not one.
#[test]
fn r1_drum_reverted_cavity_alone() {
    let drum = collinear_cap_drum();
    let cavity = split_cavity(&drum, 0.05);
    let reverted = cavity.revert().unwrap();
    let v = topo::validate_geometric(&reverted, tol());
    println!("[r1drum] reverted cavity alone: {v:?}");
    assert_eq!(
        but_check_12(&reverted, v),
        [topo::ValidationError::NegativeVolume {
            solid: reverted.solids().next().expect("one solid").0
        }],
        "the reversal mirrors the cap plane's images: beside the split cap, only the \
         complement's volume fails"
    );
    // The ball's reverted cavity fails the same way, and only that way.
    let cavity = door_cavity(&unit_ball(), 0.05);
    let reverted = cavity.revert().unwrap();
    assert_eq!(
        topo::validate_geometric(&reverted, tol()),
        Err(vec![topo::ValidationError::NegativeVolume {
            solid: reverted.solids().next().expect("one solid").0
        }]),
        "the ball's reversed cavity: only the complement's volume fails"
    );
}

/// **Hunting `ShellError::Pcurve`**: bodies every earlier gate takes.
#[test]
fn r1_hunt_the_pcurve_arm() {
    let cases: Vec<(&str, Body<f64>, f64)> = vec![
        ("three-arc torus", n_arc_torus(2.0, 0.5, 3), 0.05),
        ("five-arc torus", n_arc_torus(2.0, 0.5, 5), 0.05),
    ];
    for (name, body, t) in cases {
        let v = topo::validate_geometric(&body, tol());
        let out = topo::shell(
            &finished("the operand", body.clone(), tol()),
            t,
            tol(),
            geom_core::WorkAllowance::ONE,
        );
        match &out {
            Ok(s) => println!(
                "[r1hunt] {name}: operand tier3 {} -> shells, rows {}, tier3 {:?}",
                v.is_ok(),
                s.body.pcurves().count(),
                topo::validate_geometric(&s.body, tol()).is_ok()
            ),
            Err(e) => println!(
                "[r1hunt] {name}: operand tier3 {} -> Err {e_at}",
                v.is_ok(),
                e_at = e.render(geom_brep::recourse::Reading::Build)
            ),
        }
        assert!(
            !matches!(
                &out,
                Err(ShellError::NotValid { findings })
                    if findings
                        .as_slice()
                        .iter()
                        .any(|f| matches!(f, topo::ValidationError::Pcurve { .. }))
            ),
            "{name}: the arm is reached"
        );
    }
}
