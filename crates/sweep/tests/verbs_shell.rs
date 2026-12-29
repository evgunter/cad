//! **`shell` at the body**: sealed and opened.
//!
//! The sealed arm is checked against closed forms (a box and a solid of
//! revolution both have exact volumes and areas), against the shell
//! roles (`Outer` + `Void`, decided rather than declared), and — the
//! structural claim that matters — against the verdict log: the general
//! crossing pipeline must not run, which is a fact about what the verb
//! DID, not a sentence about what it meant to do.
//!
//! The opened arm is checked the same way, plus the shape of the rim:
//! one shell, one annular face, its ring on the designated face's own
//! surface.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::approx::band;
use crate::common::census::{genus_of, rings_of};
use crate::common::charts::{charts, moves_by};
use crate::common::oracles::box_volume;
use crate::common::shell_operands::{
    bowl_sector, capped_vessel, hollow_box, hollow_capped_vessel, lipped_block, outer_and_void,
    roles_by_solid, tube, two_void_box, vessel,
};
use crate::common::stations::cut_stations;
use crate::common::torus_walls::{
    assert_hollow_volume, disc_cut_volume, klein_elbow, strip_cut_volume,
};
use geom_core::k_stats::Bracket;
use geom_core::{Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, ProfileLoop, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::test_support::{block, corners, prism, tube_frame};
use sweep::test_support::{extruded, finished, revolved_about_y, sketch_at};
use sweep::{
    Extrusion, Revolution, RevolveAxis, TubeWindow, extrude, revolve, tube_along_arc_hollow,
};
use topo::ThicknessRefusal;
use topo::construction::Construct;
use topo::{Body, FaceKey, LoopBoundary, RimShell, ShellError, ShellKey, ShellRole};

/// The planar face whose origin sits at height `y` (the caps).
fn plane_face_at(body: &Body<f64>, y: f64) -> FaceKey {
    body.faces()
        .find(|(fk, _)| {
            matches!(
                body.face_surface(*fk),
                Ok(geom::Surface::Plane { frame, .. })
                    if (frame.origin().z - y).abs() < 1e-9 && frame.axis().x.abs() < 1e-9 && frame.axis().y.abs() < 1e-9
            )
        })
        .map(|(k, _)| k)
        .unwrap_or_else(|| panic!("no z = {y} cap"))
}

// ---------------------------------------------------------------------
// The sealed arm
// ---------------------------------------------------------------------

/// **The sealed shelled box.** Two shells in one solid, roles DECIDED
/// (not declared), and the volume is the closed form of the wall.
#[test]
fn a_sealed_shelled_box_is_an_outer_and_a_void() {
    let (w, d, h, t) = (2.0, 3.0, 4.0, 0.25);
    let hollow = topo::shell(
        &finished(
            "the operand",
            block::<f64>(w, d, h, Tol::witness()),
            Tol::witness(),
        ),
        t,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("a box thicker than twice the wall shells")
    .body;

    assert_eq!(
        topo::validate_geometric(&hollow, Tol::witness()),
        Ok(()),
        "tier 3 on the sealed thin box"
    );
    assert_eq!(hollow.shells().count(), 2, "outer boundary plus cavity");
    assert_eq!(hollow.solids().count(), 1, "one solid, two shells");

    let hollow_at_rest = topo::test_support::finished(
        "the measured body",
        topo::Body::clone(&hollow),
        Tol::witness(),
    );
    let roles =
        topo::classify_shells(&hollow_at_rest, Tol::witness()).expect("the shells classify");
    let mut kinds: Vec<ShellRole> = roles.iter().map(|c| c.role).collect();
    kinds.sort_by_key(|r| format!("{r:?}"));
    assert_eq!(
        kinds,
        vec![ShellRole::Outer, ShellRole::Void],
        "one outer boundary, one cavity"
    );

    let props = topo::mass_properties(
        &hollow_at_rest,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("a planar body's props");
    let want = w * d * h - (w - 2.0 * t) * (d - 2.0 * t) * (h - 2.0 * t);
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-12,
        "the wall's volume is outer minus inner: got {}, want {want}",
        props.enclosure.volume
    );
}

/// **The structural claim: no crossing machinery runs.** The sealed
/// shell is the boolean's degenerate no-crossing arm, and this row is
/// the FACT rather than the intention — the verdict log records every
/// decided predicate, and none of the crossing pipeline's may appear.
///
/// The fixture is deliberately boolean-ADMISSIBLE (planes throughout),
/// so a reroute through `subtract` would genuinely run the pipeline and
/// this row would see it.
///
/// **The validator's own `bool_` predicates and the offset door's pruning
/// are allowed, and naming them is the point.** The verb ends in a tier-3 validation, whose check
/// 10 (shell winding) probes a vertex of each shell of a multi-shell solid
/// against the other shells through
/// `topo::solid_contain::point_in_solid_faces`, the boolean's containment
/// fallback. On these planar fixtures it logs two names:
/// `topo::SolidPointRead::OnPlane`, whether the point lies on a face's plane,
/// and `topo::SolidPointRead::Read`, which side of the shell a point off
/// every face lies on, the one answer its rays leave
/// (`topo::ray_walk::walk` records nothing of a ray). It is a containment
/// read, never a crossing.
///
/// The offset door reads each moved face's edges against each other
/// (`topo`'s `edges_apart`) and passes over a pair that
/// `topo::SeparatingRead` finds apart, the pruning that the pipeline uses
/// too. On these bodies it finds every pair apart or joined.
///
/// These names are shared, which is why a silent prefix filter would be
/// the wrong shape here. Allowing them by name keeps the claim exact.
///
/// **What this pin does and does not cover.** It reads the log for
/// `bool_`-prefixed predicates, which is the crossing pipeline's own
/// vocabulary, and claims that the boolean's machinery did not run. It
/// says nothing of the section march (`ssi_*`), which a shell runs for an
/// edge whose two moved walls meet in no closed form
/// (`shell_pipe_tee`'s rows); none of the bodies here has one.
const SHARED_READS: &[geom_core::Predicate] = &[
    topo::SolidPointRead::OnPlane.erased(),
    topo::SolidPointRead::Read.erased(),
    topo::SeparatingRead::Axis.erased(),
    topo::SeparatingRead::Gap.erased(),
];

#[test]
fn shell_runs_no_intersection_machinery() {
    let body = block::<f64>(2.0, 3.0, 4.0, Tol::witness());
    let bracket = Bracket::open();
    let hollow = topo::shell(
        &finished("the operand", body.clone(), Tol::witness()),
        0.25,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("it shells")
    .body;
    let verdicts = bracket.finish().verdicts;
    assert!(!verdicts.is_empty(), "the verb decided something");
    let crossing: Vec<geom_core::Predicate> = verdicts
        .iter()
        .map(|v| v.predicate)
        .filter(|&p| crate::common::crossing::decided_by_crossing(p) && !SHARED_READS.contains(&p))
        .collect();
    assert!(
        crossing.is_empty(),
        "the sealed shell must not run the crossing pipeline; it decided {crossing:?}"
    );
    assert_eq!(hollow.shells().count(), 2);
}

/// **The sealed shelled vessel** — a solid of revolution, so the wall
/// is a cylinder pair and the caps are annuli. Closed forms both.
#[test]
fn a_sealed_shelled_vessel_matches_its_closed_form() {
    let (r, h, t) = (1.0, 2.0, 0.2);
    let hollow = topo::shell(
        &finished("the operand", vessel(r, h), Tol::witness()),
        t,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the vessel shells")
    .body;
    assert_eq!(
        topo::validate_geometric(&hollow, Tol::witness()),
        Ok(()),
        "tier 3 on the sealed vessel"
    );
    assert_eq!(hollow.shells().count(), 2);

    let props = topo::mass_properties(
        &hollow,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("the vessel's props");
    let want = core::f64::consts::PI * (r * r * h - (r - t) * (r - t) * (h - 2.0 * t));
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-9 + props.enclosure.volume_pad,
        "wall volume: got {} (pad {}), want {want}",
        props.enclosure.volume,
        props.enclosure.volume_pad
    );
}

// ---------------------------------------------------------------------
// The opened arm
// ---------------------------------------------------------------------

/// **The opened shelled box: a cup.** One shell (the cavity fused into
/// the boundary through the rim), the designated face now annular, its
/// ring on its own surface, tier-3 valid, and the volume is the same
/// closed form as the sealed wall PLUS the lid the opening removed —
/// which is the whole content of "the wall thickness shows".
#[test]
fn an_opened_shelled_box_is_a_closed_thin_solid_with_a_rim() {
    let (w, d, h, t) = (2.0, 3.0, 4.0, 0.25);
    let body = block(w, d, h, Tol::witness());
    let top = plane_face_at(&body, h);
    let cup = topo::shell_open(
        &finished("the operand", body.clone(), Tol::witness()),
        t,
        &[top],
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("a box opens at its top")
    .body;

    assert_eq!(
        topo::validate_geometric(&cup, Tol::witness()),
        Ok(()),
        "tier 3 on the cup"
    );
    assert_eq!(
        cup.shells().count(),
        1,
        "the rim fuses the cavity into the boundary — genus rises, nothing opens"
    );
    let rim = cup
        .get_face(top)
        .expect("the designated face survives as the rim");
    assert_eq!(rim.rings.len(), 1, "the rim carries exactly one ring");

    let props = topo::mass_properties(
        &cup,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("a planar body's props");
    // The cup is the sealed wall plus the lid that is no longer there:
    // equivalently, the box minus a cavity that runs to the top.
    let want = w * d * h - (w - 2.0 * t) * (d - 2.0 * t) * (h - t);
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-12,
        "cup volume: got {}, want {want}",
        props.enclosure.volume
    );
}

/// Opening TWO opposite faces gives a tube — one shell still, two rims,
/// and the closed form says so.
#[test]
fn opening_two_faces_gives_two_rims_and_one_shell() {
    let (w, d, h, t) = (2.0, 3.0, 4.0, 0.25);
    let body = block(w, d, h, Tol::witness());
    let (top, bottom) = (plane_face_at(&body, h), plane_face_at(&body, 0.0));
    let tubey = topo::shell_open(
        &finished("the operand", body.clone(), Tol::witness()),
        t,
        &[top, bottom],
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("a box opens at both caps")
    .body;
    assert_eq!(
        topo::validate_geometric(&tubey, Tol::witness()),
        Ok(()),
        "tier 3 on the two-ended tube"
    );
    assert_eq!(tubey.shells().count(), 1);
    let props = topo::mass_properties(
        &tubey,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("props");
    let want = w * d * h - (w - 2.0 * t) * (d - 2.0 * t) * h;
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-12,
        "tube volume: got {}, want {want}",
        props.enclosure.volume
    );
}

// ---------------------------------------------------------------------
// The hollow operand: every boundary thickens
//
// `shell(S, t)` on a hollow `S` erodes the outer shell inward and
// dilates every void outward, and returns one thin solid per operand
// shell. Every number here is a closed form of an existing fixture.
// ---------------------------------------------------------------------

/// The row-1 closed form: `[V(2,3,4) − V(1.9,2.9,3.9)]` is the outer
/// wall's term, `[V(1.6,2.6,3.6) − V(1.5,2.5,3.5)]` the void's.
const OUTER_TERM: fn() -> f64 = || box_volume(2.0, 3.0, 4.0) - box_volume(1.9, 2.9, 3.9);
const INNER_TERM: fn() -> f64 = || box_volume(1.6, 2.6, 3.6) - box_volume(1.5, 2.5, 3.5);

/// **The ruled composition.** `shell(shell(block(2,3,4, Tol::witness()), 0.25), 0.05)`:
/// two solids, four shells, tier 3 green, one `Outer` and one `Void`
/// PER SOLID, the volume the sum of the two walls' closed forms, and
/// every operand face resolving in the result under its own key in
/// its own shell.
#[test]
fn shelling_a_hollow_box_thickens_every_boundary() {
    let tol = Tol::witness();
    let hollow = hollow_box();
    let shelled = topo::shell(
        &finished("the operand", hollow.clone(), tol),
        0.05,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("a hollow box shells");
    let body = topo::test_support::finished("body", topo::Body::clone(&shelled.body), tol);
    assert_eq!(topo::validate_geometric(&body, tol), Ok(()), "tier 3");
    assert_eq!(body.solids().count(), 2, "one thin solid per operand shell");
    assert_eq!(body.shells().count(), 4, "two shells per thin solid");
    for (solid, kinds) in roles_by_solid(&body) {
        assert_eq!(
            kinds,
            vec![ShellRole::Outer, ShellRole::Void],
            "{solid:?}: one outer boundary and one cavity"
        );
    }
    let props = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .expect("a planar body's props");
    let want = OUTER_TERM() + INNER_TERM();
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-12,
        "two walls: got {}, want {want}",
        props.enclosure.volume
    );
    for (face, data) in hollow.faces() {
        let got = body
            .get_face(face)
            .unwrap_or_else(|| panic!("operand face {face:?} resolves in the result"));
        assert_eq!(got.shell, data.shell, "{face:?} stays in its own shell");
    }
    for (shell, data) in hollow.shells() {
        let got = body
            .get_shell(shell)
            .unwrap_or_else(|| panic!("operand shell {shell:?} resolves in the result"));
        assert_eq!(got.faces, data.faces, "{shell:?} keeps its face list");
    }
}

/// **The record on a hollow operand.** `outer` has one row per operand
/// face of BOTH shells, equal columns; every `inner` row is a twin one
/// wall INTO THE MATERIAL from its source — on the void's faces too,
/// which is the "one rule, no void-specific sign" claim made
/// checkable; `thickened` names the operand's solid for its outer
/// shell and the minted solid for its void.
#[test]
fn the_hollow_boxs_record_names_both_walls_and_their_thin_solids() {
    let tol = Tol::witness();
    let t = 0.05;
    let hollow = hollow_box();
    let (outer, void) = outer_and_void(&hollow);
    let (operand_solid, _) = hollow.solids().next().expect("one solid");
    let shelled = topo::shell(
        &finished("the operand", hollow.clone(), tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("a hollow box shells");
    let (body, record) = (&*shelled.body, &shelled.naming);

    let operand_faces: Vec<FaceKey> = hollow.faces().map(|(k, _)| k).collect();
    assert_eq!(operand_faces.len(), 12, "six walls, six cavity walls");
    assert_eq!(
        record.outer,
        operand_faces.iter().map(|&f| (f, f)).collect::<Vec<_>>(),
        "outer: one row per operand face of both shells, equal columns, arena order"
    );
    assert_eq!(
        record
            .inner
            .iter()
            .map(|(_, s)| s.face())
            .collect::<Vec<_>>(),
        operand_faces.iter().map(|&f| Some(f)).collect::<Vec<_>>(),
        "inner: one twin row per operand face, arena order"
    );
    let operand_shells: Vec<ShellKey> = hollow.shells().map(|(k, _)| k).collect();
    for (&(twin, _), &src) in record.inner.iter().zip(&operand_faces) {
        let twin_shell = body.get_face(twin).expect("the twin resolves").shell;
        assert!(
            !operand_shells.contains(&twin_shell),
            "a twin lives on a clone shell, never on an operand shell"
        );
        let (o_src, outward) = plane_of(&hollow, src);
        let (o_twin, _) = plane_of(body, twin);
        let inward = (o_twin - o_src).dot(-outward);
        assert!(
            (inward - t).abs() < 1e-12,
            "the twin of {src:?} sits {inward} into the material, not the wall {t}"
        );
    }
    assert_eq!(
        record.thickened.len(),
        2,
        "one thickened row per operand shell"
    );
    assert_eq!(
        record.thickened,
        vec![
            (operand_solid, outer),
            (body.get_shell(void).expect("the void survives").solid, void),
        ],
        "thickened: the operand's solid for its outer shell, the minted one for its void"
    );
    assert_ne!(
        record.thickened[1].0, operand_solid,
        "the void's wall is a NEW solid"
    );
    assert!(record.rims.is_empty());
    assert_eq!(record.dead, topo::ShellRetired::default());
}

/// **The clearance gate is shell-blind.** At `t = 0.15` the 0.25 wall
/// between the outer shell and the void cannot hold two 0.15 walls,
/// and the refusal names one face of each shell.
#[test]
fn the_clearance_gate_reads_across_shells() {
    let hollow = hollow_box();
    let (outer, void) = outer_and_void(&hollow);
    let e = topo::shell(
        &finished("the operand", hollow.clone(), Tol::witness()),
        0.15,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect_err("0.25 < 0.30 refuses");
    let ShellError::WallClearance {
        face,
        other,
        gap,
        needed,
    } = e
    else {
        panic!(
            "expected the wall-clearance gate, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        );
    };
    assert!((gap - 0.25).abs() < 1e-12, "the wall is 0.25, got {gap}");
    assert!(
        (needed - 0.30).abs() < 1e-12,
        "two walls need 0.30, got {needed}"
    );
    let shell_of = |f: FaceKey| hollow.get_face(f).expect("names an operand face").shell;
    let mut named = vec![shell_of(face), shell_of(other)];
    named.sort();
    let mut both = vec![outer, void];
    both.sort();
    assert_eq!(
        named, both,
        "one face of the outer shell and one of the void"
    );
}

/// **The clearance gate reads a footprint off its arcs, not its
/// vertices.** Two cylindrical voids, each rim two semicircles meeting
/// at azimuths 0 and π, stacked with `0.4` of material between the
/// lower one's roof and the upper one's floor and their axes `1.0`
/// apart in `y`: the discs (radius 1) overlap in plan, so `t = 0.3`
/// cannot fit two walls. Every vertex of both caps lies on the line
/// through its own centre along `x`, so the vertex boxes — grown by
/// `t` — stand `0.4` apart in `y`; only the arcs carry the overlap.
#[test]
fn the_clearance_gate_reads_arc_bounded_footprints() {
    let tol = Tol::witness();
    let void = |cy: f64, z0: f64| {
        sweep::test_support::cylinder_of_arcs_at(2, 1.0, Point2::new(3.0, cy), z0, 1.8, tol)
    };
    let one = crate::common::cavity::cut("lower void", &block(6.0, 6.0, 6.0, tol), &void(2.5, 1.0));
    let body = crate::common::cavity::cut("upper void", &one, &void(3.5, 3.2));
    assert_eq!(body.shells().count(), 3, "outer plus two voids");
    let e = topo::shell(
        &finished("the operand", body.clone(), tol),
        0.3,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect_err("0.4 < 0.6 under overlapping caps refuses");
    let ShellError::WallClearance {
        face,
        other,
        gap,
        needed,
    } = e
    else {
        panic!(
            "expected the wall-clearance gate, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        );
    };
    assert!((gap - 0.4).abs() < 1e-12, "the wall is 0.4, got {gap}");
    assert!(
        (needed - 0.6).abs() < 1e-12,
        "two walls need 0.6, got {needed}"
    );
    let mut named = [face, other];
    named.sort();
    let mut caps = [plane_face_at(&body, 2.8), plane_face_at(&body, 3.2)];
    caps.sort();
    assert_eq!(
        named, caps,
        "the lower void's roof and the upper void's floor"
    );
}

/// **An arm between two nearly antiparallel walls**: the prism of an
/// L-shaped profile extruded `h`, whose arm stands on the shelf
/// `y = 0.5` for `len`, between the wall `x = 3` and a notch wall
/// `w_top` from it at the arm's top and `w_foot` at its foot.
fn arm_prism(len: f64, w_top: f64, w_foot: f64, h: f64) -> Body<f64> {
    prism(
        corners(&arm_outline(1.0, len, w_top, w_foot)),
        h,
        Tol::witness(),
    )
}

/// [`arm_prism`]'s profile, every length scaled by `s`.
fn arm_outline(s: f64, len: f64, w_top: f64, w_foot: f64) -> Vec<(f64, f64)> {
    let top = 0.5 + len;
    [
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, top),
        (3.0 - w_top, top),
        (3.0 - w_foot, 0.5),
        (0.0, 0.5),
    ]
    .iter()
    .map(|&(x, y)| (s * x, s * y))
    .collect()
}

/// `body` shelled at `t` refuses `WallClearance`, naming the arm's two
/// walls.
fn assert_the_arm_walls_refuse(body: &Body<f64>, t: f64, why: &str) {
    let e = topo::shell(
        &finished("the operand", body.clone(), Tol::witness()),
        t,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect_err(why);
    let ShellError::WallClearance { face, other, .. } = e else {
        panic!(
            "{why}: expected the wall-clearance gate, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        );
    };
    let normal_x = |f: FaceKey| match body.face_surface(f) {
        Ok(geom::Surface::Plane { frame, .. }) => {
            let normal = frame.axis();
            normal.x.abs()
        }
        _ => panic!("{f:?} is planar"),
    };
    assert!(
        normal_x(face) > 0.99 && normal_x(other) > 0.99,
        "{why}: the refusal names the two arm walls"
    );
}

/// **A wall tilted a little off antiparallel is still a wall.** The
/// arm is `0.25`–`0.26` wide, tilted `0.02` rad: far outside any
/// coincidence band, but its drift across the pair is under one wall
/// `t = 0.15`, so the gate reads it, and `0.26 < 0.3` refuses.
#[test]
fn the_clearance_gate_reads_a_slightly_tilted_wall() {
    assert_the_arm_walls_refuse(
        &arm_prism(0.5, 0.25, 0.26, 1.0),
        0.15,
        "a 0.26 arm cannot hold two 0.15 walls",
    );
}

/// **A tall part keeps the window the cosine read.** A prism `100`
/// tall with an arm `2` long and `0.0015` wide at its top, shelled at
/// `t = 0.001`, its notch wall tilted by `0.3·√(2ε)` — inside the
/// cosine's window at this run's `ε`. At the coarse rows (`ε ≥ 1e-9`)
/// the planes drift by more than one wall across the part's extent, so
/// only that window reads the pair; at `1e-12` the drift is under a
/// wall and the levered window reads it too. Either way it refuses.
#[test]
fn the_clearance_gate_reads_a_near_parallel_wall_on_a_tall_part() {
    let tilt = 0.3 * (2.0 * Tol::witness().eps()).sqrt();
    assert_the_arm_walls_refuse(
        &arm_prism(2.0, 0.0015, 0.0015 + 2.0 * tilt, 100.0),
        0.001,
        "an arm 0.0015 wide cannot hold two 0.001 walls",
    );
}

/// **The gap is taken short by the drift.** The arm is `0.104` wide at
/// its top and `0.098` at its foot, at `t = 0.05`: the walls cross at
/// the foot, while the plane gap the gate measures between the faces'
/// origins is `0.101`, over two walls. Read as parallel the pair would
/// clear and the verb would build crossing offsets; the drift across
/// the pair takes the gap under `2t`, and it refuses.
#[test]
fn the_clearance_gate_takes_a_tilted_gap_short_by_its_drift() {
    assert_the_arm_walls_refuse(
        &arm_prism(1.0, 0.104, 0.098, 1.0),
        0.05,
        "an arm 0.098 wide at its foot cannot hold two 0.05 walls",
    );
}

/// `body` shelled at `t` refuses [`topo::ReplaceFaceError::MovedEdgesMeet`]
/// at one of the two end faces, whose moved outline crosses itself where
/// the arm's two moved walls do.
fn assert_the_tilted_arm_walls_cross(body: &Body<f64>, t: f64, why: &str) {
    let e = topo::shell(
        &finished("the operand", body.clone(), Tol::witness()),
        t,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect_err(why);
    let ShellError::Face { face, error } = &e else {
        panic!(
            "{why}: expected the moved walls to cross, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        );
    };
    assert!(
        matches!(**error, topo::ReplaceFaceError::MovedEdgesMeet { .. }),
        "{why}: {error:?}"
    );
    let normal = match body.face_surface(*face) {
        Ok(geom::Surface::Plane { frame, .. }) => frame.axis(),
        _ => panic!("{face:?} is planar"),
    };
    assert!(
        normal.z.abs() > 1.0 - 1e-12,
        "{why}: the outline that crosses is an end face's, got normal {normal:?}"
    );
}

/// The foot width at which the notch wall's moved foot corner reaches
/// the moved wall `x = 3 − t`, for a notch wall that leans `lean` over
/// the arm's `len`, in the arm's unscaled units. Moving the notch wall in
/// by `t` and the shelf down by `t`, their corner stands
/// `t·(√(len² + lean²) + lean)/len` past the foot, so the two moved
/// walls meet when the foot is that plus `t` wide.
fn crossing_foot(t: f64, len: f64, lean: f64) -> f64 {
    t + t * (len.hypot(lean) + lean) / len
}

/// The sealed volume of the arm prism scaled by `s` at `t`: the
/// outline's area times its height, less the inset outline's area
/// times the cavity's height, valid while the inset does not cross.
fn arm_volume(s: f64, len: f64, w_top: f64, w_foot: f64, h: f64, t: f64) -> f64 {
    let pts = arm_outline(s, len, w_top, w_foot);
    shoelace(&pts) * h - shoelace(&inset(&pts, t)) * (h - 2.0 * t)
}

/// **Two walls meeting at an angle cross where the arm is thin.** The
/// arm is `0.5` wide at its top and `0.2` at its foot, its notch wall
/// leaning `0.54` rad off antiparallel to the wall `x = 3`: outside
/// both of the squarely-facing windows, so no gap is read. At
/// `t = 0.15` the two moved walls meet below `y ≈ 0.75`, and with them the
/// outlines of the cavity's two ends.
#[test]
fn two_tilted_walls_whose_offsets_cross_refuse_typed() {
    assert_the_tilted_arm_walls_cross(
        &arm_prism(0.5, 0.5, 0.2, 1.0),
        0.15,
        "a 0.2 foot under a 0.54 rad lean cannot hold two 0.15 walls",
    );
}

/// **A long thin arm at a fine wall.** `100` long, `1` wide at its top
/// and `0.0015` at its foot, at `t = 0.001`: the lean is `0.01` rad,
/// whose drift across the part is far over one wall and whose cosine is
/// far outside the band, so neither squarely-facing window reads it.
#[test]
fn a_long_thin_tilted_arm_refuses_typed() {
    assert_the_tilted_arm_walls_cross(
        &arm_prism(100.0, 1.0, 0.0015, 1.0),
        0.001,
        "a 0.0015 foot cannot hold two 0.001 walls",
    );
}

/// **A cut corner that a thick wall moves past its neighbour refuses, on a
/// solid about one axis.** A disc of radius 10 mm about `(60, 0)` in radius
/// and height, cut flat at a height of 8 and with the corner cut from
/// `(64, 8)` to the disc's rim at 40°, is revolved through a part of a turn.
/// The flat, the cut and the rim each move in by the wall. The flat and the
/// cut end on one point of the moved rim at 7.49 mm, and past that the cut's
/// two corners have changed places: the moved rim and the moved flat cross
/// before either reaches its corner. The finished body then passes tier 3,
/// and its volume is wrong. Under it the shell is sound, its cavity's
/// corners in the order they stood in. Red where the door for one axis does
/// not ask whether two edges meet.
#[test]
fn a_turned_cut_corner_the_wall_moves_past_its_neighbour_refuses() {
    let tol = Tol::witness();
    let cut = 40.0_f64.to_radians();
    let turn = 2.0 * core::f64::consts::PI + cut - f64::atan2(0.008, -0.006);
    let rim = (0.06 + 0.01 * cut.cos(), 0.01 * cut.sin());
    for part in [0.4, 1.0, 2.0] {
        let section = vec![
            (Point2::new(rim.0, rim.1), 0.0),
            (Point2::new(0.064, 0.008), 0.0),
            (Point2::new(0.054, 0.008), (turn / 4.0).tan()),
        ];
        let body = revolved_about_y(section, Revolution::Partial(part), tol);
        let body = finished("the turned part", body, tol);
        let shell = |t: f64| topo::shell(&body, t, tol, geom_core::WorkAllowance::ONE);
        for t in [0.0070, 0.0074] {
            let out = shell(t).unwrap_or_else(|e| panic!("turned {part}, wall {t}: {e}"));
            let records = topo::ContactRecords::default();
            let sound = topo::validate_pseudomanifold(&out.body, &records, tol);
            assert!(sound.is_ok(), "turned {part}, wall {t}: {sound:?}");
        }
        for t in [0.0076, 0.0080, 0.0085] {
            let refused = shell(t).map(|_| ()).unwrap_err();
            let ShellError::Face { face, error } = &refused else {
                panic!("turned {part}, wall {t}: {refused:?}");
            };
            assert!(
                matches!(&**error, topo::ReplaceFaceError::MovedEdgesMeet { face: named, .. }
                    if named == face),
                "turned {part}, wall {t}: {refused:?}"
            );
            assert!(refused.to_string().contains("use a thinner wall"));
        }
    }
}

/// **A cavity too small to read refuses, and is not passed as clear.** A
/// rod of two half-round walls, whose cavity is a rod 1.5 escalations in
/// radius: whether a wall's seam meets the rim again, beside the corner that
/// they share, is less than the band tells apart, and the door says that it
/// has no answer. At ten escalations it builds. Red where a pair with no
/// answer is passed.
#[test]
fn a_cavity_too_small_to_read_refuses() {
    let tol = Tol::witness();
    let (e, t) = (band().escalate(), 0.001);
    let shell = |radius: f64| {
        let r = t + radius * e;
        let rim = vec![(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)];
        let long = 2.0 * t + 30.0 * e;
        let rod = extruded(sketch_at(0.0), vec![bulge_loop(rim)], long, tol);
        let rod = finished("the rod", rod, tol);
        topo::shell(&rod, t, tol, geom_core::WorkAllowance::ONE).map(|_| ())
    };
    shell(10.0).unwrap_or_else(|e| panic!("ten escalations: {e}"));
    let refused = shell(1.5).unwrap_err();
    let ShellError::Face { face, error } = &refused else {
        panic!("{refused:?}");
    };
    assert!(
        matches!(&**error, topo::ReplaceFaceError::MovedEdgesUnread { face: named, .. }
            if named == face),
        "{refused:?}"
    );
}

/// **A wedge at the same lean that is thick everywhere still shells.**
/// The arm leans as the crossing one does (`0.3` over `0.5`) but is
/// `0.5` wide at its foot, so its moved walls stay apart at `t = 0.15`:
/// it builds, tier 3, with the closed-form volume. A dihedral cut-off
/// at this lean would refuse it.
#[test]
fn a_thick_wedge_at_the_crossing_lean_shells_to_its_closed_form() {
    let tol = Tol::witness();
    let t = 0.15;
    let body = arm_prism(0.5, 0.8, 0.5, 1.0);
    let hollow = topo::shell(
        &finished("the wedge", body, tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .unwrap_or_else(|e| {
        panic!(
            "a 0.5 foot holds two 0.15 walls, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    })
    .body;
    assert_eq!(topo::validate_geometric(&hollow, tol), Ok(()), "tier 3");
    let props = topo::mass_properties(&hollow, tol, topo::test_support::pinned_resolution(tol))
        .expect("props");
    let want = arm_volume(1.0, 0.5, 0.8, 0.5, 1.0, t);
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-12,
        "the wedge's wall is {want}, got {}",
        props.enclosure.volume
    );
}

/// **The read is the crossing itself, at metre and millimetre
/// extents.** At the crossing lean, a foot `2%` of a wall narrower
/// than [`crossing_foot`] refuses and one `2%` wider shells to its
/// closed form. Both feet are wider than `2t`, so a read of the
/// operand faces' least distance against `2t` would pass the crossing
/// one: the moved notch wall reaches past its concave foot corner.
#[test]
fn the_tilted_read_turns_at_the_crossing_foot_at_metre_and_millimetre_extents() {
    let tol = Tol::witness();
    let (len, lean) = (0.5, 0.3);
    for s in [1.0, 1e-3] {
        let t = 0.15 * s;
        let foot = crossing_foot(0.15, len, lean);
        let nudge = 0.02 * t / s;
        if nudge * s < 100.0 * tol.k() * tol.eps() {
            println!(
                "SKIPPED at scale {s}: a nudge of {} m is within a hundred escalation widths \
                 at eps {}, so this run contributes no threshold row at this scale",
                nudge * s,
                tol.eps()
            );
            continue;
        }
        assert!(
            foot - nudge > 2.0 * t / s,
            "the crossing foot is over two walls"
        );
        let inside = foot - nudge;
        let body = |w: f64| prism(corners(&arm_outline(s, len, w + lean, w)), s, tol);
        assert_the_tilted_arm_walls_cross(
            &body(inside),
            t,
            &format!("scale {s}: a foot just under the crossing one refuses"),
        );
        let outside = foot + nudge;
        let hollow = topo::shell(
            &finished("the arm", body(outside), tol),
            t,
            tol,
            geom_core::WorkAllowance::ONE,
        )
        .unwrap_or_else(|e| {
            panic!(
                "scale {s}: a foot just over the crossing one shells, got {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        })
        .body;
        assert_eq!(
            topo::validate_geometric(&hollow, tol),
            Ok(()),
            "scale {s}: tier 3"
        );
        let props = topo::mass_properties(&hollow, tol, topo::test_support::pinned_resolution(tol))
            .expect("props");
        let want = arm_volume(s, len, outside + lean, outside, s, t);
        assert!(
            (props.enclosure.volume - want).abs() <= 1e-12 * s.powi(3),
            "scale {s}: the arm's wall is {want}, got {}",
            props.enclosure.volume
        );
    }
}

/// **A face bounded by an arc is read on the arc, not its ball.** A
/// `120°` sector of the dome (sphere `r = 1` over a base annulus bored
/// at `0.5`): its two end faces are not adjacent (the bore stands
/// between them), and their moved planes meet on a line parallel to
/// the axis at `t/sin(60°)` from it, inside the dilated bore, so the
/// walls clear and the sector shells. Each end face carries the
/// sphere's meridian arc, whose carrier ball is centred on the axis
/// with radius `1`: read as that ball, the arc would cover the line at
/// every wall and refuse the sector.
#[test]
fn a_dome_sectors_arc_bounded_end_walls_clear() {
    let tol = Tol::witness();
    let body = crate::common::shell_operands::dome_sector(1.0, 120.0);
    let hollow = topo::shell(
        &finished("the sector", body, tol),
        0.05,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .unwrap_or_else(|e| {
        panic!(
            "the sector's end walls clear, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    })
    .body;
    assert_eq!(topo::validate_geometric(&hollow, tol), Ok(()), "tier 3");
    assert_eq!(hollow.shells().count(), 2, "outer + cavity");
}

/// **A spiric-bounded end wall is read on its arc, not its ball.**
/// The `120°` bowl sector at `t = 0.05`: its end faces are not
/// adjacent, and their moved planes meet on a line parallel to the
/// axis `t/sin(60°)` from it, inside the dilated bore, so the walls
/// clear. Each moved end face is bounded by a spiric arc of the moved
/// bowl, whose one carrier ball (centred on the arc's midpoint, radius
/// its speed bound times its half-width, over `2` here) reaches that
/// line: read as that ball the pair overlapped by `1.65` and refused
/// `OffsetsCross`. Cut on its carrier it clears, and the sector passes
/// tier 3, its spiric-bounded caps measured by the spiric quadrature
/// lane. The profile is convex (the floor arc meets each wall at a
/// left turn), so the solid and its cavity are both
/// `{lo ≤ ρ ≤ hi, floor(ρ) ≤ y ≤ top}` — the floor the arc's lower
/// half at radius `R` and `R − t` — and the volume is their cut
/// revolves' difference (`strip_cut_volume`).
#[test]
fn a_bowl_sectors_spiric_bounded_end_walls_clear() {
    let tol = Tol::witness();
    let (bulge, t) = (0.8, 0.05);
    let hollow = topo::shell(
        &finished("the sector", bowl_sector(bulge, 120.0), tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .unwrap_or_else(|e| {
        panic!(
            "the end walls clear and the sector hollows, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    })
    .body;
    // The floor arc from `(0.3, 0)` to `(3, 0)`, sagging `s` below its
    // chord: radius `(c² + s²)/(2s)` over the half-chord `c`, centred
    // above the chord.
    let (half, sag) = (1.35, 1.35 * bulge);
    let radius = (half * half + sag * sag) / (2.0 * sag);
    let (rho_c, y_c) = (1.65, radius - sag);
    let floor = |rad: f64| move |rho: f64| y_c - (rad * rad - (rho - rho_c).powi(2)).sqrt();
    let theta = 120.0_f64.to_radians();
    assert_hollow_volume(
        "the bowl sector",
        &hollow,
        strip_cut_volume(theta, t, 0.0, (0.3, 3.0), 1.0, floor(radius))
            - strip_cut_volume(
                theta,
                t,
                2.0,
                (0.3 + t, 3.0 - t),
                1.0 - t,
                floor(radius - t),
            ),
    );
}

/// The lipped block's sealed volume at `t`: the operand less a cavity
/// that is the inset square below `z = 1 + t` and above `z = 2 − t`
/// and the inset of the square with the lip's section between, while
/// no inset edge inverts.
fn lipped_volume(foot: f64, brim: f64, rise: f64, t: f64) -> f64 {
    let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    let lipped = [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 2.0 + rise),
        (2.0 - brim, 2.0 + rise),
        (2.0 - foot, 2.0),
        (0.0, 2.0),
    ];
    let operand = 12.0 + 0.5 * (foot + brim) * rise;
    operand - 2.0 * shoelace(&inset(&square, t)) - (1.0 - 2.0 * t) * shoelace(&inset(&lipped, t))
}

/// **Two adjacent walls cannot cross away from their edge without an
/// inverted edge first.** The lipped block's top and front share their
/// edge either side of the lip and come within the lip's width of each
/// other along it. For the two moved walls to meet there, the moved top
/// has to reach past the moved front, which takes a lip narrower than
/// about `2t`; at `t = 0.1`, a lip `0.1` wide at its foot rising to
/// `0.3` (leaning back over the top, so the moved top reaches forward
/// under it) is one. Its moved section inverts, and the offset door
/// refuses the edge whose corners then pass each other, before the
/// tilted read runs. A lip `0.5` wide at its foot, leaning the same way,
/// keeps its walls apart, and the read, which now takes the adjacent
/// top and front less their common edges, lets it build to its closed
/// form.
#[test]
fn an_adjacent_pair_crossing_away_from_its_edge_refuses_at_the_offset_door() {
    let tol = Tol::witness();
    let t = 0.1;
    let lip = finished("the thin lip", lipped_block(0.1, 0.3, 0.2), tol);
    let e = topo::shell(&lip, t, tol, geom_core::WorkAllowance::ONE)
        .expect_err("a lip 0.1 wide cannot hold two 0.1 walls");
    // The lip's two ends each run out at two edges, and which of the four is
    // asked first follows the order the union's join drew them in. At the two
    // along its top, the top runs out as well, so neither is named; at the
    // two along its foot the end alone does, narrower than two walls.
    let runs_out = |edge| {
        let (from, to) = lip.edge_vertices(edge).expect("the refusal names an edge");
        let at = |v| *lip.get_point(lip.get_vertex(v).unwrap().point).unwrap();
        let (p, q) = (at(from), at(to));
        p.z == q.z && (p.z == 1.0 || p.z == 2.0) && p.y == q.y && p.y >= 2.0
    };
    assert!(
        matches!(&e, ShellError::Face { error, .. }
        if match &**error {
            topo::ReplaceFaceError::MovedCornersPass { edge, cause } => runs_out(*edge) && match cause {
                topo::PassCause::Unnamed => true,
                topo::PassCause::UsedUp(end) => end.width < 2.0 * t,
                topo::PassCause::Seam => false,
            },
            _ => false,
        }),
        "two corners of the lip pass each other at the offset door, got {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );
    let hollow = topo::shell(
        &finished("the thick lip", lipped_block(0.5, 0.6, 0.1), tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .unwrap_or_else(|e| {
        panic!(
            "a lip 0.5 wide holds two 0.1 walls, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    })
    .body;
    assert_eq!(topo::validate_geometric(&hollow, tol), Ok(()), "tier 3");
    let props = topo::mass_properties(&hollow, tol, topo::test_support::pinned_resolution(tol))
        .expect("props");
    let want = lipped_volume(0.5, 0.6, 0.1, t);
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-12,
        "the lipped block's wall is {want}, got {}",
        props.enclosure.volume
    );
}

/// **Two voids.** With material `g = 0.4` between them, `t > g/2`
/// refuses naming two VOID faces, and `t < g/2` builds three solids
/// with the closed-form volume.
#[test]
fn two_voids_refuse_across_their_gap_and_build_three_solids_below_it() {
    let tol = Tol::witness();
    let (body, g) = two_void_box();
    let roles = topo::classify_shells(
        &topo::test_support::finished("the measured body", topo::Body::clone(&body), tol),
        tol,
    )
    .expect("classifies");
    let void_shells: Vec<ShellKey> = roles
        .iter()
        .filter(|c| c.role == ShellRole::Void)
        .map(|c| c.shell)
        .collect();
    assert_eq!(void_shells.len(), 2);

    let e = topo::shell(
        &finished("the operand", body.clone(), tol),
        0.25,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect_err("0.4 < 0.5 refuses");
    let ShellError::WallClearance {
        face, other, gap, ..
    } = e
    else {
        panic!(
            "expected the wall-clearance gate, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        );
    };
    assert!((gap - g).abs() < 1e-12, "the gap is {g}, got {gap}");
    let shell_of = |f: FaceKey| body.get_face(f).expect("an operand face").shell;
    assert!(
        void_shells.contains(&shell_of(face)) && void_shells.contains(&shell_of(other)),
        "both named faces are void faces"
    );
    assert_ne!(shell_of(face), shell_of(other), "one face of each void");

    let t = 0.15;
    let shelled = topo::shell(
        &finished("the operand", body.clone(), tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("0.4 > 0.3 builds");
    let out = topo::test_support::finished("out", topo::Body::clone(&shelled.body), tol);
    assert_eq!(topo::validate_geometric(&out, tol), Ok(()), "tier 3");
    assert_eq!(out.solids().count(), 3);
    assert_eq!(out.shells().count(), 6);
    for (solid, kinds) in roles_by_solid(&out) {
        assert_eq!(kinds, vec![ShellRole::Outer, ShellRole::Void], "{solid:?}");
    }
    let props = topo::mass_properties(&out, tol, topo::test_support::pinned_resolution(tol))
        .expect("props");
    let want = (box_volume(6.0, 4.0, 4.0) - box_volume(5.7, 3.7, 3.7))
        + 2.0 * (box_volume(1.5, 2.3, 2.3) - box_volume(1.2, 2.0, 2.0));
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-12,
        "three walls: got {}, want {want}",
        props.enclosure.volume
    );
    assert_eq!(shelled.naming.thickened.len(), 3);
}

/// **Axial.** `shell(shell(vessel(1, 2), 0.2), 0.05)` through the
/// axial door: two thin bodies of revolution, closed form.
#[test]
fn shelling_a_hollow_vessel_thickens_every_boundary() {
    let tol = Tol::witness();
    let hollow = topo::shell(
        &finished("the operand", vessel(1.0, 2.0), tol),
        0.2,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("the vessel shells")
    .body;
    let shelled = topo::shell(
        &finished("the operand", hollow.clone(), tol),
        0.05,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("a hollow vessel shells");
    let body = topo::test_support::finished("body", topo::Body::clone(&shelled.body), tol);
    assert_eq!(topo::validate_geometric(&body, tol), Ok(()), "tier 3");
    assert_eq!(body.solids().count(), 2);
    assert_eq!(body.shells().count(), 4);
    for (solid, kinds) in roles_by_solid(&body) {
        assert_eq!(kinds, vec![ShellRole::Outer, ShellRole::Void], "{solid:?}");
    }
    let props = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .expect("props");
    let pi = core::f64::consts::PI;
    let want = pi * ((1.0 * 1.0 * 2.0 - 0.95 * 0.95 * 1.9) + (0.85 * 0.85 * 1.7 - 0.8 * 0.8 * 1.6));
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-9 + props.enclosure.volume_pad,
        "two walls of revolution: got {} (pad {}), want {want}",
        props.enclosure.volume,
        props.enclosure.volume_pad
    );
    assert_eq!(shelled.naming.thickened.len(), 2);
}

/// **Curved: the full-period torus, solid and hollow alike.** The
/// hollow torus (`R = 2`, outer `r = 0.5`, wall `w = 0.125`) shelled
/// at `t = 0.05` is two thin tori — `2π²R[(r² − (r−t)²) + ((r−w+t)² −
/// (r−w)²)]`, two solids, four shells, each solid `[Outer, Void]` — and
/// the solid torus is one, `2π²R[r² − (r−t)²]`. Both pass the axial
/// door's corner solve at the tube's SEAM vertex, where one surface
/// meets itself: a vertex all of whose faces lie on one surface of
/// revolution is a point of it and moves concentrically on the tube's
/// own profile circle (`crates/sweep/tests/shell7_seam_corner.rs`
/// carries the corner's own closed forms). The hollow twin's row is
/// the hollow-operand rule on a curved operand: every boundary
/// thickens, one thin solid per operand shell.
#[test]
fn the_full_period_torus_shells_solid_and_hollow_alike() {
    let tol = Tol::witness();
    let (big_r, r, w, t) = (2.0, 0.5, 0.125, 0.05);
    let solid = sweep::tube_along_arc::<f64>(
        tube_frame(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_y(),
            Vec3::unit_x(),
            tol,
        ),
        big_r,
        TubeWindow::Full,
        r,
        tol,
    )
    .expect("the solid torus builds")
    .body;
    let hollow = tube_along_arc_hollow::<f64>(
        tube_frame(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_y(),
            Vec3::unit_x(),
            tol,
        ),
        big_r,
        TubeWindow::Full,
        r,
        w,
        tol,
    )
    .expect("the hollow torus builds")
    .body;
    assert_eq!(solid.shells().count(), 1);
    assert_eq!(hollow.shells().count(), 2, "a torus shell");
    let pi2r = 2.0 * core::f64::consts::PI.powi(2) * big_r;
    let ring = |a: f64, b: f64| a * a - b * b;

    let shelled = topo::shell(
        &finished("the operand", solid.clone(), tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("the solid torus shells");
    let body = topo::test_support::finished("body", topo::Body::clone(&shelled.body), tol);
    assert_eq!(
        topo::validate_geometric(&body, tol),
        Ok(()),
        "solid: tier 3"
    );
    assert_eq!(body.solids().count(), 1);
    assert_eq!(body.shells().count(), 2);
    let props = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .expect("solid: props");
    let want = pi2r * ring(r, r - t);
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-9 + props.enclosure.volume_pad,
        "solid torus wall: got {} (pad {}), want {want}",
        props.enclosure.volume,
        props.enclosure.volume_pad
    );

    let shelled = topo::shell(
        &finished("the operand", hollow.clone(), tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("the hollow torus shells");
    let body = topo::test_support::finished("body", topo::Body::clone(&shelled.body), tol);
    assert_eq!(
        topo::validate_geometric(&body, tol),
        Ok(()),
        "hollow: tier 3"
    );
    assert_eq!(body.solids().count(), 2);
    assert_eq!(body.shells().count(), 4);
    for (solid, kinds) in roles_by_solid(&body) {
        assert_eq!(kinds, vec![ShellRole::Outer, ShellRole::Void], "{solid:?}");
    }
    let props = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .expect("hollow: props");
    let want = pi2r * (ring(r, r - t) + ring(r - w + t, r - w));
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-9 + props.enclosure.volume_pad,
        "two thin tori: got {} (pad {}), want {want}",
        props.enclosure.volume,
        props.enclosure.volume_pad
    );
    assert_eq!(shelled.naming.thickened.len(), 2);
}

/// **The opened arm on the OUTER shell** of a hollow operand: the
/// outer wall becomes a cup, the void's wall is untouched, the volume
/// is the outer term minus the `1.9 × 2.9 × 0.05` lid, one rim row,
/// `thickened` exactly the sealed run's.
#[test]
fn opening_the_hollow_boxs_outer_top_cups_the_outer_wall_only() {
    let tol = Tol::witness();
    let t = 0.05;
    let hollow = hollow_box();
    let (outer, void) = outer_and_void(&hollow);
    let top = plane_face_at(&hollow, 4.0);
    assert_eq!(hollow.get_face(top).expect("the top").shell, outer);
    let sealed = topo::shell(
        &finished("the operand", hollow.clone(), tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("sealed");
    let opened = topo::shell_open(
        &finished("the operand", hollow.clone(), tol),
        t,
        &[top],
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("opens at the outer top");
    let body = topo::test_support::finished("body", topo::Body::clone(&opened.body), tol);
    assert_eq!(topo::validate_geometric(&body, tol), Ok(()), "tier 3");
    assert_eq!(body.solids().count(), 2);
    assert_eq!(
        body.shells().count(),
        3,
        "the outer wall fused into one shell; the void's two"
    );
    let roles = roles_by_solid(&body);
    let (operand_solid, _) = hollow.solids().next().expect("one solid");
    for (solid, kinds) in roles {
        if solid == operand_solid {
            assert_eq!(kinds, vec![ShellRole::Outer], "the cup is one shell");
        } else {
            assert_eq!(
                kinds,
                vec![ShellRole::Outer, ShellRole::Void],
                "B untouched"
            );
        }
    }
    let rim = body
        .get_face(top)
        .expect("the designated face survives as the rim");
    assert_eq!(rim.rings.len(), 1);
    let props = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .expect("props");
    let want = (OUTER_TERM() - 1.9 * 2.9 * t) + INNER_TERM();
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-12,
        "cup plus untouched inner wall: got {}, want {want}",
        props.enclosure.volume
    );
    assert_eq!(opened.naming.rims.len(), 1);
    assert_eq!(opened.naming.rims[0].side, RimShell::Outer);
    assert_eq!(opened.naming.rims[0].rim, top);
    assert_eq!(opened.naming.thickened, sealed.naming.thickened);
    assert!(
        opened.naming.dead.shells.is_empty()
            || opened.naming.dead.shells.iter().all(|s| !opened
                .naming
                .thickened
                .iter()
                .any(|(_, k)| k == s)),
        "an outer designation retires no operand shell: the cavity twin dies"
    );
    assert_eq!(
        body.get_shell(void).expect("the void survives").faces,
        hollow.get_shell(void).expect("the operand void").faces,
        "the void's faces are untouched"
    );
}

/// **The opened arm on the VOID** of a hollow operand: designate the
/// void's ceiling and the wall around the void becomes a cup opening
/// upward into the gap; the outer wall is untouched. The glue's roles
/// swap — the lifted counterpart ENCLOSES the designated face, so the
/// counterpart is the rim (facing up, into the gap) and the designated
/// face dies with its loop as the ring; the volume is the inner term
/// minus the counterpart's `1.6 × 2.6 × 0.05` lid.
#[test]
fn opening_the_hollow_boxs_void_ceiling_cups_the_inner_wall_only() {
    let tol = Tol::witness();
    let t = 0.05;
    let hollow = hollow_box();
    let (_, void) = outer_and_void(&hollow);
    let ceiling = plane_face_at(&hollow, 4.0 - 0.25);
    assert_eq!(hollow.get_face(ceiling).expect("the ceiling").shell, void);
    let sealed = topo::shell(
        &finished("the operand", hollow.clone(), tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("sealed");
    let opened = topo::shell_open(
        &finished("the operand", hollow.clone(), tol),
        t,
        &[ceiling],
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("opens at the void's ceiling");
    let body = topo::test_support::finished("body", topo::Body::clone(&opened.body), tol);
    assert_eq!(topo::validate_geometric(&body, tol), Ok(()), "tier 3");
    assert_eq!(body.solids().count(), 2);
    assert_eq!(
        body.shells().count(),
        3,
        "the outer wall's two shells; the void's wall fused"
    );
    let (operand_solid, _) = hollow.solids().next().expect("one solid");
    for (solid, kinds) in roles_by_solid(&body) {
        if solid == operand_solid {
            assert_eq!(
                kinds,
                vec![ShellRole::Outer, ShellRole::Void],
                "A untouched"
            );
        } else {
            assert_eq!(kinds, vec![ShellRole::Outer], "the inner cup is one shell");
        }
    }
    let props = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .expect("props");
    let want = OUTER_TERM() + (INNER_TERM() - 1.6 * 2.6 * t);
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-12,
        "untouched outer wall plus inner cup: got {}, want {want}",
        props.enclosure.volume
    );
    let record = &opened.naming;
    assert_eq!(record.rims.len(), 1);
    let rim_row = &record.rims[0];
    assert_eq!(
        rim_row.side,
        RimShell::Void,
        "the record says which reading its rows take"
    );
    assert_eq!(rim_row.sources, vec![ceiling]);
    assert!(
        body.get_face(ceiling).is_none(),
        "the designated void face dies"
    );
    assert!(record.dead.faces.contains(&ceiling));
    assert_eq!(
        record.dead.shells,
        vec![void],
        "the operand's void shell fused away"
    );
    assert_eq!(
        Some(rim_row.rim),
        record.inner_of(ceiling),
        "the rim is the counterpart's twin"
    );
    let rim = body.get_face(rim_row.rim).expect("the rim resolves");
    assert_eq!(rim.rings.len(), 1);
    assert_eq!(rim.rings[0], rim_row.ring);
    let (_, normal) = plane_of(&body, rim_row.rim);
    assert!(normal.z > 0.5, "the rim faces up, into the gap: {normal:?}");
    assert!(
        rim_row.ring_edges.iter().all(|(a, b)| b.edge() == Some(*a))
            && rim_row
                .ring_vertices
                .iter()
                .all(|(a, b)| b.vertex() == Some(*a)),
        "the ring is the designated chart's own boundary: equal columns"
    );
    assert_eq!(rim_row.ring_edges.len(), 4);
    assert_eq!(record.thickened, sealed.naming.thickened);
    // `thickened` is historical: the void's row names the shell the
    // surgery just fused away, and `dead.shells` is where that shows.
    let void_row = record
        .thickened
        .iter()
        .find(|(_, s)| *s == void)
        .expect("the void's thickened row");
    assert!(
        record.dead.shells.contains(&void_row.1),
        "the row names a retired shell"
    );
    assert!(
        body.get_shell(void_row.1).is_none(),
        "and the body no longer resolves it"
    );
    assert!(
        body.get_solid(void_row.0).is_some(),
        "while its solid column stays live"
    );
}

/// **No crossing machinery** over the hollow composition: the verdict
/// log carries no `bool_`-prefixed predicate but the validator's
/// shared one.
#[test]
fn shell_of_a_hollow_runs_no_intersection_machinery() {
    let hollow = hollow_box();
    let bracket = Bracket::open();
    let shelled = topo::shell(
        &finished("the operand", hollow.clone(), Tol::witness()),
        0.05,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("it shells")
    .body;
    let verdicts = bracket.finish().verdicts;
    assert!(!verdicts.is_empty(), "the verb decided something");
    let crossing: Vec<geom_core::Predicate> = verdicts
        .iter()
        .map(|v| v.predicate)
        .filter(|&p| crate::common::crossing::decided_by_crossing(p) && !SHARED_READS.contains(&p))
        .collect();
    assert!(
        crossing.is_empty(),
        "shell of a hollow must not run the crossing pipeline; it decided {crossing:?}"
    );
    assert_eq!(shelled.shells().count(), 4);
}

// ---------------------------------------------------------------------
// The planted reds
// ---------------------------------------------------------------------

/// **A wall that is no size refuses at the thickness's one mint, by its
/// kind; a size the band cannot tell from zero refuses at the band.** A
/// zero or negative wall is not a thin solid, and NaN is no wall: each
/// is the mint's refusal, told as given. A positive wall under the band's
/// zero passes the mint and refuses at `topo::ShellRead::Thickness`, with no
/// refusal of the mint's.
///
/// Mutant: the gate reading `is_finite_length` in place of the mint
/// reds the zero and negative rows (the band's refusal in place of the
/// mint's).
#[test]
fn a_nonpositive_thickness_refuses_typed() {
    use geom_core::SizeRefusal;
    let body = finished(
        "the operand",
        block::<f64>(2.0, 3.0, 4.0, Tol::witness()),
        Tol::witness(),
    );
    for t in [0.0_f64, -0.1, f64::NAN, 1e-12] {
        let e = topo::shell(&body, t, Tol::witness(), geom_core::WorkAllowance::ONE)
            .expect_err("no wall at this thickness");
        let ShellError::Thickness { refusal, .. } = &e else {
            panic!(
                "t = {t}: expected the thickness gate, got {}",
                e.render(geom_brep::recourse::Reading::Build)
            )
        };
        let kind_is = match refusal {
            ThicknessRefusal::Size(SizeRefusal::Zero { size }) => {
                t == 0.0 && size.as_given() == Some(0.0)
            }
            ThicknessRefusal::Size(SizeRefusal::Negative { size }) => {
                t < 0.0 && size.as_given() == Some(t)
            }
            ThicknessRefusal::Size(SizeRefusal::NaN) => t.is_nan(),
            ThicknessRefusal::Size(SizeRefusal::Unbounded { .. }) => false,
            ThicknessRefusal::Band(verdict) => {
                t == 1e-12 && *verdict == topo::ThicknessVerdict::Zero
            }
        };
        assert!(kind_is, "t = {t}: {refusal:?}");
    }
}

/// **The thickness's finiteness is the mint's, at `Interval` too.** An
/// enclosure whose upper end overflowed (`[MAX, ∞]`) still reads finite
/// on the value channel (`geom_core::is_finite_length`), and decides
/// positive on the band, so a finiteness read there passed it on; the
/// mint refuses it unbounded. An enclosure reaching zero from below is
/// the mint's zero, and one that straddles zero is a size the band does
/// not decide positive.
///
/// Mutant: the gate reading `is_finite_length` in place of the mint reds
/// the `[MAX, ∞]` row.
#[test]
fn an_overflowed_thickness_enclosure_refuses_at_the_mint() {
    use geom_core::{Interval, SizeRefusal};
    let body = finished(
        "the operand",
        block::<Interval>(2.0, 3.0, 4.0, Tol::witness()),
        Tol::witness(),
    );
    for (what, t) in [
        ("[MAX, inf]", Interval::from_bounds(f64::MAX, f64::INFINITY)),
        ("[-1, 0]", Interval::from_bounds(-1.0, 0.0)),
        ("straddling zero", Interval::from_bounds(-1e-3, 1e-3)),
    ] {
        let e = topo::shell(&body, t, Tol::witness(), geom_core::WorkAllowance::ONE)
            .expect_err("no wall at this thickness");
        let ShellError::Thickness { refusal, .. } = &e else {
            panic!("{what}: expected the thickness gate, got {e:?}")
        };
        let kind_is = match what {
            "[MAX, inf]" => matches!(
                refusal,
                ThicknessRefusal::Size(SizeRefusal::Unbounded { .. })
            ),
            "[-1, 0]" => matches!(refusal, ThicknessRefusal::Size(SizeRefusal::Zero { .. })),
            _ => matches!(
                refusal,
                ThicknessRefusal::Band(topo::ThicknessVerdict::Undecided(_))
            ),
        };
        assert!(kind_is, "{what}: {refusal:?}");
    }
}

/// An infinite wall decides positive, so the gate mints the thickness
/// first and the mint refuses it unbounded: no offset door can move a
/// face by it.
#[test]
fn an_infinite_thickness_refuses_at_the_gate() {
    let e = topo::shell(
        &finished(
            "the operand",
            block::<f64>(2.0, 3.0, 4.0, Tol::witness()),
            Tol::witness(),
        ),
        f64::INFINITY,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect_err("an infinite wall must not build");
    assert!(
        matches!(
            e,
            ShellError::Thickness {
                thickness,
                refusal: ThicknessRefusal::Size(geom_core::SizeRefusal::Unbounded { .. }),
            } if thickness == f64::INFINITY
        ),
        "expected the thickness gate, got {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );
    let text = e.render(geom_brep::recourse::Reading::Build);
    assert!(
        text.starts_with("the wall thickness is no size: ")
            && text.ends_with("is not a finite length. Recourse: supply a finite thickness"),
        "{text}"
    );
}

/// **The reach.** A wall thicker than the vessel's own radius collapses
/// the cylinder onto its axis — the offset door's realized-radius floor
/// refuses, and that refusal IS the containment evidence's own decide.
#[test]
fn a_wall_past_the_reach_refuses_typed() {
    // The vessel is TALL so the caps clear each other: at `h = 6` the
    // two cap planes are 6 m apart and a 1.2 m wall needs 2.4, so the
    // clearance gate (which runs first, and rightly) passes and the
    // refusal under test is the one the row is about.
    let e = topo::shell(
        &finished("the operand", vessel(1.0, 6.0), Tol::witness()),
        1.2,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect_err("a wall past the radius collapses the wall");
    assert!(
        matches!(
            e,
            ShellError::Face {
                error: ref b,
                ..
            } if matches!(
                **b,
                topo::ReplaceFaceError::Offset {
                    error: geom_brep::OffsetError::RadiusFloor { .. },
                    ..
                }
            )
        ),
        "expected the radius floor carried up through the face gate, got {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );
}

/// The designation gates: stale, repeated, exhaustive, disconnecting,
/// and curved.
#[test]
fn the_open_face_designation_gates_refuse_typed() {
    let body = block(2.0, 3.0, 4.0, Tol::witness());
    let top = plane_face_at(&body, 4.0);
    let bottom = plane_face_at(&body, 0.0);
    let t = 0.25;

    let e = topo::shell_open(
        &finished("the operand", body.clone(), Tol::witness()),
        t,
        &[top, top],
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect_err("a face designated twice");
    assert!(
        matches!(e, ShellError::OpenFaceRepeated { face } if face == top),
        "got {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );

    let all: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
    let e = topo::shell_open(
        &finished("the operand", body.clone(), Tol::witness()),
        t,
        &all,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect_err("every face designated");
    assert!(
        matches!(e, ShellError::OpenFacesExhaustShell { .. }),
        "got {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );

    // The four walls, leaving the two caps as the remainder: they touch
    // nothing, so the boundary falls into two components.
    let walls: Vec<FaceKey> = all
        .iter()
        .copied()
        .filter(|f| *f != top && *f != bottom)
        .collect();
    let e = topo::shell_open(
        &finished("the operand", body.clone(), Tol::witness()),
        t,
        &walls,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect_err("the remainder is disconnected");
    assert!(
        matches!(e, ShellError::OpenFacesDisconnect { components: 2, .. }),
        "got {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );
}

/// **A chart with two orientations has no "inward".** `shell` reads a
/// chart's inward direction from its faces' orientation bit, and a
/// chart is moved as ONE by the group door — so a surface worn by
/// faces of OPPOSITE sense has no single direction to move it by.
///
/// Nothing structural forbids that body: `step-import`'s adoption
/// shares surface keys outright, so the sharing is not always a
/// revolve's two co-oriented wall bands. The way available from
/// outside the kernel to build it — sharing the outer wall's chart onto
/// the inner wall, whose sense is the opposite — is not a finished
/// body: the inner wall's edges do not lie on the shared carrier. The
/// operand gate refuses it, so the verb's own `ChartSenseMixed` is not
/// reached from here.
#[test]
fn a_mixed_sense_chart_built_from_outside_is_refused_at_the_gate() {
    let mut body = tube(0.6, 1.0, 2.0);
    let cyl = |b: &Body<f64>, r: f64| -> FaceKey {
        b.faces()
            .find(|(fk, _)| {
                matches!(b.face_surface(*fk), Ok(geom::Surface::Cylinder { radius, .. })
                    if (radius.get() - r).abs() < 1e-9)
            })
            .map(|(k, _)| k)
            .unwrap_or_else(|| panic!("no r = {r} wall"))
    };
    let (outer, inner) = (cyl(&body, 1.0), cyl(&body, 0.6));
    assert_ne!(
        body.get_face(outer).unwrap().sense,
        body.get_face(inner).unwrap().sense,
        "the tube's two walls face opposite ways, which is the point"
    );
    let shared = body.get_face(outer).unwrap().surface;
    let inner_sense = body.get_face(inner).unwrap().sense;
    // Lifts RechartStrandsDescriptions: a chart worn by faces of opposite sense is the row.
    body.set_face_surface_unvouched_for_tests(
        inner,
        topo::construction::FaceSurface::Shared {
            key: shared,
            sense: inner_sense,
        },
    )
    .expect("the attach-layer door shares a live key");

    // The inner wall now wears a carrier its edges do not lie on, so
    // the body is not finished and the verb is never handed it.
    let errors = topo::finish(topo::Built::of(body), Tol::witness())
        .expect_err("the re-charted tube is not a finished body");
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, topo::ValidationError::DescriptionNotAdjacent { .. })),
        "the gate refuses the inner wall's edges off its chart: {errors:?}"
    );
}

// ---------------------------------------------------------------------
// The STEP gate, recorded
// ---------------------------------------------------------------------

/// **A shelled body's cavity exports as a void.** The shelled tube is a
/// solid of two curved shells, and STEP export reads their roles off
/// the kernel's shell-role door: the inner wall is the solid's void,
/// written as the one `ORIENTED_CLOSED_SHELL` of a `BREP_WITH_VOIDS`.
/// The round trip through the importer is
/// `step-import`'s `hollow_bodies_round_trip`.
#[test]
fn a_curved_shelled_body_exports_its_cavity_as_a_void() {
    let hollow = topo::shell(
        &finished("the operand", tube(0.6, 1.0, 2.0), Tol::witness()),
        0.1,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the tube shells")
    .body;
    assert_eq!(hollow.shells().count(), 2);
    let text = step_export::step_string(
        &finished("the shelled tube", hollow, Tol::witness()),
        &step_export::StepOptions {
            product_name: "shelled tube".into(),
            ..Default::default()
        },
        Tol::witness(),
    )
    .unwrap_or_else(|e| {
        panic!(
            "the shelled tube exports: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    });
    let count = |keyword: &str| text.matches(&format!("= {keyword}(")).count();
    assert_eq!(
        (
            count("MANIFOLD_SOLID_BREP"),
            count("BREP_WITH_VOIDS"),
            count("ORIENTED_CLOSED_SHELL"),
            count("CLOSED_SHELL")
        ),
        (0, 1, 1, 2),
        "one solid with one void, over two closed shells"
    );
}

// ---------------------------------------------------------------------
// The measurement (#1019)
// ---------------------------------------------------------------------

/// **The shell verb's own cost, measured rather than asserted** —
/// `#1019`'s named fixture, and the place the `O(n²)` whole-body pcurve
/// mint banked at OFF-D PR-1 either shows up or does not.
///
/// `#[ignore]` because a timing row is a measurement, not a gate: it
/// asserts nothing about wall-clock (which is not a property of the
/// kernel), and a CI runner's numbers are not the numbers to record.
/// Run it explicitly, both profiles, and put what it prints in the
/// issue:
///
/// ```text
/// cargo test -p sweep --test all -- verbs_shell::the_shell_cost --ignored --nocapture
/// cargo test --release -p sweep --test all -- verbs_shell::the_shell_cost --ignored --nocapture
/// ```
#[test]
#[ignore = "a measurement, not a gate — see the doc comment"]
fn the_shell_cost_is_measured_not_asserted() {
    use std::time::Instant;
    let v = vessel(1.0, 2.0);
    let top = plane_chart_at_y(&v, 2.0);
    let cases: Vec<(&str, Body<f64>, f64, Vec<FaceKey>)> = vec![
        (
            "box",
            block(2.0, 3.0, 4.0, Tol::witness()),
            0.25,
            Vec::new(),
        ),
        ("vessel", v.clone(), 0.2, Vec::new()),
        ("tube", tube(0.6, 1.0, 2.0), 0.1, Vec::new()),
        // The opened arm: the finish completes the rim's faces.
        ("vessel opened top", v, 0.2, top),
    ];
    for (name, body, t, open) in cases {
        // Counts are PRINTED, never spelled into the label: a hand
        // label drifts from the fixture (this row's first version said
        // "vessel (4 faces)" while printing 6) and a drifted label is
        // the kind of number that gets copied into an issue.
        let faces = body.faces().count();
        let charts = {
            let mut k: Vec<_> = body.faces().map(|(_, f)| f.surface).collect();
            k.sort_by_key(|s| format!("{s:?}"));
            k.dedup();
            k.len()
        };
        let start = Instant::now();
        let hollow = topo::shell_open(
            &finished("the operand", body.clone(), Tol::witness()),
            t,
            &open,
            Tol::witness(),
            geom_core::WorkAllowance::ONE,
        )
        .expect("the fixture shells")
        .body;
        let build = start.elapsed();
        let start = Instant::now();
        topo::validate_geometric(&hollow, Tol::witness()).expect("valid");
        let validate = start.elapsed();
        println!(
            "[shell cost] {name}: {faces} operand faces / {charts} charts -> {} result faces; \
             build {build:?}, one tier-3 validation {validate:?}",
            hollow.faces().count(),
        );
    }
}

// ---------------------------------------------------------------------
// The Klein bottle's walls, re-authored
// ---------------------------------------------------------------------

// The Klein bottle's own numbers (`demos/tour/src/klein.rs`): the
// tube's spine radius, the wall thickness spelled into both offsets of
// every run by hand, the loop arc's spine radius, and one arc's sweep.
const KLEIN_R: f64 = 0.25;
const KLEIN_WALL: f64 = 0.05;

/// A circle profile loop of radius `r` — two semicircular arcs, the
/// spelling `profile::circle` produces.
fn circle_loop(r: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(-r, 0.0), 1.0),
        (Point2::new(r, 0.0), 1.0),
    ])
}

/// The klein elbow's quarter turn.
const KLEIN_TURN: f64 = core::f64::consts::FRAC_PI_2;

/// The klein elbow's spine radius, its axis's stand-off from the
/// profile's centre (`klein_elbow`).
const KLEIN_SPINE: f64 = 1.2;

/// **Shelling the hand-built wall pair decides its caps' ring nesting.**
/// Hollowing the annular elbow by `0.01` assembles a thin solid whose two
/// planar end caps each carry a ring inside an outer loop with a spiric
/// edge, every ring vertex inside the ball that spiric's arc lies in.
/// Check 9 reads each ring against its outer loop across the spiric
/// itself, and check 7 measures the spiric-bounded caps — rings
/// included — and walls: the volume is the annulus's quarter turn less
/// its inset annulus's cut revolve.
#[test]
fn the_hand_built_klein_wall_hollows_past_ring_nesting_to_its_measured_volume() {
    let (r_out, r_in, t) = (KLEIN_R + KLEIN_WALL / 2.0, KLEIN_R - KLEIN_WALL / 2.0, 0.01);
    let by_hand = klein_elbow(vec![circle_loop(r_out), circle_loop(r_in)]);
    let hollow = topo::shell(
        &finished("the operand", by_hand.clone(), Tol::witness()),
        t,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .unwrap_or_else(|e| panic!("the wall pair hollows, got {e:?}"))
    .body;
    let disc = |caps: f64, a: f64| disc_cut_volume(KLEIN_TURN, t, caps, KLEIN_SPINE, a);
    assert_hollow_volume(
        "the hand-built wall pair",
        &hollow,
        (disc(0.0, r_out) - disc(0.0, r_in)) - (disc(2.0, r_out - t) - disc(2.0, r_in + t)),
    );
}

/// **The `r ± t/2` wall pair, spelled as one `shell_open` call.**
///
/// Klein's `elbow` spells the thickness twice: `circle(R + WALL/2)` for
/// the outer wall and `circle(R − WALL/2)` for the inner, revolved as
/// an annulus. The natural spelling is one circle and a `shell_open`
/// call — revolve the DISC, hollow it, and rim the two end caps where
/// the elbow meets the rest of the bottle. That is the "paid once per
/// wall" debt the demo's own findings list records.
///
/// **The opened arm builds it.** A partial revolve of a disc gives a
/// TORUS wall and two PLANAR meridian end caps. The cavity's caps are
/// those planes translated one wall inward, so they stand parallel to
/// the axis and beside it, and its rims are the spirics they cut. A
/// designated cap stays on its meridian plane, and the rims there are the
/// plane×torus section's meridian CIRCLES. The opened elbow matches
/// the hand-built one: same topology, no spiric left, volume equal to
/// it and to Pappus within `1e-12`.
///
/// **The sealed arm measures** (check 7): its cavity keeps both
/// off-axis caps, each bounded by spirics, and its volume is the disc's
/// quarter turn less the inset disc's cut revolve.
///
/// Under the demo rule the contract is **naturalness, not
/// byte-identity**: one radius instead of two, and the wall stops being
/// a number the author has to keep consistent across two call sites.
#[test]
fn the_klein_wall_pair_seals_to_its_measured_volume_and_opens_to_the_hand_built_tube() {
    // The hand construction still builds, unchanged — the debt is real
    // and the demo is not broken, it is just paid by hand.
    let by_hand = klein_elbow(vec![
        circle_loop(KLEIN_R + KLEIN_WALL / 2.0),
        circle_loop(KLEIN_R - KLEIN_WALL / 2.0),
    ]);
    assert_eq!(
        topo::validate_geometric(&by_hand, Tol::witness()),
        Ok(()),
        "the hand-built elbow is what the demo ships"
    );

    let solid = klein_elbow(vec![circle_loop(KLEIN_R + KLEIN_WALL / 2.0)]);
    let caps: Vec<FaceKey> = solid
        .faces()
        .filter(|(fk, _)| matches!(solid.face_surface(*fk), Ok(geom::Surface::Plane { .. })))
        .map(|(k, _)| k)
        .collect();
    assert_eq!(caps.len(), 2, "a partial revolve has two meridian end caps");

    // The sealed arm hollows through tier 3 and measures.
    let sealed = topo::shell(
        &finished("the operand", solid.clone(), Tol::witness()),
        KLEIN_WALL,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .unwrap_or_else(|e| panic!("the sealed arm hollows, got {e:?}"))
    .body;
    let r = KLEIN_R + KLEIN_WALL / 2.0;
    let disc = |caps: f64, a: f64| disc_cut_volume(KLEIN_TURN, KLEIN_WALL, caps, KLEIN_SPINE, a);
    assert_hollow_volume(
        "the sealed klein arm",
        &sealed,
        disc(0.0, r) - disc(2.0, r - KLEIN_WALL),
    );

    // The opened arm SHELLS: its caps stay on the meridian planes, and the
    // rims there are the section's meridian circles, not spirics.
    let open = topo::shell_open(
        &finished("the operand", solid.clone(), Tol::witness()),
        KLEIN_WALL,
        &caps,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .unwrap_or_else(|e| panic!("the opened klein elbow shells: {e:?}"))
    .body;
    assert_eq!(
        topo::validate_geometric(&open, Tol::witness()),
        Ok(()),
        "tier 3 on the opened elbow"
    );
    let census = |b: &Body<f64>| {
        (
            b.shells().count(),
            b.faces().count(),
            b.edges().count(),
            b.vertices().count(),
        )
    };
    assert_eq!(
        census(&open),
        census(&by_hand),
        "the opened elbow has the hand-built tube's topology"
    );
    let spirics = open
        .edges()
        .filter(|(k, _)| topo::query::edge_carrier_kind(&open, *k) == Some(geom::CurveKind::Spiric))
        .count();
    assert_eq!(spirics, 0, "every rim on a meridian plane is a circle");
    let volume = |b: &Body<f64>| {
        topo::test_support::pinned_volume(
            "the elbow's props",
            &topo::test_support::finished(
                "the measured body",
                topo::Body::clone(b),
                Tol::witness(),
            ),
            Tol::witness(),
        )
        .volume
    };
    // Pappus: a quarter turn of the annulus about the spine radius.
    let (r_out, r_in) = (KLEIN_R + KLEIN_WALL / 2.0, KLEIN_R - KLEIN_WALL / 2.0);
    let want = core::f64::consts::PI.powi(2) / 2.0 * 1.2 * (r_out.powi(2) - r_in.powi(2));
    let (got, hand) = (volume(&open), volume(&by_hand));
    println!("[measured] opened elbow volume {got}, hand-built {hand}, Pappus {want}");
    assert!(
        (got - want).abs() <= 1e-12,
        "opened volume {got}, want {want}"
    );
    assert!(
        (hand - want).abs() <= 1e-12,
        "hand-built volume {hand}, want {want}"
    );
}

/// **ONE klein cap designated, not both.** One cavity cap stays on its
/// meridian plane while the other moves in, off the axis, to spiric rims.
/// So the opened arm builds through every stage, and check 7 measures the
/// spiric-bounded cap: the cavity keeps the turn `θ − asin(t/ρ)` at
/// radius `ρ`, one cap moved, and the volume is the disc's quarter turn
/// less that cut revolve.
#[test]
fn the_klein_elbow_opens_at_one_cap_to_its_measured_volume() {
    let r = KLEIN_R + KLEIN_WALL / 2.0;
    let solid = klein_elbow(vec![circle_loop(r)]);
    let cap = solid
        .faces()
        .find(|(fk, _)| matches!(solid.face_surface(*fk), Ok(geom::Surface::Plane { .. })))
        .map(|(k, _)| k)
        .expect("a partial revolve has a meridian end cap");
    let open = topo::shell_open(
        &finished("the operand", solid, Tol::witness()),
        KLEIN_WALL,
        &[cap],
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .unwrap_or_else(|e| panic!("the one-cap arm opens, got {e:?}"))
    .body;
    assert_eq!(
        open.shells().count(),
        1,
        "the cavity opens through the designated cap"
    );
    let disc = |caps: f64, a: f64| disc_cut_volume(KLEIN_TURN, KLEIN_WALL, caps, KLEIN_SPINE, a);
    assert_hollow_volume(
        "the one-cap klein arm",
        &open,
        disc(0.0, r) - disc(1.0, r - KLEIN_WALL),
    );
}

/// **A sealed hex prism with a coaxial bore**: every side plane stands
/// parallel to the bore's axis and beside it, the ends normal to it, so
/// the solid is axial and hollows through the axial door at once. The
/// wall is the holed prism less the cavity: the hexagon eroded by `t`
/// (its apothem shortened by `t`) less the bore dilated by `t`, over
/// the height less `2t`.
#[test]
fn a_hex_prism_with_a_coaxial_bore_hollows_to_its_closed_form() {
    let (big, bore, h, t) = (1.0, 0.3, 0.8, 0.05);
    let hex = bulge_loop(
        (0..6)
            .map(|i| {
                let a = core::f64::consts::TAU * f64::from(i) / 6.0;
                (Point2::new(big * a.cos(), big * a.sin()), 0.0)
            })
            .collect(),
    );
    let hole = bulge_loop(vec![
        (Point2::new(bore, 0.0), 1.0),
        (Point2::new(-bore, 0.0), 1.0),
    ]);
    let profile = Profile::new(SketchPlane::xy(), vec![hex, hole])
        .validate(Tol::witness())
        .expect("a bored hexagon validates");
    let body = extrude(
        &profile,
        Extrusion::straight(h, ExtrudeSide::Along),
        Tol::witness(),
    )
    .expect("the bored hex prism extrudes")
    .body;
    assert!(
        topo::is_axial(&body, band()).expect("the axis gate decides"),
        "hexagon sides parallel to the bore's axis, ends normal to it"
    );
    let pi = core::f64::consts::PI;
    let apothem = big * (pi / 6.0).cos();
    let hex_area = |a: f64| 2.0 * 3.0f64.sqrt() * a * a;
    let operand = hex_area(apothem) * h - pi * bore * bore * h;
    let cavity = (hex_area(apothem - t) - pi * (bore + t).powi(2)) * (h - 2.0 * t);
    let want = operand - cavity;
    let hollow = topo::shell(
        &finished("the operand", body, Tol::witness()),
        t,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .unwrap_or_else(|e| panic!("the bored hex prism hollows: {e:?}"))
    .body;
    assert_eq!(
        topo::validate_geometric(&hollow, Tol::witness()),
        Ok(()),
        "tier 3"
    );
    assert_eq!(hollow.shells().count(), 2, "the wall and its cavity");
    let got = topo::test_support::pinned_volume("props", &hollow, Tol::witness()).volume;
    println!("[measured] bored hex prism hollow {got}, closed form {want}");
    assert!((got - want).abs() <= 1e-12, "hollow {got}, want {want}");
}

/// A profile extruded `h` along `z` and hollowed by `t`, matched to its
/// closed form `want`: it is axial (every side parallel to `z` or
/// normal to it), hollows through the axial door at once, and passes
/// tier 3 as a wall and its cavity.
fn assert_extrusion_hollows_axially(
    what: &str,
    loops: Vec<ProfileLoop<f64>>,
    h: f64,
    t: f64,
    want: f64,
) {
    let profile = Profile::new(SketchPlane::xy(), loops)
        .validate(Tol::witness())
        .unwrap_or_else(|e| panic!("{what}: the profile validates: {e:?}"));
    let body = extrude(
        &profile,
        Extrusion::straight(h, ExtrudeSide::Along),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("{what}: extrudes: {e:?}"))
    .body;
    assert!(
        topo::is_axial(&body, band()).expect("the axis gate decides"),
        "{what}: sides parallel to the axis, ends normal to it"
    );
    let hollow = topo::shell(
        &finished("the operand", body, Tol::witness()),
        t,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .unwrap_or_else(|e| panic!("{what} hollows: {e:?}"))
    .body;
    assert_eq!(
        topo::validate_geometric(&hollow, Tol::witness()),
        Ok(()),
        "{what}: tier 3"
    );
    assert_eq!(
        hollow.shells().count(),
        2,
        "{what}: the wall and its cavity"
    );
    let got = topo::test_support::pinned_volume("props", &hollow, Tol::witness()).volume;
    println!("[measured] {what} hollow {got}, closed form {want}");
    assert!(
        (got - want).abs() <= 1e-12,
        "{what}: hollow {got}, want {want}"
    );
}

/// **A D-shaft**: a disc of radius `R` cut by a flat at `x = s`,
/// extruded. The flat stands parallel to the cylinder's axis and beside
/// it, on either side, so the shaft hollows through the axial door. The
/// cavity is the D eroded by `t` — the disc's radius and the flat's
/// stand-off both less `t` — over the height less `2t`, for the area
/// `A(R, s) = R²(π − acos(s/R)) + s√(R² − s²)` of the disc's part with
/// `x ≤ s`.
#[test]
fn a_d_shaft_hollows_to_its_closed_form_with_the_flat_either_side_of_the_axis() {
    let (big, h, t): (f64, f64, f64) = (1.0, 0.8, 0.05);
    let area = |r: f64, s: f64| {
        r * r * (core::f64::consts::PI - (s / r).acos()) + s * (r * r - s * s).sqrt()
    };
    for s in [0.6f64, -0.6] {
        let y = (big * big - s * s).sqrt();
        let sweep = core::f64::consts::TAU - 2.0 * (s / big).acos();
        let d = bulge_loop(vec![
            (Point2::new(s, -y), 0.0),
            (Point2::new(s, y), (sweep / 4.0).tan()),
        ]);
        let want = area(big, s) * h - area(big - t, s - t) * (h - 2.0 * t);
        assert_extrusion_hollows_axially(
            &format!("the D-shaft with its flat at x = {s}"),
            vec![d],
            h,
            t,
            want,
        );
    }
}

/// **A box with an off-centre coaxial bore**: a square with a round
/// hole off its centre, extruded. Every side plane stands parallel to
/// the bore's axis and beside it, the ends normal to it, so the solid
/// is axial though no side is centred on the axis. The cavity is the
/// square eroded by `t` less the bore dilated by `t`, over the height
/// less `2t`.
#[test]
fn a_box_with_an_off_centre_coaxial_bore_hollows_to_its_closed_form() {
    let (side, bore, h, t) = (1.0, 0.2, 0.8, 0.05);
    let (cx, cy) = (0.15, 0.1);
    let half = side / 2.0;
    let square = bulge_loop(vec![
        (Point2::new(-half, -half), 0.0),
        (Point2::new(half, -half), 0.0),
        (Point2::new(half, half), 0.0),
        (Point2::new(-half, half), 0.0),
    ]);
    let hole = bulge_loop(vec![
        (Point2::new(cx + bore, cy), 1.0),
        (Point2::new(cx - bore, cy), 1.0),
    ]);
    let pi = core::f64::consts::PI;
    let operand = (side * side - pi * bore * bore) * h;
    let cavity = ((side - 2.0 * t).powi(2) - pi * (bore + t).powi(2)) * (h - 2.0 * t);
    assert_extrusion_hollows_axially(
        "the box with an off-centre bore",
        vec![square, hole],
        h,
        t,
        operand - cavity,
    );
}

// ---------------------------------------------------------------------
// The rim on a solid of revolution (#1082)
// ---------------------------------------------------------------------

/// Every planar face whose plane sits at station `y` — the CHART, which
/// on a full revolve is what a cap is worn by.
fn plane_chart_at_y(body: &Body<f64>, y: f64) -> Vec<FaceKey> {
    body.faces()
        .filter(|(fk, _)| {
            matches!(body.face_surface(*fk),
                Ok(geom::Surface::Plane { frame, .. }) if (frame.origin().y - y).abs() < 1e-12)
        })
        .map(|(k, _)| k)
        .collect()
}

/// **The AXIS-TOUCHING cap: one rim annulus, and it meshes.**
///
/// A full revolve of an axis-touching meridian wears its cap on one disc
/// face whose rim is one closed circle, and the cavity counterpart's
/// boundary is the same shape one wall in. Gluing that counterpart on
/// as a ring would put it ON the designated boundary — the #1082
/// class. The rim is instead built on the chart as ONE region, so the
/// mouth comes back as a single annulus carrying a single ring, the cup
/// is genus 0 exactly as `topo::shell`'s docs say, and the CDT accepts
/// it.
#[test]
fn a_revolved_cap_opens_to_one_annular_rim() {
    let tol = Tol::witness();
    let (r, h, t) = (0.5, 0.4, 0.05);
    let body = vessel(r, h);
    let chart = plane_chart_at_y(&body, h);
    assert_eq!(chart.len(), 1, "a full revolve builds its cap whole");
    let cup = topo::shell_open(
        &finished("the operand", body.clone(), tol),
        t,
        &chart,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("the drum opens")
    .body;

    assert_eq!(topo::validate_geometric(&cup, tol), Ok(()), "tier 3");
    assert_eq!(cup.shells().count(), 1, "the rim fuses the cavity in");
    assert_eq!(
        (rings_of(&cup), genus_of(&cup)),
        (1, 0),
        "one rim annulus with one ring, and a cup is genus 0"
    );
    let mouth: Vec<FaceKey> = plane_chart_at_y(&cup, h);
    assert_eq!(mouth.len(), 1, "the mouth is ONE rim face");

    for delta in [1e-2, 1e-3, 2e-4] {
        mesh::tessellate(&cup, delta, tol)
            .unwrap_or_else(|e| panic!("the rim must triangulate at delta = {delta}, got {e:?}"));
    }
    let props = topo::mass_properties(&cup, tol, topo::test_support::pinned_resolution(tol))
        .expect("props");
    let want = core::f64::consts::PI * (r * r * h - (r - t) * (r - t) * (h - t));
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-9 + props.enclosure.volume_pad,
        "drum cup volume: got {} (pad {}), want {want}",
        props.enclosure.volume,
        props.enclosure.volume_pad
    );
}

/// **The ANNULAR cap: TWO disjoint rim annuli**, which is a face SPLIT
/// and not a ring placement — the second shape of the #1082 class. A
/// full revolve of a CLOSED off-axis meridian builds its cap whole, so
/// the mouth is one annular face; its cavity counterpart is a
/// smaller annulus sitting strictly inside it, and the material between
/// them is two disjoint rings of wall. Both are built: the hole is
/// promoted to its own rim face before the glue and collects the
/// designated face's own hole after it.
#[test]
fn an_annular_cap_opens_to_two_disjoint_rims() {
    let tol = Tol::witness();
    let (ri, ro, h, t) = (0.30, 0.50, 0.40, 0.05);
    let body = tube(ri, ro, h);
    let chart = plane_chart_at_y(&body, h);
    assert_eq!(
        chart.len(),
        1,
        "a full revolve builds its annular cap whole, so this cap is ONE face"
    );
    let cup = topo::shell_open(
        &finished("the operand", body.clone(), tol),
        t,
        &chart,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("the tube opens")
    .body;

    assert_eq!(topo::validate_geometric(&cup, tol), Ok(()), "tier 3");
    assert_eq!(cup.shells().count(), 1);
    assert_eq!(
        (rings_of(&cup), genus_of(&cup)),
        (4, 1),
        "two rim annuli and the two floor annuli, one ring each; the bore keeps the cup genus 1"
    );
    // The two rims, named by the radii they run between.
    let mut radii: Vec<(f64, f64)> = plane_chart_at_y(&cup, h)
        .into_iter()
        .map(|k| {
            let f = cup.get_face(k).expect("rim face");
            assert_eq!(f.rings.len(), 1, "each rim is an annulus");
            let radius = |lk| {
                let LoopBoundary::Cycle { first } = cup.get_loop(lk).expect("loop").boundary else {
                    panic!("an empty rim loop")
                };
                let he = cup.loop_cycle(first).expect("cycle")[0];
                let e = cup
                    .get_edge(cup.get_half_edge(he).expect("he").edge)
                    .expect("edge");
                match cup
                    .get_curve_geom(e.curve)
                    .and_then(|g| g.certified())
                    .expect("carrier")
                    .carrier()
                {
                    geom::Curve3::Circle(circle) => circle.radius(),
                    other => panic!("a rim bounded by {other:?}"),
                }
            };
            (radius(f.rings[0]), radius(f.outer))
        })
        .collect();
    radii.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(radii.len(), 2, "two rim faces on the mouth plane");
    for (got, want) in radii.iter().zip([(ri, ri + t), (ro - t, ro)]) {
        assert!(
            (got.0 - want.0).abs() < 1e-12 && (got.1 - want.1).abs() < 1e-12,
            "rim between {got:?}, want {want:?}"
        );
    }

    for delta in [1e-2, 1e-3, 2e-4] {
        mesh::tessellate(&cup, delta, tol)
            .unwrap_or_else(|e| panic!("the rims must triangulate at delta = {delta}, got {e:?}"));
    }
    let props = topo::mass_properties(&cup, tol, topo::test_support::pinned_resolution(tol))
        .expect("props");
    let want = core::f64::consts::PI
        * ((ro * ro - ri * ri) * h - ((ro - t).powi(2) - (ri + t).powi(2)) * (h - t));
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-9 + props.enclosure.volume_pad,
        "tube cup volume: got {} (pad {}), want {want}",
        props.enclosure.volume,
        props.enclosure.volume_pad
    );
}

/// **The wrong body #1082 named no longer composes.** It was built
/// through the PUBLIC doors the verb used to compose: shell it sealed,
/// lift the cavity's counterpart chart onto the designated one
/// (`replace_faces_offset`, the same distance the verb derives from the
/// two planes), then `kfmrh` each pair straight on — skipping the step
/// that makes the chart one region. On an annular cap that minted a
/// ring standing on its own face's outer loop, through the cap's radial
/// seam. A full revolve now builds the annular cap whole, its bore a
/// ring, so the counterpart the glue would demote carries a ring of its
/// own and `kfmrh` refuses it before any body exists. (An axis-touching
/// cap's glue still composes, and fails at check 2:
/// `common::cert_corpus::f64_only_corpus`.)
#[test]
fn the_old_rim_composition_refuses_at_the_glue_on_an_annular_cap() {
    let tol = Tol::witness();
    let t = 0.05;
    let (body, y) = (tube(0.30, 0.50, 0.40), 0.40);
    let mut sealed = topo::shell(
        &finished("the operand", body.clone(), tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("the sealed shell")
    .body
    .into_body();
    let mouth = plane_chart_at_y(&sealed, y);
    let counterpart = plane_chart_at_y(&sealed, y - t);
    assert_eq!(
        (mouth.len(), counterpart.len()),
        (1, 1),
        "the annular cap and its counterpart are one face each"
    );
    let plane_of = |b: &Body<f64>, f: FaceKey| match b.face_surface(f) {
        Ok(geom::Surface::Plane { frame, .. }) => {
            let (origin, normal) = (frame.origin(), frame.axis());
            (origin, normal)
        }
        other => panic!("a non-planar cap: {other:?}"),
    };
    let (o_from, n_from) = plane_of(&sealed, counterpart[0]);
    let (o_onto, _) = plane_of(&sealed, mouth[0]);
    let back = (o_onto - o_from).dot(n_from);
    topo::replace_faces_offset(
        &mut sealed,
        &counterpart,
        back,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("the counterpart chart lifts onto the mouth plane");
    assert_eq!(
        sealed.kfmrh(mouth[0], counterpart[0]),
        Err(topo::EulerOpError::FaceHasRings {
            face: counterpart[0]
        }),
        "the ringed counterpart refuses the raw glue"
    );
}

/// **The validator's net, shown firing** — tier 3's check 9 through an
/// outer EDGE, on the anatomy the rim construction removes, and the
/// composed door's vector equal to the battery's there.
///
/// A full revolve builds the annular cap unslit (the row above), so
/// the old slit shape is restored by hand: one public `mekr_chord` on
/// the mouth and one on its counterpart joins each bore ring to its
/// outer cycle. The old composition is then replayed — lift the
/// counterpart onto the mouth plane, `kfmrh` straight on — and the
/// counterpart's slit runs along the mouth's own, so the ring it leaves
/// stands on the outer loop with no vertex position shared.
///
/// Which outer-EDGE arm fires is a fact about arm ORDER: the
/// counterpart's slit runs from radius ri+t to ro-t along the mouth's
/// slit, so its ENDPOINTS are interior points of that edge — the
/// vertex-on-edge arm sees them before the edge-along-edge arm gets to
/// the edge. The row pins "an edge of the outer loop is involved, and
/// no vertex of it is", which is what separates this fixture from the
/// vertex arm `topo`'s own samples carry.
#[test]
fn a_re_slit_annular_caps_old_glue_reaches_check_9_through_an_outer_edge() {
    let tol = Tol::witness();
    let t = 0.05;
    let (body, y) = (tube(0.30, 0.50, 0.40), 0.40);
    let mut sealed = topo::shell(
        &finished("the operand", body.clone(), tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("the sealed shell")
    .body
    .into_body();
    let mouth = plane_chart_at_y(&sealed, y);
    let counterpart = plane_chart_at_y(&sealed, y - t);
    assert_eq!(
        (mouth.len(), counterpart.len()),
        (1, 1),
        "the annular cap and its counterpart are one face each"
    );
    let anchor = |b: &Body<f64>, lp| match b.get_loop(lp).expect("loop").boundary {
        LoopBoundary::Cycle { first } => first,
        ref other => panic!("a cycle, got {other:?}"),
    };
    for face in [mouth[0], counterpart[0]] {
        let fd = sealed.get_face(face).expect("face").clone();
        let [ring] = fd.rings[..] else {
            panic!(
                "an unslit annulus carries its bore as one ring, got {:?}",
                fd.rings
            )
        };
        let site = topo::construction::MekrSite::Cycles {
            target: anchor(&sealed, fd.outer),
            ring: anchor(&sealed, ring),
        };
        sealed.mekr_chord(site, tol).expect("the slit mekr");
    }
    let plane_of = |b: &Body<f64>, f: FaceKey| match b.face_surface(f) {
        Ok(geom::Surface::Plane { frame, .. }) => {
            let (origin, normal) = (frame.origin(), frame.axis());
            (origin, normal)
        }
        other => panic!("a non-planar cap: {other:?}"),
    };
    let (o_from, n_from) = plane_of(&sealed, counterpart[0]);
    let (o_onto, _) = plane_of(&sealed, mouth[0]);
    let back = (o_onto - o_from).dot(n_from);
    topo::replace_faces_offset(
        &mut sealed,
        &counterpart,
        back,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("the counterpart chart lifts onto the mouth plane");
    let carried = sealed
        .kfmrh_carried_redescriptions(mouth[0], counterpart[0])
        .expect("the glue's restatements");
    sealed
        .kfmrh_describing(mouth[0], counterpart[0], &carried, tol)
        .expect("the slit counterpart takes the raw glue");
    let composed = topo::validate_geometric(&sealed, tol)
        .expect_err("a ring standing on its outer loop must refuse");
    let battery = topo::contact_marks(&sealed, tol).expect_err("the battery");
    assert_eq!(
        composed, battery,
        "the split must not move or drop an error on a check-9 body"
    );
    let contacts: Vec<&topo::ValidationError> = composed
        .iter()
        .filter(|e| matches!(e, topo::ValidationError::RingMeetsOuter { .. }))
        .collect();
    assert!(
        contacts.iter().any(|e| matches!(
            e,
            topo::ValidationError::RingMeetsOuter {
                contact: topo::RingContact::VertexOnEdge { .. },
                ..
            }
        )),
        "tier 3 names the counterpart's slit end on the mouth's slit; got {composed:?}"
    );
    assert!(
        !contacts.iter().any(|e| matches!(
            e,
            topo::ValidationError::RingMeetsOuter {
                contact: topo::RingContact::Vertex { .. },
                ..
            }
        )),
        "no vertex position is shared, so no vertex contact; got {contacts:?}"
    );
}

// ---------------------------------------------------------------------
// The oblique junction, after the simultaneous door (#1081, PR-2a)
// ---------------------------------------------------------------------

/// **Every all-planar oblique prism hollows, and the hexagon says so
/// in closed form.**
///
/// These four were the ordinal-100/101 rows that PINNED the defect:
/// each refused at the per-chart door's transported corner (the
/// since-retired `ReanchorOffCarrier`) with a gap of exactly
/// `t·|cos θ|`. The law was never wrong — it was measuring a corner
/// transported once per chart, which accumulates `Σ dᵢ·nᵢ` where an
/// offset body needs the point satisfying every `nᵢ·x = nᵢ·oᵢ + dᵢ` at
/// once. `offset_planes_together` solves that point instead, so the
/// gap has nowhere to open.
///
/// The hexagon carries the closed form because "it hollows" is not the
/// claim: a regular hexagon's INRADIUS shrinks by exactly the wall, so
/// the cavity is the hexagon of circumradius `R − 2t/√3` over a height
/// short by `2t`. A corner solved to the wrong point would still
/// produce a valid two-shell body — that is the whole reason #1081's
/// gate had to stay load-bearing until this door existed — and only
/// the volume catches it.
#[test]
fn oblique_planar_prisms_hollow_with_their_closed_forms() {
    let tol = Tol::witness();
    let t = 0.02;
    let s3 = 3.0_f64.sqrt();
    let r = 0.2;
    let hex: Vec<(f64, f64)> = (0..6)
        .map(|i| {
            let a = core::f64::consts::TAU * f64::from(i) / 6.0;
            (r * a.cos(), r * a.sin())
        })
        .collect();
    let area = |r: f64| 1.5 * s3 * r * r;
    let hex_want = area(r) * 0.25 - area(r - 2.0 * t / s3) * (0.25 - 2.0 * t);

    // The other three carry closed forms too, from the footprint's own
    // INSET polygon (each edge line moved in by `t`, re-crossed with
    // its neighbours) — the same shape as the hexagon's, derived
    // generally instead of per fixture. Shipping these rows on
    // "hollows, two shells, tier 3" alone was an undisclosed narrowing
    // of this unit's acceptance: a corner solved to the wrong point
    // satisfies every one of those three.
    let want_of =
        |pts: &[(f64, f64)]| shoelace(pts) * 0.25 - shoelace(&inset(pts, t)) * (0.25 - 2.0 * t);
    let bevel = vec![(0.0, 0.0), (0.4, 0.0), (0.3, 0.3), (0.0, 0.3)];
    let kite = vec![(0.0, 0.0), (0.2, -0.1), (0.4, 0.0), (0.2, 0.3)];
    let triangle = vec![(0.0, 0.0), (0.3, 0.0), (0.15, 0.26)];
    for (what, pts, want) in [
        ("a regular hexagon (120 deg)", hex, Some(hex_want)),
        (
            "a box with ONE bevelled side (135 deg)",
            bevel.clone(),
            Some(want_of(&bevel)),
        ),
        (
            "a kite (no right angle anywhere)",
            kite.clone(),
            Some(want_of(&kite)),
        ),
        (
            "a triangle (58/58/64)",
            triangle.clone(),
            Some(want_of(&triangle)),
        ),
    ] {
        let body = prism(corners(&pts), 0.25, tol);
        let hollow = topo::shell(
            &finished("the operand", body.clone(), tol),
            t,
            tol,
            geom_core::WorkAllowance::ONE,
        )
        .unwrap_or_else(|e| {
            panic!(
                "{what}: an oblique planar junction hollows now, got {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        })
        .body;
        assert_eq!(
            topo::validate_geometric(&hollow, tol),
            Ok(()),
            "{what}: tier 3"
        );
        assert_eq!(hollow.shells().count(), 2, "{what}: outer + cavity");
        let props = topo::mass_properties(&hollow, tol, topo::test_support::pinned_resolution(tol))
            .expect("props");
        println!("[oblique] {what}: wall volume {}", props.enclosure.volume);
        if let Some(want) = want {
            assert!(
                (props.enclosure.volume - want).abs() <= 1e-12,
                "{what}: the wall's closed form is {want}, got {}",
                props.enclosure.volume
            );
        }
    }
}

/// **The opened arm on the oblique planar prisms.** Their cavity goes
/// through `offset_planes_together`, each corner solved against all the
/// planes meeting it, of which the cap's holds still. The three prisms
/// open to their closed forms (the inset footprint's area times the height
/// less the floor, taken from the block).
#[test]
fn oblique_planar_prisms_open_at_their_cap() {
    let tol = Tol::witness();
    let t = 0.02;
    let bevel = vec![(0.0, 0.0), (0.4, 0.0), (0.3, 0.3), (0.0, 0.3)];
    let kite = vec![(0.0, 0.0), (0.2, -0.1), (0.4, 0.0), (0.2, 0.3)];
    let triangle = vec![(0.0, 0.0), (0.3, 0.0), (0.15, 0.26)];
    for (what, pts) in [
        ("a box with ONE bevelled side (135 deg)", bevel),
        ("a kite (no right angle anywhere)", kite),
        ("a triangle (58/58/64)", triangle),
    ] {
        let body = prism(corners(&pts), 0.25, tol);
        let cap = plane_face_at(&body, 0.25);
        match topo::shell_open(
            &finished("the operand", body.clone(), tol),
            t,
            &[cap],
            tol,
            geom_core::WorkAllowance::ONE,
        ) {
            Ok(s) => {
                let props =
                    topo::mass_properties(&s.body, tol, topo::test_support::pinned_resolution(tol))
                        .expect("props");
                // The sealed wall plus the lid: the footprint's inset
                // polygon times `t`.
                let want = shoelace(&pts) * 0.25 - shoelace(&inset(&pts, t)) * (0.25 - t);
                println!(
                    "[oblique-open] {what}: BUILDS tier3={:?} volume={} want={want}",
                    topo::validate_geometric(&s.body, tol),
                    props.enclosure.volume
                );
                assert_eq!(
                    topo::validate_geometric(&s.body, tol),
                    Ok(()),
                    "{what}: tier 3"
                );
                assert!(
                    (props.enclosure.volume - want).abs() <= 1e-12,
                    "{what}: the cup's closed form is {want}, got {}",
                    props.enclosure.volume
                );
            }
            Err(e) => panic!(
                "{what}: an all-planar cap opens, got {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            ),
        }
    }
}

/// **The differential, MOVED: a curved junction on a body of
/// REVOLUTION now hollows; a curved junction the axial reduction has no
/// coordinates for still refuses.**
///
/// This row was the boundary of PR-2a's scope, stated as a measurement.
/// The boundary has moved, and it is re-measured here rather than
/// re-argued: `shell` now takes an AXIAL branch for a body whose
/// surfaces are all planes, cylinders, cones or spheres about one axis,
/// and solves each corner in the meridian half-plane. The cone frustum
/// — the cheapest curved junction there is — hollows, and
/// `sf2b_axial.rs` pins its wall to the difference of two frusta.
///
/// What still refuses is what the reduction has no frame for: a TORUS
/// wall, which is outside the axial kinds and therefore never reaches
/// the door, and keeps the C5 table's own refusal about the pair. That
/// is the honest boundary of a unit that widened no table.
#[test]
fn a_curved_face_at_the_junction_moves_by_its_kind() {
    let tol = Tol::witness();
    let (r, h, t) = (0.5, 0.4, 0.05);
    // A CONE FRUSTUM between two caps: the slant meets both caps
    // obliquely and the cone's offset is not a translation.
    let frustum = revolve(
        &Profile::new(
            SketchPlane::xy(),
            vec![bulge_loop(vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(0.30, 0.0), 0.0),
                (Point2::new(0.20, 0.40), 0.0),
                (Point2::new(0.0, 0.40), 0.0),
            ])],
        )
        .validate(tol)
        .expect("the frustum meridian validates"),
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        Revolution::Full,
        tol,
    )
    .expect("the frustum revolves")
    .body;
    let hollow = topo::shell(
        &finished("the operand", frustum.clone(), tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("a cone frustum's junction is inside the axial door")
    .body;
    assert_eq!(topo::validate_geometric(&hollow, tol), Ok(()), "tier 3");
    assert_eq!(hollow.shells().count(), 2, "outer + cavity");

    // And the drum still hollows, because a cylinder between two caps
    // NORMAL to its axis was always inside the surviving class. It
    // takes the axial branch now rather than the per-chart one, and
    // `sf2b_axial.rs` carries the closed form that says the branch
    // change did not move the answer.
    let drum = vessel(r, h);
    topo::shell(
        &finished("the operand", drum.clone(), tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("the drum still hollows");
}

/// **The simultaneous door names its own scope, at the door.**
///
/// Both gates are structural and both are checked before anything is
/// written: a corner's answer is a system of PLANE equations, so a
/// curved face has no equation to contribute, and a face the door was
/// not told about is a plane missing from every corner it touches.
/// Refused typed rather than solved on what happened to be passed.
#[test]
fn the_simultaneous_door_names_its_scope() {
    let tol = Tol::witness();
    // A curved face has no plane equation to bring to its corners.
    let mut vessel_body = vessel(1.0, 2.0);
    let moves = moves_by(charts(&vessel_body), -0.1);
    let e = topo::offset_planes_together(&mut vessel_body, &moves, band(), tol)
        .expect_err("a cylinder has no plane equation");
    assert!(
        matches!(e, topo::ReplaceFaceError::TogetherNonPlanar { .. }),
        "the scope gate names the non-planar face: {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );

    // A face the door was not told about is a plane missing from every
    // corner it touches.
    let mut boxy_body = block(2.0, 3.0, 4.0, Tol::witness());
    let mut partial = moves_by(charts(&boxy_body), -0.1);
    partial.pop();
    let e = topo::offset_planes_together(&mut boxy_body, &partial, band(), tol)
        .expect_err("a partial moving set has corners this door cannot solve");
    assert!(
        matches!(e, topo::ReplaceFaceError::TogetherPartialSet { .. }),
        "the scope gate names the face nothing moved: {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );

    // **The third gate: a corner whose planes do not determine a
    // point.** A footprint with a STRAIGHT vertex extrudes into one
    // wall over the run, with one rim edge on each cap; a station cut
    // back into both rims (the shape a boolean's cut leaves) is a
    // corner with exactly TWO distinct planes, the cap and the wall.
    // Two planes determine a line, not a point: solved on what it has,
    // the door would place the corner anywhere along that line.
    // Refused instead, naming the shape and the count.
    let mut straight = prism(
        corners(&[(0.0, 0.0), (0.5, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        0.4,
        tol,
    );
    for z in [0.0, 0.4] {
        let rim = straight
            .edges()
            .find(|(_, e)| {
                let p = |h| {
                    let v = straight.get_half_edge(h).unwrap().start;
                    *straight
                        .get_point(straight.get_vertex(v).unwrap().point)
                        .unwrap()
                };
                let (a, b) = (p(e.he_plus), p(e.he_minus));
                [a, b]
                    .iter()
                    .all(|q| q.y.abs() < 1e-12 && (q.z - z).abs() < 1e-12)
            })
            .map(|(k, _)| k)
            .expect("the run's rim on this cap");
        straight = cut_stations(straight, rim, &[Point3::new(0.5, 0.0, z)], tol);
    }
    let moves = moves_by(charts(&straight), -0.05);
    let e = topo::offset_planes_together(&mut straight, &moves, band(), tol)
        .expect_err("a coplanar-adjacent corner determines no point");
    let topo::ReplaceFaceError::TogetherCorner { planes, what, .. } = &e else {
        panic!(
            "the corner gate must name the shape, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        );
    };
    println!("[scope] coplanar-adjacent corner: {planes} planes — {what}");
    assert_eq!(*planes, 2, "the cap and the run's one wall");
    assert!(
        what.contains("fewer than three distinct planes"),
        "the refusal must say what is missing, got {what}"
    );

    // And the body is UNTOUCHED by either refusal — every decision is
    // taken before the clone is written and the clone is dropped.
    assert_eq!(
        topo::validate_geometric(&boxy_body, tol),
        Ok(()),
        "a refused call leaves the operand exactly as it was"
    );
}

/// Twice the signed area of a simple polygon, halved — the footprint
/// area the wall's closed form is built from.
fn shoelace(pts: &[(f64, f64)]) -> f64 {
    let n = pts.len();
    (0..n)
        .map(|i| {
            let (x0, y0) = pts[i];
            let (x1, y1) = pts[(i + 1) % n];
            x0 * y1 - x1 * y0
        })
        .sum::<f64>()
        / 2.0
}

/// The footprint inset by `t`: every edge line moved inward by `t`
/// along its own left normal (inward for a CCW loop), then re-crossed
/// with its neighbours. This is the 2-D shadow of exactly what the
/// simultaneous door does in 3-D, which is why it is the right closed
/// form to check the door against — and it is derived here rather than
/// read off the door, so the two are independent.
fn inset(pts: &[(f64, f64)], t: f64) -> Vec<(f64, f64)> {
    let n = pts.len();
    let line = |i: usize| -> (f64, f64, f64, f64) {
        let (px, py) = pts[i];
        let (qx, qy) = pts[(i + 1) % n];
        let (dx, dy) = (qx - px, qy - py);
        let l = dx.hypot(dy);
        let (nx, ny) = (-dy / l, dx / l);
        (px + t * nx, py + t * ny, dx, dy)
    };
    (0..n)
        .map(|i| {
            let (x0, y0, dx0, dy0) = line((i + n - 1) % n);
            let (x1, y1, dx1, dy1) = line(i);
            let det = dx0 * (-dy1) - (-dx1) * dy0;
            let a = ((x1 - x0) * (-dy1) - (-dx1) * (y1 - y0)) / det;
            (x0 + a * dx0, y0 + a * dy0)
        })
        .collect()
}

// ---------------------------------------------------------------------
// CERT-M2 R2 review probe (not part of the unit): does the composed
// door's new `?` gating DROP an error the old battery reported?
//
// `contact_marks` runs the OLD battery verbatim (checks 1-6, then
// check 7 gated on `errors.is_empty()`, then checks 8 and 9), so its
// error vector IS the pre-split `validate_geometric` vector. The
// composed door now runs checks 1-6, 8, 9 and only reaches check 7 if
// all of them are silent. Any body failing check 8 or 9 that also had
// a check-7 error therefore loses it.
// ---------------------------------------------------------------------
#[test]
fn r2_probe_composed_door_vs_old_battery_on_a_check_9_body() {
    let tol = Tol::witness();
    let t = 0.05;
    for (what, body, y) in [("an axis-touching cap", vessel(0.5, 0.4), 0.4)] {
        let mut sealed = topo::shell(
            &finished("the operand", body.clone(), tol),
            t,
            tol,
            geom_core::WorkAllowance::ONE,
        )
        .expect("the sealed shell")
        .body
        .into_body();
        let mouth = plane_chart_at_y(&sealed, y);
        let counterpart = plane_chart_at_y(&sealed, y - t);
        let plane_of = |b: &Body<f64>, f: FaceKey| match b.face_surface(f) {
            Ok(geom::Surface::Plane { frame, .. }) => {
                let (origin, normal) = (frame.origin(), frame.axis());
                (origin, normal)
            }
            other => panic!("{what}: a non-planar cap: {other:?}"),
        };
        let (o_from, n_from) = plane_of(&sealed, counterpart[0]);
        let (o_onto, _) = plane_of(&sealed, mouth[0]);
        let back = (o_onto - o_from).dot(n_from);
        topo::replace_faces_offset(
            &mut sealed,
            &counterpart,
            back,
            tol,
            geom_core::WorkAllowance::ONE,
        )
        .expect("the counterpart chart lifts onto the mouth plane");
        for (&rim, &source) in mouth.iter().zip(&counterpart) {
            // Lifts RechartStrandsDescriptions: the old raw glue's body, stranded descriptions and all, is the probe's input.
            sealed
                .lifting_rechart_refusals_for_tests(|b| b.kfmrh(rim, source))
                .expect("the raw glue");
        }
        let new_door = topo::validate_geometric(&sealed, tol).expect_err("must refuse");
        let old_door = topo::contact_marks(&sealed, tol).expect_err("must refuse");
        let names = |v: &[topo::ValidationError]| -> Vec<String> {
            v.iter()
                .map(|e| {
                    format!("{e:?}")
                        .split_whitespace()
                        .next()
                        .unwrap()
                        .to_string()
                })
                .collect()
        };
        println!("R2PROBE {what}");
        println!("R2PROBE   composed(new) = {:?}", names(&new_door));
        println!("R2PROBE   battery(old)  = {:?}", names(&old_door));
        let vol = |v: &[topo::ValidationError]| {
            v.iter()
                .filter(|e| {
                    matches!(
                        e,
                        topo::ValidationError::NegativeVolume { .. }
                            | topo::ValidationError::VolumeUncomputable { .. }
                    )
                })
                .count()
        };
        println!(
            "R2PROBE   check-7 errors: new={} old={}  (lost={})",
            vol(&new_door),
            vol(&old_door),
            vol(&old_door) - vol(&new_door)
        );
    }
}

/// CERT-M2 R2 probe: dump `validate_pseudomanifold` and `contact_marks`
/// verdicts over a corpus, so the "byte-identical" claim can be diffed
/// between the merge base and the head.
#[test]
fn r2_probe_other_two_passes_dump() {
    let tol = Tol::witness();
    let t = 0.05;
    let mut corpus: Vec<(String, Body<f64>)> = vec![
        ("vessel".into(), vessel(0.5, 0.4)),
        ("tube".into(), tube(0.30, 0.50, 0.40)),
        (
            "vessel_sealed".into(),
            topo::shell(
                &finished("the operand", vessel(0.5, 0.4), tol),
                t,
                tol,
                geom_core::WorkAllowance::ONE,
            )
            .expect("sealed")
            .body
            .into_body(),
        ),
    ];
    corpus.push((
        "tube_sealed".into(),
        topo::shell(
            &finished("the operand", tube(0.30, 0.50, 0.40), tol),
            t,
            tol,
            geom_core::WorkAllowance::ONE,
        )
        .expect("sealed")
        .body
        .into_body(),
    ));
    for (what, body, y) in [("corrupt_vessel", vessel(0.5, 0.4), 0.4)] {
        let mut sealed = topo::shell(
            &finished("the operand", body.clone(), tol),
            t,
            tol,
            geom_core::WorkAllowance::ONE,
        )
        .expect("sealed")
        .body
        .into_body();
        let mouth = plane_chart_at_y(&sealed, y);
        let counterpart = plane_chart_at_y(&sealed, y - t);
        let plane_of = |b: &Body<f64>, f: FaceKey| match b.face_surface(f) {
            Ok(geom::Surface::Plane { frame, .. }) => {
                let (origin, normal) = (frame.origin(), frame.axis());
                (origin, normal)
            }
            other => panic!("non-planar: {other:?}"),
        };
        let (o_from, n_from) = plane_of(&sealed, counterpart[0]);
        let (o_onto, _) = plane_of(&sealed, mouth[0]);
        let back = (o_onto - o_from).dot(n_from);
        topo::replace_faces_offset(
            &mut sealed,
            &counterpart,
            back,
            tol,
            geom_core::WorkAllowance::ONE,
        )
        .expect("lift");
        for (&rim, &source) in mouth.iter().zip(&counterpart) {
            let carried = sealed
                .kfmrh_carried_redescriptions(rim, source)
                .expect("the glue's restatements");
            sealed
                .kfmrh_describing(rim, source, &carried, tol)
                .expect("glue");
        }
        corpus.push((what.into(), sealed));
    }
    for (name, b) in &corpus {
        println!(
            "R2DUMP {name} pseudomanifold {:?}",
            topo::validate_pseudomanifold(b, &topo::ContactRecords::default(), tol)
        );
        println!(
            "R2DUMP {name} contact_marks {:?}",
            topo::contact_marks(b, tol).map(|m| m.len())
        );
        println!(
            "R2DUMP {name} contact_marks_err {:?}",
            topo::contact_marks(b, tol).err()
        );
    }
}

/// **The order pin the composition's widening gets instead of a
/// separating fixture** (CERT-M2 fix pass, standing beside the review
/// probe above rather than replacing it).
///
/// The composed door now reaches check 7 only when checks 1-6, 8 AND 9
/// are all silent, where the battery gates it on checks 1-6 alone. To
/// SEE that widening a body must pass checks 1-6, fail check 8 or 9,
/// and have a check-7 error waiting. **No such body can be built from
/// the constructions this repository has**, and the reason is uniform:
/// every surgery that leaves a ring on its own outer loop, or a
/// half-edge without its stored pcurve, leaves the same edges naming a
/// surface they no longer lie on — so check 2 fires first and the
/// battery never reaches check 7 either. The probe above measures
/// exactly that (`lost=0`), and R1's corpus reproduces it on a second
/// construction (a diagonal chord split, `ScaffoldAtRest` beside
/// `Pcurve`), which is this row's fixture.
///
/// So the widening is **unobservable in-tree, not absent**, and what
/// can honestly be pinned is the other half of the claim: on a body
/// that fails check 8 or 9, the composed door's vector is the battery's
/// vector — same errors, same order, nothing dropped and nothing
/// reordered by the split. That is what this row asserts.
#[test]
fn the_composed_doors_vector_is_the_batterys_on_a_check_8_body() {
    let tol = Tol::witness();
    // The chord split: no revolve cap reaches check 9 now that a full
    // revolve builds its caps whole (`f64_only_corpus`'s docs).
    let (what, sealed) = crate::common::cert_corpus::f64_only_corpus()
        .into_iter()
        .find(|(n, _)| n == "chord_split")
        .expect("the corpus carries the chord split");
    let composed = topo::validate_geometric(&sealed, tol).expect_err("the composed door");
    let battery = topo::contact_marks(&sealed, tol).expect_err("the battery");
    assert_eq!(
        composed, battery,
        "{what}: the split must not move or drop an error on a check-8 body"
    );
    // Non-vacuity in both directions: the body really does reach
    // check 8, and check 2 really is what stops either pass short of
    // check 7 — which is why the widening cannot be seen here.
    assert!(
        composed
            .iter()
            .any(|e| matches!(e, topo::ValidationError::Pcurve { .. })),
        "{what}: the fixture must reach check 8"
    );
    assert!(
        composed
            .iter()
            .any(|e| matches!(e, topo::ValidationError::ScaffoldAtRest { .. })),
        "{what}: check 2 is what pre-empts check 7 in BOTH passes"
    );
    assert!(
        !composed.iter().any(|e| matches!(
            e,
            topo::ValidationError::NegativeVolume { .. }
                | topo::ValidationError::VolumeUncomputable { .. }
        )),
        "{what}: neither pass reaches check 7, so the widening is invisible here"
    );
}

// =====================================================================
// The birth record
//
// Every row here reads `ShellNaming` AGAINST the body it was written
// beside: a row that only counted rows would pass on a record made of
// the right shapes and the wrong keys.
// =====================================================================

/// The role of every face of a body, decided once through the shell
/// classifier rather than per face.
fn face_roles(body: &Body<f64>) -> Vec<(FaceKey, ShellRole)> {
    let mut out = Vec::new();
    for class in topo::classify_shells(
        &topo::test_support::finished("the measured body", topo::Body::clone(body), Tol::witness()),
        Tol::witness(),
    )
    .expect("the shells classify")
    {
        for &face in &body.get_shell(class.shell).expect("the shell").faces {
            out.push((face, class.role));
        }
    }
    out
}

/// A planar face's origin and OUTWARD normal.
fn plane_of(body: &Body<f64>, face: FaceKey) -> (geom_core::Point3<f64>, geom_core::Vec3<f64>) {
    let data = body.get_face(face).expect("the face");
    let Ok(geom::Surface::Plane { frame, .. }) = body.face_surface(face) else {
        panic!("{face:?} is not planar")
    };
    let (origin, normal) = (frame.origin(), frame.axis());
    (
        origin,
        geom_brep::OutwardNormal::from_chart(normal, data.sense).vec(),
    )
}

/// The edges a loop walks, in cycle order.
fn loop_edges(body: &Body<f64>, r#loop: topo::LoopKey) -> Vec<topo::EdgeKey> {
    let LoopBoundary::Cycle { first } = body.get_loop(r#loop).expect("the loop").boundary else {
        return Vec::new();
    };
    body.loop_cycle(first)
        .expect("the cycle")
        .into_iter()
        .map(|he| body.get_half_edge(he).expect("the half-edge").edge)
        .collect()
}

/// The vertices a loop walks, in cycle order.
fn loop_vertices(body: &Body<f64>, r#loop: topo::LoopKey) -> Vec<topo::VertexKey> {
    let LoopBoundary::Cycle { first } = body.get_loop(r#loop).expect("the loop").boundary else {
        return Vec::new();
    };
    body.loop_cycle(first)
        .expect("the cycle")
        .into_iter()
        .map(|he| body.get_half_edge(he).expect("the half-edge").start)
        .collect()
}

/// Every edge on the boundary loops of `faces`.
fn boundary_edges(body: &Body<f64>, faces: &[FaceKey]) -> Vec<topo::EdgeKey> {
    let mut out = Vec::new();
    for &face in faces {
        for (lk, _, _) in body.face(face).expect("the face").loops() {
            out.extend(loop_edges(body, lk));
        }
    }
    out
}

/// Every vertex on the boundary loops of `faces`.
fn boundary_vertices(body: &Body<f64>, faces: &[FaceKey]) -> Vec<topo::VertexKey> {
    let mut out = Vec::new();
    for &face in faces {
        for (lk, _, _) in body.face(face).expect("the face").loops() {
            out.extend(loop_vertices(body, lk));
        }
    }
    out
}

/// Sorted, deduplicated — with whether anything was deduplicated away.
fn sorted_dedup<K: Ord + Copy>(keys: &[K]) -> (Vec<K>, bool) {
    let mut out = keys.to_vec();
    out.sort();
    let before = out.len();
    out.dedup();
    let deduped = out.len() != before;
    (out, deduped)
}

/// A square prism with a square bore — a holed mouth carrying no
/// revolve seam at all.
fn holed_box(side: f64, bore: f64, h: f64) -> Body<f64> {
    let square = |a: f64, b: f64| {
        bulge_loop(vec![
            (Point2::new(a, a), 0.0),
            (Point2::new(b, a), 0.0),
            (Point2::new(b, b), 0.0),
            (Point2::new(a, b), 0.0),
        ])
    };
    let lo = 0.5 * (side - bore);
    let profile = Profile::new(
        SketchPlane::xy(),
        vec![square(0.0, side), square(lo, lo + bore)],
    )
    .validate(Tol::witness())
    .expect("a square with a square hole is a valid profile");
    extrude(
        &profile,
        Extrusion::straight(h, ExtrudeSide::Along),
        Tol::witness(),
    )
    .expect("the holed square extrudes")
    .body
    .into_body()
}

/// **The whole audit of one record, against the operand AND the result.**
///
/// Read as a partition and an exactness claim, never as a count:
///
/// - the `outer` and `inner*` source columns ARE the operand's arenas,
///   in arena order, so a row that drifted would not merely mismatch a
///   length;
/// - the face channels partition the live faces; the edge and vertex
///   channels partition as survivor XOR inner twin;
/// - `dead` is EXACT in every arena — as a set it equals the mentioned
///   keys that no longer resolve, with no duplicates;
/// - every ring and hole row's `(result, source)` pair appears VERBATIM
///   in `inner_edges` / `inner_vertices`, and each source bounds the
///   designated chart in the operand. That pair of claims is what makes
///   the correspondence pinned rather than the column shapes: rotating
///   a source column by one reds here.
fn audit_record(what: &str, source: &Body<f64>, chart: &[FaceKey], shelled: &topo::Shelled<f64>) {
    let (body, record) = (&*shelled.body, &shelled.naming);
    assert_eq!(
        topo::validate_geometric(body, Tol::witness()),
        Ok(()),
        "{what}: tier 3"
    );

    // ---- outer: the undesignated operand faces, arena order, (k, k).
    let undesignated: Vec<FaceKey> = source
        .faces()
        .map(|(k, _)| k)
        .filter(|k| !chart.contains(k))
        .collect();
    assert_eq!(
        record.outer.iter().map(|&(_, s)| s).collect::<Vec<_>>(),
        undesignated,
        "{what}: outer's source column is the undesignated operand faces in arena order"
    );
    for &(result, src) in &record.outer {
        assert_eq!(result, src, "{what}: a survivor keeps its operand key");
        assert!(
            body.get_face(result).is_some(),
            "{what}: an outer wall does not resolve"
        );
    }

    // ---- inner*: the operand's arenas, in order; twins alias nothing.
    let src_faces: Vec<FaceKey> = source.faces().map(|(k, _)| k).collect();
    let src_edges: Vec<topo::EdgeKey> = source.edges().map(|(k, _)| k).collect();
    let src_vertices: Vec<topo::VertexKey> = source.vertices().map(|(k, _)| k).collect();
    assert_eq!(
        record
            .inner
            .iter()
            .map(|(_, s)| s.face())
            .collect::<Vec<_>>(),
        src_faces.iter().map(|&f| Some(f)).collect::<Vec<_>>(),
        "{what}: inner's source column is the operand's face arena"
    );
    assert_eq!(
        record
            .inner_edges
            .iter()
            .map(|(_, s)| s.clone())
            .collect::<Vec<_>>(),
        src_edges
            .iter()
            .map(|&e| topo::EdgeOrigin::Edge(e))
            .collect::<Vec<_>>(),
        "{what}: inner_edges' source column is the operand's edge arena"
    );
    assert_eq!(
        record
            .inner_vertices
            .iter()
            .map(|&(_, s)| s)
            .collect::<Vec<_>>(),
        src_vertices
            .iter()
            .map(|&v| topo::VertexOrigin::Vertex(v))
            .collect::<Vec<_>>(),
        "{what}: inner_vertices' source column is the operand's vertex arena"
    );
    for (&(twin, _), &src) in record.inner.iter().zip(&src_faces) {
        assert!(
            source.get_face(twin).is_none(),
            "{what}: a twin face aliases an operand key"
        );
        assert_eq!(
            record.inner_of(src),
            Some(twin),
            "{what}: inner_of disagrees with the row"
        );
    }
    for ((twin, _), &src) in record.inner_edges.iter().zip(&src_edges) {
        assert!(
            source.get_edge(*twin).is_none(),
            "{what}: a twin edge aliases an operand key"
        );
        assert_eq!(record.twin_edge(src), Some(*twin), "{what}: twin_edge");
    }
    for ((twin, _), &src) in record.inner_vertices.iter().zip(&src_vertices) {
        assert!(
            source.get_vertex(*twin).is_none(),
            "{what}: a twin vertex aliases an operand key"
        );
        assert_eq!(record.twin_vertex(src), Some(*twin), "{what}: twin_vertex");
    }

    // ---- faces: survivors, live twins, rims, promoted rims — a
    // partition of the live face arena.
    let mut named: Vec<FaceKey> = record.outer.iter().map(|&(r, _)| r).collect();
    named.extend(
        record
            .inner
            .iter()
            .map(|&(t, _)| t)
            .filter(|&t| body.get_face(t).is_some()),
    );
    for rim in &record.rims {
        // On a void designation the rim is a cavity twin, which the
        // twin channel already names; so is a void band's every branch.
        if rim.side == RimShell::Outer {
            named.push(rim.rim);
            // A seamed band keeps every face of its chart as a rim face.
            named.extend(
                rim.sources
                    .iter()
                    .copied()
                    .filter(|&f| f != rim.rim && body.get_face(f).is_some()),
            );
        }
        named.extend(rim.holes.iter().map(|h| h.face));
    }
    let (named, dups) = sorted_dedup(&named);
    assert!(!dups, "{what}: a live face is named by two channels");
    let (live, _) = sorted_dedup(&body.faces().map(|(k, _)| k).collect::<Vec<_>>());
    assert_eq!(named, live, "{what}: the face channels do not partition");

    // ---- edges and vertices: survivor XOR inner twin, or for an edge
    // a divided seam's minted piece, which is neither.
    let twin_edges: Vec<topo::EdgeKey> = record.inner_edges.iter().map(|row| row.0).collect();
    let pieces: Vec<topo::EdgeKey> = record
        .rims
        .iter()
        .flat_map(|rim| rim.seam_pieces.iter().map(|&(piece, _)| piece))
        .collect();
    for (edge, _) in body.edges() {
        let (twin, survivor) = (twin_edges.contains(&edge), source.get_edge(edge).is_some());
        assert!(
            if twin || survivor {
                twin != survivor
            } else {
                pieces.contains(&edge)
            },
            "{what}: {edge:?} is not exactly one of a twin, a survivor and a seam piece"
        );
    }
    let twin_vertices: Vec<topo::VertexKey> =
        record.inner_vertices.iter().map(|row| row.0).collect();
    for (vertex, _) in body.vertices() {
        assert!(
            twin_vertices.contains(&vertex) != source.get_vertex(vertex).is_some(),
            "{what}: {vertex:?} is not exactly one of a twin and a survivor"
        );
    }

    // ---- dead: EXACT, per arena. Every key the record or the operand
    // mentions that no longer resolves, and nothing else.
    let mut mentioned_f = src_faces.clone();
    mentioned_f.extend(record.inner.iter().map(|row| row.0));
    for rim in &record.rims {
        mentioned_f.extend(rim.holes.iter().map(|h| h.face));
    }
    assert_dead_arena(what, "faces", &mentioned_f, &record.dead.faces, &|k| {
        body.get_face(k).is_some()
    });
    let mut mentioned_e = src_edges.clone();
    mentioned_e.extend(twin_edges.iter().copied());
    assert_dead_arena(what, "edges", &mentioned_e, &record.dead.edges, &|k| {
        body.get_edge(k).is_some()
    });
    let mut mentioned_v = src_vertices.clone();
    mentioned_v.extend(twin_vertices.iter().copied());
    assert_dead_arena(
        what,
        "vertices",
        &mentioned_v,
        &record.dead.vertices,
        &|k| body.get_vertex(k).is_some(),
    );
    for &lk in &record.dead.loops {
        assert!(
            body.get_loop(lk).is_none(),
            "{what}: a retired loop still resolves"
        );
    }
    for &sk in &record.dead.shells {
        assert!(
            body.get_shell(sk).is_none(),
            "{what}: a retired shell still resolves"
        );
    }
    for &sk in &record.dead.surfaces {
        assert!(
            body.get_surface(sk).err() == Some(topo::SurfaceMiss::Stale),
            "{what}: a retired surface still resolves"
        );
    }

    // ---- rims.
    let mut designated_seen: Vec<FaceKey> = Vec::new();
    for rim in &record.rims {
        let host_of = |f: FaceKey| match rim.side {
            RimShell::Outer => Some(f),
            RimShell::Void => record.inner_of(f),
        };
        assert_eq!(
            Some(rim.rim),
            host_of(rim.sources[0]),
            "{what}: the rim is the FIRST designated face of its chart, or its twin on a void"
        );
        for &src in &rim.sources {
            assert!(
                chart.contains(&src),
                "{what}: a rim names an undesignated face"
            );
            assert!(
                !designated_seen.contains(&src),
                "{what}: a designated face is in two rim rows"
            );
            designated_seen.push(src);
            assert_eq!(
                record.rim_of(src).map(|r| r.rim),
                Some(rim.rim),
                "{what}: rim_of disagrees with the row"
            );
        }
        let data = body.get_face(rim.rim).expect("the rim resolves");
        if record.dead.loops.contains(&rim.ring) {
            // A seamed band: the ring was absorbed into the band's outer
            // loops, so its rows each lie on one of the band's faces —
            // the designated chart's own on the outer shell, its twins on
            // a void.
            let faces: Vec<&topo::Face> = rim
                .sources
                .iter()
                .filter_map(|&f| host_of(f))
                .filter_map(|f| body.get_face(f))
                .collect();
            assert_eq!(
                faces.len(),
                rim.sources.len(),
                "{what}: every branch survives"
            );
            assert!(
                faces.iter().all(|f| f.rings.is_empty()),
                "{what}: a seamed band carries no ring"
            );
            let band_e: Vec<topo::EdgeKey> = faces
                .iter()
                .flat_map(|f| loop_edges(body, f.outer))
                .collect();
            let band_v: Vec<topo::VertexKey> = faces
                .iter()
                .flat_map(|f| loop_vertices(body, f.outer))
                .collect();
            let bounding_e = boundary_edges(source, &rim.sources);
            let bounding_v = boundary_vertices(source, &rim.sources);
            for pair in &rim.ring_edges {
                assert!(
                    band_e.contains(&pair.0),
                    "{what}: {pair:?} bounds no band face"
                );
                assert!(
                    pair.1.edge().is_some_and(|k| bounding_e.contains(&k)),
                    "{what}: {pair:?} names no chart boundary"
                );
                assert!(
                    match rim.side {
                        RimShell::Outer => record.inner_edges.contains(pair),
                        RimShell::Void => pair.1.edge() == Some(pair.0),
                    },
                    "{what}: {pair:?} reads neither as a twin row nor as the chart's own"
                );
            }
            for pair in &rim.ring_vertices {
                assert!(
                    band_v.contains(&pair.0),
                    "{what}: {pair:?} is no band corner"
                );
                assert!(
                    pair.1.vertex().is_some_and(|k| bounding_v.contains(&k)),
                    "{what}: {pair:?} names no chart corner"
                );
                assert!(
                    match rim.side {
                        RimShell::Outer => record.inner_vertices.contains(pair),
                        RimShell::Void => pair.1.vertex() == Some(pair.0),
                    },
                    "{what}: {pair:?} reads neither as a twin row nor as the chart's own"
                );
            }
            // A band between two boundaries: the band at the second is
            // the one hole row, ring-free, its ring absorbed and its rows
            // on its own outer loop; the seam is divided into one piece
            // per band. A pole's band has neither.
            assert_eq!(
                (rim.holes.len(), rim.seam_pieces.len()),
                if rim.seam_pieces.is_empty() {
                    (0, 0)
                } else {
                    (1, 2)
                },
                "{what}: a band between two boundaries has one second band and two seam pieces"
            );
            for hole in &rim.holes {
                let data = body.get_face(hole.face).expect("the second band resolves");
                assert!(
                    data.rings.is_empty(),
                    "{what}: the second band carries no ring"
                );
                assert!(
                    record.dead.loops.contains(&hole.ring),
                    "{what}: the second band's ring is absorbed"
                );
                let (own_e, own_v) = (
                    loop_edges(body, data.outer),
                    loop_vertices(body, data.outer),
                );
                for pair in &hole.ring_edges {
                    assert!(
                        own_e.contains(&pair.0)
                            && pair.1.edge().is_some_and(|k| bounding_e.contains(&k)),
                        "{what}: {pair:?} bounds no second band, or names no chart boundary"
                    );
                    assert!(
                        match rim.side {
                            RimShell::Outer => record.inner_edges.contains(pair),
                            RimShell::Void => pair.1.edge() == Some(pair.0),
                        },
                        "{what}: {pair:?} reads neither as a twin row nor as the chart's own"
                    );
                }
                for pair in &hole.ring_vertices {
                    assert!(
                        own_v.contains(&pair.0)
                            && pair.1.vertex().is_some_and(|k| bounding_v.contains(&k)),
                        "{what}: {pair:?} is no second band corner, or names no chart corner"
                    );
                }
                let [(first, divided), (second, again)] = rim.seam_pieces[..] else {
                    unreachable!("two pieces, asserted above")
                };
                assert_eq!(divided, again, "{what}: both pieces are of one seam");
                assert_eq!(
                    bounding_e.iter().filter(|&&e| e == divided).count(),
                    2,
                    "{what}: the divided edge is a seam the chart walks twice"
                );
                assert_eq!(
                    Some(first),
                    match rim.side {
                        RimShell::Outer => Some(divided),
                        RimShell::Void => record.twin_edge(divided),
                    },
                    "{what}: the first piece keeps the divided edge's key"
                );
                assert!(
                    band_e.contains(&first) && own_e.contains(&second),
                    "{what}: each piece is the seam of its own band"
                );
            }
            continue;
        }
        assert!(
            data.rings.contains(&rim.ring),
            "{what}: the row's ring is not a ring of the rim"
        );
        assert_ring_rows(
            what,
            "rim",
            rim.side,
            source,
            body,
            record,
            &rim.sources,
            rim.ring,
            &rim.ring_edges,
            &rim.ring_vertices,
        );
        for hole in &rim.holes {
            let data = body.get_face(hole.face).expect("the promoted rim resolves");
            assert_eq!(
                data.rings,
                vec![hole.ring],
                "{what}: the hole row's ring is the loop the promoted face carries"
            );
            // The hole's edge anchor walks the promoted face's
            // CAVITY-side boundary, which is its outer loop.
            assert_ring_rows(
                what,
                "hole",
                rim.side,
                source,
                body,
                record,
                &rim.sources,
                data.outer,
                &hole.ring_edges,
                &hole.ring_vertices,
            );
        }
    }
    for face in chart {
        assert!(
            designated_seen.contains(face),
            "{what}: a designated face appears in no rim row"
        );
    }
}

/// `dead`'s arena claim: exactly the mentioned keys that no longer
/// resolve, with no duplicates.
fn assert_dead_arena<K: Ord + Copy + core::fmt::Debug>(
    what: &str,
    arena: &str,
    mentioned: &[K],
    dead: &[K],
    resolves: &dyn Fn(K) -> bool,
) {
    let (want, _) = sorted_dedup(
        &mentioned
            .iter()
            .copied()
            .filter(|&k| !resolves(k))
            .collect::<Vec<_>>(),
    );
    let (got, dups) = sorted_dedup(dead);
    assert!(!dups, "{what}: dead.{arena} has a duplicate: {dead:?}");
    assert_eq!(
        got, want,
        "{what}: dead.{arena} is not exactly what the construction retired"
    );
}

/// A ring row set: the result column IS the loop's cycle, in order;
/// each pair appears verbatim in the inner-twin rows; each source
/// bounds the designated chart in the OPERAND.
#[allow(clippy::too_many_arguments)]
fn assert_ring_rows(
    what: &str,
    which: &str,
    side: RimShell,
    source: &Body<f64>,
    body: &Body<f64>,
    record: &topo::ShellNaming,
    sources: &[FaceKey],
    r#loop: topo::LoopKey,
    edges: &[(topo::EdgeKey, topo::EdgeOrigin)],
    vertices: &[(topo::VertexKey, topo::VertexOrigin)],
) {
    assert_eq!(
        edges.iter().map(|row| row.0).collect::<Vec<_>>(),
        loop_edges(body, r#loop),
        "{what}: the {which} edge rows are not the loop's cycle, in order"
    );
    assert_eq!(
        vertices.iter().map(|row| row.0).collect::<Vec<_>>(),
        loop_vertices(body, r#loop),
        "{what}: the {which} vertex rows are not the loop's cycle, in order"
    );
    let bounding_e = boundary_edges(source, sources);
    for pair in edges {
        assert!(
            match side {
                RimShell::Outer => record.inner_edges.contains(pair),
                RimShell::Void => pair.1.edge() == Some(pair.0),
            },
            "{what}: the {which} row {pair:?} is neither verbatim in inner_edges (outer) nor \
             the chart's own (void)"
        );
        assert!(
            pair.1.edge().is_some_and(|k| bounding_e.contains(&k)),
            "{what}: the {which} row's source {:?} does not bound the designated chart",
            pair.1
        );
    }
    let bounding_v = boundary_vertices(source, sources);
    for pair in vertices {
        assert!(
            match side {
                RimShell::Outer => record.inner_vertices.contains(pair),
                RimShell::Void => pair.1.vertex() == Some(pair.0),
            },
            "{what}: the {which} vertex row {pair:?} is neither verbatim in inner_vertices \
             (outer) nor the chart's own (void)"
        );
        assert!(
            pair.1.vertex().is_some_and(|k| bounding_v.contains(&k)),
            "{what}: the {which} vertex row's source does not bound the designated chart"
        );
    }
}

/// The fixtures the audit runs over: both arms, both cap shapes, both
/// hole shapes, and a chart designated in each order.
fn audit_cases() -> Vec<(&'static str, Body<f64>, Vec<FaceKey>, f64)> {
    let boxed = block(2.0, 3.0, 4.0, Tol::witness());
    let top = plane_face_at(&boxed, 4.0);
    let bottom = plane_face_at(&boxed, 0.0);
    let cup_body = vessel(0.5, 0.4);
    let cup_chart = plane_chart_at_y(&cup_body, 0.4);
    let cup_reversed: Vec<FaceKey> = cup_chart.iter().rev().copied().collect();
    let tube_body = tube(0.30, 0.50, 0.40);
    let tube_chart = plane_chart_at_y(&tube_body, 0.40);
    let cylinder_of = |body: &Body<f64>, radius: f64| -> Vec<FaceKey> {
        body.faces()
            .filter(|(fk, _)| {
                matches!(body.face_surface(*fk),
                    Ok(geom::Surface::Cylinder { radius: r, .. }) if (r.get() - radius).abs() < 1e-12)
            })
            .map(|(k, _)| k)
            .collect()
    };
    let tube_outer = tube(0.30, 0.50, 0.40);
    let tube_wall = cylinder_of(&tube_outer, 0.50);
    let hollow_tube = topo::shell(
        &finished("the tube", tube(0.30, 0.50, 0.40), Tol::witness()),
        0.08,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the tube shells sealed")
    .body;
    let void_wall = cylinder_of(&hollow_tube, 0.42);
    let slab = holed_box(1.0, 0.4, 0.6);
    let slab_chart: Vec<FaceKey> = slab
        .faces()
        .filter(|(_, f)| f.rings.len() == 1)
        .map(|(k, _)| k)
        .filter(|&k| {
            matches!(slab.face_surface(k),
                Ok(geom::Surface::Plane { frame, .. }) if (frame.origin().z - 0.6).abs() < 1e-12)
        })
        .collect();
    let (capped, _, _) = capped_vessel(0.5, 0.6, 60.0);
    let hollow = hollow_box();
    let ceiling = plane_face_at(&hollow, 4.0 - 0.25);
    let (hollow_cap, void_cap, _) = hollow_capped_vessel();
    let capped_chart: Vec<FaceKey> = capped
        .faces()
        .filter(|(fk, _)| matches!(capped.face_surface(*fk), Ok(geom::Surface::Sphere { .. })))
        .map(|(k, _)| k)
        .collect();
    vec![
        (
            "the sealed box",
            block(2.0, 3.0, 4.0, Tol::witness()),
            Vec::new(),
            0.25,
        ),
        (
            "the box cup",
            block(2.0, 3.0, 4.0, Tol::witness()),
            vec![top],
            0.25,
        ),
        ("the two-ended box", boxed, vec![top, bottom], 0.25),
        ("the revolved cup", vessel(0.5, 0.4), cup_chart, 0.05),
        (
            "the revolved cup, designated in reverse",
            cup_body,
            cup_reversed,
            0.05,
        ),
        ("the annular cup", tube_body, tube_chart, 0.05),
        ("the holed square cup", slab, slab_chart, 0.05),
        ("the capped cup", capped, capped_chart, 0.05),
        ("the hollow box's void ceiling", hollow, vec![ceiling], 0.05),
        (
            "the hollow capped vessel's void cap",
            hollow_cap,
            void_cap,
            0.05,
        ),
        ("the tube's outer wall", tube_outer, tube_wall, 0.05),
        (
            "the hollow tube's void wall",
            hollow_tube.into_body(),
            void_wall,
            0.02,
        ),
    ]
}

/// **The audit, over every arm and both cap shapes.** One row: the
/// sealed box, the box cup, the two-ended box, the revolved cup in each
/// designation order, the revolve's annular cap, an extruded holed
/// square, the pole-touching caps on either shell, and the tube's band
/// walls on either shell.
#[test]
fn the_record_reads_against_the_body_on_every_arm() {
    let tol = Tol::witness();
    for (what, source, chart, t) in audit_cases() {
        let shelled = topo::shell_open(
            &finished("the operand", source.clone(), tol),
            t,
            &chart,
            tol,
            geom_core::WorkAllowance::ONE,
        )
        .unwrap_or_else(|e| {
            panic!(
                "{what} must shell: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        audit_record(what, &source, &chart, &shelled);
    }
}

/// **The sealed box's record, read geometrically.** Six walls, six
/// twins, one row per source edge and vertex — and each twin plane is
/// exactly one wall in from the face it was offset from, which is the
/// claim a row count cannot make.
#[test]
fn the_sealed_boxs_record_names_every_wall_and_its_twin() {
    let (w, d, h, t) = (2.0, 3.0, 4.0, 0.25);
    let tol = Tol::witness();
    let source = block::<f64>(w, d, h, Tol::witness());
    let shelled = topo::shell(
        &finished("the operand", source.clone(), tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("the box shells");
    let (body, record) = (&*shelled.body, &shelled.naming);
    let roles = face_roles(body);
    let role = |face: FaceKey| {
        roles
            .iter()
            .find(|(k, _)| *k == face)
            .unwrap_or_else(|| panic!("{face:?} does not resolve in the result"))
            .1
    };

    assert_eq!(record.outer.len(), 6, "one wall row per face of the box");
    for &(result, _) in &record.outer {
        assert_eq!(role(result), ShellRole::Outer, "a wall is on the boundary");
    }
    assert_eq!(record.inner.len(), 6, "one twin row per source face");
    for &(twin, ref src) in &record.inner {
        assert_eq!(role(twin), ShellRole::Void, "a twin walls the cavity");
        let src = src.face().expect("one source face");
        let (o_src, outward) = plane_of(&source, src);
        let (o_twin, _) = plane_of(body, twin);
        let inward = (o_twin - o_src).dot(-outward);
        assert!(
            (inward - t).abs() < 1e-12,
            "the twin of {src:?} sits {inward} in, not the wall {t}"
        );
    }
    assert!(record.rims.is_empty(), "a sealed shell rims nothing");
    assert_eq!(
        record.dead,
        topo::ShellRetired::default(),
        "a sealed shell retires nothing"
    );
}

/// **The revolved cup's rim row, read against the surgery.** The full
/// revolve builds the mouth disc whole, so the chart reduction has
/// nothing to merge on either side: what retires is the counterpart
/// disc the glue consumes and the cavity shell that fuses into the
/// outer one — written at the Euler calls, and nothing else.
#[test]
fn the_revolved_cups_surgery_retires_the_counterpart_and_the_cavity_shell() {
    let tol = Tol::witness();
    let (r, h, t) = (0.5, 0.4, 0.05);
    let source = vessel(r, h);
    let chart = plane_chart_at_y(&source, h);
    assert_eq!(chart.len(), 1, "a full revolve builds its cap whole");
    let shelled = topo::shell_open(
        &finished("the operand", source.clone(), tol),
        t,
        &chart,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("the drum opens");
    let record = &shelled.naming;

    assert_eq!(record.rims.len(), 1, "one designated chart, one rim");
    let rim = &record.rims[0];
    assert_eq!(rim.sources, chart, "the row names the designation");
    assert!(rim.holes.is_empty(), "a disc mouth has no hole to promote");

    // The counterpart disc dies; no edge, vertex or loop does.
    assert_eq!(record.dead.faces.len(), 1, "{:?}", record.dead.faces);
    assert!(record.dead.edges.is_empty(), "{:?}", record.dead.edges);
    assert!(
        record.dead.vertices.is_empty(),
        "{:?}",
        record.dead.vertices
    );
    assert!(record.dead.loops.is_empty(), "{:?}", record.dead.loops);
    assert_eq!(
        record.dead.shells.len(),
        1,
        "the cavity shell fuses into the outer one"
    );
}

/// **The hole rows.** A designated face carrying a hole yields one
/// extra rim region per hole. The row's `ring` is a RESULT loop key —
/// here the operand's own ring, on a revolve's annular cap and on an
/// extruded slab alike — and the row a consumer names the hole by is
/// the edge-level one, which this checks resolves back to operand edges
/// on both shapes.
#[test]
fn a_designated_face_with_a_hole_records_its_promoted_rim() {
    let tol = Tol::witness();
    let (ri, ro, h, t) = (0.30, 0.50, 0.40, 0.05);
    let annular = tube(ri, ro, h);
    let annular_chart = plane_chart_at_y(&annular, h);
    assert_eq!(
        annular
            .get_face(annular_chart[0])
            .expect("the cap")
            .rings
            .len(),
        1,
        "a full revolve builds its annular cap whole: the bore is the operand's ring"
    );
    let seamless = holed_box(1.0, 0.4, 0.6);
    let seamless_chart: Vec<FaceKey> = seamless
        .faces()
        .filter(|(_, f)| f.rings.len() == 1)
        .map(|(k, _)| k)
        .filter(|&k| {
            matches!(seamless.face_surface(k),
                Ok(geom::Surface::Plane { frame, .. }) if (frame.origin().z - 0.6).abs() < 1e-12)
        })
        .collect();
    assert_eq!(seamless_chart.len(), 1, "one holed mouth face");

    for (what, source, chart, t, ring_is_the_operands) in [
        ("the annular cap", annular, annular_chart, t, true),
        ("the holed square", seamless, seamless_chart, 0.05, true),
    ] {
        let shelled = topo::shell_open(
            &finished("the operand", source.clone(), tol),
            t,
            &chart,
            tol,
            geom_core::WorkAllowance::ONE,
        )
        .unwrap_or_else(|e| {
            panic!(
                "{what} must open: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        let (body, record) = (&*shelled.body, &shelled.naming);
        let rim = &record.rims[0];
        assert_eq!(rim.holes.len(), 1, "{what}: one hole to pair");
        let hole = &rim.holes[0];
        assert!(
            body.get_loop(hole.ring).is_some(),
            "{what}: the row's ring is a live RESULT loop"
        );
        assert_eq!(
            source
                .get_face(chart[0])
                .expect("the mouth")
                .rings
                .contains(&hole.ring),
            ring_is_the_operands,
            "{what}: whether the hole's loop is also an operand key is a fact about the \
             operand's sweep, which is why the row is a result key"
        );
        assert!(
            !hole.ring_edges.is_empty(),
            "{what}: the hole's edge anchor is empty"
        );
        // The audit row pins these against `inner_edges` and the
        // operand's boundary; here the point is that they EXIST on both
        // shapes, which the loop key alone does not give a consumer.
        for (_, src) in &hole.ring_edges {
            assert!(
                src.edge().and_then(|e| source.get_edge(e)).is_some(),
                "{what}: a hole anchor's source is not an operand edge"
            );
        }
    }
}

/// **Determinism (D9).** The record's order is a function of the
/// construction, so the same operand built twice records the same rows
/// in the same order — keys included, since the arenas are filled in
/// the same order too. One equality, over the derived `PartialEq`.
#[test]
fn the_record_is_a_function_of_the_construction() {
    let tol = Tol::witness();
    for (what, source, chart, t) in audit_cases() {
        let build = || {
            topo::shell_open(
                &finished("the operand", source.clone(), tol),
                t,
                &chart,
                tol,
                geom_core::WorkAllowance::ONE,
            )
            .unwrap_or_else(|e| {
                panic!(
                    "{what}: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                )
            })
            .naming
        };
        assert_eq!(build(), build(), "{what}: the record is not deterministic");
    }
}

// **The ring-edge lookup's refusal has no row here, deliberately.** A
// ring edge with no `inner_edges` row is a kernel bug the verb panics
// on, naming the edge (D2 row 4), and it is not constructible through these doors: the ring `kfmrh` returns is
// the cavity counterpart's own outer loop, and the graft map wrote a
// row for every cavity entity before the surgery began. Reaching it
// would take a hand-built body planted past the doors, which would pin
// the plant rather than the verb. The invariant is pinned instead by
// the audit row above, which reads every ring and hole row back through
// `inner_edges` on seven operands.
