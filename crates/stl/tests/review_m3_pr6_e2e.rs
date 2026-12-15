//! M3 PR 6a ADVERSARIAL REVIEW, R6 — independent consumer e2e (not a
//! rerun of the implementer's exports test): two pocketed dies built
//! by SUBTRACT, corner-kissed by UNION, then
//! validate_pseudomanifold → mass properties → tessellation →
//! check_mesh → STL, against independently computed exact oracles.
//!
//! Oracles (reviewer's derivation, scratchpad): each die is a unit
//! cube minus a 0.5×0.5 pocket of depth 0.5 cut through its top face
//! → volume 1 − 0.125 = 0.875 exactly; the kiss assembly is
//! 2 × 0.875 = 1.75 exactly, TWO shells, one vv contact at (1,1,1).
//! Surface area per die: cube 6 minus pocket mouth 0.25 plus pocket
//! walls 4×(0.5×0.5) = 1 plus pocket floor 0.25 → 7.0; assembly 14.0.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::finished;
use mesh::validate::{check_mesh, signed_volume};
use topo::{
    AtRestBody, BooleanResult, ContactRecords, mass_properties, subtract, union,
    validate_pseudomanifold,
};

use geom_core::Tol;

/// A pocketed die: `[x0,x0+1]³` minus a centered 0.5×0.5×0.5 pocket
/// opening through the TOP face (cutter overshoots above). Exact
/// volume 0.875.
///
/// The operands are the kernel's own — `step-export`'s suites build the
/// same die from the same door — and the boolean is done here because
/// what this row measures is the RESULT's contact lists, which a
/// body-returning fixture cannot hand back.
fn die(x0: f64, y0: f64, z0: f64) -> AtRestBody<f64> {
    let (cube, cutter) = sweep::test_support::pocket_die_parts(x0, y0, z0, Tol::witness());
    let (cube, cutter) = (
        finished("the cube", cube, Tol::witness()),
        finished("the cutter", cutter, Tol::witness()),
    );
    let BooleanResult::Body(b) = subtract(&cube, &cutter, Tol::witness()).unwrap() else {
        panic!("die subtract is a body");
    };
    assert!(b.contacts().is_empty());
    assert_eq!(
        mass_properties(
            &b.body,
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness())
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
        0.875
    );
    b.body
}

#[test]
fn r6_pocketed_dice_kiss_e2e() {
    let d1 = die(0.0, 0.0, 0.0);
    let d2 = die(1.0, 1.0, 1.0);
    let BooleanResult::Body(assembly) = union(&d1, &d2, Tol::witness()).unwrap() else {
        panic!("kiss union is a body");
    };
    // 3′ gate: green with carried contacts, and without them too: the
    // union put the kissing corners on one point key, which the census
    // reads as structure.
    assert_eq!(
        assembly.contacts().vertex_vertex().count(),
        1,
        "one corner kiss"
    );
    assert_eq!(
        validate_pseudomanifold(&assembly.body, assembly.contacts(), Tol::witness()),
        Ok(())
    );
    for (x, y) in assembly.contacts().vertex_vertex() {
        let key = |v| assembly.body.get_vertex(v).unwrap().point;
        assert_eq!(key(x), key(y), "the kissing corners share one key");
    }
    assert_eq!(
        validate_pseudomanifold(&assembly.body, &ContactRecords::default(), Tol::witness()),
        Ok(()),
        "withheld, the kiss reads off its shared key: ratified on PR 4793: a vertex kiss's record is the lint's evidence, not the census's (an edge–edge overlap's is the census's: Ev, PR 5967, decision 3)"
    );
    // Structure + exact oracles (the parts=2 discipline: shell count
    // is asserted HERE, not inferred from admesh part count).
    assert_eq!(assembly.body.shells().count(), 2);
    let m = mass_properties(
        &assembly.body,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap();
    // Exact on purpose: every coordinate is dyadic and small, so each closed-form term and
    // their sum are exact in f64 (a zero pad states no rounding; here there is none).
    assert_eq!(m.enclosure.volume, 1.75, "exact volume oracle");
    assert_eq!(m.enclosure.surface_area, 14.0, "exact area oracle");
    // Tessellate → watertight mesh → exact mesh volume → STL.
    let mesh = mesh::tessellate(&assembly.body, 1e-2, Tol::witness()).unwrap();
    check_mesh(&mesh).unwrap();
    let v = signed_volume(&mesh);
    assert!((v - 1.75).abs() < 1e-9, "mesh volume {v}");
    let dir = std::env::temp_dir().join("review_m3_pr6_stl");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("pocketed_dice_kiss.stl");
    let mut file = std::fs::File::create(&path).unwrap();
    stl::write_binary(
        &mesh::read_bounds(&mesh).expect("the mesh bounds a region"),
        &stl::BinaryOptions::default(),
        &mut file,
    )
    .unwrap();
    eprintln!("R6 STL written: {}", path.display());
}
