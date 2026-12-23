//! **SHELL-7 review probes (R2),** plus the consumer's-seat end-to-end
//! exercise. Most rows were written to FALSIFY a claim of that unit and
//! still read that way. `p4` no longer does: its claim (a split on a
//! curved chart leaves its children rowless) was a defect, the defect
//! was closed, and the row was re-baselined onto what the op does now.
//! Nothing here is a gate for SHELL-7; every row states what it
//! measured.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::Curve3;
use geom_core::{Point2, Point3, Vec2, Vec3};
use profile::{Profile, ProfileLoop, SketchPlane, test_support::bulge_loop};
use sweep::{Revolution, RevolveAxis, TubeWindow, revolve, tube_along_arc, tube_along_arc_hollow};
use topo::{Body, EdgeKey};

use super::shell7_common::*;
use sweep::test_support::finished;
use sweep::test_support::tube_frame;

const R: f64 = 2.0;
const SMALL_R: f64 = 0.5;

fn try_revolved(lp: ProfileLoop<f64>, turn: Revolution<f64>) -> Option<Body<f64>> {
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .ok()?;
    Some(
        revolve(
            &profile,
            RevolveAxis {
                origin: Point2::new(0.0, 0.0),
                dir: Vec2::new(0.0, 1.0),
            },
            turn,
            tol(),
        )
        .ok()?
        .body
        .into_body(),
    )
}

// P1 (a line profile beside one meridian cap, reached by a hand split)
// moved into `shell7_seam_corner` as an ordinary row, with the R1 lane's
// identical finding.

// ---------------------------------------------------------------------
// P2 — claim 6: the closed form at a thickness approaching the tube's
// own minor radius. `r − t → 0`; what refuses, and does it name the
// right thing?
// ---------------------------------------------------------------------

#[test]
fn p2_the_torus_at_a_thickness_approaching_its_minor_radius() {
    for t in [0.4, 0.49, 0.499_999, SMALL_R, 0.6] {
        let body = tube_torus(R, SMALL_R);
        match topo::shell(
            &finished("the operand", body.clone(), tol()),
            t,
            tol(),
            geom_core::WorkAllowance::ONE,
        ) {
            Ok(out) => {
                let props = topo::mass_properties(
                    &topo::test_support::finished(
                        "the measured body",
                        topo::Body::clone(&out.body),
                        tol(),
                    ),
                    tol(),
                    topo::test_support::pinned_resolution(tol()),
                )
                .expect("props");
                let want = 2.0 * PI * PI * R * (SMALL_R * SMALL_R - (SMALL_R - t) * (SMALL_R - t));
                eprintln!(
                    "[p2] t = {t}: shells, volume {} (pad {}), closed form {want}, err {:e}",
                    props.enclosure.volume,
                    props.enclosure.volume_pad,
                    (props.enclosure.volume - want).abs()
                );
                assert!(
                    (props.enclosure.volume - want).abs() <= 1e-9 + props.enclosure.volume_pad,
                    "t = {t}: volume off the closed form"
                );
            }
            Err(e) => eprintln!(
                "[p2] t = {t}: refuses — {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            ),
        }
    }
}

// ---------------------------------------------------------------------
// P3 — claim 3: is the meridian seam / latitude seam decide confusable?
// `offset_axial_centre` decides `|radial(centre)|` against the
// band with NO lever. A meridian seam's centre stands at radial R; a
// latitude seam's at 0. Shrink R toward the band and see what happens.
// ---------------------------------------------------------------------

/// A full torus built through the REVOLVE door from two semicircular
/// arcs — the fixture `shell7_seam_corner` uses — at a major radius
/// small enough that `offset_axial_centre`'s unlevered
/// `Margin::of(R)` could read Zero and route a MERIDIAN seam to
/// `latitude_carrier`.
#[test]
fn p3b_a_band_scale_major_radius_through_the_revolve_door() {
    for (major, minor) in [(2.0e-8, 5.0e-9), (2.0e-9, 5.0e-10), (1.0e-10, 2.0e-11)] {
        let a = Point2::new(major + minor, 0.0);
        let b = Point2::new(major - minor, 0.0);
        let lp = bulge_loop(vec![(a, 1.0), (b, 1.0)]);
        let profile = match Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("[p3b] R = {major:e}: the profile refuses — {e:?}");
                continue;
            }
        };
        let built = revolve(
            &profile,
            RevolveAxis {
                origin: Point2::new(0.0, 0.0),
                dir: Vec2::new(0.0, 1.0),
            },
            Revolution::Full,
            tol(),
        );
        let Ok(rev) = built else {
            eprintln!("[p3b] R = {major:e}: the revolve door refuses");
            continue;
        };
        // A torus whose minor radius is a few Kε offers no aimed ray that
        // reads (both its faces' aims land on their shared boundary, the
        // inner equator, each crossing there in band), and its volume's
        // certified enclosure reads its sign (D10, Ev's ruling on the class
        // a body thin in two directions belongs to,
        // `work/flush/the-side-reader-refuses-a-body-thin-in-two-directions-whose-pairs-are-definite.md`):
        // every pose validates at rest.
        let operand = rev.body.clone();
        match topo::shell(&operand, minor * 0.1, tol(), geom_core::WorkAllowance::ONE) {
            Ok(out) => {
                let props = topo::mass_properties(
                    &topo::test_support::finished(
                        "the measured body",
                        topo::Body::clone(&out.body),
                        tol(),
                    ),
                    tol(),
                    topo::test_support::pinned_resolution(tol()),
                );
                eprintln!("[p3b] R = {major:e}: SHELLS — volume {props:?}");
            }
            Err(e) => eprintln!(
                "[p3b] R = {major:e}: refuses — {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            ),
        }
    }
}

#[test]
fn p3_the_seam_decide_at_small_major_radii() {
    for (major, minor) in [
        (2.0, 0.5),
        (0.02, 0.005),
        (2.0e-4, 5.0e-5),
        (2.0e-6, 5.0e-7),
        (2.0e-8, 5.0e-9),
    ] {
        let built = tube_along_arc::<f64>(
            tube_frame(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::unit_y(),
                Vec3::unit_x(),
                tol(),
            ),
            major,
            TubeWindow::Full,
            minor,
            tol(),
        );
        let Ok(rev) = built else {
            eprintln!("[p3] R = {major:e}, r = {minor:e}: the tube door refuses");
            continue;
        };
        let t = minor * 0.1;
        match topo::shell(
            &finished("the operand", rev.body.clone(), tol()),
            t,
            tol(),
            geom_core::WorkAllowance::ONE,
        ) {
            Ok(out) => {
                let props = topo::mass_properties(
                    &topo::test_support::finished(
                        "the measured body",
                        topo::Body::clone(&out.body),
                        tol(),
                    ),
                    tol(),
                    topo::test_support::pinned_resolution(tol()),
                )
                .expect("props");
                let want = 2.0 * PI * PI * major * (minor * minor - (minor - t) * (minor - t));
                eprintln!(
                    "[p3] R = {major:e}, r = {minor:e}: shells, volume {:e} want {want:e} \
                     relerr {:e}",
                    props.enclosure.volume, props.enclosure.volume_pad,
                );
                assert!(
                    (props.enclosure.volume - want).abs() <= 1e-9 + props.enclosure.volume_pad,
                    "R = {major:e}: volume {} off closed form {want}",
                    props.enclosure.volume
                );
            }
            Err(e) => eprintln!(
                "[p3] R = {major:e}, r = {minor:e}: refuses — {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            ),
        }
    }
}

// ---------------------------------------------------------------------
// P4 — claim 7, RE-BASELINED: `Body::split_edge` now carries the
// parent half-edges' pcurve rows across the split (restricted to each
// child's sub-interval and re-certified before any mutation), so a
// hand-split operand stays tier-3 valid with no `mint_pcurves` step.
// The probe's fixtures and readings are the unit's; what moved is the
// verdict on (b), which the claim recorded as a refusal.
// ---------------------------------------------------------------------

#[test]
fn p4_split_edge_carries_its_childrens_pcurves() {
    // (a) The wedge's AXIS edge — the operand of the PR's row 5, which
    // does NOT call `mint_pcurves`.
    let mut w = wedge(1.0, 2.0, PI / 2.0);
    assert_eq!(topo::validate_geometric(&w, tol()), Ok(()), "unsplit wedge");
    let axis_edge: EdgeKey = w
        .edges()
        .find(|(e, _)| match carrier(&w, *e).0 {
            Curve3::Line(geom::Line { origin, dir }) => {
                axial(origin).0 <= 1e-15 && dir.get().dot(Vec3::unit_y()).abs() >= 1.0 - 1e-15
            }
            _ => false,
        })
        .map(|(e, _)| e)
        .expect("the axis edge");
    split_mid(&mut w, axis_edge);
    let after_axis = topo::validate_geometric(&w, tol());
    eprintln!("[p4a] wedge axis edge, tier 3 after split_edge: {after_axis:?}");

    // (b) The drum's cylinder seam — the operand of the PR's row 6.
    let (r, h) = (1.0, 2.0);
    let mut d = revolved(
        bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(r, 0.0), 0.0),
            (Point2::new(r, h), 0.0),
            (Point2::new(0.0, h), 0.0),
        ]),
        Revolution::Full,
    );
    assert_eq!(topo::validate_geometric(&d, tol()), Ok(()), "unsplit drum");
    let seam: EdgeKey = d
        .edges()
        .find(|(e, data)| {
            let f = |he| {
                let face = d
                    .get_loop(d.get_half_edge(he).unwrap().parent_loop)
                    .unwrap()
                    .face;
                d.get_face(face).unwrap().surface
            };
            if f(data.he_plus) != f(data.he_minus) {
                return false;
            }
            match carrier(&d, *e).0 {
                Curve3::Line(geom::Line { origin, dir }) => {
                    axial(origin).0 > 0.5 && dir.get().dot(Vec3::unit_y()).abs() >= 1.0 - 1e-15
                }
                _ => false,
            }
        })
        .map(|(e, _)| e)
        .expect("the drum seam");
    let split = split_mid(&mut d, seam);
    let after_seam = topo::validate_geometric(&d, tol());
    eprintln!("[p4b] drum cylinder seam, tier 3 after split_edge: {after_seam:?}");
    // Nothing but check 11, which names the split vertex: a split seam
    // is construction state until the join takes it back.
    assert_eq!(
        after_seam,
        Err(vec![topo::ValidationError::JoinableVertexAtRest {
            vertex: split
        }]),
        "a split on a CURVED chart carries the parent's rows to both children"
    );
    // And the whole-body pass is idempotent over what the op left: the
    // rows it re-derives are the rows already there.
    let carried: Vec<_> = d
        .pcurves()
        .map(|(he, c)| (he, c.params()))
        .collect::<Vec<_>>();
    topo::mint_pcurves(&mut d, tol()).expect("pcurves mint");
    assert_eq!(
        d.pcurves()
            .map(|(he, c)| (he, c.params()))
            .collect::<Vec<_>>(),
        carried,
        "the op's rows are the mint pass's rows"
    );
    assert_eq!(
        topo::validate_geometric(&d, tol()),
        Err(vec![topo::ValidationError::JoinableVertexAtRest {
            vertex: split
        }])
    );
}

// ---------------------------------------------------------------------
// P5 — claim 1, the arithmetic: what does `image_of`'s foot do to a
// vertex `δ` off its own surface, and can the end-of-solve residual see
// it? Replicated from `Profile::image_of` (a private fn) at the same
// evaluation order.
// ---------------------------------------------------------------------

#[test]
fn p5_the_foot_snaps_a_delta_off_vertex_and_the_concurrence_meter_cannot_see_it() {
    // The moved wall of a drum of radius 1 shelled by t: `ρ = 1 − t`,
    // as `n̂·(ρ, h) = c` with n̂ = (1, 0).
    let (n, c) = ((1.0f64, 0.0f64), 1.0 - 0.05);
    for delta in [0.0, 1e-12, 1e-9, 1e-7] {
        // A vertex δ OFF the old wall (ρ = 1), normal to it.
        let (rho, h) = (1.0 + delta, 1.0);
        let gap = n.0 * rho + n.1 * h - c;
        let foot = (rho - gap * n.0, h - gap * n.1);
        // The true normal move of the surface point it is nearest.
        let normal_move = (1.0 - 0.05, 1.0);
        let err = (foot.0 - normal_move.0).hypot(foot.1 - normal_move.1);
        // `Profile::residual` of the answer against the moved line.
        let residual = n.0 * foot.0 + n.1 * foot.1 - c;
        eprintln!(
            "[p5] delta = {delta:e}: foot = {foot:?}, err vs normal move = {err:e}, \
             concurrence residual = {residual:e}"
        );
        assert!(err <= delta + 1e-15, "the error is not O(delta)");
        assert_eq!(
            residual, 0.0,
            "the foot lands EXACTLY on the moved line, so the \
             `offset_axial_concurrence` meter reads zero whatever delta was"
        );
    }
}

// ---------------------------------------------------------------------
// E2E — the consumer's seat (required by the brief).
// ---------------------------------------------------------------------

#[test]
fn e2e_a_consumer_shells_classifies_measures_and_tessellates_tori() {
    let t = 0.05;
    let w = 0.125;

    // 1. The SOLID torus.
    let solid = tube_torus(R, SMALL_R);
    let shelled = topo::shell(
        &finished("the operand", solid.clone(), tol()),
        t,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the solid torus shells");
    assert_eq!(topo::validate_geometric(&shelled.body, tol()), Ok(()));
    let shelled_at_rest =
        topo::test_support::finished("the measured body", topo::Body::clone(&shelled.body), tol());
    let cls = topo::classify_shells(&shelled_at_rest, tol()).expect("shells classify");
    let roles: Vec<String> = cls.iter().map(|c| format!("{:?}", c.role)).collect();
    let props = topo::mass_properties(
        &shelled_at_rest,
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("props");
    let want = 2.0 * PI * PI * R * (SMALL_R * SMALL_R - (SMALL_R - t) * (SMALL_R - t));
    eprintln!(
        "[e2e] solid torus shelled: {} shells {roles:?}, volume {} want {want} err {:e}",
        shelled.body.shells().count(),
        props.enclosure.volume,
        (props.enclosure.volume - want).abs()
    );
    assert!((props.enclosure.volume - want).abs() <= 1e-9 + props.enclosure.volume_pad);
    let mesh = mesh::tessellate(&shelled.body, 0.01, tol()).expect("the shelled torus meshes");
    eprintln!(
        "[e2e] mesh: {} vertices, {} triangles",
        mesh.positions.len(),
        mesh.patches
            .iter()
            .map(|p| p.triangles.len())
            .sum::<usize>()
    );

    // 2. The HOLLOW torus, shelled.
    let hollow = tube_along_arc_hollow::<f64>(
        tube_frame(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_y(),
            Vec3::unit_x(),
            tol(),
        ),
        R,
        TubeWindow::Full,
        SMALL_R,
        w,
        tol(),
    )
    .expect("the hollow torus builds")
    .body;
    assert_eq!(hollow.solids().count(), 1, "one solid, two shells");
    let hs = topo::shell(
        &finished("the operand", hollow.clone(), tol()),
        t,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the hollow torus shells");
    assert_eq!(topo::validate_geometric(&hs.body, tol()), Ok(()));
    let hp = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(&hs.body), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("props");
    let hwant = 2.0
        * PI
        * PI
        * R
        * ((SMALL_R * SMALL_R - (SMALL_R - t) * (SMALL_R - t))
            + ((SMALL_R - w + t) * (SMALL_R - w + t) - (SMALL_R - w) * (SMALL_R - w)));
    eprintln!(
        "[e2e] hollow torus shelled: {} solids, {} shells, volume {} want {hwant} err {:e}",
        hs.body.solids().count(),
        hs.body.shells().count(),
        hp.enclosure.volume,
        (hp.enclosure.volume - hwant).abs()
    );
    assert!((hp.enclosure.volume - hwant).abs() <= 1e-9 + hp.enclosure.volume_pad);

    // 3. Hollow the hollow one AGAIN — SHELL-5's semantics from a
    // consumer's seat.
    match topo::shell(
        &finished("the operand", hs.body.clone(), tol()),
        0.01,
        tol(),
        geom_core::WorkAllowance::ONE,
    ) {
        Ok(_) => eprintln!("[e2e] the twice-shelled hollow torus shells again"),
        Err(e) => eprintln!(
            "[e2e] shelling the shelled hollow torus refuses — {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
    }

    // 4. `shell_open` on a torus: no planar face to designate. The
    //    only faces are the two torus half-walls.
    let faces: Vec<topo::FaceKey> = solid.faces().map(|(k, _)| k).collect();
    eprintln!(
        "[e2e] the solid torus offers {} faces to designate",
        faces.len()
    );
    let any = *faces.first().expect("a face");
    match topo::shell_open(
        &finished("the operand", solid.clone(), tol()),
        t,
        &[any],
        tol(),
        geom_core::WorkAllowance::ONE,
    ) {
        Ok(out) => eprintln!(
            "[e2e] shell_open on a torus face: {} shells, {} rims",
            out.body.shells().count(),
            out.naming.rims.len()
        ),
        Err(e) => eprintln!(
            "[e2e] shell_open on a torus face refuses — {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
    }
}

// ---------------------------------------------------------------------
// P6 — claim 5 shape: an independent differential over a corpus the
// lane's dump did not choose, printed as `[r2dump]` rows for a
// merge-base comparison.
// ---------------------------------------------------------------------

fn dump(what: &str, body: &Body<f64>) {
    let mut vs: Vec<String> = body
        .vertices()
        .map(|(k, _)| {
            let p = point(body, k);
            format!("v {:.17e} {:.17e} {:.17e}", p.x, p.y, p.z)
        })
        .collect();
    vs.sort();
    let mut es: Vec<String> = body
        .edges()
        .map(|(e, _)| {
            let (c, (t0, t1)) = carrier(body, e);
            format!("e {c:?} {t0:.17e} {t1:.17e}")
        })
        .collect();
    es.sort();
    let props = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(body), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    );
    println!(
        "[r2dump] {what} | V {} E {} F {} S {} | vol {:?}",
        body.vertices().count(),
        body.edges().count(),
        body.faces().count(),
        body.shells().count(),
        props.map(|p| format!("{:.17e}", p.enclosure.volume))
    );
    for row in vs.into_iter().chain(es) {
        println!("[r2dump] {what} | {row}");
    }
}

#[test]
fn p6_an_independent_corpus_differential() {
    // sf2b's frustums and drums, shelled.
    for (r0, r1, h) in [(1.0, 0.5, 2.0), (1.0, 0.25, 1.0), (0.75, 0.75, 1.5)] {
        let body = revolved(
            bulge_loop(vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(r0, 0.0), 0.0),
                (Point2::new(r1, h), 0.0),
                (Point2::new(0.0, h), 0.0),
            ]),
            Revolution::Full,
        );
        dump(&format!("frustum {r0}/{r1}/{h}, operand"), &body);
        match topo::shell(
            &finished("the operand", body.clone(), tol()),
            0.05,
            tol(),
            geom_core::WorkAllowance::ONE,
        ) {
            Ok(out) => dump(&format!("frustum {r0}/{r1}/{h}, shelled"), &out.body),
            Err(e) => println!(
                "[r2dump] frustum {r0}/{r1}/{h}, shelled | refuses {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            ),
        }
    }
    // Partial wedges at several turns.
    for turn in [PI / 2.0, PI, 1.75 * PI] {
        let body = wedge(1.0, 2.0, turn);
        dump(&format!("wedge {turn:.3}, operand"), &body);
        match topo::shell(
            &finished("the operand", body.clone(), tol()),
            0.05,
            tol(),
            geom_core::WorkAllowance::ONE,
        ) {
            Ok(out) => dump(&format!("wedge {turn:.3}, shelled"), &out.body),
            Err(e) => println!(
                "[r2dump] wedge {turn:.3}, shelled | refuses {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            ),
        }
    }
    // Sphere-zone vases: the wall is an arc whose circle is centred ON
    // the axis, so the wall surface is a sphere.
    for bulge in [0.5f64, -0.5] {
        let Some(vase) = try_revolved(
            bulge_loop(vec![
                (Point2::new(0.0, -0.8), 0.0),
                (Point2::new(0.6, -0.8), bulge),
                (Point2::new(0.6, 0.8), 0.0),
                (Point2::new(0.0, 0.8), 0.0),
            ]),
            Revolution::Full,
        ) else {
            println!("[r2dump] vase {bulge} | the revolve door refuses");
            continue;
        };
        dump(&format!("vase {bulge}, operand"), &vase);
        match topo::shell(
            &finished("the operand", vase.clone(), tol()),
            0.05,
            tol(),
            geom_core::WorkAllowance::ONE,
        ) {
            Ok(out) => dump(&format!("vase {bulge}, shelled"), &out.body),
            Err(e) => println!(
                "[r2dump] vase {bulge}, shelled | refuses {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            ),
        }
    }
    // The klein elbow: a quarter tube.
    let elbow = tube_along_arc::<f64>(
        tube_frame(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_y(),
            Vec3::unit_x(),
            tol(),
        ),
        R,
        TubeWindow::Arc {
            t0: 0.0,
            t1: PI / 2.0,
        },
        SMALL_R,
        tol(),
    )
    .expect("the elbow builds")
    .body;
    dump("elbow, operand", &elbow);
    match topo::shell(
        &finished("the operand", elbow.clone(), tol()),
        0.05,
        tol(),
        geom_core::WorkAllowance::ONE,
    ) {
        Ok(out) => dump("elbow, shelled", &out.body),
        Err(e) => println!(
            "[r2dump] elbow, shelled | refuses {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
    }
    // The hollow torus of SHELL-5, and the solid one.
    let hollow = tube_along_arc_hollow::<f64>(
        tube_frame(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_y(),
            Vec3::unit_x(),
            tol(),
        ),
        R,
        TubeWindow::Full,
        SMALL_R,
        0.125,
        tol(),
    )
    .expect("hollow torus")
    .body;
    dump("hollow torus, operand", &hollow);
    match topo::shell(
        &finished("the operand", hollow.clone(), tol()),
        0.05,
        tol(),
        geom_core::WorkAllowance::ONE,
    ) {
        Ok(out) => dump("hollow torus, shelled", &out.body),
        Err(e) => println!(
            "[r2dump] hollow torus, shelled | refuses {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
    }
}

/// **The edge-meeting ray's probe** of `p3b`'s tori: what each aimed ray
/// of the side reader reads before the volume
/// (`work/flush/a-ray-meets-an-edge-in-band-as-half-a-crossing-for-each-face.md`).
/// Evidence, not a pin: run with `--run-ignored only --no-capture` at
/// `CAD_TOLERANCE_EPS=1e-12`.
#[test]
#[ignore = "probe: run by hand"]
fn p3b_probe_the_tori_aimed_rays() {
    for (major, minor) in [(2.0e-8, 5.0e-9), (2.0e-9, 5.0e-10), (1.0e-10, 2.0e-11)] {
        let a = Point2::new(major + minor, 0.0);
        let b = Point2::new(major - minor, 0.0);
        let lp = bulge_loop(vec![(a, 1.0), (b, 1.0)]);
        let Ok(profile) = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()) else {
            eprintln!("EMR torus R={major:e}: the profile refuses");
            continue;
        };
        let axis = RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        };
        let Ok(rev) = revolve(&profile, axis, Revolution::Full, tol()) else {
            eprintln!("EMR torus R={major:e}: the revolve door refuses");
            continue;
        };
        for body in [
            rev.body.clone().into_body(),
            rev.body.revert().expect("the torus reverts"),
        ] {
            for r in topo::test_support::aimed_rays(
                &body,
                geom_core::Band::linear(tol()).expect("the run's band"),
            ) {
                eprintln!(
                    "EMR torus eps={:e} R={major:e}: {}",
                    tol().eps(),
                    r.chars().take(700).collect::<String>()
                );
            }
        }
    }
}
