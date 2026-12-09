//! **A token retires each record onto its kept record.**

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;

use crate::body::Body;
use crate::entity::FaceKey;
use crate::test_support_fixtures::prism_z;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> geom_core::Band {
    geom_core::Band::linear(tol()).unwrap()
}

/// **A run's token retires each other record onto the kept one.** A
/// prism's front wall is three coplanar faces,
/// each on its own plane record; the run of the three keeps the first's
/// record (none is worn outside the run) and retires the other two, each
/// with the face it moves. Acted on, the three wear one record. Red
/// where the token retires only one of the other records.
#[test]
fn a_run_retires_each_record_onto_the_kept_one() {
    let mut prism = prism_z::<f64>(
        &[
            (0.0, 0.0),
            (1.0, 0.0),
            (2.0, 0.0),
            (3.0, 0.0),
            (3.0, 1.0),
            (0.0, 1.0),
        ],
        0.0,
        1.0,
        tol(),
    );
    let wall = [
        prism.side_faces[0],
        prism.side_faces[1],
        prism.side_faces[2],
    ];
    let body = &mut prism.body;
    let record = |body: &Body<f64>, f: FaceKey| body.get_face(f).unwrap().surface;
    let records = wall.map(|f| record(body, f));
    assert!(
        records[0] != records[1] && records[1] != records[2] && records[0] != records[2],
        "the fixture's wall is three records: {records:?}"
    );
    let token = body
        .run_token(&wall, band())
        .expect("every face of the wall lies on every record")
        .expect("the run wears three records");
    assert_eq!(token.kept(), records[0], "the first face's record is kept");
    let retired: Vec<_> = token
        .retired()
        .map(|(record, moved)| (record, moved.iter().copied().collect::<Vec<_>>()))
        .collect();
    assert_eq!(
        retired,
        vec![(records[1], vec![wall[1]]), (records[2], vec![wall[2]])],
        "each other record retires with its own face"
    );
    body.one_record_of_run(&wall, band(), tol()).unwrap();
    assert_eq!(
        wall.map(|f| record(body, f)),
        [records[0]; 3],
        "the act leaves the three on the kept record"
    );
}

// ---------------------------------------------------------------------
// REVIEW R1 (PR 8550) rows: what the unit's own rows do not pin.
// ---------------------------------------------------------------------

/// **R1: the curved arm's refusal side.** A cylinder wall sheet about
/// azimuth π/2 is offered a second cylinder record, the same cylinder
/// shifted `d` along +x. The sheet's cells stand `d·cos u ≤ 0.17·d` off
/// it, so at `d = 3ε` every cell reads Zero and only the description's
/// bound over the region (`d`) does not: the class refuses in band,
/// naming the face. At `d = 0.5ε` it holds; at `d = 30ε` it refuses
/// definite. Red where the curved arm's bound is not read (the `bound0`
/// mutant), or reads nothing (`boundnone`).
#[test]
fn r1_a_cylinder_sheet_is_read_over_its_region_against_a_shifted_record() {
    use super::{ClassReading, Wearer, mint};
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
    use std::collections::BTreeSet;
    let eps = tol().eps();
    let read = |d: f64| {
        let mut body = Body::<f64>::new();
        let face = cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(1.0),
            (1.4, 1.7),
            (0.0, 1.0),
            tol(),
        );
        let own = body.get_face(face).unwrap().surface;
        let shifted = CylFrame {
            origin: geom_core::Point3::new(d, 0.0, 0.0),
            ..CylFrame::canonical(1.0)
        };
        let kept = body.add_surface(shifted.surface(tol()));
        let class = [
            Wearer {
                record: kept,
                face,
                facing: true,
                worn_outside: false,
                may_keep: true,
                moves: BTreeSet::new(),
            },
            Wearer {
                record: own,
                face,
                facing: true,
                worn_outside: false,
                may_keep: false,
                moves: [face].into(),
            },
        ];
        (mint(&body, &class, band()).map(|t| t.is_some()), face)
    };
    let (held, _) = read(0.5 * eps);
    assert_eq!(held, Ok(true), "half an ε apart: the shifted record holds");
    let (in_band, face) = read(3.0 * eps);
    let refusal = in_band.expect_err("3ε apart over the region");
    eprintln!("[r1 curved] 3ε: {refusal}");
    assert!(
        matches!(refusal.reading, ClassReading::InBand(_))
            && refusal.cell == crate::entity::EntityId::Face(face),
        "the description's bound, in band, naming the face: {refusal}"
    );
    let (definite, _) = read(30.0 * eps);
    let refusal = definite.expect_err("30ε apart");
    eprintln!("[r1 curved] 30ε: {refusal}");
    assert!(
        matches!(refusal.reading, ClassReading::Definite(_)),
        "{refusal}"
    );
}

/// **R1: the worn-outside rule.** A half-dome wall (`half_dome(4, 0.12)`
/// of `a_glued_class_is_read_whole`): the first strip's record misses
/// the far end by 1.2ε and the second's holds every cell. Stated as worn
/// by no face outside the class, the second record is kept; with the
/// first stated worn outside, the class refuses though the second
/// holds. Red where a record worn outside that does not hold is passed
/// over (the `noworn` mutant).
#[test]
fn r1_a_record_worn_outside_that_does_not_hold_refuses_the_class() {
    use super::{Wearer, mint, moved_closure};
    let eps = tol().eps();
    let y = [0.0, 0.0, -0.12, -0.36, -0.72, -1.2];
    let mut profile: Vec<(f64, f64)> = y
        .iter()
        .enumerate()
        .map(|(i, &y)| (i as f64, y * eps))
        .collect();
    profile.push((5.0, 1.0));
    profile.push((0.0, 1.0));
    let prism = prism_z::<f64>(&profile, 0.0, 1.0, tol());
    let body = &prism.body;
    let class = |first_worn_outside: bool| -> Vec<Wearer> {
        prism.side_faces[..5]
            .iter()
            .enumerate()
            .map(|(i, &f)| {
                let record = body.get_face(f).unwrap();
                Wearer {
                    record: record.surface,
                    face: f,
                    facing: record.sense,
                    worn_outside: i == 0 && first_worn_outside,
                    may_keep: true,
                    moves: moved_closure(body, &[f]),
                }
            })
            .collect()
    };
    let second = body.get_face(prism.side_faces[1]).unwrap().surface;
    let token = mint(body, &class(false), band())
        .expect("the second record holds")
        .expect("five records");
    assert_eq!(token.kept(), second, "the first record that holds");
    let refusal = mint(body, &class(true), band())
        .expect_err("the first record is worn outside and does not hold");
    assert_eq!(refusal.kept, prism.side_faces[0], "{refusal}");
}

/// **R1 probe (finding F1): a plane face under a curved edge is read at
/// the edge's samples only.** A disc of radius 1 planted in a brick's
/// top, its circle closed at the one vertex at angle 0, read against a
/// record tilted by `1.05ε` of rise at the rim about an in-plane axis
/// at angle `alpha` from the vertex. The rim's true rise off the record
/// is `1.05ε` at every `alpha`; the reading sees
/// `1.05ε·max|sin(45°k − alpha)|` over the vertex and the seven
/// samples. At `alpha = 22.5°` that is `0.970ε` and the token mints
/// over a face standing `1.05ε` off its kept record; at `alpha = 0`
/// the same tilt refuses in band.
#[test]
fn r1_a_disc_tilted_between_its_circles_samples_mints_past_eps() {
    use super::{ClassReading, Wearer, mint};
    use crate::test_support_fixtures::{plane, plant_disc_face};
    use geom_core::Point3;
    use std::collections::BTreeSet;
    let eps = tol().eps();
    let read = |alpha: f64| {
        let p = prism_z::<f64>(
            &[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)],
            0.0,
            1.0,
            tol(),
        );
        let mut body = p.body;
        let outer = body.get_face(p.top_face).unwrap().outer;
        let crate::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("the top's outer loop is a cycle");
        };
        let disc = plant_disc_face(&mut body, first, Point3::new(2.0, 2.0, 1.0), 1.0, tol()).face;
        let theta = 1.05 * eps;
        // The record's normal ∝ z + θ·(a × z), a = (cos α, sin α, 0):
        // a point of the rim at angle φ stands −θ·sin(φ − α) off it.
        let (nx, ny) = (theta * alpha.sin(), -theta * alpha.cos());
        let at = |x: f64, y: f64| Point3::new(2.0 + x, 2.0 + y, 1.0 - (nx * x + ny * y));
        let kept = body.add_surface(plane(
            &[at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)],
            tol(),
        ));
        let rise = (0..3600)
            .map(|i| {
                let phi = f64::from(i) * core::f64::consts::TAU / 3600.0;
                (nx * phi.cos() + ny * phi.sin()).abs()
            })
            .fold(0.0, f64::max);
        let face = body.get_face(disc).unwrap();
        let class = [
            Wearer {
                record: kept,
                face: disc,
                facing: face.sense,
                worn_outside: false,
                may_keep: true,
                moves: BTreeSet::new(),
            },
            Wearer {
                record: face.surface,
                face: disc,
                facing: face.sense,
                worn_outside: false,
                may_keep: false,
                moves: [disc].into(),
            },
        ];
        (mint(&body, &class, band()).map(|t| t.is_some()), rise)
    };
    let (aligned, rise) = read(0.0);
    eprintln!("[r1 disc] alpha 0: rim rise {:.4}ε -> {aligned:?}", rise / eps);
    let refusal = aligned.expect_err("a sample sits at the rim's highest point");
    assert!(matches!(refusal.reading, ClassReading::InBand(_)), "{refusal}");
    let (between, rise) = read(core::f64::consts::PI / 8.0);
    eprintln!("[r1 disc] alpha 22.5°: rim rise {:.4}ε -> {between:?}", rise / eps);
    assert!(rise > 1.04 * eps, "the rim stands {rise} off the record");
    assert_eq!(
        between,
        Ok(true),
        "R1 F1: the same tilt, turned between two samples, mints"
    );
}
