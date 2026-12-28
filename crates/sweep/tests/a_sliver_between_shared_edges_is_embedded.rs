//! **A sliver is embedded**: a curved wall and the flat cut a hair off it
//! share both the sliver's long edges, and stand apart only between them.
//! The wall runs parallel to the cut at the sliver's middle, so no cell
//! there is signed at first order; the wall's bend between the two shared
//! edges signs the whole of it (`topo::injective`'s `bows_off`).
//!
//! A sliver whose two faces lie wholly within the band of each other is
//! refused all the same, by the ask that one face get clear of the other.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use topo::Body;
use topo::clearance::{
    Budgets, CertificateArm, DEFAULT_MAX_CELL_DEPTH, DEFAULT_MAX_DECISIONS, Embedding,
    EmbeddingReport, EngineRefusal,
};

fn tol() -> Tol {
    Tol::witness()
}

fn asked(what: &str, body: &Body<f64>) -> EmbeddingReport {
    asked_at(what, body, Band::linear(tol()).unwrap(), 65_536)
}

fn asked_at(what: &str, body: &Body<f64>, band: Band, max_cell_pairs: usize) -> EmbeddingReport {
    let of = topo::geometric(body, tol())
        .unwrap_or_else(|findings| panic!("{what}: tier 3 passes it: {findings:?}"));
    topo::clearance::embedded(
        &of,
        body.faces().map(|(k, _)| k).collect(),
        band,
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_decisions: DEFAULT_MAX_DECISIONS,
            max_cell_pairs,
        },
    )
}

/// `body` as built, and turned about a generic axis.
fn poses(body: &Body<f64>) -> [(&'static str, Body<f64>); 2] {
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
        0.7,
    );
    let turned =
        topo::transform_rigid(body, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    [("as built", body.clone()), ("turned", turned)]
}

/// The slice of a drum of radius ½ and length 1 beyond a chord, `deep` at
/// its middle.
fn slice(deep: f64) -> Body<f64> {
    let half = (deep * (1.0 - deep)).sqrt();
    sweep::test_support::prism(
        vec![
            (Point2::new(half, 0.0), deep / half),
            (Point2::new(-half, 0.0), 0.0),
        ],
        1.0,
        tol(),
    )
}

/// The unit drum, `z` from 0 to 1.
fn drum() -> topo::AtRestBody<f64> {
    topo::finish(
        topo::Built::of(sweep::test_support::prism(
            vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 1.0)],
            1.0,
            tol(),
        )),
        tol(),
    )
    .expect("the drum")
}

/// The plane through the drum's lower rim at `phi`, leaning `psi` off its wall.
fn leaning(psi: f64, phi: f64) -> topo::splitting::SplitPlane<f64> {
    let (s, c) = phi.sin_cos();
    let n = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin());
    topo::test_support::split_plane(Point3::new(c, s, 0.0), n, tol())
}

/// **A slice between two rulings is embedded, from a millimetre to twenty
/// bands deep.** Red without the bend's reading: the pair spends its budget
/// on cells at the slice's middle. No profile builds a slice much nearer its
/// own tolerance than that: the segment's straightness is undecided first.
#[test]
fn a_slice_between_two_rulings_is_embedded() {
    let thinnest = 200.0 * tol().eps();
    for deep in [1e-3, 1e-5, thinnest]
        .into_iter()
        .filter(|&d| d >= thinnest)
    {
        for (pose, body) in poses(&slice(deep)) {
            let what = format!("{deep:e} deep, {pose}");
            let report = asked(&what, &body);
            assert!(
                matches!(report.verdict, Embedding::Embedded),
                "{what}: {:?} {:?}",
                report.verdict,
                report.receipt
            );
        }
    }
}

/// **A slice wholly within the band is refused**: the slice 1e-5 deep,
/// asked at a band it does not leave, so neither face gets clear of the other
/// anywhere. The bend signs it all the same; what refuses it is the ask that
/// one face get clear. The band is stated, since no profile builds a slice
/// that deep against its own tolerance; at ε 1e-6 none builds this one. The
/// ask spends whatever budget it is given, so it is given a small one.
#[test]
fn a_slice_wholly_within_the_band_is_refused() {
    if test_utils::kernel_limit::at_row(tol().eps(), &[1e-6]) {
        return;
    }
    let body = slice(1e-5);
    let within = |band| asked_at("a slice in the band", &body, band, 1_024).verdict;
    let refused = within(Band::new(2e-5, 2e-4).unwrap());
    assert!(
        matches!(
            refused,
            Embedding::Refused(topo::clearance::EngineRefusal::Budget {
                stop: topo::clearance::CellBudget::WitnessCells { .. },
                ..
            })
        ),
        "wholly within the band: {refused:?}"
    );
    let clear = within(Band::new(1e-8, 1e-7).unwrap());
    assert!(
        matches!(clear, Embedding::Embedded),
        "a hundred bands deep: {clear:?}"
    );
}

/// **What a cut a hair off a drum's wall takes off is embedded**: a sliver
/// a drum long and a few hundredths wide at most, between the wall and the
/// cut, whose two long edges are arcs of one ellipse closing at a tip on the
/// drum's rim. As built and turned.
#[test]
fn what_a_cut_a_hair_off_a_drums_wall_takes_off_is_embedded() {
    let drum = drum();
    for (psi, phi, l) in [
        (1e-3_f64, 0.0_f64, 0.0),
        (1e-3, 0.4, 0.3),
        (1e-4, 0.0, 0.0),
        (1e-4, 2.2, 0.1),
    ] {
        let (s, c) = phi.sin_cos();
        let at = Point3::new(c, s, 0.0) + Vec3::new(-s, c, 0.0) * l;
        let n = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin());
        let plane = topo::test_support::split_plane(at, n, tol());
        let what = format!("ψ {psi:e}, φ {phi}, L {l}");
        let cut = match topo::splitting::split(&drum, &plane, tol()) {
            Ok(cut) => cut,
            Err(why) => {
                assert!(
                    tol().eps() != 1e-9,
                    "{what}: the cut is made at the default ε, got {why:?}"
                );
                test_utils::vacuity::stood_down("a sliver off a drum", &format!("{what}: {why:?}"));
                continue;
            }
        };
        let sliver = cut
            .above
            .body()
            .unwrap_or_else(|| panic!("{what}: a sliver"));
        for (pose, body) in poses(sliver) {
            let report = asked(&format!("{what}, {pose}"), &body);
            assert!(
                matches!(report.verdict, Embedding::Embedded),
                "{what}, {pose}: {:?} {:?}",
                report.verdict,
                report.receipt
            );
        }
    }
}

/// **What a tilted cut leaves of a drum's wall is signed off the cut, at the
/// tip too**: the cut leans `ψ` off the wall through a point of the lower
/// rim, where its two arcs meet, and the wall comes to that tip from both
/// sides. The wall is asked alone with the cut and with
/// each end. Red without the reading past
/// one arc: the pair is refused at the tip, at most places round the rim.
///
/// **At ε 1e-12 the longest cut's turned body refuses at its tip**, and only
/// there: a cut `1e-3` off the wall is an ellipse a thousand long, and once it
/// is turned its height off the cut is enclosed to 1.5e-12 and no closer, so
/// the arc is not known to lie on the cut within ε.
///
/// The whole body also asks the drum's flat end against the cut at the tip,
/// a pair of planes this reading is not for. Each cut's arcs stop short of the
/// drum's seams, which it is not read across
/// (`work/embedgate/a-tilted-cuts-tip-within-its-arcs-reach-of-the-drums-seam-is-read-from-neither-face.md`).
#[test]
fn what_a_tilted_cut_leaves_of_a_drums_wall_is_signed_off_the_cut() {
    let drum = drum();
    for (psi, phi) in [
        (1e-1_f64, 0.86_f64),
        (1e-1, 2.2),
        (1e-2, 0.86),
        (1e-2, 2.2),
        (1e-3, 2.2),
    ] {
        let what = format!("ψ {psi:e}, φ {phi}");
        let cut = topo::splitting::split(&drum, &leaning(psi, phi), tol())
            .unwrap_or_else(|why| panic!("{what}: the cut is made, got {why:?}"));
        let left = cut.below.body().unwrap_or_else(|| panic!("{what}: a drum"));
        for (pose, body) in poses(left) {
            let of = topo::geometric(&body, tol())
                .unwrap_or_else(|e| panic!("{what}, {pose}: tier 3 passes it: {e:?}"));
            let kind = |k| body.face_surface(k).unwrap().kind();
            let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
            let too_long = tol().eps() == 1e-12 && psi == 1e-3 && pose == "turned";
            let (mut asked, mut refused) = (0, 0);
            for &wall in faces
                .iter()
                .filter(|&&k| kind(k) == geom::SurfaceKind::Cylinder)
            {
                for &flat in faces
                    .iter()
                    .filter(|&&k| kind(k) == geom::SurfaceKind::Plane)
                {
                    let report = topo::clearance::embedded(
                        &of,
                        vec![wall, flat],
                        Band::linear(tol()).unwrap(),
                        Budgets {
                            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                            max_decisions: DEFAULT_MAX_DECISIONS,
                            max_cell_pairs: 4_096,
                        },
                    );
                    asked += 1;
                    if too_long
                        && matches!(
                            report.verdict,
                            Embedding::Refused(EngineRefusal::Uncertified {
                                arm: CertificateArm::Departure,
                                ..
                            })
                        )
                    {
                        refused += 1;
                        continue;
                    }
                    assert!(
                        matches!(report.verdict, Embedding::Embedded),
                        "{what}, {pose}: {wall:?} and {flat:?}: {:?} {:?}",
                        report.verdict,
                        report.receipt
                    );
                }
            }
            assert!(asked >= 3, "{what}, {pose}: the wall and three flats");
            assert_eq!(
                refused,
                usize::from(too_long),
                "{what}, {pose}: the wall and the cut alone"
            );
        }
    }
}

/// `body` with its cut's plane moved `by` into the body and every edge left
/// where it was, its wall and its cut.
fn cut_moved(body: &Body<f64>, by: f64) -> (Body<f64>, Vec<topo::FaceKey>) {
    let surface = |k| body.face_surface(k).unwrap();
    let find = |of: &dyn Fn(&geom::Surface<f64>) -> bool| {
        let mut found = body.faces().filter(|&(k, _)| of(surface(k)));
        let one = found.next().expect("one such face");
        assert!(found.next().is_none(), "and no other");
        one
    };
    let (wall, _) = find(&|s| matches!(s, geom::Surface::Cylinder { .. }));
    let geom::Surface::Cylinder { frame, .. } = surface(wall) else {
        unreachable!("the wall is a cylinder's")
    };
    let axis = frame.axis();
    // The ends are square to the axis; the cut leans off it by a tenth at most.
    let (cut, face) = find(
        &|s| matches!(s, geom::Surface::Plane { frame } if frame.axis().dot(axis).abs() < 0.5),
    );
    let geom::Surface::Plane { frame } = surface(cut) else {
        unreachable!("the cut is a plane")
    };
    let out = topo::face_normal::face_outward_normal(body, cut).expect("a flat face");
    let moved = geom::Surface::Plane {
        frame: geom::Frame::new(frame.origin() - out.vec() * by, frame.axis(), frame.u_ref()),
    };
    let body = body
        .with_surface_moved_for_tests(face.surface, moved)
        .expect("the cut's surface");
    (body, vec![wall, cut])
}

/// **A wall that runs through the cut by more than ε is refused, whatever the
/// two faces share**: the cut's plane is moved into the body, off the edges it
/// holds, so the wall crosses it a little way from each. By 3, 30 and 300 ε
/// none is certified, a slice, a sliver off a drum nor what is left of the
/// drum; by 0.9 ε the first two are, read between two ends, and by 0.3 ε what is
/// left of the drum, which concedes the slope's depth at the tip in the same ε.
/// Red at 3 ε if the shared edges are not measured off the carrier. Moved out of the body by more than the band the two faces
/// stand apart, and are certified so. Tier 3 refuses such a body first, so the
/// embedding question is asked without it.
#[test]
fn a_wall_through_the_cut_by_more_than_epsilon_is_refused() {
    let eps = tol().eps();
    let mut bodies = vec![("a slice 1e-3 deep".to_owned(), slice(1e-3), 0.9)];
    let (psi, phi) = (1e-2_f64, 0.86_f64);
    let cut = topo::splitting::split(&drum(), &leaning(psi, phi), tol()).expect("the cut is made");
    for (what, part, held) in [
        ("the sliver", &cut.above, 0.9),
        ("the drum left", &cut.below, 0.3),
    ] {
        bodies.push((
            format!("{what}, ψ {psi:e}, φ {phi}"),
            Body::clone(part.body().expect("two sides")),
            held,
        ));
    }
    for (what, body, held) in &bodies {
        for k in [*held, 3.0, 30.0, 300.0] {
            let (moved, faces) = cut_moved(body, k * eps);
            let report = topo::clearance::embedded(
                &topo::Geometric::fixture(&moved),
                faces,
                Band::linear(tol()).unwrap(),
                Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_decisions: DEFAULT_MAX_DECISIONS,
                    max_cell_pairs: 512,
                },
            );
            assert_eq!(
                matches!(report.verdict, Embedding::Embedded),
                k < 1.0,
                "{what}, the cut moved {k:e} ε: {:?}",
                report.verdict
            );
        }
    }
}
