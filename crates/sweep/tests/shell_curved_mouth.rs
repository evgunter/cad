//! **`shell_open` through a curved designated face.**
//!
//! A designated face on a periodic chart opens in its chart's own form:
//! a chart that wraps its period through a pole becomes a seamed band
//! (each of its faces kept, its seams cut short at the cavity's
//! corners), one that wraps between two boundaries becomes two (one at
//! each boundary), and a window that does not wrap becomes a ring, as
//! on a plane. What the readers cannot yet read about a ringed curved window
//! refuses where they read it — the mesh — and not in the shell op. Each built row is checked against its closed form.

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
    crate::common::shell_flat(
        &finished("the operand", body.clone(), tol),
        t,
        faces,
        tol,
        geom_core::WorkAllowance::ONE,
    )
}

/// The volume of a spherical cap of height `h` on a sphere of radius `rho`.
fn cap_volume(rho: f64, h: f64) -> f64 {
    PI * h * h * (3.0 * rho - h) / 3.0
}

/// **A spherical cap opens to a seamed band.** The revolve wears the cap
/// as one face whose seam runs from the wall's junction to the pole, its
/// tip; the cavity's counterpart, on the same sphere, is a
/// smaller cap over the same pole. The rim is the band between the
/// wall's junction and the cavity's, and it keeps the operand's own face
/// and seam: the cap survives ring-free, its seam cut short at the
/// cavity's corner, and the pole is gone. The body is tier-3 valid,
/// meshes, and its volume is the vessel minus a cavity that runs up to
/// the sphere.
#[test]
fn a_spherical_cap_opens_to_a_seamed_band() {
    let (r, h) = (0.5, 0.6);
    let (body, rho, centre) = capped_vessel(r, h, 60.0);
    let cap = faces_on(&body, geom::SurfaceKind::Sphere);
    assert_eq!(cap.len(), 1, "the revolve wears the cap as one face");
    let vessel = CappedVessel { r, h, rho, centre };
    opens_to_a_seamed_band(&body, &cap, &vessel, 0.05);
}

/// **A cap of two branches opens to a seamed band too**: the capped
/// vessel's cap split along its meridian at `u = π` ([`split_cap`]) is
/// two faces whose seams meet at the pole, the form a cut along a
/// meridian or an imported two-half sphere leaves. Both branches survive
/// under their keys, and the rim is the one-face cap's: the same pole
/// dies and the volume is the same closed form.
#[test]
fn a_cap_of_two_branches_opens_to_a_seamed_band() {
    let (r, h) = (0.5, 0.6);
    let (body, cap, rho, centre) = split_cap(r, h, 60.0);
    assert_eq!(cap.len(), 2, "the cap is split in two");
    let vessel = CappedVessel { r, h, rho, centre };
    opens_to_a_seamed_band(&body, &cap, &vessel, 0.05);
}

/// The measures of a [`capped_vessel`] that its closed forms read: the
/// foot's radius `r` and height `h`, and the cap sphere's radius `rho`
/// and centre height `centre`, as `capped_vessel` returns them.
struct CappedVessel {
    r: f64,
    h: f64,
    rho: f64,
    centre: f64,
}

/// `body`, a capped vessel measuring `vessel`, opened at `cap`, its
/// sphere's faces, at `t`: the rim is the band between the wall's
/// junction and the cavity's, every face of `cap` surviving ring-free
/// under its key.
fn opens_to_a_seamed_band(body: &Body<f64>, cap: &[FaceKey], vessel: &CappedVessel, t: f64) {
    let tol = Tol::witness();
    let &CappedVessel { r, h, rho, centre } = vessel;
    let shelled = open(body, cap, t).expect("the cap opens");
    let cup = topo::test_support::finished("cup", topo::Body::clone(&shelled.body), tol);

    assert_eq!(topo::validate_geometric(&cup, tol), Ok(()), "tier 3");
    assert_eq!(cup.shells().count(), 1, "the rim fuses the cavity in");
    assert_eq!(
        (rings_of(&cup), genus_of(&cup)),
        (0, 0),
        "a seamed band carries no ring, and a cup is genus 0"
    );
    let band = faces_on(&cup, geom::SurfaceKind::Sphere);
    assert_eq!(
        band, cap,
        "every face of the cap survives as the band, under its key"
    );
    let rim = &shelled.naming.rims[0];
    assert_eq!(
        rim.parts[0].face, cap[0],
        "the record's rim face is the first designated"
    );
    assert_eq!(
        shelled.naming.dead.loops.len(),
        cap.len(),
        "the glue's ring is absorbed into the band's outer loop, and so is the counterpart's \
         other branch, and no other loop"
    );
    assert_eq!(
        rim.parts.len(),
        1,
        "a band through a pole is one band, with no second band's row"
    );
    let pole = body
        .vertex_points()
        .find(|(_, p)| p.x.abs() < 1e-12 && p.z.abs() < 1e-12 && p.y > h)
        .map(|(k, _)| k)
        .expect("the operand's pole");
    assert!(cup.get_vertex(pole).is_none(), "the pole dies");
    assert!(shelled.naming.dead.vertices.contains(&pole));

    let a = r - t;
    let outer = PI * r * r * h + cap_volume(rho, rho - (rho * rho - r * r).sqrt());
    let reach = (rho * rho - a * a).sqrt();
    let cavity = PI * a * a * (centre + reach - t) + cap_volume(rho, rho - reach);
    let props = topo::mass_properties(&cup, tol, topo::test_support::pinned_resolution(tol))
        .expect("the band's props");
    assert!(
        (props.enclosure.volume - (outer - cavity)).abs() <= 1e-12 + props.enclosure.volume_pad,
        "cup volume: got {} (pad {}), want {}",
        props.enclosure.volume,
        props.enclosure.volume_pad,
        outer - cavity
    );
    for delta in [1e-2, 1e-3] {
        mesh::tessellate(&cup, delta, tol)
            .unwrap_or_else(|e| panic!("the band must triangulate at delta = {delta}, got {e:?}"));
    }
}

/// `capped_vessel(r, h, deg)` with its cap SPLIT along the meridian at
/// `u = π` into two faces whose seams meet at the pole: the body, those
/// two faces, and the sphere's radius and centre as `capped_vessel`
/// returns them. Built through the public Euler doors, then minted.
fn split_cap(r: f64, h: f64, deg: f64) -> (Body<f64>, Vec<FaceKey>, f64, f64) {
    let tol = Tol::witness();
    let (mut body, rho, centre) = capped_vessel(r, h, deg);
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
        carrier: geom_brep::StatedCurve::new(carrier),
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
    (body, cap, rho, centre)
}

/// **A void's cap opens to a seamed band too, with the roles swapped.**
/// The hollow capped vessel's void is the vessel eroded by `0.2`, so it
/// has a pole-touching cap of one face. Designated, the void's own face
/// and seam die and its dilated twin survives as the band, ring-free. The outer wall keeps its
/// cavity; the void's wall becomes a cup opening into the gap. Its
/// volume is the outer wall's plus that cup, each a difference of two
/// vessels `w(a, b, ρ)`: a foot of radius `a` standing at `b` under a
/// cap of radius `ρ` about the operand's own centre.
#[test]
fn a_voids_cap_opens_to_a_seamed_band_of_its_twin() {
    let tol = Tol::witness();
    let (hollow, cap, rho) = hollow_capped_vessel();
    assert_eq!(cap.len(), 1, "the void's cap is one face");
    let t = 0.05;
    let shelled = open(&hollow, &cap, t).expect("the void's cap opens");
    let body = topo::test_support::finished("body", topo::Body::clone(&shelled.body), tol);
    assert_eq!(topo::validate_geometric(&body, tol), Ok(()), "tier 3");
    let rim = &shelled.naming.rims[0];
    assert_eq!(rim.side, topo::RimShell::Void);
    for &face in &cap {
        assert!(body.get_face(face).is_none(), "a designated void face dies");
        let twin = shelled.naming.inner_of(face).expect("its twin");
        let data = body.get_face(twin).expect("the twin survives as the band");
        assert!(data.rings.is_empty(), "a seamed band carries no ring");
    }
    assert_eq!(rings_of(&body), 0, "no ring anywhere");

    let (_, _, centre) = capped_vessel(0.5, 0.6, 60.0);
    let w = |a: f64, b: f64, sphere: f64| {
        let reach = (sphere * sphere - a * a).sqrt();
        PI * a * a * (centre + reach - b) + cap_volume(sphere, sphere - reach)
    };
    let outer_wall = w(0.5, 0.0, rho) - w(0.5 - t, t, rho - t);
    let cup = w(0.3 + t, 0.2 - t, rho - 0.2) - w(0.3, 0.2, rho - 0.2);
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

/// **A cap that bulges past its equator opens on its neck.** The cavity's
/// narrower wall meets the sphere below the junction with the vessel's own
/// wall, so the hollow runs on past the cap, and the neck's wall ends in the
/// sphere carried on, facing the hollow: the band is the twin's, and the cap's
/// own face dies.
#[test]
fn a_bulging_cap_opens_where_the_cavity_meets_the_sphere_below_the_wall() {
    let tol = Tol::witness();
    let (r, h, t) = (0.5, 0.6, 0.05);
    let (vessel, rho, centre) = capped_vessel(r, h, 120.0);
    let cap = faces_on(&vessel, geom::SurfaceKind::Sphere);
    let shelled = open(&vessel, &cap, t).expect("the bulging cap opens");
    let body = topo::test_support::finished("body", topo::Body::clone(&shelled.body), tol);
    assert_eq!(topo::validate_geometric(&body, tol), Ok(()), "tier 3");
    let rim = &shelled.naming.rims[0];
    assert_eq!(rim.parts.len(), 1);
    assert_eq!(rim.parts[0].of, topo::RimOutline::Hollow);
    assert!(body.get_face(cap[0]).is_none(), "the opened face dies");
    assert_eq!(rings_of(&body), 0, "a seamed band carries no ring");
    // A foot of radius `a` from `low` up to the sphere, and the sphere from
    // there on.
    let vessel = |a: f64, low: f64| {
        let below = (rho * rho - a * a).sqrt();
        PI * a * a * (centre - below - low) + cap_volume(rho, rho + below)
    };
    let want = vessel(r, 0.0) - vessel(r - t, t);
    let props = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .expect("props");
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-12 + props.enclosure.volume_pad,
        "volume: got {} (pad {}), want {want}",
        props.enclosure.volume,
        props.enclosure.volume_pad,
    );
    mesh::tessellate(&body, 1e-2, tol).expect("the band triangulates");
}

/// **A window on a half-cylinder is a ring, and it meshes.** The
/// D-section's curved face does not wrap, so the cavity's counterpart is
/// glued on as a ring, exactly as on a plane. Tier 3 passes — props reads
/// a cylinder wall bounded by rims and rulings — and the volume is the
/// closed form; the chart lane meshes the ringed wall, and the mesh
/// closes and holds that volume to within its chordal deficit.
#[test]
fn a_d_section_window_opens_to_a_ring_and_meshes() {
    let tol = Tol::witness();
    let (r, h, t) = (0.5, 0.8, 0.05);
    let body = d_section(r, h);
    let wall = faces_on(&body, geom::SurfaceKind::Cylinder);
    assert_eq!(wall.len(), 1, "the half-cylinder is one face");
    let shelled = open(&body, &wall, t).expect("the window opens");
    let cut = topo::test_support::finished("cut", topo::Body::clone(&shelled.body), tol);
    assert_eq!(topo::validate_geometric(&cut, tol), Ok(()), "tier 3");
    assert_eq!(cut.shells().count(), 1, "the rim fuses the cavity in");
    let rim = cut.get_face(wall[0]).expect("the designated face survives");
    assert_eq!(rim.rings.len(), 1, "one ring");
    assert_eq!(shelled.naming.rims[0].parts[0].face, wall[0]);

    let segment = r * r * (t / r).acos() - t * (r * r - t * t).sqrt();
    let want = PI * r * r / 2.0 * h - segment * (h - 2.0 * t);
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

/// **A window on a sphere opens to a ring and passes tier 3.** The
/// sector's sphere face does not wrap, so the cavity's counterpart is
/// glued on as a ring, and the sphere arm measures a face over every
/// loop. The shelled body is valid, its designated face carries the
/// one ring, and its volume is positive and less than the operand's.
#[test]
fn a_sphere_window_opens_to_a_ring_and_passes_tier_3() {
    let tol = Tol::witness();
    let body = topo::test_support::finished("body", dome_sector(1.0, 120.0), tol);
    let zone = faces_on(&body, geom::SurfaceKind::Sphere);
    assert_eq!(zone.len(), 1, "the sector's sphere face is one window");
    let shelled = open(&body, &zone, 0.05).expect("the window opens");
    let cut = topo::test_support::finished("cut", topo::Body::clone(&shelled.body), tol);
    assert_eq!(topo::validate_geometric(&cut, tol), Ok(()), "tier 3");
    let rim = cut.get_face(zone[0]).expect("the designated face survives");
    assert_eq!(rim.rings.len(), 1, "one ring");
    assert_eq!(shelled.naming.rims[0].parts[0].face, zone[0]);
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
/// Opened through the cone, the cavity's counterpart cone is the
/// designated one, and the cone, one face whose seam ends
/// at the apex, is kept as a seamed band: the cavity wall's corner lands on
/// the operand's cone at radius `r − t`, and the apex dies. Opened
/// through the flat cap instead, the cavity runs out through it. Each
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

        let sealed = topo::shell(
            &finished("the operand", body.clone(), tol),
            t,
            tol,
            geom_core::WorkAllowance::ONE,
        )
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

        let opened =
            open(&body, &cone, t).unwrap_or_else(|e| panic!("{what}: the cone opens, got {e:?}"));
        let cup = &opened.body;
        assert_eq!(
            topo::validate_geometric(cup, tol),
            Ok(()),
            "{what}: open, tier 3"
        );
        assert_eq!(
            (cup.shells().count(), rings_of(cup), genus_of(cup)),
            (1, 0, 0),
            "{what}: one shell, a ring-free seamed band, genus 0"
        );
        assert_eq!(
            faces_on(cup, geom::SurfaceKind::Cone),
            cone,
            "{what}: the cone survives as the band, under its key"
        );
        for &f in &cone {
            let surface = cup.face_surface(f);
            assert!(
                matches!(surface, Ok(geom::Surface::Cone(held_cone))
                    if held_cone.apex().equals_exactly(Point3::new(0.0, apex, 0.0))),
                "{what}: the band wears the designated cone, got {surface:?}"
            );
        }
        let lifted = apex + dir * a * slope;
        assert!(
            vertex_at(cup, a, lifted).is_some(),
            "{what}: the cavity wall's corner is on the designated cone at r - t"
        );
        let tip = vertex_at(&body, 0.0, apex).expect("the operand's apex");
        assert!(cup.get_vertex(tip).is_none(), "{what}: the apex dies");
        let (got, pad) = volume(cup);
        let want = outer - column(lifted) - PI * a * a * a * slope / 3.0;
        assert!(
            (got - want).abs() <= 1e-12 + pad,
            "{what}: open volume {got} (pad {pad}), want {want}"
        );
        mesh::tessellate(cup, 1e-2, tol)
            .unwrap_or_else(|e| panic!("{what}: the band triangulates, got {e:?}"));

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
/// at the equator, and the moved corner is that circle: the old corner,
/// carried in by both. So is the same body's at the tangent bullet's
/// scale. Each is tier-3 valid, meshes,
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
        let hollow = topo::shell(
            &finished("the operand", body.clone(), tol),
            t,
            tol,
            geom_core::WorkAllowance::ONE,
        )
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
        let hollow = topo::shell(
            &finished("the operand", body, tol),
            t,
            tol,
            geom_core::WorkAllowance::ONE,
        )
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

/// **A dome that runs smoothly into its wall has no flat end**, and the
/// door met it as a touch that opens into two crossings, with nothing to say
/// which of them the corner becomes.
/// Opening the tangent dome leaves the cavity's sphere at
/// radius `r`, which CROSSES the cavity's cylinder at `r − t` at two
/// stations `h ± √(r² − (r − t)²)`, symmetric about the old corner at
/// the equator. The two touched there, so neither crossing is the way
/// round that the corner had.
#[test]
fn opening_a_tangent_dome_refuses_a_touch_that_opens_to_both_sides() {
    let body = domed_vessel(0.5, 0.6);
    let dome = faces_on(&body, geom::SurfaceKind::Sphere);
    match open(&body, &dome, 0.05) {
        Err(ShellError::NoFlatEnd {
            face,
            why: topo::NoFlatEnd::Smooth,
            error,
            ..
        }) => match *error {
            topo::ReplaceFaceError::TogetherAxialCorner { what, .. } => assert!(
                face == dome[0] && what.contains("cross on both sides"),
                "the refusal names the tie, got {what}"
            ),
            other => panic!("expected the corner solve's tie, got {other:?}"),
        },
        other => panic!("expected no flat end, got {other:?}"),
    }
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

/// **The lineage divides a band's seam into exactly its pieces.** The
/// rim's `seam_pieces` map each piece to the source seam it divides:
/// on an outer wall the first piece keeps the seam's own key, on a void
/// it is the cavity twin's cut seam. Either way the seam's fate lists
/// exactly those edges, the seam itself only where it kept its key.
fn assert_seam_divided(what: &str, shelled: &topo::Shelled<f64>) {
    let rim = &shelled.naming.rims[0];
    let mut seams: Vec<topo::EdgeKey> = rim.seam_pieces.iter().map(|of| of.seam).collect();
    seams.dedup();
    let [seam] = seams[..] else {
        panic!(
            "{what}: the band divides one seam, got {:?}",
            rim.seam_pieces
        )
    };
    let mut want: Vec<topo::Cell> = rim
        .seam_pieces
        .iter()
        .map(|of| topo::Cell::Edge(of.piece))
        .collect();
    want.sort();
    assert_eq!(want.len(), 2, "{what}: one seam piece per band");
    match shelled.lineage().fate(topo::Cell::Edge(seam)) {
        topo::Fate::Divided(division) => {
            let edges = |cells: &[topo::Cell]| -> Vec<topo::Cell> {
                let mut edges: Vec<topo::Cell> = cells
                    .iter()
                    .copied()
                    .filter(|c| matches!(c, topo::Cell::Edge(_)))
                    .collect();
                edges.sort();
                edges
            };
            match rim.side {
                // The outer seam keeps its key: its division is its two
                // pieces and the ring corners they end on, nothing else.
                topo::RimShell::Outer => {
                    let mut got = division.pieces.clone();
                    got.sort();
                    assert_eq!(
                        got, want,
                        "{what}: the seam {seam:?} divides into its pieces"
                    );
                    assert!(
                        !division.minted.is_empty(),
                        "{what}: the pieces end on ring corners the division mints"
                    );
                    for corner in &division.minted {
                        let topo::Cell::Vertex(v) = *corner else {
                            panic!("{what}: a minted cell {corner:?} is no corner");
                        };
                        assert!(
                            want.iter().any(|piece| {
                                let topo::Cell::Edge(e) = *piece else {
                                    return false;
                                };
                                shelled
                                    .body
                                    .edge_vertices(e)
                                    .is_some_and(|(a, b)| a == v || b == v)
                            }),
                            "{what}: the minted corner {v:?} ends a piece"
                        );
                    }
                }
                // A void's operand seam dies with its face, so its
                // division also names the rims; its EDGE pieces are the
                // twin's two.
                topo::RimShell::Void => {
                    assert_eq!(
                        edges(&division.pieces),
                        want,
                        "{what}: the seam {seam:?} divides into its pieces"
                    );
                }
            }
        }
        other => panic!("{what}: the seam {seam:?} is stated divided, got {other:?}"),
    }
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

/// **A tube's wall wraps its period between two boundaries, and opens to
/// two seamed bands.** Each cylinder wall of the full-revolve tube is one
/// face walking its seam from one cap's circle to the other's; its cavity
/// counterpart lies across the middle of it. The rim is a
/// band at each end, between the wall's circle and its cavity twin: the
/// designated face keeps the band at its seam's start under its key, and
/// the band at the end is a new face on the same cylinder, recorded as the
/// rim's one hole row. Neither carries a ring, both ring loops the glue
/// made are retired, and each row's ring stands for one of the wall's two
/// circles. Opening the outer wall extends the cavity out to `ro`, the
/// inner wall in to `ri`; both are tier-3 valid, mesh, and match their
/// closed forms.
#[test]
fn a_tubes_wall_opens_to_two_seamed_bands() {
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
        let [first, hole] = &rim.parts[..] else {
            panic!("{what}: one part for each band, got {:?}", rim.parts)
        };
        assert_eq!(
            first.face, wall[0],
            "{what}: the designated face is the first band"
        );
        let mut bands = walls_of(&cut, radius);
        bands.sort();
        let mut want = vec![wall[0], hole.face];
        want.sort();
        assert_eq!(
            bands, want,
            "{what}: the cylinder carries exactly the two bands"
        );
        for &band in &bands {
            assert!(
                cut.get_face(band).unwrap().rings.is_empty(),
                "{what}: a seamed band carries no ring"
            );
        }
        assert_eq!(
            shelled.naming.dead.loops.len(),
            2,
            "{what}: both glue rings and no other loop are absorbed into the bands' outer loops"
        );
        let stands_for = |rows: &[(topo::EdgeKey, topo::EdgeOrigin)]| -> Vec<topo::EdgeKey> {
            rows.iter()
                .map(|(_, source)| source.edge().expect("a circle's twin is one edge"))
                .collect()
        };
        let (a, b) = (
            stands_for(&first.hollow_edges),
            stands_for(&hole.hollow_edges),
        );
        assert!(
            a.len() == 1 && b.len() == 1 && a[0] != b[0],
            "{what}: each row's ring stands for one circle, a different one each: {a:?}, {b:?}"
        );
        assert!(
            circles.contains(&a[0]) && circles.contains(&b[0]),
            "{what}: the rows' circles are the wall's own"
        );
        for (rows, band) in [
            (&first.hollow_edges, wall[0]),
            (&hole.hollow_edges, hole.face),
        ] {
            assert!(
                boundaries_of(&cut, band).contains(&rows[0].0),
                "{what}: each ring's twin circle bounds its own band"
            );
        }
        // The cavity counterpart's seam dies in the band's surgery: a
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
                    .any(|(twin, _)| *twin == e)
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
        assert_seam_divided(what, &shelled);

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

/// **A void's band wall opens to two bands of its twin.** The tube shelled
/// sealed at `0.08` has a void `[0.38, 0.42] × [0.08, 0.32]` whose walls
/// are bands. Designated at `t = 0.02`, the void's face dies and its
/// dilated twin's wall, on the same cylinder, survives as the two bands;
/// the void's wall becomes a cup opening into the gap. Volume: the outer
/// thin wall plus that cup, the dilated void with its wall pulled back to
/// the designated radius, less the void.
#[test]
fn a_voids_band_wall_opens_to_two_bands_of_its_twin() {
    let tol = Tol::witness();
    let (ri, ro, h, s, t) = (0.3, 0.5, 0.4, 0.08, 0.02);
    let tube = crate::common::shell_operands::tube(ri, ro, h);
    let hollow = topo::shell(
        &finished("the tube", tube, tol),
        s,
        tol,
        geom_core::WorkAllowance::ONE,
    )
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
        assert_eq!(rim.side, topo::RimShell::Void, "{what}: a void designation");
        assert_seam_divided(what, &shelled);
        assert!(
            body.get_face(wall[0]).is_none(),
            "{what}: the designated face dies"
        );
        let [first, hole] = &rim.parts[..] else {
            panic!("{what}: one part for each band, got {:?}", rim.parts)
        };
        let mut bands = walls_of(&body, radius);
        bands.sort();
        let mut want = vec![first.face, hole.face];
        want.sort();
        assert_eq!(
            bands, want,
            "{what}: the twin's two bands, on the designated radius"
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
            carrier: geom_brep::StatedCurve::new(geom::Curve3::line(
                p1,
                geom::stated_direction((p2 - p1) / (p2 - p1).norm()),
            )),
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
            carrier: geom_brep::StatedCurve::new(geom::Curve3::line(
                ends.0,
                geom::stated_direction((ends.1 - ends.0) / (ends.1 - ends.0).norm()),
            )),
            param_start: 0.0,
            param_end: (ends.1 - ends.0).norm(),
        },
        tol,
    )
    .unwrap();
    topo::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// **A band of two branches does not open yet**: the tube's outer wall
/// split along a second ruling wraps between its two circles as two faces
/// meeting along two seams, and the two-band surgery cuts one seam of one
/// face. Refused naming the shape, on the first designated face.
#[test]
fn a_band_of_two_branches_refuses_typed() {
    let body = split_tube(0.3, 0.5, 0.4);
    let wall = walls_of(&body, 0.5);
    assert_eq!(wall.len(), 2, "the outer wall is split in two");
    match open(&body, &wall, 0.05) {
        Err(ShellError::OpenFaceRimNotExpressible { face, what }) => {
            assert_eq!(face, wall[0], "the refusal names the first designated face");
            assert!(what.contains("one face walking one seam"), "got {what:?}");
        }
        other => panic!("expected the band's shape refusal, got {other:?}"),
    }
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

/// The volume left of the cap `z ≥ h` opened at thickness `t`.
fn rim_volume(h: f64, t: f64) -> f64 {
    cap_volume(1.0, 1.0 - h) - cap_volume(1.0, 1.0 - h - t)
}

/// The opened `shelled` is one seamed band between two discs, holds
/// `volume`, and meshes closed.
fn is_a_seamed_band(at: &str, shelled: &topo::Shelled<f64>, volume: f64) {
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

/// **A cap opens to a seamed band wherever its pole lies in its disc.**
/// Its pole is tilted so that the axis pierces the cut's plane at `d` of
/// the rim's radius, `k` eighteenths of a turn round: the rim winds the
/// sphere's chart at each, however near the axis passes to it.
#[test]
fn a_cap_whose_pole_is_near_its_rim_opens_to_a_seamed_band() {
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
        is_a_seamed_band(&at, &opened(&cap, 0.01).expect(&at), rim_volume(0.5, 0.01));
    }
}

/// **A cap whose rim passes through the far pole opens to a seamed band
/// too.** The rim's one vertex is the pole, so the rim has no turn about
/// the axis; the cap holds the near pole inside, and its boundary goes
/// round that. With the rim off the pole by rounding, or by about ε at
/// the default tolerance, the cap opens the same way, or its cut or its
/// opening refuses.
#[test]
fn a_cap_whose_rim_passes_through_a_pole_opens_to_a_seamed_band() {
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
                Ok(shelled) => is_a_seamed_band(&at, &shelled, rim_volume(h, 0.01)),
                Err(e) => assert!(off != 0.0, "{at}: {e:?}"),
            }
        }
    }
}

/// **A ball's wedge opens, both poles its vertices.** Its sphere face is
/// a window between two meridians, and its boundary passes through both
/// poles: neither is inside it, so it does not wrap.
#[test]
fn a_wedge_of_a_ball_opens_with_both_poles_its_vertices() {
    let tol = Tol::witness();
    let half_disc = vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)];
    let turn = sweep::Revolution::Partial(120.0f64.to_radians());
    let wedge = sweep::test_support::revolved_about_y(half_disc, turn, tol);
    let shelled =
        open(&wedge, &faces_on(&wedge, geom::SurfaceKind::Sphere), 0.05).expect("the wedge opens");
    let body = finished("the wedge", Body::clone(&shelled.body), tol);
    assert_eq!(rings_of(&body), 1, "its rim is a ring");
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

/// The volume left of [`bored_zone`] opened through its sphere at `t`.
fn opened_zone_volume(a: f64, b: f64, t: f64) -> f64 {
    let bored =
        |a: f64, b: f64, r: f64| PI * ((b - a) - (b.powi(3) - a.powi(3)) / 3.0 - r * r * (b - a));
    bored(a, b, 0.2) - bored(a + t, b - t, 0.2 + t)
}

/// **A bored zone whose axis passes near one rim opens to two seamed
/// bands.** The rim at `z = b` winds, though the axis passes a hundredth
/// of its radius inside it, so the slit joining the zone's two rims is
/// read as a band's seam.
#[test]
fn a_bored_zone_whose_pole_is_near_a_rim_opens_to_two_bands() {
    let (a, b, t) = (0.2, 0.6, 0.01);
    let zone = bored_zone(a, b, 1.0);
    let shelled = opened(&zone, t).expect("the zone opens");
    is_a_shell_of("the zone", &shelled, (8, 4), opened_zone_volume(a, b, t));
}

/// **A bored zone about the equator refuses there today**, typed. Its
/// chart wraps, but the reduction reads one of the slit's sides as a hole
/// in the other, so the zone is not handed on as a band between its two
/// rims. The refusal is what the op answers now and no rule: the zone is a
/// band like the one above.
#[test]
fn a_bored_zone_about_the_equator_with_its_pole_near_a_rim_refuses() {
    for k in [1.0, 2.0] {
        let refused = opened(&bored_zone(-0.5, 0.5, k), 0.01);
        assert!(
            matches!(refused, Err(ShellError::OpenFaceRimNotExpressible { .. })),
            "direction {k}: {:?}",
            refused.err()
        );
    }
}
