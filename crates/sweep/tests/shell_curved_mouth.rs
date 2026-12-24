//! **`shell_open` through a curved designated face.**
//!
//! The opened face is no wall, so nothing about its surface is left in the
//! result: the walls beside it end square along the edges they had with it,
//! whatever it was and however its chart was cut into faces. Each built row
//! is checked against its closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::census::{genus_of, rings_of};
use crate::common::shell_operands::{
    capped_vessel, cone_tipped_vessel, d_section, dome_sector, domed_vessel, funnel_vessel,
    hollow_capped_vessel, nearly_domed_vessel, vessel,
};
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled, finished};
use topo::construction::Construct;
use topo::{Body, FaceKey, ShellError};

/// Every face of `body` on a surface of `kind`.
fn faces_on(body: &Body<f64>, kind: geom::SurfaceKind) -> Vec<FaceKey> {
    body.faces()
        .filter(|(fk, _)| body.face_surface(*fk).map(geom::Surface::kind) == Ok(kind))
        .map(|(k, _)| k)
        .collect()
}

fn open(
    body: &Body<f64>,
    faces: &[FaceKey],
    t: f64,
) -> Result<topo::Shelled<f64>, ShellError<f64>> {
    let tol = Tol::witness();
    topo::shell_open(&finished("the operand", body.clone(), tol), t, faces, tol)
}

/// The volume of a spherical cap of height `h` on a sphere of radius `rho`.
fn cap_volume(rho: f64, h: f64) -> f64 {
    PI * h * h * (3.0 * rho - h) / 3.0
}

/// **A spherical cap opens to a flat rim.** The cap goes, its seam and its
/// pole with it, and the upright wall under it ends square at its own top.
#[test]
fn a_spherical_cap_opens_to_a_flat_rim() {
    let (r, h) = (0.5, 0.6);
    let (body, _, _) = capped_vessel(r, h, 60.0);
    let cap = faces_on(&body, geom::SurfaceKind::Sphere);
    assert_eq!(cap.len(), 1, "the revolve wears the cap as one face");
    opens_to_a_flat_rim(&body, &cap, (r, h), 0.05);
}

/// **How the opened face is cut up does not show**: the same cap split
/// along its meridian at `u = π` ([`split_cap`]), two faces whose seams meet
/// at the pole, opens to the same rim.
#[test]
fn a_cap_of_two_branches_opens_to_the_same_rim() {
    let (r, h) = (0.5, 0.6);
    let (body, cap) = split_cap(r, h, 60.0);
    assert_eq!(cap.len(), 2, "the cap is split in two");
    opens_to_a_flat_rim(&body, &cap, (r, h), 0.05);
}

/// `body`, a vessel with an upright wall of radius `r` that ends at height
/// `h` under a cap of the faces `cap`, opened there at `t`: a cup whose rim
/// is the flat ring at `h` between the wall's circle and the cavity's.
fn opens_to_a_flat_rim(body: &Body<f64>, cap: &[FaceKey], (r, h): (f64, f64), t: f64) {
    opens_to_a_flat_rim_at(body, cap, (r, h), h, t);
}

/// [`opens_to_a_flat_rim`] of a wall `h` long whose mouth is at height
/// `mouth`.
fn opens_to_a_flat_rim_at(
    body: &Body<f64>,
    cap: &[FaceKey],
    (r, h): (f64, f64),
    mouth: f64,
    t: f64,
) {
    let tol = Tol::witness();
    let shelled = open(body, cap, t).expect("the cap opens");
    let cup = topo::test_support::finished("cup", topo::Body::clone(&shelled.body), tol);

    assert_eq!(topo::validate_geometric(&cup, tol), Ok(()), "tier 3");
    assert_eq!(cup.shells().count(), 1, "the rim fuses the cavity in");
    assert_eq!((rings_of(&cup), genus_of(&cup)), (1, 0), "one flat ring");
    assert!(
        faces_on(&cup, geom::SurfaceKind::Sphere).is_empty(),
        "nothing of the opened cap is left"
    );
    let [end] = &shelled.naming.rims[0].ends[..] else {
        panic!("one end: {:?}", shelled.naming.rims[0].ends)
    };
    match cup.face_surface(end.face) {
        Ok(geom::Surface::Plane { frame }) => {
            assert!(
                (frame.origin().y - mouth).abs() < 1e-12,
                "at the wall's end"
            );
        }
        other => panic!("a flat rim, got {other:?}"),
    }
    if let Some(pole) = body
        .vertex_points()
        .find(|(_, p)| p.x.abs() < 1e-12 && p.z.abs() < 1e-12)
        .map(|(k, _)| k)
    {
        assert!(cup.get_vertex(pole).is_none(), "the pole dies");
        assert!(shelled.naming.dead.vertices.contains(&pole));
    }

    let want = PI * (r * r * h - (r - t) * (r - t) * (h - t));
    let props = topo::mass_properties(&cup, tol, topo::test_support::pinned_resolution(tol))
        .expect("the cup's props");
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-12 + props.enclosure.volume_pad,
        "cup volume: got {} (pad {}), want {want}",
        props.enclosure.volume,
        props.enclosure.volume_pad,
    );
    for delta in [1e-2, 1e-3] {
        mesh::tessellate(&cup, delta, tol)
            .unwrap_or_else(|e| panic!("the cup must triangulate at delta = {delta}, got {e:?}"));
    }
}

/// `capped_vessel(r, h, deg)` with its cap SPLIT along the meridian at
/// `u = π` into two faces whose seams meet at the pole: the body and those
/// two faces. Built through the public Euler doors, then minted.
fn split_cap(r: f64, h: f64, deg: f64) -> (Body<f64>, Vec<FaceKey>) {
    let tol = Tol::witness();
    let (mut body, _, _) = capped_vessel(r, h, deg);
    let [cap] = faces_on(&body, geom::SurfaceKind::Sphere)[..] else {
        panic!("the revolve wears the cap as one face")
    };
    let surface = body.get_face(cap).unwrap().surface;
    let p = |b: &Body<f64>, v: topo::VertexKey| b.vertex_points().find(|(k, _)| *k == v).unwrap().1;
    let cap_cycle = |b: &Body<f64>| {
        let lk = b.get_face(cap).unwrap().outer;
        let topo::LoopBoundary::Cycle { first } = b.get_loop(lk).unwrap().boundary else {
            panic!("a cycle")
        };
        b.loop_cycle(first).unwrap()
    };
    let leaving = |b: &Body<f64>, v: topo::VertexKey| {
        cap_cycle(b)
            .into_iter()
            .find(|&he| b.get_half_edge(he).unwrap().start == v)
            .unwrap()
    };
    let edges: Vec<_> = cap_cycle(&body)
        .into_iter()
        .map(|he| body.get_half_edge(he).unwrap().edge)
        .collect();
    let twice = |e: &topo::EdgeKey| edges.iter().filter(|x| *x == e).count() == 2;
    let seam = *edges.iter().find(|e| twice(e)).expect("the cap's seam");
    let rim = *edges
        .iter()
        .find(|e| !twice(e))
        .expect("the cap's boundary");
    let (seam_start, pole) = body.edge_vertices(seam).unwrap();
    let (foot, pole) = if p(&body, pole).y > p(&body, seam_start).y {
        (seam_start, pole)
    } else {
        (pole, seam_start)
    };
    // The boundary's point a half turn from the seam's foot.
    let opposite = {
        let f = p(&body, foot);
        geom_core::Point3::new(-f.x, f.y, -f.z)
    };
    let rim_curve = body.get_edge(rim).unwrap().curve;
    let circle = body.get_curve_geom(rim_curve).unwrap().certified().unwrap();
    let (t0, t1) = circle.params();
    let at = circle
        .carrier()
        .param_near(opposite, 0.5 * (t0 + t1))
        .unwrap();
    let mid = body.split_edge(rim, at, tol).unwrap().vertex;
    let seam_curve = body.get_edge(seam).unwrap().curve;
    let seam_geom = body
        .get_curve_geom(seam_curve)
        .unwrap()
        .certified()
        .unwrap();
    let (s0, s1) = seam_geom.params();
    let carrier = seam_geom.carrier().clone();
    // The seam's half turn about the y axis: the other meridian of the
    // two-lune form this row builds by hand. Spelled here because no door
    // mints that pair any more (a pole is reached by one wrap edge), so
    // the kernel keeps no helper for it.
    let turn = |w: geom_core::Vec3<f64>| geom_core::Vec3::new(-w.x, w.y, -w.z);
    let geom::Curve3::Circle(c) = carrier else {
        panic!("the seam is a meridian circle: {carrier:?}")
    };
    let o = c.frame().origin();
    let turned = geom::Curve3::circle(
        geom_core::Point3::new(-o.x, o.y, -o.z),
        turn(c.frame().axis()),
        c.radius_size(),
        turn(c.frame().u_ref()),
    );
    // The turned meridian runs from the opposite point to the pole as the
    // seam runs from its foot to the pole, or both the other way.
    let seam_plus = body.get_edge(seam).unwrap().he_plus;
    let (he1, he2) = if body.get_half_edge(seam_plus).unwrap().start == foot {
        (leaving(&body, mid), leaving(&body, pole))
    } else {
        (leaving(&body, pole), leaving(&body, mid))
    };
    let chart = |carrier: geom::Curve3<f64>| geom_brep::EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::chart(surface),
        carrier,
        param_start: s0,
        param_end: s1,
    };
    body.mef(
        topo::construction::MefSite::Chords { he1, he2 },
        chart(turned),
        topo::construction::FaceSurface::Inherit,
        tol,
    )
    .unwrap();
    // The seam now parts two faces, so it is no longer a wrap edge.
    body.set_edge_curve(seam, chart(carrier), tol).unwrap();
    topo::mint_pcurves(&mut body, tol).unwrap();
    let cap = faces_on(&body, geom::SurfaceKind::Sphere);
    (body, cap)
}

/// **A void's cap opens to a flat rim too.** The hollow capped vessel's
/// void is the vessel eroded by `0.2`. Opened at its cap, the wall round
/// the void becomes a cup that opens into the gap, its rim flat where the
/// void's upright wall ended, and the outer wall keeps its cavity.
#[test]
fn a_voids_cap_opens_to_a_flat_rim() {
    let tol = Tol::witness();
    let (hollow, cap, rho) = hollow_capped_vessel();
    assert_eq!(cap.len(), 1, "the void's cap is one face");
    let t = 0.05;
    let shelled = open(&hollow, &cap, t).expect("the void's cap opens");
    let body = topo::test_support::finished("body", topo::Body::clone(&shelled.body), tol);
    assert_eq!(topo::validate_geometric(&body, tol), Ok(()), "tier 3");
    for &face in &cap {
        assert!(body.get_face(face).is_none(), "a designated void face dies");
    }
    let kinds = |b: &Body<f64>| faces_on(b, geom::SurfaceKind::Sphere).len();
    assert_eq!(kinds(&body), 2, "the outer wall's two sides alone");

    let (_, _, centre) = capped_vessel(0.5, 0.6, 60.0);
    let w = |a: f64, b: f64, sphere: f64| {
        let reach = (sphere * sphere - a * a).sqrt();
        PI * a * a * (centre + reach - b) + cap_volume(sphere, sphere - reach)
    };
    let outer_wall = w(0.5, 0.0, rho) - w(0.5 - t, t, rho - t);
    // The void's upright wall ends where it met the void's cap.
    let top = centre + ((rho - 0.2_f64).powi(2) - 0.09).sqrt();
    let cup = PI * ((0.3 + t).powi(2) * (top - 0.2 + t) - 0.09 * (top - 0.2));
    let props = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .expect("props");
    assert!(
        (props.enclosure.volume - (outer_wall + cup)).abs() <= 1e-12 + props.enclosure.volume_pad,
        "volume: got {} (pad {}), want {}",
        props.enclosure.volume,
        props.enclosure.volume_pad,
        outer_wall + cup
    );
    mesh::tessellate(&body, 1e-2, tol).expect("the void's band triangulates");
}

/// **A cap that bulges past its equator opens like any other**: the ball
/// overhangs the wall, and the rim is flat at the wall's top all the same.
#[test]
fn a_bulging_cap_opens_to_a_flat_rim() {
    let (body, _, _) = capped_vessel(0.5, 0.6, 120.0);
    let cap = faces_on(&body, geom::SurfaceKind::Sphere);
    opens_to_a_flat_rim(&body, &cap, (0.5, 0.6), 0.05);
}

/// **A half-cylinder opened at its round side.** The flat back's ends are
/// flat, square to it, and the two half-discs' ends are on the cylinder.
/// They stand at different depths where they meet, at the back's corners,
/// so a step joins them there. Its volume is the back `t` thick, without
/// the half-discs' share of the two joints, and the half-discs beside it.
#[test]
fn a_d_section_opens_at_its_round_side() {
    let tol = Tol::witness();
    let (r, h, t) = (0.5, 0.8, 0.05);
    let body = d_section(r, h);
    let wall = faces_on(&body, geom::SurfaceKind::Cylinder);
    assert_eq!(wall.len(), 1, "the half-cylinder is one face");
    let shelled = open(&body, &wall, t).expect("the window opens");
    let cut = topo::test_support::finished("cut", topo::Body::clone(&shelled.body), tol);
    assert_eq!(topo::validate_geometric(&cut, tol), Ok(()), "tier 3");
    assert_eq!(cut.shells().count(), 1, "the rim fuses the cavity in");
    let ends = &shelled.naming.rims[0].ends;
    let on = |kind: geom::SurfaceKind| {
        ends.iter()
            .filter(|end| cut.face_surface(end.face).unwrap().kind() == kind)
            .count()
    };
    assert_eq!(
        (
            on(geom::SurfaceKind::Cylinder),
            on(geom::SurfaceKind::Plane)
        ),
        (2, 6),
        "two round ends, two flat ones and four steps"
    );

    // Half the chord at `y` from the back, and its integrals.
    let chord = |y: f64| (r * r - y * y).sqrt();
    let area = |y: f64| y * chord(y) + r * r * (y / r).asin();
    let moment = |y: f64| 2.0 / 3.0 * (r.powi(3) - (r * r - y * y).powf(1.5));
    let back = 2.0 * r * t * h - 2.0 * (r * t * t - moment(t));
    let discs = 2.0 * t * (PI * r * r / 2.0 - area(t));
    let want = back + discs;
    let props = topo::mass_properties(&cut, tol, topo::test_support::pinned_resolution(tol))
        .expect("a ringed cylinder wall's props");
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-9 + props.enclosure.volume_pad,
        "volume: got {} (pad {}), want {want}",
        props.enclosure.volume,
        props.enclosure.volume_pad
    );
    let delta = 1e-2;
    let m = mesh::tessellate(&cut, delta, tol).expect("the ringed wall meshes");
    mesh::validate::check_mesh(&m).expect("the mesh closes");
    mesh::validate::check_volume(&m, want, props.enclosure.surface_area, delta)
        .expect("the mesh holds the body's volume");
}

/// **A dome's sector opened at its round side.** The shelled body is valid,
/// and its volume is positive and less than the operand's.
#[test]
fn a_dome_sector_opens_at_its_round_side() {
    let tol = Tol::witness();
    let body = topo::test_support::finished("body", dome_sector(1.0, 120.0), tol);
    let zone = faces_on(&body, geom::SurfaceKind::Sphere);
    assert_eq!(zone.len(), 1, "the sector's sphere face is one window");
    let shelled = open(&body, &zone, 0.05).expect("the window opens");
    let cut = topo::test_support::finished("cut", topo::Body::clone(&shelled.body), tol);
    assert_eq!(topo::validate_geometric(&cut, tol), Ok(()), "tier 3");
    let before = topo::test_support::pinned_volume("the measured body", &body, tol).volume;
    let after = topo::test_support::pinned_volume("the measured body", &cut, tol).volume;
    assert!(
        0.0 < after && after < before,
        "the shell removes material: {after} of {before}"
    );
}

/// The vertex of `body` at `(rho, y)` in the meridian half-plane
/// `z = 0, x ≥ 0`, if any.
fn vertex_at(body: &Body<f64>, rho: f64, y: f64) -> Option<topo::VertexKey> {
    body.vertex_points()
        .find(|(_, p)| (p.x - rho).abs() < 1e-12 && (p.y - y).abs() < 1e-12 && p.z.abs() < 1e-12)
        .map(|(k, _)| k)
}

/// **A cone tip shells through its apex, on either nappe, sealed and
/// open.** The tip (`cone_tipped_vessel`, apex up) lies on the mirror
/// nappe and the funnel (`funnel_vessel`, apex down) on the opening
/// one; each cone face reaches its apex at a corner, and lies on the
/// nappe its other corners stand on. Sealed, the cavity's apex is the
/// moved apex, slid `t / sin α` along the axis into the material.
/// Opened through the cone, the upright wall ends flat where it met the
/// cone, and the apex dies with it. Opened through the flat cap instead, the cavity runs out through it. Each
/// row is tier-3 valid and its volume is the closed form.
#[test]
fn a_cone_tip_shells_through_its_apex_on_either_nappe() {
    let tol = Tol::witness();
    let (r, h, k, t): (f64, f64, f64, f64) = (0.5, 0.6, 0.4, 0.05);
    let (a, slope) = (r - t, k / r);
    let slide = t * (r * r + k * k).sqrt() / r;
    let outer = PI * r * r * (h + k / 3.0);
    // `dir` points from the apex into the cone's material along `y`;
    // `cap` is the flat cap's station.
    for (what, body, nappe, apex, dir, cap) in [
        (
            "the tip",
            cone_tipped_vessel(r, h, k),
            topo::Nappe::Mirror,
            h + k,
            -1.0,
            0.0,
        ),
        (
            "the funnel",
            funnel_vessel(r, h, k),
            topo::Nappe::Opening,
            0.0,
            1.0,
            h + k,
        ),
    ] {
        let cone = faces_on(&body, geom::SurfaceKind::Cone);
        assert_eq!(cone.len(), 1, "{what}: the revolve wears one face");
        for &f in &cone {
            assert_eq!(
                topo::face_nappe(&body, f, crate::common::approx::band()).expect("a nappe"),
                nappe,
                "{what}: a face reaching its apex lies on its other corners' nappe"
            );
        }
        let floor = cap - dir * t;
        let column = |top: f64| PI * a * a * (top - floor).abs();
        let corner = apex + dir * (slide + a * slope);
        let sealed_cavity = column(corner) + PI * a * a * a * slope / 3.0;
        let volume = |b: &Body<f64>| {
            let p = topo::mass_properties(
                &topo::test_support::finished("the measured body", topo::Body::clone(b), tol),
                tol,
                topo::test_support::pinned_resolution(tol),
            )
            .expect("props");
            (p.enclosure.volume, p.enclosure.volume_pad)
        };

        let sealed = topo::shell(&finished("the operand", body.clone(), tol), t, tol)
            .unwrap_or_else(|e| panic!("{what}: the sealed hollow builds, got {e:?}"))
            .body;
        assert_eq!(
            topo::validate_geometric(&sealed, tol),
            Ok(()),
            "{what}: tier 3"
        );
        assert!(
            vertex_at(&sealed, 0.0, apex + dir * slide).is_some(),
            "{what}: the cavity's apex is the moved apex"
        );
        let (got, pad) = volume(&sealed);
        let want = outer - sealed_cavity;
        assert!(
            (got - want).abs() <= 1e-12 + pad,
            "{what}: sealed volume {got} (pad {pad}), want {want}"
        );

        let mouth = if dir < 0.0 { h } else { k };
        opens_to_a_flat_rim_at(&body, &cone, (r, h), mouth, t);

        let flat = faces_on(&body, geom::SurfaceKind::Plane);
        let through_cap = open(&body, &flat, t)
            .unwrap_or_else(|e| panic!("{what}: the cap opens, got {e:?}"))
            .body;
        assert_eq!(
            topo::validate_geometric(&through_cap, tol),
            Ok(()),
            "{what}: open through the cap, tier 3"
        );
        let (got, pad) = volume(&through_cap);
        let want = outer - sealed_cavity - PI * a * a * t;
        assert!(
            (got - want).abs() <= 1e-12 + pad,
            "{what}: open-through-cap volume {got} (pad {pad}), want {want}"
        );
    }
}

/// **A hemisphere tangent to its wall shells at the tangent circle.**
/// The cavity's sphere and cylinder, both at `r − t`, are tangent again
/// at the equator, and the moved corner is that circle: the meridian
/// solve's double root, whose two computed roots tie, standing on
/// neither side of the pair's foot, which is the corner. The same body
/// at the tangent bullet's scale, where the pair is too ill-conditioned
/// to solve at all, takes the same foot. Each is tier-3 valid, meshes,
/// and its volume is the closed form; opened through the floor, the
/// cavity runs out through it.
#[test]
fn a_tangent_dome_shells_at_its_tangent_circle() {
    let tol = Tol::witness();
    for (r, h, t) in [(0.5, 0.6, 0.05), (3.0 / 64.0, 8.0 / 64.0, 1.0 / 128.0)] {
        let body = domed_vessel(r, h);
        let a = r - t;
        let solid =
            |rad: f64, base: f64| PI * rad * rad * (h - base) + 2.0 * PI * rad.powi(3) / 3.0;
        let sealed_want = solid(r, 0.0) - solid(a, t);
        let hollow = topo::shell(&finished("the operand", body.clone(), tol), t, tol)
            .unwrap_or_else(|e| panic!("r = {r}: the dome shells, got {e:?}"))
            .body;
        assert_eq!(
            topo::validate_geometric(&hollow, tol),
            Ok(()),
            "r = {r}: tier 3"
        );
        assert!(
            vertex_at(&hollow, a, h).is_some(),
            "r = {r}: the cavity's corner is on the tangent circle"
        );
        let props = topo::mass_properties(&hollow, tol, topo::test_support::pinned_resolution(tol))
            .expect("props");
        assert!(
            (props.enclosure.volume - sealed_want).abs()
                <= 1e-12 * r.powi(3) + props.enclosure.volume_pad,
            "r = {r}: volume {} (pad {}), want {sealed_want}",
            props.enclosure.volume,
            props.enclosure.volume_pad
        );
        mesh::tessellate(&hollow, r / 50.0, tol)
            .unwrap_or_else(|e| panic!("r = {r}: the hollow triangulates, got {e:?}"));

        let floor = faces_on(&body, geom::SurfaceKind::Plane);
        let cup = topo::test_support::finished(
            "cup",
            open(&body, &floor, t)
                .unwrap_or_else(|e| panic!("r = {r}: the floor opens, got {e:?}"))
                .body,
            tol,
        );
        assert_eq!(
            topo::validate_geometric(&cup, tol),
            Ok(()),
            "r = {r}: open, tier 3"
        );
        let props = topo::mass_properties(&cup, tol, topo::test_support::pinned_resolution(tol))
            .expect("props");
        let want = sealed_want - PI * a * a * t;
        assert!(
            (props.enclosure.volume - want).abs() <= 1e-12 * r.powi(3) + props.enclosure.volume_pad,
            "r = {r}: open volume {} (pad {}), want {want}",
            props.enclosure.volume,
            props.enclosure.volume_pad
        );
    }
}

/// **A dome short of tangent by `gap` shells at its upper root, at
/// every gap.** The cap's sphere of radius `r + gap` crosses the wall at
/// a small angle, and so does the cavity's at `r − t + gap` against the
/// cavity's wall at `r − t`: two roots `±√((r − t + gap)² − (r − t)²)`
/// about the sphere's centre station, the upper one the corner. At a gap
/// inside the band that is still a crossing, not the foot between the
/// roots, where the moved surfaces are tangent and the edge's crossing
/// description would not certify. The gaps are the run's `ε` scaled: at
/// `ε/1000` the roots are too close for nearness to choose and the old
/// corner's side of the foot does, at `ε/2` nearness does, and at `20ε`
/// (a joint the profile no longer takes as tangent) the pair is plainly
/// transversal. Each is tier-3 valid with the cavity's corner on the
/// upper root, at the closed form.
#[test]
fn a_dome_short_of_tangent_shells_at_its_upper_root() {
    let tol = Tol::witness();
    let (r, h, t): (f64, f64, f64) = (0.5, 0.6, 0.05);
    let eps = tol.eps();
    for gap in [1e-3 * eps, 0.5 * eps, 20.0 * eps] {
        let (body, rho, centre) = nearly_domed_vessel(r, h, gap);
        let (a, inner) = (r - t, rho - t);
        let corner = centre + (inner * inner - a * a).sqrt();
        let outer = PI * r * r * h + cap_volume(rho, rho - (h - centre));
        let cavity = PI * a * a * (corner - t) + cap_volume(inner, inner - (corner - centre));
        let hollow = topo::shell(&finished("the operand", body, tol), t, tol)
            .unwrap_or_else(|e| panic!("gap = {gap:e}: the dome shells, got {e:?}"))
            .body;
        assert_eq!(
            topo::validate_geometric(&hollow, tol),
            Ok(()),
            "gap = {gap:e}: tier 3"
        );
        // The roots stand `2·(corner − centre)` apart; a tenth of the
        // upper root's distance from the foot tells it from the foot and
        // the lower root, with room for the cancellation in `inner² − a²`.
        let near = |p: &geom_core::Point3<f64>| (p.x - a).abs() < 1e-12 && p.z.abs() < 1e-12;
        let got: Vec<f64> = hollow
            .vertex_points()
            .filter(|(_, p)| near(p))
            .map(|(_, p)| p.y)
            .collect();
        assert!(
            got.iter()
                .any(|y| (y - corner).abs() < 0.1 * (corner - centre)),
            "gap = {gap:e}: the cavity's corner is on the upper root {corner}, got {got:?}"
        );
        let props = topo::mass_properties(&hollow, tol, topo::test_support::pinned_resolution(tol))
            .expect("props");
        let want = outer - cavity;
        assert!(
            (props.enclosure.volume - want).abs() <= 1e-12 + props.enclosure.volume_pad,
            "gap = {gap:e}: volume {} (pad {}), want {want}",
            props.enclosure.volume,
            props.enclosure.volume_pad
        );
    }
}

/// **A tangent dome opens to a flat rim**: the wall's top circle is the
/// dome's equator, and the cup is the one a flat lid leaves.
#[test]
fn a_tangent_dome_opens_to_a_flat_rim() {
    let body = domed_vessel(0.5, 0.6);
    let dome = faces_on(&body, geom::SurfaceKind::Sphere);
    opens_to_a_flat_rim(&body, &dome, (0.5, 0.6), 0.05);
}

/// **A curved designation meets the same connectivity gates as a
/// plane**: the vessel's whole side wall leaves its two caps apart.
#[test]
fn a_whole_side_wall_disconnects_the_caps() {
    let body = vessel(1.0, 2.0);
    let wall = faces_on(&body, geom::SurfaceKind::Cylinder);
    match open(&body, &wall, 0.2) {
        Err(ShellError::OpenFacesDisconnect { components: 2, .. }) => {}
        other => panic!("expected the disconnect gate, got {other:?}"),
    }
}

/// The opened face's own seam dies with it, and its lineage names the
/// rim's ends.
fn assert_seam_retired(what: &str, shelled: &topo::Shelled<f64>, seam: topo::EdgeKey) {
    let mut want: Vec<topo::Cell> = shelled.naming.rims[0]
        .ends
        .iter()
        .map(|end| topo::Cell::Face(end.face))
        .collect();
    want.sort();
    match shelled.lineage().fate(topo::Cell::Edge(seam)) {
        topo::Fate::Divided(division) => {
            let mut got = division.pieces.clone();
            got.sort();
            assert_eq!(got, want, "{what}: the seam {seam:?} goes to the rim");
        }
        other => panic!("{what}: the seam {seam:?} is stated divided, got {other:?}"),
    }
}

/// The edge `face`'s outer loop walks both ways.
fn seam_of(body: &Body<f64>, face: FaceKey) -> topo::EdgeKey {
    let bounding = boundaries_of(body, face);
    let topo::LoopBoundary::Cycle { first } = body
        .get_loop(body.get_face(face).unwrap().outer)
        .unwrap()
        .boundary
    else {
        panic!("a cycle")
    };
    body.loop_cycle(first)
        .unwrap()
        .into_iter()
        .map(|he| body.get_half_edge(he).unwrap().edge)
        .find(|e| !bounding.contains(e))
        .expect("a seam")
}

/// The faces of `body` on a cylinder of radius `radius`, read off the
/// stored surface.
fn walls_of(body: &Body<f64>, radius: f64) -> Vec<FaceKey> {
    body.faces()
        .filter(|(fk, _)| {
            matches!(body.face_surface(*fk),
                Ok(geom::Surface::Cylinder { radius: r, .. }) if (r.get() - radius).abs() < 1e-12)
        })
        .map(|(k, _)| k)
        .collect()
}

/// The two boundary edges of a band face walking its seam twice: the
/// edges its outer loop walks once.
fn boundaries_of(body: &Body<f64>, face: FaceKey) -> Vec<topo::EdgeKey> {
    let lk = body.get_face(face).unwrap().outer;
    let topo::LoopBoundary::Cycle { first } = body.get_loop(lk).unwrap().boundary else {
        panic!("a cycle")
    };
    let edges: Vec<_> = body
        .loop_cycle(first)
        .unwrap()
        .into_iter()
        .map(|he| body.get_half_edge(he).unwrap().edge)
        .collect();
    edges
        .iter()
        .copied()
        .filter(|e| edges.iter().filter(|x| *x == e).count() == 1)
        .collect()
}

/// The volume of the annulus `[r1, r2]` revolved, `h` tall.
fn annulus(r1: f64, r2: f64, h: f64) -> f64 {
    PI * (r2 * r2 - r1 * r1) * h
}

/// **A tube opened at one wall keeps the other and its two rings**, and
/// each ring ends on a cylinder, along the circle it had with the opened
/// wall. Neither band carries a loop of its own: each is cut along a seam.
/// Both openings are tier-3 valid, mesh, and match their closed forms.
#[test]
fn a_tubes_wall_opens_to_two_bands() {
    let tol = Tol::witness();
    let (ri, ro, h, t) = (0.3, 0.5, 0.4, 0.05);
    let body = crate::common::shell_operands::tube(ri, ro, h);
    let outer = annulus(ri, ro, h);
    for (what, radius, cavity) in [
        ("outer wall", ro, annulus(ri + t, ro, h - 2.0 * t)),
        ("inner wall", ri, annulus(ri, ro - t, h - 2.0 * t)),
    ] {
        let wall = walls_of(&body, radius);
        assert_eq!(
            wall.len(),
            1,
            "{what}: the revolve wears the wall on one face"
        );
        let circles = boundaries_of(&body, wall[0]);
        assert_eq!(
            circles.len(),
            2,
            "{what}: the wall runs between two circles"
        );
        let shelled = open(&body, &wall, t).unwrap_or_else(|e| panic!("{what} opens: {e:?}"));
        let cut = topo::test_support::finished("cut", topo::Body::clone(&shelled.body), tol);
        assert_eq!(
            topo::validate_geometric(&cut, tol),
            Ok(()),
            "{what}: tier 3"
        );
        assert_eq!(
            (cut.shells().count(), genus_of(&cut)),
            (1, 1),
            "{what}: the rim fuses the cavity in, and the opened tube is genus 1"
        );
        let rim = &shelled.naming.rims[0];
        let mut bands = walls_of(&cut, radius);
        bands.sort();
        let mut want: Vec<_> = rim.ends.iter().map(|end| end.face).collect();
        want.sort();
        assert_eq!(
            bands, want,
            "{what}: the cylinder carries exactly the two ends"
        );
        for &band in &bands {
            assert!(
                cut.get_face(band).unwrap().rings.is_empty(),
                "{what}: a seamed band carries no ring"
            );
        }
        let mut stood_on: Vec<_> = rim.ends.iter().flat_map(|end| end.edges.clone()).collect();
        stood_on.sort();
        let mut circles = circles.clone();
        circles.sort();
        assert_eq!(stood_on, circles, "{what}: one end to each circle");
        // The seam on the opened wall's cavity side dies with it: a
        // twin, which the operand never carried, so the lineage, a map
        // of the operand's cells, states no fate for it.
        let retired_twins: Vec<topo::EdgeKey> = shelled
            .naming
            .dead
            .edges
            .iter()
            .copied()
            .filter(|&e| {
                shelled
                    .naming
                    .inner_edges
                    .iter()
                    .any(|&(twin, _)| twin == e)
            })
            .collect();
        assert!(
            !retired_twins.is_empty(),
            "{what}: the counterpart's seam, a twin, is retired"
        );
        let lineage = shelled.lineage();
        for e in retired_twins {
            assert!(
                matches!(
                    lineage.fate(topo::Cell::Edge(e)),
                    topo::Fate::Held(by) if by.cells() == [topo::Cell::Edge(e)]
                ),
                "{what}: the twin {e:?} is no operand cell and has no fate: {:?}",
                lineage.fate(topo::Cell::Edge(e))
            );
        }
        assert_seam_retired(what, &shelled, seam_of(&body, wall[0]));

        let want = outer - cavity;
        let props = topo::mass_properties(&cut, tol, topo::test_support::pinned_resolution(tol))
            .expect("the bands' props");
        assert!(
            (props.enclosure.volume - want).abs() <= 1e-12 + props.enclosure.volume_pad,
            "{what}: volume: got {} (pad {}), want {want}",
            props.enclosure.volume,
            props.enclosure.volume_pad
        );
        for delta in [1e-2, 1e-3] {
            mesh::tessellate(&cut, delta, tol).unwrap_or_else(|e| {
                panic!("{what}: the bands must triangulate at delta = {delta}, got {e:?}")
            });
        }
    }
}

/// **A void's wall opens to two bands.** The tube shelled sealed at `0.08`
/// has a void `[0.38, 0.42] × [0.08, 0.32]`. Opened at one of its walls at
/// `t = 0.02`, the wall round the void becomes a channel that opens into
/// the gap. Volume: the outer thin wall plus that channel, the dilated void
/// with its opened side pulled back to the opened wall's radius, less the
/// void.
#[test]
fn a_voids_wall_opens_to_two_bands() {
    let tol = Tol::witness();
    let (ri, ro, h, s, t) = (0.3, 0.5, 0.4, 0.08, 0.02);
    let tube = crate::common::shell_operands::tube(ri, ro, h);
    let hollow = topo::shell(&finished("the tube", tube, tol), s, tol)
        .expect("the tube shells sealed")
        .body;
    let (vi, vo, vh) = (ri + s, ro - s, h - 2.0 * s);
    let outer_wall = annulus(ri, ro, h) - annulus(ri + t, ro - t, h - 2.0 * t);
    for (what, radius, dilated) in [
        (
            "the void's outer wall",
            vo,
            annulus(vi - t, vo, vh + 2.0 * t),
        ),
        (
            "the void's inner wall",
            vi,
            annulus(vi, vo + t, vh + 2.0 * t),
        ),
    ] {
        let wall = walls_of(&hollow, radius);
        assert_eq!(wall.len(), 1, "{what}: one face");
        let shelled = open(&hollow, &wall, t).unwrap_or_else(|e| panic!("{what} opens: {e:?}"));
        let body = topo::test_support::finished("body", topo::Body::clone(&shelled.body), tol);
        assert_eq!(
            topo::validate_geometric(&body, tol),
            Ok(()),
            "{what}: tier 3"
        );
        let rim = &shelled.naming.rims[0];
        assert_seam_retired(what, &shelled, seam_of(&hollow, wall[0]));
        let mut bands = walls_of(&body, radius);
        bands.sort();
        let mut want: Vec<_> = rim.ends.iter().map(|end| end.face).collect();
        want.sort();
        assert_eq!(
            bands, want,
            "{what}: the two ends, on the opened wall's radius"
        );
        let want = outer_wall + dilated - annulus(vi, vo, vh);
        let props = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
            .expect("props");
        assert!(
            (props.enclosure.volume - want).abs() <= 1e-12 + props.enclosure.volume_pad,
            "{what}: volume: got {} (pad {}), want {want}",
            props.enclosure.volume,
            props.enclosure.volume_pad
        );
        mesh::tessellate(&body, 1e-2, tol)
            .unwrap_or_else(|e| panic!("{what}: the bands triangulate, got {e:?}"));
    }
}

/// The tube with its outer wall SPLIT along the ruling at `u = π` into
/// two faces on one chart: a band of two branches meeting along two
/// seams. Built through the public Euler doors, then minted.
fn split_tube(ri: f64, ro: f64, h: f64) -> Body<f64> {
    let tol = Tol::witness();
    let mut body = crate::common::shell_operands::tube(ri, ro, h);
    let wall = walls_of(&body, ro)[0];
    let surface = body.get_face(wall).unwrap().surface;
    let seam = {
        let lk = body.get_face(wall).unwrap().outer;
        let topo::LoopBoundary::Cycle { first } = body.get_loop(lk).unwrap().boundary else {
            panic!("a cycle")
        };
        let edges: Vec<_> = body
            .loop_cycle(first)
            .unwrap()
            .into_iter()
            .map(|he| body.get_half_edge(he).unwrap().edge)
            .collect();
        let boundaries = boundaries_of(&body, wall);
        *edges
            .iter()
            .find(|e| !boundaries.contains(e))
            .expect("the wall's seam")
    };
    let mut mids = Vec::new();
    for arc in boundaries_of(&body, wall) {
        let key = body.get_edge(arc).unwrap().curve;
        let (t0, t1) = body
            .get_curve_geom(key)
            .unwrap()
            .certified()
            .unwrap()
            .params();
        mids.push(body.split_edge(arc, 0.5 * (t0 + t1), tol).unwrap().vertex);
    }
    let p = |b: &Body<f64>, v: topo::VertexKey| b.vertex_points().find(|(k, _)| *k == v).unwrap().1;
    let leaving = |b: &Body<f64>, v: topo::VertexKey| {
        let lk = b.get_face(wall).unwrap().outer;
        let topo::LoopBoundary::Cycle { first } = b.get_loop(lk).unwrap().boundary else {
            panic!("a cycle")
        };
        b.loop_cycle(first)
            .unwrap()
            .into_iter()
            .find(|&he| b.get_half_edge(he).unwrap().start == v)
            .unwrap()
    };
    let (he1, he2) = (leaving(&body, mids[0]), leaving(&body, mids[1]));
    let (p1, p2) = (p(&body, mids[0]), p(&body, mids[1]));
    body.mef(
        topo::construction::MefSite::Chords { he1, he2 },
        geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::chart(surface),
            carrier: geom::Curve3::line(p1, geom::stated_direction((p2 - p1) / (p2 - p1).norm())),
            param_start: 0.0,
            param_end: (p2 - p1).norm(),
        },
        topo::construction::FaceSurface::Inherit,
        tol,
    )
    .unwrap();
    // The seam now parts two faces, so it is no longer a wrap edge.
    let ends = {
        let (a, b) = body.edge_vertices(seam).unwrap();
        (p(&body, a), p(&body, b))
    };
    body.set_edge_curve(
        seam,
        geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::chart(surface),
            carrier: geom::Curve3::line(
                ends.0,
                geom::stated_direction((ends.1 - ends.0) / (ends.1 - ends.0).norm()),
            ),
            param_start: 0.0,
            param_end: (ends.1 - ends.0).norm(),
        },
        tol,
    )
    .unwrap();
    topo::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// **A tube's wall of two faces opens like one of one face**: the outer
/// wall split along a second ruling, between the same two circles, each now
/// of two arcs.
#[test]
fn a_wall_of_two_faces_opens_to_the_same_two_bands() {
    let (ri, ro, h, t) = (0.3, 0.5, 0.4, 0.05);
    let body = split_tube(ri, ro, h);
    let wall = walls_of(&body, ro);
    assert_eq!(wall.len(), 2, "the outer wall is split in two");
    let shelled = open(&body, &wall, t).expect("the split wall opens");
    let want = annulus(ri, ro, h) - annulus(ri + t, ro, h - 2.0 * t);
    is_a_shell_of("the split wall", &shelled, (8, 4), want);
}

/// The unit ball cut to `z ≥ h`, its pole along `pole`: the boolean's
/// refusal where the cut's plane passes the pole in band.
fn cap(h: f64, pole: Vec3<f64>) -> Result<Body<f64>, topo::BooleanError> {
    let tol = Tol::witness();
    let slab: Body<f64> = sweep::test_support::brick((-2.0, 2.0), (-2.0, 2.0), (h, 2.0), tol);
    let ball = ball_poled(1.0, Vec3::new(0.0, 0.0, 0.0), pole.normalize(), tol);
    let cut = topo::intersect(
        &finished("ball", ball, tol),
        &finished("slab", slab, tol),
        tol,
    )?;
    Ok(Body::clone(&cut.body().expect("the cap is a body").body))
}

/// `cap`'s sphere face opened at thickness `t`.
fn opened(cap: &Body<f64>, t: f64) -> Result<topo::Shelled<f64>, ShellError<f64>> {
    open(cap, &faces_on(cap, geom::SurfaceKind::Sphere), t)
}

/// What is left of the cap `z ≥ h` opened at thickness `t`: the disc at
/// its foot.
fn disc_volume(h: f64, t: f64) -> f64 {
    PI * (1.0 - h * h) * t
}

/// The opened `shelled` is a disc of volume `volume`, its round side in one
/// face, and meshes closed.
fn is_a_disc(at: &str, shelled: &topo::Shelled<f64>, volume: f64) {
    is_a_shell_of(at, shelled, (3, 0), volume);
}

/// The opened `shelled` has `shape` faces and rings, holds `volume`, and
/// meshes closed.
fn is_a_shell_of(at: &str, shelled: &topo::Shelled<f64>, shape: (usize, i64), volume: f64) {
    let tol = Tol::witness();
    let body = finished("the rim", Body::clone(&shelled.body), tol);
    assert_eq!((body.faces().count(), rings_of(&body)), shape, "{at}");
    let props = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .expect(at)
        .enclosure;
    assert!(
        (props.volume - volume).abs() <= 1e-12 + props.volume_pad,
        "{at}: volume {} (pad {}), not {volume}",
        props.volume,
        props.volume_pad
    );
    let mesh = mesh::tessellate(&body, 1e-2, tol).unwrap_or_else(|e| panic!("{at}: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{at}: {e:?}"));
}

/// **A cap opens to its foot wherever its pole lies.** Its pole is tilted
/// so that the axis pierces the cut's plane at `d` of the rim's radius, `k`
/// eighteenths of a turn round.
#[test]
fn a_cap_whose_pole_is_near_its_rim_opens_to_its_foot() {
    let rho = 0.75f64.sqrt();
    for (d, k) in [
        (0.92, 4),
        (0.92, 9),
        (0.93, 4),
        (0.96, 0),
        (0.96, 9),
        (0.96, 13),
    ] {
        let at = format!("d = {d}, direction {k}");
        let (s, c) = (f64::from(k) * PI / 9.0).sin_cos();
        let cap = cap(0.5, Vec3::new(d * rho * c, d * rho * s, 0.5)).expect(&at);
        is_a_disc(&at, &opened(&cap, 0.01).expect(&at), disc_volume(0.5, 0.01));
    }
}

/// **A cap whose rim passes through the far pole opens to its foot too.**
/// The rim's one vertex is the pole. With the rim off the pole by rounding,
/// or by about ε at the default tolerance, the cap opens the same way, or
/// its cut or its opening refuses.
#[test]
fn a_cap_whose_rim_passes_through_a_pole_opens_to_its_foot() {
    let (h, rho) = (-0.3, 0.91f64.sqrt());
    for k in [3.0, 17.0] {
        let (s, c) = (k * PI / 9.0 + 0.0123).sin_cos();
        for off in [0.0, 1e-13, 1e-9, -1e-9] {
            let at = format!("direction {k}, off by {off}");
            let d = 1.0 + off;
            let cap = match cap(h, Vec3::new(d * rho * c, d * rho * s, h)) {
                Ok(cap) => cap,
                Err(e) => {
                    assert!(off != 0.0, "{at}: the cut: {e:?}");
                    continue;
                }
            };
            match opened(&cap, 0.01) {
                Ok(shelled) => is_a_disc(&at, &shelled, disc_volume(h, 0.01)),
                Err(e) => assert!(off != 0.0, "{at}: {e:?}"),
            }
        }
    }
}

/// **A ball's wedge opens to its two flats**, joined along the axis: each
/// ends on a cylinder about its own normal, and the two ends meet at the
/// poles.
#[test]
fn a_wedge_of_a_ball_opens_with_both_poles_its_vertices() {
    let tol = Tol::witness();
    let half_disc = vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)];
    let turn = sweep::Revolution::Partial(120.0f64.to_radians());
    let wedge = sweep::test_support::revolved_about_y(half_disc, turn, tol);
    let shelled =
        open(&wedge, &faces_on(&wedge, geom::SurfaceKind::Sphere), 0.05).expect("the wedge opens");
    let body = finished("the wedge", Body::clone(&shelled.body), tol);
    assert_eq!(rings_of(&body), 0, "its rim is cut at the poles");
    assert_eq!(faces_on(&body, geom::SurfaceKind::Cylinder).len(), 2);
}

/// The unit ball between `z = a` and `z = b`, bored along `z` at radius
/// `0.2`. Its pole is tilted so that the axis pierces `z = b` at `0.99`
/// of that rim's radius, `k` sixths of a turn round.
fn bored_zone(a: f64, b: f64, k: f64) -> Body<f64> {
    let tol = Tol::witness();
    let d = 0.99 * (1.0 - b * b).sqrt();
    let (s, c) = (k * PI / 3.0 + 0.0123).sin_cos();
    let ball = ball_poled(
        1.0,
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(d * c, d * s, b).normalize(),
        tol,
    );
    let slab: Body<f64> = sweep::test_support::brick((-2.0, 2.0), (-2.0, 2.0), (a, b), tol);
    let zone = topo::intersect(
        &finished("ball", ball, tol),
        &finished("slab", slab, tol),
        tol,
    )
    .expect("the zone is cut");
    let zone = Body::clone(&zone.body().expect("the zone is a body").body);
    let place = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), PI / 2.0)
        * Affine3::translation(Vec3::new(0.0, -2.0, 0.0));
    let rod = topo::transform_rigid(
        &vessel(0.2, 4.0),
        &geom_core::test_support::rigid(&place, tol),
    )
    .expect("the rod is placed");
    crate::common::cavity::cut("bore", &zone, &rod)
}

/// The volume left of [`bored_zone`] opened through its sphere at `t`: its
/// two flat rings and the bore's wall between them.
fn opened_zone_volume(a: f64, b: f64, t: f64) -> f64 {
    let ring = |z: f64| PI * (1.0 - z * z - 0.04) * t;
    ring(a) + ring(b) + PI * ((0.2 + t).powi(2) - 0.04) * (b - a - 2.0 * t)
}

/// **A bored zone opens to two bands**, one at each of its rims, near its
/// chart's pole and about the equator alike.
#[test]
fn a_bored_zone_opens_to_two_bands() {
    let t = 0.01;
    for (a, b, k) in [(0.2, 0.6, 1.0), (-0.5, 0.5, 1.0), (-0.5, 0.5, 2.0)] {
        let at = format!("the zone {a}..{b}, direction {k}");
        let shelled = opened(&bored_zone(a, b, k), t).expect(&at);
        is_a_shell_of(&at, &shelled, (8, 4), opened_zone_volume(a, b, t));
    }
}

/// A round wall of a wedge standing on `y = 0`, in its meridian plane: the
/// radii of its outer and inner side at a height, and of the line it ends
/// along, which runs from its top, at the mouth's height, to height `tip`.
struct RoundWall<'a> {
    outer: &'a dyn Fn(f64) -> f64,
    inner: &'a dyn Fn(f64) -> f64,
    end: &'a dyn Fn(f64) -> f64,
    tip: f64,
}

/// The volume of a wedge of `angle` and height `h` opened at its top, each
/// slice across it integrated in closed form and the slices by Simpson's
/// rule: the wedge, less what is not in a flat wall, the floor or the round
/// wall, and with what of the round wall stands above the mouth.
fn opened_wedge_volume(wall: &RoundWall<'_>, angle: f64, h: f64, t: f64) -> f64 {
    let simpson = |(a, b): (f64, f64), f: &dyn Fn(f64) -> f64| {
        let n = 400;
        let step = (b - a) / f64::from(n);
        let sum: f64 = (0..=n)
            .map(|i| {
                let weight = match i {
                    0 => 1.0,
                    i if i == n => 1.0,
                    i if i % 2 == 1 => 4.0,
                    _ => 2.0,
                };
                weight * f(a + step * f64::from(i))
            })
            .sum();
        sum * step / 3.0
    };
    // The area between the two flat walls' inner planes, out to `r`.
    let least = t / (angle / 2.0).sin();
    let free = |r: f64| {
        let upto =
            |r: f64| angle * r * r / 2.0 - r * r * (t / r).asin() - t * (r * r - t * t).sqrt();
        upto(r) - upto(least)
    };
    let whole = simpson((0.0, h), &|y| angle * (wall.outer)(y).powi(2) / 2.0);
    let low = wall.tip.min(h);
    let hollow =
        simpson((t, low), &|y| free((wall.inner)(y))) + simpson((low, h), &|y| free((wall.end)(y)));
    let above = if wall.tip > h {
        simpson((h, wall.tip), &|y| {
            free((wall.end)(y)) - free((wall.inner)(y))
        })
    } else {
        0.0
    };
    whole - hollow + above
}

/// One wedge of `angle`, `points` its profile, `h` its height: opened at its
/// top at `t`, its volume [`opened_wedge_volume`]'s, with `steps` faces that
/// end no wall.
fn a_wedge_opens(
    (what, points): (&str, &[(Point2<f64>, f64)]),
    wall: &RoundWall<'_>,
    (angle, h, t): (f64, f64, f64),
    steps: usize,
) {
    let tol = Tol::witness();

    let at = format!("{what}, {angle} rad, {t}");
    let turn = sweep::Revolution::Partial(angle);
    let wedge = sweep::test_support::revolved_about_y(points.to_vec(), turn, tol);
    let top: Vec<FaceKey> = faces_on(&wedge, geom::SurfaceKind::Plane)
        .into_iter()
        .filter(|&f| {
            matches!(wedge.face_surface(f), Ok(geom::Surface::Plane { frame })
                if frame.origin().y == h && frame.axis().y.abs() == 1.0)
        })
        .collect();
    let shelled = open(&wedge, &top, t).unwrap_or_else(|e| panic!("{at}: {e:?}"));
    let rim = &shelled.naming.rims[0];
    assert_eq!(rim.kept_corners.len(), 2, "{at}: one to each flat wall");
    assert_eq!(rim.cut_edges.len(), 1, "{at}: one mouth edge, cut twice");
    let on_none = rim.ends.iter().filter(|end| end.edges.is_empty());
    assert_eq!(on_none.count(), steps, "{at}: steps");
    assert_eq!(topo::validate_geometric(&shelled.body, tol), Ok(()), "{at}");
    let got = topo::mass_properties(
        &shelled.body,
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .expect("the cup's props")
    .enclosure;
    let want = opened_wedge_volume(wall, angle, h, t);
    assert!(
        (got.volume - want).abs() <= 1e-14 + got.volume_pad,
        "{at}: {} (pad {}) against {want}",
        got.volume,
        got.volume_pad
    );
}

/// **A flat wall keeps the corner it shares with a round one that leans**,
/// where the cavity's edge between them is curved: a cone's wedge, leaning
/// out and in, and a ball zone's, each opened at its flat top. The flat
/// walls end level with the mouth, the round one square to itself, and the
/// round one's end stops at the flat ones' inner planes.
#[test]
fn a_flat_wall_keeps_its_corner_with_a_leaning_round_one() {
    let h: f64 = 0.03;
    let profile = |low: f64, top: f64, y: f64, bulge: f64| {
        [
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(low, 0.0), bulge),
            (Point2::new(top, y), 0.0),
            (Point2::new(0.0, y), 0.0),
        ]
    };
    for t in [0.0005, 0.002] {
        for angle in [1.2, PI] {
            for (what, low, top) in [("a cone leaning in", 0.02, 0.012), ("out", 0.012, 0.02)] {
                let lean: f64 = (top - low) / h;
                let long = (1.0 + lean * lean).sqrt();
                let outer = |y: f64| low + lean * y;
                let wall = RoundWall {
                    outer: &outer,
                    inner: &|y| outer(y) - t * long,
                    end: &|y| top - (y - h) / lean,
                    tip: h + lean * t / long,
                };
                let steps = if lean > 0.0 { 2 } else { 0 };
                a_wedge_opens(
                    (what, &profile(low, top, h, 0.0)),
                    &wall,
                    (angle, h, t),
                    steps,
                );
            }
            let (ball, up): (f64, f64) = (0.03, 0.5);
            let (r, h) = (ball * up.cos(), ball * up.sin());
            let wall = RoundWall {
                outer: &|y| (ball * ball - y * y).sqrt(),
                inner: &|y| ((ball - t).powi(2) - y * y).sqrt(),
                end: &|y| r * y / h,
                tip: h * (1.0 - t / ball),
            };
            let points = profile(ball, r, h, (up / 4.0).tan());
            a_wedge_opens(("a ball's zone", &points), &wall, (angle, h, t), 0);
        }
    }
}
