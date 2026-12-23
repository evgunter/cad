//! **SHELL-8 review R1 — probe rows.**
//!
//! Falsification attempts against PR #2207's claims. Every row here is
//! an EXECUTED measurement, not an assertion of intent; the rows that
//! pass are evidence for the claim, the rows that were written to go
//! red and did not are recorded as such in the review report.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::too_many_lines,
    clippy::float_cmp
)]

use geom_core::{Tol, Vec3};
use sweep::test_support::{block, brick};
use topo::{Body, FaceKey, ShellKey, SolidKey};

use crate::common::approx::band;
use crate::common::charts::{charts_of, moves_by};
use crate::common::oracles::box_volume;
use crate::common::shell_operands::{hollow_box, vessel};
use crate::shell8_common::{beside, deep_dump, faces_of, solid_of, tol, volume};
use sweep::test_support::finished;

// ---------------------------------------------------------------------
// Claim 1 — the AXIAL door, scoped
// ---------------------------------------------------------------------

/// **The axial simultaneous door on a vessel beside a box: the box is
/// untouched DEEPER than the pinned row measures.** The unit's own STOP
/// row is the PLANAR door and compares vertex points only. This one
/// runs `offset_charts_together` — whose write phase mints surfaces,
/// re-authors edge carriers and then re-mints the pcurve rows of its
/// SCOPE's faces — and compares the out-of-scope solid's faces,
/// surfaces, edge carriers, parameters, descriptions AND vertex bit
/// patterns.
#[test]
fn r1_axial_door_leaves_the_other_solid_deep_identical() {
    let pair = beside(
        &vessel(1.0, 2.0),
        &block(2.0, 3.0, 4.0, Tol::witness()),
        10.0,
    );
    let solids: Vec<SolidKey> = pair.solids().map(|(k, _)| k).collect();
    assert_eq!(solids.len(), 2, "a vessel beside a box");
    let (ves, bx) = (solids[0], solids[1]);

    let before = deep_dump(&pair, bx);
    let moves = moves_by(charts_of(&pair, ves), -0.05);
    let mut work = pair.clone();
    topo::offset_charts_together(&mut work, &moves, band(), tol())
        .expect("the vessel's charts move together while the box stands aside");
    let after = deep_dump(&work, bx);
    println!(
        "[r1] axial scoped: {} dump rows for the untouched box",
        before.len()
    );
    assert_eq!(before, after, "the box is deep-identical, not just bitwise");
}

/// **The axial frame's EXTENT is the scope's.** `axial_frame` levers
/// every alignment margin by the radial extent of the vertices it
/// reads. If it read the BODY's, a box parked at the session box's edge
/// would lever the vessel's own margins by `9e2`. Scoped, the vessel shells at the same volume it does
/// alone — and that equality is the measurement.
#[test]
fn r1_a_distant_box_does_not_lever_the_vessels_margins() {
    let t = 0.05;
    let (r, h) = (1.0, 2.0);
    let alone = topo::shell(
        &finished("the operand", vessel(r, h), tol()),
        t,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the vessel alone")
    .body;
    let far = topo::shell(
        &finished(
            "the operand",
            beside(&vessel(r, h), &block(2.0, 3.0, 4.0, Tol::witness()), 9.0e2),
            tol(),
        ),
        t,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("a box 900 m away does not reach the vessel")
    .body;
    // The box's own wall where it stands, the external oracle: its
    // volume is read exactly off its own stored vertex points.
    let far_box = stored_hollow_box_volume(
        &far.vertex_points()
            .map(|(_, p)| p)
            .filter(|p| p.x > 5.0e2)
            .collect::<Vec<_>>(),
    );
    let wall = core::f64::consts::PI * (r * r * h - (r - t) * (r - t) * (h - 2.0 * t));
    let (alone, far) = (
        topo::mass_properties(
            &topo::test_support::finished("the measured body", topo::Body::clone(&alone), tol()),
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .expect("props"),
        topo::mass_properties(
            &topo::test_support::finished("the measured body", topo::Body::clone(&far), tol()),
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .expect("props"),
    );
    println!(
        "[r1] vessel alone {:.12}, in a far pair {:.12}, closed form {:.12}, stored box {:.15}",
        alone.enclosure.volume, far.enclosure.volume, wall, far_box
    );
    assert!(
        (alone.enclosure.volume - wall).abs() < 1e-12,
        "the vessel's own wall"
    );
    assert!(
        (far.enclosure.volume - (alone.enclosure.volume + far_box)).abs()
            <= far.enclosure.volume_pad + alone.enclosure.volume_pad + 1e-12,
        "the pair is the vessel's wall and the stored box's exact volume: {} against {} + {far_box}",
        far.enclosure.volume,
        alone.enclosure.volume
    );
}

/// The exact volume of the hollow axis-aligned box whose stored vertex
/// points are `points`, rounded once: its four distinct coordinates on
/// each axis are the outer box's ends and the cavity's, and the outer
/// box less the cavity is summed in exact arithmetic
/// (`geom_core::exact::Expansion`), each difference and product exact.
fn stored_hollow_box_volume(points: &[geom_core::Point3<f64>]) -> f64 {
    use geom_core::exact::Expansion;
    let axis = |pick: fn(&geom_core::Point3<f64>) -> f64| {
        let mut c: Vec<f64> = points.iter().map(pick).collect();
        c.sort_by(f64::total_cmp);
        c.dedup();
        assert_eq!(
            c.len(),
            4,
            "a hollow box has four planes on each axis: {c:?}"
        );
        c
    };
    let (x, y, z) = (axis(|p| p.x), axis(|p| p.y), axis(|p| p.z));
    let span = |c: &[f64], lo: usize, hi: usize| {
        let mut d = Expansion::default();
        d.add(c[hi]);
        d.add(-c[lo]);
        d
    };
    let times = |a: &Expansion, b: &Expansion| {
        let mut out = Expansion::default();
        for &k in b.components() {
            out.add_expansion(&a.scaled(k));
        }
        out
    };
    let cuboid = |lo: usize, hi: usize| {
        times(
            &times(&span(&x, lo, hi), &span(&y, lo, hi)),
            &span(&z, lo, hi),
        )
    };
    let mut v = cuboid(0, 3);
    v.add_expansion(&cuboid(1, 2).negated());
    v.components().iter().rev().fold(0.0, |acc, &c| acc + c)
}

/// **A scope naming TWO of THREE solids.** Three boxes; move every
/// chart of the first two in one call; the third is deep-identical and
/// the two that moved both moved.
#[test]
fn r1_a_scope_of_two_of_three_solids() {
    let three = beside(
        &beside(
            &block(2.0, 3.0, 4.0, Tol::witness()),
            &block(2.0, 3.0, 4.0, Tol::witness()),
            10.0,
        ),
        &block(2.0, 3.0, 4.0, Tol::witness()),
        20.0,
    );
    let solids: Vec<SolidKey> = three.solids().map(|(k, _)| k).collect();
    assert_eq!(solids.len(), 3);
    let moves: Vec<topo::ChartMove<f64>> = solids[..2]
        .iter()
        .flat_map(|&s| moves_by(charts_of(&three, s), -0.1))
        .collect();
    let before: Vec<Vec<String>> = solids.iter().map(|&s| deep_dump(&three, s)).collect();
    let mut work = three.clone();
    topo::offset_planes_together(&mut work, &moves, band(), tol())
        .expect("two of three solids move together");
    let after: Vec<Vec<String>> = solids.iter().map(|&s| deep_dump(&work, s)).collect();
    assert_ne!(before[0], after[0], "the first named solid moved");
    assert_ne!(before[1], after[1], "the second named solid moved");
    assert_eq!(before[2], after[2], "the unnamed solid is deep-identical");
    println!("[r1] two of three: the third solid is deep-identical");
}

// ---------------------------------------------------------------------
// Claim 3 — the roles read
// ---------------------------------------------------------------------

/// **The roles read is PER SOLID, counted at the funnel.** A shell's
/// role is the side at infinity of its own faces, read off rays aimed at
/// them and recorded once as the side read (`side_read`), and a solid's
/// orientation (check 7, at the result's gate) the same way: no read
/// crosses another solid's faces. So the side reads a shelling logs add
/// up solid by solid: a plain pair reads twice what one plain block reads, and a
/// hollow solid beside a plain one reads exactly what the two read
/// apart. A read that involved a neighbour's shells — escalating on a
/// solid the caller did not ask about, or refusing one it did — would
/// break the sum.
#[test]
fn r1_the_roles_read_is_per_hollow_solid() {
    use geom_core::k_stats::Bracket;
    let count = |what: &str, body: &Body<f64>| -> usize {
        let bracket = Bracket::open();
        topo::shell(
            &finished("the operand", body.clone(), tol()),
            0.02,
            tol(),
            geom_core::WorkAllowance::ONE,
        )
        .unwrap_or_else(|e| panic!("{what} shells, got {e:?}"));
        bracket
            .finish()
            .verdicts
            .iter()
            .filter(|v| v.predicate == "side_read")
            .count()
    };
    let plain = || block(2.0, 3.0, 4.0, Tol::witness());
    let one = count("a plain block", &plain());
    let pair = count("a plain pair", &beside(&plain(), &plain(), 10.0));
    let lone = count("the hollow solid alone", &hollow_box());
    let mixed = count(
        "a hollow solid beside a plain one",
        &beside(&hollow_box(), &plain(), 10.0),
    );
    println!(
        "[r1] side reads: plain={one}, plain-pair={pair}, hollow-alone={lone}, \
         hollow+plain={mixed}"
    );
    assert!(
        lone > one,
        "the hollow solid reads its shells' roles: {lone} > {one}"
    );
    assert_eq!(pair, 2 * one, "a plain pair reads each block's own");
    assert_eq!(
        mixed,
        lone + one,
        "a hollow solid beside a plain one reads what each reads apart"
    );
}

/// **A hollow solid beside a plain one still classifies correctly.**
/// The count that matters is the per-solid outer count; the plain
/// solid's own shell must be reachable in the roles list or the count
/// would be wrong.
#[test]
fn r1_a_hollow_and_a_plain_solid_shell_together() {
    let t = 0.02;
    let body = topo::test_support::finished(
        "body",
        beside(&hollow_box(), &block(2.0, 3.0, 4.0, Tol::witness()), 10.0),
        tol(),
    );
    let out = topo::shell(
        &finished("the operand", topo::Body::clone(&body.clone()), tol()),
        t,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the mixed body shells")
    .body;
    println!(
        "[r1] hollow+plain: solids={} shells={}",
        out.solids().count(),
        out.shells().count()
    );
    assert_eq!(out.solids().count(), 3, "three thin solids");
    let roles = topo::classify_shells(&body, tol()).expect("the operand classifies");
    let outer = roles
        .iter()
        .filter(|c| c.role == topo::ShellRole::Outer)
        .count();
    assert_eq!(outer, 2, "one outer shell per solid, both read");
}

// ---------------------------------------------------------------------
// Claim 2 — cross-solid pairs, and the case where it might be wrong
// ---------------------------------------------------------------------

/// **A solid sitting INSIDE another solid's void.** The clearance gate
/// skips every cross-solid pair, so this builds however close the inner
/// part stands to the cavity wall. But the outer solid's VOID wall
/// dilates OUTWARD by `t` while the inner part's outer wall erodes
/// inward — so at a clearance below `t` the two thin solids' walls pass
/// through each other, and the row measures whether the verb notices.
#[test]
fn r1_a_part_inside_another_solids_void() {
    // hollow_box() is block(2,3,4, Tol::witness()) shelled at 0.25 — its void is the box
    // [0.25, 1.75] x [0.25, 2.75] x [0.25, 3.75].
    let t = 0.05;
    let inner = brick((0.27, 1.73), (0.27, 2.73), (0.27, 3.73), Tol::witness());
    let mut body = hollow_box();
    let placed = topo::transform_rigid(
        &inner,
        &geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, 0.0)).unwrap(),
    )
    .expect("identity");
    topo::graft_disjoint(&mut body, &placed).expect("the nested part grafts");
    println!(
        "[r1] nested operand: solids={} shells={} clearance=0.02 < t={t}",
        body.solids().count(),
        body.shells().count()
    );
    match topo::shell(
        &finished("the operand", body.clone(), tol()),
        t,
        tol(),
        geom_core::WorkAllowance::ONE,
    ) {
        Ok(s) => {
            let vol = volume(&s.body);
            let cav = box_volume(1.5, 2.5, 3.5) - box_volume(1.46, 2.46, 3.46);
            let outer = box_volume(2.0, 3.0, 4.0) - box_volume(1.9, 2.9, 3.9);
            let part = box_volume(1.46, 2.46, 3.46) - box_volume(1.36, 2.36, 3.36);
            println!(
                "[r1] nested built: solids={} shells={} volume={vol:.9} (sum of walls {:.9})",
                s.body.solids().count(),
                s.body.shells().count(),
                outer + cav + part
            );
            println!(
                "[r1] nested tier-3: {:?}",
                topo::validate_geometric(&s.body, tol())
            );
        }
        Err(e) => println!(
            "[r1] nested refused: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
    }
}

// ---------------------------------------------------------------------
// Claim 6 — the lift's door
// ---------------------------------------------------------------------

/// **A box beside a vessel, opened on the VESSEL's void ceiling.** The
/// lift's door must be the vessel's minted thin solid's — axial — not
/// the body's, which is neither planar nor axial. If the lift read the
/// whole result the vessel's cylindrical counterpart would take the
/// general door and the rim would not land.
#[test]
fn r1_the_lift_door_is_the_designated_faces_solids() {
    let (r, h, t1, t2) = (1.0, 2.0, 0.2, 0.05);
    let hollow_vessel = topo::shell(
        &finished("the operand", vessel(r, h), tol()),
        t1,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the vessel hollows")
    .body;
    let pair = beside(&hollow_vessel, &block(2.0, 3.0, 4.0, Tol::witness()), 10.0);
    // The void's ceiling: the z = h - t1 plane on the vessel's solid.
    let ves = pair.solids().map(|(k, _)| k).next().unwrap();
    // `vessel` revolves about +y, so the void's CEILING is the plane at
    // `y = h - t1` — one face, the revolve building its cap whole.
    let ceiling: Vec<FaceKey> = faces_of(&pair, ves)
        .into_iter()
        .filter(|&f| {
            matches!(
                pair.face_surface(f),
                Ok(geom::Surface::Plane { frame, .. })
                    if frame.axis().x.abs() < 1e-9 && frame.axis().z.abs() < 1e-9
                        && (frame.origin().y - (h - t1)).abs() < 1e-9
            )
        })
        .collect();
    assert_eq!(ceiling.len(), 1, "the void ceiling chart is one face");
    let opened = topo::shell_open(
        &finished("the operand", pair.clone(), tol()),
        t2,
        &ceiling,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the vessel's void ceiling opens beside a box")
    .body;
    println!(
        "[r1] lift beside a box: solids={} shells={} volume={:.12}",
        opened.solids().count(),
        opened.shells().count(),
        volume(&opened)
    );
    assert_eq!(
        topo::validate_geometric(&opened, tol()),
        Ok(()),
        "the opened pair is tier-3 valid"
    );
}

// ---------------------------------------------------------------------
// Claim 4 — the order assertion
// ---------------------------------------------------------------------

/// **Can the clone's solid order differ from the operand's?** The verb
/// asserts `cavity_solids == solids == out_solids` (a `debug_assert!`).
/// Both are `body.clone()`, and a `SlotMap` clone preserves
/// slots and versions — so the assertion is a tautology on every body
/// the verb can reach. Measured over a body whose solid arena has been
/// churned: solids grafted in, one killed by the partition, more
/// grafted after.
#[test]
fn r1_the_solid_order_assertion_is_a_tautology_on_a_clone() {
    let churned = beside(
        &beside(&hollow_box(), &block(1.0, 1.0, 1.0, Tol::witness()), 10.0),
        &block(1.0, 1.0, 1.0, Tol::witness()),
        20.0,
    );
    let a: Vec<SolidKey> = churned.solids().map(|(k, _)| k).collect();
    let b: Vec<SolidKey> = churned.clone().solids().map(|(k, _)| k).collect();
    assert_eq!(a, b, "a clone's solid arena is the operand's, key for key");
    // And after the verb's own partition, which MINTS solids:
    let out = topo::shell(
        &finished("the operand", churned.clone(), tol()),
        0.02,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("it shells")
    .body;
    let c: Vec<SolidKey> = out.solids().map(|(k, _)| k).collect();
    let d: Vec<SolidKey> = out.clone().solids().map(|(k, _)| k).collect();
    assert_eq!(c, d, "so is a minted-solid body's");
    println!(
        "[r1] solid order: operand {} solids, result {} solids, clone equal in both",
        a.len(),
        c.len()
    );
}

// ---------------------------------------------------------------------
// The end-to-end exercise, from a consumer's seat
// ---------------------------------------------------------------------

/// **Two parts in one body, hollowed in one call, then opened.** The
/// consumer's route: build two parts, place them with `graft_disjoint`,
/// hollow, then name a wall to open. The friction this row records is
/// how a user NAMES "the inner wall of the second part" after two
/// hollowings — there is no name, only a geometric search of the
/// result's faces.
#[test]
fn r1_e2e_two_parts_one_body() {
    let t = 0.05;
    let assembly = beside(
        &block(2.0, 3.0, 4.0, Tol::witness()),
        &vessel(1.0, 2.0),
        10.0,
    );
    assert_eq!(
        topo::validate_geometric(&assembly, tol()),
        Ok(()),
        "the assembly is valid"
    );
    let hollow = topo::shell(
        &finished("the operand", assembly.clone(), tol()),
        t,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("both parts hollow in one call")
    .body;
    let wall_box = box_volume(2.0, 3.0, 4.0) - box_volume(1.9, 2.9, 3.9);
    let wall_ves =
        core::f64::consts::PI * (1.0 * 1.0 * 2.0 - (1.0 - t) * (1.0 - t) * (2.0 - 2.0 * t));
    println!(
        "[r1] e2e hollow: solids={} shells={} volume={:.12} closed form {:.12}",
        hollow.solids().count(),
        hollow.shells().count(),
        volume(&hollow),
        wall_box + wall_ves
    );
    assert_eq!(hollow.solids().count(), 2);
    assert_eq!(hollow.shells().count(), 4);
    assert!((volume(&hollow) - (wall_box + wall_ves)).abs() < 1e-12);

    // Open the box part's ceiling: the z = 4 plane on solid 0.
    let bx = hollow.solids().map(|(k, _)| k).next().unwrap();
    let lid: Vec<FaceKey> = faces_of(&hollow, bx)
        .into_iter()
        .filter(|&f| {
            matches!(
                hollow.face_surface(f),
                Ok(geom::Surface::Plane { frame, .. })
                    if frame.axis().x.abs() < 1e-9 && frame.axis().y.abs() < 1e-9
                        && (frame.origin().z - 4.0).abs() < 1e-9
            )
        })
        .collect();
    assert_eq!(lid.len(), 1, "one outer lid on the box");
    // **Friction, measured.** A second `shell` at the SAME `t` refuses
    // `WallClearance { gap: 0.05, needed: 0.1 }`: the first hollowing
    // left a 0.05 wall and the second needs `2t` of it. The consumer
    // has to know the wall it just built to pick the next thickness;
    // nothing in the verb's vocabulary tells them.
    let e = topo::shell_open(
        &finished("the operand", hollow.clone(), tol()),
        t,
        &lid,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect_err("the same thickness twice does not fit the wall it just built");
    println!(
        "[r1] e2e friction: a second hollow at the same t refuses — {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );
    let t2 = 0.02;
    let opened = topo::shell_open(
        &finished("the operand", hollow.clone(), tol()),
        t2,
        &lid,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("a thinner second wall opens the box and leaves the vessel sealed")
    .body;
    let pi = core::f64::consts::PI;
    let closed = (box_volume(2.0, 3.0, 4.0) - box_volume(1.96, 2.96, 3.96))
        + (box_volume(1.94, 2.94, 3.94) - box_volume(1.9, 2.9, 3.9))
        + pi * (1.0 * 1.0 * 2.0 - 0.98 * 0.98 * 1.96)
        + pi * (0.97 * 0.97 * 1.94 - 0.95 * 0.95 * 1.9)
        - 1.96 * 2.96 * t2;
    println!(
        "[r1] e2e opened: solids={} shells={} volume={:.12} closed form {:.12}",
        opened.solids().count(),
        opened.shells().count(),
        volume(&opened),
        closed
    );
    assert_eq!(opened.solids().count(), 4, "four thin solids");
    assert_eq!(
        opened.shells().count(),
        7,
        "eight shells less the fused one"
    );
    assert!(
        (volume(&opened) - closed).abs() < 1e-12,
        "the four-solid opened assembly is the closed form: {} vs {closed}",
        volume(&opened)
    );
    assert_eq!(
        topo::validate_geometric(&opened, tol()),
        Ok(()),
        "the opened assembly is tier-3 valid"
    );
    let mesh = mesh::tessellate(&opened, 5e-3, tol()).expect("the opened assembly tessellates");
    mesh::validate::check_mesh(&mesh).expect("watertight");
    println!(
        "[r1] e2e tessellation: {} patches, {} positions, watertight",
        mesh.patches.len(),
        mesh.positions.len()
    );
}

/// **`shell_open`'s designation vocabulary, from a user's seat.** After
/// two hollowings there are four thin solids and eight shells, and the
/// only handle a user has on "the inner wall of the second part" is a
/// `FaceKey` found by walking the result's geometry. This row records
/// what that walk costs.
#[test]
fn r1_naming_the_inner_wall_after_two_hollowings() {
    let once = hollow_box();
    let twice = topo::shell(
        &finished("the operand", once.clone(), tol()),
        0.05,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("second hollow")
    .body;
    println!(
        "[r1] after two hollowings: solids={} shells={} faces={}",
        twice.solids().count(),
        twice.shells().count(),
        twice.faces().count()
    );
    // Every z-normal plane in the result, with its solid and shell —
    // the whole search a user must do to pick "the inner wall".
    let mut rows: Vec<String> = Vec::new();
    for (f, d) in twice.faces() {
        if let Ok(geom::Surface::Plane { frame, .. }) = twice.face_surface(f)
            && frame.axis().x.abs() < 1e-9
            && frame.axis().y.abs() < 1e-9
        {
            let (origin, normal) = (frame.origin(), frame.axis());
            let shell: ShellKey = d.shell;
            rows.push(format!(
                "z={:.2} n_z={:+.0} solid={:?} shell={shell:?} face={f:?}",
                origin.z,
                normal.z,
                solid_of(&twice, f)
            ));
        }
    }
    rows.sort();
    for r in &rows {
        println!("[r1] candidate {r}");
    }
    println!(
        "[r1] {} z-normal candidate faces to choose from",
        rows.len()
    );
}

/// **The closed form of the hollow-hollow-open row, re-derived.**
/// Independent arithmetic against the PR's `1.706688`.
#[test]
fn r1_rederive_the_hollow_hollow_open_closed_form() {
    let terms = [
        box_volume(2.0, 3.0, 4.0) - box_volume(1.98, 2.98, 3.98),
        box_volume(1.92, 2.92, 3.92) - box_volume(1.9, 2.9, 3.9),
        box_volume(1.6, 2.6, 3.6) - box_volume(1.58, 2.58, 3.58),
        box_volume(1.52, 2.52, 3.52) - box_volume(1.5, 2.5, 3.5),
    ];
    let lid = 1.52 * 2.52 * 0.01;
    let total: f64 = terms.iter().sum::<f64>() - lid;
    println!("[r1] terms {terms:?} lid {lid} total {total:.12}");
    assert!(
        (total - 1.706688).abs() < 1e-12,
        "the PR's figure re-derives: {total}"
    );
}
