//! **An approximated face is asked embedded as its fit**
//! (`topo::clearance::embedded`, OFFSET-DESIGN O2: the fit is the
//! geometry, its edges are sections of it, and its certified distance
//! from the described surface is the face's own claim, re-derived at
//! rest).
//!
//! The body is the box `[0,2]² × [0,1]` whose top cap is an `Approx`
//! whose fit and description genuinely differ ([`loose_cap`]): the fit
//! is the plane `z = 1`, which the cap's edges lie on; the description
//! is the plane `z = 0.95` offset by `d = 0.04`, the plane `z = 0.99`;
//! and the certifier proves the `0.01` between them at a target of
//! `0.02`. A `0.2` brick is grafted in as a second solid over the cap's
//! middle, wholly inside the box's footprint, so the only face it can
//! meet is the cap:
//!
//! - floating `0.003` above the fit, the body is `Embedded`: red if the
//!   window refuses the face, or reads a fit moved up by that much;
//! - hanging inside the box with its top at `0.995`, between the
//!   description and the fit, the body is `Embedded`: red if the face is
//!   read as its description or its base, both of which the brick
//!   pierces, or as its fit padded by the certified distance, which
//!   reaches it;
//! - piercing the cap, the body `Crosses`, the cap one of the witness's
//!   two faces: red if the cap's cells are dropped, since no other pair
//!   of faces meets;
//! - each verdict and its receipt equal those of the same box capped
//!   with the fit as a plain NURBS face.
//!
//! **Tier 3 refuses the loosely capped body**
//! (`ApproxCertification`, the fit `0.01` off its locus at a tolerance
//! of `1e-9`): a fit that far from its description is no body at rest.
//! So "embedded as its fit" is a statement about the walk, asked on
//! fixture facts and not on a verdict: what is under test is the
//! window the walk gives an approximated face, not the body's validity.
//! A cap fitted within tolerance would pass tier 3 and would not be
//! this row: its fit and its description would then be one surface to
//! the brick, and nothing would tell the fit from the description. The
//! NURBS twin passes tier 3; it is asked through its verdict for the
//! verdict's class, and on fixture facts for the comparison, so that
//! the two reports compared are readings on one kind of facts.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{ApproxWindow, Surface, SurfaceDescription, SurfaceSpec};
use geom_core::{Band, RigidMotion, Tol, Vec3};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, EmbeddingReport};
use topo::{Body, FaceKey};

use crate::common::approx::{box_with_spline_cap, planar_patch, pulled_back};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The verdict door over every face of `of`'s body, at the document
/// door's default budgets.
fn embedding(of: &topo::Geometric<'_, f64>) -> EmbeddingReport {
    let body = of.body();
    topo::clearance::embedded(
        of,
        body.faces().map(|(k, _)| k).collect(),
        band(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
            max_vertex_alone_depth: topo::clearance::DEFAULT_MAX_VERTEX_ALONE_DEPTH,
        },
    )
}

/// `body` on fixture facts ([`topo::Geometric::fixture`]: the runs tier 3
/// would keep, no class), having asserted what tier 3 itself says of
/// it: refused with a first finding whose text holds `finding`, or
/// passed where `finding` is `None`.
fn on_fixture_facts<'b>(body: &'b Body<f64>, finding: Option<&str>) -> topo::Geometric<'b, f64> {
    let first = match topo::geometric(body, tol()) {
        Ok(_) => None,
        Err(findings) => Some(format!("{:?}", findings.first())),
    };
    println!("[remeter] tier 3 on the body: {first:?}");
    match (finding, &first) {
        (None, None) => {}
        (Some(finding), Some(first)) if first.contains(finding) => {}
        _ => panic!("tier 3 reads {first:?} where the row states {finding:?}"),
    }
    topo::Geometric::fixture(body)
}

/// **The fit `z = 1` certified as the plane `z = 0.95` offset by `0.04`**,
/// at a target of `0.02`, by the production certifier.
fn loose_cap() -> topo::SurfaceSlot<f64> {
    let fit = planar_patch(1.0);
    let base = Arc::new(pulled_back(&fit, 0.05));
    let window = ApproxWindow::of(&*base);
    let spec = SurfaceSpec {
        description: SurfaceDescription::Offset { base, d: 0.04 },
        fit,
        window,
    };
    // Derived at the chosen target, held as decided there: a finish at
    // the run's ε does not read it.
    let at = geom::OffsetClassification {
        tolerance: 0.02,
        band: band(),
    };
    let approx = topo::SurfaceSlot::forged_for_tests(spec, |description, fit, window| {
        geom_brep::certify_offset_over_at(description, fit, window, 0.02, band()).map(|c| (c, at))
    })
    .unwrap_or_else(|e| panic!("the fit certifies within 0.02 of its description: {e:?}"));
    let off = approx
        .certificate()
        .expect("a certified slot holds one")
        .hull_sup;
    assert!(
        (0.009..=0.02).contains(&off),
        "the certificate proves the fit's 0.01 from its description: {off}"
    );
    approx
}

/// The loosely capped box and its cap, and the same box capped with the
/// cap's fit as a plain NURBS face.
fn capped() -> [(Body<f64>, FaceKey); 2] {
    let cap = loose_cap();
    let Ok(Surface::Approx(a)) = cap.described() else {
        unreachable!()
    };
    let fit = crate::common::approx::plain(Surface::Nurbs(Arc::new(a.fit().clone())));
    [box_with_spline_cap(cap), box_with_spline_cap(fit)]
}

/// `body` with a `0.2` brick grafted in over the cap's middle, its floor
/// at height `z`.
fn with_brick(body: &Body<f64>, z: f64) -> Body<f64> {
    let brick = topo::transform_rigid(
        &sweep::test_support::block::<f64>(0.2, 0.2, 0.2, tol()),
        &RigidMotion::translation(Vec3::new(0.9, 0.9, z)).unwrap(),
    )
    .expect("a planar brick moves");
    let mut out = body.clone();
    topo::graft_disjoint(&mut out, &brick).expect("the brick grafts");
    out
}

#[test]
fn an_approximated_cap_reads_as_its_fit_beside_and_through_a_brick() {
    let [(approx, cap), (nurbs, _)] = capped();
    for (how, z, clear) in [
        ("just above", 1.003, true),
        ("between its description and its fit", 0.795, true),
        ("through", 0.9, false),
    ] {
        let (bricked, twin) = (with_brick(&approx, z), with_brick(&nurbs, z));
        let a = embedding(&on_fixture_facts(&bricked, Some("ApproxCertification")));
        let n = embedding(&on_fixture_facts(&twin, None));
        let through_the_verdict = embedding(
            &topo::geometric(&twin, tol()).expect("tier 3 passes the twin, asserted above"),
        );
        assert_eq!(
            core::mem::discriminant(&through_the_verdict.verdict),
            core::mem::discriminant(&n.verdict),
            "a brick {how} the twin's cap: its verdict's facts and fixture facts read one class"
        );
        println!("[remeter] a brick {how} the approximated cap: {a:?}");
        match (&a.verdict, clear) {
            (Embedding::Embedded, true) => {}
            (Embedding::Crosses(c), false) => assert!(
                c.faces().0 == cap || c.faces().1 == cap,
                "a brick {how} the cap crosses only the cap: {c:?}"
            ),
            (verdict, _) => panic!("a brick {how} the approximated cap reads {verdict:?}"),
        }
        assert_eq!(
            a, n,
            "a brick {how} the cap: the approximated face reads as its fit does"
        );
    }
}
