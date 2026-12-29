//! **One door for two loft sections that are not apart.** The loft's
//! stacking door decides it, once, under the run's band, before the
//! skin parameterizes anything: a sliver slab and an exactly
//! coincident pair both refuse as `LoftError::DegenerateStacking`
//! naming the slab, and a section hinged on one of its own edges
//! refuses naming the hinge. The skin's own
//! `SkinError::NoParameterStep` is a different fact — the chord-length
//! parameterization has no `f64` step — and through `loft_body` it is
//! reachable only for sections the door found apart, so its text never
//! says the sections coincide.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::NurbsCurve3;
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Interval, Point2, Point3, RANGE_RECOURSE, Tol, Vec3};
use profile::RawLoop;
use profile::SketchPlane;
use sweep::test_support::{loft_prism_sections, stacked_at};
use sweep::{
    LoftError, PinnedSite, ProfileLoop, SkinError, loft_body, loft_geometry, loft_parameters,
    sweep_body, sweep_geometry,
};

fn squares(n: usize) -> Vec<sweep::Section> {
    vec![loft_prism_sections()[0].clone(); n]
}

/// Four squares whose middle slab steps by exactly `step`: its base
/// sits at z = 0, so the fold's margin for slab 1 is `step` bit for
/// bit, while the slab's NORMALISED chord step is `step / 2`.
fn middle_step(step: f64) -> Vec<SketchPlane<f64>> {
    stacked_at(&[-1.0, 0.0, step, 1.0])
}

/// The chord steps BOOL-6 measured (5e-10, 1e-12, 1e-15, and 1e-16,
/// where the normalised accumulation underflows), then the sub-ulp
/// tail down to exact coincidence. Each rung is the door's, with the
/// verdict the run's band gives the corners' step: at the default ε
/// every rung refuses; at ε = 1e-12 the 5e-10 rung is definitely apart
/// and builds. A rung in the band escalates at the first corner it
/// cannot call.
#[test]
fn a_slab_short_of_the_band_refuses_at_the_fold_at_every_scale() {
    let tol = Tol::witness();
    let (eps, k) = (tol.eps(), tol.k());
    for step in [5e-10, 1e-12, 1e-15, 1e-16, 1e-17, 1e-300, 0.0] {
        let out = loft_body::<f64>(
            &squares(4),
            &middle_step(step),
            &sweep::LoftMatch::InOrder,
            2,
            tol,
        )
        .map(|_| ());
        if step <= eps {
            match out {
                Err(e @ LoftError::DegenerateStacking { slab: 1 }) => {
                    let msg = e.render(geom_brep::recourse::Reading::Build);
                    assert!(
                        msg.contains(
                            "sections 2 and 3 do not step along section 2's normal at tolerance"
                        ),
                        "step {step:e}: the refusal names the pair and what it decided: {msg}"
                    );
                }
                other => panic!(
                    "step {step:e} (ε = {eps:e}): expected the fold's DegenerateStacking \
                     naming slab 1, got {other:?}"
                ),
            }
        } else if step >= k * eps {
            assert!(
                out.is_ok(),
                "step {step:e} (ε = {eps:e}): definitely apart, expected a build, got {out:?}"
            );
        } else {
            match out {
                Err(LoftError::CornerEscalated {
                    loop_index: 0,
                    corner: 0,
                    slab: 1,
                    source,
                }) => {
                    assert_eq!(
                        source.predicate,
                        sweep::LoftRead::CornerPinned.erased(),
                        "step {step:e}"
                    );
                }
                other => panic!(
                    "step {step:e} (ε = {eps:e}): expected CornerEscalated naming corner 0 of \
                     slab 1, got {other:?}"
                ),
            }
        }
    }
}

/// **The underflow rungs are real.** From 1e-16 down, the skin's
/// chord-length parameters for the same placements do not ascend —
/// so the row above sees the fold's refusal on those rungs because the
/// fold runs first, not because the skin happened to pass them. At
/// 1e-15 the parameters still step, which is the measured hand-off.
#[test]
fn below_1e_16_the_parameterization_has_no_step_on_the_same_placements() {
    let tol = Tol::witness();
    assert!(
        loft_parameters(
            &squares(4),
            &middle_step(1e-15),
            &sweep::LoftMatch::InOrder,
            2,
            tol
        )
        .is_ok(),
        "a 1e-15 chord step still ascends in f64"
    );
    for step in [1e-16, 1e-17, 0.0] {
        match loft_parameters(
            &squares(4),
            &middle_step(step),
            &sweep::LoftMatch::InOrder,
            2,
            tol,
        ) {
            Err(SkinError::NoParameterStep { section: 2 }) => {}
            other => panic!("step {step:e}: expected NoParameterStep at section 2, got {other:?}"),
        }
    }
}

/// **Apart, but stepless: the skin's refusal, told truly.** A shape
/// the fold accepts and the chord-length parameterization cannot step:
/// a middle slab 1 mm thick (above K·ε at every ε row) under a first
/// slab 1e14 m tall, whose accumulated chord swallows it. It refuses
/// as the skin's `NoParameterStep` naming the section, and the text
/// does not claim the sections coincide — they do not. (A section
/// hinged on one of its own edges steps: the loop's other rows move.
/// [`a_hinged_section_refuses_naming_its_hinge`] pins what it does
/// instead.)
#[test]
fn sections_apart_whose_parameterization_cannot_step_refuse_without_claiming_coincidence() {
    let tol = Tol::witness();
    let thin = 1e-3;
    assert!(
        thin > tol.k() * tol.eps(),
        "the thin slab is definitely apart"
    );
    let tall = stacked_at(&[-1e14, 0.0, thin, 1.0]);
    for (what, sections, places, at) in [("a 1 mm slab under 1e14 m", squares(4), tall, 2)] {
        match loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 2, tol) {
            Err(LoftError::Skin(e @ SkinError::NoParameterStep { section })) => {
                assert_eq!(section, at, "{what}: the stepless section is named");
                let msg = e.to_string();
                assert!(
                    msg.contains(&format!(
                        "Recourse: move section {} away from section {at}",
                        at + 1
                    )),
                    "{what}: the one lever is moving the named section: {msg}"
                );
                assert!(
                    !msg.contains(RANGE_RECOURSE),
                    "{what}: no uniform scale changes the step's ratio to the travel: {msg}"
                );
                assert!(
                    !msg.contains("coincide"),
                    "{what}: the sections are apart, and the text must not say otherwise: {msg}"
                );
            }
            other => panic!("{what}: expected the skin's NoParameterStep, got {other:?}"),
        }
    }
}

/// **A sweep whose two stations coincide refuses at its carry**, at
/// `f64` and at `Interval`, and through every door that places
/// stations. The path is closed, C¹ and non-planar, so with two
/// stations its chord is zero, and the step's first reflection has no
/// plane: the carry refuses before any section is placed.
#[test]
fn a_sweep_whose_two_stations_coincide_refuses_at_its_carry() {
    let tol = Tol::witness();
    let path = NurbsCurve3::new(
        KnotVector::clamped(
            vec![0.0, 0.0, 0.0, 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0, 1.0, 1.0, 1.0],
            3,
        )
        .unwrap(),
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(2.0, 2.0, 1.0),
            Point3::new(-1.0, 2.0, -1.0),
            Point3::new(-1.0, 0.0, 0.0),
            Point3::new(0.0, 0.0, 0.0),
        ],
        vec![1.0; 6],
    )
    .unwrap();
    let place = crate::common::normal_start_place(&path);
    let profile = vec![ProfileLoop::polygon(
        [(-0.1, -0.1), (0.1, -0.1), (0.1, 0.1), (-0.1, 0.1)]
            .iter()
            .map(|&(x, y)| Point2::new(x, y)),
    )];
    let coincide = SkinError::PathStationsCoincide { station: 1 };
    assert_eq!(
        sweep::sweep_places(place, &path, 2, tol).unwrap_err(),
        coincide,
        "sweep_places"
    );
    match sweep_body::<f64>(&profile, place, &path, 2, 1, tol) {
        Err(LoftError::Skin(e)) if e == coincide => {}
        other => panic!("f64: expected the carry's refusal, got {other:?}"),
    }
    let lane_profile =
        &sweep::test_support::lift_sections::<Interval>(core::slice::from_ref(&profile))[0];
    let lane_place =
        sweep::test_support::lift_places::<Interval>(&[place], geom_core::Tol::witness())[0];
    match sweep_body::<Interval>(lane_profile, lane_place, &path, 2, 1, tol) {
        Err(LoftError::Skin(e)) if e == coincide => {}
        other => panic!("Interval: expected the carry's refusal, got {other:?}"),
    }
    assert_eq!(
        sweep_geometry(&profile, place, &path, 2, 1, tol).unwrap_err(),
        coincide,
        "sweep_geometry"
    );
}

/// **A hinged section refuses naming its hinge**, exactly or up to
/// rounding, on strip 0 (the edge `loft_parameters` once measured v on)
/// and off it. Three squares, the middle one turned about one of its
/// own edges, the last stacked clear: both corners of that edge are
/// pinned between sections 0 and 1 and move between 1 and 2, so a
/// v-degree-2 wall through them retraces itself, and the door names
/// the hinged segment, the pinning slab and the moving one. The
/// geometry door has no stacking door: up to rounding it answers walls
/// the size of the sections, the parameters stepping on the loop's
/// other rows.
#[test]
fn a_hinged_section_refuses_naming_its_hinge() {
    let tol = Tol::witness();
    let sections = squares(3);
    let pp = Affine3::translation(Vec3::new(0.37, -0.21, 0.13))
        * Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.3, 0.4, 0.866), 0.7);
    let (a, b) = (
        pp.transform_point(Point3::new(-1.0, -1.0, 0.0)),
        pp.transform_point(Point3::new(1.0, -1.0, 0.0)),
    );
    let n = pp.linear.c2;
    let rounding = [
        pp,
        Affine3::rotation_about_axis(a, b - a, 0.3) * pp,
        Affine3::translation(Vec3::new(2.0 * n.x, 2.0 * n.y, 2.0 * n.z)) * pp,
    ]
    .map(|m| SketchPlane::from_frame(geom_core::test_support::rigid(&m, tol)));
    let params = loft_parameters(&sections, &rounding, &sweep::LoftMatch::InOrder, 2, tol)
        .expect("the sections parameterize");
    let g = loft_geometry(
        &sections,
        &rounding,
        &sweep::LoftMatch::InOrder,
        2,
        &params,
        tol,
    )
    .expect("the geometry door has no stacking door");
    assert!(
        g.section_params[1] > 0.1,
        "the outer loop's other rows step, so the hinge does not decide v: {:?}",
        g.section_params
    );
    let worst = g
        .walls
        .iter()
        .flatten()
        .flat_map(|w| {
            w.control()
                .iter()
                .map(|q| q.x.abs().max(q.y.abs()).max(q.z.abs()))
        })
        .fold(0.0f64, f64::max);
    assert!(
        worst < 10.0,
        "the walls stay the size of the sections: largest control coordinate {worst:e}"
    );
    // Segment 0 runs (−1, −1) → (1, −1); segment 2 runs (1, 1) → (−1, 1).
    let hinged = |p: Point3<f64>, d: Vec3<f64>| {
        [
            Affine3::identity(),
            Affine3::rotation_about_axis(p, d, 0.3),
            Affine3::translation(Vec3::new(0.0, 0.0, 2.0)),
        ]
        .map(|m| SketchPlane::from_frame(geom_core::test_support::rigid(&m, tol)))
    };
    let exact_strip_0 = hinged(Point3::new(0.0, -1.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    let off_strip_0 = hinged(Point3::new(0.0, 1.0, 0.0), Vec3::new(-1.0, 0.0, 0.0));
    for (what, places, segment) in [
        ("rounding hinge on strip 0", &rounding, 0),
        ("exact hinge on strip 0", &exact_strip_0, 0),
        ("exact hinge on segment 2", &off_strip_0, 2),
    ] {
        match loft_body::<f64>(
            &sections,
            places.as_slice(),
            &sweep::LoftMatch::InOrder,
            2,
            tol,
        ) {
            Err(
                e @ LoftError::PinnedCorner {
                    loop_index: 0,
                    at: PinnedSite::Segment(s),
                    slab: 0,
                    moving: sweep::LoftSlab::Sections(1),
                },
            ) => {
                assert_eq!(s, segment, "{what}: the hinged segment is named");
                let msg = e.render(geom_brep::recourse::Reading::Build);
                assert!(
                    msg.contains(&format!(
                        "loft sections 1 and 2 hold both struts of wall {segment} of \
                         loop 0 at one point, and sections 2 and 3 do not"
                    )),
                    "{what}: the refusal names the hinge and both slabs: {msg}"
                );
                assert!(
                    msg.contains(
                        "Recourse: move it apart between sections 1 and 2, or loft at \
                                  v-degree 1"
                    ),
                    "{what}: {msg}"
                );
            }
            other => panic!("{what}: expected PinnedCorner naming the hinge, got {other:?}"),
        }
    }
    // The enclosure lane reads the same door on the lifted sections.
    let lane = sweep::test_support::lift_sections::<Interval>(&sections);
    let lane_places = sweep::test_support::lift_places::<Interval>(&off_strip_0, tol);
    match loft_body::<Interval>(&lane, &lane_places, &sweep::LoftMatch::InOrder, 2, tol) {
        Err(LoftError::PinnedCorner {
            loop_index: 0,
            at: PinnedSite::Segment(2),
            slab: 0,
            moving: sweep::LoftSlab::Sections(1),
        }) => {}
        other => panic!("Interval: expected PinnedCorner naming segment 2, got {other:?}"),
    }
}
